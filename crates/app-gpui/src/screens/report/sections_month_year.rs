//! Month (default) and Year tab views for the 5-tab Financial Report screen.

use gpui_kit::prelude::*;
use gpui_kit::{Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use rust_decimal::Decimal;
use umuryango_core_domain::models::{CategoryKind, LoanDirection, LoanStatus};
use umuryango_i18n::t;

use crate::RootView;
use crate::common::{
    Badge, BadgeVariant, Card, CardContent, CardHeader, CardSize, CardTitle, Progress, Table,
    TableBody, TableCell, TableHead, TableHeader, TableRow,
};
use crate::screens::dashboard::formatters::format_rwf;
use crate::theme::SemanticTheme;

use super::charts::{render_cashflow_bars_card, render_category_breakdown_card};
use super::sections_shared::{
    kpi_box, render_commitments_pair, render_core_kpis_grid, render_events_and_tasks_list,
    render_handover_audit_box, render_velocity_strip, render_wallets_custody_card,
};
use super::types::ReportSnapshot;

pub fn render_month_tab(
    snap: &ReportSnapshot,
    kind: CategoryKind,
    is_mobile: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = snap.locale;
    let slices = match kind {
        CategoryKind::Expense => &snap.month.expense_categories,
        CategoryKind::Income => &snap.month.income_categories,
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(render_core_kpis_grid(snap, is_mobile, theme))
        .child(render_velocity_strip(snap, is_mobile, theme))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(if is_mobile { 12.0 } else { 16.0 }))
                .child(
                    div()
                        .flex_1()
                        .min_w(px(300.0))
                        .child(render_cashflow_bars_card(
                            "report-month-cashflow",
                            t(loc, |m| m.report.week_1_4_cashflow_title),
                            snap.window.range_label.clone(),
                            &snap.month.y_ticks,
                            &snap.month.week_bars,
                            loc,
                            is_mobile,
                            theme,
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w(px(300.0))
                        .child(render_category_breakdown_card(
                            "report-month-cats",
                            t(loc, |m| m.report.category_breakdown_title),
                            kind,
                            slices,
                            true,
                            loc,
                            is_mobile,
                            theme,
                            cx,
                        )),
                ),
        )
        .child(render_wallets_custody_card(snap, is_mobile, theme))
        .when(
            snap.is_family || snap.metrics.handover_audit_total > Decimal::ZERO,
            |d| {
                d.child(render_handover_audit_box(
                    snap,
                    &snap.month.handovers,
                    theme,
                ))
            },
        )
        .child(render_commitments_pair(
            &snap.month.recurring_bills,
            &snap.month.loans,
            loc,
            is_mobile,
            theme,
        ))
        .child(
            Card::new()
                .size(CardSize::Sm)
                .w_full()
                .border_1()
                .border_color(theme.border_subtle)
                .theme(theme)
                .child(
                    CardHeader::new().size(CardSize::Sm).theme(theme).child(
                        CardTitle::new(t(loc, |m| m.report.projects_events_tasks_wrapup))
                            .text_sm()
                            .theme(theme),
                    ),
                )
                .child(
                    CardContent::new()
                        .size(CardSize::Sm)
                        .gap(px(14.0))
                        .child(if snap.month.projects.is_empty() {
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(t(loc, |m| m.report.no_projects_recorded))
                                .into_any_element()
                        } else {
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .children(snap.month.projects.iter().take(5).map(|p| {
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(4.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .justify_between()
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .font_weight(FontWeight::MEDIUM)
                                                        .text_color(theme.text_primary)
                                                        .child(p.name.clone()),
                                                )
                                                .child(
                                                    div()
                                                        .text_xs()
                                                        .text_color(theme.text_muted)
                                                        .child(format!(
                                                            "{} / {} ({}%)",
                                                            format_rwf(p.allocated_amount),
                                                            format_rwf(p.target_amount),
                                                            p.pct
                                                        )),
                                                ),
                                        )
                                        .child(
                                            Progress::new(p.pct.clamp(0, 100) as f32)
                                                .indicator_color(theme.income_color)
                                                .theme(theme),
                                        )
                                }))
                                .into_any_element()
                        })
                        .child(render_events_and_tasks_list(
                            &snap.month.events,
                            &snap.month.tasks,
                            loc,
                            theme,
                        )),
                ),
        )
}

pub fn render_year_tab(
    snap: &ReportSnapshot,
    kind: CategoryKind,
    is_mobile: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = snap.locale;
    let slices = match kind {
        CategoryKind::Expense => &snap.year.expense_categories,
        CategoryKind::Income => &snap.year.income_categories,
    };
    let growth_col = if snap.year.year_growth.is_sign_negative() {
        theme.expense_color
    } else {
        theme.income_color
    };

    let peak_income_text = snap
        .year
        .peak_income_month
        .as_ref()
        .map(|(m, amt)| format!("{m} · {}", format_rwf(*amt)))
        .unwrap_or_else(|| "\u{2014}".to_string());
    let peak_spend_text = snap
        .year
        .peak_spend_month
        .as_ref()
        .map(|(m, amt)| format!("{m} · {}", format_rwf(*amt)))
        .unwrap_or_else(|| "\u{2014}".to_string());
    let low_spend_text = snap
        .year
        .low_spend_month
        .as_ref()
        .map(|(m, amt)| format!("{m} · {}", format_rwf(*amt)))
        .unwrap_or_else(|| "\u{2014}".to_string());

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(16.0))
        .child(
            Card::new()
                .size(CardSize::Sm)
                .w_full()
                .border_1()
                .border_color(theme.border_subtle)
                .theme(theme)
                .child(
                    CardHeader::new().size(CardSize::Sm).theme(theme).child(
                        CardTitle::new(t(loc, |m| m.report.annual_exec_summary))
                            .text_sm()
                            .theme(theme),
                    ),
                )
                .child(
                    CardContent::new().size(CardSize::Sm).child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .flex_wrap()
                            .gap(px(if is_mobile { 10.0 } else { 14.0 }))
                            .child(kpi_box(
                                t(loc, |m| m.report.yearly_income),
                                format_rwf(snap.metrics.external_income),
                                format!(
                                    "{}: {}",
                                    t(loc, |m| m.report.monthly_avg_income),
                                    format_rwf(snap.year.monthly_avg_income)
                                ),
                                theme.income_color,
                                theme,
                            ))
                            .child(kpi_box(
                                t(loc, |m| m.report.yearly_expenses),
                                format_rwf(snap.metrics.expenses),
                                format!(
                                    "{}: {}",
                                    t(loc, |m| m.report.monthly_avg_expense),
                                    format_rwf(snap.year.monthly_avg_expense)
                                ),
                                theme.expense_color,
                                theme,
                            ))
                            .child(kpi_box(
                                t(loc, |m| m.report.yearly_net_saved),
                                format_rwf(snap.metrics.net_cash_flow),
                                format!(
                                    "{}: {:.1}%",
                                    t(loc, |m| m.report.savings_rate),
                                    snap.metrics.savings_rate_pct
                                ),
                                if snap.metrics.net_cash_flow.is_sign_negative() {
                                    theme.expense_color
                                } else {
                                    theme.income_color
                                },
                                theme,
                            ))
                            .child(kpi_box(
                                t(loc, |m| m.report.year_growth),
                                format_rwf(snap.year.year_growth),
                                format!(
                                    "{} -> {}",
                                    format_rwf(snap.year.year_start_balance),
                                    format_rwf(snap.year.year_end_balance)
                                ),
                                growth_col,
                                theme,
                            )),
                    ),
                ),
        )
        .child(render_velocity_strip(snap, is_mobile, theme))
        .child(render_cashflow_bars_card(
            "report-year-cashflow",
            t(loc, |m| m.report.twelve_month_trend_title),
            snap.window.range_label.clone(),
            &snap.year.y_ticks,
            &snap.year.month_bars,
            loc,
            is_mobile,
            theme,
        ))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(if is_mobile { 10.0 } else { 14.0 }))
                .child(kpi_box(
                    format!(
                        "{} ({})",
                        t(loc, |m| m.report.peak_month_label),
                        t(loc, |m| m.report.toggle_income)
                    ),
                    peak_income_text,
                    snap.window.title.clone(),
                    theme.income_color,
                    theme,
                ))
                .child(kpi_box(
                    format!(
                        "{} ({})",
                        t(loc, |m| m.report.peak_month_label),
                        t(loc, |m| m.report.toggle_expenses)
                    ),
                    peak_spend_text,
                    snap.window.title.clone(),
                    theme.expense_color,
                    theme,
                ))
                .child(kpi_box(
                    format!(
                        "{} ({})",
                        t(loc, |m| m.report.low_month_label),
                        t(loc, |m| m.report.toggle_expenses)
                    ),
                    low_spend_text,
                    snap.window.title.clone(),
                    theme.text_primary,
                    theme,
                )),
        )
        .child(render_category_breakdown_card(
            "report-year-cats",
            t(loc, |m| m.report.annual_category_totals),
            kind,
            slices,
            true,
            loc,
            is_mobile,
            theme,
            cx,
        ))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .gap(px(if is_mobile { 12.0 } else { 16.0 }))
                .child(
                    Card::new()
                        .size(CardSize::Sm)
                        .flex_1()
                        .min_w(px(280.0))
                        .border_1()
                        .border_color(theme.border_subtle)
                        .theme(theme)
                        .child(
                            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                                CardTitle::new(t(loc, |m| m.report.completed_active_projects))
                                    .text_sm()
                                    .theme(theme),
                            ),
                        )
                        .child(CardContent::new().size(CardSize::Sm).child(
                            if snap.year.completed_projects.is_empty()
                                && snap.year.active_projects.is_empty()
                            {
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(t(loc, |m| m.report.no_projects_recorded))
                                    .into_any_element()
                            } else {
                                let all_proj = snap
                                    .year
                                    .completed_projects
                                    .iter()
                                    .chain(snap.year.active_projects.iter());
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(10.0))
                                    .children(all_proj.take(6).map(|p| {
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(FontWeight::MEDIUM)
                                                            .text_color(theme.text_primary)
                                                            .child(p.name.clone()),
                                                    )
                                                    .child(
                                                        Badge::new(if p.is_completed {
                                                            t(loc, |m| m.report.status_completed)
                                                        } else {
                                                            t(loc, |m| m.report.status_active)
                                                        })
                                                        .variant(BadgeVariant::Outline)
                                                        .theme(theme),
                                                    ),
                                            )
                                            .child(
                                                Progress::new(p.pct.clamp(0, 100) as f32)
                                                    .indicator_color(theme.income_color)
                                                    .theme(theme),
                                            )
                                    }))
                                    .into_any_element()
                            },
                        )),
                )
                .child(
                    Card::new()
                        .size(CardSize::Sm)
                        .flex_1()
                        .min_w(px(280.0))
                        .border_1()
                        .border_color(theme.border_subtle)
                        .theme(theme)
                        .child(
                            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                                CardTitle::new(t(loc, |m| m.report.annual_debt_progress))
                                    .text_sm()
                                    .theme(theme),
                            ),
                        )
                        .child(CardContent::new().size(CardSize::Sm).child(
                            if snap.year.loans.is_empty() {
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(t(loc, |m| m.report.no_loans_recorded))
                                    .into_any_element()
                            } else {
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(10.0))
                                    .children(snap.year.loans.iter().take(6).map(|l| {
                                        let dir = match l.direction {
                                            LoanDirection::Lent => {
                                                t(loc, |m| m.report.direction_lent)
                                            }
                                            LoanDirection::Borrowed => {
                                                t(loc, |m| m.report.direction_borrowed)
                                            }
                                        };
                                        let st = match l.status {
                                            LoanStatus::Repaid => {
                                                t(loc, |m| m.report.status_repaid)
                                            }
                                            LoanStatus::Defaulted => {
                                                t(loc, |m| m.report.status_defaulted)
                                            }
                                            LoanStatus::Active => {
                                                t(loc, |m| m.report.status_active)
                                            }
                                        };
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(4.0))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_row()
                                                    .justify_between()
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(theme.text_primary)
                                                            .child(format!(
                                                                "{} ({dir} · {st})",
                                                                l.counterparty
                                                            )),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(theme.text_muted)
                                                            .child(format!(
                                                                "{} ({}%)",
                                                                format_rwf(l.remaining),
                                                                l.repaid_pct
                                                            )),
                                                    ),
                                            )
                                            .child(
                                                Progress::new(l.repaid_pct.clamp(0, 100) as f32)
                                                    .indicator_color(theme.primary)
                                                    .theme(theme),
                                            )
                                    }))
                                    .into_any_element()
                            },
                        )),
                ),
        )
        .when(
            snap.is_family && !snap.year.member_contributions.is_empty(),
            |d| {
                d.child(
                    Card::new()
                        .size(CardSize::Sm)
                        .w_full()
                        .border_1()
                        .border_color(theme.border_subtle)
                        .theme(theme)
                        .child(
                            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                                CardTitle::new(t(loc, |m| m.report.family_contributions_custody))
                                    .text_sm()
                                    .theme(theme),
                            ),
                        )
                        .child(
                            CardContent::new().size(CardSize::Sm).child(
                                Table::new("report-year-members-table")
                                    .theme(theme)
                                    .child(
                                        TableHeader::new().theme(theme).child(
                                            TableRow::new()
                                                .theme(theme)
                                                .child(
                                                    TableHead::new()
                                                        .label(t(loc, |m| m.report.col_member))
                                                        .theme(theme),
                                                )
                                                .child(
                                                    TableHead::new()
                                                        .label(t(loc, |m| m.report.col_role))
                                                        .theme(theme),
                                                )
                                                .child(
                                                    TableHead::new()
                                                        .label(t(loc, |m| m.report.col_contributed))
                                                        .align_right()
                                                        .theme(theme),
                                                )
                                                .child(
                                                    TableHead::new()
                                                        .label(t(loc, |m| m.report.col_spent))
                                                        .align_right()
                                                        .theme(theme),
                                                )
                                                .child(
                                                    TableHead::new()
                                                        .label(t(loc, |m| m.report.col_held))
                                                        .align_right()
                                                        .theme(theme),
                                                ),
                                        ),
                                    )
                                    .child(TableBody::new().children(
                                        snap.year.member_contributions.iter().enumerate().map(
                                            |(i, m)| {
                                                TableRow::new()
                                                    .last(
                                                        i + 1
                                                            == snap.year.member_contributions.len(),
                                                    )
                                                    .theme(theme)
                                                    .child(
                                                        TableCell::new()
                                                            .text(m.member_name.clone())
                                                            .theme(theme),
                                                    )
                                                    .child(
                                                        TableCell::new()
                                                            .text(m.role_label.clone())
                                                            .theme(theme),
                                                    )
                                                    .child(
                                                        TableCell::new()
                                                            .text(format_rwf(m.contributed))
                                                            .align_right()
                                                            .theme(theme),
                                                    )
                                                    .child(
                                                        TableCell::new()
                                                            .text(format_rwf(m.spent))
                                                            .align_right()
                                                            .theme(theme),
                                                    )
                                                    .child(
                                                        TableCell::new()
                                                            .text(format_rwf(m.currently_held))
                                                            .align_right()
                                                            .theme(theme),
                                                    )
                                            },
                                        ),
                                    )),
                            ),
                        ),
                )
            },
        )
        .when(
            snap.is_family || snap.metrics.handover_audit_total > Decimal::ZERO,
            |d| {
                d.child(render_handover_audit_box(
                    snap,
                    &snap.period_handovers,
                    theme,
                ))
            },
        )
}
