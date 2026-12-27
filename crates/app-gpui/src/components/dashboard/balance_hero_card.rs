use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, hsla, px, relative, svg,
};

use super::surface::{DashboardSurface, render_capsule_bar};
use crate::common::PresetRadius;
use crate::components::icon::{AppIcon, IconSize};
use crate::theme::SemanticTheme;

/// Immutable view-model for [`BalanceHeroCard`].
#[derive(Debug, Clone)]
pub struct BalanceHeroData {
    pub caption_caps: String,
    pub total_balance_text: String,
    pub footer_summary_text: String,
    pub wallets_badge_text: String,
    pub progress_title: String,
    pub progress_pill_text: String,
    pub expense_ratio_pct: i32,
    pub income_label: String,
    pub income_value_text: String,
    pub income_sub_text: String,
    pub income_bar_ratio: f32,
    pub expenses_label: String,
    pub expenses_value_text: String,
    pub expenses_sub_text: String,
    pub expenses_bar_ratio: f32,
    pub savings_label: String,
    pub savings_value_text: String,
    pub savings_sub_text: String,
    pub savings_bar_ratio: f32,
    pub savings_is_positive: bool,
}

type TileClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;

/// Royal Gold spotlight balance card + Royal Purple spending progress pill & bento stat tiles.
pub struct BalanceHeroCard;

impl BalanceHeroCard {
    pub fn render(
        data: &BalanceHeroData,
        is_mobile: bool,
        theme: &SemanticTheme,
    ) -> impl IntoElement + use<> {
        Self::render_with_style(data, None, false, is_mobile, theme)
    }

    pub fn render_with_style(
        data: &BalanceHeroData,
        period_badge: Option<&str>,
        centered_tiles: bool,
        is_mobile: bool,
        theme: &SemanticTheme,
    ) -> impl IntoElement + use<> {
        Self::render_interactive(
            "hero",
            data,
            period_badge,
            centered_tiles,
            is_mobile,
            theme,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_interactive(
        id_prefix: &'static str,
        data: &BalanceHeroData,
        period_badge: Option<&str>,
        centered_tiles: bool,
        is_mobile: bool,
        theme: &SemanticTheme,
        on_income_click: Option<TileClickHandler>,
        on_expense_click: Option<TileClickHandler>,
    ) -> impl IntoElement + use<> {
        let surface = DashboardSurface::from_theme(theme);
        let pad = if is_mobile { 14.0 } else { 18.0 };
        let gap = if is_mobile { 10.0 } else { 12.0 };

        let gold_spotlight = render_gold_spotlight(data, period_badge, is_mobile, theme, &surface);
        let progress_banner = render_spending_progress_card(data, theme, &surface);

        div()
            .w_full()
            .p(px(pad))
            .rounded(theme.radius_xl())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(gap))
            .child(gold_spotlight)
            .child(progress_banner)
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(3)
                    .gap(px(if is_mobile { 8.0 } else { 10.0 }))
                    .child(render_purple_stat_tile(
                        Some(ElementId::Name(format!("{id_prefix}-income-tile").into())),
                        &data.income_label,
                        &data.income_value_text,
                        &data.income_sub_text,
                        data.income_bar_ratio,
                        AppIcon::Add,
                        centered_tiles,
                        is_mobile,
                        theme,
                        &surface,
                        on_income_click,
                    ))
                    .child(render_purple_stat_tile(
                        Some(ElementId::Name(format!("{id_prefix}-expense-tile").into())),
                        &data.expenses_label,
                        &data.expenses_value_text,
                        &data.expenses_sub_text,
                        data.expenses_bar_ratio,
                        AppIcon::Minus,
                        centered_tiles,
                        is_mobile,
                        theme,
                        &surface,
                        on_expense_click,
                    ))
                    .child(render_purple_stat_tile(
                        None,
                        &data.savings_label,
                        &data.savings_value_text,
                        &data.savings_sub_text,
                        data.savings_bar_ratio,
                        if data.savings_is_positive {
                            AppIcon::Success
                        } else {
                            AppIcon::Warning
                        },
                        centered_tiles,
                        is_mobile,
                        theme,
                        &surface,
                        None,
                    )),
            )
    }
}

fn render_gold_spotlight(
    data: &BalanceHeroData,
    period_badge: Option<&str>,
    is_mobile: bool,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
) -> impl IntoElement + use<> {
    let inner_px = if is_mobile { 16.0 } else { 20.0 };
    let inner_py = if is_mobile { 14.0 } else { 16.0 };
    let pill_bg = hsla(0.0, 0.0, 0.05, 0.11);

    let right_badge_text = period_badge
        .map(str::to_string)
        .or_else(|| (!data.wallets_badge_text.is_empty()).then(|| data.wallets_badge_text.clone()));

    div()
        .w_full()
        .rounded(theme.radius_lg())
        .bg(surface.gold_card_bg)
        .overflow_hidden()
        .flex()
        .flex_col()
        // Upper bright Royal Gold spotlight
        .child(
            div()
                .w_full()
                .px(px(inner_px))
                .py(px(inner_py))
                .flex()
                .flex_col()
                .gap(px(4.0))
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
                                .font_weight(FontWeight::BOLD)
                                .text_color(surface.on_gold_muted)
                                .child(data.caption_caps.clone()),
                        )
                        .children(right_badge_text.map(|badge| {
                            div()
                                .flex_shrink_0()
                                .px(px(8.0))
                                .py(px(3.0))
                                .rounded(theme.radius_sm())
                                .bg(pill_bg)
                                .text_size(px(10.5))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(surface.on_gold_ink)
                                .child(badge)
                        })),
                )
                .child(
                    div()
                        .min_w_0()
                        .w_full()
                        .truncate()
                        .text_size(px(if is_mobile { 28.0 } else { 32.0 }))
                        .font_weight(FontWeight::BOLD)
                        .text_color(surface.on_gold_ink)
                        .child(data.total_balance_text.clone()),
                ),
        )
        // Lower burnished Royal Gold summary strip ("Net this period • +355,000 RWF")
        .children((!data.footer_summary_text.is_empty()).then(|| {
            div()
                .w_full()
                .px(px(inner_px))
                .py(px(9.0))
                .bg(surface.gold_footer_bg)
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(surface.on_gold_ink)
                        .child(data.footer_summary_text.clone()),
                )
                .children(
                    (period_badge.is_some() && !data.wallets_badge_text.is_empty()).then(|| {
                        div()
                            .flex_shrink_0()
                            .text_size(px(11.0))
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(surface.on_gold_muted)
                            .child(data.wallets_badge_text.clone())
                    }),
                )
        }))
}

fn render_spending_progress_card(
    data: &BalanceHeroData,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
) -> impl IntoElement + use<> {
    let pct = data.expense_ratio_pct.clamp(0, 100);
    let ratio = (pct as f32) / 100.0;
    let is_high = pct >= 80;
    let status_icon = if is_high {
        AppIcon::Warning
    } else {
        AppIcon::Success
    };

    // High-contrast label legibility across both low (0..54%) and high (55..100%) gold fill widths
    let text_over_gold = pct >= 55;
    let pill_label_fg = if text_over_gold {
        surface.on_gold_ink
    } else {
        surface.on_purple_ink
    };

    div()
        .w_full()
        .px(px(14.0))
        .py(px(11.0))
        .rounded(theme.radius_lg())
        .bg(surface.purple_card_bg)
        .flex()
        .flex_col()
        .gap(px(8.0))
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(surface.on_purple_ink)
                        .child(data.progress_title.clone()),
                )
                .child(
                    div()
                        .size(px(22.0))
                        .flex_shrink_0()
                        .rounded(theme.radius_sm())
                        .bg(surface.gold_card_bg)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(status_icon.asset_path())
                                .size(px(IconSize::Xs.px()))
                                .text_color(surface.on_gold_ink),
                        ),
                ),
        )
        .child(
            div()
                .relative()
                .w_full()
                .h(px(24.0))
                .rounded(theme.radius_md())
                .bg(surface.purple_card_deep)
                .overflow_hidden()
                .children((pct > 0).then(|| {
                    div()
                        .h_full()
                        .w(relative(ratio.max(0.08)))
                        .rounded(theme.radius_md())
                        .bg(surface.gold_card_bg)
                }))
                .child(
                    div()
                        .absolute()
                        .inset_0()
                        .px(px(12.0))
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .children((pct == 0).then(|| {
                            div()
                                .size(px(7.0))
                                .flex_shrink_0()
                                .rounded(PresetRadius::FULL)
                                .bg(surface.gold_card_bg)
                        }))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(px(11.0))
                                .font_weight(FontWeight::BOLD)
                                .text_color(pill_label_fg)
                                .child(data.progress_pill_text.clone()),
                        ),
                ),
        )
}

#[allow(clippy::too_many_arguments)]
fn render_purple_stat_tile(
    tile_id: Option<ElementId>,
    label: &str,
    value: &str,
    sub: &str,
    bar_ratio: f32,
    badge_icon: AppIcon,
    centered: bool,
    is_mobile: bool,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
    on_click: Option<TileClickHandler>,
) -> impl IntoElement + use<> {
    let is_interactive = tile_id.is_some() && on_click.is_some();
    let badge_bg = if is_interactive {
        surface.gold_card_bg
    } else {
        hsla(0.0, 0.0, 1.0, 0.18)
    };
    let badge_fg = if is_interactive {
        surface.on_gold_ink
    } else {
        surface.on_purple_ink
    };

    let header_row = div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(4.0))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(surface.on_purple_muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .size(px(20.0))
                .flex_shrink_0()
                .rounded(theme.radius_sm())
                .bg(badge_bg)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(badge_icon.asset_path())
                        .size(px(10.0))
                        .text_color(badge_fg),
                ),
        );

    let mut value_el = div()
        .w_full()
        .truncate()
        .text_size(px(if is_mobile { 14.5 } else { 17.0 }))
        .font_weight(FontWeight::BOLD)
        .text_color(surface.on_purple_ink)
        .child(value.to_string());

    if centered {
        value_el = value_el.text_center();
    }

    let mut tile = div()
        .min_w_0()
        .p(px(if is_mobile { 10.0 } else { 12.0 }))
        .rounded(theme.radius_lg())
        .bg(surface.purple_card_bg)
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(6.0))
        .child(header_row)
        .child(value_el);

    if !sub.trim().is_empty() {
        let mut sub_el = div()
            .w_full()
            .truncate()
            .text_size(px(10.0))
            .text_color(surface.on_purple_muted)
            .child(sub.to_string());
        if centered {
            sub_el = sub_el.text_center();
        }
        tile = tile.child(sub_el);
    }

    tile = tile.child(render_capsule_bar(
        bar_ratio,
        6.0,
        surface.purple_card_track,
        surface.gold_card_bg,
    ));

    if let (Some(tid), Some(handler)) = (tile_id, on_click) {
        let hover_bg = surface.purple_card_hover;
        tile.id(tid)
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click(move |ev, win, cx| handler(ev, win, cx))
            .into_any_element()
    } else {
        tile.into_any_element()
    }
}
