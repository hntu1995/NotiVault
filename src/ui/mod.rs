pub mod feed;
pub mod settings;
pub mod theme;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{CornerRadius, Frame, Margin, RichText};

use crate::capture::{start_capture, CaptureHandle};
use crate::model::{
    AppSettings, AppSummary, IgnoredApp, NotificationRecord, QueryFilter,
};
use crate::store::{current_unix_ms, Store};
use crate::tray::{create_tray, extract_hwnd, TrayController};
use crate::ui::feed::{render_feed, render_sidebar, render_top_bar, FeedAction};
use crate::ui::settings::{render_settings, SettingsAction};
use crate::ui::theme::{
    apply_dwm_dark_titlebar, apply_win11_theme, configure_fonts, resolve_dark_mode, Palette,
};

pub struct NotiVaultApp {
    store: Arc<Mutex<Store>>,
    capture: Arc<CaptureHandle>,
    tray: Option<TrayController>,
    hwnd: isize,
    allow_quit: Arc<AtomicBool>,
    dirty_flag: Arc<AtomicBool>,

    settings: AppSettings,
    filter: QueryFilter,
    notifications: Vec<NotificationRecord>,
    app_summaries: Vec<AppSummary>,
    ignored_apps: Vec<IgnoredApp>,
    total_count: i64,
    pinned_count: i64,

    show_settings: bool,
    confirm_clear_unpinned: bool,
    palette: Palette,
    last_dark_applied: Option<bool>,
    toast_banner: Option<(String, Instant)>,
    last_tray_status: String,
}

impl NotiVaultApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        store: Store,
        allow_quit: Arc<AtomicBool>,
    ) -> Self {
        configure_fonts(&cc.egui_ctx);
        let hwnd = extract_hwnd(cc);

        let settings = store.load_settings().unwrap_or_default();
        let dark = resolve_dark_mode(settings.theme);
        apply_dwm_dark_titlebar(hwnd, dark);
        let palette = apply_win11_theme(&cc.egui_ctx, dark);

        let store = Arc::new(Mutex::new(store));
        let dirty_flag = Arc::new(AtomicBool::new(true));

        let capture = Arc::new(start_capture(
            Arc::clone(&store),
            cc.egui_ctx.clone(),
            Arc::clone(&dirty_flag),
            settings.capture_paused,
            settings.prefer_wpndb_fallback,
        ));

        let tray = create_tray(
            hwnd,
            cc.egui_ctx.clone(),
            Arc::clone(&capture),
            Arc::clone(&allow_quit),
            Arc::clone(&dirty_flag),
        )
        .ok();

        let mut app = Self {
            store,
            capture,
            tray,
            hwnd,
            allow_quit,
            dirty_flag,
            settings,
            filter: QueryFilter::default(),
            notifications: Vec::new(),
            app_summaries: Vec::new(),
            ignored_apps: Vec::new(),
            total_count: 0,
            pinned_count: 0,
            show_settings: false,
            confirm_clear_unpinned: false,
            palette,
            last_dark_applied: Some(dark),
            toast_banner: None,
            last_tray_status: String::new(),
        };
        app.reload_from_store();
        app.sync_tray_status();
        app
    }

    fn reload_from_store(&mut self) {
        if let Ok(guard) = self.store.lock() {
            if let Ok(rows) = guard.query_notifications(&self.filter) {
                self.notifications = rows;
            }
            if let Ok(apps) = guard.app_summaries() {
                self.app_summaries = apps;
            }
            if let Ok(ignored) = guard.list_ignored_apps() {
                self.ignored_apps = ignored;
            }
            if let Ok((total, pinned)) = guard.total_and_pinned_counts() {
                self.total_count = total;
                self.pinned_count = pinned;
            }
        }
        self.dirty_flag.store(false, Ordering::Release);
    }

    fn sync_theme(&mut self, ctx: &egui::Context) {
        let dark = resolve_dark_mode(self.settings.theme);
        if self.last_dark_applied != Some(dark) {
            self.palette = apply_win11_theme(ctx, dark);
            apply_dwm_dark_titlebar(self.hwnd, dark);
            self.last_dark_applied = Some(dark);
        }
    }

    fn sync_tray_status(&mut self) {
        let status = self.capture.current_status();
        let label = status.label();
        let paused = self.capture.is_paused();
        let key = format!("{label}|{paused}");
        if key != self.last_tray_status {
            if let Some(ref tray) = self.tray {
                tray.update_status(&label, paused);
            }
            self.last_tray_status = key;
        }

        if self.settings.capture_paused != paused {
            self.settings.capture_paused = paused;
            if let Ok(mut guard) = self.store.lock() {
                let _ = guard.save_settings(&self.settings);
            }
        }
    }

    fn show_banner(&mut self, msg: impl Into<String>) {
        self.toast_banner = Some((msg.into(), Instant::now() + Duration::from_secs(2)));
    }

    fn handle_feed_actions(&mut self, actions: Vec<FeedAction>) {
        for action in actions {
            match action {
                FeedAction::SearchChanged => {
                    self.reload_from_store();
                }
                FeedAction::SelectApp(app_id) => {
                    self.filter.app_id = app_id;
                    self.show_settings = false;
                    self.reload_from_store();
                }
                FeedAction::TogglePinnedOnly => {
                    self.filter.pinned_only = !self.filter.pinned_only;
                    self.show_settings = false;
                    self.reload_from_store();
                }
                FeedAction::RefreshNow => {
                    self.capture.trigger_refresh();
                    self.reload_from_store();
                    self.show_banner("Refreshed notification feed");
                }
                FeedAction::OpenSettings => {
                    self.show_settings = !self.show_settings;
                    self.confirm_clear_unpinned = false;
                }
                FeedAction::CopyNotification(id) => {
                    if let Some(item) = self.notifications.iter().find(|n| n.id == id) {
                        let text = if item.title.is_empty() {
                            item.body.clone()
                        } else if item.body.is_empty() {
                            item.title.clone()
                        } else {
                            format!("{}\n{}", item.title, item.body)
                        };
                        match arboard::Clipboard::new().and_then(|mut cb| cb.set_text(text)) {
                            Ok(()) => self.show_banner("Copied notification to clipboard"),
                            Err(e) => self.show_banner(format!("Clipboard error: {e}")),
                        }
                    }
                }
                FeedAction::TogglePin(id, pinned) => {
                    if let Ok(guard) = self.store.lock() {
                        let _ = guard.set_pinned(id, pinned);
                    }
                    self.reload_from_store();
                }
                FeedAction::IgnoreApp { app_id, app_name } => {
                    if let Ok(mut guard) = self.store.lock() {
                        let _ = guard.ignore_app(&app_id, &app_name, true);
                    }
                    if self.filter.app_id.as_deref() == Some(app_id.as_str()) {
                        self.filter.app_id = None;
                    }
                    self.reload_from_store();
                    self.show_banner(format!("Ignored {app_name}"));
                }
                FeedAction::DeleteNotification(id) => {
                    if let Ok(guard) = self.store.lock() {
                        let _ = guard.delete_notification(id);
                    }
                    self.reload_from_store();
                }
                FeedAction::EnableWpnDbFallback => {
                    self.settings.prefer_wpndb_fallback = true;
                    if let Ok(mut guard) = self.store.lock() {
                        let _ = guard.save_settings(&self.settings);
                    }
                    self.capture.enable_wpndb_fallback();
                    self.show_banner("Switched capture to WPN DB fallback");
                }
            }
        }
    }

    fn handle_settings_actions(&mut self, ctx: &egui::Context, actions: Vec<SettingsAction>) {
        for action in actions {
            match action {
                SettingsAction::UpdateSettings(next) => {
                    self.settings = next;
                    if let Ok(mut guard) = self.store.lock() {
                        let _ = guard.save_settings(&self.settings);
                    }
                    self.sync_theme(ctx);
                }
                SettingsAction::RunCleanupNow => {
                    let deleted = if let Ok(guard) = self.store.lock() {
                        guard
                            .run_retention_cleanup(current_unix_ms(), self.settings.retention_days)
                            .unwrap_or(0)
                    } else {
                        0
                    };
                    self.reload_from_store();
                    self.show_banner(format!("Cleanup removed {deleted} expired item(s)"));
                }
                SettingsAction::ClearUnpinned => {
                    let deleted = if let Ok(guard) = self.store.lock() {
                        guard.clear_unpinned().unwrap_or(0)
                    } else {
                        0
                    };
                    self.reload_from_store();
                    self.show_banner(format!("Cleared {deleted} unpinned item(s)"));
                }
                SettingsAction::UnignoreApp(app_id) => {
                    if let Ok(guard) = self.store.lock() {
                        let _ = guard.unignore_app(&app_id);
                    }
                    self.capture.trigger_refresh();
                    self.reload_from_store();
                    self.show_banner("Restored app to feed");
                }
                SettingsAction::TogglePause => {
                    let next_paused = !self.capture.is_paused();
                    self.capture.set_paused(next_paused);
                    self.settings.capture_paused = next_paused;
                    if let Ok(mut guard) = self.store.lock() {
                        let _ = guard.save_settings(&self.settings);
                    }
                    self.sync_tray_status();
                }
            }
        }
    }
}

impl eframe::App for NotiVaultApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        // Minimize to tray instead of quitting when user clicks X
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_quit.load(Ordering::SeqCst)
        {
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        if self.dirty_flag.load(Ordering::Acquire) {
            self.reload_from_store();
        }
        self.sync_tray_status();
        self.sync_theme(ctx);

        if let Some((_, expires_at)) = self.toast_banner {
            if Instant::now() >= expires_at {
                self.toast_banner = None;
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        }

        let pal = self.palette;
        let status = self.capture.current_status();

        let mut feed_actions = Vec::new();
        let mut settings_actions = Vec::new();

        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(pal.window_bg)
                    .inner_margin(Margin::symmetric(12, 10)),
            )
            .show(ctx, |ui| {
                feed_actions.extend(render_top_bar(
                    ui,
                    &pal,
                    &mut self.filter.search,
                    self.filter.pinned_only,
                    self.show_settings,
                    &status,
                ));
            });

        if let Some((ref msg, _)) = self.toast_banner {
            egui::TopBottomPanel::bottom("toast_banner")
                .frame(
                    Frame::new()
                        .fill(pal.card_bg)
                        .inner_margin(Margin::symmetric(12, 6)),
                )
                .show(ctx, |ui| {
                    ui.label(RichText::new(msg).size(12.5).color(pal.accent));
                });
        }

        egui::SidePanel::left("apps_sidebar")
            .resizable(true)
            .default_width(210.0)
            .min_width(170.0)
            .max_width(300.0)
            .frame(
                Frame::new()
                    .fill(pal.sidebar_bg)
                    .inner_margin(Margin::symmetric(10, 8)),
            )
            .show(ctx, |ui| {
                feed_actions.extend(render_sidebar(
                    ui,
                    &pal,
                    &self.filter.app_id,
                    self.filter.pinned_only,
                    self.total_count,
                    self.pinned_count,
                    &self.app_summaries,
                ));
            });

        egui::CentralPanel::default()
            .frame(
                Frame::new()
                    .fill(pal.window_bg)
                    .corner_radius(CornerRadius::ZERO)
                    .inner_margin(Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                if self.show_settings {
                    let db_path = self
                        .store
                        .lock()
                        .ok()
                        .and_then(|s| s.db_path().map(|p| p.display().to_string()))
                        .unwrap_or_else(|| "In-Memory".to_string());

                    settings_actions.extend(render_settings(
                        ui,
                        &pal,
                        &self.settings,
                        &self.ignored_apps,
                        &status,
                        self.capture.packaged,
                        &db_path,
                        self.total_count,
                        self.pinned_count,
                        &mut self.confirm_clear_unpinned,
                    ));
                } else {
                    let search_active = !self.filter.search.trim().is_empty()
                        || self.filter.app_id.is_some()
                        || self.filter.pinned_only;
                    feed_actions.extend(render_feed(
                        ui,
                        &pal,
                        &self.notifications,
                        search_active,
                    ));
                }
            });

        if !feed_actions.is_empty() {
            self.handle_feed_actions(feed_actions);
        }
        if !settings_actions.is_empty() {
            self.handle_settings_actions(ctx, settings_actions);
        }
    }
}
