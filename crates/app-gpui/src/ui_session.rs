//! Restores the in-page UI session across app restarts: active tabs, filters,
//! open dialogs, detail views, and unsaved text drafts.
//!
//! The snapshot is serialized as JSON into SQLite `app_config` under
//! [`UI_SESSION_KEY`], autosaved every [`AUTOSAVE_INTERVAL_MS`] when it changes
//! and flushed on app quit. Passwords are never persisted.

#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

use gpui_kit::{Context, Window};
use serde::{Deserialize, Serialize};
use umuryango_core_domain::models::CategoryKind;
use uuid::Uuid;

use crate::RootView;
use crate::common::set_money_input_value;
use crate::components::quick_entry::QuickEntryMode;
use crate::state::{AppState, AuthViewMode};
use crate::state_types::{
    ActiveModal, CashFlowSubTab, CommitSubTab, DashboardTxFilter, MemberTxFilter,
    MoneyCashflowFilter, MoneyLoanFilter, MoneyRecurringFilter, MoneyTab, ProjectsFilter,
    ReportPeriod, SettingsSubpage,
};

pub(crate) const UI_SESSION_KEY: &str = "ui.session_snapshot";
const AUTOSAVE_INTERVAL_MS: u64 = 1200;

/// Tabs, filters, and detail selections inside authenticated screens.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct ViewSnapshot {
    pub money_tab: MoneyTab,
    pub cashflow_sub_tab: CashFlowSubTab,
    pub commit_sub_tab: CommitSubTab,
    pub projects_filter: ProjectsFilter,
    pub money_cashflow_filter: MoneyCashflowFilter,
    pub money_loan_filter: MoneyLoanFilter,
    pub money_recurring_filter: MoneyRecurringFilter,
    pub dashboard_tx_filter: DashboardTxFilter,
    pub member_tx_filter: MemberTxFilter,
    pub report_period: ReportPeriod,
    pub settings_subpage: SettingsSubpage,
    pub settings_family_setup_tab: usize,
    pub notifications_unread_only: bool,
    pub selected_loan_id: Option<Uuid>,
    pub selected_project_id: Option<Uuid>,
    pub selected_event_id: Option<Uuid>,
    pub selected_wallet_id: Option<Uuid>,
    pub selected_recurring_rule_id: Option<Uuid>,
    pub selected_member_id: Option<Uuid>,
    pub money_cashflow_search: String,
    pub money_loans_search: String,
    pub money_handovers_search: String,
    pub money_recurring_search: String,
}

/// Open dialogs plus the text typed inside them.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct DialogSnapshot {
    pub show_quick_entry: bool,
    pub quick_entry_mode: Option<QuickEntryMode>,
    pub quick_entry_locked_mode: bool,
    pub quick_entry_amount: String,
    pub quick_entry_description: String,
    pub quick_entry_paid_to: String,
    pub quick_entry_category: String,
    pub active_modal: Option<ActiveModal>,
    pub entity_primary_text: String,
    pub entity_secondary_text: String,
    pub entity_amount_text: String,
    pub active_category_dialog: Option<String>,
    pub editing_category_id: Option<Uuid>,
    pub category_form_kind: Option<CategoryKind>,
    pub category_form_name: String,
    pub settings_family_setup_open: bool,
    pub report_share_dialog_open: bool,
}

/// Pre-auth drafts (Welcome / Login / Register). Passwords are intentionally excluded.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct AuthDraftSnapshot {
    pub register_step: u8,
    pub full_name: String,
    pub phone: String,
    pub country_iso: String,
    pub country_code: String,
    pub gender: String,
    pub birth_day: Option<u32>,
    pub birth_month: Option<u32>,
    pub birth_year: Option<i32>,
    pub terms_accepted: bool,
    pub theme_dialog_open: bool,
    pub country_picker_open: bool,
}

/// Onboarding drafts (family name, member phones, join code).
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct OnboardingDraftSnapshot {
    pub family_name: String,
    pub phone_draft: String,
    pub member_phones: Vec<String>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct UiSessionSnapshot {
    pub view: ViewSnapshot,
    pub dialogs: DialogSnapshot,
    pub auth: AuthDraftSnapshot,
    pub onboarding: OnboardingDraftSnapshot,
}

impl UiSessionSnapshot {
    pub fn capture(state: &AppState, quick: &crate::components::QuickEntryForm) -> Self {
        Self {
            view: ViewSnapshot {
                money_tab: state.money_tab,
                cashflow_sub_tab: state.cashflow_sub_tab,
                commit_sub_tab: state.commit_sub_tab,
                projects_filter: state.projects_filter,
                money_cashflow_filter: state.money_cashflow_filter,
                money_loan_filter: state.money_loan_filter,
                money_recurring_filter: state.money_recurring_filter,
                dashboard_tx_filter: state.dashboard_tx_filter,
                member_tx_filter: state.member_detail_tx_filter,
                report_period: state.report_period,
                settings_subpage: state.settings_subpage,
                settings_family_setup_tab: state.settings_family_setup_tab,
                notifications_unread_only: state.notifications_unread_only,
                selected_loan_id: state.selected_loan_id,
                selected_project_id: state.selected_project_id,
                selected_event_id: state.selected_event_id,
                selected_wallet_id: state.selected_wallet_id,
                selected_recurring_rule_id: state.selected_recurring_rule_id,
                selected_member_id: state.selected_member_id,
                money_cashflow_search: state.money_cashflow_search.clone(),
                money_loans_search: state.money_loans_search.clone(),
                money_handovers_search: state.money_handovers_search.clone(),
                money_recurring_search: state.money_recurring_search.clone(),
            },
            dialogs: DialogSnapshot {
                show_quick_entry: state.show_quick_entry,
                quick_entry_mode: state.show_quick_entry.then_some(quick.mode),
                quick_entry_locked_mode: quick.locked_mode,
                quick_entry_amount: quick.amount_input.clone(),
                quick_entry_description: quick.description.clone(),
                quick_entry_paid_to: quick.paid_to.clone(),
                quick_entry_category: quick.category.clone(),
                active_modal: state.active_modal.clone(),
                entity_primary_text: state.entity_form.primary_text.clone(),
                entity_secondary_text: state.entity_form.secondary_text.clone(),
                entity_amount_text: state.entity_form.amount_text.clone(),
                active_category_dialog: state.active_category_dialog.clone(),
                editing_category_id: state.editing_category_id,
                category_form_kind: Some(state.category_form_kind),
                category_form_name: state.category_form_name.clone(),
                settings_family_setup_open: state.settings_family_setup_open,
                report_share_dialog_open: state.report_share_dialog_open,
            },
            auth: AuthDraftSnapshot {
                register_step: state.auth_register_step,
                full_name: state.auth_full_name.clone(),
                phone: state.auth_phone.clone(),
                country_iso: state.auth_phone_country_iso.clone(),
                country_code: state.auth_phone_country_code.clone(),
                gender: state.auth_gender.clone(),
                birth_day: state.auth_birth_day,
                birth_month: state.auth_birth_month,
                birth_year: state.auth_birth_year,
                terms_accepted: state.auth_terms_accepted,
                theme_dialog_open: state.auth_theme_dialog_open,
                country_picker_open: state.auth_phone_country_open,
            },
            onboarding: OnboardingDraftSnapshot {
                family_name: state.onboarding_family_name.clone(),
                phone_draft: state.onboarding_phone_draft.clone(),
                member_phones: state.onboarding_member_phones.clone(),
            },
        }
    }

    /// Applies state-level fields. Authenticated-only UI is restored only for an
    /// authenticated session; pre-auth drafts only while signed out.
    pub fn apply_to_state(&self, state: &mut AppState) {
        if state.is_authenticated && state.current_screen.requires_auth() {
            let v = &self.view;
            state.money_tab = v.money_tab;
            state.cashflow_sub_tab = v.cashflow_sub_tab;
            state.commit_sub_tab = v.commit_sub_tab;
            state.projects_filter = v.projects_filter;
            state.money_cashflow_filter = v.money_cashflow_filter;
            state.money_loan_filter = v.money_loan_filter;
            state.money_recurring_filter = v.money_recurring_filter;
            state.dashboard_tx_filter = v.dashboard_tx_filter;
            state.member_detail_tx_filter = v.member_tx_filter;
            state.report_period = v.report_period;
            state.settings_subpage = v.settings_subpage;
            state.settings_family_setup_tab = v.settings_family_setup_tab;
            state.notifications_unread_only = v.notifications_unread_only;
            state.selected_loan_id = v.selected_loan_id;
            state.selected_project_id = v.selected_project_id;
            state.selected_event_id = v.selected_event_id;
            state.selected_wallet_id = v.selected_wallet_id;
            state.selected_recurring_rule_id = v.selected_recurring_rule_id;
            state.selected_member_id = v.selected_member_id;
            state.money_cashflow_search = v.money_cashflow_search.clone();
            state.money_loans_search = v.money_loans_search.clone();
            state.money_handovers_search = v.money_handovers_search.clone();
            state.money_recurring_search = v.money_recurring_search.clone();

            let d = &self.dialogs;
            state.show_quick_entry = d.show_quick_entry;
            state.active_modal = d.active_modal.clone();
            state.entity_form.primary_text = d.entity_primary_text.clone();
            state.entity_form.secondary_text = d.entity_secondary_text.clone();
            state.entity_form.amount_text = d.entity_amount_text.clone();
            state.active_category_dialog = d.active_category_dialog.clone();
            state.editing_category_id = d.editing_category_id;
            if let Some(kind) = d.category_form_kind {
                state.category_form_kind = kind;
            }
            state.category_form_name = d.category_form_name.clone();
            state.settings_family_setup_open = d.settings_family_setup_open;
            state.report_share_dialog_open = d.report_share_dialog_open;

            let o = &self.onboarding;
            state.onboarding_family_name = o.family_name.clone();
            state.onboarding_phone_draft = o.phone_draft.clone();
            state.onboarding_member_phones = o.member_phones.clone();
            return;
        }

        if state.is_authenticated {
            return;
        }
        let a = &self.auth;
        if state.auth_view_mode == AuthViewMode::Register {
            state.auth_register_step = a.register_step.clamp(1, 3);
        }
        state.auth_full_name = a.full_name.clone();
        state.auth_phone = a.phone.clone();
        if !a.country_iso.is_empty() && !a.country_code.is_empty() {
            state.auth_phone_country_iso = a.country_iso.clone();
            state.auth_phone_country_code = a.country_code.clone();
        }
        if !a.gender.is_empty() {
            state.auth_gender = a.gender.clone();
        }
        state.auth_birth_day = a.birth_day;
        state.auth_birth_month = a.birth_month;
        state.auth_birth_year = a.birth_year;
        state.auth_terms_accepted = a.terms_accepted;
        state.auth_theme_dialog_open = a.theme_dialog_open;
        state.auth_phone_country_open = a.country_picker_open;
    }
}

impl RootView {
    fn ui_session_json(&self) -> String {
        serde_json::to_string(&UiSessionSnapshot::capture(
            &self.state,
            &self.quick_entry_form,
        ))
        .unwrap_or_default()
    }

    /// Writes the current UI session snapshot immediately.
    pub(crate) fn save_ui_session_now(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref db) = self.db
            && let Ok(locked) = db.lock()
        {
            let _ = locked.set_config(UI_SESSION_KEY, &self.ui_session_json());
        }
    }

    /// Clears the stored snapshot (used on logout so drafts never leak across accounts).
    pub(crate) fn clear_ui_session(&self) {
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref db) = self.db
            && let Ok(locked) = db.lock()
        {
            let _ = locked.set_config(UI_SESSION_KEY, "");
        }
    }

    /// Restores the saved snapshot into state, the quick entry form, and every
    /// text input entity, then starts the background autosave loop.
    pub(crate) fn restore_ui_session(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        #[cfg(not(target_arch = "wasm32"))]
        {
            let snapshot = self
                .db
                .as_ref()
                .and_then(|db| db.lock().ok())
                .and_then(|locked| locked.get_config(UI_SESSION_KEY).ok().flatten())
                .filter(|raw| !raw.trim().is_empty())
                .and_then(|raw| serde_json::from_str::<UiSessionSnapshot>(&raw).ok());

            if let Some(snap) = snapshot {
                snap.apply_to_state(&mut self.state);
                self.apply_snapshot_to_inputs(&snap, window, cx);
            }
            self.start_ui_session_autosave(cx);
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = (window, cx);
        }
    }

    fn apply_snapshot_to_inputs(
        &mut self,
        snap: &UiSessionSnapshot,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.is_authenticated {
            if !self.state.current_screen.requires_auth() {
                return;
            }
            let d = &snap.dialogs;
            if d.show_quick_entry {
                if let Some(mode) = d.quick_entry_mode {
                    self.quick_entry_form.mode = mode;
                }
                self.quick_entry_form.locked_mode = d.quick_entry_locked_mode;
                self.quick_entry_form.category = d.quick_entry_category.clone();
                self.quick_entry_inputs
                    .set_amount(&d.quick_entry_amount, window, cx);
                self.quick_entry_inputs
                    .set_description(&d.quick_entry_description, window, cx);
                self.quick_entry_inputs
                    .set_paid_to(&d.quick_entry_paid_to, window, cx);
                self.quick_entry_form.amount_input = d.quick_entry_amount.clone();
                self.quick_entry_form.description = d.quick_entry_description.clone();
                self.quick_entry_form.paid_to = d.quick_entry_paid_to.clone();
            }
            if d.active_modal.is_some() {
                let inputs = &self.entity_modal_inputs;
                set_text(&inputs.primary, &d.entity_primary_text, window, cx);
                set_text(&inputs.secondary, &d.entity_secondary_text, window, cx);
                let desc = d.entity_secondary_text.clone();
                inputs
                    .description
                    .update(cx, |input, cx| input.set_value(desc, window, cx));
                set_money_input_value(&inputs.amount, &d.entity_amount_text, window, cx);
            }
            if d.active_category_dialog.is_some() {
                set_text(
                    &self.money_category_inputs.name,
                    &d.category_form_name,
                    window,
                    cx,
                );
            }
            let v = &snap.view;
            set_text(
                &self.money_inputs.cashflow_search,
                &v.money_cashflow_search,
                window,
                cx,
            );
            set_text(
                &self.money_inputs.loans_search,
                &v.money_loans_search,
                window,
                cx,
            );
            set_text(
                &self.money_inputs.handovers_search,
                &v.money_handovers_search,
                window,
                cx,
            );
            set_text(
                &self.money_inputs.recurring_search,
                &v.money_recurring_search,
                window,
                cx,
            );
            set_text(
                &self.onboarding_inputs.family_name,
                &snap.onboarding.family_name,
                window,
                cx,
            );
            set_text(
                &self.onboarding_inputs.member_phone,
                &snap.onboarding.phone_draft,
                window,
                cx,
            );
            return;
        }

        let a = &snap.auth;
        set_text(&self.auth_inputs.full_name, &a.full_name, window, cx);
        set_text(&self.auth_inputs.phone, &a.phone, window, cx);
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn start_ui_session_autosave(&self, cx: &mut Context<Self>) {
        let Some(db) = self.db.clone() else {
            return;
        };
        let initial = self.ui_session_json();
        cx.spawn(async move |this, cx| {
            let mut last_saved = initial;
            loop {
                cx.background_executor()
                    .timer(Duration::from_millis(AUTOSAVE_INTERVAL_MS))
                    .await;
                let Ok(json) = this.update(cx, |view, _| view.ui_session_json()) else {
                    break;
                };
                if json != last_saved {
                    if let Ok(locked) = db.lock() {
                        let _ = locked.set_config(UI_SESSION_KEY, &json);
                    }
                    last_saved = json;
                }
            }
        })
        .detach();

        cx.on_app_quit(|this, _cx| {
            this.save_ui_session_now();
            async {}
        })
        .detach();
    }
}

fn set_text(
    input: &gpui_kit::Entity<gpui_kit::component::input::InputState>,
    value: &str,
    window: &mut Window,
    cx: &mut Context<RootView>,
) {
    if value.is_empty() {
        return;
    }
    let text = value.to_string();
    input.update(cx, |state, cx| state.set_value(text, window, cx));
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::components::QuickEntryForm;
    use crate::state::Screen;

    #[test]
    fn snapshot_roundtrips_through_json() {
        let mut state = AppState::default();
        state.money_tab = MoneyTab::default();
        state.money_cashflow_search = "rent".to_string();
        state.auth_full_name = "Alice".to_string();
        state.auth_password = "Secret#123".to_string();
        let quick = QuickEntryForm::default();

        let snap = UiSessionSnapshot::capture(&state, &quick);
        let json = serde_json::to_string(&snap).expect("serialize");
        assert!(
            !json.contains("Secret#123"),
            "passwords must never be persisted"
        );
        let back: UiSessionSnapshot = serde_json::from_str(&json).expect("deserialize");
        assert_eq!(back, snap);
    }

    #[test]
    fn signed_out_restore_applies_auth_drafts_only() {
        let mut first = AppState::default();
        first.auth_full_name = "Bruno".to_string();
        first.auth_phone = "788000000".to_string();
        first.money_cashflow_search = "should-not-restore".to_string();
        let snap = UiSessionSnapshot::capture(&first, &QuickEntryForm::default());

        let mut reopened = AppState::default();
        reopened.current_screen = Screen::Auth;
        snap.apply_to_state(&mut reopened);
        assert_eq!(reopened.auth_full_name, "Bruno");
        assert_eq!(reopened.auth_phone, "788000000");
        assert!(reopened.money_cashflow_search.is_empty());
    }

    #[test]
    fn authenticated_restore_reopens_dialogs_and_tabs() {
        let mut first = AppState::default();
        first.is_authenticated = true;
        first.current_screen = Screen::Transactions;
        first.show_quick_entry = true;
        first.active_modal = Some(ActiveModal::AddWallet);
        first.entity_form.primary_text = "Savings".to_string();
        first.money_loans_search = "uncle".to_string();
        let snap = UiSessionSnapshot::capture(&first, &QuickEntryForm::default());

        let mut reopened = AppState::default();
        reopened.is_authenticated = true;
        reopened.current_screen = Screen::Transactions;
        snap.apply_to_state(&mut reopened);
        assert!(reopened.show_quick_entry);
        assert_eq!(reopened.active_modal, Some(ActiveModal::AddWallet));
        assert_eq!(reopened.entity_form.primary_text, "Savings");
        assert_eq!(reopened.money_loans_search, "uncle");
    }
}
