//! Pure financial aggregations and view-model builders for the Money page
//! (`Screen::Transactions`), supporting both Family and Personal scopes.

use chrono::{DateTime, Datelike, Duration, Utc};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use umuryango_core_domain::models::{
    FamilyRole, LoanDirection, LoanStatus, ProjectStatus, RecurringFrequency,
    RecurringPaymentTiming, Transaction, TransactionType,
};
use umuryango_i18n::{Locale, t, t_dyn};
use uuid::Uuid;

use super::recurring_metrics::{
    RecurringRuleStatus, format_recipient_summary, format_rule_status_label, rule_status,
};
use crate::actions_recurring::format_timing_text;
use crate::common::currencies::{
    format_display_compact, format_display_compact_short, format_display_money,
};
use crate::components::dashboard::{
    BalanceHeroData, CategorySpendingItem, GoalProgressItem, GoalTarget, RecentTxItem,
    WalletStripItem, WeeklyCashflowBar,
};
use crate::components::money::PeriodDropdown;
use crate::screens::dashboard::formatters::{
    DashboardPeriod, format_month_year_short, format_short_month_day, format_signed_amount_only,
};
use crate::screens::dashboard::metrics::DashboardSnapshot;
use crate::state::{
    AppState, CashflowAmountFilter, CashflowTimeFilter, MoneyCashflowFilter, MoneyLoanFilter,
    MoneyRecurringFilter,
};
use crate::theme::SemanticTheme;

#[derive(Debug, Clone)]
pub struct CashFlowRowItem {
    pub tx_id: Uuid,
    pub item: RecentTxItem,
    pub can_edit: bool,
    pub can_delete: bool,
}

#[derive(Debug, Clone)]
pub struct CommitLoanItem {
    pub loan_id: Uuid,
    pub counterparty: String,
    pub subtitle: String,
    pub amount_text: String,
    pub direction_label: String,
    pub progress_pct: i32,
    pub is_repaid: bool,
    pub can_repay: bool,
}

#[derive(Debug, Clone)]
pub struct HandoverItem {
    pub tx_id: Uuid,
    pub route_title: String,
    pub notes: Option<String>,
    pub wallet_time_subtitle: String,
    pub amount_text: String,
    pub can_delete: bool,
}

#[derive(Debug, Clone)]
pub struct RecurringItem {
    pub rule_id: Uuid,
    pub title: String,
    pub subtitle: String,
    pub amount_text: String,
    pub tx_type: TransactionType,
    pub is_active: bool,
    pub status: RecurringRuleStatus,
    pub status_badge: String,
    pub recipient_summary: Option<String>,
    pub payments_count: usize,
    pub last_timing: Option<RecurringPaymentTiming>,
    pub last_timing_badge: Option<String>,
}

#[derive(Debug, Clone)]
pub struct MoneyPageSnapshot {
    pub is_family: bool,
    pub active_period: DashboardPeriod,
    pub period_badge_text: String,
    pub balance_hero: BalanceHeroData,

    pub cashflow_month_name: String,
    pub cashflow_y_ticks: [String; 4],
    pub cashflow_bars: Vec<WeeklyCashflowBar>,

    pub flow_total_compact: String,
    pub flow_breakdown: Vec<CategorySpendingItem>,
    pub overview_recent_txs: Vec<RecentTxItem>,
    pub wallets: Vec<WalletStripItem>,
    pub overview_goals: Vec<GoalProgressItem>,
    pub savings_goals: Vec<GoalProgressItem>,

    pub cashflow_rows: Vec<CashFlowRowItem>,
    pub commit_loans: Vec<CommitLoanItem>,
    pub handovers_total_text: String,
    pub commit_handovers: Vec<HandoverItem>,
    pub recurring_items: Vec<RecurringItem>,
}

impl MoneyPageSnapshot {
    pub fn compute(state: &AppState, now: DateTime<Utc>) -> Self {
        let locale = state.locale;
        let theme = &state.theme;
        let dash = DashboardSnapshot::compute(state, now);
        let is_family = dash.is_family;
        let active_period = dash.active_period;
        let period_badge_text = PeriodDropdown::short_label(active_period, locale, now);

        let period_txs: Vec<&Transaction> = state
            .transactions
            .iter()
            .filter(|tx| active_period.matches(tx.tx_date, now))
            .collect();

        let period_handovers_total: Decimal = period_txs
            .iter()
            .filter(|tx| tx.tx_type == TransactionType::Handover && tx.amount > Decimal::ZERO)
            .map(|tx| tx.amount)
            .sum();

        let income_value_text = if dash.period_inflow > Decimal::ZERO {
            format!(
                "+ {}",
                format_display_compact(
                    dash.period_inflow,
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                )
            )
        } else {
            "0".to_string()
        };
        let expenses_value_text = if dash.period_expense > Decimal::ZERO {
            format!(
                "- {}",
                format_display_compact(
                    dash.period_expense,
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                )
            )
        } else {
            "0".to_string()
        };
        let savings_value_text = if dash.net_savings > Decimal::ZERO {
            format!(
                "+ {}",
                format_display_compact(
                    dash.net_savings,
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                )
            )
        } else if dash.net_savings < Decimal::ZERO {
            format!(
                "- {}",
                format_display_compact(
                    dash.net_savings.abs(),
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                )
            )
        } else {
            "0".to_string()
        };

        let balance_hero = BalanceHeroData {
            currency_code: state.display_currency.clone(),
            caption_caps: dash.balance_hero.caption_caps.clone(),
            total_balance_text: format_display_money(
                dash.total_custody,
                &state.display_currency,
                state.currency_rate_from_rwf,
            ),
            footer_summary_text: dash.balance_hero.footer_summary_text.clone(),
            wallets_badge_text: dash.balance_hero.wallets_badge_text.clone(),
            progress_title: dash.balance_hero.progress_title.clone(),
            progress_pill_text: dash.balance_hero.progress_pill_text.clone(),
            expense_ratio_pct: dash.balance_hero.expense_ratio_pct,
            income_label: t(locale, |m| m.dashboard.income_label).to_uppercase(),
            income_value_text,
            income_sub_text: String::new(),
            income_bar_ratio: dash.balance_hero.income_bar_ratio,
            expenses_label: t(locale, |m| m.dashboard.expenses_label).to_uppercase(),
            expenses_value_text,
            expenses_sub_text: String::new(),
            expenses_bar_ratio: dash.balance_hero.expenses_bar_ratio,
            savings_label: t(locale, |m| m.dashboard.savings_label).to_uppercase(),
            savings_value_text,
            savings_sub_text: String::new(),
            savings_bar_ratio: dash.balance_hero.savings_bar_ratio,
            savings_is_positive: dash.net_savings >= Decimal::ZERO,
        };

        let (flow_total_compact, flow_breakdown) = build_flow_breakdown(
            dash.period_expense,
            dash.net_savings,
            period_handovers_total,
            is_family,
            &state.display_currency,
            state.currency_rate_from_rwf,
            locale,
            theme,
        );

        let all_goals = build_money_goals(state, dash.total_custody, is_family, locale);
        let overview_goals = all_goals.iter().take(3).cloned().collect();

        let cashflow_rows = build_cashflow_rows(&period_txs, state, now);
        let commit_loans = build_commit_loans(state, is_family, locale);
        let commit_handovers = build_commit_handovers(&period_txs, state);
        let recurring_items = build_recurring_items(state, now, locale);

        Self {
            is_family,
            active_period,
            period_badge_text,
            balance_hero,
            cashflow_month_name: dash.cashflow_month_name,
            cashflow_y_ticks: dash.cashflow_y_ticks,
            cashflow_bars: dash.cashflow_bars,
            flow_total_compact,
            flow_breakdown,
            overview_recent_txs: dash.recent_transactions,
            wallets: dash.wallets,
            overview_goals,
            savings_goals: all_goals,
            cashflow_rows,
            commit_loans,
            handovers_total_text: format_display_money(
                period_handovers_total,
                &state.display_currency,
                state.currency_rate_from_rwf,
            ),
            commit_handovers,
            recurring_items,
        }
    }
}

fn build_flow_breakdown(
    expenses: Decimal,
    net_savings: Decimal,
    handovers: Decimal,
    is_family: bool,
    display_currency: &str,
    rate_from_rwf: Decimal,
    locale: Locale,
    theme: &SemanticTheme,
) -> (String, Vec<CategorySpendingItem>) {
    let savings_pos = net_savings.max(Decimal::ZERO);
    let include_handovers = is_family || handovers > Decimal::ZERO;
    let total = expenses
        + savings_pos
        + if include_handovers {
            handovers
        } else {
            Decimal::ZERO
        };

    if total <= Decimal::ZERO {
        return ("0".to_string(), Vec::new());
    }

    let pct = |val: Decimal| -> i32 {
        ((val * Decimal::from(100)) / total)
            .round()
            .to_i32()
            .unwrap_or(0)
            .clamp(0, 100)
    };

    let mut items = vec![
        CategorySpendingItem {
            name: t(locale, |m| m.money_page.breakdown_expenses),
            compact_amount: format_display_compact(expenses, display_currency, rate_from_rwf),
            share_pct: pct(expenses),
            value_f32: expenses.to_f32().unwrap_or(0.0).max(0.0),
            color: theme.primary_hover,
        },
        CategorySpendingItem {
            name: t(locale, |m| m.money_page.breakdown_savings),
            compact_amount: format_display_compact(savings_pos, display_currency, rate_from_rwf),
            share_pct: pct(savings_pos),
            value_f32: savings_pos.to_f32().unwrap_or(0.0).max(0.0),
            color: theme.income_color,
        },
    ];

    if include_handovers {
        items.push(CategorySpendingItem {
            name: t(locale, |m| m.money_page.breakdown_handovers),
            compact_amount: format_display_compact(handovers, display_currency, rate_from_rwf),
            share_pct: pct(handovers),
            value_f32: handovers.to_f32().unwrap_or(0.0).max(0.0),
            color: theme.warning_color,
        });
    }

    (
        format_display_compact(total, display_currency, rate_from_rwf),
        items,
    )
}

fn build_money_goals(
    state: &AppState,
    total_custody: Decimal,
    _is_family: bool,
    locale: Locale,
) -> Vec<GoalProgressItem> {
    let mut items = Vec::new();

    for plan in state.future_plans.iter().filter(|p| !p.is_achieved) {
        let target_short = format_display_compact_short(
            plan.estimated_cost,
            &state.display_currency,
            state.currency_rate_from_rwf,
        );
        let pct = if plan.estimated_cost > Decimal::ZERO {
            ((total_custody.max(Decimal::ZERO) * Decimal::from(100)) / plan.estimated_cost)
                .round()
                .to_i32()
                .unwrap_or(0)
                .clamp(0, 100)
        } else {
            0
        };
        let subtitle = match plan.target_date {
            Some(d) => format!(
                "{} / {} {} · {}",
                format_display_compact_short(
                    total_custody.max(Decimal::ZERO),
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                ),
                target_short,
                state.display_currency,
                t(locale, |m| m.dashboard.target_date_short)
                    .replace("{date}", &format_month_year_short(locale, d))
            ),
            None => format!("{target_short} {}", state.display_currency),
        };

        items.push(GoalProgressItem {
            id: plan.id,
            title: plan.title.clone(),
            subtitle,
            pct,
            show_pct_label: plan.target_date.is_some(),
            target: GoalTarget::FuturePlan {
                plan_id: plan.id,
                title: plan.title.clone(),
            },
        });
    }

    for proj in state.projects.iter().filter(|p| {
        p.is_linked_to_savings() && !p.is_completed && p.status != ProjectStatus::Completed
    }) {
        let alloc_short = format_display_compact_short(
            proj.allocated_amount,
            &state.display_currency,
            state.currency_rate_from_rwf,
        );
        let target_short = format_display_compact_short(
            proj.target_amount,
            &state.display_currency,
            state.currency_rate_from_rwf,
        );
        let pct = if proj.target_amount > Decimal::ZERO {
            ((proj.allocated_amount * Decimal::from(100)) / proj.target_amount)
                .round()
                .to_i32()
                .unwrap_or(0)
                .clamp(0, 100)
        } else {
            0
        };
        let mut subtitle = format!("{alloc_short} / {target_short} {}", state.display_currency);
        if let Some(d) = proj.target_end_date {
            subtitle.push_str(" · ");
            subtitle.push_str(
                &t(locale, |m| m.dashboard.target_date_short)
                    .replace("{date}", &format_month_year_short(locale, d)),
            );
        }
        let wallet_name = proj
            .linked_wallet_id
            .map(|wid| state.wallet_name(wid))
            .filter(|w| w != "\u{2014}");

        items.push(GoalProgressItem {
            id: proj.id,
            title: proj.name.clone(),
            subtitle,
            pct,
            show_pct_label: true,
            target: GoalTarget::Project {
                project_id: proj.id,
                title: proj.name.clone(),
                remaining: proj.remaining_amount(),
                wallet_name,
            },
        });
    }

    items
}

fn build_cashflow_rows(
    period_txs: &[&Transaction],
    state: &AppState,
    now: DateTime<Utc>,
) -> Vec<CashFlowRowItem> {
    let query = state.money_cashflow_search.trim().to_lowercase();
    let has_custom_dates = state.cashflow_date_from.is_some() || state.cashflow_date_to.is_some();
    let mut sorted: Vec<&Transaction> = if has_custom_dates {
        state
            .transactions
            .iter()
            .filter(|tx| {
                let d = tx.tx_date.date_naive();
                state.cashflow_date_from.is_none_or(|from| d >= from)
                    && state.cashflow_date_to.is_none_or(|to| d <= to)
            })
            .collect()
    } else {
        match state.cashflow_time_filter {
            CashflowTimeFilter::PeriodDefault => period_txs.to_vec(),
            CashflowTimeFilter::Today => {
                let today = now.date_naive();
                state
                    .transactions
                    .iter()
                    .filter(|tx| tx.tx_date.date_naive() == today)
                    .collect()
            }
            CashflowTimeFilter::ThisWeek => {
                let cutoff = (now - Duration::days(6)).date_naive();
                state
                    .transactions
                    .iter()
                    .filter(|tx| tx.tx_date.date_naive() >= cutoff)
                    .collect()
            }
            CashflowTimeFilter::LastWeek => {
                let today = now.date_naive();
                let days_since_mon = i64::from(today.weekday().num_days_from_monday());
                let this_mon = today - Duration::days(days_since_mon);
                let last_mon = this_mon - Duration::days(7);
                let last_sun = this_mon - Duration::days(1);
                state
                    .transactions
                    .iter()
                    .filter(|tx| {
                        let d = tx.tx_date.date_naive();
                        d >= last_mon && d <= last_sun
                    })
                    .collect()
            }
            CashflowTimeFilter::AllTime => state.transactions.iter().collect(),
        }
    };
    sorted.sort_by_key(|a| std::cmp::Reverse(a.tx_date));

    let has_custom_amounts =
        state.cashflow_min_amount.is_some() || state.cashflow_max_amount.is_some();
    sorted
        .into_iter()
        .filter(|tx| match state.money_cashflow_filter {
            MoneyCashflowFilter::All => true,
            MoneyCashflowFilter::Income => tx.tx_type == TransactionType::Income,
            MoneyCashflowFilter::Expense => tx.tx_type == TransactionType::Expense,
            MoneyCashflowFilter::Handover => tx.tx_type == TransactionType::Handover,
        })
        .filter(|tx| {
            state.cashflow_wallet_filter.is_none_or(|wid| {
                tx.source_wallet_id == wid || tx.destination_wallet_id == Some(wid)
            })
        })
        .filter(|tx| {
            state
                .cashflow_person_filter
                .is_none_or(|uid| tx.authorized_by == uid)
        })
        .filter(|tx| {
            if has_custom_amounts {
                state.cashflow_min_amount.is_none_or(|min| tx.amount >= min)
                    && state.cashflow_max_amount.is_none_or(|max| tx.amount <= max)
            } else {
                match state.cashflow_amount_filter {
                    CashflowAmountFilter::All => true,
                    CashflowAmountFilter::Under10k => tx.amount < Decimal::from(10_000),
                    CashflowAmountFilter::From10kTo50k => {
                        tx.amount >= Decimal::from(10_000) && tx.amount <= Decimal::from(50_000)
                    }
                    CashflowAmountFilter::From50kTo200k => {
                        tx.amount > Decimal::from(50_000) && tx.amount <= Decimal::from(200_000)
                    }
                    CashflowAmountFilter::Over200k => tx.amount > Decimal::from(200_000),
                }
            }
        })
        .filter_map(|tx| {
            let item = build_tx_display(state, tx);
            if !query.is_empty() {
                let matches = item.title.to_lowercase().contains(&query)
                    || item.subtitle.to_lowercase().contains(&query)
                    || item.actor_name.to_lowercase().contains(&query)
                    || tx.category.to_lowercase().contains(&query);
                if !matches {
                    return None;
                }
            }
            let own = state.is_own_transaction(tx);
            Some(CashFlowRowItem {
                tx_id: tx.id,
                item,
                can_edit: own && tx.tx_type != TransactionType::Handover,
                can_delete: own,
            })
        })
        .collect()
}

fn build_tx_display(state: &AppState, tx: &Transaction) -> RecentTxItem {
    let locale = state.locale;
    let member = state
        .family_members
        .iter()
        .find(|m| m.user_id == tx.authorized_by);

    let actor_name = member
        .map(|m| {
            m.display_name
                .as_deref()
                .filter(|s| !s.trim().is_empty())
                .unwrap_or(&m.full_name)
                .to_string()
        })
        .or_else(|| state.actor_name(tx.authorized_by))
        .unwrap_or_else(|| t(locale, |m| m.wallets.unassigned_custodian));

    let actor_avatar_url = member.and_then(|m| m.avatar_url.clone()).or_else(|| {
        if tx.authorized_by == state.user_id {
            state.user_avatar_url.clone()
        } else {
            None
        }
    });

    let actor_role = member.map(|m| m.role).unwrap_or_else(|| {
        if tx.authorized_by == state.user_id {
            state.active_role
        } else {
            FamilyRole::Member
        }
    });
    let first_name = actor_name.split_whitespace().next().unwrap_or(&actor_name);
    let role_short = short_role_label(locale, actor_role);
    let actor_role_short = format!("{first_name} ({role_short})");

    let cat = if tx.category.trim().is_empty() {
        t(locale, |m| m.transactions.general)
    } else {
        tx.category.clone()
    };

    let title = tx
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty())
        .map(ToOwned::to_owned)
        .unwrap_or_else(|| cat.clone());

    let subtitle = if tx.tx_type == TransactionType::Handover {
        if let Some(dst) = tx.destination_wallet_id {
            format!(
                "{} → {}",
                state.wallet_name(tx.source_wallet_id),
                state.wallet_name(dst)
            )
        } else {
            format!(
                "{} · {} · {}",
                cat,
                state.wallet_name(tx.source_wallet_id),
                format_short_month_day(locale, tx.tx_date.date_naive())
            )
        }
    } else {
        format!(
            "{} · {} · {}",
            cat,
            state.wallet_name(tx.source_wallet_id),
            format_short_month_day(locale, tx.tx_date.date_naive())
        )
    };

    RecentTxItem {
        id: tx.id,
        title,
        subtitle,
        amount_text: format_signed_amount_only(tx.tx_type, tx.amount),
        tx_type: tx.tx_type,
        actor_name,
        actor_avatar_url,
        actor_role_short,
    }
}

fn build_commit_loans(state: &AppState, is_family: bool, locale: Locale) -> Vec<CommitLoanItem> {
    let query = state.money_loans_search.trim().to_lowercase();

    let mut loans: Vec<_> = state
        .loans
        .iter()
        .filter(|loan| match state.money_loan_filter {
            MoneyLoanFilter::All => true,
            MoneyLoanFilter::Lent => loan.direction == LoanDirection::Lent,
            MoneyLoanFilter::Borrowed => loan.direction == LoanDirection::Borrowed,
            MoneyLoanFilter::Active => loan.status == LoanStatus::Active,
            MoneyLoanFilter::Repaid => loan.status == LoanStatus::Repaid,
        })
        .filter(|loan| {
            let d = loan
                .due_date
                .unwrap_or_else(|| loan.created_at.date_naive());
            state.loan_date_from.is_none_or(|from| d >= from)
                && state.loan_date_to.is_none_or(|to| d <= to)
        })
        .filter(|loan| {
            state
                .loan_min_amount
                .is_none_or(|min| loan.principal_amount >= min)
                && state
                    .loan_max_amount
                    .is_none_or(|max| loan.principal_amount <= max)
        })
        .collect();

    loans.sort_by_key(|loan| (!loan.status.is_active(), loan.due_date));

    loans
        .into_iter()
        .filter_map(|loan| {
            let notes_opt = loan
                .notes
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty());
            let due_str = loan.due_date.map(|d| {
                t(locale, |m| m.dashboard.due_date_short)
                    .replace("{date}", &format_short_month_day(locale, d))
            });
            let subtitle = match (notes_opt, due_str) {
                (Some(n), Some(d)) => format!("{n} · {d}"),
                (Some(n), None) => n.to_string(),
                (None, Some(d)) => d,
                (None, None) => t(locale, |m| m.dashboard.no_due_date),
            };

            if !query.is_empty() {
                let matched = loan.counterparty_name.to_lowercase().contains(&query)
                    || subtitle.to_lowercase().contains(&query);
                if !matched {
                    return None;
                }
            }

            let is_repaid =
                loan.status == LoanStatus::Repaid || loan.balance_remaining <= Decimal::ZERO;
            let remaining = loan.balance_remaining.max(Decimal::ZERO);
            let progress_pct = if is_repaid {
                100
            } else if loan.principal_amount > Decimal::ZERO {
                let repaid = (loan.principal_amount - remaining).max(Decimal::ZERO);
                ((repaid * Decimal::from(100)) / loan.principal_amount)
                    .round()
                    .to_i32()
                    .unwrap_or(0)
                    .clamp(0, 100)
            } else {
                0
            };

            let direction_label = match loan.direction {
                LoanDirection::Lent => {
                    if is_family {
                        t(locale, |m| m.money_page.owed_to_us)
                    } else {
                        t(locale, |m| m.money_page.owed_to_me)
                    }
                }
                LoanDirection::Borrowed => t(locale, |m| m.money_page.borrowed_label),
            };

            Some(CommitLoanItem {
                loan_id: loan.id,
                counterparty: loan.counterparty_name.clone(),
                subtitle,
                amount_text: format_display_money(
                    remaining,
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                ),
                direction_label,
                progress_pct,
                is_repaid,
                can_repay: loan.status == LoanStatus::Active && remaining > Decimal::ZERO,
            })
        })
        .collect()
}

fn build_commit_handovers(period_txs: &[&Transaction], state: &AppState) -> Vec<HandoverItem> {
    let locale = state.locale;
    let query = state.money_handovers_search.trim().to_lowercase();
    let mut handovers: Vec<&Transaction> = period_txs
        .iter()
        .copied()
        .filter(|tx| tx.tx_type == TransactionType::Handover)
        .collect();
    handovers.sort_by_key(|a| std::cmp::Reverse(a.tx_date));

    handovers
        .into_iter()
        .filter_map(|tx| {
            let sender_full = state
                .actor_name(tx.authorized_by)
                .unwrap_or_else(|| t(locale, |m| m.money_page.self_actor));
            let sender_short = sender_full
                .split_whitespace()
                .next()
                .unwrap_or(&sender_full);

            let recipient_raw = tx
                .destination_wallet_id
                .and_then(|wid| state.wallets.iter().find(|w| w.id == wid))
                .and_then(|w| state.custodian_name_for_wallet(w))
                .or_else(|| {
                    tx.paid_to
                        .as_deref()
                        .map(str::trim)
                        .filter(|s| !s.is_empty())
                        .map(ToOwned::to_owned)
                })
                .unwrap_or_else(|| {
                    tx.destination_wallet_id
                        .map(|wid| state.wallet_name(wid))
                        .unwrap_or_else(|| t(locale, |m| m.wallets.unassigned_custodian))
                });
            let recipient_short = recipient_raw
                .split_whitespace()
                .next()
                .unwrap_or(&recipient_raw);

            let route_title = format!("{sender_short} → {recipient_short}");
            let notes = tx
                .description
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned);

            let src_w = state.wallet_name(tx.source_wallet_id);
            let dst_w = tx
                .destination_wallet_id
                .map(|wid| state.wallet_name(wid))
                .unwrap_or_else(|| "—".to_string());
            let date_part = format_short_month_day(locale, tx.tx_date.date_naive());
            let time_part = tx.tx_date.format("%H:%M").to_string();
            let wallet_time_subtitle = format!("{src_w} → {dst_w} · {date_part} · {time_part}");

            if !query.is_empty() {
                let matched = route_title.to_lowercase().contains(&query)
                    || wallet_time_subtitle.to_lowercase().contains(&query)
                    || notes
                        .as_deref()
                        .is_some_and(|n| n.to_lowercase().contains(&query));
                if !matched {
                    return None;
                }
            }

            Some(HandoverItem {
                tx_id: tx.id,
                route_title,
                notes,
                wallet_time_subtitle,
                amount_text: format_display_money(
                    tx.amount,
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                ),
                can_delete: tx.authorized_by == state.user_id,
            })
        })
        .collect()
}

fn build_recurring_items(
    state: &AppState,
    now: DateTime<Utc>,
    locale: Locale,
) -> Vec<RecurringItem> {
    let today = now.date_naive();
    let query = state.money_recurring_search.trim().to_lowercase();
    let mut rules: Vec<_> = state
        .recurring_rules
        .iter()
        .filter(|rule| match state.money_recurring_filter {
            MoneyRecurringFilter::All => true,
            MoneyRecurringFilter::Income => rule.tx_type == TransactionType::Income,
            MoneyRecurringFilter::Expense => rule.tx_type == TransactionType::Expense,
            MoneyRecurringFilter::Active => rule.is_active,
            MoneyRecurringFilter::Paused => !rule.is_active,
        })
        .collect();

    rules.sort_by_key(|rule| (!rule.is_active, rule.next_due_date));

    rules
        .into_iter()
        .filter_map(|rule| {
            let freq_key = match rule.frequency {
                RecurringFrequency::Daily => "money_page.freq_daily",
                RecurringFrequency::Weekly => "money_page.freq_weekly",
                RecurringFrequency::Monthly => "money_page.freq_monthly",
                RecurringFrequency::Quarterly => "money_page.freq_quarterly",
                RecurringFrequency::Yearly => "money_page.freq_yearly",
            };
            let freq_label = t_dyn(locale, freq_key);
            let next_str = t(locale, |m| m.money_page.next_due_prefix).replace(
                "{date}",
                &format_short_month_day(locale, rule.next_due_date),
            );
            let wallet_label = rule
                .wallet_id
                .map(|wid| state.wallet_name(wid))
                .unwrap_or_else(|| t(locale, |m| m.wallets.unassigned_custodian));
            let subtitle = format!("{freq_label} · {next_str} · {wallet_label}");

            let recipient_person = rule
                .recipient_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .or_else(|| {
                    rule.recipient_member_id
                        .and_then(|uid| state.actor_name(uid))
                });
            let recipient_wallet = rule
                .recipient_wallet_name
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .or_else(|| rule.recipient_wallet_id.map(|wid| state.wallet_name(wid)));
            let recipient_summary = if rule.tx_type == TransactionType::Expense {
                format_recipient_summary(recipient_person.as_deref(), recipient_wallet.as_deref())
            } else {
                None
            };

            if !query.is_empty() {
                let matched = rule.title.to_lowercase().contains(&query)
                    || rule.category.to_lowercase().contains(&query)
                    || subtitle.to_lowercase().contains(&query)
                    || recipient_summary
                        .as_deref()
                        .is_some_and(|r| r.to_lowercase().contains(&query));
                if !matched {
                    return None;
                }
            }

            let status = rule_status(rule.is_active, rule.next_due_date, today);
            let status_badge = format_rule_status_label(locale, status);

            let matching_payments: Vec<_> = state
                .recurring_payments
                .iter()
                .filter(|p| p.recurring_rule_id == rule.id)
                .collect();
            let payments_count = matching_payments.len();
            let last_timing = matching_payments
                .into_iter()
                .max_by(|a, b| {
                    a.paid_date
                        .cmp(&b.paid_date)
                        .then_with(|| a.created_at.cmp(&b.created_at))
                })
                .map(|p| p.timing());
            let last_timing_badge = last_timing.map(|timing| format_timing_text(locale, timing));

            let prefix = match rule.tx_type {
                TransactionType::Income => "+ ",
                TransactionType::Expense => "- ",
                TransactionType::Handover => "",
            };
            let amount_text = format!(
                "{prefix}{}",
                format_display_money(
                    rule.amount,
                    &state.display_currency,
                    state.currency_rate_from_rwf,
                )
            );

            Some(RecurringItem {
                rule_id: rule.id,
                title: rule.title.clone(),
                subtitle,
                amount_text,
                tx_type: rule.tx_type,
                is_active: rule.is_active,
                status,
                status_badge,
                recipient_summary,
                payments_count,
                last_timing,
                last_timing_badge,
            })
        })
        .collect()
}

fn short_role_label(locale: Locale, role: FamilyRole) -> String {
    match role {
        FamilyRole::Head => t(locale, |m| m.members.role_head_short),
        FamilyRole::Custodian => t(locale, |m| m.members.role_custodian_short),
        FamilyRole::Member => t(locale, |m| m.members.role_member_short),
    }
}

#[cfg(test)]
#[path = "metrics_tests.rs"]
mod tests;
