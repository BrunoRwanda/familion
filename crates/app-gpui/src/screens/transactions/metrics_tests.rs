use chrono::TimeZone;
use umuryango_core_domain::models::{FuturePlan, Loan, RecurringRule, Wallet, WalletChannel};
use umuryango_core_domain::scope::LedgerScope;

use super::*;

fn fixed_now() -> DateTime<Utc> {
    Utc.with_ymd_and_hms(2026, 11, 20, 12, 0, 0).unwrap()
}

#[test]
fn money_snapshot_builds_hero_and_flow_breakdown_for_family() {
    let now = fixed_now();
    let uid = Uuid::new_v4();
    let fid = Uuid::new_v4();
    let w1 = Uuid::new_v4();
    let w2 = Uuid::new_v4();

    let mut state = AppState {
        user_id: uid,
        user_name: "Bruno Mugisha".to_string(),
        active_scope: LedgerScope::Family { family_id: fid },
        active_family_id: Some(fid),
        locale: Locale::En,
        ..Default::default()
    };
    state.wallets.push(Wallet {
        id: w1,
        scope: state.active_scope,
        name: "Bank of Kigali".to_string(),
        channel: WalletChannel::Bank,
        balance: Decimal::from(1_240_000),
        currency: "RWF".to_string(),
        account_number: None,
        custodian_id: Some(uid),
        is_active: true,
        created_at: now,
        updated_at: now,
    });
    state.wallets.push(Wallet {
        id: w2,
        scope: state.active_scope,
        name: "MTN MoMo".to_string(),
        channel: WalletChannel::MobileMoney,
        balance: Decimal::from(605_500),
        currency: "RWF".to_string(),
        account_number: None,
        custodian_id: Some(uid),
        is_active: true,
        created_at: now,
        updated_at: now,
    });

    state.transactions.push(Transaction {
        id: Uuid::new_v4(),
        scope: state.active_scope,
        source_wallet_id: w1,
        destination_wallet_id: None,
        tx_type: TransactionType::Income,
        amount: Decimal::from(1_000_000),
        currency: "RWF".to_string(),
        category: "Salary".to_string(),
        description: Some("November Retainer".to_string()),
        authorized_by: uid,
        paid_to: None,
        tx_date: now,
        created_at: now,
    });
    state.transactions.push(Transaction {
        id: Uuid::new_v4(),
        scope: state.active_scope,
        source_wallet_id: w1,
        destination_wallet_id: None,
        tx_type: TransactionType::Expense,
        amount: Decimal::from(400_000),
        currency: "RWF".to_string(),
        category: "Rent".to_string(),
        description: Some("House Rent".to_string()),
        authorized_by: uid,
        paid_to: None,
        tx_date: now,
        created_at: now,
    });
    state.transactions.push(Transaction {
        id: Uuid::new_v4(),
        scope: state.active_scope,
        source_wallet_id: w1,
        destination_wallet_id: Some(w2),
        tx_type: TransactionType::Handover,
        amount: Decimal::from(200_000),
        currency: "RWF".to_string(),
        category: "Handover".to_string(),
        description: Some("School float".to_string()),
        authorized_by: uid,
        paid_to: Some("Allen".to_string()),
        tx_date: now,
        created_at: now,
    });

    let snap = MoneyPageSnapshot::compute(&state, now);
    assert_eq!(snap.balance_hero.total_balance_text, "1,845,500 RWF");
    assert_eq!(snap.balance_hero.income_value_text, "+ 1M");
    assert_eq!(snap.balance_hero.expenses_value_text, "- 400.0k");
    assert_eq!(snap.balance_hero.savings_value_text, "+ 600.0k");
    assert_eq!(snap.flow_breakdown.len(), 3);
    assert_eq!(snap.handovers_total_text, "200,000 RWF");
    assert_eq!(snap.commit_handovers.len(), 1);
}

#[test]
fn cashflow_loans_and_recurring_filters_and_search_work() {
    let now = fixed_now();
    let uid = Uuid::new_v4();
    let wid = Uuid::new_v4();
    let mut state = AppState {
        user_id: uid,
        active_scope: LedgerScope::Personal { user_id: uid },
        locale: Locale::En,
        ..Default::default()
    };
    state.wallets.push(Wallet {
        id: wid,
        scope: state.active_scope,
        name: "Personal MoMo".to_string(),
        channel: WalletChannel::MobileMoney,
        balance: Decimal::from(500_000),
        currency: "RWF".to_string(),
        account_number: None,
        custodian_id: Some(uid),
        is_active: true,
        created_at: now,
        updated_at: now,
    });
    state.loans.push(Loan {
        id: Uuid::new_v4(),
        scope: state.active_scope,
        counterparty_name: "Claire Uwimana".to_string(),
        principal_amount: Decimal::from(400_000),
        balance_remaining: Decimal::from(100_000),
        interest_rate: Decimal::ZERO,
        due_date: None,
        direction: LoanDirection::Lent,
        status: LoanStatus::Active,
        notes: Some("Bridge loan".to_string()),
        created_at: now,
        updated_at: now,
    });
    state.recurring_rules.push(RecurringRule {
        id: Uuid::new_v4(),
        scope: state.active_scope,
        tx_type: TransactionType::Income,
        title: "Bruno Monthly Salary".to_string(),
        amount: Decimal::from(80_000),
        category: "Salary".to_string(),
        wallet_id: Some(wid),
        recipient_member_id: None,
        recipient_name: None,
        recipient_wallet_id: None,
        recipient_wallet_name: None,
        frequency: RecurringFrequency::Monthly,
        next_due_date: now.date_naive(),
        linked_loan_id: None,
        linked_project_id: None,
        is_active: true,
        created_at: now,
        updated_at: now,
    });
    state.future_plans.push(FuturePlan {
        id: Uuid::new_v4(),
        scope: state.active_scope,
        title: "Land Reserve".to_string(),
        description: None,
        estimated_cost: Decimal::from(1_000_000),
        target_date: None,
        is_achieved: false,
        created_at: now,
        updated_at: now,
    });

    state.money_loans_search = "claire".to_string();
    state.money_loan_filter = MoneyLoanFilter::Lent;
    let snap = MoneyPageSnapshot::compute(&state, now);
    assert_eq!(snap.commit_loans.len(), 1);
    assert_eq!(snap.commit_loans[0].progress_pct, 75);
    assert_eq!(snap.commit_loans[0].direction_label, "Owed to Me");
    assert_eq!(snap.recurring_items.len(), 1);
    assert_eq!(snap.recurring_items[0].amount_text, "+ 80,000 RWF");
    assert_eq!(
        snap.recurring_items[0].status,
        RecurringRuleStatus::DueToday
    );
    assert_eq!(snap.savings_goals.len(), 1);
}
