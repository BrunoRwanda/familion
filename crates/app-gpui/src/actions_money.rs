//! Money page tab switching, filters, and period menu actions.

use gpui_kit::Context;

use crate::RootView;
use crate::state::{
    CashFlowSubTab, CommitSubTab, MoneyCashflowFilter, MoneyLoanFilter, MoneyRecurringFilter,
    MoneyTab, Screen,
};

impl RootView {
    pub fn set_money_tab(&mut self, tab: MoneyTab, cx: &mut Context<Self>) {
        if self.state.money_tab != tab {
            self.state.money_tab = tab;
            self.state.money_filter_menu_open = false;
            self.state.selected_recurring_rule_id = None;
            self.state.selected_loan_id = None;
            cx.notify();
        }
    }

    pub fn set_cashflow_sub_tab(&mut self, tab: CashFlowSubTab, cx: &mut Context<Self>) {
        if self.state.cashflow_sub_tab != tab {
            self.state.cashflow_sub_tab = tab;
            self.state.money_filter_menu_open = false;
            cx.notify();
        }
    }

    pub fn open_money_cashflow_ledger_tab(&mut self, cx: &mut Context<Self>) {
        self.state.money_tab = MoneyTab::CashFlow;
        self.state.cashflow_sub_tab = CashFlowSubTab::CashFlow;
        self.state.money_filter_menu_open = false;
        self.state.selected_recurring_rule_id = None;
        cx.notify();
    }

    pub fn open_money_categories_tab(&mut self, cx: &mut Context<Self>) {
        self.state.money_tab = MoneyTab::CashFlow;
        self.state.cashflow_sub_tab = CashFlowSubTab::Categories;
        self.state.money_filter_menu_open = false;
        self.state.selected_recurring_rule_id = None;
        cx.notify();
    }

    pub fn set_commit_sub_tab(&mut self, tab: CommitSubTab, cx: &mut Context<Self>) {
        if self.state.commit_sub_tab != tab {
            self.state.commit_sub_tab = tab;
            self.state.money_filter_menu_open = false;
            self.state.selected_recurring_rule_id = None;
            cx.notify();
        }
    }

    pub fn set_money_cashflow_filter(
        &mut self,
        filter: MoneyCashflowFilter,
        cx: &mut Context<Self>,
    ) {
        self.state.money_cashflow_filter = filter;
        self.state.money_filter_menu_open = false;
        cx.notify();
    }

    pub fn set_cashflow_wallet_filter(
        &mut self,
        wallet_id: Option<uuid::Uuid>,
        cx: &mut Context<Self>,
    ) {
        self.state.cashflow_wallet_filter = wallet_id;
        cx.notify();
    }

    pub fn set_cashflow_person_filter(
        &mut self,
        person_id: Option<uuid::Uuid>,
        cx: &mut Context<Self>,
    ) {
        self.state.cashflow_person_filter = person_id;
        cx.notify();
    }

    pub fn set_cashflow_time_filter(
        &mut self,
        filter: crate::state::CashflowTimeFilter,
        cx: &mut Context<Self>,
    ) {
        use chrono::{Datelike, Duration, Utc};
        let today = Utc::now().date_naive();
        self.state.cashflow_time_filter = filter;
        match filter {
            crate::state::CashflowTimeFilter::Today => {
                self.state.cashflow_date_from = Some(today);
                self.state.cashflow_date_to = Some(today);
            }
            crate::state::CashflowTimeFilter::ThisWeek => {
                self.state.cashflow_date_from = Some(today - Duration::days(6));
                self.state.cashflow_date_to = Some(today);
            }
            crate::state::CashflowTimeFilter::LastWeek => {
                let days_since_mon = i64::from(today.weekday().num_days_from_monday());
                let this_mon = today - Duration::days(days_since_mon);
                self.state.cashflow_date_from = Some(this_mon - Duration::days(7));
                self.state.cashflow_date_to = Some(this_mon - Duration::days(1));
            }
            crate::state::CashflowTimeFilter::PeriodDefault
            | crate::state::CashflowTimeFilter::AllTime => {
                self.state.cashflow_date_from = None;
                self.state.cashflow_date_to = None;
            }
        }
        cx.notify();
    }

    pub fn set_cashflow_amount_filter(
        &mut self,
        filter: crate::state::CashflowAmountFilter,
        cx: &mut Context<Self>,
    ) {
        self.state.cashflow_amount_filter = filter;
        self.state.cashflow_min_amount = None;
        self.state.cashflow_max_amount = None;
        cx.notify();
    }

    pub fn clear_cashflow_filters(&mut self, cx: &mut Context<Self>) {
        self.state.cashflow_wallet_filter = None;
        self.state.cashflow_person_filter = None;
        self.state.cashflow_time_filter = crate::state::CashflowTimeFilter::PeriodDefault;
        self.state.cashflow_amount_filter = crate::state::CashflowAmountFilter::All;
        self.state.cashflow_min_amount = None;
        self.state.cashflow_max_amount = None;
        self.state.cashflow_date_from = None;
        self.state.cashflow_date_to = None;
        cx.notify();
    }

    pub fn clear_loan_filters(&mut self, cx: &mut Context<Self>) {
        self.state.loan_min_amount = None;
        self.state.loan_max_amount = None;
        self.state.loan_date_from = None;
        self.state.loan_date_to = None;
        cx.notify();
    }

    pub fn open_loan_detail(&mut self, loan_id: uuid::Uuid, cx: &mut Context<Self>) {
        self.select_screen(Screen::Transactions, cx);
        self.state.selected_loan_id = Some(loan_id);
        self.state.selected_recurring_rule_id = None;
        self.state.money_tab = MoneyTab::Commit;
        self.state.commit_sub_tab = CommitSubTab::Loans;
        self.state.money_filter_menu_open = false;
        cx.notify();
    }

    pub fn close_loan_detail(&mut self, cx: &mut Context<Self>) {
        self.state.selected_loan_id = None;
        cx.notify();
    }

    pub fn open_project_detail(&mut self, project_id: uuid::Uuid, cx: &mut Context<Self>) {
        self.select_screen(Screen::Projects, cx);
        self.state.selected_event_id = None;
        self.state.selected_project_id = Some(project_id);
        cx.notify();
    }

    pub fn close_project_detail(&mut self, cx: &mut Context<Self>) {
        self.state.selected_project_id = None;
        cx.notify();
    }

    pub fn open_event_detail(&mut self, event_id: uuid::Uuid, cx: &mut Context<Self>) {
        self.select_screen(Screen::Projects, cx);
        self.state.selected_project_id = None;
        self.state.selected_event_id = Some(event_id);
        cx.notify();
    }

    pub fn close_event_detail(&mut self, cx: &mut Context<Self>) {
        self.state.selected_event_id = None;
        cx.notify();
    }

    pub fn open_money_loans_tab(&mut self, filter: MoneyLoanFilter, cx: &mut Context<Self>) {
        self.state.money_tab = MoneyTab::Commit;
        self.state.commit_sub_tab = CommitSubTab::Loans;
        self.state.money_loan_filter = filter;
        self.state.money_filter_menu_open = false;
        self.state.selected_recurring_rule_id = None;
        self.state.selected_loan_id = None;
        self.select_screen(Screen::Transactions, cx);
    }

    pub fn open_money_cashflow_filtered_tab(
        &mut self,
        filter: MoneyCashflowFilter,
        cx: &mut Context<Self>,
    ) {
        self.state.money_tab = MoneyTab::CashFlow;
        self.state.cashflow_sub_tab = CashFlowSubTab::CashFlow;
        self.state.money_cashflow_filter = filter;
        self.state.money_filter_menu_open = false;
        self.state.selected_recurring_rule_id = None;
        self.select_screen(Screen::Transactions, cx);
    }

    pub fn open_money_savings_tab(&mut self, cx: &mut Context<Self>) {
        self.state.money_tab = MoneyTab::Savings;
        self.state.money_filter_menu_open = false;
        self.state.selected_recurring_rule_id = None;
        self.select_screen(Screen::Transactions, cx);
    }

    pub fn open_money_handovers_tab(&mut self, cx: &mut Context<Self>) {
        self.state.money_tab = MoneyTab::Commit;
        self.state.commit_sub_tab = CommitSubTab::Handovers;
        self.state.money_filter_menu_open = false;
        self.state.selected_recurring_rule_id = None;
        self.select_screen(Screen::Transactions, cx);
    }

    pub fn set_money_loan_filter(&mut self, filter: MoneyLoanFilter, cx: &mut Context<Self>) {
        self.state.money_loan_filter = filter;
        self.state.money_filter_menu_open = false;
        cx.notify();
    }

    pub fn set_money_recurring_filter(
        &mut self,
        filter: MoneyRecurringFilter,
        cx: &mut Context<Self>,
    ) {
        self.state.money_recurring_filter = filter;
        self.state.money_filter_menu_open = false;
        cx.notify();
    }

    pub fn set_period_menu_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.state.period_menu_open != open {
            self.state.period_menu_open = open;
            cx.notify();
        }
    }

    pub fn set_money_filter_menu_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.state.money_filter_menu_open != open {
            self.state.money_filter_menu_open = open;
            cx.notify();
        }
    }
}
