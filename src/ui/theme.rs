use std::path::Path;

use egui::{
    Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Pos2, Rect, Stroke, Ui, Visuals,
};

use crate::model::{AccentPreset, ThemeMode};

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub accent_preset: AccentPreset,
    pub window_bg: Color32,
    pub header_bg: Color32,
    pub sidebar_bg: Color32,
    pub card_bg: Color32,
    pub card_hover_bg: Color32,
    pub card_pinned_bg: Color32,
    pub card_border: Color32,
    pub accent: Color32,
    pub accent_soft: Color32,
    pub accent_secondary: Color32,
    pub accent_text: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub badge_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
    pub pin_gold: Color32,
}

impl Palette {
    pub fn for_theme(dark: bool, preset: AccentPreset) -> Self {
        let (accent, accent_secondary, window_bg, header_bg, sidebar_bg, card_bg, card_hover_bg, card_border, badge_bg) =
            match (dark, preset) {
                (true, AccentPreset::Ocean) => (
                    Color32::from_rgb(56, 189, 248),  // #38BDF8
                    Color32::from_rgb(129, 140, 248), // #818CF8
                    Color32::from_rgb(15, 23, 42),    // #0F172A
                    Color32::from_rgb(19, 29, 49),    // #131D31
                    Color32::from_rgb(19, 29, 49),    // #131D31
                    Color32::from_rgb(27, 39, 64),    // #1B2740
                    Color32::from_rgb(34, 49, 79),
                    Color32::from_rgb(47, 65, 100),
                    Color32::from_rgb(36, 52, 82),
                ),
                (false, AccentPreset::Ocean) => (
                    Color32::from_rgb(2, 132, 199),   // #0284C7
                    Color32::from_rgb(99, 102, 241),  // #6366F1
                    Color32::from_rgb(243, 247, 252), // #F3F7FC
                    Color32::from_rgb(235, 242, 250), // #EBF2FA
                    Color32::from_rgb(235, 242, 250), // #EBF2FA
                    Color32::from_rgb(255, 255, 255), // #FFFFFF
                    Color32::from_rgb(248, 251, 255),
                    Color32::from_rgb(212, 224, 238),
                    Color32::from_rgb(227, 236, 247),
                ),
                (true, AccentPreset::Aurora) => (
                    Color32::from_rgb(167, 139, 250), // #A78BFA
                    Color32::from_rgb(244, 114, 182), // #F472B6
                    Color32::from_rgb(18, 16, 36),    // #121024
                    Color32::from_rgb(23, 20, 46),    // #17142E
                    Color32::from_rgb(23, 20, 46),    // #17142E
                    Color32::from_rgb(33, 29, 61),    // #211D3D
                    Color32::from_rgb(43, 38, 78),
                    Color32::from_rgb(60, 52, 102),
                    Color32::from_rgb(46, 40, 82),
                ),
                (false, AccentPreset::Aurora) => (
                    Color32::from_rgb(124, 58, 237),  // #7C3AED
                    Color32::from_rgb(219, 39, 119),  // #DB2777
                    Color32::from_rgb(247, 245, 255), // #F7F5FF
                    Color32::from_rgb(239, 235, 253), // #EFEBFD
                    Color32::from_rgb(239, 235, 253), // #EFEBFD
                    Color32::from_rgb(255, 255, 255), // #FFFFFF
                    Color32::from_rgb(250, 248, 255),
                    Color32::from_rgb(221, 214, 243),
                    Color32::from_rgb(233, 226, 250),
                ),
                (true, AccentPreset::Emerald) => (
                    Color32::from_rgb(52, 211, 153),  // #34D399
                    Color32::from_rgb(56, 189, 248),  // #38BDF8
                    Color32::from_rgb(13, 25, 24),    // #0D1918
                    Color32::from_rgb(17, 34, 32),    // #112220
                    Color32::from_rgb(17, 34, 32),    // #112220
                    Color32::from_rgb(24, 47, 44),    // #182F2C
                    Color32::from_rgb(31, 61, 57),
                    Color32::from_rgb(45, 82, 77),
                    Color32::from_rgb(33, 63, 59),
                ),
                (false, AccentPreset::Emerald) => (
                    Color32::from_rgb(5, 150, 105),   // #059669
                    Color32::from_rgb(2, 132, 199),   // #0284C7
                    Color32::from_rgb(242, 250, 247), // #F2FAF7
                    Color32::from_rgb(231, 245, 240), // #E7F5F0
                    Color32::from_rgb(231, 245, 240), // #E7F5F0
                    Color32::from_rgb(255, 255, 255), // #FFFFFF
                    Color32::from_rgb(247, 253, 250),
                    Color32::from_rgb(206, 232, 222),
                    Color32::from_rgb(220, 241, 233),
                ),
                (true, AccentPreset::Sunset) => (
                    Color32::from_rgb(251, 113, 133), // #FB7185
                    Color32::from_rgb(251, 191, 36),  // #FBBF24
                    Color32::from_rgb(27, 18, 24),    // #1B1218
                    Color32::from_rgb(35, 23, 31),    // #23171F
                    Color32::from_rgb(35, 23, 31),    // #23171F
                    Color32::from_rgb(47, 31, 42),    // #2F1F2A
                    Color32::from_rgb(60, 40, 54),
                    Color32::from_rgb(82, 54, 73),
                    Color32::from_rgb(64, 42, 57),
                ),
                (false, AccentPreset::Sunset) => (
                    Color32::from_rgb(225, 29, 72),   // #E11D48
                    Color32::from_rgb(217, 119, 6),   // #D97706
                    Color32::from_rgb(253, 245, 246), // #FDF5F6
                    Color32::from_rgb(249, 234, 236), // #F9EAEC
                    Color32::from_rgb(249, 234, 236), // #F9EAEC
                    Color32::from_rgb(255, 255, 255), // #FFFFFF
                    Color32::from_rgb(255, 249, 250),
                    Color32::from_rgb(239, 212, 217),
                    Color32::from_rgb(246, 224, 228),
                ),
            };

        let pin_gold = if dark {
            Color32::from_rgb(251, 191, 36)
        } else {
            Color32::from_rgb(217, 119, 6)
        };

        let card_pinned_bg = blend(card_bg, pin_gold, if dark { 0.10 } else { 0.07 });
        let accent_soft = accent.gamma_multiply(if dark { 0.18 } else { 0.13 });

        Self {
            dark,
            accent_preset: preset,
            window_bg,
            header_bg,
            sidebar_bg,
            card_bg,
            card_hover_bg,
            card_pinned_bg,
            card_border,
            accent,
            accent_soft,
            accent_secondary,
            accent_text: if dark {
                Color32::from_rgb(12, 16, 24)
            } else {
                Color32::WHITE
            },
            text_primary: if dark {
                Color32::from_rgb(241, 245, 249)
            } else {
                Color32::from_rgb(15, 23, 42)
            },
            text_secondary: if dark {
                Color32::from_rgb(156, 170, 192)
            } else {
                Color32::from_rgb(84, 96, 116)
            },
            badge_bg,
            success: if dark {
                Color32::from_rgb(74, 222, 128)
            } else {
                Color32::from_rgb(22, 163, 74)
            },
            warning: if dark {
                Color32::from_rgb(250, 204, 21)
            } else {
                Color32::from_rgb(202, 138, 4)
            },
            danger: if dark {
                Color32::from_rgb(251, 113, 133)
            } else {
                Color32::from_rgb(220, 38, 38)
            },
            pin_gold,
        }
    }
}

pub fn accent_swatch_color(preset: AccentPreset, dark: bool) -> Color32 {
    match (dark, preset) {
        (true, AccentPreset::Ocean) => Color32::from_rgb(56, 189, 248),
        (false, AccentPreset::Ocean) => Color32::from_rgb(2, 132, 199),
        (true, AccentPreset::Aurora) => Color32::from_rgb(167, 139, 250),
        (false, AccentPreset::Aurora) => Color32::from_rgb(124, 58, 237),
        (true, AccentPreset::Emerald) => Color32::from_rgb(52, 211, 153),
        (false, AccentPreset::Emerald) => Color32::from_rgb(5, 150, 105),
        (true, AccentPreset::Sunset) => Color32::from_rgb(251, 113, 133),
        (false, AccentPreset::Sunset) => Color32::from_rgb(225, 29, 72),
    }
}

/// Deterministic vibrant per-app color tuned for dark and light modes.
pub fn app_color(key: &str, dark: bool) -> Color32 {
    const DARK_COLORS: [Color32; 10] = [
        Color32::from_rgb(56, 189, 248),  // Sky
        Color32::from_rgb(167, 139, 250), // Violet
        Color32::from_rgb(251, 113, 133), // Rose
        Color32::from_rgb(251, 191, 36),  // Amber
        Color32::from_rgb(52, 211, 153),  // Emerald
        Color32::from_rgb(34, 211, 238),  // Cyan
        Color32::from_rgb(129, 140, 248), // Indigo
        Color32::from_rgb(251, 146, 60),  // Coral/Orange
        Color32::from_rgb(45, 212, 191),  // Teal
        Color32::from_rgb(232, 121, 249), // Fuchsia
    ];
    const LIGHT_COLORS: [Color32; 10] = [
        Color32::from_rgb(2, 132, 199),  // Sky
        Color32::from_rgb(124, 58, 237), // Violet
        Color32::from_rgb(225, 29, 72),  // Rose
        Color32::from_rgb(217, 119, 6),  // Amber
        Color32::from_rgb(5, 150, 105),  // Emerald
        Color32::from_rgb(8, 145, 178),  // Cyan
        Color32::from_rgb(79, 70, 229),  // Indigo
        Color32::from_rgb(234, 88, 12),  // Orange
        Color32::from_rgb(13, 148, 136), // Teal
        Color32::from_rgb(192, 38, 211), // Fuchsia
    ];

    let mut hash: u32 = 2_166_136_261;
    for byte in key.bytes() {
        hash ^= u32::from(byte.to_ascii_lowercase());
        hash = hash.wrapping_mul(16_777_619);
    }
    let idx = (hash as usize) % DARK_COLORS.len();
    if dark {
        DARK_COLORS[idx]
    } else {
        LIGHT_COLORS[idx]
    }
}

/// First uppercase alphanumeric character of an app name for circular avatars.
pub fn app_initial(name: &str) -> String {
    name.chars()
        .find(|c| c.is_alphanumeric())
        .map(|c| c.to_uppercase().collect::<String>())
        .unwrap_or_else(|| "N".to_string())
}

/// Draws a small rounded colored app emblem with a crisp white bell silhouette.
pub fn draw_mini_bell_icon(ui: &mut Ui, pal: &Palette, size: f32) {
    let (rect, _) = ui.allocate_exact_size(egui::vec2(size, size), egui::Sense::hover());
    if !ui.is_rect_visible(rect) {
        return;
    }
    let painter = ui.painter();
    painter.rect_filled(rect, CornerRadius::same((size * 0.28) as u8), pal.accent);

    let cx = rect.center().x;
    let cy = rect.center().y;
    let s = size / 24.0;

    // Bell dome & skirt
    painter.circle_filled(Pos2::new(cx, cy - 1.5 * s), 4.2 * s, pal.accent_text);
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(cx, cy + 1.4 * s), egui::vec2(9.2 * s, 4.6 * s)),
        CornerRadius::same(2),
        pal.accent_text,
    );
    // Rim & clapper
    painter.rect_filled(
        Rect::from_center_size(Pos2::new(cx, cy + 4.2 * s), egui::vec2(12.0 * s, 2.0 * s)),
        CornerRadius::same(2),
        pal.accent_text,
    );
    painter.circle_filled(Pos2::new(cx, cy + 6.4 * s), 1.6 * s, pal.accent_text);
}

fn blend(a: Color32, b: Color32, t: f32) -> Color32 {
    let inv = 1.0 - t;
    Color32::from_rgb(
        (a.r() as f32 * inv + b.r() as f32 * t).round() as u8,
        (a.g() as f32 * inv + b.g() as f32 * t).round() as u8,
        (a.b() as f32 * inv + b.b() as f32 * t).round() as u8,
    )
}

pub fn resolve_dark_mode(mode: ThemeMode) -> bool {
    match mode {
        ThemeMode::Dark => true,
        ThemeMode::Light => false,
        ThemeMode::System => detect_windows_dark_mode(),
    }
}

#[cfg(windows)]
pub fn detect_windows_dark_mode() -> bool {
    use windows::core::w;
    use windows::Win32::System::Registry::{
        RegGetValueW, HKEY_CURRENT_USER, RRF_RT_REG_DWORD,
    };

    let mut value: u32 = 0;
    let mut size: u32 = std::mem::size_of::<u32>() as u32;
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"),
            w!("AppsUseLightTheme"),
            RRF_RT_REG_DWORD,
            None,
            Some((&mut value as *mut u32).cast()),
            Some(&mut size),
        )
    };
    if status.is_ok() {
        value == 0
    } else {
        true
    }
}

#[cfg(not(windows))]
pub fn detect_windows_dark_mode() -> bool {
    true
}

#[cfg(windows)]
pub fn apply_dwm_dark_titlebar(hwnd: isize, dark: bool) {
    use windows::Win32::Foundation::{BOOL, HWND};
    use windows::Win32::Graphics::Dwm::{DwmSetWindowAttribute, DWMWA_USE_IMMERSIVE_DARK_MODE};

    if hwnd == 0 {
        return;
    }
    let val = BOOL::from(dark);
    unsafe {
        let _ = DwmSetWindowAttribute(
            HWND(hwnd as *mut core::ffi::c_void),
            DWMWA_USE_IMMERSIVE_DARK_MODE,
            (&val as *const BOOL).cast(),
            std::mem::size_of::<BOOL>() as u32,
        );
    }
}

#[cfg(not(windows))]
pub fn apply_dwm_dark_titlebar(_hwnd: isize, _dark: bool) {}

pub fn apply_win11_theme(ctx: &egui::Context, dark: bool, preset: AccentPreset) -> Palette {
    let pal = Palette::for_theme(dark, preset);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.window_fill = pal.window_bg;
    visuals.panel_fill = pal.window_bg;
    visuals.faint_bg_color = pal.card_bg;
    visuals.extreme_bg_color = if dark {
        blend(pal.window_bg, Color32::BLACK, 0.25)
    } else {
        Color32::WHITE
    };
    visuals.selection.bg_fill = pal.accent_soft;
    visuals.selection.stroke = Stroke::new(1.0_f32, pal.accent);

    visuals.widgets.noninteractive.bg_fill = pal.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.card_border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(8);

    visuals.widgets.inactive.bg_fill = pal.badge_bg;
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.card_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(8);

    visuals.widgets.hovered.bg_fill = pal.card_hover_bg;
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    visuals.widgets.hovered.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(8);

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.accent_text);
    visuals.widgets.active.corner_radius = CornerRadius::same(8);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 7.0);
    style.spacing.button_padding = egui::vec2(11.0, 6.0);
    ctx.set_style(style);

    pal
}

pub fn configure_fonts(ctx: &egui::Context) {
    let mut fonts = FontDefinitions::default();
    let mut loaded_any = false;

    let candidates = [
        ("segoe_ui", r"C:\Windows\Fonts\segoeui.ttf"),
        ("segoe_sym", r"C:\Windows\Fonts\seguisym.ttf"),
    ];

    for (name, path_str) in candidates {
        let path = Path::new(path_str);
        if let Ok(bytes) = std::fs::read(path) {
            fonts
                .font_data
                .insert(name.to_string(), FontData::from_owned(bytes).into());
            if let Some(prop) = fonts.families.get_mut(&FontFamily::Proportional) {
                if name == "segoe_ui" {
                    prop.insert(0, name.to_string());
                } else {
                    prop.push(name.to_string());
                }
            }
            loaded_any = true;
        }
    }

    if loaded_any {
        ctx.set_fonts(fonts);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn app_color_is_deterministic_and_case_insensitive() {
        assert_eq!(app_color("Slack", true), app_color("slack", true));
        assert_eq!(app_color("Discord", false), app_color("DISCORD", false));
    }

    #[test]
    fn app_initial_handles_names_and_empty_inputs() {
        assert_eq!(app_initial("Microsoft Teams"), "M");
        assert_eq!(app_initial("  zalo"), "Z");
        assert_eq!(app_initial("..."), "N");
        assert_eq!(app_initial(""), "N");
    }
}
