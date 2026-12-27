use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::time::Duration;

use gpui_kit::{
    App, ClickEvent, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, MouseButton,
    ParentElement, Stateful, StatefulInteractiveElement, Styled, Window, div, px, svg,
};

use super::surface::{DashboardSurface, render_rwf_inline};
use crate::components::icon::AppIcon;
use crate::theme::SemanticTheme;

/// Immutable view-model for [`BalanceHeroCard`].
#[derive(Debug, Clone)]
pub struct BalanceHeroData {
    pub currency_code: String,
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

pub type TileClickHandler = Box<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>;
pub type TileHoldHandler = Box<dyn Fn(&mut Window, &mut App) + 'static>;

#[derive(Default)]
pub struct BalanceHeroHoldActions {
    pub on_income_hold: Option<TileHoldHandler>,
    pub on_expense_hold: Option<TileHoldHandler>,
    pub on_savings_hold: Option<TileHoldHandler>,
    pub on_handover_hold: Option<TileHoldHandler>,
}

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
        Self::render_interactive_with_handover(
            id_prefix,
            data,
            period_badge,
            centered_tiles,
            is_mobile,
            theme,
            on_income_click,
            on_expense_click,
            None,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_interactive_with_handover(
        id_prefix: &'static str,
        data: &BalanceHeroData,
        period_badge: Option<&str>,
        centered_tiles: bool,
        is_mobile: bool,
        theme: &SemanticTheme,
        on_income_click: Option<TileClickHandler>,
        on_expense_click: Option<TileClickHandler>,
        on_savings_click: Option<TileClickHandler>,
        handover_label: Option<&str>,
        on_handover_click: Option<TileClickHandler>,
    ) -> impl IntoElement + use<> {
        Self::render_interactive_with_actions(
            id_prefix,
            data,
            period_badge,
            centered_tiles,
            is_mobile,
            theme,
            on_income_click,
            on_expense_click,
            on_savings_click,
            handover_label,
            on_handover_click,
            BalanceHeroHoldActions::default(),
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_interactive_with_actions(
        id_prefix: &'static str,
        data: &BalanceHeroData,
        period_badge: Option<&str>,
        centered_tiles: bool,
        is_mobile: bool,
        theme: &SemanticTheme,
        on_income_click: Option<TileClickHandler>,
        on_expense_click: Option<TileClickHandler>,
        on_savings_click: Option<TileClickHandler>,
        handover_label: Option<&str>,
        on_handover_click: Option<TileClickHandler>,
        hold_actions: BalanceHeroHoldActions,
    ) -> impl IntoElement + use<> {
        let surface = DashboardSurface::from_theme(theme);
        let pad = if is_mobile { 16.0 } else { 20.0 };
        let gap = if is_mobile { 10.0 } else { 12.0 };

        let gold_spotlight = render_gold_spotlight(data, period_badge, is_mobile, theme, &surface);

        let has_handover = on_handover_click.is_some();
        let grid_cols = if has_handover {
            if is_mobile { 2 } else { 4 }
        } else {
            3
        };

        let mut tiles = div()
            .w_full()
            .grid()
            .grid_cols(grid_cols)
            .gap(px(if is_mobile { 8.0 } else { 10.0 }))
            .child(render_harmonized_stat_tile(
                Some(ElementId::Name(format!("{id_prefix}-income-tile").into())),
                &data.income_label,
                &data.income_value_text,
                &data.currency_code,
                data.income_bar_ratio,
                AppIcon::Add,
                surface.emerald,
                surface.emerald_tint,
                centered_tiles,
                is_mobile,
                theme,
                &surface,
                on_income_click,
                hold_actions.on_income_hold,
            ))
            .child(render_harmonized_stat_tile(
                Some(ElementId::Name(format!("{id_prefix}-expense-tile").into())),
                &data.expenses_label,
                &data.expenses_value_text,
                &data.currency_code,
                data.expenses_bar_ratio,
                AppIcon::Minus,
                surface.coral,
                surface.coral_tint,
                centered_tiles,
                is_mobile,
                theme,
                &surface,
                on_expense_click,
                hold_actions.on_expense_hold,
            ))
            .child(render_harmonized_stat_tile(
                Some(ElementId::Name(format!("{id_prefix}-savings-tile").into())),
                &data.savings_label,
                &data.savings_value_text,
                &data.currency_code,
                data.savings_bar_ratio,
                if data.savings_is_positive {
                    AppIcon::Success
                } else {
                    AppIcon::Warning
                },
                if data.savings_is_positive {
                    surface.emerald
                } else {
                    surface.coral
                },
                if data.savings_is_positive {
                    surface.emerald_tint
                } else {
                    surface.coral_tint
                },
                centered_tiles,
                is_mobile,
                theme,
                &surface,
                on_savings_click,
                hold_actions.on_savings_hold,
            ));

        if let Some(handler) = on_handover_click {
            let label = handover_label.unwrap_or("Handover");
            tiles = tiles.child(render_handover_action_tile(
                ElementId::Name(format!("{id_prefix}-handover-tile").into()),
                label,
                &data.currency_code,
                is_mobile,
                theme,
                &surface,
                handler,
                hold_actions.on_handover_hold,
            ));
        }

        div()
            .w_full()
            .p(px(pad))
            .rounded(theme.radius_2xl())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(gap))
            .child(gold_spotlight)
            .child(tiles)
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
    let inner_py = if is_mobile { 16.0 } else { 18.0 };
    let pill_bg = surface.on_gold_ink.opacity(0.10);

    let right_badge_text = period_badge
        .map(str::to_string)
        .or_else(|| (!data.wallets_badge_text.is_empty()).then(|| data.wallets_badge_text.clone()));

    div()
        .w_full()
        .rounded(theme.radius_lg())
        .bg(surface.gold_card_bg)
        .overflow_hidden()
        .px(px(inner_px))
        .py(px(inner_py))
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
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(surface.on_gold_ink)
                        .child(badge)
                })),
        )
        .child(render_rwf_inline(
            &data.total_balance_text,
            if is_mobile { 28.0 } else { 32.0 },
            FontWeight::BOLD,
            surface.on_gold_ink,
            surface.on_gold_muted,
        ))
}

#[allow(clippy::too_many_arguments)]
fn render_harmonized_stat_tile(
    tile_id: Option<ElementId>,
    label: &str,
    value: &str,
    currency_code: &str,
    _bar_ratio: f32,
    badge_icon: AppIcon,
    accent_fg: Hsla,
    badge_bg: Hsla,
    centered: bool,
    is_mobile: bool,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
    on_click: Option<TileClickHandler>,
    on_hold: Option<TileHoldHandler>,
) -> impl IntoElement + use<> {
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
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .size(px(22.0))
                .flex_shrink_0()
                .rounded(theme.radius_sm())
                .bg(badge_bg)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(badge_icon.asset_path())
                        .size(px(11.0))
                        .text_color(accent_fg),
                ),
        );

    let mut value_el = div()
        .w_full()
        .flex()
        .flex_row()
        .items_baseline()
        .gap(px(4.0))
        .child(render_rwf_inline(
            &format!("{value} {currency_code}"),
            if is_mobile { 14.5 } else { 17.0 },
            FontWeight::BOLD,
            theme.text_primary,
            theme.text_muted,
        ));

    if centered {
        value_el = value_el.justify_center();
    }

    let tile = div()
        .min_w_0()
        .p(px(if is_mobile { 10.0 } else { 12.0 }))
        .rounded(theme.radius_lg())
        .bg(surface.tonal_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(8.0))
        .child(header_row)
        .child(value_el);

    if let (Some(tid), Some(handler)) = (tile_id, on_click) {
        let hover_bg = surface.tonal_hover_bg;
        let hover_border = accent_fg.opacity(0.45);
        attach_tile_interactions(
            tile.id(tid)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg).border_color(hover_border)),
            handler,
            on_hold,
        )
        .into_any_element()
    } else {
        tile.into_any_element()
    }
}

#[allow(clippy::too_many_arguments)]
fn render_handover_action_tile(
    tile_id: ElementId,
    label: &str,
    currency_code: &str,
    is_mobile: bool,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
    on_click: TileClickHandler,
    on_hold: Option<TileHoldHandler>,
) -> impl IntoElement + use<> {
    let hover_bg = surface.gold_footer_bg;

    let tile = div()
        .id(tile_id)
        .min_w_0()
        .p(px(if is_mobile { 10.0 } else { 12.0 }))
        .rounded(theme.radius_lg())
        .bg(surface.gold_card_bg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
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
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(surface.on_gold_ink)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .size(px(22.0))
                        .flex_shrink_0()
                        .rounded(theme.radius_sm())
                        .bg(surface.on_gold_ink.opacity(0.12))
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            svg()
                                .path(AppIcon::Handover.asset_path())
                                .size(px(12.0))
                                .text_color(surface.on_gold_ink),
                        ),
                ),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(surface.on_gold_muted)
                        .child(currency_code.to_string()),
                )
                .child(
                    svg()
                        .path(AppIcon::ArrowRight.asset_path())
                        .size(px(12.0))
                        .text_color(surface.on_gold_ink),
                ),
        );

    attach_tile_interactions(tile, on_click, on_hold)
}

fn attach_tile_interactions(
    el: Stateful<gpui_kit::Div>,
    on_click: TileClickHandler,
    on_hold: Option<TileHoldHandler>,
) -> Stateful<gpui_kit::Div> {
    let Some(hold_fn) = on_hold else {
        return el.on_click(move |ev, win, cx| on_click(ev, win, cx));
    };

    let hold_fn = Rc::new(hold_fn);
    let hold_seq = Arc::new(AtomicU64::new(0));
    let long_pressed = Arc::new(AtomicBool::new(false));

    let hold_right = Rc::clone(&hold_fn);
    let hold_timer_fn = Rc::clone(&hold_fn);
    let seq_down = Arc::clone(&hold_seq);
    let seq_up = Arc::clone(&hold_seq);
    let seq_out = Arc::clone(&hold_seq);
    let pressed_down = Arc::clone(&long_pressed);
    let pressed_click = Arc::clone(&long_pressed);

    el.on_mouse_down(MouseButton::Right, move |_, window, cx| {
        hold_right(window, cx);
    })
    .on_mouse_down(MouseButton::Left, move |_, window, cx| {
        pressed_down.store(false, Ordering::SeqCst);
        let seq = seq_down.fetch_add(1, Ordering::SeqCst) + 1;
        let seq_check = Arc::clone(&seq_down);
        let pressed_flag = Arc::clone(&pressed_down);
        let hold_cb = Rc::clone(&hold_timer_fn);
        window
            .spawn(cx, async move |cx| {
                cx.background_executor()
                    .timer(Duration::from_millis(450))
                    .await;
                if seq_check.load(Ordering::SeqCst) == seq {
                    pressed_flag.store(true, Ordering::SeqCst);
                    let _ = cx.update(|window, cx| {
                        hold_cb(window, cx);
                    });
                }
            })
            .detach();
    })
    .on_mouse_up(MouseButton::Left, move |_, _, _| {
        seq_up.fetch_add(1, Ordering::SeqCst);
    })
    .on_mouse_down_out(move |_, _, _| {
        seq_out.fetch_add(1, Ordering::SeqCst);
    })
    .on_click(move |ev, win, cx| {
        if pressed_click.swap(false, Ordering::SeqCst) {
            return;
        }
        on_click(ev, win, cx);
    })
}
