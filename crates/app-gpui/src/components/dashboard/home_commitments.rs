//! Compact Loans & Debts and Recurring Schedules preview cards for Home (`Screen::Dashboard`).

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_core_domain::models::{LoanDirection, LoanStatus, TransactionType};
use umuryango_i18n::{t, t_dyn};

use super::surface::{DashboardSurface, render_icon_well};
use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{Button, ButtonSize, ButtonVariant};
use crate::components::icon::{AppIcon, IconSize};
use crate::state::{ActiveModal, AppState, CommitSubTab, MoneyLoanFilter, MoneyTab, Screen};
use crate::theme::SemanticTheme;

const MASKED_AMOUNT: &str = "••••••";

pub struct HomeCommitments;

impl HomeCommitments {
    /// Renders a compact preview of active Loans & Debts on Home.
    /// Clicking a loan opens `LoanDetailView`; clicking `View all ->` opens the full Loans page.
    pub fn render_loans_preview_card(
        state: &AppState,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let surface = DashboardSurface::from_theme(theme);
        let hidden = state.hide_balances;

        let active_loans: Vec<_> = state
            .loans
            .iter()
            .filter(|l| l.status != LoanStatus::Repaid)
            .take(3)
            .collect();

        let body = if active_loans.is_empty() {
            div()
                .w_full()
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .py(px(18.0))
                .px(px(16.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.text_muted)
                        .child(t_dyn(locale, "loans.empty")),
                )
                .child(
                    Button::new("home-loans-empty-add")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(locale, |m| m.money_page.add_short_btn))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(ActiveModal::AddLoan, window, cx);
                        })),
                )
                .into_any_element()
        } else {
            let total = active_loans.len();
            let mut list_col = div()
                .w_full()
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .overflow_hidden()
                .flex()
                .flex_col();

            for (idx, loan) in active_loans.into_iter().enumerate() {
                let loan_id = loan.id;
                let is_last = idx + 1 == total;
                let row_hover = surface.tile_hover_bg;
                let amt_text = if hidden {
                    MASKED_AMOUNT.to_string()
                } else {
                    format_display_money(
                        loan.balance_remaining,
                        &state.display_currency,
                        state.currency_rate_from_rwf,
                    )
                };
                let (dir_label, amt_color, icon_bg, icon_fg) = match loan.direction {
                    LoanDirection::Lent => (
                        t(locale, |m| m.loans.lent_out),
                        surface.emerald,
                        surface.emerald_tint,
                        surface.emerald,
                    ),
                    LoanDirection::Borrowed => (
                        t(locale, |m| m.loans.borrowed),
                        surface.coral,
                        surface.coral_tint,
                        surface.coral,
                    ),
                };

                let mut row = div()
                    .id(("home-loan-row", idx))
                    .w_full()
                    .px(px(14.0))
                    .py(px(11.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(row_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_loan_detail(loan_id, cx);
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0));

                if !is_last {
                    row = row.border_b_1().border_color(surface.divider);
                }

                list_col = list_col.child(
                    row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(render_icon_well(
                                AppIcon::Loans,
                                IconSize::Sm,
                                icon_bg,
                                icon_fg,
                                34.0,
                                10.0,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .truncate()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary)
                                            .child(loan.counterparty_name.clone()),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(dir_label),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(amt_color)
                            .child(amt_text),
                    ),
                );
            }
            list_col.into_any_element()
        };

        div()
            .id("home-loans-section")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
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
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(t(locale, |m| m.money_page.subtab_loans)),
                    )
                    .child(
                        Button::new("home-loans-view-all")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .icon_end(AppIcon::ArrowRight)
                            .label(t(locale, |m| m.dashboard.view_all))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_money_loans_tab(MoneyLoanFilter::All, cx);
                            })),
                    ),
            )
            .child(body)
    }

    /// Renders a compact preview of active Recurring schedules on Home.
    /// Clicking a rule opens `RecurringDetailView`; clicking `View all ->` opens the full Recurring page.
    pub fn render_recurring_preview_card(
        state: &AppState,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let surface = DashboardSurface::from_theme(theme);
        let hidden = state.hide_balances;

        let active_rules: Vec<_> = state
            .recurring_rules
            .iter()
            .filter(|r| r.is_active)
            .take(3)
            .collect();

        let body = if active_rules.is_empty() {
            div()
                .w_full()
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .py(px(18.0))
                .px(px(16.0))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.text_muted)
                        .child(t(locale, |m| m.money_page.recurring_empty)),
                )
                .child(
                    Button::new("home-recurring-empty-add")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(locale, |m| m.money_page.add_short_btn))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(ActiveModal::AddRecurring, window, cx);
                        })),
                )
                .into_any_element()
        } else {
            let total = active_rules.len();
            let mut list_col = div()
                .w_full()
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .overflow_hidden()
                .flex()
                .flex_col();

            for (idx, rule) in active_rules.into_iter().enumerate() {
                let rule_id = rule.id;
                let is_last = idx + 1 == total;
                let row_hover = surface.tile_hover_bg;
                let amt_text = if hidden {
                    MASKED_AMOUNT.to_string()
                } else {
                    format_display_money(
                        rule.amount,
                        &state.display_currency,
                        state.currency_rate_from_rwf,
                    )
                };
                let amt_color = if rule.tx_type == TransactionType::Income {
                    surface.emerald
                } else {
                    theme.text_primary
                };
                let due_str = rule.next_due_date.format("%b %d, %Y").to_string();

                let mut row = div()
                    .id(("home-recurring-row", idx))
                    .w_full()
                    .px(px(14.0))
                    .py(px(11.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(row_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.open_recurring_detail(rule_id, cx);
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0));

                if !is_last {
                    row = row.border_b_1().border_color(surface.divider);
                }

                list_col = list_col.child(
                    row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(render_icon_well(
                                AppIcon::SyncPending,
                                IconSize::Sm,
                                surface.tonal_bg,
                                theme.accent_primary,
                                34.0,
                                10.0,
                            ))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .truncate()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary)
                                            .child(rule.title.clone()),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(format!("{} · {}", rule.category, due_str)),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(amt_color)
                            .child(amt_text),
                    ),
                );
            }
            list_col.into_any_element()
        };

        div()
            .id("home-recurring-section")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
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
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(t(locale, |m| m.money_page.subtab_recurring)),
                    )
                    .child(
                        Button::new("home-recurring-view-all")
                            .variant(ButtonVariant::Ghost)
                            .size(ButtonSize::Xs)
                            .icon_end(AppIcon::ArrowRight)
                            .label(t(locale, |m| m.dashboard.view_all))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.set_money_tab(MoneyTab::Commit, cx);
                                this.set_commit_sub_tab(CommitSubTab::Recurring, cx);
                                this.select_screen(Screen::Transactions, cx);
                            })),
                    ),
            )
            .child(body)
    }
}
