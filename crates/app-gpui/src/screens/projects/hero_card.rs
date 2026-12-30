//! Top 2-column summary cards for the Projects planning board (`Saved` | `Remaining`).

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_i18n::{Locale, t};

use crate::RootView;
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::state::ProjectsFilter;
use crate::theme::SemanticTheme;

use super::metrics::ProjectsHeroViewModel;

pub struct ProjectsHeroCard;

impl ProjectsHeroCard {
    pub fn render(
        hero: &ProjectsHeroViewModel,
        locale: Locale,
        _is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let card_hover = surface.tile_hover_bg;

        div()
            .w_full()
            .grid()
            .grid_cols(2)
            .gap(px(10.0))
            .child(
                div()
                    .id("projects-summary-saved-card")
                    .min_w_0()
                    .p(px(14.0))
                    .rounded(theme.radius_lg())
                    .bg(surface.card_bg)
                    .border_1()
                    .border_color(surface.card_border)
                    .cursor_pointer()
                    .hover(move |s| s.bg(card_hover))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_projects_filter(ProjectsFilter::Savings, cx);
                    }))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_muted)
                            .child(t(locale, |m| m.projects.saved_caps)),
                    )
                    .child(render_rwf_inline(
                        &hero.saved_compact,
                        18.0,
                        FontWeight::BOLD,
                        surface.emerald,
                        theme.text_muted,
                    )),
            )
            .child(
                div()
                    .id("projects-summary-remaining-card")
                    .min_w_0()
                    .p(px(14.0))
                    .rounded(theme.radius_lg())
                    .bg(surface.card_bg)
                    .border_1()
                    .border_color(surface.card_border)
                    .cursor_pointer()
                    .hover(move |s| s.bg(card_hover))
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_projects_filter(ProjectsFilter::Savings, cx);
                    }))
                    .flex()
                    .flex_col()
                    .gap(px(6.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_muted)
                            .child(t(locale, |m| m.projects.remaining_caps)),
                    )
                    .child(render_rwf_inline(
                        &hero.remaining_compact,
                        18.0,
                        FontWeight::BOLD,
                        surface.coral,
                        theme.text_muted,
                    )),
            )
    }
}
