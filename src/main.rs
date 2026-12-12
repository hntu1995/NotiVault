#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::path::PathBuf;
use std::sync::atomic::AtomicBool;
use std::sync::Arc;

use notivault::capture::{winrt, wpndb};
use notivault::store::Store;
use notivault::tray::generate_app_icon_rgba;
use notivault::ui::NotiVaultApp;

fn main() -> eframe::Result<()> {
    if std::env::args().any(|a| a == "--self-check") {
        let code = run_self_check();
        std::process::exit(code);
    }

    let args: Vec<String> = std::env::args().collect();
    if let Some(pos) = args.iter().position(|a| a == "--demo-screenshots") {
        let out_dir = args
            .get(pos + 1)
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("docs/images"));
        let allow_quit = Arc::new(AtomicBool::new(false));
        let (icon_rgba, icon_w, icon_h) = generate_app_icon_rgba();
        let viewport = egui::ViewportBuilder::default()
            .with_title("NotiVault")
            .with_inner_size([1080.0, 720.0])
            .with_min_inner_size([680.0, 460.0])
            .with_icon(egui::IconData {
                rgba: icon_rgba,
                width: icon_w,
                height: icon_h,
            });
        let options = eframe::NativeOptions {
            viewport,
            ..Default::default()
        };
        return eframe::run_native(
            "NotiVault",
            options,
            Box::new(move |cc| {
                Ok(Box::new(NotiVaultApp::new_demo_screenshotter(
                    cc, out_dir, allow_quit,
                )))
            }),
        );
    }

    #[cfg(windows)]
    let _instance_guard = match acquire_single_instance() {
        Some(guard) => guard,
        None => {
            focus_existing_window();
            return Ok(());
        }
    };

    let store = Store::open_default().expect("Failed to open NotiVault SQLite database");
    let allow_quit = Arc::new(AtomicBool::new(false));

    let (icon_rgba, icon_w, icon_h) = generate_app_icon_rgba();
    let viewport = egui::ViewportBuilder::default()
        .with_title("NotiVault")
        .with_inner_size([980.0, 680.0])
        .with_min_inner_size([680.0, 460.0])
        .with_icon(egui::IconData {
            rgba: icon_rgba,
            width: icon_w,
            height: icon_h,
        });

    let options = eframe::NativeOptions {
        viewport,
        ..Default::default()
    };

    eframe::run_native(
        "NotiVault",
        options,
        Box::new(move |cc| Ok(Box::new(NotiVaultApp::new(cc, store, allow_quit)))),
    )
}

fn run_self_check() -> i32 {
    let packaged = winrt::has_package_identity();
    println!("package_identity={packaged}");

    match Store::open_default() {
        Ok(store) => {
            let (total, pinned) = store.total_and_pinned_counts().unwrap_or((0, 0));
            println!(
                "store_ok=true path={} total={} pinned={}",
                store
                    .db_path()
                    .map(|p| p.display().to_string())
                    .unwrap_or_default(),
                total,
                pinned
            );
        }
        Err(e) => {
            eprintln!("store_ok=false err={e}");
            return 1;
        }
    }

    if let Some(wpn_path) = wpndb::default_wpndb_path() {
        if wpn_path.exists() {
            match wpndb::read_wpndb_snapshot(&wpn_path) {
                Ok(items) => println!("wpndb_snapshot_ok=true parsed_toasts={}", items.len()),
                Err(e) => {
                    eprintln!("wpndb_snapshot_ok=false err={e}");
                    return 1;
                }
            }
        } else {
            println!("wpndb_present=false");
        }
    }

    0
}

#[cfg(windows)]
struct SingleInstanceGuard(windows::Win32::Foundation::HANDLE);

#[cfg(windows)]
impl Drop for SingleInstanceGuard {
    fn drop(&mut self) {
        unsafe {
            let _ = windows::Win32::Foundation::CloseHandle(self.0);
        }
    }
}

#[cfg(windows)]
fn acquire_single_instance() -> Option<SingleInstanceGuard> {
    use windows::core::w;
    use windows::Win32::Foundation::{GetLastError, ERROR_ALREADY_EXISTS};
    use windows::Win32::System::Threading::CreateMutexW;

    unsafe {
        let handle = CreateMutexW(None, false, w!("Local\\NotiVaultSingleInstance")).ok()?;
        if GetLastError() == ERROR_ALREADY_EXISTS {
            let _ = windows::Win32::Foundation::CloseHandle(handle);
            None
        } else {
            Some(SingleInstanceGuard(handle))
        }
    }
}

#[cfg(windows)]
fn focus_existing_window() {
    use windows::core::w;
    use windows::Win32::UI::WindowsAndMessaging::{
        FindWindowW, SetForegroundWindow, ShowWindow, SW_RESTORE, SW_SHOW,
    };

    unsafe {
        if let Ok(hwnd) = FindWindowW(None, w!("NotiVault")) {
            if !hwnd.0.is_null() {
                let _ = ShowWindow(hwnd, SW_SHOW);
                let _ = ShowWindow(hwnd, SW_RESTORE);
                let _ = SetForegroundWindow(hwnd);
            }
        }
    }
}
