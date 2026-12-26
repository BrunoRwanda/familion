//! Theme-adaptive anodized matte studio backdrop for the Auth flow (Welcome, Login, Register).
//!
//! Renders a seamless, full-bleed Oklab directional matte gunmetal gradient (lit softly from
//! top-left `138°` into deep velvet charcoal shadow at bottom-right) subtly infused with the
//! active brand primary (`#634F96` royal purple) and secondary (`#FFC607` warm gold) hues —
//! zero geometric shapes, zero circles, and hardware-dithered by GPUI's WGSL shader.

use gpui_kit::{
    ColorSpace, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, hsla,
    linear_color_stop, linear_gradient,
};

use crate::theme::{SemanticTheme, ThemeMode};

pub struct AuthBackdrop;

impl AuthBackdrop {
    pub fn render(_window: &Window, theme: &SemanticTheme) -> impl IntoElement {
        let is_dark = theme.mode == ThemeMode::Dark;
        let brand_hue = theme.primary.h;
        let gold_hue = theme.accent_secondary.h;

        // Primary 138° directional matte studio surface (top-left softbox -> bottom-right shadow).
        // Dark mode matches anodized dark gunmetal (#424146 -> #212024) with a subtle royal-slate undertone.
        let base_surface = if is_dark {
            linear_gradient(
                138.0,
                linear_color_stop(hsla(brand_hue, 0.042, 0.262, 1.0), 0.0),
                linear_color_stop(hsla(brand_hue, 0.062, 0.130, 1.0), 1.0),
            )
            .color_space(ColorSpace::Oklab)
        } else {
            linear_gradient(
                138.0,
                linear_color_stop(hsla(brand_hue, 0.055, 0.985, 1.0), 0.0),
                linear_color_stop(hsla(brand_hue, 0.075, 0.932, 1.0), 1.0),
            )
            .color_space(ColorSpace::Oklab)
        };

        // Top-left warm gold studio key-light temperature sheen (fades smoothly to 0 by mid-canvas).
        let key_light_warmth = if is_dark {
            linear_gradient(
                132.0,
                linear_color_stop(hsla(gold_hue, 0.32, 0.58, 0.024), 0.0),
                linear_color_stop(hsla(gold_hue, 0.32, 0.58, 0.0), 0.52),
            )
            .color_space(ColorSpace::Oklab)
        } else {
            linear_gradient(
                132.0,
                linear_color_stop(hsla(gold_hue, 0.40, 0.62, 0.035), 0.0),
                linear_color_stop(hsla(gold_hue, 0.40, 0.62, 0.0), 0.50),
            )
            .color_space(ColorSpace::Oklab)
        };

        // Gentle vertical grounding falloff toward the bottom footer edge.
        let floor_falloff = if is_dark {
            linear_gradient(
                180.0,
                linear_color_stop(hsla(brand_hue, 0.07, 0.065, 0.0), 0.42),
                linear_color_stop(hsla(brand_hue, 0.07, 0.065, 0.30), 1.0),
            )
            .color_space(ColorSpace::Oklab)
        } else {
            linear_gradient(
                180.0,
                linear_color_stop(hsla(brand_hue, 0.08, 0.86, 0.0), 0.48),
                linear_color_stop(hsla(brand_hue, 0.08, 0.86, 0.22), 1.0),
            )
            .color_space(ColorSpace::Oklab)
        };

        div()
            .id("auth-studio-backdrop")
            .absolute()
            .inset_0()
            .overflow_hidden()
            .bg(base_surface)
            .child(div().absolute().inset_0().bg(key_light_warmth))
            .child(div().absolute().inset_0().bg(floor_falloff))
    }
}
