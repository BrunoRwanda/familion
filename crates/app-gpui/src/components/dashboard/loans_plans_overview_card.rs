use gpui_kit::{
    Context, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_i18n::Locale;

use super::surface::{DashboardSurface, render_icon_well, render_rwf_inline};
use crate::RootView;
use crate::components::icon::{AppIcon, IconSize};
use crate::state::Screen;
use crate::theme::SemanticTheme;

/// Single summary box (`Payments` or `Loans`) inside [`LoansPlansOverviewCard`].
#[derive(Debug, Clone)]
pub struct LoansOverviewBox {
    pub label: String,
    pub amount_text: String,
    pub subtitle: String,
}

/// Loans & Debts overview card for both Family and Personal dashboards.
pub struct LoansPlansOverviewCard;

impl LoansPlansOverviewCard {
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        id: &'static str,
        title: &str,
        payments_box: &LoansOverviewBox,
        loans_box: &LoansOverviewBox,
        _expense_ratio_pct: i32,
        _income_ratio_pct: i32,
        _locale: Locale,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let pad = if is_mobile { 16.0 } else { 20.0 };

        div()
            .id(id)
            .w_full()
            .h_full()
            .p(px(pad))
            .rounded(theme.radius_2xl())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(14.0))
            // Header
            .child(
                div()
                    .w_full()
                    .truncate()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(title.to_string()),
            )
            // Two soft tonal tiles (Payments | Loans) with semantic Emerald / Coral accents
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .grid()
                    .grid_cols(2)
                    .gap(px(12.0))
                    .child(render_summary_box(
                        format!("{id}-payments"),
                        payments_box,
                        AppIcon::Income,
                        surface.emerald_tint,
                        surface.emerald,
                        &surface,
                        theme,
                        cx,
                    ))
                    .child(render_summary_box(
                        format!("{id}-loans"),
                        loans_box,
                        AppIcon::Loans,
                        surface.coral_tint,
                        surface.coral,
                        &surface,
                        theme,
                        cx,
                    )),
            )
    }
}

#[allow(clippy::too_many_arguments)]
fn render_summary_box(
    id: String,
    box_data: &LoansOverviewBox,
    icon: AppIcon,
    badge_bg: Hsla,
    badge_fg: Hsla,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let hover_bg = surface.tonal_hover_bg;

    div()
        .id(id)
        .min_w_0()
        .p(px(14.0))
        .rounded(theme.radius_lg())
        .bg(surface.tonal_bg)
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(10.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(cx.listener(|this, _, _, cx| {
            this.select_screen(Screen::Loans, cx);
        }))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(6.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_secondary)
                        .child(box_data.label.clone()),
                )
                .child(render_icon_well(
                    icon,
                    IconSize::Xs,
                    badge_bg,
                    badge_fg,
                    26.0,
                    8.0,
                )),
        )
        .child(render_rwf_inline(
            &box_data.amount_text,
            17.0,
            FontWeight::BOLD,
            theme.text_primary,
            theme.text_muted,
        ))
        .child(
            div()
                .w_full()
                .truncate()
                .text_xs()
                .text_color(theme.text_muted)
                .child(box_data.subtitle.clone()),
        )
}
