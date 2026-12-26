use gpui_kit::{
    Context, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_i18n::{Locale, t};

use super::surface::{DashboardSurface, render_capsule_bar, render_icon_well};
use crate::RootView;
use crate::common::PresetRadius;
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

/// Loans & monthly expense/income ratio card for both Family and Personal dashboards.
pub struct LoansPlansOverviewCard;

impl LoansPlansOverviewCard {
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        id: &'static str,
        title: &str,
        payments_box: &LoansOverviewBox,
        loans_box: &LoansOverviewBox,
        expense_ratio_pct: i32,
        income_ratio_pct: i32,
        locale: Locale,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let pad = if is_mobile { 16.0 } else { 20.0 };
        let expense_label = t(locale, "dashboard.total_month_expense_pct")
            .replace("{pct}", &expense_ratio_pct.to_string());
        let income_label = t(locale, "dashboard.total_month_income_pct")
            .replace("{pct}", &income_ratio_pct.to_string());

        div()
            .id(id)
            .w_full()
            .h_full()
            .p(px(pad))
            .rounded(px(20.0))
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
            // Two tonal Royal Purple & Gold bento tiles (Payments | Loans)
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap(px(10.0))
                    .child(render_summary_box(
                        format!("{id}-payments"),
                        payments_box,
                        AppIcon::Income,
                        surface.gold_card_bg,
                        surface.on_gold_ink,
                        &surface,
                        theme,
                        cx,
                    ))
                    .child(render_summary_box(
                        format!("{id}-loans"),
                        loans_box,
                        AppIcon::Loans,
                        surface.purple_card_bg,
                        surface.on_purple_ink,
                        &surface,
                        theme,
                        cx,
                    )),
            )
            // Two chunky capsule ratio bars (Royal Gold & Bright Royal Purple)
            .child(
                div()
                    .w_full()
                    .p(px(12.0))
                    .rounded(px(14.0))
                    .bg(surface.well_bg)
                    .border_1()
                    .border_color(surface.well_border)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(render_ratio_bar(
                        &expense_label,
                        expense_ratio_pct,
                        theme.accent_secondary,
                        &surface,
                        theme,
                    ))
                    .child(render_ratio_bar(
                        &income_label,
                        income_ratio_pct,
                        theme.primary_hover,
                        &surface,
                        theme,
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
    let hover_bg = surface.tile_hover_bg;
    let hover_border = badge_bg.opacity(0.65);

    div()
        .id(id)
        .min_w_0()
        .p(px(14.0))
        .rounded(px(16.0))
        .bg(surface.tile_bg)
        .border_1()
        .border_color(surface.tile_border)
        .flex()
        .flex_col()
        .gap(px(8.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).border_color(hover_border))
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
        .child(
            div()
                .w_full()
                .truncate()
                .text_size(px(17.0))
                .font_weight(FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(box_data.amount_text.clone()),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_size(px(10.5))
                .text_color(theme.text_muted)
                .child(box_data.subtitle.clone()),
        )
}

fn render_ratio_bar(
    label: &str,
    pct: i32,
    fill_color: Hsla,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let clamped = pct.clamp(0, 100);
    let ratio = (clamped as f32) / 100.0;

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_secondary)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .px(px(7.0))
                        .py(px(2.0))
                        .rounded(PresetRadius::FULL)
                        .bg(surface.track_bg)
                        .text_size(px(10.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(format!("{clamped}%")),
                ),
        )
        .child(render_capsule_bar(ratio, 7.0, surface.track_bg, fill_color))
}
