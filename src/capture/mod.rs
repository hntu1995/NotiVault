pub mod winrt;
pub mod wpndb;
pub mod xml;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{mpsc, Arc, Mutex};
use std::thread;
use std::time::{Duration, Instant};

use crate::model::{CaptureSource, CaptureStatus};
use crate::store::{current_unix_ms, Store};

/// Handle controlling the background notification capture worker thread.
pub struct CaptureHandle {
    pub status: Arc<Mutex<CaptureStatus>>,
    pub paused: Arc<AtomicBool>,
    pub prefer_wpndb_fallback: Arc<AtomicBool>,
    pub packaged: bool,
    shutdown: Arc<AtomicBool>,
    wake_tx: mpsc::Sender<()>,
}

impl CaptureHandle {
    /// Creates an inert handle for offline demo/screenshot rendering without touching OS DBs.
    pub fn demo_static() -> Self {
        let (wake_tx, _wake_rx) = mpsc::channel();
        Self {
            status: Arc::new(Mutex::new(CaptureStatus::Active {
                source: CaptureSource::WpnDb,
            })),
            paused: Arc::new(AtomicBool::new(false)),
            prefer_wpndb_fallback: Arc::new(AtomicBool::new(false)),
            packaged: false,
            shutdown: Arc::new(AtomicBool::new(true)),
            wake_tx,
        }
    }

    pub fn current_status(&self) -> CaptureStatus {
        self.status
            .lock()
            .map(|s| s.clone())
            .unwrap_or_else(|_| CaptureStatus::Unavailable("Lock error".to_string()))
    }

    pub fn is_paused(&self) -> bool {
        self.paused.load(Ordering::Relaxed)
    }

    pub fn set_paused(&self, pause: bool) {
        self.paused.store(pause, Ordering::Relaxed);
        if let Ok(mut st) = self.status.lock() {
            match &*st {
                CaptureStatus::Active { source } if pause => {
                    *st = CaptureStatus::Paused { source: *source };
                }
                CaptureStatus::Paused { source } if !pause => {
                    *st = CaptureStatus::Active { source: *source };
                }
                _ => {}
            }
        }
        let _ = self.wake_tx.send(());
    }

    pub fn trigger_refresh(&self) {
        let _ = self.wake_tx.send(());
    }

    pub fn enable_wpndb_fallback(&self) {
        self.prefer_wpndb_fallback.store(true, Ordering::Relaxed);
        let _ = self.wake_tx.send(());
    }

    pub fn shutdown(&self) {
        self.shutdown.store(true, Ordering::Relaxed);
        let _ = self.wake_tx.send(());
    }
}

impl Drop for CaptureHandle {
    fn drop(&mut self) {
        self.shutdown();
    }
}

/// Starts the background capture coordinator thread.
pub fn start_capture(
    store: Arc<Mutex<Store>>,
    ctx: egui::Context,
    dirty_flag: Arc<AtomicBool>,
    window_visible: Arc<AtomicBool>,
    initial_paused: bool,
    initial_prefer_wpndb: bool,
) -> CaptureHandle {
    let packaged = winrt::has_package_identity();
    let initial_source = if packaged && !initial_prefer_wpndb {
        CaptureSource::WinRt
    } else {
        CaptureSource::WpnDb
    };
    let initial_status = if initial_paused {
        CaptureStatus::Paused {
            source: initial_source,
        }
    } else {
        CaptureStatus::Active {
            source: initial_source,
        }
    };

    let status = Arc::new(Mutex::new(initial_status));
    let paused = Arc::new(AtomicBool::new(initial_paused));
    let prefer_wpndb_fallback = Arc::new(AtomicBool::new(initial_prefer_wpndb));
    let shutdown = Arc::new(AtomicBool::new(false));
    let (wake_tx, wake_rx) = mpsc::channel::<()>();

    let thread_status = Arc::clone(&status);
    let thread_paused = Arc::clone(&paused);
    let thread_fallback = Arc::clone(&prefer_wpndb_fallback);
    let thread_shutdown = Arc::clone(&shutdown);

    thread::Builder::new()
        .name("notivault-capture".to_string())
        .spawn(move || {
            run_retention_once(&store, &dirty_flag, &window_visible, &ctx);
            let mut last_cleanup = Instant::now();

            // If MSIX-packaged and fallback not preferred, try official WinRT listener first.
            if packaged && !thread_fallback.load(Ordering::Relaxed) {
                set_status(
                    &thread_status,
                    if thread_paused.load(Ordering::Relaxed) {
                        CaptureStatus::Paused {
                            source: CaptureSource::WinRt,
                        }
                    } else {
                        CaptureStatus::Active {
                            source: CaptureSource::WinRt,
                        }
                    },
                );
                request_repaint_if_visible(&window_visible, &ctx);

                let mut on_batch = |items| {
                    persist_batch(&store, &dirty_flag, &window_visible, &ctx, items);
                };

                let outcome = winrt::run_winrt_loop(
                    &thread_shutdown,
                    &thread_paused,
                    &wake_rx,
                    &mut on_batch,
                );

                match outcome {
                    winrt::WinRtOutcome::Stopped => return,
                    winrt::WinRtOutcome::PermissionRequired => {
                        set_status(&thread_status, CaptureStatus::PermissionRequired);
                        request_repaint_if_visible(&window_visible, &ctx);
                        // Wait until user either shuts down or enables WPN DB fallback
                        while !thread_shutdown.load(Ordering::Relaxed)
                            && !thread_fallback.load(Ordering::Relaxed)
                        {
                            let _ = wake_rx.recv_timeout(Duration::from_secs(1));
                        }
                        if thread_shutdown.load(Ordering::Relaxed) {
                            return;
                        }
                    }
                    winrt::WinRtOutcome::Error(err) => {
                        set_status(
                            &thread_status,
                            CaptureStatus::Unavailable(format!("{err}; falling back to WPN DB")),
                        );
                        request_repaint_if_visible(&window_visible, &ctx);
                    }
                }
            }

            // WPN DB polling loop (default for unpackaged runs or fallback)
            run_wpndb_loop(
                &store,
                &ctx,
                &dirty_flag,
                &window_visible,
                &thread_status,
                &thread_paused,
                &thread_shutdown,
                &wake_rx,
                &mut last_cleanup,
            );
        })
        .expect("Failed to spawn capture thread");

    CaptureHandle {
        status,
        paused,
        prefer_wpndb_fallback,
        packaged,
        shutdown,
        wake_tx,
    }
}

#[allow(clippy::too_many_arguments)]
fn run_wpndb_loop(
    store: &Arc<Mutex<Store>>,
    ctx: &egui::Context,
    dirty_flag: &Arc<AtomicBool>,
    window_visible: &Arc<AtomicBool>,
    status: &Arc<Mutex<CaptureStatus>>,
    paused: &Arc<AtomicBool>,
    shutdown: &Arc<AtomicBool>,
    wake_rx: &mpsc::Receiver<()>,
    last_cleanup: &mut Instant,
) {
    let Some(db_path) = wpndb::default_wpndb_path() else {
        set_status(
            status,
            CaptureStatus::Unavailable("LOCALAPPDATA is not set".to_string()),
        );
        request_repaint_if_visible(window_visible, ctx);
        return;
    };

    let mut last_sig: Option<(u64, i64, u64, i64)> = None;
    let mut force_poll = true;

    while !shutdown.load(Ordering::Relaxed) {
        if last_cleanup.elapsed() >= Duration::from_secs(3600) {
            run_retention_once(store, dirty_flag, window_visible, ctx);
            *last_cleanup = Instant::now();
        }

        let is_paused = paused.load(Ordering::Relaxed);
        set_status(
            status,
            if is_paused {
                CaptureStatus::Paused {
                    source: CaptureSource::WpnDb,
                }
            } else {
                CaptureStatus::Active {
                    source: CaptureSource::WpnDb,
                }
            },
        );

        if !is_paused {
            let current_sig = wpndb::file_change_signature(&db_path);
            if force_poll || (current_sig.is_some() && current_sig != last_sig) {
                force_poll = false;
                match wpndb::read_wpndb_snapshot(&db_path) {
                    Ok(items) => {
                        last_sig = current_sig;
                        persist_batch(store, dirty_flag, window_visible, ctx, items);
                    }
                    Err(err) => {
                        // Missing file on fresh OS install or transient lock; keep retrying cleanly
                        if !db_path.exists() {
                            set_status(status, CaptureStatus::Unavailable(err));
                            request_repaint_if_visible(window_visible, ctx);
                        }
                    }
                }
            }
        }

        match wake_rx.recv_timeout(Duration::from_secs(2)) {
            Ok(()) => {
                while wake_rx.try_recv().is_ok() {}
                force_poll = true;
            }
            Err(mpsc::RecvTimeoutError::Timeout) => {}
            Err(mpsc::RecvTimeoutError::Disconnected) => break,
        }
    }
}

fn persist_batch(
    store: &Arc<Mutex<Store>>,
    dirty_flag: &Arc<AtomicBool>,
    window_visible: &Arc<AtomicBool>,
    ctx: &egui::Context,
    items: Vec<crate::model::RawNotification>,
) {
    if items.is_empty() {
        return;
    }
    if let Ok(mut guard) = store.lock() {
        if let Ok(inserted) = guard.insert_batch(&items) {
            if inserted > 0 {
                dirty_flag.store(true, Ordering::Release);
                request_repaint_if_visible(window_visible, ctx);
            }
        }
    }
}

fn run_retention_once(
    store: &Arc<Mutex<Store>>,
    dirty_flag: &Arc<AtomicBool>,
    window_visible: &Arc<AtomicBool>,
    ctx: &egui::Context,
) {
    if let Ok(guard) = store.lock() {
        if let Ok(settings) = guard.load_settings() {
            if let Ok(deleted) = guard.run_retention_cleanup(current_unix_ms(), settings.retention_days)
            {
                if deleted > 0 {
                    dirty_flag.store(true, Ordering::Release);
                    request_repaint_if_visible(window_visible, ctx);
                }
            }
        }
    }
}

fn request_repaint_if_visible(window_visible: &Arc<AtomicBool>, ctx: &egui::Context) {
    if window_visible.load(Ordering::Relaxed) {
        ctx.request_repaint();
    }
}

fn set_status(status: &Arc<Mutex<CaptureStatus>>, new_status: CaptureStatus) {
    if let Ok(mut guard) = status.lock() {
        *guard = new_status;
    }
}
