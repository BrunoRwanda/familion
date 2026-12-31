//! Entity modal lifecycle, family member role updates, and zero-login report magic link actions for `RootView`.

use std::str::FromStr;

use chrono::{Datelike, Utc};
use gpui_kit::{Context, Window};
use rust_decimal::Decimal;
#[cfg(not(target_arch = "wasm32"))]
use umuryango_core_domain::SyncStatus;
use umuryango_core_domain::models::{CategoryKind, FamilyRole, ProjectItemKind, Wallet};
#[cfg(not(target_arch = "wasm32"))]
use umuryango_core_domain::models::{FuturePlan, Loan, LoanStatus};
use uuid::Uuid;

use crate::RootView;
#[cfg(not(target_arch = "wasm32"))]
use crate::actions_auth_oauth::normalize_rw_phone_input;
use crate::components::quick_entry::QuickEntryDialog;
#[cfg(not(target_arch = "wasm32"))]
use crate::db_facade::CacheRepository;
use crate::state::{
    ActiveModal, AuthViewMode, EntityFormState, OnboardingStep, ProjectsFilter, Screen,
};

#[cfg(not(target_arch = "wasm32"))]
use umuryango_api_client::{
    CreateLoanRequest, CreatePlanRequest, CreateWalletRequest, UpdateWalletRequest,
};

impl RootView {
    pub fn open_modal(&mut self, modal: ActiveModal, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(modal, ActiveModal::AddWallet) && !self.state.can_create_wallet() {
            self.state.set_toast(
                umuryango_i18n::t(self.state.locale, |m| m.wallets.admin_only_create_wallet),
                true,
            );
            cx.notify();
            return;
        }
        if let ActiveModal::EditWallet { wallet_id } = modal {
            if !self.state.can_create_wallet() {
                self.state.set_toast(
                    umuryango_i18n::t_dyn(self.state.locale, "wallets.admin_only_manage_wallet"),
                    true,
                );
                cx.notify();
                return;
            }
            let Some(wallet_name) = self
                .state
                .wallets
                .iter()
                .find(|w| w.id == wallet_id)
                .map(|w| w.name.clone())
            else {
                return;
            };
            self.entity_modal_inputs.reset(window, cx);
            self.state.entity_form = EntityFormState {
                primary_text: wallet_name.clone(),
                ..Default::default()
            };
            self.entity_modal_inputs
                .primary
                .update(cx, |input, cx| input.set_value(&wallet_name, window, cx));
            self.state.active_modal = Some(ActiveModal::EditWallet { wallet_id });
            cx.notify();
            return;
        }
        if let ActiveModal::EditProject { project_id } = modal {
            self.open_edit_project_modal(project_id, window, cx);
            return;
        }
        if let ActiveModal::EditRecurring { rule_id } = modal {
            self.open_edit_recurring_modal(rule_id, window, cx);
            return;
        }
        if let ActiveModal::PayRecurring { rule_id } = modal {
            self.open_pay_recurring_modal(rule_id, window, cx);
            return;
        }

        let default_custodian = if !self.state.user_id.is_nil() {
            Some(self.state.user_id)
        } else {
            self.state.family_members.first().map(|m| m.user_id)
        };
        let default_project_kind = match self.state.projects_filter {
            ProjectsFilter::Events => ProjectItemKind::Event,
            ProjectsFilter::Tasks => ProjectItemKind::Task,
            ProjectsFilter::All | ProjectsFilter::Savings => ProjectItemKind::Savings,
        };
        let default_connect_savings = default_project_kind == ProjectItemKind::Savings;
        let today = Utc::now().date_naive();
        let default_recurring_category =
            QuickEntryDialog::categories_for_kind(&self.state, CategoryKind::Income)
                .into_iter()
                .next()
                .unwrap_or_default();

        self.state.entity_form = EntityFormState {
            project_kind: default_project_kind,
            project_connect_savings: default_connect_savings,
            wallet_custodian_id: default_custodian,
            recurring_wallet_id: self
                .state
                .active_wallets()
                .first()
                .or_else(|| self.state.wallets.first())
                .map(|w| w.id),
            recurring_category: default_recurring_category,
            recurring_weekday: today.weekday().num_days_from_monday(),
            recurring_month_day: today.day(),
            recurring_yearly_month: today.month(),
            recurring_yearly_day: today.day(),
            recurring_date_picker_open: false,
            ..Default::default()
        };
        self.entity_modal_inputs.reset(window, cx);
        self.state.active_modal = Some(modal);
        cx.notify();
    }

    pub fn close_modal(&mut self, cx: &mut Context<Self>) {
        self.state.active_modal = None;
        self.state.entity_form.project_date_picker_open = false;
        self.state.entity_form.recurring_date_picker_open = false;
        self.state.entity_form.recurring_pay_date_picker_open = false;
        cx.notify();
    }

    pub fn has_android_back_target(&self) -> bool {
        if self.state.updater.status.is_mandatory() {
            return false;
        }
        self.state.show_command_palette
            || self.state.show_quick_entry
            || self.state.active_modal.is_some()
            || self.state.user_menu_open
            || self.state.families_menu_open
            || self.state.period_menu_open
            || self.state.money_filter_menu_open
            || self.state.report_period_menu_open
            || self.state.report_export_menu_open
            || self.state.report_share_dialog_open
            || (self.is_mobile_viewport && self.state.sidebar_open)
            || self.state.current_screen == Screen::Terms
            || self.state.current_screen == Screen::Notifications
            || self.state.current_screen == Screen::Settings
            || (self.state.current_screen == Screen::Transactions
                && self.state.selected_recurring_rule_id.is_some())
            || (self.state.current_screen == Screen::Auth
                && (self.state.auth_phone_country_open
                    || self.state.auth_view_mode != AuthViewMode::Welcome))
            || (self.state.current_screen == Screen::Onboarding
                && matches!(
                    self.state.onboarding_step,
                    OnboardingStep::CreateFamily | OnboardingStep::JoinFamily
                ))
            || !matches!(
                self.state.current_screen,
                Screen::Dashboard | Screen::Auth | Screen::Onboarding
            )
    }

    pub fn handle_android_back(&mut self, cx: &mut Context<Self>) {
        if self.state.updater.status.is_mandatory() {
            return;
        }
        if self.state.show_command_palette {
            self.state.show_command_palette = false;
            cx.notify();
            return;
        }
        if self.state.show_quick_entry {
            self.state.show_quick_entry = false;
            cx.notify();
            return;
        }
        if self.state.active_modal.is_some() {
            self.close_modal(cx);
            return;
        }
        if self.state.report_share_dialog_open {
            self.state.report_share_dialog_open = false;
            cx.notify();
            return;
        }
        if self.state.user_menu_open
            || self.state.families_menu_open
            || self.state.period_menu_open
            || self.state.money_filter_menu_open
            || self.state.report_period_menu_open
            || self.state.report_export_menu_open
        {
            self.state.user_menu_open = false;
            self.state.families_menu_open = false;
            self.state.period_menu_open = false;
            self.state.money_filter_menu_open = false;
            self.state.report_period_menu_open = false;
            self.state.report_export_menu_open = false;
            cx.notify();
            return;
        }
        if self.is_mobile_viewport && self.state.sidebar_open {
            self.state.sidebar_open = false;
            cx.notify();
            return;
        }
        match self.state.current_screen {
            Screen::Terms => self.close_terms_screen(cx),
            Screen::Notifications => {
                let target = self.state.close_notifications_screen();
                self.select_screen(target, cx);
            }
            Screen::Members if self.state.selected_member_id.is_some() => {
                self.close_member_detail(cx);
            }
            Screen::Transactions if self.state.selected_recurring_rule_id.is_some() => {
                self.close_recurring_detail(cx);
            }
            Screen::Settings => self.settings_go_back(cx),
            Screen::Auth
                if self.state.auth_phone_country_open
                    || self.state.auth_view_mode != AuthViewMode::Welcome =>
            {
                self.handle_auth_back(cx);
            }
            Screen::Onboarding
                if matches!(
                    self.state.onboarding_step,
                    OnboardingStep::CreateFamily | OnboardingStep::JoinFamily
                ) =>
            {
                self.state.onboarding_step = OnboardingStep::Choose;
                self.persist_navigation();
                cx.notify();
            }
            screen
                if !matches!(
                    screen,
                    Screen::Dashboard | Screen::Auth | Screen::Onboarding
                ) =>
            {
                self.select_screen(Screen::Dashboard, cx);
            }
            _ => {}
        }
    }

    #[cfg(all(target_os = "android", feature = "native"))]
    pub(crate) fn spawn_android_ui_listener(&self, cx: &mut Context<Self>) -> gpui_kit::Task<()> {
        let mut rx = crate::safe_area::platform::install_android_ui_channel();
        let mut notif_rx = crate::notifications_native::install_android_notification_channel();
        let mut sms_rx = crate::sms_capture::install_android_sms_channel();
        cx.spawn(async move |this, cx| {
            loop {
                tokio::select! {
                    maybe_sms = sms_rx.recv() => {
                        let Some(signal) = maybe_sms else { break; };
                        let keep_going = this
                            .update(cx, |this, cx| {
                                this.handle_android_sms_signal(signal, cx);
                            })
                            .is_ok();
                        if !keep_going {
                            break;
                        }
                    }
                    maybe_signal = rx.recv() => {
                        let Some(signal) = maybe_signal else { break; };
                        let keep_going = this
                            .update(cx, |this, cx| match signal {
                                crate::safe_area::AndroidUiSignal::Back => {
                                    this.handle_android_back(cx);
                                }
                                crate::safe_area::AndroidUiSignal::InsetsChanged => {
                                    let insets = crate::safe_area::platform::query_system_window_insets();
                                    this.state.update_safe_area(insets);
                                    cx.notify();
                                }
                            })
                            .is_ok();
                        if !keep_going {
                            break;
                        }
                    }
                    maybe_notif = notif_rx.recv() => {
                        let Some(signal) = maybe_notif else { break; };
                        let keep_going = this
                            .update(cx, |this, cx| {
                                this.handle_android_notification_signal(signal, cx);
                            })
                            .is_ok();
                        if !keep_going {
                            break;
                        }
                    }
                }
            }
        })
    }

    pub fn submit_entity_modal(&mut self, cx: &mut Context<Self>) {
        if self.state.is_busy {
            return;
        }
        let Some(modal) = self.state.active_modal.clone() else {
            return;
        };
        let locale = self.state.locale;
        let form = self.state.entity_form.clone();
        let scope = self.state.active_scope;
        let primary = form.primary_text.trim().to_string();
        let secondary = opt_non_empty(&form.secondary_text);

        match modal {
            ActiveModal::AddProject => {
                self.submit_create_project_modal(cx);
                return;
            }
            ActiveModal::EditProject { project_id } => {
                self.submit_edit_project_modal(project_id, cx);
                return;
            }
            ActiveModal::ConfirmDeleteProject { project_id, .. } => {
                self.delete_project_entry(project_id, cx);
                return;
            }
            ActiveModal::AllocateProject { project_id, .. } => {
                self.submit_allocate_project_modal(project_id, cx);
                return;
            }
            ActiveModal::AddRecurring => {
                self.submit_save_recurring_modal(None, cx);
                return;
            }
            ActiveModal::EditRecurring { rule_id } => {
                self.submit_save_recurring_modal(Some(rule_id), cx);
                return;
            }
            ActiveModal::PayRecurring { rule_id } => {
                self.submit_pay_recurring_modal(rule_id, cx);
                return;
            }
            ActiveModal::EditWallet { wallet_id } => {
                self.submit_update_wallet(wallet_id, Some(primary), None, cx);
                return;
            }
            ActiveModal::ViewTransaction { .. }
            | ActiveModal::ViewLoanPayment { .. }
            | ActiveModal::ViewProject { .. } => {
                self.close_modal(cx);
                return;
            }
            _ => {}
        }

        #[cfg(not(target_arch = "wasm32"))]
        let is_offline_now =
            self.state.auth_token.is_none() || self.state.sync_status == SyncStatus::Offline;

        #[cfg(not(target_arch = "wasm32"))]
        match modal {
            ActiveModal::AddWallet => {
                if !self.state.can_create_wallet() {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.wallets.admin_only_create_wallet),
                        true,
                    );
                    cx.notify();
                    return;
                }
                if primary.is_empty() {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.wallets.wallet_name_required),
                        true,
                    );
                    cx.notify();
                    return;
                }
                let custodian_id = if scope.is_family() {
                    Some(form.wallet_custodian_id.unwrap_or(self.state.user_id))
                } else {
                    Some(self.state.user_id)
                };
                let now = Utc::now();
                let draft_wallet = Wallet {
                    id: Uuid::new_v4(),
                    scope,
                    channel: form.wallet_channel,
                    name: primary.clone(),
                    account_number: secondary.clone(),
                    currency: "RWF".to_string(),
                    balance: Decimal::ZERO,
                    custodian_id,
                    is_active: true,
                    created_at: now,
                    updated_at: now,
                };
                if is_offline_now {
                    self.apply_create_wallet_offline(draft_wallet, cx);
                    return;
                }
                let req = CreateWalletRequest {
                    name: primary,
                    channel: form.wallet_channel,
                    currency: "RWF".to_string(),
                    account_number: secondary,
                    custodian_id,
                    scope: scope.as_str().to_string(),
                    family_id: scope.family_id(),
                };
                let client = self.api.client.clone();
                self.state.is_busy = true;
                cx.notify();
                let fut = self
                    .api
                    .run(async move { client.create_wallet(&req).await });
                cx.spawn(async move |this, cx| {
                    let res = fut.await;
                    let _ = this.update(cx, |this, cx| {
                        this.state.is_busy = false;
                        match res {
                            Ok(created_wallet) => {
                                this.insert_and_persist_wallet(&created_wallet);
                                this.state.active_modal = None;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.wallets.wallet_created),
                                    false,
                                );
                                cx.notify();
                                this.refresh_active_scope(cx);
                            }
                            Err(err) => {
                                if err.is_unauthorized() {
                                    this.handle_session_expired(cx);
                                    return;
                                }
                                if err.is_network_error() {
                                    this.state.sync_status = SyncStatus::Offline;
                                    this.apply_create_wallet_offline(draft_wallet, cx);
                                    return;
                                }
                                this.state.set_toast(err.user_message(locale), true);
                                cx.notify();
                            }
                        }
                    });
                })
                .detach();
            }
            ActiveModal::AddLoan => {
                if primary.is_empty() {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.loans.counterparty_required),
                        true,
                    );
                    cx.notify();
                    return;
                }
                let Ok(principal_amount) = parse_positive_amount(&form.amount_text) else {
                    self.state
                        .set_toast(umuryango_i18n::t(locale, |m| m.errors.invalid_amount), true);
                    cx.notify();
                    return;
                };
                let now = Utc::now();
                let draft_loan = Loan {
                    id: Uuid::new_v4(),
                    scope,
                    counterparty_name: primary.clone(),
                    principal_amount,
                    balance_remaining: principal_amount,
                    interest_rate: Decimal::ZERO,
                    due_date: None,
                    direction: form.loan_direction,
                    status: LoanStatus::Active,
                    notes: secondary.clone(),
                    created_at: now,
                    updated_at: now,
                };
                if is_offline_now {
                    self.apply_create_loan_offline(draft_loan, cx);
                    return;
                }
                let req = CreateLoanRequest {
                    scope: scope.as_str().to_string(),
                    family_id: scope.family_id(),
                    counterparty_name: primary,
                    principal_amount,
                    interest_rate: None,
                    due_date: None,
                    direction: form.loan_direction,
                    notes: secondary,
                };
                let client = self.api.client.clone();
                self.state.is_busy = true;
                cx.notify();
                let fut = self.api.run(async move { client.create_loan(&req).await });
                cx.spawn(async move |this, cx| {
                    let res = fut.await;
                    let _ = this.update(cx, |this, cx| {
                        this.state.is_busy = false;
                        match res {
                            Ok(loan) => {
                                this.state.loans.insert(0, loan.clone());
                                if let Some(db_lock) = this.db.as_ref().and_then(|d| d.lock().ok())
                                {
                                    let _ = CacheRepository::new(&db_lock).save_loan(&loan);
                                }
                                this.sync_android_local_reminders();
                                this.state.active_modal = None;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.loans.loan_created),
                                    false,
                                );
                                cx.notify();
                                this.refresh_active_scope(cx);
                            }
                            Err(err) if err.is_unauthorized() => this.handle_session_expired(cx),
                            Err(err) if err.is_network_error() => {
                                this.state.sync_status = SyncStatus::Offline;
                                this.apply_create_loan_offline(draft_loan, cx);
                            }
                            Err(err) => {
                                this.state.set_toast(err.user_message(locale), true);
                                cx.notify();
                            }
                        }
                    });
                })
                .detach();
            }
            ActiveModal::RepayLoan { loan_id, .. } => {
                let Ok(amount) = parse_positive_amount(&form.amount_text) else {
                    self.state
                        .set_toast(umuryango_i18n::t(locale, |m| m.errors.invalid_amount), true);
                    cx.notify();
                    return;
                };
                if is_offline_now {
                    self.apply_repay_loan_offline(loan_id, amount, cx);
                    return;
                }
                let client = self.api.client.clone();
                self.state.is_busy = true;
                cx.notify();
                let fut = self
                    .api
                    .run(async move { client.repay_loan(loan_id, amount).await });
                cx.spawn(async move |this, cx| {
                    let res = fut.await;
                    let _ = this.update(cx, |this, cx| {
                        this.state.is_busy = false;
                        match res {
                            Ok(_) => {
                                this.state.loan_payments.push(
                                    crate::state_types::LoanPaymentRecord {
                                        id: Uuid::new_v4(),
                                        loan_id,
                                        amount,
                                        paid_at: chrono::Utc::now(),
                                        actor_name: this.state.user_name.clone(),
                                    },
                                );
                                this.state.active_modal = None;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.loans.repayment_recorded),
                                    false,
                                );
                                cx.notify();
                                this.refresh_active_scope(cx);
                            }
                            Err(err) if err.is_unauthorized() => this.handle_session_expired(cx),
                            Err(err) if err.is_network_error() => {
                                this.state.sync_status = SyncStatus::Offline;
                                this.apply_repay_loan_offline(loan_id, amount, cx);
                            }
                            Err(err) => {
                                this.state.set_toast(err.user_message(locale), true);
                                cx.notify();
                            }
                        }
                    });
                })
                .detach();
            }
            ActiveModal::AddPlan => {
                if primary.is_empty() {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.future_plans.title_required),
                        true,
                    );
                    cx.notify();
                    return;
                }
                let Ok(estimated_cost) = parse_positive_amount(&form.amount_text) else {
                    self.state
                        .set_toast(umuryango_i18n::t(locale, |m| m.errors.invalid_amount), true);
                    cx.notify();
                    return;
                };
                let now = Utc::now();
                let draft_plan = FuturePlan {
                    id: Uuid::new_v4(),
                    scope,
                    title: primary.clone(),
                    description: secondary.clone(),
                    estimated_cost,
                    target_date: None,
                    is_achieved: false,
                    created_at: now,
                    updated_at: now,
                };
                if is_offline_now {
                    self.apply_create_plan_offline(draft_plan, cx);
                    return;
                }
                let req = CreatePlanRequest {
                    scope: scope.as_str().to_string(),
                    family_id: scope.family_id(),
                    title: primary,
                    description: secondary,
                    estimated_cost,
                    target_date: None,
                };
                let client = self.api.client.clone();
                self.state.is_busy = true;
                cx.notify();
                let fut = self.api.run(async move { client.create_plan(&req).await });
                cx.spawn(async move |this, cx| {
                    let res = fut.await;
                    let _ = this.update(cx, |this, cx| {
                        this.state.is_busy = false;
                        match res {
                            Ok(plan) => {
                                this.state.future_plans.insert(0, plan.clone());
                                if let Some(db_lock) = this.db.as_ref().and_then(|d| d.lock().ok())
                                {
                                    let _ = CacheRepository::new(&db_lock).save_future_plan(&plan);
                                }
                                this.state.active_modal = None;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.future_plans.plan_created),
                                    false,
                                );
                                cx.notify();
                                this.refresh_active_scope(cx);
                            }
                            Err(err) if err.is_unauthorized() => this.handle_session_expired(cx),
                            Err(err) if err.is_network_error() => {
                                this.state.sync_status = SyncStatus::Offline;
                                this.apply_create_plan_offline(draft_plan, cx);
                            }
                            Err(err) => {
                                this.state.set_toast(err.user_message(locale), true);
                                cx.notify();
                            }
                        }
                    });
                })
                .detach();
            }
            ActiveModal::AllocatePlan { plan_id, .. } => {
                let Ok(amount) = parse_positive_amount(&form.amount_text) else {
                    self.state
                        .set_toast(umuryango_i18n::t(locale, |m| m.errors.invalid_amount), true);
                    cx.notify();
                    return;
                };
                if is_offline_now {
                    self.apply_allocate_plan_offline(plan_id, amount, cx);
                    return;
                }
                let client = self.api.client.clone();
                self.state.is_busy = true;
                cx.notify();
                let fut = self
                    .api
                    .run(async move { client.allocate_plan(plan_id, amount).await });
                cx.spawn(async move |this, cx| {
                    let res = fut.await;
                    let _ = this.update(cx, |this, cx| {
                        this.state.is_busy = false;
                        match res {
                            Ok(_) => {
                                this.state.active_modal = None;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.future_plans.funds_allocated),
                                    false,
                                );
                                cx.notify();
                                this.refresh_active_scope(cx);
                            }
                            Err(err) if err.is_unauthorized() => this.handle_session_expired(cx),
                            Err(err) if err.is_network_error() => {
                                this.state.sync_status = SyncStatus::Offline;
                                this.apply_allocate_plan_offline(plan_id, amount, cx);
                            }
                            Err(err) => {
                                this.state.set_toast(err.user_message(locale), true);
                                cx.notify();
                            }
                        }
                    });
                })
                .detach();
            }
            ActiveModal::InviteMember => {
                let Some(family_id) = scope.family_id() else {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.members.no_family_selected),
                        true,
                    );
                    cx.notify();
                    return;
                };
                let phone = match normalize_rw_phone_input(&primary) {
                    Ok(p) => p,
                    Err("auth.phone_required") => {
                        self.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.members.phone_required),
                            true,
                        );
                        cx.notify();
                        return;
                    }
                    Err(key) => {
                        self.state
                            .set_toast(umuryango_i18n::t_dyn(locale, key), true);
                        cx.notify();
                        return;
                    }
                };
                let client = self.api.client.clone();
                self.run_modal_mutation(
                    "members.invite_sent",
                    self.api.run(async move {
                        client
                            .invite_family_member(family_id, &phone, FamilyRole::Member)
                            .await
                    }),
                    cx,
                );
            }
            ActiveModal::AddProject
            | ActiveModal::EditProject { .. }
            | ActiveModal::ConfirmDeleteProject { .. }
            | ActiveModal::AllocateProject { .. }
            | ActiveModal::EditWallet { .. }
            | ActiveModal::AddRecurring
            | ActiveModal::EditRecurring { .. }
            | ActiveModal::PayRecurring { .. }
            | ActiveModal::ViewTransaction { .. }
            | ActiveModal::ViewLoanPayment { .. }
            | ActiveModal::ViewProject { .. }
            | ActiveModal::ViewWallet { .. } => {
                unreachable!("handled above")
            }
        }

        #[cfg(target_arch = "wasm32")]
        {
            let _ = (modal, primary, secondary, scope, form);
            self.state.set_toast(
                umuryango_i18n::t(locale, |m| m.errors.network_offline),
                true,
            );
            cx.notify();
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn run_modal_mutation<F>(&mut self, success_key: &'static str, fut: F, cx: &mut Context<Self>)
    where
        F: std::future::Future<Output = Result<(), umuryango_api_client::ApiClientError>>
            + Send
            + 'static,
    {
        let locale = self.state.locale;
        self.state.is_busy = true;
        cx.notify();

        cx.spawn(async move |this, cx| {
            let res = fut.await;
            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(()) => {
                        this.state.active_modal = None;
                        this.state
                            .set_toast(umuryango_i18n::t_dyn(locale, success_key), false);
                        cx.notify();
                        this.refresh_active_scope(cx);
                    }
                    Err(err) => {
                        if err.is_unauthorized() {
                            this.handle_session_expired(cx);
                            return;
                        }
                        if err.is_network_error() {
                            this.state.sync_status = SyncStatus::Offline;
                        }
                        this.state.set_toast(err.user_message(locale), true);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub fn handle_update_member_role(
        &mut self,
        member_id: Uuid,
        next_role: FamilyRole,
        cx: &mut Context<Self>,
    ) {
        let locale = self.state.locale;
        let Some(family_id) = self.state.active_scope.family_id() else {
            return;
        };

        #[cfg(not(target_arch = "wasm32"))]
        {
            let client = self.api.client.clone();
            let fut = self.api.run(async move {
                client
                    .update_member_role(family_id, member_id, next_role)
                    .await
            });
            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| match res {
                    Ok(()) => {
                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.members.role_updated),
                            false,
                        );
                        cx.notify();
                        this.refresh_active_scope(cx);
                    }
                    Err(err) => {
                        if err.is_unauthorized() {
                            this.handle_session_expired(cx);
                            return;
                        }
                        this.state.set_toast(err.user_message(locale), true);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (family_id, member_id, next_role);
            self.state.set_toast(
                umuryango_i18n::t(locale, |m| m.errors.network_offline),
                true,
            );
            cx.notify();
        }
    }

    pub fn toggle_member_permission(
        &mut self,
        member_user_id: Uuid,
        member_role: FamilyRole,
        perm_key: &'static str,
        next: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(family_id) = self.state.active_scope.family_id() else {
            return;
        };
        if !self.state.is_family_admin() {
            return;
        }
        let mut perms = self
            .state
            .permissions_for_member(family_id, member_user_id, member_role);
        match perm_key {
            "income" => perms.can_view_income = next,
            "expenses" => perms.can_view_expenses = next,
            "loans" => perms.can_view_loans = next,
            "plans" => perms.can_view_plans = next,
            "reports" => perms.can_view_reports = next,
            "transact" => perms.can_transact = next,
            _ => {}
        }
        self.state
            .member_permissions
            .insert((family_id, member_user_id), perms);
        if let Some(ref db_arc) = self.db
            && let Ok(db) = db_arc.lock()
        {
            self.state.save_settings_to_db(&db);
        }
        self.state.set_toast(
            umuryango_i18n::t(self.state.locale, |m| m.members.permissions_updated_toast),
            false,
        );
        cx.notify();
    }

    pub fn toggle_member_disabled(&mut self, member_user_id: Uuid, cx: &mut Context<Self>) {
        let Some(family_id) = self.state.active_scope.family_id() else {
            return;
        };
        if !self.state.is_family_admin() || member_user_id == self.state.user_id {
            return;
        }
        let key = (family_id, member_user_id);
        let now_disabled = if self.state.disabled_member_ids.contains(&key) {
            self.state.disabled_member_ids.remove(&key);
            false
        } else {
            self.state.disabled_member_ids.insert(key);
            true
        };
        let toast_key = if now_disabled {
            "members.member_disabled_toast"
        } else {
            "members.member_enabled_toast"
        };
        if let Some(ref db_arc) = self.db
            && let Ok(db) = db_arc.lock()
        {
            self.state.save_settings_to_db(&db);
        }
        self.state
            .set_toast(umuryango_i18n::t_dyn(self.state.locale, toast_key), false);
        cx.notify();
    }

    pub fn remove_member_from_detail(
        &mut self,
        member_id: Uuid,
        member_user_id: Uuid,
        cx: &mut Context<Self>,
    ) {
        let Some(family_id) = self.state.active_scope.family_id() else {
            return;
        };
        if !self.state.is_family_admin() || member_user_id == self.state.user_id {
            return;
        }
        self.state
            .family_members
            .retain(|m| m.user_id != member_user_id);
        self.close_member_detail(cx);
        self.remove_settings_member(family_id, member_id, cx);
    }

    pub fn handle_create_magic_link(&mut self, cx: &mut Context<Self>) {
        let locale = self.state.locale;
        let Some(family_id) = self.state.active_scope.family_id() else {
            self.state.set_toast(
                umuryango_i18n::t(locale, |m| m.report.family_required_for_link),
                true,
            );
            cx.notify();
            return;
        };

        #[cfg(not(target_arch = "wasm32"))]
        {
            let client = self.api.client.clone();
            let fut = self
                .api
                .run(async move { client.create_share_link(family_id, locale, 7).await });

            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| match res {
                    Ok(link) => {
                        this.state.last_report_share_url = Some(link.share_url.clone());
                        let feedback = umuryango_i18n::t(locale, |m| m.report.link_copied);
                        this.copy_to_clipboard(link.share_url, feedback, cx);
                    }
                    Err(err) => {
                        if err.is_unauthorized() {
                            this.handle_session_expired(cx);
                            return;
                        }
                        this.state.set_toast(err.user_message(locale), true);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Some(token) = self.state.auth_token.clone() else {
                self.state
                    .set_toast(umuryango_i18n::t(locale, |m| m.auth.session_expired), true);
                cx.notify();
                return;
            };
            let url = format!(
                "{}/api/v1/reports/share",
                self.state.api_base_url.trim_end_matches('/')
            );
            let body = serde_json::json!({
                "family_id": family_id,
                "locale": locale,
                "valid_days": 7
            })
            .to_string();

            #[derive(serde::Deserialize)]
            struct WebShareLinkResponse {
                share_url: String,
            }

            cx.spawn(async move |this, cx| {
                let res = crate::web_platform::web_fetch_json::<WebShareLinkResponse>(
                    "POST",
                    &url,
                    Some(&body),
                    Some(&token),
                    locale,
                )
                .await;
                let _ = this.update(cx, |this, cx| match res {
                    Ok(link) => {
                        this.state.last_report_share_url = Some(link.share_url.clone());
                        let feedback = umuryango_i18n::t(locale, |m| m.report.link_copied);
                        this.copy_to_clipboard(link.share_url, feedback, cx);
                    }
                    Err((status, msg)) => {
                        if status == 401 {
                            this.handle_session_expired(cx);
                            return;
                        }
                        this.state.set_toast(msg, true);
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }

    pub fn submit_update_wallet(
        &mut self,
        wallet_id: Uuid,
        name: Option<String>,
        is_active: Option<bool>,
        cx: &mut Context<Self>,
    ) {
        let locale = self.state.locale;
        if !self.state.can_create_wallet() {
            self.state.set_toast(
                umuryango_i18n::t_dyn(locale, "wallets.admin_only_manage_wallet"),
                true,
            );
            cx.notify();
            return;
        }
        let cleaned_name = match name {
            Some(raw) => {
                let trimmed = raw.trim().to_string();
                if trimmed.is_empty() {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.wallets.wallet_name_required),
                        true,
                    );
                    cx.notify();
                    return;
                }
                Some(trimmed)
            }
            None => None,
        };

        #[cfg(not(target_arch = "wasm32"))]
        let is_offline_now =
            self.state.auth_token.is_none() || self.state.sync_status == SyncStatus::Offline;

        #[cfg(not(target_arch = "wasm32"))]
        if !is_offline_now {
            let req = UpdateWalletRequest {
                name: cleaned_name.clone(),
                is_active,
            };
            let client = self.api.client.clone();
            self.state.is_busy = true;
            cx.notify();
            let fut = self
                .api
                .run(async move { client.update_wallet(wallet_id, &req).await });
            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| {
                    this.state.is_busy = false;
                    match res {
                        Ok(updated) => {
                            this.apply_wallet_update_locally(&updated);
                            this.state.active_modal = None;
                            let msg = if !updated.is_active {
                                umuryango_i18n::t_dyn(locale, "wallets.wallet_disabled")
                            } else if is_active == Some(true) {
                                umuryango_i18n::t_dyn(locale, "wallets.wallet_enabled")
                            } else {
                                umuryango_i18n::t_dyn(locale, "wallets.wallet_updated")
                            };
                            this.state.set_toast(msg, false);
                            cx.notify();
                            this.refresh_active_scope(cx);
                        }
                        Err(err) => {
                            if err.is_unauthorized() {
                                this.handle_session_expired(cx);
                                return;
                            }
                            this.state.set_toast(err.user_message(locale), true);
                            cx.notify();
                        }
                    }
                });
            })
            .detach();
            return;
        }

        if let Some(mut wallet) = self
            .state
            .wallets
            .iter()
            .find(|w| w.id == wallet_id)
            .cloned()
        {
            if let Some(next_name) = cleaned_name {
                wallet.name = next_name;
            }
            if let Some(active) = is_active {
                wallet.is_active = active;
            }
            wallet.updated_at = Utc::now();
            self.apply_wallet_update_locally(&wallet);
            self.state.active_modal = None;
            let msg = if !wallet.is_active {
                umuryango_i18n::t_dyn(locale, "wallets.wallet_disabled")
            } else if is_active == Some(true) {
                umuryango_i18n::t_dyn(locale, "wallets.wallet_enabled")
            } else {
                umuryango_i18n::t_dyn(locale, "wallets.wallet_updated")
            };
            self.state.set_toast(msg, false);
            cx.notify();
        }
    }

    fn apply_wallet_update_locally(&mut self, updated: &Wallet) {
        if !updated.is_active {
            self.state.wallets.retain(|w| w.id != updated.id);
            if self.state.selected_wallet_id == Some(updated.id) {
                self.state.selected_wallet_id = None;
            }
        } else {
            #[cfg(not(target_arch = "wasm32"))]
            self.insert_and_persist_wallet(updated);
            #[cfg(target_arch = "wasm32")]
            if let Some(slot) = self.state.wallets.iter_mut().find(|w| w.id == updated.id) {
                *slot = updated.clone();
            } else {
                self.state.wallets.push(updated.clone());
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(db_lock) = self.db.as_ref().and_then(|d| d.lock().ok()) {
            let repo = CacheRepository::new(&db_lock);
            let _ = repo.upsert_wallet(updated);
        }
    }
}

fn opt_non_empty(s: &str) -> Option<String> {
    let trimmed = s.trim();
    if trimmed.is_empty() {
        None
    } else {
        Some(trimmed.to_string())
    }
}

#[cfg_attr(target_arch = "wasm32", allow(dead_code))]
fn parse_positive_amount(raw: &str) -> Result<Decimal, ()> {
    let cleaned = raw.trim().replace([',', ' '], "");
    let dec = Decimal::from_str(&cleaned).map_err(|_| ())?;
    if dec > Decimal::ZERO {
        Ok(dec)
    } else {
        Err(())
    }
}
