//! Dedicated Loan & Debt Detail + Installment Payment History Page
//! (`Screen::Transactions` when `state.selected_loan_id` is `Some(loan_id)`).

use chrono::{DateTime, Utc};
use gpui_kit::{
    ColorSpace, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, svg,
};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use umuryango_core_domain::models::{Loan, LoanDirection, LoanStatus};
use umuryango_i18n::{Locale, t, t_dyn};
use uuid::Uuid;

use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{
    Avatar, AvatarSize, Button, ButtonSize, ButtonVariant, Empty, EmptyDescription, EmptyHeader,
    EmptyMedia, PresetRadius, ProgressIndicator, ProgressTrack, ScrollArea, ScrollbarMode,
};
use crate::components::dashboard::DashboardSurface;
use crate::components::dashboard::surface::render_rwf_inline;
use crate::components::icon::{AppIcon, IconSize};
use crate::hooks::use_mobile::is_mobile;
use crate::screens::dashboard::formatters::format_short_month_day;
use crate::state::{ActiveModal, AppState};
use crate::theme::SemanticTheme;

pub struct LoanDetailView;

#[derive(Clone)]
struct LoanInstallmentEntry {
    amount: Decimal,
    paid_at: DateTime<Utc>,
    actor_name: String,
    wallet_name: Option<String>,
    notes: Option<String>,
}

impl LoanDetailView {
    pub fn render(
        id: &'static str,
        state: &AppState,
        loan_id: Uuid,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let mobile = is_mobile(window);
        let pad = if mobile { 14.0 } else { 24.0 };
        let gap = if mobile { 12.0 } else { 16.0 };
        let loc = state.locale;

        let Some(loan) = state.loans.iter().find(|l| l.id == loan_id) else {
            return render_not_found(id, state, mobile, pad, loc, theme, cx).into_any_element();
        };

        let installments = collect_installments(state, loan);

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
                        Button::new("loan-detail-back-btn")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::ArrowLeft)
                            .label(t(loc, |m| m.money_page.loan_back_to_list))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_loan_detail(cx);
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_muted)
                            .child(t(loc, |m| m.money_page.loan_detail_title)),
                    ),
            );
        }

        content = content
            .child(render_hero_card(loan, state, mobile, loc, theme, cx))
            .child(render_kpi_grid(loan, state, mobile, loc, theme))
            .child(render_history_card(
                loan,
                &installments,
                state,
                mobile,
                loc,
                theme,
                cx,
            ));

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
                ScrollArea::new("loan-detail-scroll-area")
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

fn collect_installments(state: &AppState, loan: &Loan) -> Vec<LoanInstallmentEntry> {
    let mut out: Vec<LoanInstallmentEntry> = state
        .loan_payments
        .iter()
        .filter(|p| p.loan_id == loan.id)
        .map(|p| LoanInstallmentEntry {
            amount: p.amount,
            paid_at: p.paid_at,
            actor_name: if p.actor_name.trim().is_empty() {
                t(state.locale, |m| m.wallets.unassigned_custodian)
            } else {
                p.actor_name.clone()
            },
            wallet_name: None,
            notes: None,
        })
        .collect();

    let cp_lower = loan.counterparty_name.trim().to_lowercase();
    let cp_tokens: Vec<&str> = cp_lower
        .split_whitespace()
        .filter(|w| w.len() >= 4)
        .collect();
    if !cp_lower.is_empty() {
        for tx in &state.transactions {
            let desc_lower = tx.description.as_deref().unwrap_or("").to_lowercase();
            let paid_to_lower = tx.paid_to.as_deref().unwrap_or("").to_lowercase();
            let cat_lower = tx.category.to_lowercase();
            let text_match = desc_lower.contains(&cp_lower)
                || paid_to_lower.contains(&cp_lower)
                || (!cp_tokens.is_empty()
                    && cp_tokens
                        .iter()
                        .filter(|tok| desc_lower.contains(**tok) || paid_to_lower.contains(**tok))
                        .count()
                        >= 2.min(cp_tokens.len()));
            let loan_cat = cat_lower.contains("loan")
                || cat_lower.contains("debt")
                || cat_lower.contains("repay")
                || cat_lower.contains("inguzanyo")
                || cat_lower.contains("ideni");
            if text_match
                && (loan_cat
                    || tx.tx_type != umuryango_core_domain::models::TransactionType::Handover)
            {
                let actor = state
                    .actor_name(tx.authorized_by)
                    .unwrap_or_else(|| t(state.locale, |m| m.wallets.unassigned_custodian));
                let wallet = state.wallet_name(tx.source_wallet_id);
                out.push(LoanInstallmentEntry {
                    amount: tx.amount,
                    paid_at: tx.tx_date,
                    actor_name: actor,
                    wallet_name: (wallet != "\u{2014}").then_some(wallet),
                    notes: tx.description.clone(),
                });
            }
        }
    }

    out.sort_by_key(|e| std::cmp::Reverse(e.paid_at));
    out
}

fn render_hero_card(
    loan: &Loan,
    state: &AppState,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let remaining = loan.balance_remaining.max(Decimal::ZERO);
    let principal = loan.principal_amount.max(Decimal::ZERO);
    let paid = (principal - remaining).max(Decimal::ZERO);
    let pct = if principal > Decimal::ZERO {
        ((paid * Decimal::from(100)) / principal)
            .round()
            .to_i32()
            .unwrap_or(0)
            .clamp(0, 100)
    } else if loan.status == LoanStatus::Repaid {
        100
    } else {
        0
    };

    let (dir_label, accent) = match loan.direction {
        LoanDirection::Lent => (t(loc, |m| m.loans.lent_out), surface.emerald),
        LoanDirection::Borrowed => (t(loc, |m| m.loans.borrowed), surface.coral),
    };
    let is_repaid = loan.status == LoanStatus::Repaid || remaining <= Decimal::ZERO;
    let status_label = if is_repaid {
        t(loc, |m| m.loans.status_repaid)
    } else {
        loan.due_date
            .map(|d| format_short_month_day(loc, d))
            .unwrap_or_else(|| t(loc, |m| m.dashboard.no_due_date))
    };
    let scope_label = if loan.scope.is_family() {
        t(loc, |m| m.nav.group_family)
    } else {
        t(loc, |m| m.dashboard.personal_nav_title)
    };

    let remaining_text = format_display_money(
        remaining,
        &state.display_currency,
        state.currency_rate_from_rwf,
    );
    let remaining_color = if is_repaid {
        surface.emerald
    } else {
        surface.coral
    };

    let loan_id = loan.id;
    let counterparty = loan.counterparty_name.clone();

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(if mobile { 14.0 } else { 16.0 }))
        // 1. Calm Centered Remaining Hero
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
                    &remaining_text,
                    if mobile { 32.0 } else { 36.0 },
                    FontWeight::BOLD,
                    remaining_color,
                    theme.text_muted,
                ))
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
                                .path(AppIcon::Loans.asset_path())
                                .size(px(IconSize::Xs.px()))
                                .text_color(accent),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_secondary)
                                .child(format!("{dir_label} · {scope_label} · {status_label}")),
                        ),
                )
                .children((!is_repaid).then(|| {
                    div()
                        .w_full()
                        .pt(px(4.0))
                        .grid()
                        .grid_cols(2)
                        .gap(px(10.0))
                        .child(
                            Button::new("loan-detail-repay-btn")
                                .w_full()
                                .icon_start(AppIcon::Add)
                                .label(t(loc, |m| m.money_page.payment_btn))
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_modal(
                                        ActiveModal::RepayLoan {
                                            loan_id,
                                            counterparty: counterparty.clone(),
                                            remaining,
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new("loan-detail-schedule-monthly-btn")
                                .variant(ButtonVariant::Outline)
                                .w_full()
                                .icon_start(AppIcon::SyncPending)
                                .label(t_dyn(loc, "money_page.schedule_monthly"))
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_schedule_loan_recurring_modal(loan_id, window, cx);
                                })),
                        )
                })),
        )
        // 2. Progress & Notes Card
        .child(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .children(
                    loan.notes
                        .as_deref()
                        .filter(|n| !n.trim().is_empty())
                        .map(|n| {
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(n.to_string())
                        }),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div().flex_1().min_w_0().child(
                                ProgressTrack::new()
                                    .h(px(6.0))
                                    .rounded(PresetRadius::FULL)
                                    .bg(theme.bg_elevated)
                                    .theme(theme)
                                    .child(
                                        ProgressIndicator::new(pct as f32)
                                            .color(accent)
                                            .rounded(PresetRadius::FULL)
                                            .theme(theme),
                                    ),
                            ),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(format!("{pct}%")),
                        ),
                ),
        )
}

fn render_kpi_grid(
    loan: &Loan,
    state: &AppState,
    _mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let remaining = loan.balance_remaining.max(Decimal::ZERO);
    let principal = loan.principal_amount.max(Decimal::ZERO);
    let paid = (principal - remaining).max(Decimal::ZERO);
    let code = &state.display_currency;
    let rate = state.currency_rate_from_rwf;

    let principal_str = format_display_money(principal, code, rate);
    let paid_str = format_display_money(paid, code, rate);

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
                        .child(t(loc, |m| m.money_page.loan_principal)),
                )
                .child(render_rwf_inline(
                    &principal_str,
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
                        .child(t(loc, |m| m.money_page.loan_paid_so_far)),
                )
                .child(render_rwf_inline(
                    &paid_str,
                    18.0,
                    FontWeight::BOLD,
                    surface.emerald,
                    theme.text_muted,
                )),
        )
}

fn render_history_card(
    loan: &Loan,
    installments: &[LoanInstallmentEntry],
    state: &AppState,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let pad = if mobile { 16.0 } else { 20.0 };
    let code = &state.display_currency;
    let rate = state.currency_rate_from_rwf;
    let remaining = loan.balance_remaining.max(Decimal::ZERO);
    let paid_total = (loan.principal_amount - remaining).max(Decimal::ZERO);
    let loan_id = loan.id;
    let counterparty = loan.counterparty_name.clone();

    let display_count = if installments.is_empty() && paid_total > Decimal::ZERO {
        1
    } else {
        installments.len()
    };

    let mut card = div()
        .w_full()
        .p(px(pad))
        .rounded(theme.radius_2xl())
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
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(t(loc, |m| m.money_page.loan_payment_history)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(display_count.to_string()),
                ),
        );

    if installments.is_empty() {
        if paid_total > Decimal::ZERO {
            let actor_fallback = state
                .notifications
                .iter()
                .find_map(|n| match &n.event {
                    umuryango_core_domain::RealtimeEvent::FamilyActivity {
                        activity_kind,
                        actor_name,
                        target_name,
                        ..
                    } if activity_kind == "loan_repaid"
                        && target_name.eq_ignore_ascii_case(&loan.counterparty_name) =>
                    {
                        Some(actor_name.clone())
                    }
                    _ => None,
                })
                .or_else(|| (!state.user_name.trim().is_empty()).then(|| state.user_name.clone()))
                .unwrap_or_else(|| t(loc, |m| m.wallets.unassigned_custodian));

            let fallback_item = LoanInstallmentEntry {
                amount: paid_total,
                paid_at: loan.updated_at,
                actor_name: actor_fallback,
                wallet_name: None,
                notes: loan
                    .notes
                    .as_deref()
                    .filter(|n| !n.trim().is_empty())
                    .map(str::to_string),
            };
            card = card.child(render_payment_row(
                0,
                loan,
                &fallback_item,
                false,
                state,
                code,
                rate,
                &surface,
                theme,
                cx,
            ));
        } else {
            card = card.child(
                Empty::new()
                    .py(px(20.0))
                    .theme(theme)
                    .child(
                        EmptyHeader::new()
                            .child(EmptyMedia::new().icon(AppIcon::Loans).theme(theme))
                            .child(EmptyDescription::new(t(
                                loc,
                                |m| m.money_page.loan_payment_history_empty,
                            ))),
                    )
                    .children((remaining > Decimal::ZERO).then(|| {
                        Button::new("loan-detail-empty-repay-btn")
                            .outline()
                            .size(ButtonSize::Xs)
                            .icon_start(AppIcon::Add)
                            .label(t(loc, |m| m.money_page.payment_btn))
                            .theme(theme)
                            .on_click(cx.listener(move |this, _, window, cx| {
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
                    })),
            );
        }
    } else {
        let total = installments.len();
        card = card.child(div().w_full().flex().flex_col().children(
            installments.iter().enumerate().map(|(idx, item)| {
                render_payment_row(
                    idx,
                    loan,
                    item,
                    idx + 1 < total,
                    state,
                    code,
                    rate,
                    &surface,
                    theme,
                    cx,
                )
            }),
        ));
    }

    card
}

#[allow(clippy::too_many_arguments)]
fn render_payment_row(
    idx: usize,
    loan: &Loan,
    item: &LoanInstallmentEntry,
    has_bottom_divider: bool,
    state: &AppState,
    code: &str,
    rate: Decimal,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let time_meta = item.paid_at.format("%b %d · %H:%M").to_string();
    let avatar_url = state.resolve_actor_avatar(&item.actor_name);
    let hover_bg = surface.tonal_hover_bg;

    let loan_id = loan.id;
    let amount = item.amount;
    let paid_at = item.paid_at;
    let actor_name = item.actor_name.clone();
    let wallet_name = item.wallet_name.clone();
    let notes = item.notes.clone();

    let mut row = div()
        .id(format!("loan-payment-row-{loan_id}-{idx}"))
        .w_full()
        .px(px(8.0))
        .py(px(10.0))
        .rounded(theme.radius_md())
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_click(cx.listener(move |this, _, window, cx| {
            this.open_modal(
                ActiveModal::ViewLoanPayment {
                    loan_id,
                    amount,
                    paid_at,
                    actor_name: actor_name.clone(),
                    wallet_name: wallet_name.clone(),
                    notes: notes.clone(),
                },
                window,
                cx,
            );
        }))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(div().flex_shrink_0().child(Avatar::from_profile(
            &item.actor_name,
            avatar_url,
            AvatarSize::Sm,
            theme,
        )))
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
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(item.actor_name.clone()),
                )
                .child(
                    div()
                        .w_full()
                        .truncate()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .child(time_meta),
                ),
        )
        .child(
            div()
                .flex_shrink_0()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(surface.emerald)
                .child(format_display_money(item.amount, code, rate)),
        );

    if has_bottom_divider {
        row = row.border_b_1().border_color(surface.divider);
    }
    row
}

fn render_not_found(
    id: &'static str,
    state: &AppState,
    _mobile: bool,
    pad: f32,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .h_full()
        .p(px(pad))
        .bg(theme.bg_canvas)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .child(
            div()
                .text_sm()
                .text_color(theme.text_muted)
                .child(t(loc, |m| m.common.no_results)),
        )
        .child(
            Button::new("loan-not-found-back")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .icon_start(AppIcon::ArrowLeft)
                .label(t(loc, |m| m.money_page.loan_back_to_list))
                .theme(theme)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_loan_detail(cx);
                })),
        )
        .pb(px(24.0) + state.safe_area.total_bottom_px())
}
