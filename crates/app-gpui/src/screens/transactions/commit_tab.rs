//! Commit tab for the Money page (`Screen::Transactions`) with 3 sub-tabs:
//! - Loans & Debts
//! - Handovers
//! - Recurring (delegated to `recurring_tab`)

use std::rc::Rc;

use gpui_kit::{
    Context, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px,
};
use rust_decimal::Decimal;
use umuryango_core_domain::models::LoanDirection;
use umuryango_i18n::t;

use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{Button, ButtonSize, ButtonVariant, PresetRadius};
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::components::money::{SearchFilterBar, SearchFilterMenuItem, SummaryHighlightBanner};
use crate::screens::transactions::inputs::MoneyScreenInputs;
use crate::screens::transactions::metrics::{CommitLoanItem, HandoverItem, MoneyPageSnapshot};
use crate::screens::transactions::recurring_tab::render_recurring_subtab;
use crate::state::{ActiveModal, AppState, CommitSubTab, MoneyLoanFilter};
use crate::theme::SemanticTheme;

pub fn render_commit_tab(
    snap: &MoneyPageSnapshot,
    state: &AppState,
    inputs: &MoneyScreenInputs,
    is_mobile: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    match state.commit_sub_tab {
        CommitSubTab::Loans => {
            render_loans_subtab(snap, state, inputs, is_mobile, theme, cx).into_any_element()
        }
        CommitSubTab::Handovers => {
            render_handovers_subtab(snap, state, inputs, is_mobile, theme, cx).into_any_element()
        }
        CommitSubTab::Recurring => {
            render_recurring_subtab(snap, state, inputs, is_mobile, theme, cx).into_any_element()
        }
    }
}

pub(super) fn render_card_add_pill<F>(
    id: &'static str,
    label: String,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
    on_click: F,
) -> impl IntoElement
where
    F: Fn(&mut RootView, &mut Window, &mut Context<RootView>) + 'static,
{
    div()
        .id(id)
        .flex_shrink_0()
        .px(px(12.0))
        .py(px(6.0))
        .rounded(PresetRadius::FULL)
        .bg(theme.bg_canvas)
        .border_1()
        .border_color(theme.border_subtle)
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(5.0))
        .hover(|s| s.border_color(theme.primary.opacity(0.75)))
        .on_click(cx.listener(move |this, _, window, cx| {
            on_click(this, window, cx);
        }))
        .child(app_icon(
            AppIcon::Add,
            IconSize::Xs,
            IconTone::Default,
            theme,
        ))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(label),
        )
}

fn render_loans_subtab(
    snap: &MoneyPageSnapshot,
    state: &AppState,
    inputs: &MoneyScreenInputs,
    is_mobile: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let locale = state.locale;
    let surface = DashboardSurface::from_theme(theme);
    let active_filter = state.money_loan_filter;
    let hidden = state.hide_balances;
    let accent_cycle = [surface.emerald, theme.warning_color, theme.primary_hover];

    let mut total_lent = Decimal::ZERO;
    let mut total_borrowed = Decimal::ZERO;
    for loan in &state.loans {
        let rem = loan.balance_remaining.max(Decimal::ZERO);
        match loan.direction {
            LoanDirection::Lent => total_lent += rem,
            LoanDirection::Borrowed => total_borrowed += rem,
        }
    }
    let lent_str = if hidden {
        "••••••".to_string()
    } else {
        format_display_money(
            total_lent,
            &state.display_currency,
            state.currency_rate_from_rwf,
        )
    };
    let borrowed_str = if hidden {
        "••••••".to_string()
    } else {
        format_display_money(
            total_borrowed,
            &state.display_currency,
            state.currency_rate_from_rwf,
        )
    };

    let filter_pills = [
        (
            MoneyLoanFilter::All,
            "loans-pill-all",
            t(locale, |m| m.money_page.filter_all),
        ),
        (
            MoneyLoanFilter::Lent,
            "loans-pill-lent",
            t(locale, |m| m.loans.lent_out),
        ),
        (
            MoneyLoanFilter::Borrowed,
            "loans-pill-borrowed",
            t(locale, |m| m.loans.borrowed),
        ),
        (
            MoneyLoanFilter::Repaid,
            "loans-pill-repaid",
            t(locale, |m| m.money_page.filter_repaid),
        ),
    ];
    let mut pill_row = div()
        .w_full()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0));
    for (filt, pill_id, label) in filter_pills {
        let selected = active_filter == filt;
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
                    this.set_money_loan_filter(filt, cx);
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

    let mut card = div()
        .id("money-commit-loans-card")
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
                .gap(px(8.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .child(SearchFilterBar::render_with_button(
                            "money-loans-search-bar",
                            &inputs.loans_search,
                            state.has_active_loan_filters(),
                            cx.listener(|this, _, _, cx| {
                                let next = !this.state.money_filter_menu_open;
                                this.set_money_filter_menu_open(next, cx);
                            }),
                            theme,
                            cx,
                        )),
                )
                .children((!is_mobile).then(|| {
                    Button::new("money-loans-add-btn")
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::Add)
                        .label(t(locale, |m| m.money_page.add_short_btn))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(ActiveModal::AddLoan, window, cx);
                        }))
                })),
        )
        .children(render_active_loan_filter_chips(state, theme, cx));

    if snap.commit_loans.is_empty() {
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
                        .child(t(locale, |m| m.money_page.loans_empty)),
                )
                .child(
                    Button::new("money-loans-empty-add")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(locale, |m| m.loans.record_loan_btn))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(ActiveModal::AddLoan, window, cx);
                        })),
                ),
        );
    } else {
        card = card.child(div().w_full().flex().flex_col().gap(px(14.0)).children(
            snap.commit_loans.iter().enumerate().map(|(idx, loan)| {
                let accent = accent_cycle[idx % accent_cycle.len()];
                render_loan_row(idx, loan, accent, theme, cx)
            }),
        ));
    }

    let card_hover = surface.tile_hover_bg;
    let lent_border = if active_filter == MoneyLoanFilter::Lent {
        theme.accent_primary
    } else {
        surface.card_border
    };
    let borrowed_border = if active_filter == MoneyLoanFilter::Borrowed {
        theme.accent_primary
    } else {
        surface.card_border
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(if is_mobile { 14.0 } else { 16.0 }))
        // 2-Column Owed to Us | We Owe Summary
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(2)
                .gap(px(10.0))
                .child(
                    div()
                        .id("loans-summary-lent-card")
                        .min_w_0()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.card_bg)
                        .border_1()
                        .border_color(lent_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(card_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_money_loan_filter(MoneyLoanFilter::Lent, cx);
                        }))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_muted)
                                .child(t(locale, |m| m.loans.lent_out)),
                        )
                        .child(render_rwf_inline(
                            &lent_str,
                            18.0,
                            FontWeight::BOLD,
                            surface.emerald,
                            theme.text_muted,
                        )),
                )
                .child(
                    div()
                        .id("loans-summary-borrowed-card")
                        .min_w_0()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.card_bg)
                        .border_1()
                        .border_color(borrowed_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(card_hover))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.set_money_loan_filter(MoneyLoanFilter::Borrowed, cx);
                        }))
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_muted)
                                .child(t(locale, |m| m.loans.borrowed)),
                        )
                        .child(render_rwf_inline(
                            &borrowed_str,
                            18.0,
                            FontWeight::BOLD,
                            surface.coral,
                            theme.text_muted,
                        )),
                ),
        )
        .child(pill_row)
        .child(card)
}

fn render_loan_row(
    idx: usize,
    loan: &CommitLoanItem,
    accent: Hsla,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loan_id = loan.loan_id;

    div()
        .id(format!("money-loan-row-{idx}-{loan_id}"))
        .w_full()
        .p(px(6.0))
        .rounded(theme.radius_md())
        .cursor_pointer()
        .hover(|s| s.bg(theme.bg_canvas.opacity(0.45)))
        .on_click(cx.listener(move |this, _, _, cx| {
            this.open_loan_detail(loan_id, cx);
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
                        .truncate()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(loan.counterparty.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(accent)
                        .child(loan.amount_text.clone()),
                ),
        )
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
                        .truncate()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(loan.subtitle.clone()),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(loan.direction_label.clone()),
                ),
        )
}

fn render_handovers_subtab(
    snap: &MoneyPageSnapshot,
    state: &AppState,
    inputs: &MoneyScreenInputs,
    is_mobile: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let locale = state.locale;
    let pad = if is_mobile { 16.0 } else { 20.0 };

    let banner = SummaryHighlightBanner::render(
        &t(locale, |m| m.money_page.internal_handovers_caps),
        &snap.handovers_total_text,
        &t(locale, |m| m.money_page.excl_income_exp_badge),
        is_mobile,
        theme,
    );

    let mut menu_items = vec![SearchFilterMenuItem {
        id: "handovers-all".to_string(),
        label: t(locale, |m| m.money_page.filter_all),
        checked: true,
        icon: None,
        separator_before: false,
        on_select: Rc::new(|_, _, cx| {
            cx.notify();
        }),
    }];
    if snap.is_family {
        menu_items.push(SearchFilterMenuItem {
            id: "handovers-add-action".to_string(),
            label: t(locale, |m| m.dashboard.handover_btn),
            checked: false,
            icon: Some(AppIcon::Handover),
            separator_before: true,
            on_select: Rc::new(|this, window, cx| {
                this.open_quick_handover(window, cx);
            }),
        });
    }

    let mut card = div()
        .id("money-commit-handovers-card")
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
                        .min_w_0()
                        .flex_1()
                        .truncate()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(t(locale, |m| m.money_page.subtab_handovers)),
                )
                .children(snap.is_family.then(|| {
                    render_card_add_pill(
                        "money-handovers-add-btn",
                        t(locale, |m| m.money_page.add_short_btn),
                        theme,
                        cx,
                        |this, window, cx| {
                            this.open_quick_handover(window, cx);
                        },
                    )
                })),
        );

    if !snap.is_family && snap.commit_handovers.is_empty() {
        card = card.child(
            div()
                .w_full()
                .py(px(20.0))
                .flex()
                .items_center()
                .justify_center()
                .text_center()
                .text_xs()
                .text_color(theme.text_muted)
                .child(t(locale, |m| m.money_page.handovers_personal_hint)),
        );
    } else {
        card = card.child(SearchFilterBar::render(
            "money-handovers-search-bar",
            &inputs.handovers_search,
            state.money_filter_menu_open,
            menu_items,
            theme,
            cx,
        ));

        if snap.commit_handovers.is_empty() {
            card = card.child(
                div()
                    .w_full()
                    .py(px(20.0))
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(t(locale, |m| m.money_page.handovers_empty)),
            );
        } else {
            let mut list = div().w_full().flex().flex_col();
            for (idx, h) in snap.commit_handovers.iter().enumerate() {
                if idx > 0 {
                    list = list.child(
                        div()
                            .w_full()
                            .h(px(1.0))
                            .bg(theme.border_subtle.opacity(0.65)),
                    );
                }
                list = list.child(render_handover_row(h, theme));
            }
            card = card.child(list);
        }
    }

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(banner)
        .child(card)
}

fn render_handover_row(item: &HandoverItem, theme: &SemanticTheme) -> impl IntoElement {
    div()
        .id(format!("handover-row-{}", item.tx_id))
        .w_full()
        .py(px(10.0))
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
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .w_full()
                        .truncate()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(item.route_title.clone()),
                )
                .children(item.notes.as_ref().map(|notes| {
                    div()
                        .w_full()
                        .truncate()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .child(notes.clone())
                }))
                .child(
                    div()
                        .w_full()
                        .truncate()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .child(item.wallet_time_subtitle.clone()),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(theme.warning_color)
                .child(item.amount_text.clone()),
        )
}

fn render_active_loan_filter_chips(
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> Option<gpui_kit::AnyElement> {
    if !state.has_active_loan_filters() {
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

    if let Some(from) = state.loan_date_from {
        row = row.child(
            chip(
                "loan-chip-date-from",
                format!("{}: {from}", t(locale, |m| m.money_page.filter_from_date)),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.loan_date_from = None;
                cx.notify();
            })),
        );
    }

    if let Some(to) = state.loan_date_to {
        row = row.child(
            chip(
                "loan-chip-date-to",
                format!("{}: {to}", t(locale, |m| m.money_page.filter_to_date)),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.state.loan_date_to = None;
                cx.notify();
            })),
        );
    }

    if let Some(min) = state.loan_min_amount {
        row = row.child(
            chip("loan-chip-min-amt", format!(">= {} RWF", min.normalize())).on_click(cx.listener(
                |this, _, window, cx| {
                    this.money_inputs
                        .loan_min_amount
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    this.state.loan_min_amount = None;
                    cx.notify();
                },
            )),
        );
    }

    if let Some(max) = state.loan_max_amount {
        row = row.child(
            chip("loan-chip-max-amt", format!("<= {} RWF", max.normalize())).on_click(cx.listener(
                |this, _, window, cx| {
                    this.money_inputs
                        .loan_max_amount
                        .update(cx, |input, cx| input.set_value("", window, cx));
                    this.state.loan_max_amount = None;
                    cx.notify();
                },
            )),
        );
    }

    row = row.child(
        div()
            .id("loan-chip-clear-all")
            .px(px(8.0))
            .py(px(4.0))
            .cursor_pointer()
            .text_xs()
            .font_weight(FontWeight::MEDIUM)
            .text_color(theme.accent_primary)
            .child(t(locale, |m| m.money_page.clear_filters))
            .on_click(cx.listener(|this, _, window, cx| {
                this.money_inputs.clear_loan_filter_inputs(window, cx);
                this.clear_loan_filters(cx);
            })),
    );

    Some(row.into_any_element())
}
