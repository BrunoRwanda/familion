use gpui_kit::{Context, ElementId, FontWeight, IntoElement, ParentElement, Styled, div, px};
use rust_decimal::Decimal;
use umuryango_core_domain::models::{Loan, LoanDirection};
use umuryango_i18n::{Locale, Translator, terms};

use crate::RootView;
use crate::common::{
    Badge, Button, ButtonSize, Empty, EmptyDescription, EmptyHeader, EmptyMedia, Item, ItemActions,
    ItemContent, ItemMedia, ItemSize, ScrollArea, ScrollbarMode,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::{ActiveModal, AppState};
use crate::theme::SemanticTheme;

pub struct LoansScreen;

impl LoansScreen {
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let title = Translator::t_dyn(state.locale, terms::LOANS_SUMMARY, None);

        let lent_loans: Vec<&Loan> = state
            .loans
            .iter()
            .filter(|l| l.direction == LoanDirection::Lent)
            .collect();

        let borrowed_loans: Vec<&Loan> = state
            .loans
            .iter()
            .filter(|l| l.direction == LoanDirection::Borrowed)
            .collect();

        let pad_bottom = px(24.0) + state.safe_area.total_bottom_px();
        let pad_left = px(24.0) + state.safe_area.left_px();
        let pad_right = px(24.0) + state.safe_area.right_px();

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
                    .pt(px(24.0))
                    .pb(pad_bottom)
                    .pl(pad_left)
                    .pr(pad_right);
            })
            // Header
            .child(
                div()
                    .flex()
                    .flex_row()
                    .justify_between()
                    .items_center()
                    .mb(px(20.0))
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(title),
                    )
                    .child(
                        Button::new("loans-add-btn")
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::Add)
                            .label(umuryango_i18n::t(state.locale, |m| m.loans.record_loan_btn))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_modal(ActiveModal::AddLoan, window, cx);
                            })),
                    ),
            )
            // Section 1: Lent Out
            .child(
                div()
                    .mb(px(24.0))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .mb(px(12.0))
                            .child(umuryango_i18n::t(state.locale, |m| m.loans.lent_out_title)),
                    )
                    .child(div().flex().flex_col().gap(px(10.0)).children(
                        if lent_loans.is_empty() {
                            vec![
                                Empty::new()
                                    .bordered(true)
                                    .p(px(24.0))
                                    .bg(theme.bg_surface)
                                    .theme(theme)
                                    .child(
                                        EmptyHeader::new()
                                            .child(
                                                EmptyMedia::from_icon(AppIcon::Loans).theme(theme),
                                            )
                                            .child(
                                                EmptyDescription::new(umuryango_i18n::t(
                                                    state.locale,
                                                    |m| m.loans.no_lent_out,
                                                ))
                                                .theme(theme),
                                            ),
                                    )
                                    .into_any_element(),
                            ]
                        } else {
                            lent_loans
                                .into_iter()
                                .map(|l| {
                                    Self::render_loan_row(l, true, state.locale, theme, cx)
                                        .into_any_element()
                                })
                                .collect()
                        },
                    )),
            )
            // Section 2: Borrowed
            .child(
                div()
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .mb(px(12.0))
                            .child(umuryango_i18n::t(state.locale, |m| m.loans.borrowed_title)),
                    )
                    .child(div().flex().flex_col().gap(px(10.0)).children(
                        if borrowed_loans.is_empty() {
                            vec![
                                Empty::new()
                                    .bordered(true)
                                    .p(px(24.0))
                                    .bg(theme.bg_surface)
                                    .theme(theme)
                                    .child(
                                        EmptyHeader::new()
                                            .child(
                                                EmptyMedia::from_icon(AppIcon::Loans).theme(theme),
                                            )
                                            .child(
                                                EmptyDescription::new(umuryango_i18n::t(
                                                    state.locale,
                                                    |m| m.loans.no_borrowed,
                                                ))
                                                .theme(theme),
                                            ),
                                    )
                                    .into_any_element(),
                            ]
                        } else {
                            borrowed_loans
                                .into_iter()
                                .map(|l| {
                                    Self::render_loan_row(l, false, state.locale, theme, cx)
                                        .into_any_element()
                                })
                                .collect()
                        },
                    )),
            )
    }

    fn render_loan_row(
        loan: &Loan,
        is_lent: bool,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let color = if is_lent {
            theme.income_color
        } else {
            theme.expense_color
        };
        let tone = if is_lent {
            IconTone::Income
        } else {
            IconTone::Expense
        };
        let is_repaid = loan.balance_remaining <= Decimal::ZERO;
        let loan_id = loan.id;
        let counterparty = loan.counterparty_name.clone();
        let remaining = loan.balance_remaining;

        Item::new()
            .id(format!("loans-screen-row-{loan_id}"))
            .outline()
            .size(ItemSize::Sm)
            .bg(theme.bg_surface)
            .justify_between()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_loan_detail(loan_id, cx);
            }))
            .theme(theme)
            .child(ItemMedia::new().theme(theme).child(app_icon(
                AppIcon::Loans,
                IconSize::Sm,
                tone,
                theme,
            )))
            .child(
                ItemContent::new()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(loan.counterparty_name.clone()),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(loan.notes.clone().unwrap_or_default()),
                    ),
            )
            .child(
                ItemActions::new()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .items_end()
                            .child(
                                div()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(color)
                                    .child(format!("{} RWF", loan.balance_remaining)),
                            )
                            .child(div().text_xs().text_color(theme.text_muted).child(format!(
                                "{}: {} RWF",
                                umuryango_i18n::t(locale, |m| m.loans.principal),
                                loan.principal_amount
                            ))),
                    )
                    .child(if is_repaid {
                        Badge::new(umuryango_i18n::t(locale, |m| m.loans.status_repaid))
                            .outline()
                            .px(px(10.0))
                            .py(px(4.0))
                            .bg(theme.income_color.opacity(0.15))
                            .text_color(theme.income_color)
                            .theme(theme)
                            .into_any_element()
                    } else {
                        Button::new(format!("loan-repay-btn-{}", loan_id))
                            .outline()
                            .size(ButtonSize::Xs)
                            .label(umuryango_i18n::t(locale, |m| m.loans.repay_btn))
                            .theme(theme)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                cx.stop_propagation();
                                this.open_modal(
                                    ActiveModal::RepayLoan {
                                        loan_id,
                                        counterparty: counterparty.clone(),
                                        remaining,
                                    },
                                    window,
                                    cx,
                                );
                            }))
                            .into_any_element()
                    }),
            )
    }
}
