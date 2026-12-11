use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::thread;

use raw_window_handle::{HasWindowHandle, RawWindowHandle};
use tray_icon::menu::{Menu, MenuEvent, MenuId, MenuItem, PredefinedMenuItem};
use tray_icon::{Icon, MouseButton, MouseButtonState, TrayIcon, TrayIconBuilder, TrayIconEvent};

use crate::capture::CaptureHandle;

const ID_OPEN: &str = "open";
const ID_TOGGLE_PAUSE: &str = "toggle_pause";
const ID_QUIT: &str = "quit";

pub struct TrayController {
    _tray_icon: TrayIcon,
    status_item: MenuItem,
    toggle_pause_item: MenuItem,
}

impl TrayController {
    pub fn update_status(&self, status_label: &str, paused: bool) {
        self.status_item
            .set_text(format!("Capture: {status_label}"));
        self.toggle_pause_item.set_text(if paused {
            "Resume Capture"
        } else {
            "Pause Capture"
        });
    }
}

/// Generates a clean 32x32 RGBA Windows-11-style rounded badge icon with a white bell silhouette.
pub fn generate_app_icon_rgba() -> (Vec<u8>, u32, u32) {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;

            // Rounded square background (radius 7.0)
            let cx = (fx - 16.0).abs() - 9.0;
            let cy = (fy - 16.0).abs() - 9.0;
            let outside = (cx.max(0.0).powi(2) + cy.max(0.0).powi(2)).sqrt() + cx.max(cy).min(0.0) - 6.0;

            if outside > 0.75 {
                continue;
            }

            let bg_alpha = (1.0 - (outside + 0.25).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            // Subtle Windows 11 blue gradient (#0078D4 -> #005FB8)
            let t = fy / size as f32;
            let mut r = 0.0_f32;
            let mut g = 126.0 - 24.0 * t;
            let mut b = 220.0 - 30.0 * t;

            // White bell silhouette in center
            let in_bell_dome = ((fx - 16.0) / 5.5).powi(2) + ((fy - 14.5) / 6.0).powi(2) <= 1.0
                && fy <= 17.5;
            let in_bell_skirt = fy >= 15.0
                && fy <= 21.0
                && (fx - 16.0).abs() <= 5.5 + (fy - 15.0) * 0.45;
            let in_bell_rim = fy >= 20.5 && fy <= 22.8 && (fx - 16.0).abs() <= 8.5;
            let in_clapper = ((fx - 16.0).powi(2) + (fy - 24.2).powi(2)) <= 2.1_f32.powi(2);

            if in_bell_dome || in_bell_skirt || in_bell_rim || in_clapper {
                r = 255.0;
                g = 255.0;
                b = 255.0;
            }

            let idx = ((y * size + x) * 4) as usize;
            rgba[idx] = r.round() as u8;
            rgba[idx + 1] = g.round() as u8;
            rgba[idx + 2] = b.round() as u8;
            rgba[idx + 3] = (bg_alpha * 255.0).round() as u8;
        }
    }

    (rgba, size, size)
}

pub fn create_tray(
    hwnd: isize,
    ctx: egui::Context,
    capture: Arc<CaptureHandle>,
    allow_quit: Arc<AtomicBool>,
    pause_changed_flag: Arc<AtomicBool>,
) -> Result<TrayController, String> {
    let menu = Menu::new();
    let open_item = MenuItem::with_id(MenuId::new(ID_OPEN), "Open NotiVault", true, None);
    let status_item = MenuItem::new("Capture: Starting...", false, None);
    let toggle_pause_item =
        MenuItem::with_id(MenuId::new(ID_TOGGLE_PAUSE), "Pause Capture", true, None);
    let quit_item = MenuItem::with_id(MenuId::new(ID_QUIT), "Quit", true, None);

    menu.append_items(&[
        &open_item,
        &status_item,
        &toggle_pause_item,
        &PredefinedMenuItem::separator(),
        &quit_item,
    ])
    .map_err(|e| format!("Failed building tray menu: {e}"))?;

    let (rgba, w, h) = generate_app_icon_rgba();
    let icon = Icon::from_rgba(rgba, w, h).map_err(|e| format!("Invalid tray icon: {e}"))?;

    let tray_icon = TrayIconBuilder::new()
        .with_menu(Box::new(menu))
        .with_tooltip("NotiVault — Windows 11 Notification History")
        .with_icon(icon)
        .with_menu_on_left_click(false)
        .build()
        .map_err(|e| format!("Failed creating tray icon: {e}"))?;

    // Thread 1: Tray icon left click / double-click wakes the window
    {
        let ctx_click = ctx.clone();
        thread::Builder::new()
            .name("notivault-tray-click".to_string())
            .spawn(move || {
                let rx = TrayIconEvent::receiver();
                while let Ok(event) = rx.recv() {
                    let should_open = matches!(
                        event,
                        TrayIconEvent::Click {
                            button: MouseButton::Left,
                            button_state: MouseButtonState::Up,
                            ..
                        } | TrayIconEvent::DoubleClick {
                            button: MouseButton::Left,
                            ..
                        }
                    );
                    if should_open {
                        show_and_focus_window(hwnd, &ctx_click);
                    }
                }
            })
            .map_err(|e| format!("Failed spawning tray click listener: {e}"))?;
    }

    // Thread 2: Tray context menu events
    {
        let ctx_menu = ctx.clone();
        thread::Builder::new()
            .name("notivault-tray-menu".to_string())
            .spawn(move || {
                let rx = MenuEvent::receiver();
                while let Ok(event) = rx.recv() {
                    match event.id.0.as_str() {
                        ID_OPEN => {
                            show_and_focus_window(hwnd, &ctx_menu);
                        }
                        ID_TOGGLE_PAUSE => {
                            let next_paused = !capture.is_paused();
                            capture.set_paused(next_paused);
                            pause_changed_flag.store(true, Ordering::Release);
                            ctx_menu.request_repaint();
                        }
                        ID_QUIT => {
                            request_clean_quit(hwnd, &allow_quit, &ctx_menu);
                            break;
                        }
                        _ => {}
                    }
                }
            })
            .map_err(|e| format!("Failed spawning tray menu listener: {e}"))?;
    }

    Ok(TrayController {
        _tray_icon: tray_icon,
        status_item,
        toggle_pause_item,
    })
}

pub fn extract_hwnd(cc: &eframe::CreationContext<'_>) -> isize {
    #[cfg(windows)]
    {
        if let Ok(handle) = cc.window_handle() {
            if let RawWindowHandle::Win32(win32) = handle.as_raw() {
                return win32.hwnd.get();
            }
        }
    }
    let _ = cc;
    0
}

#[cfg(windows)]
pub fn show_and_focus_window(hwnd: isize, ctx: &egui::Context) {
    use windows::Win32::Foundation::HWND;
    use windows::Win32::UI::WindowsAndMessaging::{
        SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };

    if hwnd != 0 {
        unsafe {
            let h = HWND(hwnd as *mut core::ffi::c_void);
            let _ = ShowWindow(h, SW_SHOW);
            let _ = ShowWindow(h, SW_RESTORE);
            let _ = SetForegroundWindow(h);
        }
    }
    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    ctx.request_repaint();
}

#[cfg(not(windows))]
pub fn show_and_focus_window(_hwnd: isize, ctx: &egui::Context) {
    ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
    ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
    ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
    ctx.request_repaint();
}

#[cfg(windows)]
pub fn request_clean_quit(hwnd: isize, allow_quit: &AtomicBool, ctx: &egui::Context) {
    use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
    use windows::Win32::UI::WindowsAndMessaging::{PostMessageW, WM_CLOSE};

    allow_quit.store(true, Ordering::SeqCst);
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    if hwnd != 0 {
        unsafe {
            let h = HWND(hwnd as *mut core::ffi::c_void);
            let _ = PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0));
        }
    }
    ctx.request_repaint();
}

#[cfg(not(windows))]
pub fn request_clean_quit(_hwnd: isize, allow_quit: &AtomicBool, ctx: &egui::Context) {
    allow_quit.store(true, Ordering::SeqCst);
    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
    ctx.request_repaint();
}
