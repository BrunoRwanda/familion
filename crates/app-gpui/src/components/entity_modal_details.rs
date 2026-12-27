//! Read-only detail bodies for transaction, loan payment, and project modals.

use gpui_kit::{IntoElement, ParentElement, Styled, div, px};
use umuryango_core_domain::models::{LoanDirection, TransactionType};
use umuryango_i18n::Locale;

use crate::common::currencies::format_display_signed_money;
use crate::common::{Badge, BadgeVariant};
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::components::icon::AppIcon;
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub(super) fn render_transaction_detail(
    tx_id: uuid::Uuid,
    state: &AppState,
    locale: Locale,
    theme: &SemanticTheme,
) -> gpui_kit::AnyElement {
    let surface = DashboardSurface::from_theme(theme);
    let Some(tx) = state.transactions.iter().find(|t| t.id == tx_id) else {
        return div()
            .py(px(12.0))
            .text_xs()
            .text_color(theme.text_muted)
            .child(umuryango_i18n::t(locale, "common.no_results"))
            .into_any_element();
    };

    let (type_label, type_color, type_bg, type_icon) = match tx.tx_type {
        TransactionType::Income => (
            umuryango_i18n::t(locale, "transactions.income"),
            surface.emerald,
            surface.emerald_tint,
            AppIcon::Income,
        ),
        TransactionType::Expense => (
            umuryango_i18n::t(locale, "transactions.expense"),
            surface.coral,
            surface.coral_tint,
            AppIcon::Expense,
        ),
        TransactionType::Handover => (
            umuryango_i18n::t(locale, "transactions.handover"),
            if surface.is_dark {
                theme.accent_secondary
            } else {
                theme.accent_primary
            },
            theme.accent_primary.opacity(0.12),
            AppIcon::Handover,
        ),
    };

    let amount_str = format_display_signed_money(
        tx.tx_type,
        tx.amount,
        &state.display_currency,
        state.currency_rate_from_rwf,
    );
    let category_str = if tx.category.trim().is_empty() {
        umuryango_i18n::t(locale, "transactions.general")
    } else {
        tx.category.clone()
    };
    let source_wallet = state.wallet_name(tx.source_wallet_id);
    let dest_wallet = tx.destination_wallet_id.map(|id| state.wallet_name(id));
    let actor = state
        .actor_name(tx.authorized_by)
        .unwrap_or_else(|| umuryango_i18n::t(locale, "wallets.unassigned_custodian"));
    let date_str = tx.tx_date.format("%Y-%m-%d · %H:%M").to_string();

    let detail_row = |label: String, value: String| {
        div()
            .w_full()
            .py(px(8.0))
            .border_b_1()
            .border_color(surface.divider)
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_right()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(value),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.tonal_bg)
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
                        .child(
                            Badge::new(type_label)
                                .variant(BadgeVariant::Outline)
                                .icon_start(type_icon)
                                .bg(type_bg)
                                .text_color(type_color)
                                .theme(theme),
                        )
                        .child(div().text_xs().text_color(theme.text_muted).child(date_str)),
                )
                .child(render_rwf_inline(
                    &amount_str,
                    22.0,
                    gpui_kit::FontWeight::BOLD,
                    type_color,
                    theme.text_muted,
                )),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(detail_row(
                    umuryango_i18n::t(locale, "transactions.category"),
                    category_str,
                ))
                .children(
                    tx.description
                        .as_deref()
                        .filter(|s| !s.trim().is_empty())
                        .map(|desc| {
                            detail_row(
                                umuryango_i18n::t(locale, "transactions.description"),
                                desc.to_string(),
                            )
                        }),
                )
                .child(detail_row(
                    umuryango_i18n::t(locale, "transactions.from_wallet"),
                    source_wallet,
                ))
                .children(dest_wallet.map(|to_w| {
                    detail_row(umuryango_i18n::t(locale, "transactions.to_wallet"), to_w)
                }))
                .children(
                    tx.paid_to
                        .as_deref()
                        .filter(|s| !s.trim().is_empty())
                        .map(|paid| {
                            detail_row(
                                umuryango_i18n::t(locale, "transactions.paid_to"),
                                paid.to_string(),
                            )
                        }),
                )
                .child(detail_row(
                    umuryango_i18n::t(locale, "transactions.authorized_by"),
                    actor,
                )),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
pub(super) fn render_loan_payment_detail(
    loan_id: uuid::Uuid,
    amount: rust_decimal::Decimal,
    paid_at: chrono::DateTime<chrono::Utc>,
    actor_name: &str,
    wallet_name: Option<&str>,
    notes: Option<&str>,
    state: &AppState,
    locale: Locale,
    theme: &SemanticTheme,
) -> gpui_kit::AnyElement {
    let surface = DashboardSurface::from_theme(theme);
    let loan = state.loans.iter().find(|l| l.id == loan_id);
    let counterparty = loan.map(|l| l.counterparty_name.as_str()).unwrap_or("—");
    let direction = loan.map(|l| l.direction).unwrap_or(LoanDirection::Lent);

    let (dir_label, accent, tint) = match direction {
        LoanDirection::Lent => (
            umuryango_i18n::t(locale, "loans.lent_out_title"),
            surface.emerald,
            surface.emerald_tint,
        ),
        LoanDirection::Borrowed => (
            umuryango_i18n::t(locale, "loans.borrowed_title"),
            surface.coral,
            surface.coral_tint,
        ),
    };

    let (paid_by, received_label, received_val) = match direction {
        LoanDirection::Lent => (
            counterparty.to_string(),
            umuryango_i18n::t(locale, "money_page.loan_received_by"),
            actor_name.to_string(),
        ),
        LoanDirection::Borrowed => (
            actor_name.to_string(),
            umuryango_i18n::t(locale, "money_page.loan_paid_to"),
            counterparty.to_string(),
        ),
    };

    let amount_str = crate::common::currencies::format_display_money(
        amount,
        &state.display_currency,
        state.currency_rate_from_rwf,
    );
    let date_str = paid_at.format("%Y-%m-%d · %H:%M").to_string();

    let detail_row = |label: String, value: String| {
        div()
            .w_full()
            .py(px(8.0))
            .border_b_1()
            .border_color(surface.divider)
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_right()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(value),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.tonal_bg)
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
                        .child(
                            Badge::new(dir_label)
                                .variant(BadgeVariant::Outline)
                                .icon_start(AppIcon::Loans)
                                .bg(tint)
                                .text_color(accent)
                                .theme(theme),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(date_str.clone()),
                        ),
                )
                .child(render_rwf_inline(
                    &amount_str,
                    22.0,
                    gpui_kit::FontWeight::BOLD,
                    surface.emerald,
                    theme.text_muted,
                )),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(detail_row(
                    umuryango_i18n::t(locale, "money_page.loan_paid_by"),
                    paid_by,
                ))
                .child(detail_row(received_label, received_val))
                .children(wallet_name.map(|w| {
                    detail_row(
                        umuryango_i18n::t(locale, "transactions.from_wallet"),
                        w.to_string(),
                    )
                }))
                .children(notes.filter(|n| !n.trim().is_empty()).map(|n| {
                    detail_row(
                        umuryango_i18n::t(locale, "transactions.description"),
                        n.to_string(),
                    )
                })),
        )
        .into_any_element()
}

pub(super) fn render_project_detail(
    project_id: uuid::Uuid,
    state: &AppState,
    locale: Locale,
    theme: &SemanticTheme,
) -> gpui_kit::AnyElement {
    let surface = DashboardSurface::from_theme(theme);
    let Some(project) = state.projects.iter().find(|p| p.id == project_id) else {
        return div()
            .py(px(12.0))
            .text_xs()
            .text_color(theme.text_muted)
            .child(umuryango_i18n::t(locale, "common.no_results"))
            .into_any_element();
    };

    let code = &state.display_currency;
    let rate = state.currency_rate_from_rwf;
    let pct = project.funding_pct().clamp(0, 100);
    let is_completed = project.is_completed
        || project.status == umuryango_core_domain::models::ProjectStatus::Completed;

    let allocated_str =
        crate::common::currencies::format_display_money(project.allocated_amount, code, rate);
    let target_str =
        crate::common::currencies::format_display_money(project.target_amount, code, rate);
    let remaining_str =
        crate::common::currencies::format_display_money(project.remaining_amount(), code, rate);
    let target_date_str = project
        .target_end_date
        .map(|d| d.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "—".to_string());
    let wallet_name = project
        .linked_wallet_id
        .map(|wid| state.wallet_name(wid))
        .filter(|w| w != "\u{2014}");
    let updated_str = project.updated_at.format("%b %d, %Y · %H:%M").to_string();

    let detail_row = |label: String, value: String| {
        div()
            .w_full()
            .py(px(8.0))
            .border_b_1()
            .border_color(surface.divider)
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_right()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(value),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.tonal_bg)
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
                        .child(
                            Badge::new(if is_completed {
                                umuryango_i18n::t(locale, "projects.status_completed")
                            } else {
                                umuryango_i18n::t(locale, "projects.tab_savings")
                            })
                            .variant(BadgeVariant::Outline)
                            .icon_start(AppIcon::FuturePlans)
                            .bg(if is_completed {
                                surface.emerald_tint
                            } else {
                                theme.accent_primary.opacity(0.12)
                            })
                            .text_color(if is_completed {
                                surface.emerald
                            } else {
                                theme.accent_primary
                            })
                            .theme(theme),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(surface.emerald)
                                .child(format!("{pct}%")),
                        ),
                )
                .child(render_rwf_inline(
                    &allocated_str,
                    22.0,
                    gpui_kit::FontWeight::BOLD,
                    theme.text_primary,
                    theme.text_muted,
                )),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(detail_row(
                    umuryango_i18n::t(locale, "projects.target_amount"),
                    target_str,
                ))
                .child(detail_row(
                    umuryango_i18n::t(locale, "projects.remaining_short"),
                    remaining_str,
                ))
                .child(detail_row(
                    umuryango_i18n::t(locale, "projects.target_date"),
                    target_date_str,
                ))
                .children(
                    wallet_name.map(|w| {
                        detail_row(umuryango_i18n::t(locale, "projects.linked_wallet"), w)
                    }),
                )
                .child(detail_row(
                    umuryango_i18n::t(locale, "money_page.loan_created_at"),
                    updated_str,
                ))
                .children(
                    project
                        .description
                        .as_deref()
                        .filter(|d| !d.trim().is_empty())
                        .map(|desc| {
                            detail_row(
                                umuryango_i18n::t(locale, "projects.project_description"),
                                desc.to_string(),
                            )
                        }),
                ),
        )
        .into_any_element()
}
