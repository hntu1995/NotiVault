use egui::{Color32, CornerRadius, Frame, Margin, Pos2, Rect, RichText, Stroke, Ui};

use crate::model::{AccentPreset, AppSettings, CaptureStatus, IgnoredApp, Language, ThemeMode};
use crate::ui::i18n::tr;
use crate::ui::theme::{accent_swatch_color, Palette};

pub enum SettingsAction {
    UpdateSettings(AppSettings),
    RunCleanupNow,
    ClearUnpinned,
    UnignoreApp(String),
    TogglePause,
    OpenGuide,
}

#[allow(clippy::too_many_arguments)]
pub fn render_settings(
    ui: &mut Ui,
    pal: &Palette,
    settings: &AppSettings,
    ignored_apps: &[IgnoredApp],
    status: &CaptureStatus,
    packaged: bool,
    db_path: &str,
    total_count: i64,
    pinned_count: i64,
    confirm_clear_unpinned: &mut bool,
) -> Vec<SettingsAction> {
    let s = tr(settings.language);
    let mut actions = Vec::new();
    let mut next_settings = settings.clone();
    let mut changed = false;

    egui::ScrollArea::vertical()
        .id_salt("settings_scroll")
        .show(ui, |ui| {
            ui.horizontal(|ui| {
                ui.label(
                    RichText::new(s.settings_title)
                        .size(20.0)
                        .strong()
                        .color(pal.text_primary),
                );
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    let guide_btn = egui::Button::new(
                        RichText::new(s.open_user_guide).strong().color(pal.accent),
                    )
                    .fill(pal.accent_soft)
                    .corner_radius(CornerRadius::same(8));
                    if ui.add(guide_btn).clicked() {
                        actions.push(SettingsAction::OpenGuide);
                    }
                });
            });
            ui.add_space(10.0);

            // Appearance, Language & Color Theme
            section_card(ui, pal, pal.accent, s.sec_appearance, |ui| {
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(s.lbl_language).color(pal.text_secondary));
                    for lang in Language::ALL {
                        if ui
                            .selectable_label(next_settings.language == lang, lang.label())
                            .clicked()
                        {
                            next_settings.language = lang;
                            changed = true;
                        }
                    }
                });

                ui.add_space(6.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(s.lbl_mode).color(pal.text_secondary));
                    for (mode, label) in [
                        (ThemeMode::System, s.mode_system),
                        (ThemeMode::Dark, s.mode_dark),
                        (ThemeMode::Light, s.mode_light),
                    ] {
                        if ui
                            .selectable_label(next_settings.theme == mode, label)
                            .clicked()
                        {
                            next_settings.theme = mode;
                            changed = true;
                        }
                    }
                });

                ui.add_space(8.0);
                ui.horizontal_wrapped(|ui| {
                    ui.label(RichText::new(s.lbl_accent).color(pal.text_secondary));
                    for preset in AccentPreset::ALL {
                        let swatch = accent_swatch_color(preset, pal.dark);
                        let selected = next_settings.accent == preset;
                        Frame::new()
                            .fill(if selected {
                                pal.accent_soft
                            } else {
                                pal.badge_bg
                            })
                            .stroke(Stroke::new(
                                if selected { 1.5_f32 } else { 1.0_f32 },
                                if selected { pal.accent } else { pal.card_border },
                            ))
                            .corner_radius(CornerRadius::same(8))
                            .inner_margin(Margin::symmetric(9, 4))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    let (dot_rect, _) = ui.allocate_exact_size(
                                        egui::vec2(12.0, 12.0),
                                        egui::Sense::hover(),
                                    );
                                    ui.painter().circle_filled(dot_rect.center(), 5.5, swatch);
                                    if ui
                                        .selectable_label(selected, s.accent_label(preset))
                                        .clicked()
                                    {
                                        next_settings.accent = preset;
                                        changed = true;
                                    }
                                });
                            });
                    }
                });
            });

            ui.add_space(10.0);

            // Retention & Storage
            section_card(ui, pal, pal.pin_gold, s.sec_retention, |ui| {
                ui.label(RichText::new(s.retention_desc).color(pal.text_secondary));
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (days, label) in [
                        (7u32, s.retention_days_7),
                        (14, s.retention_days_14),
                        (30, s.retention_days_30),
                        (90, s.retention_days_90),
                        (0, s.retention_never),
                    ] {
                        if ui
                            .selectable_label(next_settings.retention_days == days, label)
                            .clicked()
                        {
                            next_settings.retention_days = days;
                            changed = true;
                        }
                    }
                });

                ui.add_space(8.0);
                ui.label(
                    RichText::new(s.retention_pinned_note)
                        .size(12.0)
                        .color(pal.text_secondary),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.button(s.btn_run_cleanup).clicked() {
                        actions.push(SettingsAction::RunCleanupNow);
                    }

                    if *confirm_clear_unpinned {
                        if ui
                            .button(RichText::new(s.btn_confirm_clear).color(pal.danger))
                            .clicked()
                        {
                            *confirm_clear_unpinned = false;
                            actions.push(SettingsAction::ClearUnpinned);
                        }
                        if ui.button(s.btn_cancel).clicked() {
                            *confirm_clear_unpinned = false;
                        }
                    } else if ui.button(s.btn_clear_unpinned).clicked() {
                        *confirm_clear_unpinned = true;
                    }
                });
            });

            ui.add_space(10.0);

            // Ignored Apps
            section_card(ui, pal, pal.danger, s.sec_ignored, |ui| {
                if ignored_apps.is_empty() {
                    ui.label(RichText::new(s.no_ignored_apps).color(pal.text_secondary));
                } else {
                    for app in ignored_apps {
                        ui.horizontal(|ui| {
                            ui.label(
                                RichText::new(&app.app_name)
                                    .strong()
                                    .color(pal.text_primary),
                            );
                            ui.label(
                                RichText::new(format!("({})", app.app_id))
                                    .size(11.5)
                                    .color(pal.text_secondary),
                            );
                            if ui.small_button(s.btn_restore).clicked() {
                                actions.push(SettingsAction::UnignoreApp(app.app_id.clone()));
                            }
                        });
                    }
                }
            });

            ui.add_space(10.0);

            // Capture & Diagnostics
            section_card(ui, pal, pal.success, s.sec_diagnostics, |ui| {
                ui.label(RichText::new(s.status_line(status)).color(pal.text_primary));
                ui.label(
                    RichText::new(if packaged {
                        s.diag_msix_yes
                    } else {
                        s.diag_msix_no
                    })
                    .color(pal.text_secondary),
                );
                ui.label(RichText::new(s.sqlite_store_line(db_path)).color(pal.text_secondary));
                ui.label(
                    RichText::new(s.stored_notifications_line(total_count, pinned_count))
                        .color(pal.text_primary),
                );

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let pause_btn = if settings.capture_paused {
                        s.btn_resume_capture
                    } else {
                        s.btn_pause_capture
                    };
                    if ui.button(pause_btn).clicked() {
                        actions.push(SettingsAction::TogglePause);
                    }
                });
            });
        });

    if changed {
        actions.push(SettingsAction::UpdateSettings(next_settings));
    }

    actions
}

fn section_card(
    ui: &mut Ui,
    pal: &Palette,
    accent: Color32,
    title: &str,
    add_contents: impl FnOnce(&mut Ui),
) {
    let resp = Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin {
            left: 18,
            right: 14,
            top: 12,
            bottom: 12,
        })
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.label(
                RichText::new(title)
                    .size(14.5)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(6.0);
            add_contents(ui);
        });

    let r = resp.response.rect;
    let bar = Rect::from_min_size(
        Pos2::new(r.left() + 3.0, r.top() + 10.0),
        egui::vec2(3.5, (r.height() - 20.0).max(8.0)),
    );
    ui.painter().rect_filled(bar, CornerRadius::same(2), accent);
}
