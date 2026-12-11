use chrono::{DateTime, Local, NaiveDate, TimeZone};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Ui};

use crate::capture::winrt::open_notification_privacy_settings;
use crate::model::{AppSummary, CaptureStatus, NotificationRecord};
use crate::ui::theme::Palette;

pub enum FeedAction {
    SearchChanged,
    SelectApp(Option<String>),
    TogglePinnedOnly,
    RefreshNow,
    OpenSettings,
    CopyNotification(i64),
    TogglePin(i64, bool),
    IgnoreApp { app_id: String, app_name: String },
    DeleteNotification(i64),
    EnableWpnDbFallback,
}

#[allow(clippy::too_many_arguments)]
pub fn render_top_bar(
    ui: &mut Ui,
    pal: &Palette,
    search_text: &mut String,
    pinned_only: bool,
    show_settings: bool,
    status: &CaptureStatus,
) -> Vec<FeedAction> {
    let mut actions = Vec::new();

    ui.horizontal(|ui| {
        ui.label(
            RichText::new("NotiVault")
                .size(18.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(6.0);

        // Search box
        let search_resp = ui.add(
            egui::TextEdit::singleline(search_text)
                .desired_width((ui.available_width() - 360.0).max(160.0))
                .hint_text("Search title, message, or app..."),
        );
        if search_resp.changed() {
            actions.push(FeedAction::SearchChanged);
        }

        if !search_text.is_empty() && ui.small_button("Clear").clicked() {
            search_text.clear();
            actions.push(FeedAction::SearchChanged);
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let settings_label = if show_settings { "Feed" } else { "Settings" };
            if ui.selectable_label(show_settings, settings_label).clicked() {
                actions.push(FeedAction::OpenSettings);
            }

            if ui.button("Refresh").clicked() {
                actions.push(FeedAction::RefreshNow);
            }

            if ui.selectable_label(pinned_only, "Pinned").clicked() {
                actions.push(FeedAction::TogglePinnedOnly);
            }

            // Live capture status badge
            let (pill_text, pill_color) = match status {
                CaptureStatus::Active { source } => (source.display_label().to_string(), pal.success),
                CaptureStatus::Paused { .. } => ("Paused".to_string(), pal.warning),
                CaptureStatus::PermissionRequired => ("Permission Needed".to_string(), pal.warning),
                CaptureStatus::Unavailable(_) => ("Unavailable".to_string(), pal.danger),
            };

            Frame::new()
                .fill(pal.badge_bg)
                .corner_radius(CornerRadius::same(10))
                .inner_margin(Margin::symmetric(8, 3))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.colored_label(pill_color, "●");
                        ui.label(RichText::new(pill_text).size(12.0).color(pal.text_primary));
                    });
                });
        });
    });

    if matches!(status, CaptureStatus::PermissionRequired) {
        ui.add_space(6.0);
        Frame::new()
            .fill(pal.card_bg)
            .stroke(Stroke::new(1.0_f32, pal.warning))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(
                            "Windows Notification Access is off for this MSIX package.",
                        )
                        .color(pal.text_primary),
                    );
                    if ui.button("Open Windows Notification Settings").clicked() {
                        open_notification_privacy_settings();
                    }
                    if ui.button("Use WPN DB Fallback").clicked() {
                        actions.push(FeedAction::EnableWpnDbFallback);
                    }
                });
            });
    }

    actions
}

pub fn render_sidebar(
    ui: &mut Ui,
    pal: &Palette,
    selected_app: &Option<String>,
    pinned_only: bool,
    total_count: i64,
    pinned_count: i64,
    app_summaries: &[AppSummary],
) -> Vec<FeedAction> {
    let mut actions = Vec::new();

    ui.add_space(4.0);
    let all_selected = selected_app.is_none() && !pinned_only;
    if sidebar_row(ui, pal, "All Notifications", total_count, all_selected) {
        actions.push(FeedAction::SelectApp(None));
        if pinned_only {
            actions.push(FeedAction::TogglePinnedOnly);
        }
    }

    let pin_selected = selected_app.is_none() && pinned_only;
    if sidebar_row(ui, pal, "Pinned", pinned_count, pin_selected) {
        if selected_app.is_some() {
            actions.push(FeedAction::SelectApp(None));
        }
        if !pinned_only {
            actions.push(FeedAction::TogglePinnedOnly);
        }
    }

    ui.add_space(8.0);
    ui.separator();
    ui.add_space(4.0);
    ui.label(
        RichText::new("APPS")
            .size(11.0)
            .strong()
            .color(pal.text_secondary),
    );
    ui.add_space(4.0);

    egui::ScrollArea::vertical()
        .id_salt("sidebar_apps")
        .show(ui, |ui| {
            if app_summaries.is_empty() {
                ui.label(
                    RichText::new("No apps captured yet")
                        .size(12.0)
                        .color(pal.text_secondary),
                );
            }
            for app in app_summaries {
                let is_selected = selected_app.as_deref() == Some(app.app_id.as_str());
                if sidebar_row(ui, pal, &app.app_name, app.count, is_selected) {
                    if is_selected {
                        actions.push(FeedAction::SelectApp(None));
                    } else {
                        actions.push(FeedAction::SelectApp(Some(app.app_id.clone())));
                    }
                }
            }
        });

    actions
}

fn sidebar_row(ui: &mut Ui, pal: &Palette, label: &str, count: i64, selected: bool) -> bool {
    let desired_size = egui::vec2(ui.available_width(), 28.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if selected {
            pal.accent.gamma_multiply(if pal.dark { 0.22 } else { 0.14 })
        } else if response.hovered() {
            pal.badge_bg
        } else {
            Color32::TRANSPARENT
        };

        if bg != Color32::TRANSPARENT {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(6), bg);
        }

        if selected {
            let bar = egui::Rect::from_min_size(
                egui::pos2(rect.left() + 2.0, rect.top() + 5.0),
                egui::vec2(3.0, rect.height() - 10.0),
            );
            ui.painter().rect_filled(bar, CornerRadius::same(2), pal.accent);
        }

        let text_color = if selected {
            pal.text_primary
        } else {
            pal.text_primary
        };

        let count_str = count.to_string();
        let count_galley = ui.painter().layout_no_wrap(
            count_str,
            egui::FontId::proportional(11.5),
            pal.text_secondary,
        );
        let max_label_width = (rect.width() - count_galley.size().x - 24.0).max(20.0);

        let mut clipped_label = label.to_string();
        let mut label_galley = ui.painter().layout_no_wrap(
            clipped_label.clone(),
            egui::FontId::proportional(13.0),
            text_color,
        );
        if label_galley.size().x > max_label_width {
            while clipped_label.len() > 1 {
                clipped_label.pop();
                let candidate = format!("{clipped_label}…");
                let g = ui.painter().layout_no_wrap(
                    candidate,
                    egui::FontId::proportional(13.0),
                    text_color,
                );
                if g.size().x <= max_label_width {
                    label_galley = g;
                    break;
                }
            }
        }

        ui.painter().galley(
            egui::pos2(
                rect.left() + 10.0,
                rect.center().y - label_galley.size().y * 0.5,
            ),
            label_galley,
            text_color,
        );
        ui.painter().galley(
            egui::pos2(
                rect.right() - count_galley.size().x - 8.0,
                rect.center().y - count_galley.size().y * 0.5,
            ),
            count_galley,
            pal.text_secondary,
        );
    }

    response.clicked()
}

pub fn render_feed(
    ui: &mut Ui,
    pal: &Palette,
    notifications: &[NotificationRecord],
    search_active: bool,
) -> Vec<FeedAction> {
    let mut actions = Vec::new();

    if notifications.is_empty() {
        ui.centered_and_justified(|ui| {
            let msg = if search_active {
                "No notifications match the current search or filter."
            } else {
                "No notifications captured yet.\nNew Windows 11 notifications will appear here automatically."
            };
            ui.label(RichText::new(msg).size(14.0).color(pal.text_secondary));
        });
        return actions;
    }

    let today = Local::now().date_naive();
    let yesterday = today.pred_opt();

    egui::ScrollArea::vertical()
        .id_salt("notification_feed")
        .auto_shrink([false, false])
        .show(ui, |ui| {
            let mut current_group: Option<NaiveDate> = None;

            for item in notifications {
                let local_dt = local_datetime(item.received_at);
                let item_date = local_dt.date_naive();

                if current_group != Some(item_date) {
                    if current_group.is_some() {
                        ui.add_space(8.0);
                    }
                    let header = if item_date == today {
                        "Today".to_string()
                    } else if yesterday == Some(item_date) {
                        "Yesterday".to_string()
                    } else {
                        local_dt.format("%b %-d, %Y").to_string()
                    };
                    ui.label(
                        RichText::new(header)
                            .size(12.5)
                            .strong()
                            .color(pal.text_secondary),
                    );
                    ui.add_space(4.0);
                    current_group = Some(item_date);
                }

                let time_str = local_dt.format("%H:%M").to_string();
                let card_fill = if item.pinned {
                    pal.card_pinned_bg
                } else {
                    pal.card_bg
                };
                let border_color = if item.pinned {
                    pal.accent.gamma_multiply(0.55)
                } else {
                    pal.card_border
                };

                Frame::new()
                    .fill(card_fill)
                    .stroke(Stroke::new(1.0_f32, border_color))
                    .corner_radius(CornerRadius::same(8))
                    .inner_margin(Margin::symmetric(12, 10))
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            Frame::new()
                                .fill(pal.badge_bg)
                                .corner_radius(CornerRadius::same(4))
                                .inner_margin(Margin::symmetric(6, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(&item.app_name)
                                            .size(11.5)
                                            .strong()
                                            .color(pal.accent),
                                    );
                                });

                            ui.label(
                                RichText::new(&time_str)
                                    .size(11.5)
                                    .color(pal.text_secondary),
                            );

                            if item.pinned {
                                ui.label(
                                    RichText::new("Pinned")
                                        .size(11.0)
                                        .strong()
                                        .color(pal.accent),
                                );
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if ui.small_button("Delete").clicked() {
                                    actions.push(FeedAction::DeleteNotification(item.id));
                                }
                                if ui.small_button("Ignore App").clicked() {
                                    actions.push(FeedAction::IgnoreApp {
                                        app_id: item.app_id.clone(),
                                        app_name: item.app_name.clone(),
                                    });
                                }
                                let pin_label = if item.pinned { "Unpin" } else { "Pin" };
                                if ui.small_button(pin_label).clicked() {
                                    actions.push(FeedAction::TogglePin(item.id, !item.pinned));
                                }
                                if ui.small_button("Copy").clicked() {
                                    actions.push(FeedAction::CopyNotification(item.id));
                                }
                            });
                        });

                        if !item.title.is_empty() {
                            ui.add_space(4.0);
                            ui.label(
                                RichText::new(&item.title)
                                    .size(14.0)
                                    .strong()
                                    .color(pal.text_primary),
                            );
                        }
                        if !item.body.is_empty() {
                            ui.add_space(2.0);
                            ui.label(
                                RichText::new(&item.body)
                                    .size(13.0)
                                    .color(pal.text_primary),
                            );
                        }
                    });

                ui.add_space(6.0);
            }
        });

    actions
}

fn local_datetime(unix_ms: i64) -> DateTime<Local> {
    Local
        .timestamp_millis_opt(unix_ms)
        .single()
        .unwrap_or_else(Local::now)
}
