//! Managed search input entities for Money tabs (Cash Flow, Loans, Handovers, Recurring).

use std::cell::Cell;

use chrono::NaiveDate;
use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{AppContext, Context, Entity, Subscription, Window};
use rust_decimal::Decimal;
use umuryango_i18n::{Locale, t};

use crate::RootView;
use crate::common::money_input::parse_money_decimal;
use crate::state::{CashflowAmountFilter, CashflowTimeFilter};

pub struct MoneyScreenInputs {
    pub cashflow_search: Entity<InputState>,
    pub categories_search: Entity<InputState>,
    pub cashflow_min_amount: Entity<InputState>,
    pub cashflow_max_amount: Entity<InputState>,
    pub loan_min_amount: Entity<InputState>,
    pub loan_max_amount: Entity<InputState>,
    pub cashflow_date_from: Entity<InputState>,
    pub cashflow_date_to: Entity<InputState>,
    pub loans_search: Entity<InputState>,
    pub handovers_search: Entity<InputState>,
    pub recurring_search: Entity<InputState>,
    last_locale: Cell<Locale>,
    _subscriptions: Vec<Subscription>,
}

impl MoneyScreenInputs {
    pub fn new(locale: Locale, window: &mut Window, cx: &mut Context<RootView>) -> Self {
        let placeholder = t(locale, |m| m.money_page.search_placeholder);
        let cashflow_search = cx.new(|cx| InputState::new(window, cx).placeholder(&placeholder));
        let categories_search = cx.new(|cx| InputState::new(window, cx).placeholder(&placeholder));
        let cashflow_min_amount = cx.new(|cx| InputState::new(window, cx).placeholder("0"));
        let cashflow_max_amount = cx.new(|cx| InputState::new(window, cx).placeholder("0"));
        let loan_min_amount = cx.new(|cx| InputState::new(window, cx).placeholder("0"));
        let loan_max_amount = cx.new(|cx| InputState::new(window, cx).placeholder("0"));
        let cashflow_date_from = cx.new(|cx| InputState::new(window, cx).placeholder("YYYY-MM-DD"));
        let cashflow_date_to = cx.new(|cx| InputState::new(window, cx).placeholder("YYYY-MM-DD"));
        let loans_search = cx.new(|cx| InputState::new(window, cx).placeholder(&placeholder));
        let handovers_search = cx.new(|cx| InputState::new(window, cx).placeholder(&placeholder));
        let recurring_search = cx.new(|cx| InputState::new(window, cx).placeholder(&placeholder));

        let subscriptions = vec![
            cx.subscribe(
                &cashflow_search,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        this.state.money_cashflow_search = input.read(cx).value().to_string();
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &categories_search,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        this.state.money_categories_search = input.read(cx).value().to_string();
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &cashflow_min_amount,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        let parsed = parse_money_decimal(&raw).filter(|d| *d >= Decimal::ZERO);
                        this.state.cashflow_min_amount = parsed;
                        if parsed.is_some() {
                            this.state.cashflow_amount_filter = CashflowAmountFilter::All;
                        }
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &cashflow_max_amount,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        let parsed = parse_money_decimal(&raw).filter(|d| *d >= Decimal::ZERO);
                        this.state.cashflow_max_amount = parsed;
                        if parsed.is_some() {
                            this.state.cashflow_amount_filter = CashflowAmountFilter::All;
                        }
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &loan_min_amount,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        this.state.loan_min_amount =
                            parse_money_decimal(&raw).filter(|d| *d >= Decimal::ZERO);
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &loan_max_amount,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        this.state.loan_max_amount =
                            parse_money_decimal(&raw).filter(|d| *d >= Decimal::ZERO);
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &cashflow_date_from,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        let parsed = NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").ok();
                        this.state.cashflow_date_from = parsed;
                        if parsed.is_some() {
                            this.state.cashflow_time_filter = CashflowTimeFilter::PeriodDefault;
                        }
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &cashflow_date_to,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        let raw = input.read(cx).value().to_string();
                        let parsed = NaiveDate::parse_from_str(raw.trim(), "%Y-%m-%d").ok();
                        this.state.cashflow_date_to = parsed;
                        if parsed.is_some() {
                            this.state.cashflow_time_filter = CashflowTimeFilter::PeriodDefault;
                        }
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &loans_search,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        this.state.money_loans_search = input.read(cx).value().to_string();
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &handovers_search,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        this.state.money_handovers_search = input.read(cx).value().to_string();
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
            cx.subscribe(
                &recurring_search,
                |this, input, event: &InputEvent, cx| match event {
                    InputEvent::Change => {
                        this.state.money_recurring_search = input.read(cx).value().to_string();
                        cx.notify();
                    }
                    InputEvent::Focus | InputEvent::Blur | InputEvent::PressEnter { .. } => {
                        cx.notify();
                    }
                },
            ),
        ];

        Self {
            cashflow_search,
            categories_search,
            cashflow_min_amount,
            cashflow_max_amount,
            loan_min_amount,
            loan_max_amount,
            cashflow_date_from,
            cashflow_date_to,
            loans_search,
            handovers_search,
            recurring_search,
            last_locale: Cell::new(locale),
            _subscriptions: subscriptions,
        }
    }

    pub fn clear_cashflow_amount_inputs(&self, window: &mut Window, cx: &mut Context<RootView>) {
        for entity in [&self.cashflow_min_amount, &self.cashflow_max_amount] {
            entity.update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    pub fn clear_cashflow_date_inputs(&self, window: &mut Window, cx: &mut Context<RootView>) {
        for entity in [&self.cashflow_date_from, &self.cashflow_date_to] {
            entity.update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    pub fn clear_cashflow_filter_inputs(&self, window: &mut Window, cx: &mut Context<RootView>) {
        self.clear_cashflow_amount_inputs(window, cx);
        self.clear_cashflow_date_inputs(window, cx);
    }

    pub fn clear_loan_filter_inputs(&self, window: &mut Window, cx: &mut Context<RootView>) {
        for entity in [&self.loan_min_amount, &self.loan_max_amount] {
            entity.update(cx, |input, cx| input.set_value("", window, cx));
        }
    }

    pub fn sync_locale_if_needed(
        &self,
        locale: Locale,
        window: &mut Window,
        cx: &mut Context<RootView>,
    ) {
        if self.last_locale.get() == locale {
            return;
        }
        self.last_locale.set(locale);
        let placeholder = t(locale, |m| m.money_page.search_placeholder);
        for entity in [
            &self.cashflow_search,
            &self.categories_search,
            &self.loans_search,
            &self.handovers_search,
            &self.recurring_search,
        ] {
            let ph = placeholder.clone();
            entity.update(cx, |input, cx| {
                input.set_placeholder(ph, window, cx);
            });
        }
    }
}
