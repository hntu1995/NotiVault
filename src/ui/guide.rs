use egui::{Align, Color32, CornerRadius, Frame, Layout, Margin, RichText, Stroke, Ui};

use crate::capture::winrt::open_notification_privacy_settings;
use crate::model::{AccentPreset, AppSettings, CaptureStatus, Language, ThemeMode};
use crate::ui::i18n::{tr, Strings};
use crate::ui::theme::{accent_swatch_color, draw_mini_bell_icon, Palette};

pub struct GuideState {
    pub step: usize,
}

impl Default for GuideState {
    fn default() -> Self {
        Self { step: 0 }
    }
}

pub enum GuideAction {
    Close,
    UpdateTheme(ThemeMode),
    UpdateAccent(AccentPreset),
    UpdateLanguage(Language),
}

pub fn render_guide(
    ui: &mut Ui,
    pal: &Palette,
    guide: &mut GuideState,
    settings: &AppSettings,
    status: &CaptureStatus,
    packaged: bool,
) -> Vec<GuideAction> {
    let s = tr(settings.language);
    let mut actions = Vec::new();
    guide.step = guide.step.min(3);

    egui::ScrollArea::vertical()
        .id_salt("guide_scroll")
        .show(ui, |ui| {
            let max_w = ui.available_width().min(740.0);
            ui.vertical_centered(|ui| {
                ui.set_max_width(max_w);
                ui.add_space(10.0);

                Frame::new()
                    .fill(pal.card_bg)
                    .stroke(Stroke::new(1.0_f32, pal.card_border))
                    .corner_radius(CornerRadius::same(14))
                    .inner_margin(Margin::same(20))
                    .show(ui, |ui| {
                        // Top hero header
                        Frame::new()
                            .fill(pal.accent_soft)
                            .stroke(Stroke::new(1.0_f32, pal.accent.gamma_multiply(0.45)))
                            .corner_radius(CornerRadius::same(10))
                            .inner_margin(Margin::symmetric(16, 14))
                            .show(ui, |ui| {
                                ui.horizontal(|ui| {
                                    draw_mini_bell_icon(ui, pal, 34.0);
                                    ui.add_space(6.0);
                                    ui.vertical(|ui| {
                                        ui.label(
                                            RichText::new(s.guide_welcome_title)
                                                .size(20.0)
                                                .strong()
                                                .color(pal.text_primary),
                                        );
                                        ui.label(
                                            RichText::new(s.step_of_4(guide.step + 1))
                                                .size(12.5)
                                                .color(pal.text_secondary),
                                        );
                                    });

                                    ui.with_layout(
                                        Layout::right_to_left(Align::Center),
                                        |ui| {
                                            if ui.button(s.guide_skip).clicked() {
                                                actions.push(GuideAction::Close);
                                            }
                                            ui.add_space(4.0);
                                            for lang in Language::ALL.into_iter().rev() {
                                                if ui
                                                    .selectable_label(
                                                        settings.language == lang,
                                                        lang.label(),
                                                    )
                                                    .clicked()
                                                {
                                                    actions.push(GuideAction::UpdateLanguage(lang));
                                                }
                                            }
                                        },
                                    );
                                });
                            });

                        ui.add_space(12.0);

                        // Clickable step tabs
                        ui.horizontal_wrapped(|ui| {
                            for (idx, label) in s.guide_steps.iter().enumerate() {
                                let selected = guide.step == idx;
                                let fill = if selected { pal.accent } else { pal.badge_bg };
                                let fg = if selected {
                                    pal.accent_text
                                } else {
                                    pal.text_primary
                                };
                                let btn = egui::Button::new(
                                    RichText::new(*label).size(12.5).strong().color(fg),
                                )
                                .fill(fill)
                                .corner_radius(CornerRadius::same(8));
                                if ui.add(btn).clicked() {
                                    guide.step = idx;
                                }
                            }
                        });

                        ui.add_space(14.0);
                        ui.separator();
                        ui.add_space(14.0);

                        match guide.step {
                            0 => render_step_welcome(ui, pal, s, status, packaged),
                            1 => render_step_organize(ui, pal, s),
                            2 => render_step_control(ui, pal, s),
                            _ => render_step_style_and_tray(ui, pal, s, settings, &mut actions),
                        }

                        ui.add_space(16.0);
                        ui.separator();
                        ui.add_space(12.0);

                        // Footer navigation
                        ui.horizontal(|ui| {
                            for idx in 0..4 {
                                let color = if idx == guide.step {
                                    pal.accent
                                } else {
                                    pal.card_border
                                };
                                let (dot_rect, _) = ui.allocate_exact_size(
                                    egui::vec2(10.0, 10.0),
                                    egui::Sense::hover(),
                                );
                                ui.painter().circle_filled(dot_rect.center(), 4.0, color);
                            }

                            ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
                                if guide.step < 3 {
                                    let next_btn = egui::Button::new(
                                        RichText::new(s.guide_next)
                                            .strong()
                                            .color(pal.accent_text),
                                    )
                                    .fill(pal.accent)
                                    .corner_radius(CornerRadius::same(8));
                                    if ui.add(next_btn).clicked() {
                                        guide.step += 1;
                                    }
                                } else {
                                    let done_btn = egui::Button::new(
                                        RichText::new(s.guide_finish)
                                            .strong()
                                            .color(pal.accent_text),
                                    )
                                    .fill(pal.accent)
                                    .corner_radius(CornerRadius::same(8));
                                    if ui.add(done_btn).clicked() {
                                        actions.push(GuideAction::Close);
                                    }
                                }

                                if guide.step > 0 && ui.button(s.guide_back).clicked() {
                                    guide.step -= 1;
                                }
                            });
                        });
                    });
            });
        });

    actions
}

fn render_step_welcome(
    ui: &mut Ui,
    pal: &Palette,
    s: &Strings,
    status: &CaptureStatus,
    packaged: bool,
) {
    ui.label(
        RichText::new(s.guide_step0_heading)
            .size(16.5)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(4.0);
    ui.label(RichText::new(s.guide_step0_body).color(pal.text_secondary));
    ui.add_space(12.0);

    ui.columns(3, |cols| {
        feature_tile(
            &mut cols[0],
            pal,
            pal.accent,
            s.guide_tile1_title,
            s.guide_tile1_desc,
        );
        feature_tile(
            &mut cols[1],
            pal,
            pal.accent_secondary,
            s.guide_tile2_title,
            s.guide_tile2_desc,
        );
        feature_tile(
            &mut cols[2],
            pal,
            pal.success,
            s.guide_tile3_title,
            s.guide_tile3_desc,
        );
    });

    ui.add_space(12.0);
    let status_color = match status {
        CaptureStatus::Active { .. } => pal.success,
        CaptureStatus::Paused { .. } | CaptureStatus::PermissionRequired => pal.warning,
        CaptureStatus::Unavailable(_) => pal.danger,
    };
    let status_msg = s.guide_engine_banner(status);

    Frame::new()
        .fill(pal.badge_bg)
        .stroke(Stroke::new(1.0_f32, status_color.gamma_multiply(0.5)))
        .corner_radius(CornerRadius::same(8))
        .inner_margin(Margin::symmetric(12, 8))
        .show(ui, |ui| {
            ui.horizontal_wrapped(|ui| {
                ui.colored_label(status_color, "●");
                ui.label(RichText::new(status_msg).strong().color(pal.text_primary));
                if !packaged {
                    ui.label(
                        RichText::new(s.guide_unpackaged_note)
                            .size(12.0)
                            .color(pal.text_secondary),
                    );
                }
                if matches!(status, CaptureStatus::PermissionRequired)
                    && ui.button(s.guide_open_win_settings).clicked()
                {
                    open_notification_privacy_settings();
                }
            });
        });
}

fn render_step_organize(ui: &mut Ui, pal: &Palette, s: &Strings) {
    ui.label(
        RichText::new(s.guide_step1_heading)
            .size(16.5)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(4.0);
    ui.label(RichText::new(s.guide_step1_sub).color(pal.text_secondary));
    ui.add_space(12.0);

    tip_row(ui, pal, pal.accent, s.guide_tip1a_title, s.guide_tip1a_body);
    ui.add_space(8.0);
    tip_row(
        ui,
        pal,
        pal.accent_secondary,
        s.guide_tip1b_title,
        s.guide_tip1b_body,
    );
    ui.add_space(8.0);
    tip_row(ui, pal, pal.pin_gold, s.guide_tip1c_title, s.guide_tip1c_body);
}

fn render_step_control(ui: &mut Ui, pal: &Palette, s: &Strings) {
    ui.label(
        RichText::new(s.guide_step2_heading)
            .size(16.5)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(4.0);
    ui.label(RichText::new(s.guide_step2_sub).color(pal.text_secondary));
    ui.add_space(12.0);

    tip_row(ui, pal, pal.danger, s.guide_tip2a_title, s.guide_tip2a_body);
    ui.add_space(8.0);
    tip_row(ui, pal, pal.success, s.guide_tip2b_title, s.guide_tip2b_body);
    ui.add_space(8.0);
    tip_row(ui, pal, pal.warning, s.guide_tip2c_title, s.guide_tip2c_body);
}

fn render_step_style_and_tray(
    ui: &mut Ui,
    pal: &Palette,
    s: &Strings,
    settings: &AppSettings,
    actions: &mut Vec<GuideAction>,
) {
    ui.label(
        RichText::new(s.guide_step3_heading)
            .size(16.5)
            .strong()
            .color(pal.text_primary),
    );
    ui.add_space(4.0);
    ui.label(RichText::new(s.guide_step3_body).color(pal.text_secondary));
    ui.add_space(12.0);

    Frame::new()
        .fill(pal.badge_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(14, 12))
        .show(ui, |ui| {
            ui.label(
                RichText::new(s.guide_personalize_title)
                    .strong()
                    .color(pal.text_primary),
            );
            ui.add_space(8.0);

            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(s.lbl_language).color(pal.text_secondary));
                for lang in Language::ALL {
                    if ui
                        .selectable_label(settings.language == lang, lang.label())
                        .clicked()
                    {
                        actions.push(GuideAction::UpdateLanguage(lang));
                    }
                }
            });

            ui.add_space(6.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(s.lbl_mode).color(pal.text_secondary));
                for (mode, label) in [
                    (ThemeMode::System, s.mode_system_short),
                    (ThemeMode::Dark, s.mode_dark),
                    (ThemeMode::Light, s.mode_light),
                ] {
                    if ui
                        .selectable_label(settings.theme == mode, label)
                        .clicked()
                    {
                        actions.push(GuideAction::UpdateTheme(mode));
                    }
                }
            });

            ui.add_space(8.0);
            ui.horizontal_wrapped(|ui| {
                ui.label(RichText::new(s.lbl_accent).color(pal.text_secondary));
                for preset in AccentPreset::ALL {
                    let swatch = accent_swatch_color(preset, pal.dark);
                    let selected = settings.accent == preset;
                    let stroke = if selected {
                        Stroke::new(1.5_f32, pal.accent)
                    } else {
                        Stroke::new(1.0_f32, pal.card_border)
                    };
                    let fill = if selected {
                        pal.accent_soft
                    } else {
                        pal.card_bg
                    };
                    Frame::new()
                        .fill(fill)
                        .stroke(stroke)
                        .corner_radius(CornerRadius::same(8))
                        .inner_margin(Margin::symmetric(10, 5))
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
                                    actions.push(GuideAction::UpdateAccent(preset));
                                }
                            });
                        });
                }
            });
        });
}

fn feature_tile(ui: &mut Ui, pal: &Palette, accent: Color32, title: &str, desc: &str) {
    Frame::new()
        .fill(pal.badge_bg)
        .stroke(Stroke::new(1.0_f32, accent.gamma_multiply(0.45)))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_min_height(96.0);
            ui.horizontal(|ui| {
                let (dot_rect, _) =
                    ui.allocate_exact_size(egui::vec2(10.0, 10.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 4.5, accent);
                ui.label(RichText::new(title).strong().color(pal.text_primary));
            });
            ui.add_space(4.0);
            ui.label(RichText::new(desc).size(12.0).color(pal.text_secondary));
        });
}

fn tip_row(ui: &mut Ui, pal: &Palette, color: Color32, title: &str, body: &str) {
    Frame::new()
        .fill(pal.badge_bg)
        .stroke(Stroke::new(1.0_f32, pal.card_border))
        .corner_radius(CornerRadius::same(10))
        .inner_margin(Margin::symmetric(12, 10))
        .show(ui, |ui| {
            ui.set_width(ui.available_width());
            ui.horizontal(|ui| {
                let (dot_rect, _) =
                    ui.allocate_exact_size(egui::vec2(12.0, 12.0), egui::Sense::hover());
                ui.painter().circle_filled(dot_rect.center(), 5.0, color);
                ui.vertical(|ui| {
                    ui.label(RichText::new(title).strong().color(pal.text_primary));
                    ui.label(RichText::new(body).size(12.5).color(pal.text_secondary));
                });
            });
        });
}
