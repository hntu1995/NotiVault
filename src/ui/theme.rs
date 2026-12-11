use std::path::Path;

use egui::{Color32, CornerRadius, FontData, FontDefinitions, FontFamily, Stroke, Visuals};

use crate::model::ThemeMode;

#[derive(Debug, Clone, Copy)]
pub struct Palette {
    pub dark: bool,
    pub window_bg: Color32,
    pub sidebar_bg: Color32,
    pub card_bg: Color32,
    pub card_pinned_bg: Color32,
    pub card_border: Color32,
    pub accent: Color32,
    pub accent_text: Color32,
    pub text_primary: Color32,
    pub text_secondary: Color32,
    pub badge_bg: Color32,
    pub success: Color32,
    pub warning: Color32,
    pub danger: Color32,
}

impl Palette {
    pub fn for_dark(dark: bool) -> Self {
        if dark {
            Self {
                dark: true,
                window_bg: Color32::from_rgb(32, 32, 32),       // #202020
                sidebar_bg: Color32::from_rgb(28, 28, 28),      // #1C1C1C
                card_bg: Color32::from_rgb(43, 43, 43),         // #2B2B2B
                card_pinned_bg: Color32::from_rgb(40, 48, 60),  // Subtle tint for pinned
                card_border: Color32::from_rgb(58, 58, 58),     // #3A3A3A
                accent: Color32::from_rgb(96, 205, 255),        // #60CDFF
                accent_text: Color32::from_rgb(16, 24, 32),
                text_primary: Color32::from_rgb(245, 245, 245),
                text_secondary: Color32::from_rgb(176, 176, 176),
                badge_bg: Color32::from_rgb(56, 56, 56),
                success: Color32::from_rgb(108, 203, 95),
                warning: Color32::from_rgb(252, 225, 0),
                danger: Color32::from_rgb(255, 153, 164),
            }
        } else {
            Self {
                dark: false,
                window_bg: Color32::from_rgb(243, 243, 243),    // #F3F3F3
                sidebar_bg: Color32::from_rgb(237, 237, 237),   // #EDEDED
                card_bg: Color32::from_rgb(255, 255, 255),      // #FFFFFF
                card_pinned_bg: Color32::from_rgb(240, 246, 255),
                card_border: Color32::from_rgb(224, 224, 224),  // #E0E0E0
                accent: Color32::from_rgb(0, 103, 192),         // #0067C0
                accent_text: Color32::WHITE,
                text_primary: Color32::from_rgb(26, 26, 26),
                text_secondary: Color32::from_rgb(96, 96, 96),
                badge_bg: Color32::from_rgb(232, 234, 238),
                success: Color32::from_rgb(15, 123, 15),
                warning: Color32::from_rgb(157, 93, 0),
                danger: Color32::from_rgb(196, 43, 28),
            }
        }
    }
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

pub fn apply_win11_theme(ctx: &egui::Context, dark: bool) -> Palette {
    let pal = Palette::for_dark(dark);
    let mut visuals = if dark {
        Visuals::dark()
    } else {
        Visuals::light()
    };

    visuals.window_fill = pal.window_bg;
    visuals.panel_fill = pal.window_bg;
    visuals.faint_bg_color = pal.card_bg;
    visuals.extreme_bg_color = if dark {
        Color32::from_rgb(24, 24, 24)
    } else {
        Color32::WHITE
    };
    visuals.selection.bg_fill = pal.accent;
    visuals.selection.stroke = Stroke::new(1.0_f32, pal.accent_text);

    visuals.widgets.noninteractive.bg_fill = pal.card_bg;
    visuals.widgets.noninteractive.bg_stroke = Stroke::new(1.0_f32, pal.card_border);
    visuals.widgets.noninteractive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.noninteractive.corner_radius = CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = if dark {
        Color32::from_rgb(50, 50, 50)
    } else {
        Color32::from_rgb(252, 252, 252)
    };
    visuals.widgets.inactive.bg_stroke = Stroke::new(1.0_f32, pal.card_border);
    visuals.widgets.inactive.fg_stroke = Stroke::new(1.0_f32, pal.text_primary);
    visuals.widgets.inactive.corner_radius = CornerRadius::same(6);

    visuals.widgets.hovered.bg_fill = if dark {
        Color32::from_rgb(62, 62, 62)
    } else {
        Color32::from_rgb(235, 241, 248)
    };
    visuals.widgets.hovered.bg_stroke = Stroke::new(1.0_f32, pal.accent);
    visuals.widgets.hovered.corner_radius = CornerRadius::same(6);

    visuals.widgets.active.bg_fill = pal.accent;
    visuals.widgets.active.fg_stroke = Stroke::new(1.0_f32, pal.accent_text);
    visuals.widgets.active.corner_radius = CornerRadius::same(6);

    ctx.set_visuals(visuals);

    let mut style = (*ctx.style()).clone();
    style.spacing.item_spacing = egui::vec2(8.0, 6.0);
    style.spacing.button_padding = egui::vec2(10.0, 5.0);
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
