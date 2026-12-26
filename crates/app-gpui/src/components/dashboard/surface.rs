//! Shared Royal Purple & Royal Gold bento surface tokens and reusable badge/capsule primitives
//! for Familion Dashboard cards.
//!
//! Every color is derived dynamically from [`SemanticTheme`] (Rule 3: 10-color Royal Purple & Gold
//! palette) so both Light Mode, Dark Mode, and user theme customizations stay harmonious.

use gpui_kit::{Hsla, IntoElement, ParentElement, Styled, div, hsla, px, relative, svg};

use crate::common::PresetRadius;
use crate::components::icon::{AppIcon, IconSize};
use crate::theme::SemanticTheme;

/// Harmonized Royal Purple & Gold surface tokens for dashboard bento cards.
#[derive(Debug, Clone, Copy)]
pub struct DashboardSurface {
    pub is_dark: bool,
    pub card_bg: Hsla,
    pub card_border: Hsla,
    pub tile_bg: Hsla,
    pub tile_hover_bg: Hsla,
    pub tile_border: Hsla,
    pub well_bg: Hsla,
    pub well_border: Hsla,
    pub track_bg: Hsla,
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
        let on_gold_ink = hsla(0.0, 0.0, 0.05, 1.0);
        let on_gold_muted = hsla(0.0, 0.0, 0.05, 0.72);
        let on_purple_ink = hsla(0.0, 0.0, 1.0, 1.0);
        let on_purple_muted = hsla(0.0, 0.0, 1.0, 0.80);
        let gold = theme.accent_secondary;

        if is_dark {
            Self {
                is_dark,
                card_bg: hsla(theme.primary.h, 0.26, 0.125, 1.0),
                card_border: theme.primary_hover.opacity(0.24),
                tile_bg: hsla(theme.primary.h, 0.32, 0.185, 1.0),
                tile_hover_bg: hsla(theme.primary.h, 0.35, 0.235, 1.0),
                tile_border: theme.primary_hover.opacity(0.28),
                well_bg: theme.primary_deep.opacity(0.48),
                well_border: theme.primary_hover.opacity(0.20),
                track_bg: theme.primary_deep.opacity(0.88),
                purple_card_bg: theme.primary,
                purple_card_hover: theme.primary_hover,
                purple_card_deep: theme.primary_deep,
                purple_card_track: hsla(theme.primary_hover.h, 0.50, 0.72, 0.38),
                gold_card_bg: gold,
                gold_footer_bg: hsla(gold.h, gold.s, (gold.l - 0.08).max(0.35), 1.0),
                on_gold_ink,
                on_gold_muted,
                on_purple_ink,
                on_purple_muted,
            }
        } else {
            Self {
                is_dark,
                card_bg: theme.bg_surface,
                card_border: theme.primary.opacity(0.18),
                tile_bg: hsla(theme.primary.h, 0.34, 0.965, 1.0),
                tile_hover_bg: hsla(theme.primary.h, 0.38, 0.935, 1.0),
                tile_border: theme.primary.opacity(0.18),
                well_bg: hsla(theme.primary.h, 0.28, 0.97, 1.0),
                well_border: theme.primary.opacity(0.14),
                track_bg: theme.primary.opacity(0.14),
                purple_card_bg: theme.primary,
                purple_card_hover: theme.primary_hover,
                purple_card_deep: theme.primary_deep,
                purple_card_track: hsla(0.0, 0.0, 1.0, 0.28),
                gold_card_bg: gold,
                gold_footer_bg: hsla(gold.h, gold.s, (gold.l - 0.07).max(0.38), 1.0),
                on_gold_ink,
                on_gold_muted,
                on_purple_ink,
                on_purple_muted,
            }
        }
    }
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
