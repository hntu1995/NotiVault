#[cfg(windows)]
mod imp {
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::{mpsc, Arc};
    use std::time::Duration;

    use windows::core::{w, HSTRING, PWSTR};
    use windows::Foundation::TypedEventHandler;
    use windows::UI::Notifications::Management::{
        UserNotificationListener, UserNotificationListenerAccessStatus,
    };
    use windows::UI::Notifications::{
        KnownNotificationBindings, NotificationKinds, UserNotification,
        UserNotificationChangedEventArgs,
    };
    use windows::Win32::Foundation::{APPMODEL_ERROR_NO_PACKAGE, ERROR_INSUFFICIENT_BUFFER, ERROR_SUCCESS};
    use windows::Win32::Storage::Packaging::Appx::GetCurrentPackageFullName;
    use windows::Win32::System::WinRT::{RoInitialize, RoUninitialize, RO_INIT_MULTITHREADED};
    use windows::Win32::UI::Shell::ShellExecuteW;
    use windows::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

    use crate::capture::xml::{clean_aumid_display_name, filetime_to_unix_ms};
    use crate::model::{CaptureSource, RawNotification};

    pub enum WinRtOutcome {
        Stopped,
        PermissionRequired,
        Error(String),
    }

    pub fn has_package_identity() -> bool {
        let mut len: u32 = 0;
        let err = unsafe { GetCurrentPackageFullName(&mut len, PWSTR::null()) };
        if err == APPMODEL_ERROR_NO_PACKAGE {
            false
        } else {
            err == ERROR_SUCCESS || err == ERROR_INSUFFICIENT_BUFFER
        }
    }

    pub fn open_notification_privacy_settings() {
        unsafe {
            let _ = ShellExecuteW(
                None,
                w!("open"),
                w!("ms-settings:privacy-notifications"),
                None,
                None,
                SW_SHOWNORMAL,
            );
        }
    }

    pub fn run_winrt_loop(
        shutdown: &Arc<AtomicBool>,
        paused: &Arc<AtomicBool>,
        wake_rx: &mpsc::Receiver<()>,
        on_batch: &mut dyn FnMut(Vec<RawNotification>),
    ) -> WinRtOutcome {
        struct ComGuard;
        impl Drop for ComGuard {
            fn drop(&mut self) {
                unsafe { RoUninitialize() };
            }
        }

        if let Err(e) = unsafe { RoInitialize(RO_INIT_MULTITHREADED) } {
            return WinRtOutcome::Error(format!("RoInitialize failed: {e}"));
        }
        let _guard = ComGuard;

        let listener = match UserNotificationListener::Current() {
            Ok(l) => l,
            Err(e) => return WinRtOutcome::Error(format!("UserNotificationListener unavailable: {e}")),
        };

        let access = match listener.RequestAccessAsync().and_then(|op| op.get()) {
            Ok(status) => status,
            Err(e) => return WinRtOutcome::Error(format!("RequestAccessAsync failed: {e}")),
        };

        if access != UserNotificationListenerAccessStatus::Allowed {
            return WinRtOutcome::PermissionRequired;
        }

        let (evt_tx, evt_rx) = mpsc::channel::<()>();
        let handler = TypedEventHandler::<UserNotificationListener, UserNotificationChangedEventArgs>::new(
            move |_sender, _args| {
                let _ = evt_tx.send(());
                Ok(())
            },
        );
        let token = match listener.NotificationChanged(&handler) {
            Ok(tok) => Some(tok),
            Err(e) => return WinRtOutcome::Error(format!("NotificationChanged subscribe failed: {e}")),
        };

        // Initial pull
        if !paused.load(Ordering::Relaxed) {
            if let Ok(items) = fetch_all_toasts(&listener) {
                on_batch(items);
            }
        }

        while !shutdown.load(Ordering::Relaxed) {
            // Wait briefly for either WinRT notification event or coordinator wake signal
            let mut triggered = false;
            if evt_rx.recv_timeout(Duration::from_millis(500)).is_ok() {
                triggered = true;
                while evt_rx.try_recv().is_ok() {}
            }
            while wake_rx.try_recv().is_ok() {
                triggered = true;
            }

            if shutdown.load(Ordering::Relaxed) {
                break;
            }

            if triggered && !paused.load(Ordering::Relaxed) {
                if let Ok(items) = fetch_all_toasts(&listener) {
                    on_batch(items);
                }
            }
        }

        if let Some(tok) = token {
            let _ = listener.RemoveNotificationChanged(tok);
        }

        WinRtOutcome::Stopped
    }

    fn fetch_all_toasts(listener: &UserNotificationListener) -> windows::core::Result<Vec<RawNotification>> {
        let list = listener
            .GetNotificationsAsync(NotificationKinds::Toast)?
            .get()?;
        let count = list.Size()?;
        let mut out = Vec::with_capacity(count as usize);

        for idx in 0..count {
            if let Ok(notif) = list.GetAt(idx) {
                if let Some(raw) = extract_user_notification(&notif) {
                    out.push(raw);
                }
            }
        }
        Ok(out)
    }

    fn extract_user_notification(notif: &UserNotification) -> Option<RawNotification> {
        let (app_id, app_name) = match notif.AppInfo() {
            Ok(info) => {
                let aumid = info
                    .AppUserModelId()
                    .unwrap_or_else(|_| HSTRING::from("Unknown"))
                    .to_string();
                let display = info
                    .DisplayInfo()
                    .and_then(|d| d.DisplayName())
                    .map(|s| s.to_string())
                    .ok()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| clean_aumid_display_name(&aumid));
                (aumid, display)
            }
            Err(_) => ("Unknown".to_string(), "Unknown App".to_string()),
        };

        let received_at = notif
            .CreationTime()
            .map(|dt| filetime_to_unix_ms(dt.UniversalTime))
            .unwrap_or(0);

        let toast_generic = KnownNotificationBindings::ToastGeneric().ok()?;
        let binding = notif.Notification().ok()?.Visual().ok()?.GetBinding(&toast_generic).ok()?;
        let text_elems = binding.GetTextElements().ok()?;
        let len = text_elems.Size().ok()?;

        let mut lines = Vec::new();
        for i in 0..len {
            if let Ok(elem) = text_elems.GetAt(i) {
                if let Ok(txt) = elem.Text() {
                    let s = txt.to_string().trim().to_string();
                    if !s.is_empty() {
                        lines.push(s);
                    }
                }
            }
        }

        if lines.is_empty() {
            return None;
        }

        let mut iter = lines.into_iter();
        let title = iter.next().unwrap_or_default();
        let body = iter.collect::<Vec<_>>().join("\n");

        Some(RawNotification {
            app_id,
            app_name,
            title,
            body,
            received_at,
            source: CaptureSource::WinRt,
        })
    }
}

#[cfg(not(windows))]
mod imp {
    use std::sync::atomic::AtomicBool;
    use std::sync::{mpsc, Arc};

    use crate::model::RawNotification;

    pub enum WinRtOutcome {
        Stopped,
        PermissionRequired,
        Error(String),
    }

    pub fn has_package_identity() -> bool {
        false
    }

    pub fn open_notification_privacy_settings() {}

    pub fn run_winrt_loop(
        _shutdown: &Arc<AtomicBool>,
        _paused: &Arc<AtomicBool>,
        _wake_rx: &mpsc::Receiver<()>,
        _on_batch: &mut dyn FnMut(Vec<RawNotification>),
    ) -> WinRtOutcome {
        WinRtOutcome::Error("WinRT is only supported on Windows".to_string())
    }
}

pub use imp::{has_package_identity, open_notification_privacy_settings, run_winrt_loop, WinRtOutcome};
