use egui::{CornerRadius, Frame, Margin, RichText, Stroke, Ui};

use crate::model::{AppSettings, CaptureStatus, IgnoredApp, ThemeMode};
use crate::ui::theme::Palette;

pub enum SettingsAction {
    UpdateSettings(AppSettings),
    RunCleanupNow,
    ClearUnpinned,
    UnignoreApp(String),
    TogglePause,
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
    let mut actions = Vec::new();
    let mut next_settings = settings.clone();
    let mut changed = false;

    egui::ScrollArea::vertical()
        .id_salt("settings_scroll")
        .show(ui, |ui| {
            ui.label(
                RichText::new("Settings")
                    .size(20.0)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(8.0);

            // Appearance
            section_card(ui, pal, "Appearance", |ui| {
                ui.horizontal(|ui| {
                    ui.label("Theme:");
                    for (mode, label) in [
                        (ThemeMode::System, "System (Windows 11)"),
                        (ThemeMode::Dark, "Dark"),
                        (ThemeMode::Light, "Light"),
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
            });

            ui.add_space(10.0);

            // Retention & Storage
            section_card(ui, pal, "History Retention", |ui| {
                ui.label(
                    RichText::new("Automatically delete unpinned notifications older than:")
                        .color(pal.text_secondary),
                );
                ui.add_space(4.0);
                ui.horizontal_wrapped(|ui| {
                    for (days, label) in [
                        (7u32, "7 days"),
                        (14, "14 days"),
                        (30, "30 days"),
                        (90, "90 days"),
                        (0, "Never"),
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
                    RichText::new("Pinned notifications are always preserved by retention cleanup and Clear All Unpinned.")
                        .size(12.0)
                        .color(pal.text_secondary),
                );
                ui.add_space(8.0);

                ui.horizontal(|ui| {
                    if ui.button("Run Cleanup Now").clicked() {
                        actions.push(SettingsAction::RunCleanupNow);
                    }

                    if *confirm_clear_unpinned {
                        if ui
                            .button(RichText::new("Confirm Clear Unpinned").color(pal.danger))
                            .clicked()
                        {
                            *confirm_clear_unpinned = false;
                            actions.push(SettingsAction::ClearUnpinned);
                        }
                        if ui.button("Cancel").clicked() {
                            *confirm_clear_unpinned = false;
                        }
                    } else if ui.button("Clear All Unpinned").clicked() {
                        *confirm_clear_unpinned = true;
                    }
                });
            });

            ui.add_space(10.0);

            // Ignored Apps
            section_card(ui, pal, "Ignored Apps", |ui| {
                if ignored_apps.is_empty() {
                    ui.label(
                        RichText::new(
                            "No ignored apps. Click \"Ignore App\" on any notification card to exclude noisy apps.",
                        )
                        .color(pal.text_secondary),
                    );
                } else {
                    for app in ignored_apps {
                        ui.horizontal(|ui| {
                            ui.label(RichText::new(&app.app_name).strong());
                            ui.label(
                                RichText::new(format!("({})", app.app_id))
                                    .size(11.5)
                                    .color(pal.text_secondary),
                            );
                            if ui.small_button("Restore").clicked() {
                                actions.push(SettingsAction::UnignoreApp(app.app_id.clone()));
                            }
                        });
                    }
                }
            });

            ui.add_space(10.0);

            // Capture & Diagnostics
            section_card(ui, pal, "Capture & Diagnostics", |ui| {
                ui.label(format!("Status: {}", status.label()));
                ui.label(format!(
                    "MSIX Package Identity: {}",
                    if packaged {
                        "Detected (WinRT UserNotificationListener available)"
                    } else {
                        "Unpackaged (using WAL-safe wpndatabase.db snapshot)"
                    }
                ));
                ui.label(format!("SQLite Store: {db_path}"));
                ui.label(format!(
                    "Stored Notifications: {total_count} ({pinned_count} pinned)"
                ));

                ui.add_space(6.0);
                ui.horizontal(|ui| {
                    let pause_btn = if settings.capture_paused {
                        "Resume Capture"
                    } else {
                        "Pause Capture"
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
    title: &str,
    add_contents: impl FnOnce(&mut Ui),
) {
    Frame::new()
        .fill(pal.card_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(14, 12))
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
}
