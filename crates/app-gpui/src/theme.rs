use gpui_kit::{Hsla, Pixels, Rgba, hsla, px, rgb, rgba};
use serde::{Deserialize, Serialize};
use std::borrow::Cow;
use umuryango_core_domain::UserThemePrefs;

pub const FONT_FAMILY: &str = "Bai Jamjuree";

pub const RADIUS_SM: f32 = 6.0;
pub const RADIUS_MD: f32 = 8.0;
pub const RADIUS_LG: f32 = 10.0;
pub const RADIUS_XL: f32 = 14.0;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum ThemeMode {
    Light,
    Dark,
}

impl ThemeMode {
    pub fn is_dark(&self) -> bool {
        matches!(self, ThemeMode::Dark)
    }

    pub fn toggle(&self) -> Self {
        match self {
            ThemeMode::Light => ThemeMode::Dark,
            ThemeMode::Dark => ThemeMode::Light,
        }
    }
}

fn default_hero_accent() -> String {
    "#FFC700".to_string()
}

/// Customizable palette configuration stored in state and persisted in SQLite.
/// Brand primary royal purple & gold follow AGENTS.md Rule 3; neutrals follow shadcn preset `b4Fywy`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ThemeConfig {
    pub primary: String, // #5B3FA8 (Main primary buttons, active navigation, brand accents)
    pub primary_hover: String, // #7862b0 (Hover states, active highlights)
    pub primary_pressed: String, // #4e3d7a (Pressed button states, strong badges)
    pub primary_deep: String, // #362958 (Deep containers, dark-tinted active pills)
    #[serde(default = "default_hero_accent")]
    pub hero_accent: String, // #FFC700 (Hero Current Balance card & primary Handover CTA)
    pub dark_canvas: String, // #120D1E (Dark Mode app background)
    pub dark_surface: String, // #1D1631 (Dark Mode cards, sidebar, modals, inputs)
    pub text_muted: String, // #B3ACC4 (Dark Mode muted text; Light Mode defaults to #575166)
    pub light_border: String, // #E5E2EE (Light Mode input/card borders)
    pub light_canvas: String, // #F7F6FA (Light Mode main app background)
    pub light_surface: String, // #FFFFFF (Light Mode cards, sidebar, modals, inputs)
}

impl Default for ThemeConfig {
    fn default() -> Self {
        Self {
            primary: "#5B3FA8".to_string(),
            primary_hover: "#7862b0".to_string(),
            primary_pressed: "#4e3d7a".to_string(),
            primary_deep: "#362958".to_string(),
            hero_accent: default_hero_accent(),
            dark_canvas: "#120D1E".to_string(),
            dark_surface: "#1D1631".to_string(),
            text_muted: "#B3ACC4".to_string(),
            light_border: "#E5E2EE".to_string(),
            light_canvas: "#F7F6FA".to_string(),
            light_surface: "#FFFFFF".to_string(),
        }
    }
}

impl From<&UserThemePrefs> for ThemeConfig {
    fn from(p: &UserThemePrefs) -> Self {
        let dark_canvas = if matches!(
            p.dark_canvas.trim().to_ascii_lowercase().as_str(),
            "" | "#0a0a0a" | "#0b090a" | "#120d20" | "#130e20"
        ) {
            "#120D1E".to_string()
        } else {
            p.dark_canvas.clone()
        };
        let dark_surface = if matches!(
            p.dark_surface.trim().to_ascii_lowercase().as_str(),
            "" | "#171717" | "#161a1d" | "#1c1530"
        ) {
            "#1D1631".to_string()
        } else {
            p.dark_surface.clone()
        };
        let light_canvas = if matches!(
            p.light_canvas.trim().to_ascii_lowercase().as_str(),
            "" | "#ffffff" | "#f5f3f4"
        ) {
            "#F7F6FA".to_string()
        } else {
            p.light_canvas.clone()
        };
        let text_muted = if matches!(
            p.text_muted.trim().to_ascii_lowercase().as_str(),
            "" | "#a1a1a1"
        ) {
            "#B3ACC4".to_string()
        } else {
            p.text_muted.clone()
        };
        Self {
            primary: p.primary.clone(),
            primary_hover: p.primary_hover.clone(),
            primary_pressed: p.primary_pressed.clone(),
            primary_deep: p.primary_deep.clone(),
            hero_accent: default_hero_accent(),
            dark_canvas,
            dark_surface,
            text_muted,
            light_border: p.light_border.clone(),
            light_canvas,
            light_surface: p.light_surface.clone(),
        }
    }
}

impl ThemeConfig {
    pub fn from_prefs(p: &UserThemePrefs) -> Self {
        Self::from(p)
    }

    pub fn to_prefs(&self, mode: ThemeMode) -> UserThemePrefs {
        UserThemePrefs {
            theme_mode: match mode {
                ThemeMode::Light => "light".to_string(),
                ThemeMode::Dark => "dark".to_string(),
            },
            primary: self.primary.clone(),
            primary_hover: self.primary_hover.clone(),
            primary_pressed: self.primary_pressed.clone(),
            primary_deep: self.primary_deep.clone(),
            dark_canvas: self.dark_canvas.clone(),
            dark_surface: self.dark_surface.clone(),
            text_muted: self.text_muted.clone(),
            light_border: self.light_border.clone(),
            light_canvas: self.light_canvas.clone(),
            light_surface: self.light_surface.clone(),
        }
    }
}

/// Fully derived dynamic semantic tokens for either Light or Dark mode.
#[derive(Debug, Clone)]
pub struct SemanticTheme {
    pub mode: ThemeMode,
    pub font_family: &'static str,
    pub radius_base: f32,

    // Backgrounds
    pub bg_canvas: Hsla,
    pub bg_surface: Hsla,
    pub bg_elevated: Hsla,

    // Typography & Borders
    pub text_primary: Hsla,
    pub text_secondary: Hsla,
    pub text_muted: Hsla,
    pub border_subtle: Hsla,
    pub ring: Hsla,

    // Primary Royal Purple & Gold Spectrum (Main Brand Primary + Gold Accent)
    pub primary: Hsla,
    pub primary_hover: Hsla,
    pub primary_pressed: Hsla,
    pub primary_deep: Hsla,
    pub accent_primary: Hsla,
    pub accent_secondary: Hsla,

    // Financial & Semantic Indicators
    pub income_color: Hsla,
    pub expense_color: Hsla,
    pub handover_color: Hsla,
    pub warning_color: Hsla,

    // Chart Palette (chart-1..5, royal purple & gold preserved as chart-1..2)
    pub chart_colors: [Hsla; 5],

    // Hex strings for chart components and tooltips
    pub bg_canvas_hex: String,
    pub bg_surface_hex: String,
    pub bg_elevated_hex: String,
    pub text_primary_hex: String,
    pub text_secondary_hex: String,
    pub text_muted_hex: String,
    pub primary_hex: String,
    pub income_hex: String,
    pub expense_hex: String,
    pub handover_hex: String,
}

impl SemanticTheme {
    pub fn from_config(config: &ThemeConfig, mode: ThemeMode) -> Self {
        Self::from_config_with_radius(config, mode, RADIUS_LG)
    }

    pub fn from_config_with_radius(
        config: &ThemeConfig,
        mode: ThemeMode,
        radius_base: f32,
    ) -> Self {
        let radius_base = radius_base.max(0.0);
        let hero_hex = if config.hero_accent.trim().is_empty() {
            "#FFC700"
        } else {
            config.hero_accent.as_str()
        };
        let primary_hsla = hex_to_hsla(&config.primary);
        let hero_hsla = hex_to_hsla(hero_hex);
        let chart_colors = [
            primary_hsla,
            hero_hsla,
            hex_to_hsla("#737373"),
            hex_to_hsla("#525252"),
            hex_to_hsla("#262626"),
        ];

        match mode {
            ThemeMode::Light => {
                let muted_hex = if matches!(
                    config.text_muted.to_ascii_lowercase().as_str(),
                    "#a1a1a1" | "#b3acc4" | "#737373"
                ) {
                    "#575166"
                } else {
                    config.text_muted.as_str()
                };
                let light_elevated = hsla(
                    primary_hsla.h,
                    (primary_hsla.s * 0.45).min(0.35),
                    0.945,
                    1.0,
                );
                let light_elevated_hex = crate::theme_presets::hsla_to_hex(light_elevated);
                Self {
                    mode,
                    font_family: FONT_FAMILY,
                    radius_base,
                    bg_canvas: hex_to_hsla(&config.light_canvas),
                    bg_surface: hex_to_hsla(&config.light_surface),
                    bg_elevated: light_elevated,
                    text_primary: hex_to_hsla("#18131F"),
                    text_secondary: hex_to_hsla("#18131F"),
                    text_muted: hex_to_hsla(muted_hex),
                    border_subtle: hex_to_hsla(&config.light_border),
                    ring: primary_hsla,
                    primary: primary_hsla,
                    primary_hover: hex_to_hsla(&config.primary_hover),
                    primary_pressed: hex_to_hsla(&config.primary_pressed),
                    primary_deep: hex_to_hsla(&config.primary_deep),
                    accent_primary: primary_hsla,
                    accent_secondary: hero_hsla,
                    income_color: hex_to_hsla("#087A52"),
                    expense_color: hex_to_hsla("#C22F2F"),
                    handover_color: hex_to_hsla(&config.primary_deep),
                    warning_color: hex_to_hsla("#C25E00"),
                    chart_colors,

                    bg_canvas_hex: config.light_canvas.clone(),
                    bg_surface_hex: config.light_surface.clone(),
                    bg_elevated_hex: light_elevated_hex,
                    text_primary_hex: "#18131F".to_string(),
                    text_secondary_hex: "#18131F".to_string(),
                    text_muted_hex: muted_hex.to_string(),
                    primary_hex: config.primary.clone(),
                    income_hex: "#087A52".to_string(),
                    expense_hex: "#C22F2F".to_string(),
                    handover_hex: config.primary_deep.clone(),
                }
            }
            ThemeMode::Dark => {
                let dark_fg_hex = if matches!(
                    config.light_surface.to_ascii_lowercase().as_str(),
                    "#ffffff" | "#fafafa"
                ) {
                    "#F4F2F8"
                } else {
                    config.light_surface.as_str()
                };
                let dark_surf = hex_to_hsla(&config.dark_surface);
                let dark_elevated = hsla(
                    dark_surf.h,
                    (dark_surf.s * 1.05).min(0.50),
                    (dark_surf.l + 0.055).min(0.30),
                    1.0,
                );
                let dark_elevated_hex = crate::theme_presets::hsla_to_hex(dark_elevated);
                let dark_accent = hsla(
                    primary_hsla.h,
                    if primary_hsla.s < 0.08 {
                        primary_hsla.s
                    } else {
                        (primary_hsla.s * 1.15).clamp(0.35, 0.92)
                    },
                    primary_hsla.l.max(0.72),
                    1.0,
                );
                Self {
                    mode,
                    font_family: FONT_FAMILY,
                    radius_base,
                    bg_canvas: hex_to_hsla(&config.dark_canvas),
                    bg_surface: dark_surf,
                    bg_elevated: dark_elevated,
                    text_primary: hex_to_hsla(dark_fg_hex),
                    text_secondary: hex_to_hsla(dark_fg_hex),
                    text_muted: hex_to_hsla(&config.text_muted),
                    border_subtle: hex_to_hsla("#ffffff14"),
                    ring: dark_accent,
                    primary: primary_hsla,
                    primary_hover: hex_to_hsla(&config.primary_hover),
                    primary_pressed: hex_to_hsla(&config.primary_pressed),
                    primary_deep: hex_to_hsla(&config.primary_deep),
                    accent_primary: dark_accent,
                    accent_secondary: hero_hsla,
                    income_color: hex_to_hsla("#34D399"),
                    expense_color: hex_to_hsla("#F87171"),
                    handover_color: hero_hsla,
                    warning_color: hex_to_hsla("#FB923C"),
                    chart_colors,

                    bg_canvas_hex: config.dark_canvas.clone(),
                    bg_surface_hex: config.dark_surface.clone(),
                    bg_elevated_hex: dark_elevated_hex,
                    text_primary_hex: dark_fg_hex.to_string(),
                    text_secondary_hex: dark_fg_hex.to_string(),
                    text_muted_hex: config.text_muted.clone(),
                    primary_hex: config.primary.clone(),
                    income_hex: "#34D399".to_string(),
                    expense_hex: "#F87171".to_string(),
                    handover_hex: hero_hex.to_string(),
                }
            }
        }
    }

    pub fn with_radius_base(mut self, radius_base: f32) -> Self {
        self.radius_base = radius_base.max(0.0);
        self
    }

    #[inline]
    pub fn radius_sm(&self) -> Pixels {
        px((self.radius_base - 4.0).max(0.0))
    }

    #[inline]
    pub fn radius_md(&self) -> Pixels {
        px((self.radius_base - 2.0).max(0.0))
    }

    #[inline]
    pub fn radius_lg(&self) -> Pixels {
        px(self.radius_base.max(0.0))
    }

    #[inline]
    pub fn radius_xl(&self) -> Pixels {
        if self.radius_base <= 0.0 {
            px(0.0)
        } else {
            px(self.radius_base + 4.0)
        }
    }

    #[inline]
    pub fn radius_2xl(&self) -> Pixels {
        if self.radius_base <= 0.0 {
            px(0.0)
        } else {
            px(self.radius_base + 8.0)
        }
    }
}

/// Helper converting a hex string into `gpui::Hsla` with explicit alpha.
impl SemanticTheme {
    /// Mirrors the semantic tokens into the gpui-kit component theme so kit
    /// widgets follow the app palette and radius scale.
    /// Call after every theme or palette change.
    pub fn apply_to_kit(&self, cx: &mut gpui_kit::App) {
        let on_primary = if self.mode.is_dark() {
            self.text_primary
        } else {
            self.bg_surface
        };

        let kit = gpui_kit::component::Theme::global_mut(cx);
        kit.mode = match self.mode {
            ThemeMode::Light => gpui_kit::component::ThemeMode::Light,
            ThemeMode::Dark => gpui_kit::component::ThemeMode::Dark,
        };
        kit.radius = self.radius_md();
        kit.radius_lg = self.radius_lg();
        kit.window_radius = self.radius_xl();
        kit.primary = self.primary;
        kit.primary_hover = self.primary_hover;
        kit.primary_active = self.primary_pressed;
        kit.primary_foreground = on_primary;
        kit.tokens.primary = self.primary.into();
        kit.tokens.primary_hover = self.primary_hover.into();
        kit.tokens.primary_active = self.primary_pressed.into();
        kit.tokens.primary_foreground = on_primary.into();
        kit.caret = self.accent_primary;
        kit.ring = self.ring;
        kit.selection = self.accent_primary.opacity(0.3);
        kit.foreground = self.text_primary;
        kit.muted_foreground = self.text_muted;
        kit.background = self.bg_canvas;
        kit.border = self.border_subtle;
        kit.input = self.border_subtle;
        kit.muted = self.bg_elevated;
        kit.accent = self.bg_elevated;
        kit.accent_foreground = self.text_primary;
        kit.popover = self.bg_surface;
        kit.popover_foreground = self.text_secondary;
        gpui_kit::component::Theme::sync_base(cx);

        gpui_kit::component::set_icon_resolver(cx, |path, _| {
            use gpui_kit::component::{IconName, IconNamed};
            if path == IconName::Check.path().as_ref() {
                Some(crate::components::icon::AppIcon::Check.asset_path().into())
            } else {
                None
            }
        });
    }
}

pub fn hex_to_hsla_alpha(hex: &str, alpha: f32) -> Hsla {
    let mut h = hex_to_hsla(hex);
    h.a = alpha;
    h
}

/// Helper converting `#RRGGBB` or `#RRGGBBAA` strings into `gpui::Rgba`.
pub fn hex_to_rgba(hex: &str) -> Rgba {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() >= 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(0);
        let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(0);
        let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(0);
        let a = if clean.len() >= 8 {
            u8::from_str_radix(&clean[6..8], 16).unwrap_or(255)
        } else {
            255
        };
        let val = ((r as u32) << 24) | ((g as u32) << 16) | ((b as u32) << 8) | (a as u32);
        rgba(val)
    } else {
        rgb(0x000000)
    }
}

/// Helper converting a hex string into `gpui::Hsla`.
pub fn hex_to_hsla(hex: &str) -> Hsla {
    let clean = hex.trim().trim_start_matches('#');
    if clean.len() >= 6 {
        let r = u8::from_str_radix(&clean[0..2], 16).unwrap_or(0) as f32 / 255.0;
        let g = u8::from_str_radix(&clean[2..4], 16).unwrap_or(0) as f32 / 255.0;
        let b = u8::from_str_radix(&clean[4..6], 16).unwrap_or(0) as f32 / 255.0;
        let a = if clean.len() >= 8 {
            u8::from_str_radix(&clean[6..8], 16).unwrap_or(255) as f32 / 255.0
        } else {
            1.0
        };

        let max = r.max(g).max(b);
        let min = r.min(g).min(b);
        let l = (max + min) / 2.0;

        if (max - min).abs() < 1e-5 {
            hsla(0.0, 0.0, l, a)
        } else {
            let d = max - min;
            let s = if l > 0.5 {
                d / (2.0 - max - min)
            } else {
                d / (max + min)
            };
            let mut h = if (max - r).abs() < 1e-5 {
                (g - b) / d + (if g < b { 6.0 } else { 0.0 })
            } else if (max - g).abs() < 1e-5 {
                (b - r) / d + 2.0
            } else {
                (r - g) / d + 4.0
            };
            h /= 6.0;
            hsla(h, s, l, a)
        }
    } else {
        hsla(0.0, 0.0, 0.0, 1.0)
    }
}

/// Bundles the 4 Bai Jamjuree TrueType font weights (400..700) at compile time
pub fn archivo_font_bytes() -> Vec<Cow<'static, [u8]>> {
    vec![
        Cow::Borrowed(include_bytes!("../assets/fonts/BaiJamjuree-Regular.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/BaiJamjuree-Medium.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/BaiJamjuree-SemiBold.ttf")),
        Cow::Borrowed(include_bytes!("../assets/fonts/BaiJamjuree-Bold.ttf")),
    ]
}
