use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// Generates a clean 32x32 RGBA Windows-11-style rounded badge icon with a white bell silhouette.
pub fn generate_app_icon_rgba() -> (Vec<u8>, u32, u32) {
    let size = 32u32;
    let mut rgba = vec![0u8; (size * size * 4) as usize];

    for y in 0..size {
        for x in 0..size {
            let fx = x as f32 + 0.5;
            let fy = y as f32 + 0.5;

            let cx = (fx - 16.0).abs() - 9.0;
            let cy = (fy - 16.0).abs() - 9.0;
            let outside =
                (cx.max(0.0).powi(2) + cy.max(0.0).powi(2)).sqrt() + cx.max(cy).min(0.0) - 6.0;

            if outside > 0.75 {
                continue;
            }

            let bg_alpha = (1.0 - (outside + 0.25).clamp(0.0, 1.0)).clamp(0.0, 1.0);
            let t = fy / size as f32;
            let mut r = 0.0_f32;
            let mut g = 126.0 - 24.0 * t;
            let mut b = 220.0 - 30.0 * t;

            let in_bell_dome =
                ((fx - 16.0) / 5.5).powi(2) + ((fy - 14.5) / 6.0).powi(2) <= 1.0 && fy <= 17.5;
            let in_bell_skirt =
                fy >= 15.0 && fy <= 21.0 && (fx - 16.0).abs() <= 5.5 + (fy - 15.0) * 0.45;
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
mod imp {
    use std::ffi::c_void;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{Arc, Mutex};

    use windows::core::{w, GUID, HSTRING, PCWSTR};
    use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
    use windows::Win32::Graphics::Gdi::{
        CreateBitmap, CreateDIBSection, DeleteObject, BITMAPINFO, BITMAPV5HEADER, BI_BITFIELDS,
        DIB_RGB_COLORS, HBITMAP, HDC, HGDIOBJ,
    };
    use windows::Win32::System::LibraryLoader::GetModuleHandleW;
    use windows::Win32::UI::Shell::{
        Shell_NotifyIconW, NIF_GUID, NIF_ICON, NIF_MESSAGE, NIF_TIP, NIM_ADD, NIM_DELETE,
        NOTIFYICONDATAW,
    };
    use windows::Win32::UI::WindowsAndMessaging::{
        AppendMenuW, CreateIconIndirect, CreatePopupMenu, CreateWindowExW, DefWindowProcW,
        DestroyIcon, DestroyMenu, DestroyWindow, GetCursorPos, GetWindowLongPtrW, PostMessageW,
        RegisterClassW, RegisterWindowMessageW, SetForegroundWindow, SetWindowLongPtrW,
        ShowWindow, TrackPopupMenu, CREATESTRUCTW, CW_USEDEFAULT, GWLP_USERDATA, HICON, HMENU,
        ICONINFO, MF_DISABLED, MF_GRAYED, MF_SEPARATOR, MF_STRING, SW_RESTORE, SW_SHOW, WM_APP,
        WM_CLOSE, WM_DESTROY, WM_ENDSESSION, WM_LBUTTONDBLCLK, WM_LBUTTONUP, WM_NCCREATE,
        WM_NULL, WM_RBUTTONUP, WNDCLASSW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_OVERLAPPED,
        TPM_NONOTIFY, TPM_RETURNCMD, TPM_RIGHTBUTTON,
    };

    use super::generate_app_icon_rgba;
    use crate::capture::CaptureHandle;
    use crate::model::Language;
    use crate::ui::i18n::tr;

    const TRAY_CALLBACK_MSG: u32 = WM_APP + 1;
    const TRAY_ICON_UID: u32 = 1;
    const NOTIVAULT_TRAY_GUID: GUID = GUID::from_u128(0x8c7f3b4a_5e21_4d92_a6b3_91f0c4e28d17);

    const IDM_OPEN: usize = 1001;
    const IDM_STATUS: usize = 1002;
    const IDM_TOGGLE_PAUSE: usize = 1003;
    const IDM_QUIT: usize = 1004;

    struct TrayState {
        app_hwnd: isize,
        ctx: egui::Context,
        capture: Arc<CaptureHandle>,
        allow_quit: Arc<AtomicBool>,
        dirty_flag: Arc<AtomicBool>,
        window_visible: Arc<AtomicBool>,
        hicon: HICON,
        status_text: Arc<Mutex<String>>,
        language: Arc<Mutex<Language>>,
        taskbar_created_msg: u32,
        removed: AtomicBool,
    }

    pub struct TrayController {
        tray_hwnd: HWND,
        status_text: Arc<Mutex<String>>,
        language: Arc<Mutex<Language>>,
        removed: bool,
    }

    impl TrayController {
        pub fn update_status(&self, status_label: &str, _paused: bool, lang: Language) {
            let s = tr(lang);
            if let Ok(mut guard) = self.status_text.lock() {
                *guard = s.tray_capture_line(status_label);
            }
            if let Ok(mut l) = self.language.lock() {
                *l = lang;
            }
        }

        pub fn remove(&mut self) {
            if self.removed {
                return;
            }
            self.removed = true;
            if !self.tray_hwnd.0.is_null() {
                unsafe {
                    remove_tray_icon(self.tray_hwnd);
                    let _ = DestroyWindow(self.tray_hwnd);
                }
                self.tray_hwnd = HWND(std::ptr::null_mut());
            }
        }
    }

    impl Drop for TrayController {
        fn drop(&mut self) {
            self.remove();
        }
    }

    pub fn create_tray(
        app_hwnd: isize,
        ctx: egui::Context,
        capture: Arc<CaptureHandle>,
        allow_quit: Arc<AtomicBool>,
        dirty_flag: Arc<AtomicBool>,
        window_visible: Arc<AtomicBool>,
        initial_lang: Language,
    ) -> Result<TrayController, String> {
        let (rgba, w, h) = generate_app_icon_rgba();
        let hicon = create_hicon_from_rgba(&rgba, w, h)?;

        let status_text = Arc::new(Mutex::new(tr(initial_lang).tray_capture_line("...")));
        let language = Arc::new(Mutex::new(initial_lang));
        let taskbar_created_msg = unsafe { RegisterWindowMessageW(w!("TaskbarCreated")) };
        let class_name = w!("NotiVaultTrayWnd");

        let hinstance = unsafe { GetModuleHandleW(None) }
            .map_err(|e| format!("GetModuleHandleW failed: {e}"))?;

        let wc = WNDCLASSW {
            lpfnWndProc: Some(tray_wnd_proc),
            hInstance: hinstance.into(),
            lpszClassName: class_name,
            ..Default::default()
        };
        unsafe {
            RegisterClassW(&wc);
        }

        let state = Box::new(TrayState {
            app_hwnd,
            ctx,
            capture,
            allow_quit,
            dirty_flag,
            window_visible,
            hicon,
            status_text: Arc::clone(&status_text),
            language: Arc::clone(&language),
            taskbar_created_msg,
            removed: AtomicBool::new(false),
        });
        let state_ptr = Box::into_raw(state);

        let tray_hwnd = unsafe {
            CreateWindowExW(
                WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
                class_name,
                w!("NotiVaultTray"),
                WS_OVERLAPPED,
                CW_USEDEFAULT,
                0,
                0,
                0,
                None,
                None,
                hinstance,
                Some(state_ptr.cast()),
            )
        }
        .map_err(|e| {
            unsafe {
                let state = Box::from_raw(state_ptr);
                let _ = DestroyIcon(state.hicon);
            }
            format!("CreateWindowExW for tray failed: {e}")
        })?;

        unsafe {
            // Purge any orphaned icon with our fixed GUID before registering.
            remove_tray_icon(tray_hwnd);
            if !add_tray_icon(tray_hwnd, hicon, "NotiVault — Windows 11 Notification History") {
                let _ = DestroyWindow(tray_hwnd);
                return Err("Shell_NotifyIconW(NIM_ADD) failed".to_string());
            }
        }

        Ok(TrayController {
            tray_hwnd,
            status_text,
            language,
            removed: false,
        })
    }

    pub fn show_and_focus_window(hwnd: isize, ctx: &egui::Context, window_visible: &AtomicBool) {
        window_visible.store(true, Ordering::Release);
        if hwnd != 0 {
            unsafe {
                let h = HWND(hwnd as *mut c_void);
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

    pub fn request_clean_quit(hwnd: isize, allow_quit: &AtomicBool, ctx: &egui::Context) {
        allow_quit.store(true, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        if hwnd != 0 {
            unsafe {
                let h = HWND(hwnd as *mut c_void);
                let _ = PostMessageW(h, WM_CLOSE, WPARAM(0), LPARAM(0));
            }
        }
        ctx.request_repaint();
    }

    fn build_nid(hwnd: HWND, hicon: Option<HICON>, tooltip: Option<&str>) -> NOTIFYICONDATAW {
        let mut nid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ICON_UID,
            guidItem: NOTIVAULT_TRAY_GUID,
            uFlags: NIF_GUID | NIF_MESSAGE,
            uCallbackMessage: TRAY_CALLBACK_MSG,
            ..Default::default()
        };

        if let Some(icon) = hicon {
            nid.uFlags |= NIF_ICON;
            nid.hIcon = icon;
        }

        if let Some(tip) = tooltip {
            nid.uFlags |= NIF_TIP;
            let wide: Vec<u16> = tip.encode_utf16().collect();
            let copy_len = wide.len().min(nid.szTip.len().saturating_sub(1));
            nid.szTip[..copy_len].copy_from_slice(&wide[..copy_len]);
        }

        nid
    }

    unsafe fn add_tray_icon(hwnd: HWND, hicon: HICON, tooltip: &str) -> bool {
        let nid = build_nid(hwnd, Some(hicon), Some(tooltip));
        Shell_NotifyIconW(NIM_ADD, &nid).as_bool()
    }

    unsafe fn remove_tray_icon(hwnd: HWND) {
        let nid_guid = NOTIFYICONDATAW {
            cbSize: std::mem::size_of::<NOTIFYICONDATAW>() as u32,
            hWnd: hwnd,
            uID: TRAY_ICON_UID,
            guidItem: NOTIVAULT_TRAY_GUID,
            uFlags: NIF_GUID,
            ..Default::default()
        };
        let _ = Shell_NotifyIconW(NIM_DELETE, &nid_guid);
    }

    unsafe extern "system" fn tray_wnd_proc(
        hwnd: HWND,
        msg: u32,
        wparam: WPARAM,
        lparam: LPARAM,
    ) -> LRESULT {
        if msg == WM_NCCREATE {
            let cs = &*(lparam.0 as *const CREATESTRUCTW);
            SetWindowLongPtrW(hwnd, GWLP_USERDATA, cs.lpCreateParams as isize);
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }

        let ptr = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as *mut TrayState;
        if ptr.is_null() {
            return DefWindowProcW(hwnd, msg, wparam, lparam);
        }
        let state = &*ptr;

        if msg == state.taskbar_created_msg && state.taskbar_created_msg != 0 {
            if !state.removed.load(Ordering::Relaxed) {
                remove_tray_icon(hwnd);
                let _ = add_tray_icon(
                    hwnd,
                    state.hicon,
                    "NotiVault — Windows 11 Notification History",
                );
            }
            return LRESULT(0);
        }

        match msg {
            TRAY_CALLBACK_MSG => {
                let mouse_msg = (lparam.0 as u32) & 0xFFFF;
                match mouse_msg {
                    WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
                        show_and_focus_window(state.app_hwnd, &state.ctx, &state.window_visible);
                    }
                    WM_RBUTTONUP => {
                        show_context_menu(hwnd, state);
                    }
                    _ => {}
                }
                return LRESULT(0);
            }
            WM_ENDSESSION => {
                state.removed.store(true, Ordering::Relaxed);
                remove_tray_icon(hwnd);
            }
            WM_DESTROY => {
                state.removed.store(true, Ordering::Relaxed);
                remove_tray_icon(hwnd);
                SetWindowLongPtrW(hwnd, GWLP_USERDATA, 0);
                let owned = Box::from_raw(ptr);
                let _ = DestroyIcon(owned.hicon);
                return LRESULT(0);
            }
            _ => {}
        }

        DefWindowProcW(hwnd, msg, wparam, lparam)
    }

    unsafe fn show_context_menu(tray_hwnd: HWND, state: &TrayState) {
        let Ok(menu): windows::core::Result<HMENU> = CreatePopupMenu() else {
            return;
        };

        let lang = state
            .language
            .lock()
            .map(|l| *l)
            .unwrap_or(Language::English);
        let s = tr(lang);

        let status_label = state
            .status_text
            .lock()
            .map(|st| st.clone())
            .unwrap_or_else(|_| s.tray_capture_line("Active"));
        let status_w = HSTRING::from(&status_label);
        let open_w = HSTRING::from(s.tray_open);
        let paused = state.capture.is_paused();
        let pause_w = HSTRING::from(if paused {
            s.btn_resume_capture
        } else {
            s.btn_pause_capture
        });
        let quit_w = HSTRING::from(s.tray_quit);

        let _ = AppendMenuW(menu, MF_STRING, IDM_OPEN, PCWSTR(open_w.as_ptr()));
        let _ = AppendMenuW(
            menu,
            MF_STRING | MF_GRAYED | MF_DISABLED,
            IDM_STATUS,
            PCWSTR(status_w.as_ptr()),
        );
        let _ = AppendMenuW(menu, MF_STRING, IDM_TOGGLE_PAUSE, PCWSTR(pause_w.as_ptr()));
        let _ = AppendMenuW(menu, MF_SEPARATOR, 0, PCWSTR::null());
        let _ = AppendMenuW(menu, MF_STRING, IDM_QUIT, PCWSTR(quit_w.as_ptr()));

        let mut pt = POINT::default();
        if GetCursorPos(&mut pt).is_ok() {
            let _ = SetForegroundWindow(tray_hwnd);
            let cmd = TrackPopupMenu(
                menu,
                TPM_RETURNCMD | TPM_RIGHTBUTTON | TPM_NONOTIFY,
                pt.x,
                pt.y,
                0,
                tray_hwnd,
                None,
            )
            .0 as usize;
            let _ = PostMessageW(tray_hwnd, WM_NULL, WPARAM(0), LPARAM(0));

            match cmd {
                IDM_OPEN => {
                    show_and_focus_window(state.app_hwnd, &state.ctx, &state.window_visible);
                }
                IDM_TOGGLE_PAUSE => {
                    state.capture.set_paused(!paused);
                    state.dirty_flag.store(true, Ordering::Release);
                    if state.window_visible.load(Ordering::Relaxed) {
                        state.ctx.request_repaint();
                    }
                }
                IDM_QUIT => {
                    state.removed.store(true, Ordering::Relaxed);
                    remove_tray_icon(tray_hwnd);
                    request_clean_quit(state.app_hwnd, &state.allow_quit, &state.ctx);
                }
                _ => {}
            }
        }

        let _ = DestroyMenu(menu);
    }

    fn create_hicon_from_rgba(rgba: &[u8], width: u32, height: u32) -> Result<HICON, String> {
        if rgba.len() != (width * height * 4) as usize {
            return Err("Invalid RGBA icon buffer length".to_string());
        }

        let header = BITMAPV5HEADER {
            bV5Size: std::mem::size_of::<BITMAPV5HEADER>() as u32,
            bV5Width: width as i32,
            bV5Height: -(height as i32), // top-down DIB
            bV5Planes: 1,
            bV5BitCount: 32,
            bV5Compression: BI_BITFIELDS,
            bV5RedMask: 0x00FF_0000,
            bV5GreenMask: 0x0000_FF00,
            bV5BlueMask: 0x0000_00FF,
            bV5AlphaMask: 0xFF00_0000,
            ..Default::default()
        };

        let mut bits: *mut c_void = std::ptr::null_mut();
        let color_bmp: HBITMAP = unsafe {
            CreateDIBSection(
                HDC(std::ptr::null_mut()),
                (&header as *const BITMAPV5HEADER).cast::<BITMAPINFO>(),
                DIB_RGB_COLORS,
                &mut bits,
                None,
                0,
            )
        }
        .map_err(|e| format!("CreateDIBSection failed: {e}"))?;

        if bits.is_null() {
            unsafe {
                let _ = DeleteObject(HGDIOBJ(color_bmp.0));
            }
            return Err("CreateDIBSection returned null pixel buffer".to_string());
        }

        unsafe {
            let dst = std::slice::from_raw_parts_mut(bits.cast::<u8>(), rgba.len());
            for (src_px, dst_px) in rgba.chunks_exact(4).zip(dst.chunks_exact_mut(4)) {
                // RGBA -> BGRA
                dst_px[0] = src_px[2];
                dst_px[1] = src_px[1];
                dst_px[2] = src_px[0];
                dst_px[3] = src_px[3];
            }
        }

        let mask_bmp = unsafe { CreateBitmap(width as i32, height as i32, 1, 1, None) };
        let icon_info = ICONINFO {
            fIcon: true.into(),
            xHotspot: 0,
            yHotspot: 0,
            hbmMask: mask_bmp,
            hbmColor: color_bmp,
        };

        let hicon = unsafe { CreateIconIndirect(&icon_info) };
        unsafe {
            let _ = DeleteObject(HGDIOBJ(color_bmp.0));
            let _ = DeleteObject(HGDIOBJ(mask_bmp.0));
        }

        hicon.map_err(|e| format!("CreateIconIndirect failed: {e}"))
    }
}

#[cfg(not(windows))]
mod imp {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;

    use crate::capture::CaptureHandle;
    use crate::model::Language;

    pub struct TrayController;

    impl TrayController {
        pub fn update_status(&self, _status_label: &str, _paused: bool, _lang: Language) {}
        pub fn remove(&mut self) {}
    }

    pub fn create_tray(
        _app_hwnd: isize,
        _ctx: egui::Context,
        _capture: Arc<CaptureHandle>,
        _allow_quit: Arc<AtomicBool>,
        _dirty_flag: Arc<AtomicBool>,
        _window_visible: Arc<AtomicBool>,
        _initial_lang: Language,
    ) -> Result<TrayController, String> {
        Ok(TrayController)
    }

    pub fn show_and_focus_window(_hwnd: isize, ctx: &egui::Context, window_visible: &AtomicBool) {
        window_visible.store(true, Ordering::Release);
        ctx.send_viewport_cmd(egui::ViewportCommand::Visible(true));
        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(false));
        ctx.send_viewport_cmd(egui::ViewportCommand::Focus);
        ctx.request_repaint();
    }

    pub fn request_clean_quit(_hwnd: isize, allow_quit: &AtomicBool, ctx: &egui::Context) {
        allow_quit.store(true, Ordering::SeqCst);
        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        ctx.request_repaint();
    }
}

pub use imp::{create_tray, request_clean_quit, show_and_focus_window, TrayController};
