use chrono::{DateTime, Local, NaiveDate, TimeZone};
use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, Pos2, Rect, RichText, Stroke, Ui};

use crate::capture::winrt::open_notification_privacy_settings;
use crate::model::{AppSummary, CaptureStatus, Language, NotificationRecord};
use crate::ui::i18n::tr;
use crate::ui::theme::{app_color, app_initial, draw_mini_bell_icon, Palette};

pub enum FeedAction {
    SearchChanged,
    SelectApp(Option<String>),
    TogglePinnedOnly,
    ClearFilters,
    RefreshNow,
    OpenSettings,
    OpenGuide,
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
    lang: Language,
    search_text: &mut String,
    show_settings: bool,
    show_guide: bool,
    status: &CaptureStatus,
) -> Vec<FeedAction> {
    let s = tr(lang);
    let mut actions = Vec::new();

    ui.horizontal(|ui| {
        draw_mini_bell_icon(ui, pal, 24.0);
        ui.add_space(2.0);
        ui.label(
            RichText::new("NotiVault")
                .size(18.0)
                .strong()
                .color(pal.text_primary),
        );
        ui.add_space(8.0);

        let search_resp = ui.add(
            egui::TextEdit::singleline(search_text)
                .desired_width((ui.available_width() - 430.0).max(140.0))
                .hint_text(s.search_hint),
        );
        if search_resp.changed() {
            actions.push(FeedAction::SearchChanged);
        }

        if !search_text.is_empty() && ui.small_button("×").clicked() {
            search_text.clear();
            actions.push(FeedAction::SearchChanged);
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let settings_label = if show_settings {
                s.back_to_feed
            } else {
                s.settings
            };
            if nav_pill(ui, pal, settings_label, show_settings) {
                actions.push(FeedAction::OpenSettings);
            }

            if ui.button(s.refresh).clicked() {
                actions.push(FeedAction::RefreshNow);
            }

            if nav_pill(ui, pal, s.guide, show_guide) {
                actions.push(FeedAction::OpenGuide);
            }

            let (pill_text, pill_color) = match status {
                CaptureStatus::Active { source } => (source.display_label().to_string(), pal.success),
                CaptureStatus::Paused { .. } => (s.status_paused.to_string(), pal.warning),
                CaptureStatus::PermissionRequired => (s.status_permission.to_string(), pal.warning),
                CaptureStatus::Unavailable(_) => (s.status_offline.to_string(), pal.danger),
            };

            Frame::new()
                .fill(pill_color.gamma_multiply(if pal.dark { 0.16 } else { 0.12 }))
                .stroke(Stroke::new(1.0_f32, pill_color.gamma_multiply(0.45)))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::symmetric(9, 4))
                .show(ui, |ui| {
                    ui.horizontal(|ui| {
                        ui.colored_label(pill_color, "●");
                        ui.label(
                            RichText::new(pill_text)
                                .size(12.0)
                                .strong()
                                .color(pal.text_primary),
                        );
                    });
                });
        });
    });

    if matches!(status, CaptureStatus::PermissionRequired) {
        ui.add_space(8.0);
        Frame::new()
            .fill(pal.warning.gamma_multiply(if pal.dark { 0.14 } else { 0.10 }))
            .stroke(Stroke::new(1.0_f32, pal.warning))
            .corner_radius(CornerRadius::same(10))
            .inner_margin(Margin::symmetric(12, 8))
            .show(ui, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(
                        RichText::new(s.permission_banner)
                            .strong()
                            .color(pal.text_primary),
                    );
                    if ui.button(s.open_win_settings).clicked() {
                        open_notification_privacy_settings();
                    }
                    if ui.button(s.use_wpndb_fallback).clicked() {
                        actions.push(FeedAction::EnableWpnDbFallback);
                    }
                });
            });
    }

    actions
}

fn nav_pill(ui: &mut Ui, pal: &Palette, label: &str, active: bool) -> bool {
    let fill = if active { pal.accent } else { pal.badge_bg };
    let fg = if active {
        pal.accent_text
    } else {
        pal.text_primary
    };
    let btn = egui::Button::new(RichText::new(label).strong().color(fg))
        .fill(fill)
        .corner_radius(CornerRadius::same(8));
    ui.add(btn).clicked()
}

#[allow(clippy::too_many_arguments)]
pub fn render_sidebar(
    ui: &mut Ui,
    pal: &Palette,
    lang: Language,
    selected_app: &Option<String>,
    pinned_only: bool,
    total_count: i64,
    pinned_count: i64,
    app_summaries: &[AppSummary],
) -> Vec<FeedAction> {
    let s = tr(lang);
    let mut actions = Vec::new();

    ui.add_space(4.0);
    let all_selected = selected_app.is_none() && !pinned_only;
    if sidebar_row(
        ui,
        pal,
        s.all_notifications,
        total_count,
        all_selected,
        pal.accent,
        None,
    ) {
        actions.push(FeedAction::SelectApp(None));
        if pinned_only {
            actions.push(FeedAction::TogglePinnedOnly);
        }
    }

    let pin_selected = selected_app.is_none() && pinned_only;
    if sidebar_row(
        ui,
        pal,
        s.pinned,
        pinned_count,
        pin_selected,
        pal.pin_gold,
        None,
    ) {
        if selected_app.is_some() {
            actions.push(FeedAction::SelectApp(None));
        }
        if !pinned_only {
            actions.push(FeedAction::TogglePinnedOnly);
        }
    }

    ui.add_space(10.0);
    ui.separator();
    ui.add_space(6.0);
    ui.label(
        RichText::new(s.apps_heading)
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
                    RichText::new(s.no_apps_yet)
                        .size(12.0)
                        .color(pal.text_secondary),
                );
            }
            for app in app_summaries {
                let is_selected = selected_app.as_deref() == Some(app.app_id.as_str());
                let color = app_color(&app.app_name, pal.dark);
                let initial = app_initial(&app.app_name);
                if sidebar_row(
                    ui,
                    pal,
                    &app.app_name,
                    app.count,
                    is_selected,
                    color,
                    Some(&initial),
                ) {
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

fn sidebar_row(
    ui: &mut Ui,
    pal: &Palette,
    label: &str,
    count: i64,
    selected: bool,
    tint: Color32,
    avatar_initial: Option<&str>,
) -> bool {
    let desired_size = egui::vec2(ui.available_width(), 32.0);
    let (rect, response) = ui.allocate_exact_size(desired_size, egui::Sense::click());

    if ui.is_rect_visible(rect) {
        let bg = if selected {
            tint.gamma_multiply(if pal.dark { 0.22 } else { 0.14 })
        } else if response.hovered() {
            pal.badge_bg
        } else {
            Color32::TRANSPARENT
        };

        if bg != Color32::TRANSPARENT {
            ui.painter()
                .rect_filled(rect, CornerRadius::same(8), bg);
        }

        if selected {
            let bar = Rect::from_min_size(
                Pos2::new(rect.left() + 2.0, rect.top() + 6.0),
                egui::vec2(3.5, rect.height() - 12.0),
            );
            ui.painter().rect_filled(bar, CornerRadius::same(2), tint);
        }

        let avatar_center = Pos2::new(rect.left() + 18.0, rect.center().y);
        if let Some(initial) = avatar_initial {
            ui.painter().circle_filled(
                avatar_center,
                9.5,
                tint.gamma_multiply(if pal.dark { 0.28 } else { 0.18 }),
            );
            ui.painter().circle_stroke(
                avatar_center,
                9.5,
                Stroke::new(1.0_f32, tint.gamma_multiply(0.65)),
            );
            let init_galley = ui.painter().layout_no_wrap(
                initial.to_string(),
                egui::FontId::proportional(10.5),
                tint,
            );
            ui.painter().galley(
                Pos2::new(
                    avatar_center.x - init_galley.size().x * 0.5,
                    avatar_center.y - init_galley.size().y * 0.5,
                ),
                init_galley,
                tint,
            );
        } else {
            ui.painter().circle_filled(avatar_center, 4.5, tint);
        }

        let count_str = count.to_string();
        let count_galley = ui.painter().layout_no_wrap(
            count_str,
            egui::FontId::proportional(11.0),
            if selected { tint } else { pal.text_secondary },
        );
        let pill_w = (count_galley.size().x + 12.0).max(22.0);
        let pill_rect = Rect::from_center_size(
            Pos2::new(rect.right() - pill_w * 0.5 - 6.0, rect.center().y),
            egui::vec2(pill_w, 18.0),
        );
        ui.painter().rect_filled(
            pill_rect,
            CornerRadius::same(9),
            if selected {
                tint.gamma_multiply(if pal.dark { 0.25 } else { 0.18 })
            } else {
                pal.badge_bg
            },
        );
        ui.painter().galley(
            Pos2::new(
                pill_rect.center().x - count_galley.size().x * 0.5,
                pill_rect.center().y - count_galley.size().y * 0.5,
            ),
            count_galley,
            if selected { tint } else { pal.text_secondary },
        );

        let text_start_x = rect.left() + 34.0;
        let max_label_width = (pill_rect.left() - text_start_x - 6.0).max(20.0);

        let mut clipped_label = label.to_string();
        let mut label_galley = ui.painter().layout_no_wrap(
            clipped_label.clone(),
            egui::FontId::proportional(13.0),
            pal.text_primary,
        );
        if label_galley.size().x > max_label_width {
            while clipped_label.len() > 1 {
                clipped_label.pop();
                let candidate = format!("{clipped_label}…");
                let g = ui.painter().layout_no_wrap(
                    candidate,
                    egui::FontId::proportional(13.0),
                    pal.text_primary,
                );
                if g.size().x <= max_label_width {
                    label_galley = g;
                    break;
                }
            }
        }

        ui.painter().galley(
            Pos2::new(
                text_start_x,
                rect.center().y - label_galley.size().y * 0.5,
            ),
            label_galley,
            pal.text_primary,
        );
    }

    response.clicked()
}

#[allow(clippy::too_many_arguments)]
pub fn render_feed(
    ui: &mut Ui,
    pal: &Palette,
    lang: Language,
    notifications: &[NotificationRecord],
    total_count: i64,
    pinned_count: i64,
    app_count: usize,
    pinned_only: bool,
    search_active: bool,
) -> Vec<FeedAction> {
    let s = tr(lang);
    let mut actions = Vec::new();
    let today = Local::now().date_naive();
    let today_count = notifications
        .iter()
        .filter(|n| local_datetime(n.received_at).date_naive() == today)
        .count();

    ui.columns(3, |cols| {
        stat_card(
            &mut cols[0],
            pal,
            pal.accent,
            s.today,
            &today_count.to_string(),
            s.captured_today,
            false,
        );
        stat_card(
            &mut cols[1],
            pal,
            pal.accent_secondary,
            s.all_history,
            &total_count.to_string(),
            &s.across_apps(app_count),
            false,
        );
        if stat_card(
            &mut cols[2],
            pal,
            pal.pin_gold,
            s.pinned,
            &pinned_count.to_string(),
            if pinned_only {
                s.pinned_active_sub
            } else {
                s.pinned_inactive_sub
            },
            true,
        ) {
            actions.push(FeedAction::TogglePinnedOnly);
        }
    });

    if search_active {
        ui.add_space(8.0);
        Frame::new()
            .fill(pal.accent_soft)
            .stroke(Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.45)))
            .corner_radius(CornerRadius::same(8))
            .inner_margin(Margin::symmetric(10, 6))
            .show(ui, |ui| {
                ui.horizontal(|ui| {
                    ui.label(
                        RichText::new(s.showing_matching(notifications.len()))
                            .size(12.5)
                            .strong()
                            .color(pal.text_primary),
                    );
                    ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                        if ui.small_button(s.clear_filters).clicked() {
                            actions.push(FeedAction::ClearFilters);
                        }
                    });
                });
            });
    }

    ui.add_space(10.0);

    if notifications.is_empty() {
        ui.centered_and_justified(|ui| {
            Frame::new()
                .fill(pal.card_bg)
                .stroke(Stroke::new(1.0_f32, pal.card_border))
                .corner_radius(CornerRadius::same(12))
                .inner_margin(Margin::same(24))
                .show(ui, |ui| {
                    ui.vertical_centered(|ui| {
                        draw_mini_bell_icon(ui, pal, 40.0);
                        ui.add_space(10.0);
                        let title = if search_active {
                            s.empty_filtered_title
                        } else {
                            s.empty_ready_title
                        };
                        let sub = if search_active {
                            s.empty_filtered_sub
                        } else {
                            s.empty_ready_sub
                        };
                        ui.label(RichText::new(title).size(16.0).strong().color(pal.text_primary));
                        ui.add_space(4.0);
                        ui.label(RichText::new(sub).size(13.0).color(pal.text_secondary));
                        ui.add_space(12.0);
                        ui.horizontal(|ui| {
                            if search_active && ui.button(s.clear_filters).clicked() {
                                actions.push(FeedAction::ClearFilters);
                            }
                            if ui.button(s.open_user_guide).clicked() {
                                actions.push(FeedAction::OpenGuide);
                            }
                        });
                    });
                });
        });
        return actions;
    }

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
                        ui.add_space(10.0);
                    }
                    let header = if item_date == today {
                        s.today.to_string()
                    } else if yesterday == Some(item_date) {
                        s.yesterday.to_string()
                    } else if lang == Language::Vietnamese {
                        local_dt.format("%d/%m/%Y").to_string()
                    } else {
                        local_dt.format("%b %-d, %Y").to_string()
                    };
                    ui.horizontal(|ui| {
                        let (dot, _) = ui.allocate_exact_size(
                            egui::vec2(8.0, 8.0),
                            egui::Sense::hover(),
                        );
                        ui.painter().circle_filled(dot.center(), 3.5, pal.accent);
                        ui.label(
                            RichText::new(header)
                                .size(12.5)
                                .strong()
                                .color(pal.text_secondary),
                        );
                    });
                    ui.add_space(4.0);
                    current_group = Some(item_date);
                }

                let time_str = local_dt.format("%H:%M").to_string();
                let item_tint = app_color(&item.app_name, pal.dark);
                let stripe_color = if item.pinned { pal.pin_gold } else { item_tint };
                let card_fill = if item.pinned {
                    pal.card_pinned_bg
                } else {
                    pal.card_bg
                };
                let border_color = if item.pinned {
                    pal.pin_gold.gamma_multiply(0.55)
                } else {
                    pal.card_border
                };

                let frame_resp = Frame::new()
                    .fill(card_fill)
                    .stroke(Stroke::new(1.0_f32, border_color))
                    .corner_radius(CornerRadius::same(10))
                    .inner_margin(Margin {
                        left: 16,
                        right: 12,
                        top: 10,
                        bottom: 10,
                    })
                    .show(ui, |ui| {
                        ui.set_width(ui.available_width());
                        ui.horizontal(|ui| {
                            let (av_rect, _) = ui.allocate_exact_size(
                                egui::vec2(22.0, 22.0),
                                egui::Sense::hover(),
                            );
                            ui.painter().circle_filled(
                                av_rect.center(),
                                10.5,
                                item_tint.gamma_multiply(if pal.dark { 0.25 } else { 0.16 }),
                            );
                            let init_g = ui.painter().layout_no_wrap(
                                app_initial(&item.app_name),
                                egui::FontId::proportional(11.0),
                                item_tint,
                            );
                            ui.painter().galley(
                                Pos2::new(
                                    av_rect.center().x - init_g.size().x * 0.5,
                                    av_rect.center().y - init_g.size().y * 0.5,
                                ),
                                init_g,
                                item_tint,
                            );

                            Frame::new()
                                .fill(item_tint.gamma_multiply(if pal.dark { 0.18 } else { 0.12 }))
                                .corner_radius(CornerRadius::same(6))
                                .inner_margin(Margin::symmetric(7, 2))
                                .show(ui, |ui| {
                                    ui.label(
                                        RichText::new(&item.app_name)
                                            .size(11.5)
                                            .strong()
                                            .color(item_tint),
                                    );
                                });

                            ui.label(
                                RichText::new(&time_str)
                                    .size(11.5)
                                    .color(pal.text_secondary),
                            );

                            if item.pinned {
                                Frame::new()
                                    .fill(pal.pin_gold.gamma_multiply(if pal.dark { 0.22 } else { 0.15 }))
                                    .corner_radius(CornerRadius::same(6))
                                    .inner_margin(Margin::symmetric(6, 2))
                                    .show(ui, |ui| {
                                        ui.label(
                                            RichText::new(s.pinned)
                                                .size(11.0)
                                                .strong()
                                                .color(pal.pin_gold),
                                        );
                                    });
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                let del_btn = egui::Button::new(
                                    RichText::new(s.btn_delete).size(11.5).color(pal.danger),
                                )
                                .fill(pal.danger.gamma_multiply(if pal.dark { 0.14 } else { 0.08 }))
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(del_btn).clicked() {
                                    actions.push(FeedAction::DeleteNotification(item.id));
                                }

                                let ign_btn = egui::Button::new(
                                    RichText::new(s.btn_ignore).size(11.5).color(pal.text_secondary),
                                )
                                .fill(pal.badge_bg)
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(ign_btn).clicked() {
                                    actions.push(FeedAction::IgnoreApp {
                                        app_id: item.app_id.clone(),
                                        app_name: item.app_name.clone(),
                                    });
                                }

                                let pin_label = if item.pinned { s.btn_unpin } else { s.btn_pin };
                                let pin_btn = egui::Button::new(
                                    RichText::new(pin_label).size(11.5).color(pal.pin_gold),
                                )
                                .fill(pal.pin_gold.gamma_multiply(if pal.dark { 0.16 } else { 0.10 }))
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(pin_btn).clicked() {
                                    actions.push(FeedAction::TogglePin(item.id, !item.pinned));
                                }

                                let copy_btn = egui::Button::new(
                                    RichText::new(s.btn_copy).size(11.5).color(pal.accent),
                                )
                                .fill(pal.accent_soft)
                                .corner_radius(CornerRadius::same(6));
                                if ui.add(copy_btn).clicked() {
                                    actions.push(FeedAction::CopyNotification(item.id));
                                }
                            });
                        });

                        if !item.title.is_empty() {
                            ui.add_space(6.0);
                            ui.label(
                                RichText::new(&item.title)
                                    .size(14.5)
                                    .strong()
                                    .color(pal.text_primary),
                            );
                        }
                        if !item.body.is_empty() {
                            ui.add_space(3.0);
                            ui.label(
                                RichText::new(&item.body)
                                    .size(13.0)
                                    .color(pal.text_secondary),
                            );
                        }
                    });

                let r = frame_resp.response.rect;
                let stripe = Rect::from_min_size(
                    Pos2::new(r.left() + 3.0, r.top() + 8.0),
                    egui::vec2(3.5, (r.height() - 16.0).max(8.0)),
                );
                ui.painter()
                    .rect_filled(stripe, CornerRadius::same(2), stripe_color);

                ui.add_space(7.0);
            }
        });

    actions
}

fn stat_card(
    ui: &mut Ui,
    pal: &Palette,
    tint: Color32,
    label: &str,
    value: &str,
    subtitle: &str,
    clickable: bool,
) -> bool {
    let resp = Frame::new()
        .fill(tint.gamma_multiply(if pal.dark { 0.13 } else { 0.09 }))
        .stroke(Stroke::new(1.0_f32, tint.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                ui.label(RichText::new(label).size(12.0).strong().color(tint));
                ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                    ui.label(
                        RichText::new(value)
                            .size(18.0)
                            .strong()
                            .color(pal.text_primary),
                    );
                });
            });
            ui.label(
                RichText::new(subtitle)
                    .size(11.0)
                    .color(pal.text_secondary),
            );
        });

    if clickable {
        resp.response.interact(egui::Sense::click()).clicked()
    } else {
        false
    }
}

fn local_datetime(unix_ms: i64) -> DateTime<Local> {
    Local
        .timestamp_millis_opt(unix_ms)
        .single()
        .unwrap_or_else(Local::now)
}
