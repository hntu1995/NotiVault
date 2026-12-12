pub mod feed;
pub mod guide;
pub mod i18n;
pub mod settings;
pub mod theme;

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, Mutex};
use std::time::{Duration, Instant};

use egui::{CornerRadius, Frame, Margin, RichText};

use crate::capture::{start_capture, CaptureHandle};
use crate::model::{
    AccentPreset, AppSettings, AppSummary, IgnoredApp, NotificationRecord, QueryFilter,
};
use crate::store::{current_unix_ms, Store};
use crate::tray::{create_tray, extract_hwnd, TrayController};
use crate::ui::feed::{render_feed, render_sidebar, render_top_bar, FeedAction};
use crate::ui::guide::{render_guide, GuideAction, GuideState};
use crate::ui::i18n::tr;
use crate::ui::settings::{render_settings, SettingsAction};
use crate::ui::theme::{
    apply_dwm_dark_titlebar, apply_win11_theme, configure_fonts, resolve_dark_mode, Palette,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ActiveView {
    Feed,
    Settings,
    Guide,
}

pub struct NotiVaultApp {
    store: Arc<Mutex<Store>>,
    capture: Arc<CaptureHandle>,
    tray: Option<TrayController>,
    hwnd: isize,
    allow_quit: Arc<AtomicBool>,
    dirty_flag: Arc<AtomicBool>,
    window_visible: Arc<AtomicBool>,

    settings: AppSettings,
    filter: QueryFilter,
    notifications: Vec<NotificationRecord>,
    app_summaries: Vec<AppSummary>,
    ignored_apps: Vec<IgnoredApp>,
    total_count: i64,
    pinned_count: i64,

    active_view: ActiveView,
    guide_state: GuideState,
    confirm_clear_unpinned: bool,
    palette: Palette,
    last_theme_key: Option<(bool, AccentPreset)>,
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
        let palette = apply_win11_theme(&cc.egui_ctx, dark, settings.accent);

        let store = Arc::new(Mutex::new(store));
        let dirty_flag = Arc::new(AtomicBool::new(true));
        let window_visible = Arc::new(AtomicBool::new(true));

        let capture = Arc::new(start_capture(
            Arc::clone(&store),
            cc.egui_ctx.clone(),
            Arc::clone(&dirty_flag),
            Arc::clone(&window_visible),
            settings.capture_paused,
            settings.prefer_wpndb_fallback,
        ));

        let tray = create_tray(
            hwnd,
            cc.egui_ctx.clone(),
            Arc::clone(&capture),
            Arc::clone(&allow_quit),
            Arc::clone(&dirty_flag),
            Arc::clone(&window_visible),
            settings.language,
        )
        .ok();

        let initial_view = if settings.onboarding_seen {
            ActiveView::Feed
        } else {
            ActiveView::Guide
        };

        let mut app = Self {
            store,
            capture,
            tray,
            hwnd,
            allow_quit,
            dirty_flag,
            window_visible,
            last_theme_key: Some((dark, settings.accent)),
            settings,
            filter: QueryFilter::default(),
            notifications: Vec::new(),
            app_summaries: Vec::new(),
            ignored_apps: Vec::new(),
            total_count: 0,
            pinned_count: 0,
            active_view: initial_view,
            guide_state: GuideState::default(),
            confirm_clear_unpinned: false,
            palette,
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
        let key = (dark, self.settings.accent);
        if self.last_theme_key != Some(key) {
            self.palette = apply_win11_theme(ctx, dark, self.settings.accent);
            apply_dwm_dark_titlebar(self.hwnd, dark);
            self.last_theme_key = Some(key);
        }
    }

    fn sync_tray_status(&mut self) {
        let s = tr(self.settings.language);
        let status = self.capture.current_status();
        let label = s.status_label(&status);
        let paused = self.capture.is_paused();
        let key = format!("{label}|{paused}|{}", self.settings.language.as_str());
        if key != self.last_tray_status {
            if let Some(ref tray) = self.tray {
                tray.update_status(&label, paused, self.settings.language);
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

    fn save_current_settings(&mut self) {
        if let Ok(mut guard) = self.store.lock() {
            let _ = guard.save_settings(&self.settings);
        }
    }

    fn handle_feed_actions(&mut self, actions: Vec<FeedAction>) {
        let s = tr(self.settings.language);
        for action in actions {
            match action {
                FeedAction::SearchChanged => {
                    self.active_view = ActiveView::Feed;
                    self.reload_from_store();
                }
                FeedAction::SelectApp(app_id) => {
                    self.filter.app_id = app_id;
                    self.active_view = ActiveView::Feed;
                    self.reload_from_store();
                }
                FeedAction::TogglePinnedOnly => {
                    self.filter.pinned_only = !self.filter.pinned_only;
                    self.active_view = ActiveView::Feed;
                    self.reload_from_store();
                }
                FeedAction::ClearFilters => {
                    self.filter.search.clear();
                    self.filter.app_id = None;
                    self.filter.pinned_only = false;
                    self.active_view = ActiveView::Feed;
                    self.reload_from_store();
                }
                FeedAction::RefreshNow => {
                    self.capture.trigger_refresh();
                    self.reload_from_store();
                    self.show_banner(s.toast_refreshed);
                }
                FeedAction::OpenSettings => {
                    self.active_view = if self.active_view == ActiveView::Settings {
                        ActiveView::Feed
                    } else {
                        ActiveView::Settings
                    };
                    self.confirm_clear_unpinned = false;
                }
                FeedAction::OpenGuide => {
                    if self.active_view == ActiveView::Guide {
                        self.active_view = ActiveView::Feed;
                    } else {
                        self.guide_state.step = 0;
                        self.active_view = ActiveView::Guide;
                    }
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
                            Ok(()) => self.show_banner(s.toast_copied),
                            Err(e) => self.show_banner(s.clipboard_error(&e.to_string())),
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
                    self.show_banner(s.ignored_app_toast(&app_name));
                }
                FeedAction::DeleteNotification(id) => {
                    if let Ok(guard) = self.store.lock() {
                        let _ = guard.delete_notification(id);
                    }
                    self.reload_from_store();
                }
                FeedAction::EnableWpnDbFallback => {
                    self.settings.prefer_wpndb_fallback = true;
                    self.save_current_settings();
                    self.capture.enable_wpndb_fallback();
                    self.show_banner(s.toast_wpndb_switched);
                }
            }
        }
    }

    fn handle_settings_actions(&mut self, ctx: &egui::Context, actions: Vec<SettingsAction>) {
        for action in actions {
            match action {
                SettingsAction::UpdateSettings(next) => {
                    self.settings = next;
                    self.save_current_settings();
                    self.sync_theme(ctx);
                    self.sync_tray_status();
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
                    let s = tr(self.settings.language);
                    self.show_banner(s.cleanup_removed(deleted));
                }
                SettingsAction::ClearUnpinned => {
                    let deleted = if let Ok(guard) = self.store.lock() {
                        guard.clear_unpinned().unwrap_or(0)
                    } else {
                        0
                    };
                    self.reload_from_store();
                    let s = tr(self.settings.language);
                    self.show_banner(s.cleared_unpinned(deleted));
                }
                SettingsAction::UnignoreApp(app_id) => {
                    if let Ok(guard) = self.store.lock() {
                        let _ = guard.unignore_app(&app_id);
                    }
                    self.capture.trigger_refresh();
                    self.reload_from_store();
                    let s = tr(self.settings.language);
                    self.show_banner(s.toast_restored_app);
                }
                SettingsAction::TogglePause => {
                    let next_paused = !self.capture.is_paused();
                    self.capture.set_paused(next_paused);
                    self.settings.capture_paused = next_paused;
                    self.save_current_settings();
                    self.sync_tray_status();
                }
                SettingsAction::OpenGuide => {
                    self.guide_state.step = 0;
                    self.active_view = ActiveView::Guide;
                }
            }
        }
    }

    fn handle_guide_actions(&mut self, ctx: &egui::Context, actions: Vec<GuideAction>) {
        for action in actions {
            match action {
                GuideAction::Close => {
                    self.settings.onboarding_seen = true;
                    self.save_current_settings();
                    self.active_view = ActiveView::Feed;
                }
                GuideAction::UpdateTheme(mode) => {
                    self.settings.theme = mode;
                    self.save_current_settings();
                    self.sync_theme(ctx);
                }
                GuideAction::UpdateAccent(preset) => {
                    self.settings.accent = preset;
                    self.save_current_settings();
                    self.sync_theme(ctx);
                }
                GuideAction::UpdateLanguage(lang) => {
                    self.settings.language = lang;
                    self.save_current_settings();
                    self.sync_tray_status();
                }
            }
        }
    }
}

impl eframe::App for NotiVaultApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if ctx.input(|i| i.viewport().close_requested())
            && !self.allow_quit.load(Ordering::SeqCst)
        {
            self.window_visible.store(false, Ordering::Release);
            ctx.send_viewport_cmd(egui::ViewportCommand::CancelClose);
            ctx.send_viewport_cmd(egui::ViewportCommand::Visible(false));
        }

        if ctx.input(|i| i.viewport().focused.unwrap_or(false)) {
            self.window_visible.store(true, Ordering::Relaxed);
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
        let lang = self.settings.language;
        let status = self.capture.current_status();

        let mut feed_actions = Vec::new();
        let mut settings_actions = Vec::new();
        let mut guide_actions = Vec::new();

        egui::TopBottomPanel::top("top_bar")
            .frame(
                Frame::new()
                    .fill(pal.header_bg)
                    .inner_margin(Margin::symmetric(14, 10)),
            )
            .show(ctx, |ui| {
                feed_actions.extend(render_top_bar(
                    ui,
                    &pal,
                    lang,
                    &mut self.filter.search,
                    self.active_view == ActiveView::Settings,
                    self.active_view == ActiveView::Guide,
                    &status,
                ));
            });

        if let Some((ref msg, _)) = self.toast_banner {
            egui::TopBottomPanel::bottom("toast_banner")
                .frame(
                    Frame::new()
                        .fill(pal.accent_soft)
                        .inner_margin(Margin::symmetric(14, 6)),
                )
                .show(ctx, |ui| {
                    ui.label(RichText::new(msg).size(12.5).strong().color(pal.accent));
                });
        }

        egui::SidePanel::left("apps_sidebar")
            .resizable(true)
            .default_width(225.0)
            .min_width(180.0)
            .max_width(310.0)
            .frame(
                Frame::new()
                    .fill(pal.sidebar_bg)
                    .inner_margin(Margin::symmetric(10, 8)),
            )
            .show(ctx, |ui| {
                feed_actions.extend(render_sidebar(
                    ui,
                    &pal,
                    lang,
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
                    .inner_margin(Margin::symmetric(16, 12)),
            )
            .show(ctx, |ui| match self.active_view {
                ActiveView::Guide => {
                    guide_actions.extend(render_guide(
                        ui,
                        &pal,
                        &mut self.guide_state,
                        &self.settings,
                        &status,
                        self.capture.packaged,
                    ));
                }
                ActiveView::Settings => {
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
                }
                ActiveView::Feed => {
                    let search_active = !self.filter.search.trim().is_empty()
                        || self.filter.app_id.is_some()
                        || self.filter.pinned_only;
                    feed_actions.extend(render_feed(
                        ui,
                        &pal,
                        lang,
                        &self.notifications,
                        self.total_count,
                        self.pinned_count,
                        self.app_summaries.len(),
                        self.filter.pinned_only,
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
        if !guide_actions.is_empty() {
            self.handle_guide_actions(ctx, guide_actions);
        }
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.capture.shutdown();
        if let Some(mut tray) = self.tray.take() {
            tray.remove();
        }
    }
}
