//! Theme-adaptive 3D Royal Purple & Gold studio backdrop for the Auth flow.

use gpui_kit::{
    ColorSpace, InteractiveElement, IntoElement, ObjectFit, ParentElement, Styled, StyledImage,
    Window, div, img, linear_color_stop, linear_gradient,
};

use crate::assets::AppAssets;
use crate::hooks::use_mobile::viewport_width;
use crate::theme::{SemanticTheme, ThemeMode, hex_to_hsla};

const SPLIT_CARD_MIN_WIDTH_PX: f32 = 760.0;

pub struct AuthBackdrop;

impl AuthBackdrop {
    pub fn render(window: &Window, theme: &SemanticTheme) -> impl IntoElement {
        let is_dark = theme.mode == ThemeMode::Dark;
        let vw = viewport_width(window);
        let is_split_desktop =
            (vw <= 0.0 && !gpui_kit::is_mobile()) || vw >= SPLIT_CARD_MIN_WIDTH_PX;

        if !is_split_desktop {
            // Revolut-inspired vivid top-lit Royal Purple atmospheric gradient on mobile / narrow screens:
            // luminous #634f96 / #7862b0 at the top-right sweeping down into pure bg_canvas (#0b090a / #f5f3f4).
            let primary_sweep = if is_dark {
                linear_gradient(
                    165.0,
                    linear_color_stop(theme.primary, 0.0),
                    linear_color_stop(theme.bg_canvas.opacity(0.0), 0.65),
                )
                .color_space(ColorSpace::Oklab)
            } else {
                linear_gradient(
                    165.0,
                    linear_color_stop(theme.primary.opacity(0.32), 0.0),
                    linear_color_stop(theme.bg_canvas.opacity(0.0), 0.60),
                )
                .color_space(ColorSpace::Oklab)
            };

            let top_right_glow = if is_dark {
                linear_gradient(
                    205.0,
                    linear_color_stop(theme.primary_hover.opacity(0.82), 0.0),
                    linear_color_stop(theme.primary_hover.opacity(0.0), 0.48),
                )
                .color_space(ColorSpace::Oklab)
            } else {
                linear_gradient(
                    205.0,
                    linear_color_stop(theme.primary_hover.opacity(0.28), 0.0),
                    linear_color_stop(theme.primary_hover.opacity(0.0), 0.45),
                )
                .color_space(ColorSpace::Oklab)
            };

            let bottom_anchor = linear_gradient(
                0.0,
                linear_color_stop(theme.bg_canvas, 0.0),
                linear_color_stop(theme.bg_canvas.opacity(0.0), 0.55),
            )
            .color_space(ColorSpace::Oklab);

            return div()
                .id("auth-studio-backdrop")
                .absolute()
                .inset_0()
                .overflow_hidden()
                .bg(theme.bg_canvas)
                .child(div().absolute().inset_0().bg(primary_sweep))
                .child(div().absolute().inset_0().bg(top_right_glow))
                .child(div().absolute().inset_0().bg(bottom_anchor));
        }

        let bg_path = if is_dark {
            AppAssets::AUTH_BG_DARK_PATH
        } else {
            AppAssets::AUTH_BG_LIGHT_PATH
        };

        let base_surface = if is_dark {
            hex_to_hsla("#0B090A")
        } else {
            hex_to_hsla("#F5F3F4")
        };

        // Subtle left-side scrim on desktop so the floating auth card sits on a calm
        // surface while the 3D Royal Purple & Gold illustration shines on the right.
        let edge_tint = if is_dark {
            hex_to_hsla("#0B090A")
        } else {
            hex_to_hsla("#F5F3F4")
        };
        let scrim = linear_gradient(
            90.0,
            linear_color_stop(edge_tint.opacity(0.24), 0.0),
            linear_color_stop(edge_tint.opacity(0.0), 0.44),
        )
        .color_space(ColorSpace::Oklab);

        div()
            .id("auth-studio-backdrop")
            .absolute()
            .inset_0()
            .overflow_hidden()
            .bg(base_surface)
            .child(img(bg_path).size_full().object_fit(ObjectFit::Cover))
            .child(div().absolute().inset_0().bg(scrim))
    }
}
