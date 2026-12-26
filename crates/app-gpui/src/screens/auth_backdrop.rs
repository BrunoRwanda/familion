//! Theme-adaptive matte studio backdrop for the Auth flow (Welcome, Login, Register).
//!
//! Renders a clean, grid-free radial studio spotlight built from the main brand
//! colors (`#634F96` Royal Purple and `#FFC607` Gold) over a deep matte canvas,
//! echoing the soft center-lit vignette behind the brand emblem.

use gpui_kit::{InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px};

use gpui_kit::base::box_shadow;
use crate::hooks::use_mobile::{viewport_height, viewport_width};
use crate::theme::{SemanticTheme, ThemeMode};

pub struct AuthBackdrop;

impl AuthBackdrop {
    pub fn render(window: &Window, theme: &SemanticTheme) -> impl IntoElement {
        let is_dark = theme.mode == ThemeMode::Dark;
        let vw = viewport_width(window).max(360.0);
        let vh = viewport_height(window).max(560.0);
        let min_dim = vw.min(vh);

        let outer_orb_size = (min_dim * 0.72).clamp(260.0, 560.0);
        let inner_orb_size = (min_dim * 0.34).clamp(140.0, 260.0);

        let ambient_tint = if is_dark {
            theme.primary_deep.opacity(0.24)
        } else {
            theme.primary.opacity(0.03)
        };

        let purple_core = if is_dark {
            theme.primary.opacity(0.16)
        } else {
            theme.primary.opacity(0.07)
        };

        let purple_glow_outer = if is_dark {
            theme.primary_deep.opacity(0.45)
        } else {
            theme.primary.opacity(0.09)
        };

        let purple_glow_mid = if is_dark {
            theme.primary.opacity(0.24)
        } else {
            theme.primary_hover.opacity(0.08)
        };

        let gold_core = if is_dark {
            theme.accent_secondary.opacity(0.07)
        } else {
            theme.accent_secondary.opacity(0.06)
        };

        let gold_glow = if is_dark {
            theme.accent_secondary.opacity(0.14)
        } else {
            theme.accent_secondary.opacity(0.10)
        };

        div()
            .id("auth-studio-backdrop")
            .absolute()
            .inset_0()
            .overflow_hidden()
            .bg(theme.bg_canvas)
            // Soft matte royal-purple base wash
            .child(div().absolute().inset_0().bg(ambient_tint))
            // Centered studio spotlight (royal purple outer halo + warm gold inner sheen)
            .child(
                div()
                    .absolute()
                    .inset_0()
                    .flex()
                    .items_center()
                    .justify_center()
                    .pb(px((vh * 0.08).clamp(24.0, 72.0)))
                    .child(
                        div()
                            .relative()
                            .flex()
                            .items_center()
                            .justify_center()
                            .size(px(outer_orb_size))
                            .rounded_full()
                            .bg(purple_core)
                            .shadow(vec![
                                box_shadow(px(0.0), px(0.0), px(220.0), px(90.0), purple_glow_outer),
                                box_shadow(px(0.0), px(0.0), px(140.0), px(32.0), purple_glow_mid),
                            ])
                            .child(
                                div()
                                    .size(px(inner_orb_size))
                                    .rounded_full()
                                    .bg(gold_core)
                                    .shadow(vec![box_shadow(
                                        px(0.0),
                                        px(0.0),
                                        px(110.0),
                                        px(18.0),
                                        gold_glow,
                                    )]),
                            ),
                    ),
            )
    }
}
