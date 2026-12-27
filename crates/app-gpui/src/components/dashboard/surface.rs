//! Shared Royal Purple & Royal Gold bento surface tokens and reusable badge/capsule primitives
//! for Familion Dashboard cards.
//!
//! Every color is derived dynamically from [`SemanticTheme`] (Rule 3: 10-color Royal Purple & Gold
//! palette) so both Light Mode, Dark Mode, and user theme customizations stay harmonious.

use gpui_kit::{
    FontWeight, Hsla, IntoElement, ParentElement, Styled, div, hsla, px, relative, svg,
};

use crate::common::PresetRadius;
use crate::components::icon::{AppIcon, IconSize};
use crate::theme::{SemanticTheme, hex_to_hsla};

/// Harmonized Royal Purple & Gold surface tokens for dashboard bento cards.
#[derive(Debug, Clone, Copy)]
pub struct DashboardSurface {
    pub is_dark: bool,
    pub card_bg: Hsla,
    pub card_border: Hsla,
    pub divider: Hsla,
    pub tonal_bg: Hsla,
    pub tonal_hover_bg: Hsla,
    pub tile_bg: Hsla,
    pub tile_hover_bg: Hsla,
    pub tile_border: Hsla,
    pub well_bg: Hsla,
    pub well_border: Hsla,
    pub track_bg: Hsla,
    pub secondary_btn_bg: Hsla,
    pub secondary_btn_hover: Hsla,
    pub secondary_btn_border: Hsla,
    pub emerald: Hsla,
    pub emerald_tint: Hsla,
    pub coral: Hsla,
    pub coral_tint: Hsla,
    pub purple_card_bg: Hsla,
    pub purple_card_hover: Hsla,
    pub purple_card_deep: Hsla,
    pub purple_card_track: Hsla,
    pub gold_card_bg: Hsla,
    pub gold_footer_bg: Hsla,
    pub on_gold_ink: Hsla,
    pub on_gold_muted: Hsla,
    pub on_purple_ink: Hsla,
    pub on_purple_muted: Hsla,
}

impl DashboardSurface {
    pub fn from_theme(theme: &SemanticTheme) -> Self {
        let is_dark = theme.mode.is_dark();
        let gold_card_bg = theme.accent_secondary;
        let gold_footer_bg = hsla(
            gold_card_bg.h,
            gold_card_bg.s,
            (gold_card_bg.l - 0.07).clamp(0.06, 0.92),
            1.0,
        );
        let hero_is_light = crate::theme_presets::is_light_hsla(gold_card_bg);
        let on_gold_ink = if hero_is_light {
            hex_to_hsla("#18131F")
        } else {
            hsla(0.0, 0.0, 1.0, 1.0)
        };
        let on_gold_muted = on_gold_ink.opacity(0.80);
        let on_purple_ink = if crate::theme_presets::is_light_hsla(theme.primary) {
            hex_to_hsla("#18131F")
        } else {
            hsla(0.0, 0.0, 1.0, 1.0)
        };
        let on_purple_muted = on_purple_ink.opacity(0.84);

        let emerald = if is_dark {
            hex_to_hsla("#34D399")
        } else {
            hex_to_hsla("#087A52")
        };
        let coral = if is_dark {
            hex_to_hsla("#F87171")
        } else {
            hex_to_hsla("#C22F2F")
        };

        if is_dark {
            let is_neutral = theme.bg_surface.s < 0.08;
            let tonal_s = if is_neutral { theme.bg_surface.s } else { 0.24 };
            let tonal_hover_s = if is_neutral { theme.bg_surface.s } else { 0.28 };
            let well_s = if is_neutral { theme.bg_surface.s } else { 0.22 };
            let base_l = theme.bg_surface.l;
            Self {
                is_dark,
                card_bg: theme.bg_surface,
                card_border: hsla(0.0, 0.0, 1.0, 0.08),
                divider: hsla(0.0, 0.0, 1.0, 0.06),
                tonal_bg: hsla(theme.bg_surface.h, tonal_s, (base_l + 0.02).min(0.22), 1.0),
                tonal_hover_bg: hsla(0.0, 0.0, 1.0, 0.05),
                tile_bg: hsla(theme.bg_surface.h, tonal_s, (base_l + 0.02).min(0.22), 1.0),
                tile_hover_bg: hsla(
                    theme.bg_surface.h,
                    tonal_hover_s,
                    (base_l + 0.05).min(0.26),
                    1.0,
                ),
                tile_border: hsla(0.0, 0.0, 1.0, 0.06),
                well_bg: hsla(theme.bg_surface.h, well_s, (base_l + 0.015).min(0.20), 1.0),
                well_border: hsla(0.0, 0.0, 1.0, 0.06),
                track_bg: hsla(0.0, 0.0, 1.0, 0.08),
                secondary_btn_bg: hsla(0.0, 0.0, 1.0, 0.04),
                secondary_btn_hover: hsla(0.0, 0.0, 1.0, 0.08),
                secondary_btn_border: hsla(0.0, 0.0, 1.0, 0.10),
                emerald,
                emerald_tint: hex_to_hsla("#34D399").opacity(0.12),
                coral,
                coral_tint: hex_to_hsla("#F87171").opacity(0.12),
                purple_card_bg: theme.primary,
                purple_card_hover: theme.primary_hover,
                purple_card_deep: theme.primary_deep,
                purple_card_track: hsla(theme.primary_hover.h, 0.50, 0.72, 0.38),
                gold_card_bg,
                gold_footer_bg,
                on_gold_ink,
                on_gold_muted,
                on_purple_ink,
                on_purple_muted,
            }
        } else {
            Self {
                is_dark,
                card_bg: theme.bg_surface,
                card_border: hex_to_hsla("#18131F").opacity(0.08),
                divider: hex_to_hsla("#18131F").opacity(0.06),
                tonal_bg: theme.bg_canvas,
                tonal_hover_bg: theme.bg_elevated,
                tile_bg: theme.bg_canvas,
                tile_hover_bg: theme.bg_elevated,
                tile_border: hex_to_hsla("#18131F").opacity(0.07),
                well_bg: theme.bg_canvas,
                well_border: hex_to_hsla("#18131F").opacity(0.07),
                track_bg: hex_to_hsla("#18131F").opacity(0.10),
                secondary_btn_bg: theme.bg_surface,
                secondary_btn_hover: theme.bg_elevated,
                secondary_btn_border: hex_to_hsla("#18131F").opacity(0.12),
                emerald,
                emerald_tint: hex_to_hsla("#087A52").opacity(0.10),
                coral,
                coral_tint: hex_to_hsla("#C22F2F").opacity(0.10),
                purple_card_bg: theme.primary,
                purple_card_hover: theme.primary_hover,
                purple_card_deep: theme.primary_deep,
                purple_card_track: hsla(0.0, 0.0, 1.0, 0.28),
                gold_card_bg,
                gold_footer_bg,
                on_gold_ink,
                on_gold_muted,
                on_purple_ink,
                on_purple_muted,
            }
        }
    }
}

/// Renders a monetary RWF value keeping the numeric figure and muted `RWF` unit together on one line.
pub fn render_rwf_inline(
    amount_text: &str,
    size_px: f32,
    weight: FontWeight,
    amount_color: Hsla,
    currency_color: Hsla,
) -> impl IntoElement + use<> {
    let trimmed = amount_text.trim();
    let (num_part, unit_part) = if let Some((num, code)) = trimmed.rsplit_once(' ')
        && code.len() == 3
        && code.bytes().all(|b| b.is_ascii_uppercase())
    {
        (num.to_string(), Some(code.to_string()))
    } else {
        (trimmed.to_string(), None)
    };

    let unit_px = (size_px * 0.56).clamp(12.0, 15.0);

    div()
        .min_w_0()
        .flex()
        .flex_row()
        .items_baseline()
        .gap(px(4.0))
        .whitespace_nowrap()
        .child(
            div()
                .truncate()
                .text_size(px(size_px))
                .font_weight(weight)
                .text_color(amount_color)
                .child(num_part),
        )
        .children(unit_part.map(|unit| {
            div()
                .flex_shrink_0()
                .text_size(px(unit_px))
                .font_weight(FontWeight::MEDIUM)
                .text_color(currency_color)
                .child(unit)
        }))
}

/// Renders a `34x34` rounded icon well used in card headers, wallet cards, and empty states.
pub fn render_icon_well(
    icon: AppIcon,
    icon_size: IconSize,
    well_bg: Hsla,
    icon_fg: Hsla,
    box_px: f32,
    radius_px: f32,
) -> impl IntoElement {
    div()
        .size(px(box_px))
        .flex_shrink_0()
        .rounded(px(radius_px))
        .bg(well_bg)
        .flex()
        .items_center()
        .justify_center()
        .child(
            svg()
                .path(icon.asset_path())
                .size(px(icon_size.px()))
                .text_color(icon_fg),
        )
}

/// Renders a chunky rounded-full two-tone capsule progress bar (`ratio` in `0.0..=1.0`).
pub fn render_capsule_bar(
    ratio: f32,
    height_px: f32,
    track_bg: Hsla,
    fill_bg: Hsla,
) -> impl IntoElement {
    let clamped = ratio.clamp(0.0, 1.0);
    let visible_ratio = if clamped > 0.0 {
        clamped.max(0.06)
    } else {
        0.0
    };

    div()
        .w_full()
        .h(px(height_px))
        .rounded(PresetRadius::FULL)
        .bg(track_bg)
        .overflow_hidden()
        .child(
            div()
                .h_full()
                .w(relative(visible_ratio))
                .rounded(PresetRadius::FULL)
                .bg(fill_bg),
        )
}
