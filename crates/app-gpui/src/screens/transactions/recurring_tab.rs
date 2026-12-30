//! Recurring sub-tab under Commit (`MoneyTab::Commit` -> `CommitSubTab::Recurring`).
//! Clicking a rule row opens the dedicated detail & payment history page (`RecurringDetailView`).

use std::rc::Rc;

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, svg,
};
use rust_decimal::Decimal;
use umuryango_core_domain::models::{RecurringFrequency, RecurringPaymentTiming, TransactionType};
use umuryango_i18n::{Locale, t, t_args};

use super::recurring_metrics::RecurringRuleStatus;
use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{Button, ButtonSize, ButtonVariant};
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::components::icon::{AppIcon, IconSize};
use crate::components::money::{SearchFilterBar, SearchFilterMenuItem};
use crate::screens::transactions::inputs::MoneyScreenInputs;
use crate::screens::transactions::metrics::{MoneyPageSnapshot, RecurringItem};
use crate::state::{ActiveModal, AppState, MoneyRecurringFilter, RecurringSummaryHorizon};
use crate::theme::SemanticTheme;

pub fn render_recurring_subtab(
    snap: &MoneyPageSnapshot,
    state: &AppState,
    inputs: &MoneyScreenInputs,
    is_mobile: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let locale = state.locale;
    let surface = DashboardSurface::from_theme(theme);
    let active_filter = state.money_recurring_filter;

    let horizon = state.recurring_summary_horizon;
    let mut period_income = Decimal::ZERO;
    let mut period_expense = Decimal::ZERO;
    for rule in &state.recurring_rules {
        if !rule.is_active {
            continue;
        }
        let scaled = match (horizon, rule.frequency) {
            (RecurringSummaryHorizon::Week, RecurringFrequency::Daily) => {
                rule.amount * Decimal::from(7)
            }
            (RecurringSummaryHorizon::Week, RecurringFrequency::Weekly) => rule.amount,
            (RecurringSummaryHorizon::Week, RecurringFrequency::Monthly) => {
                rule.amount / Decimal::from(4)
            }
            (RecurringSummaryHorizon::Week, RecurringFrequency::Quarterly) => {
                rule.amount / Decimal::from(12)
            }
            (RecurringSummaryHorizon::Week, RecurringFrequency::Yearly) => {
                rule.amount / Decimal::from(52)
            }
            (RecurringSummaryHorizon::Month, RecurringFrequency::Daily) => {
                rule.amount * Decimal::from(30)
            }
            (RecurringSummaryHorizon::Month, RecurringFrequency::Weekly) => {
                rule.amount * Decimal::from(4)
            }
            (RecurringSummaryHorizon::Month, RecurringFrequency::Monthly) => rule.amount,
            (RecurringSummaryHorizon::Month, RecurringFrequency::Quarterly) => {
                rule.amount / Decimal::from(3)
            }
            (RecurringSummaryHorizon::Month, RecurringFrequency::Yearly) => {
                rule.amount / Decimal::from(12)
            }
            (RecurringSummaryHorizon::Quarter, RecurringFrequency::Daily) => {
                rule.amount * Decimal::from(90)
            }
            (RecurringSummaryHorizon::Quarter, RecurringFrequency::Weekly) => {
                rule.amount * Decimal::from(12)
            }
            (RecurringSummaryHorizon::Quarter, RecurringFrequency::Monthly) => {
                rule.amount * Decimal::from(3)
            }
            (RecurringSummaryHorizon::Quarter, RecurringFrequency::Quarterly) => rule.amount,
            (RecurringSummaryHorizon::Quarter, RecurringFrequency::Yearly) => {
                rule.amount / Decimal::from(4)
            }
            (RecurringSummaryHorizon::Year, RecurringFrequency::Daily) => {
                rule.amount * Decimal::from(365)
            }
            (RecurringSummaryHorizon::Year, RecurringFrequency::Weekly) => {
                rule.amount * Decimal::from(52)
            }
            (RecurringSummaryHorizon::Year, RecurringFrequency::Monthly) => {
                rule.amount * Decimal::from(12)
            }
            (RecurringSummaryHorizon::Year, RecurringFrequency::Quarterly) => {
                rule.amount * Decimal::from(4)
            }
            (RecurringSummaryHorizon::Year, RecurringFrequency::Yearly) => rule.amount,
        };
        match rule.tx_type {
            TransactionType::Income => period_income += scaled,
            TransactionType::Expense => period_expense += scaled,
            TransactionType::Handover => {}
        }
    }
    let period_net = period_income - period_expense;
    let net_prefix = if period_net > Decimal::ZERO {
        "+"
    } else if period_net < Decimal::ZERO {
        "-"
    } else {
        ""
    };
    let net_str = format!(
        "{net_prefix}{}",
        format_display_money(
            period_net.abs(),
            &state.display_currency,
            state.currency_rate_from_rwf,
        )
    );
    let net_color = if period_net > Decimal::ZERO {
        surface.emerald
    } else if period_net < Decimal::ZERO {
        surface.coral
    } else {
        theme.text_primary
    };
    let inc_str = format_display_money(
        period_income,
        &state.display_currency,
        state.currency_rate_from_rwf,
    );
    let exp_str = format_display_money(
        period_expense,
        &state.display_currency,
        state.currency_rate_from_rwf,
    );

    let horizon_options = [
        (
            RecurringSummaryHorizon::Week,
            "recurring-horizon-week",
            t(locale, |m| m.money_page.freq_weekly),
        ),
        (
            RecurringSummaryHorizon::Month,
            "recurring-horizon-month",
            t(locale, |m| m.money_page.freq_monthly),
        ),
        (
            RecurringSummaryHorizon::Quarter,
            "recurring-horizon-quarter",
            t(locale, |m| m.money_page.freq_quarterly),
        ),
        (
            RecurringSummaryHorizon::Year,
            "recurring-horizon-year",
            t(locale, |m| m.money_page.freq_yearly),
        ),
    ];
    let mut horizon_bar = div()
        .p(px(3.0))
        .rounded_full()
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0));
    for (opt, btn_id, label) in horizon_options {
        let selected = horizon == opt;
        let bg = if selected {
            theme.accent_primary
        } else {
            gpui_kit::transparent_black()
        };
        let text_col = if selected {
            gpui_kit::white()
        } else {
            theme.text_muted
        };
        horizon_bar = horizon_bar.child(
            div()
                .id(btn_id)
                .px(px(12.0))
                .py(px(4.0))
                .rounded_full()
                .bg(bg)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.recurring_summary_horizon = opt;
                    cx.notify();
                }))
                .text_xs()
                .font_weight(if selected {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(text_col)
                .child(label),
        );
    }

    let menu_items = vec![
        SearchFilterMenuItem {
            id: "rec-filter-all".to_string(),
            label: t(locale, |m| m.money_page.filter_all),
            checked: active_filter == MoneyRecurringFilter::All,
            icon: None,
            separator_before: false,
            on_select: Rc::new(|this, _, cx| {
                this.set_money_recurring_filter(MoneyRecurringFilter::All, cx);
            }),
        },
        SearchFilterMenuItem {
            id: "rec-filter-income".to_string(),
            label: t(locale, |m| m.money_page.legend_income),
            checked: active_filter == MoneyRecurringFilter::Income,
            icon: Some(AppIcon::Income),
            separator_before: false,
            on_select: Rc::new(|this, _, cx| {
                this.set_money_recurring_filter(MoneyRecurringFilter::Income, cx);
            }),
        },
        SearchFilterMenuItem {
            id: "rec-filter-expense".to_string(),
            label: t(locale, |m| m.money_page.legend_expenses),
            checked: active_filter == MoneyRecurringFilter::Expense,
            icon: Some(AppIcon::Expense),
            separator_before: false,
            on_select: Rc::new(|this, _, cx| {
                this.set_money_recurring_filter(MoneyRecurringFilter::Expense, cx);
            }),
        },
        SearchFilterMenuItem {
            id: "rec-filter-active".to_string(),
            label: t(locale, |m| m.money_page.filter_active),
            checked: active_filter == MoneyRecurringFilter::Active,
            icon: Some(AppIcon::Check),
            separator_before: true,
            on_select: Rc::new(|this, _, cx| {
                this.set_money_recurring_filter(MoneyRecurringFilter::Active, cx);
            }),
        },
        SearchFilterMenuItem {
            id: "rec-filter-paused".to_string(),
            label: t(locale, |m| m.money_page.filter_paused),
            checked: active_filter == MoneyRecurringFilter::Paused,
            icon: None,
            separator_before: false,
            on_select: Rc::new(|this, _, cx| {
                this.set_money_recurring_filter(MoneyRecurringFilter::Paused, cx);
            }),
        },
    ];

    let mut card = div()
        .id("money-commit-recurring-card")
        .w_full()
        .rounded(theme.radius_lg())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .p(px(14.0))
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(div().flex_1().min_w_0().child(SearchFilterBar::render(
                    "money-recurring-search-bar",
                    &inputs.recurring_search,
                    state.money_filter_menu_open,
                    menu_items,
                    theme,
                    cx,
                )))
                .children((!is_mobile).then(|| {
                    Button::new("money-recurring-add-btn")
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::Add)
                        .label(t(locale, |m| m.money_page.add_short_btn))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(ActiveModal::AddRecurring, window, cx);
                        }))
                })),
        );

    if snap.recurring_items.is_empty() {
        card = card.child(
            div()
                .w_full()
                .py(px(20.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(t(locale, |m| m.money_page.recurring_empty)),
                )
                .child(
                    Button::new("money-recurring-empty-add")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(locale, |m| m.money_page.new_recurring_title))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(ActiveModal::AddRecurring, window, cx);
                        })),
                ),
        );
    } else {
        let mut list = div().w_full().flex().flex_col();
        for (idx, item) in snap.recurring_items.iter().enumerate() {
            if idx > 0 {
                list = list.child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .bg(theme.border_subtle.opacity(0.65)),
                );
            }
            list = list.child(render_recurring_row(item, locale, theme, cx));
        }
        card = card.child(list);
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(if is_mobile { 14.0 } else { 16.0 }))
        // Monthly Net Gain Hero
        .child(
            div()
                .w_full()
                .pt(px(4.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(6.0))
                .child(render_rwf_inline(
                    &net_str,
                    if is_mobile { 28.0 } else { 32.0 },
                    FontWeight::BOLD,
                    net_color,
                    theme.text_muted,
                ))
                .child(horizon_bar),
        )
        // 2-Column Monthly Income vs Expense
        .child(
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
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_muted)
                                .child(t(locale, |m| m.money_page.legend_income)),
                        )
                        .child(render_rwf_inline(
                            &inc_str,
                            18.0,
                            FontWeight::BOLD,
                            surface.emerald,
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
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_muted)
                                .child(t(locale, |m| m.money_page.legend_expenses)),
                        )
                        .child(render_rwf_inline(
                            &exp_str,
                            18.0,
                            FontWeight::BOLD,
                            surface.coral,
                            theme.text_muted,
                        )),
                ),
        )
        .child(card)
}

fn render_recurring_row(
    item: &RecurringItem,
    locale: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let rule_id = item.rule_id;
    let amount_color = match item.tx_type {
        TransactionType::Income => theme.income_color,
        TransactionType::Expense => theme.expense_color,
        TransactionType::Handover => theme.warning_color,
    };

    let status_color = match item.status {
        RecurringRuleStatus::Overdue { .. } => theme.expense_color,
        RecurringRuleStatus::DueToday => theme.warning_color,
        RecurringRuleStatus::Upcoming { .. } => theme.income_color,
        RecurringRuleStatus::Paused => theme.text_muted,
    };

    let timing_badge =
        item.last_timing
            .zip(item.last_timing_badge.as_ref())
            .map(|(timing, label)| {
                let color = match timing {
                    RecurringPaymentTiming::Early { .. } => theme.income_color,
                    RecurringPaymentTiming::OnTime => theme.primary_hover,
                    RecurringPaymentTiming::Late { .. } => theme.expense_color,
                };
                div()
                    .flex_shrink_0()
                    .px(px(6.0))
                    .py(px(2.0))
                    .rounded(theme.radius_sm())
                    .bg(color.opacity(0.14))
                    .border_1()
                    .border_color(color.opacity(0.38))
                    .text_size(px(10.0))
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(color)
                    .child(label.clone())
            });

    let mut meta_text = item.subtitle.clone();
    if item.payments_count > 0 {
        let count_str = item.payments_count.to_string();
        meta_text.push_str(" · ");
        meta_text.push_str(&t_args(
            locale,
            |m| m.money_page.recurring_payments_summary,
            &[("count", &count_str)],
        ));
    }

    div()
        .id(format!("recurring-row-{rule_id}"))
        .w_full()
        .py(px(10.0))
        .px(px(6.0))
        .rounded(theme.radius_md())
        .cursor_pointer()
        .hover(|s| s.bg(theme.bg_canvas.opacity(0.7)))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_recurring_detail(rule_id, cx);
        }))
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
                .gap(px(10.0))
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
                                .min_w_0()
                                .truncate()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(if item.is_active {
                                    theme.text_primary
                                } else {
                                    theme.text_muted
                                })
                                .child(item.title.clone()),
                        )
                        .child(
                            div()
                                .flex_shrink_0()
                                .px(px(6.0))
                                .py(px(2.0))
                                .rounded(theme.radius_sm())
                                .bg(status_color.opacity(0.14))
                                .border_1()
                                .border_color(status_color.opacity(0.38))
                                .text_size(px(10.0))
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(status_color)
                                .child(item.status_badge.clone()),
                        )
                        .children(timing_badge),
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
        .children(item.recipient_summary.as_ref().map(|recip| {
            div()
                .w_full()
                .truncate()
                .text_size(px(11.0))
                .text_color(theme.text_secondary)
                .child(format!("→ {recip}"))
        }))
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
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .child(meta_text),
                )
                .child(
                    svg()
                        .path(AppIcon::ChevronRight.asset_path())
                        .size(px(IconSize::Xs.px()))
                        .text_color(theme.text_muted),
                ),
        )
}
