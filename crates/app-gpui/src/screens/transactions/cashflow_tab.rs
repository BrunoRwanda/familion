//! Cash Flow tab for the Money page (`Screen::Transactions`) with 2 sub-tabs:
//! - Cash Flow (Income & Expenses searchable, filterable transaction ledger)
//! - Categories (Combined Income/Expense category share breakdown & category management)

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_core_domain::models::TransactionType;
use umuryango_i18n::t;

use crate::RootView;
use crate::common::{Button, ButtonSize, ButtonVariant};
use crate::components::dashboard::render_tx_item;
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::components::money::{MoneyCategoryInputs, SearchFilterBar};
use crate::components::quick_entry::QuickEntryMode;
use crate::screens::transactions::categories::render_categories_tab;
use crate::screens::transactions::inputs::MoneyScreenInputs;
use crate::screens::transactions::metrics::{CashFlowRowItem, MoneyPageSnapshot};
use crate::state::{
    AppState, CashFlowSubTab, CashflowAmountFilter, CashflowTimeFilter, MoneyCashflowFilter,
};
use crate::theme::SemanticTheme;

pub fn render_cashflow_add_button(
    id: &'static str,
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> Option<gpui_kit::AnyElement> {
    if state.cashflow_sub_tab == CashFlowSubTab::Categories {
        return None;
    }
    let locale = state.locale;
    let filter = state.money_cashflow_filter;
    let (label, mode_opt) = match filter {
        MoneyCashflowFilter::Income => (
            t(locale, |m| m.dashboard.quick_income_btn),
            Some(QuickEntryMode::Income),
        ),
        MoneyCashflowFilter::Expense => (
            t(locale, |m| m.dashboard.quick_expense_btn),
            Some(QuickEntryMode::Expense),
        ),
        MoneyCashflowFilter::Handover => (
            t(locale, |m| m.dashboard.quick_handover_short),
            Some(QuickEntryMode::Handover),
        ),
        MoneyCashflowFilter::All => (t(locale, |m| m.money_page.add_short_btn), None),
    };
    Some(
        Button::new(id)
            .size(ButtonSize::Sm)
            .icon_start(AppIcon::Add)
            .label(label)
            .theme(theme)
            .on_click(cx.listener(move |this, _, window, cx| match mode_opt {
                Some(QuickEntryMode::Handover) => this.open_quick_handover(window, cx),
                Some(mode) => this.open_money_entry(mode, window, cx),
                None => this.open_quick_entry(window, cx),
            }))
            .into_any_element(),
    )
}

pub fn render_cashflow_tab(
    snap: &MoneyPageSnapshot,
    state: &AppState,
    inputs: &MoneyScreenInputs,
    category_inputs: &MoneyCategoryInputs,
    is_mobile: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let locale = state.locale;
    let surface = DashboardSurface::from_theme(theme);
    let is_categories = state.cashflow_sub_tab == CashFlowSubTab::Categories;
    let active_filter = state.money_cashflow_filter;
    let hidden = state.hide_balances;
    let exp_display = if hidden {
        "••••••".to_string()
    } else {
        snap.balance_hero.expenses_value_text.clone()
    };
    let inc_display = if hidden {
        "••••••".to_string()
    } else {
        snap.balance_hero.income_value_text.clone()
    };

    let mut filter_pills = vec![
        (
            MoneyCashflowFilter::All,
            "cf-pill-all",
            t(locale, |m| m.money_page.filter_all),
        ),
        (
            MoneyCashflowFilter::Income,
            "cf-pill-income",
            t(locale, |m| m.money_page.legend_income),
        ),
        (
            MoneyCashflowFilter::Expense,
            "cf-pill-expense",
            t(locale, |m| m.money_page.legend_expenses),
        ),
    ];
    if snap.is_family
        || snap
            .cashflow_rows
            .iter()
            .any(|r| r.item.tx_type == TransactionType::Handover)
    {
        filter_pills.push((
            MoneyCashflowFilter::Handover,
            "cf-pill-handover",
            t(locale, |m| m.money_page.subtab_handovers),
        ));
    }
    let mut pill_row = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0));
    for (filt, pill_id, label) in filter_pills {
        let selected = !is_categories && active_filter == filt;
        let bg = if selected {
            theme.accent_primary
        } else {
            surface.card_bg
        };
        let border = if selected {
            theme.accent_primary
        } else {
            surface.card_border
        };
        let text_col = if selected {
            gpui_kit::white()
        } else {
            theme.text_secondary
        };
        pill_row = pill_row.child(
            div()
                .id(pill_id)
                .px(px(14.0))
                .py(px(6.0))
                .rounded_full()
                .bg(bg)
                .border_1()
                .border_color(border)
                .cursor_pointer()
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.state.cashflow_sub_tab = CashFlowSubTab::CashFlow;
                    this.set_money_cashflow_filter(filt, cx);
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
    pill_row = pill_row.child(
        div()
            .id("cf-pill-categories")
            .px(px(14.0))
            .py(px(6.0))
            .rounded_full()
            .bg(if is_categories {
                theme.accent_primary
            } else {
                surface.card_bg
            })
            .border_1()
            .border_color(if is_categories {
                theme.accent_primary
            } else {
                surface.card_border
            })
            .cursor_pointer()
            .on_click(cx.listener(|this, _, _, cx| {
                this.open_money_categories_tab(cx);
            }))
            .text_xs()
            .font_weight(if is_categories {
                FontWeight::BOLD
            } else {
                FontWeight::MEDIUM
            })
            .text_color(if is_categories {
                gpui_kit::white()
            } else {
                theme.text_secondary
            })
            .child(t(locale, |m| m.money_page.subtab_categories)),
    );

    let body = if is_categories {
        render_categories_tab(
            state,
            inputs,
            category_inputs,
            snap.is_family,
            is_mobile,
            theme,
            cx,
        )
        .into_any_element()
    } else {
        render_all_cashflow_ledger(snap, state, inputs, theme, cx).into_any_element()
    };

    let card_hover = surface.tile_hover_bg;
    let exp_border = if !is_categories && active_filter == MoneyCashflowFilter::Expense {
        theme.accent_primary
    } else {
        surface.card_border
    };
    let inc_border = if !is_categories && active_filter == MoneyCashflowFilter::Income {
        theme.accent_primary
    } else {
        surface.card_border
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(if is_mobile { 14.0 } else { 16.0 }))
        // 2-Column Expenses | Income Summary
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(2)
                .gap(px(10.0))
                .child(
                    div()
                        .id("cf-summary-expense-card")
                        .min_w_0()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.card_bg)
                        .border_1()
                        .border_color(exp_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(card_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.cashflow_sub_tab = CashFlowSubTab::CashFlow;
                            this.set_money_cashflow_filter(MoneyCashflowFilter::Expense, cx);
                        }))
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
                            &exp_display,
                            18.0,
                            FontWeight::BOLD,
                            surface.coral,
                            theme.text_muted,
                        )),
                )
                .child(
                    div()
                        .id("cf-summary-income-card")
                        .min_w_0()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.card_bg)
                        .border_1()
                        .border_color(inc_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(card_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.cashflow_sub_tab = CashFlowSubTab::CashFlow;
                            this.set_money_cashflow_filter(MoneyCashflowFilter::Income, cx);
                        }))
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
                            &inc_display,
                            18.0,
                            FontWeight::BOLD,
                            surface.emerald,
                            theme.text_muted,
                        )),
                ),
        )
        .child(pill_row)
        .child(body)
}

fn render_active_filter_chips(
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> Option<gpui_kit::AnyElement> {
    if !state.has_active_cashflow_filters() {
        return None;
    }
    let locale = state.locale;
    let mut row = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(6.0));

    let chip = |id: &'static str, label: String| {
        div()
            .id(id)
            .px(px(10.0))
            .py(px(4.0))
            .rounded_full()
            .bg(theme.bg_elevated)
            .border_1()
            .border_color(theme.border_subtle)
            .cursor_pointer()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .text_xs()
            .text_color(theme.text_primary)
            .child(label)
            .child(app_icon(
                AppIcon::Close,
                IconSize::Xs,
                IconTone::Muted,
                theme,
            ))
    };

    if let Some(wid) = state.cashflow_wallet_filter
        && let Some(w) = state.wallets.iter().find(|w| w.id == wid)
    {
        row = row.child(chip("cf-chip-wallet", w.name.clone()).on_click(cx.listener(
            |this, _, _, cx| {
                this.set_cashflow_wallet_filter(None, cx);
            },
        )));
    }

    if let Some(uid) = state.cashflow_person_filter
        && let Some(name) = state.actor_name(uid)
    {
        row = row.child(
            chip("cf-chip-person", name).on_click(cx.listener(|this, _, _, cx| {
                this.set_cashflow_person_filter(None, cx);
            })),
        );
    }

    if state.cashflow_time_filter != CashflowTimeFilter::PeriodDefault {
        let label = match state.cashflow_time_filter {
            CashflowTimeFilter::PeriodDefault => String::new(),
            CashflowTimeFilter::Today => t(locale, |m| m.money_page.filter_time_today),
            CashflowTimeFilter::ThisWeek => t(locale, |m| m.money_page.filter_time_week),
            CashflowTimeFilter::LastWeek => t(locale, |m| m.money_page.filter_time_last_week),
            CashflowTimeFilter::AllTime => t(locale, |m| m.dashboard.period_all_time),
        };
        row = row.child(
            chip("cf-chip-time", label).on_click(cx.listener(|this, _, _, cx| {
                this.set_cashflow_time_filter(CashflowTimeFilter::PeriodDefault, cx);
            })),
        );
    }

    if state.cashflow_amount_filter != CashflowAmountFilter::All {
        let label = match state.cashflow_amount_filter {
            CashflowAmountFilter::All => String::new(),
            CashflowAmountFilter::Under10k => t(locale, |m| m.money_page.filter_amount_under_10k),
            CashflowAmountFilter::From10kTo50k => t(locale, |m| m.money_page.filter_amount_10k_50k),
            CashflowAmountFilter::From50kTo200k => {
                t(locale, |m| m.money_page.filter_amount_50k_200k)
            }
            CashflowAmountFilter::Over200k => t(locale, |m| m.money_page.filter_amount_over_200k),
        };
        row = row.child(
            chip("cf-chip-amount", label).on_click(cx.listener(|this, _, _, cx| {
                this.set_cashflow_amount_filter(CashflowAmountFilter::All, cx);
            })),
        );
    }

    if state.cashflow_time_filter == CashflowTimeFilter::PeriodDefault {
        if let Some(from) = state.cashflow_date_from {
            row = row.child(
                chip(
                    "cf-chip-date-from",
                    format!("{}: {from}", t(locale, |m| m.money_page.filter_from_date)),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.cashflow_date_from = None;
                    cx.notify();
                })),
            );
        }

        if let Some(to) = state.cashflow_date_to {
            row = row.child(
                chip(
                    "cf-chip-date-to",
                    format!("{}: {to}", t(locale, |m| m.money_page.filter_to_date)),
                )
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.cashflow_date_to = None;
                    cx.notify();
                })),
            );
        }
    }

    if let Some(min) = state.cashflow_min_amount {
        row = row.child(
            chip("cf-chip-min-amt", format!(">= {} RWF", min.normalize())).on_click(cx.listener(
                |this, _, window, cx| {
                    this.money_inputs
                        .cashflow_min_amount
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    this.state.cashflow_min_amount = None;
                    cx.notify();
                },
            )),
        );
    }

    if let Some(max) = state.cashflow_max_amount {
        row = row.child(
            chip("cf-chip-max-amt", format!("<= {} RWF", max.normalize())).on_click(cx.listener(
                |this, _, window, cx| {
                    this.money_inputs
                        .cashflow_max_amount
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    this.state.cashflow_max_amount = None;
                    cx.notify();
                },
            )),
        );
    }

    row = row.child(
        div()
            .id("cf-chip-clear-all")
            .px(px(8.0))
            .py(px(4.0))
            .cursor_pointer()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.accent_primary)
            .child(t(locale, |m| m.money_page.clear_filters))
            .on_click(cx.listener(|this, _, window, cx| {
                this.money_inputs.clear_cashflow_filter_inputs(window, cx);
                this.clear_cashflow_filters(cx);
            })),
    );

    Some(row.into_any_element())
}

fn render_all_cashflow_ledger(
    snap: &MoneyPageSnapshot,
    state: &AppState,
    inputs: &MoneyScreenInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let locale = state.locale;
    let surface = DashboardSurface::from_theme(theme);

    let mut card = div()
        .id("money-cashflow-card")
        .w_full()
        .p(px(14.0))
        .rounded(theme.radius_lg())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(SearchFilterBar::render_with_button(
                            "money-cashflow-search-bar",
                            &inputs.cashflow_search,
                            state.has_active_cashflow_filters(),
                            cx.listener(|this, _, _, cx| {
                                let next = !this.state.money_filter_menu_open;
                                this.set_money_filter_menu_open(next, cx);
                            }),
                            theme,
                            cx,
                        )),
                )
                .children(render_cashflow_add_button(
                    "money-cashflow-inline-add-btn",
                    state,
                    theme,
                    cx,
                )),
        )
        .children(render_active_filter_chips(state, theme, cx));

    if snap.cashflow_rows.is_empty() {
        card = card.child(
            div()
                .w_full()
                .py(px(24.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(t(locale, |m| m.money_page.no_matching_entries)),
                )
                .child(
                    Button::new("money-cashflow-empty-log")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(locale, |m| m.dashboard.quick_log_btn))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_quick_entry(window, cx);
                        })),
                ),
        );
    } else {
        let mut list = div().w_full().flex().flex_col();
        for (idx, row) in snap.cashflow_rows.iter().enumerate() {
            if idx > 0 {
                list = list.child(
                    div()
                        .w_full()
                        .h(px(1.0))
                        .bg(theme.border_subtle.opacity(0.65)),
                );
            }
            list = list.child(render_cashflow_row(row, snap.is_family, theme, cx));
        }
        card = card.child(list);
    }

    card
}

fn render_cashflow_row(
    row: &CashFlowRowItem,
    is_family: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let tx_id = row.tx_id;

    div()
        .id(format!("cf-tx-row-{tx_id}"))
        .w_full()
        .px(px(6.0))
        .rounded(theme.radius_md())
        .cursor_pointer()
        .hover(|s| s.bg(theme.bg_canvas.opacity(0.45)))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.open_modal(
                crate::state::ActiveModal::ViewTransaction {
                    transaction_id: tx_id,
                },
                window,
                cx,
            );
        }))
        .child(render_tx_item(&row.item, is_family, theme))
}
