//! Dedicated Recurring Rule Detail & Payment History Page (`Screen::Transactions`
//! when `state.selected_recurring_rule_id` is `Some(rule_id)`).

use chrono::Utc;
use gpui_kit::{
    ColorSpace, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, svg,
};
use umuryango_core_domain::models::{RecurringPaymentTiming, TransactionType};
use umuryango_i18n::{Locale, t, t_dyn};
use uuid::Uuid;

use super::recurring_metrics::{
    RecurringDetailSnapshot, RecurringPaymentItem, RecurringRuleStatus,
};
use crate::RootView;
use crate::common::{
    Badge, Button, ButtonSize, ButtonVariant, Empty, EmptyDescription, EmptyHeader, EmptyMedia,
    ScrollArea, ScrollbarMode,
};
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::components::icon::{AppIcon, IconSize};
use crate::hooks::use_mobile::is_mobile;
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub struct RecurringDetailView;

impl RecurringDetailView {
    pub fn render(
        id: &'static str,
        state: &AppState,
        rule_id: Uuid,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let mobile = is_mobile(window);
        let pad = if mobile { 14.0 } else { 24.0 };
        let gap = if mobile { 12.0 } else { 16.0 };
        let loc = state.locale;
        let today = Utc::now().date_naive();

        let Some(snap) = RecurringDetailSnapshot::compute(state, rule_id, today) else {
            return render_not_found(id, state, mobile, pad, loc, theme, cx).into_any_element();
        };

        let mut content = div()
            .w_full()
            .max_w(px(960.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(gap));

        if !mobile {
            content = content.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        Button::new("recurring-detail-back-btn")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::ArrowLeft)
                            .label(t(loc, |m| m.money_page.recurring_back_to_list))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_recurring_detail(cx);
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_muted)
                            .child(t(loc, |m| m.money_page.recurring_detail_title)),
                    ),
            );
        }

        content = content
            .child(render_hero_card(&snap, mobile, loc, theme, cx))
            .child(render_kpi_grid(&snap, mobile, loc, theme))
            .child(render_history_card(&snap, mobile, loc, theme));

        let pad_bottom = px(24.0) + state.safe_area.total_bottom_px();
        let pad_left = px(pad) + state.safe_area.left_px();
        let pad_right = px(pad) + state.safe_area.right_px();

        let top_glow = linear_gradient(
            180.0,
            linear_color_stop(
                theme
                    .primary
                    .opacity(if theme.mode.is_dark() { 0.24 } else { 0.10 }),
                0.0,
            ),
            linear_color_stop(theme.bg_canvas.opacity(0.0), 0.36),
        )
        .color_space(ColorSpace::Oklab);

        div()
            .id(id)
            .relative()
            .flex_1()
            .w_full()
            .h_full()
            .min_w_0()
            .min_h_0()
            .bg(theme.bg_canvas)
            .font_family(theme.font_family)
            .child(div().absolute().inset_0().bg(top_glow))
            .child(
                ScrollArea::new("recurring-detail-scroll-area")
                    .vertical()
                    .scrollbar_mode(ScrollbarMode::Always)
                    .theme(theme)
                    .w_full()
                    .h_full()
                    .min_w_0()
                    .min_h_0()
                    .rounded_none()
                    .viewport_style(move |s| {
                        *s = std::mem::take(s)
                            .rounded_none()
                            .pt(px(pad))
                            .pb(pad_bottom)
                            .pl(pad_left)
                            .pr(pad_right);
                    })
                    .child(content),
            )
            .into_any_element()
    }
}

fn render_not_found(
    id: &'static str,
    state: &AppState,
    mobile: bool,
    pad: f32,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let pad_bottom = px(24.0) + state.safe_area.total_bottom_px();
    let pad_left = px(pad) + state.safe_area.left_px();
    let pad_right = px(pad) + state.safe_area.right_px();

    ScrollArea::new(id)
        .vertical()
        .scrollbar_mode(ScrollbarMode::Always)
        .theme(theme)
        .flex_1()
        .w_full()
        .h_full()
        .min_w_0()
        .min_h_0()
        .rounded_none()
        .bg(theme.bg_canvas)
        .font_family(theme.font_family)
        .viewport_style(move |s| {
            *s = std::mem::take(s)
                .rounded_none()
                .pt(px(pad))
                .pb(pad_bottom)
                .pl(pad_left)
                .pr(pad_right);
        })
        .child(
            div().w_full().max_w(px(640.0)).mx_auto().child(
                Empty::new()
                    .bordered(true)
                    .p(px(if mobile { 20.0 } else { 32.0 }))
                    .rounded(theme.radius_xl())
                    .bg(theme.bg_surface)
                    .theme(theme)
                    .child(
                        EmptyHeader::new()
                            .child(EmptyMedia::from_icon(AppIcon::SyncPending).theme(theme))
                            .child(
                                EmptyDescription::new(t(loc, |m| m.money_page.recurring_not_found))
                                    .theme(theme),
                            ),
                    )
                    .child(
                        Button::new("recurring-not-found-back-btn")
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::ArrowLeft)
                            .label(t(loc, |m| m.money_page.recurring_back_to_list))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_recurring_detail(cx);
                            })),
                    ),
            ),
        )
}

fn render_hero_card(
    snap: &RecurringDetailSnapshot,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let rule_id = snap.rule_id;
    let amount_color = match snap.tx_type {
        TransactionType::Income => surface.emerald,
        TransactionType::Expense => surface.coral,
        TransactionType::Handover => theme.warning_color,
    };
    let status_color = match snap.status {
        RecurringRuleStatus::Overdue { .. } => surface.coral,
        RecurringRuleStatus::DueToday => theme.warning_color,
        RecurringRuleStatus::Upcoming { .. } => surface.emerald,
        RecurringRuleStatus::Paused => theme.text_muted,
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(if mobile { 16.0 } else { 18.0 }))
        // 1. Calm Centered Hero
        .child(
            div()
                .w_full()
                .pt(px(if mobile { 8.0 } else { 4.0 }))
                .pb(px(4.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(render_rwf_inline(
                    &snap.amount_text,
                    if mobile { 32.0 } else { 36.0 },
                    FontWeight::BOLD,
                    amount_color,
                    theme.text_muted,
                ))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .px(px(12.0))
                                .py(px(5.0))
                                .rounded_full()
                                .bg(surface.card_bg)
                                .border_1()
                                .border_color(surface.card_border)
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    svg()
                                        .path(AppIcon::Calendar.asset_path())
                                        .size(px(IconSize::Xs.px()))
                                        .text_color(theme.accent_primary),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme.text_secondary)
                                        .child(format!(
                                            "{} · {} · {}",
                                            snap.frequency_label,
                                            snap.next_due_text,
                                            snap.wallet_label
                                        )),
                                ),
                        )
                        .child(
                            div()
                                .px(px(10.0))
                                .py(px(4.0))
                                .rounded_full()
                                .bg(status_color.opacity(0.16))
                                .border_1()
                                .border_color(status_color.opacity(0.38))
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(status_color)
                                .child(snap.status_label.clone()),
                        ),
                ),
        )
        // 2. 4-Tile Quick Actions Row
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(4)
                .gap(px(8.0))
                .child(render_quick_action_tile(
                    "recurring-detail-pay-btn",
                    AppIcon::Check,
                    t(loc, |m| m.money_page.recurring_record_payment_btn),
                    true,
                    false,
                    theme,
                    &surface,
                    cx.listener(move |this, _, window, cx| {
                        this.open_pay_recurring_modal(rule_id, window, cx);
                    }),
                ))
                .child(render_quick_action_tile(
                    "recurring-detail-break-btn",
                    AppIcon::Calendar,
                    t_dyn(loc, "money_page.recurring_skip_break"),
                    false,
                    false,
                    theme,
                    &surface,
                    cx.listener(move |this, _, _, cx| {
                        this.skip_recurring_break_month(rule_id, cx);
                    }),
                ))
                .child(render_quick_action_tile(
                    "recurring-detail-toggle-btn",
                    AppIcon::SyncPending,
                    if snap.is_active {
                        t(loc, |m| m.money_page.recurring_pause)
                    } else {
                        t(loc, |m| m.money_page.recurring_resume)
                    },
                    false,
                    false,
                    theme,
                    &surface,
                    cx.listener(move |this, _, _, cx| {
                        this.toggle_recurring_rule_active(rule_id, cx);
                    }),
                ))
                .child(render_quick_action_tile(
                    "recurring-detail-delete-btn",
                    AppIcon::Close,
                    t(loc, |m| m.categories.delete_action),
                    false,
                    true,
                    theme,
                    &surface,
                    cx.listener(move |this, _, _, cx| {
                        this.delete_recurring_rule(rule_id, cx);
                    }),
                )),
        )
}

fn render_quick_action_tile(
    id: &'static str,
    icon: AppIcon,
    label: String,
    highlighted: bool,
    destructive: bool,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let box_bg = if highlighted {
        theme.accent_primary
    } else {
        surface.card_bg
    };
    let box_hover = if highlighted {
        theme.primary_hover
    } else {
        surface.tile_hover_bg
    };
    let icon_color = if highlighted {
        gpui_kit::white()
    } else if destructive {
        surface.coral
    } else {
        theme.text_primary
    };

    div()
        .id(id)
        .min_w_0()
        .cursor_pointer()
        .on_click(on_click)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .w_full()
                .h(px(48.0))
                .rounded(theme.radius_lg())
                .bg(box_bg)
                .border_1()
                .border_color(if highlighted {
                    theme.accent_primary
                } else {
                    surface.card_border
                })
                .hover(move |s| s.bg(box_hover))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(icon.asset_path())
                        .size(px(IconSize::Md.px()))
                        .text_color(icon_color),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(if destructive {
                    surface.coral
                } else {
                    theme.text_secondary
                })
                .child(label),
        )
}

fn render_kpi_grid(
    snap: &RecurringDetailSnapshot,
    _mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    div()
        .w_full()
        .grid()
        .grid_cols(2)
        .gap(px(10.0))
        .child(
            div()
                .min_w_0()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_muted)
                        .child(t(loc, |m| m.money_page.recurring_kpi_total_paid)),
                )
                .child(render_rwf_inline(
                    &snap.total_paid_text,
                    18.0,
                    FontWeight::BOLD,
                    theme.text_primary,
                    theme.text_muted,
                )),
        )
        .child(
            div()
                .min_w_0()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_muted)
                        .child(t(loc, |m| m.money_page.recurring_kpi_payments_count)),
                )
                .child(
                    div()
                        .truncate()
                        .text_lg()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(format!(
                            "{} · {}",
                            snap.payments_count_text, snap.on_time_rate_text
                        )),
                ),
        )
}

fn render_history_card(
    snap: &RecurringDetailSnapshot,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let pad = if mobile { 16.0 } else { 20.0 };

    let mut card = div()
        .id("recurring-detail-history-card")
        .w_full()
        .p(px(pad))
        .rounded(theme.radius_xl())
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(px(12.0))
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
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(t(loc, |m| m.money_page.recurring_history_title)),
                )
                .child(
                    Badge::new(snap.payments_count_text.clone())
                        .secondary()
                        .theme(theme),
                ),
        );

    if snap.payments.is_empty() {
        card = card.child(
            Empty::new()
                .bordered(false)
                .py(px(16.0))
                .theme(theme)
                .child(
                    EmptyHeader::new()
                        .child(EmptyMedia::from_icon(AppIcon::Calendar).theme(theme))
                        .child(
                            EmptyDescription::new(t(loc, |m| m.money_page.recurring_history_empty))
                                .theme(theme),
                        ),
                ),
        );
    } else {
        let mut list = div().w_full().flex().flex_col();
        for (idx, item) in snap.payments.iter().enumerate() {
            if idx > 0 {
                list = list.child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .bg(theme.border_subtle.opacity(0.65)),
                );
            }
            list = list.child(render_payment_history_row(item, theme));
        }
        card = card.child(list);
    }

    card
}

fn render_payment_history_row(
    item: &RecurringPaymentItem,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let amount_color = match item.tx_type {
        TransactionType::Income => theme.income_color,
        TransactionType::Expense => theme.expense_color,
        TransactionType::Handover => theme.warning_color,
    };
    let timing_color = match item.timing {
        RecurringPaymentTiming::Early { .. } => theme.income_color,
        RecurringPaymentTiming::OnTime => theme.primary_hover,
        RecurringPaymentTiming::Late { .. } => theme.expense_color,
    };

    let mut sub_parts = vec![item.wallet_label.clone()];
    if let Some(ref recip) = item.recipient_summary {
        sub_parts.push(format!("→ {recip}"));
    }

    div()
        .id(format!("recurring-payment-row-{}", item.id))
        .w_full()
        .py(px(10.0))
        .flex()
        .flex_col()
        .gap(px(5.0))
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
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .child(item.scheduled_vs_paid_text.clone()),
                        )
                        .child(
                            div()
                                .px(px(6.0))
                                .py(px(2.0))
                                .rounded(theme.radius_sm())
                                .bg(timing_color.opacity(0.15))
                                .border_1()
                                .border_color(timing_color.opacity(0.38))
                                .text_size(px(10.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(timing_color)
                                .child(item.timing_label.clone()),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(amount_color)
                        .child(item.amount_text.clone()),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_size(px(11.0))
                .text_color(theme.text_muted)
                .child(sub_parts.join(" · ")),
        )
        .children(item.note.as_ref().map(|note| {
            div()
                .w_full()
                .text_size(px(11.0))
                .text_color(theme.text_secondary)
                .child(note.clone())
        }))
}
