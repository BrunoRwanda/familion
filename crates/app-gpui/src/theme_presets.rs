//! Studio theme presets, brand/hero color swatches, hex validation, HSL spectrum
//! derivation, and WCAG contrast helpers for UI customization.

use gpui_kit::{Hsla, hsla};

use crate::theme::{ThemeConfig, hex_to_hsla};

#[derive(Debug, Clone, Copy)]
pub struct ThemePreset {
    pub slug: &'static str,
    pub label_key: &'static str,
    pub desc_key: &'static str,
    pub primary: &'static str,
    pub primary_hover: &'static str,
    pub primary_pressed: &'static str,
    pub primary_deep: &'static str,
    pub hero_accent: &'static str,
    pub dark_canvas: &'static str,
    pub dark_surface: &'static str,
    pub text_muted: &'static str,
    pub light_border: &'static str,
    pub light_canvas: &'static str,
    pub light_surface: &'static str,
}

impl ThemePreset {
    pub fn to_config(self) -> ThemeConfig {
        ThemeConfig {
            primary: self.primary.to_string(),
            primary_hover: self.primary_hover.to_string(),
            primary_pressed: self.primary_pressed.to_string(),
            primary_deep: self.primary_deep.to_string(),
            hero_accent: self.hero_accent.to_string(),
            dark_canvas: self.dark_canvas.to_string(),
            dark_surface: self.dark_surface.to_string(),
            text_muted: self.text_muted.to_string(),
            light_border: self.light_border.to_string(),
            light_canvas: self.light_canvas.to_string(),
            light_surface: self.light_surface.to_string(),
        }
    }

    pub fn matches_config(&self, cfg: &ThemeConfig) -> bool {
        cfg.primary.eq_ignore_ascii_case(self.primary)
            && cfg.hero_accent.eq_ignore_ascii_case(self.hero_accent)
            && cfg.dark_canvas.eq_ignore_ascii_case(self.dark_canvas)
            && cfg.dark_surface.eq_ignore_ascii_case(self.dark_surface)
    }
}

pub const STUDIO_PRESETS: &[ThemePreset] = &[
    ThemePreset {
        slug: "familion_royal",
        label_key: "settings.preset_familion_royal",
        desc_key: "settings.preset_familion_royal_desc",
        primary: "#5B3FA8",
        primary_hover: "#7862B0",
        primary_pressed: "#4E3D7A",
        primary_deep: "#362958",
        hero_accent: "#FFC700",
        dark_canvas: "#120D1E",
        dark_surface: "#1D1631",
        text_muted: "#B3ACC4",
        light_border: "#E5E2EE",
        light_canvas: "#F7F6FA",
        light_surface: "#FFFFFF",
    },
    ThemePreset {
        slug: "midnight_slate",
        label_key: "settings.preset_midnight_slate",
        desc_key: "settings.preset_midnight_slate_desc",
        primary: "#3B82F6",
        primary_hover: "#60A5FA",
        primary_pressed: "#2563EB",
        primary_deep: "#1E3A8A",
        hero_accent: "#FFC700",
        dark_canvas: "#0B0F17",
        dark_surface: "#131A26",
        text_muted: "#94A3B8",
        light_border: "#E2E8F0",
        light_canvas: "#F8FAFC",
        light_surface: "#FFFFFF",
    },
    ThemePreset {
        slug: "emerald_vault",
        label_key: "settings.preset_emerald_vault",
        desc_key: "settings.preset_emerald_vault_desc",
        primary: "#059669",
        primary_hover: "#10B981",
        primary_pressed: "#047857",
        primary_deep: "#064E3B",
        hero_accent: "#F59E0B",
        dark_canvas: "#081310",
        dark_surface: "#10211C",
        text_muted: "#9CB3AC",
        light_border: "#DCEAE5",
        light_canvas: "#F4F9F7",
        light_surface: "#FFFFFF",
    },
    ThemePreset {
        slug: "ocean_sapphire",
        label_key: "settings.preset_ocean_sapphire",
        desc_key: "settings.preset_ocean_sapphire_desc",
        primary: "#0284C7",
        primary_hover: "#0EA5E9",
        primary_pressed: "#0369A1",
        primary_deep: "#0C4A6E",
        hero_accent: "#38BDF8",
        dark_canvas: "#09121C",
        dark_surface: "#111F30",
        text_muted: "#9AB0C7",
        light_border: "#DCE7F2",
        light_canvas: "#F4F8FC",
        light_surface: "#FFFFFF",
    },
    ThemePreset {
        slug: "crimson_rose",
        label_key: "settings.preset_crimson_rose",
        desc_key: "settings.preset_crimson_rose_desc",
        primary: "#E11D48",
        primary_hover: "#F43F5E",
        primary_pressed: "#BE123C",
        primary_deep: "#881337",
        hero_accent: "#FBBF24",
        dark_canvas: "#160C11",
        dark_surface: "#24141C",
        text_muted: "#C2A3B0",
        light_border: "#EFE0E6",
        light_canvas: "#FAF5F7",
        light_surface: "#FFFFFF",
    },
    ThemePreset {
        slug: "pure_obsidian",
        label_key: "settings.preset_pure_obsidian",
        desc_key: "settings.preset_pure_obsidian_desc",
        primary: "#52525B",
        primary_hover: "#71717A",
        primary_pressed: "#3F3F46",
        primary_deep: "#27272A",
        hero_accent: "#FFC700",
        dark_canvas: "#09090B",
        dark_surface: "#141417",
        text_muted: "#A1A1AA",
        light_border: "#E4E4E7",
        light_canvas: "#F4F4F5",
        light_surface: "#FFFFFF",
    },
];

pub const BRAND_ACCENT_SWATCHES: &[(&str, &str)] = &[
    ("Royal Purple", "#5B3FA8"),
    ("Indigo", "#4F46E5"),
    ("Sapphire", "#0284C7"),
    ("Emerald", "#059669"),
    ("Teal", "#0D9488"),
    ("Amber", "#D97706"),
    ("Rose", "#E11D48"),
    ("Graphite", "#52525B"),
];

pub const HERO_CARD_SWATCHES: &[(&str, &str)] = &[
    ("Sunflower Gold", "#FFC700"),
    ("Warm Amber", "#F59E0B"),
    ("Royal Purple", "#5B3FA8"),
    ("Emerald", "#059669"),
    ("Sapphire", "#0284C7"),
    ("Sky", "#38BDF8"),
    ("Rose", "#E11D48"),
    ("Obsidian", "#18181B"),
];

/// Normalizes a `#RGB`, `RGB`, `#RRGGBB`, or `RRGGBB` input into uppercase `#RRGGBB`.
pub fn normalize_hex_color(raw: &str) -> Option<String> {
    let clean = raw.trim().trim_start_matches('#');
    match clean.len() {
        3 if clean.chars().all(|c| c.is_ascii_hexdigit()) => {
            let mut out = String::with_capacity(7);
            out.push('#');
            for ch in clean.chars() {
                let up = ch.to_ascii_uppercase();
                out.push(up);
                out.push(up);
            }
            Some(out)
        }
        6 if clean.chars().all(|c| c.is_ascii_hexdigit()) => {
            Some(format!("#{}", clean.to_ascii_uppercase()))
        }
        _ => None,
    }
}

/// Converts `Hsla` back into `#RRGGBB`.
pub fn hsla_to_hex(c: Hsla) -> String {
    let (r, g, b) = hsl_to_rgb(c.h, c.s, c.l);
    let ru = (r.clamp(0.0, 1.0) * 255.0).round() as u8;
    let gu = (g.clamp(0.0, 1.0) * 255.0).round() as u8;
    let bu = (b.clamp(0.0, 1.0) * 255.0).round() as u8;
    format!("#{ru:02X}{gu:02X}{bu:02X}")
}

fn hsl_to_rgb(h: f32, s: f32, l: f32) -> (f32, f32, f32) {
    if s.abs() < 1e-5 {
        return (l, l, l);
    }
    let q = if l < 0.5 {
        l * (1.0 + s)
    } else {
        l + s - l * s
    };
    let p = 2.0 * l - q;
    let hue_to_rgb = |mut t: f32| -> f32 {
        if t < 0.0 {
            t += 1.0;
        }
        if t > 1.0 {
            t -= 1.0;
        }
        if t < 1.0 / 6.0 {
            p + (q - p) * 6.0 * t
        } else if t < 0.5 {
            q
        } else if t < 2.0 / 3.0 {
            p + (q - p) * (2.0 / 3.0 - t) * 6.0
        } else {
            p
        }
    };
    (
        hue_to_rgb(h + 1.0 / 3.0),
        hue_to_rgb(h),
        hue_to_rgb(h - 1.0 / 3.0),
    )
}

/// Returns `true` when `c` is visually bright enough to require dark ink (`#18131F`)
/// for WCAG contrast (e.g. Sunflower Gold `#FFC700`, Amber, Sky, Ivory).
pub fn is_light_hsla(c: Hsla) -> bool {
    let (r, g, b) = hsl_to_rgb(c.h, c.s, c.l);
    let lin = |v: f32| -> f32 {
        if v <= 0.03928 {
            v / 12.92
        } else {
            ((v + 0.055) / 1.055).powf(2.4)
        }
    };
    let lum = 0.2126 * lin(r) + 0.7152 * lin(g) + 0.0722 * lin(b);
    lum > 0.34
}

/// Auto-derives `(primary, hover, pressed, deep)` from a single `#RRGGBB` brand accent.
pub fn derive_brand_spectrum(primary_hex: &str) -> Option<(String, String, String, String)> {
    let norm = normalize_hex_color(primary_hex)?;
    let base = hex_to_hsla(&norm);
    let hover = hsla(base.h, base.s, (base.l + 0.09).clamp(0.18, 0.88), 1.0);
    let pressed = hsla(base.h, base.s, (base.l - 0.08).clamp(0.10, 0.80), 1.0);
    let deep = hsla(base.h, base.s, (base.l - 0.16).clamp(0.08, 0.65), 1.0);
    Some((
        norm,
        hsla_to_hex(hover),
        hsla_to_hex(pressed),
        hsla_to_hex(deep),
    ))
}

/// Updates `config`'s brand accent spectrum (`primary`, `hover`, `pressed`, `deep`)
/// from a validated hex color.
pub fn apply_brand_accent(config: &mut ThemeConfig, raw_hex: &str) -> Option<String> {
    let (primary, hover, pressed, deep) = derive_brand_spectrum(raw_hex)?;
    config.primary = primary.clone();
    config.primary_hover = hover;
    config.primary_pressed = pressed;
    config.primary_deep = deep;
    Some(primary)
}

/// Updates `config.hero_accent` from a validated hex color.
pub fn apply_hero_accent(config: &mut ThemeConfig, raw_hex: &str) -> Option<String> {
    let norm = normalize_hex_color(raw_hex)?;
    config.hero_accent = norm.clone();
    Some(norm)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn normalizes_short_and_full_hex_and_rejects_invalid() {
        assert_eq!(normalize_hex_color("#ffc700"), Some("#FFC700".to_string()));
        assert_eq!(normalize_hex_color("5b3fa8"), Some("#5B3FA8".to_string()));
        assert_eq!(normalize_hex_color("#f0a"), Some("#FF00AA".to_string()));
        assert_eq!(normalize_hex_color("xyz123"), None);
        assert_eq!(normalize_hex_color("#12345"), None);
    }

    #[test]
    fn luminance_picks_dark_ink_for_gold_and_white_ink_for_deep_accents() {
        assert!(is_light_hsla(hex_to_hsla("#FFC700")));
        assert!(is_light_hsla(hex_to_hsla("#38BDF8")));
        assert!(!is_light_hsla(hex_to_hsla("#5B3FA8")));
        assert!(!is_light_hsla(hex_to_hsla("#059669")));
        assert!(!is_light_hsla(hex_to_hsla("#18181B")));
    }

    #[test]
    fn derives_brand_spectrum_and_matches_default_preset() {
        let def = ThemeConfig::default();
        assert!(STUDIO_PRESETS[0].matches_config(&def));

        let mut cfg = def;
        assert_eq!(
            apply_brand_accent(&mut cfg, "#059669"),
            Some("#059669".to_string())
        );
        assert_eq!(cfg.primary, "#059669");
        assert_ne!(cfg.primary_hover, cfg.primary);
        assert_ne!(cfg.primary_deep, cfg.primary);
    }
}
