//! Theme-adaptive deep aubergine & lavender mist studio backdrop for the Auth flow.

use gpui_kit::{
    ColorSpace, InteractiveElement, IntoElement, ParentElement, Styled, Window, div,
    linear_color_stop, linear_gradient,
};

use crate::theme::{SemanticTheme, ThemeMode, hex_to_hsla};

pub struct AuthBackdrop;

impl AuthBackdrop {
    pub fn render(_window: &Window, theme: &SemanticTheme) -> impl IntoElement {
        let is_dark = theme.mode == ThemeMode::Dark;

        // Deep dark-aubergine/plum canvas in Dark Mode (#120D1E -> #161024)
        // Soft Lavender Mist in Light Mode (#F4F2F8 -> #ECE8F4)
        let base_surface = if is_dark {
            linear_gradient(
                180.0,
                linear_color_stop(hex_to_hsla("#161024"), 0.0),
                linear_color_stop(hex_to_hsla("#120D1E"), 1.0),
            )
            .color_space(ColorSpace::Oklab)
        } else {
            linear_gradient(
                180.0,
                linear_color_stop(hex_to_hsla("#F4F2F8"), 0.0),
                linear_color_stop(hex_to_hsla("#ECE8F4"), 1.0),
            )
            .color_space(ColorSpace::Oklab)
        };

        // Subtle #3D2F60 top glow in Dark Mode / subtle soft plum top glow in Light Mode
        let top_glow = if is_dark {
            linear_gradient(
                180.0,
                linear_color_stop(hex_to_hsla("#3D2F60").opacity(0.32), 0.0),
                linear_color_stop(hex_to_hsla("#3D2F60").opacity(0.0), 0.55),
            )
            .color_space(ColorSpace::Oklab)
        } else {
            linear_gradient(
                180.0,
                linear_color_stop(hex_to_hsla("#634F96").opacity(0.07), 0.0),
                linear_color_stop(hex_to_hsla("#634F96").opacity(0.0), 0.50),
            )
            .color_space(ColorSpace::Oklab)
        };

        div()
            .id("auth-studio-backdrop")
            .absolute()
            .inset_0()
            .overflow_hidden()
            .bg(base_surface)
            .child(div().absolute().inset_0().bg(top_glow))
    }
}
