//! Bidirectional URL routing between `AppState` and `/app/...` browser paths on `wasm32`.
//!
//! Pure formatting (`url_for_state`) and parsing (`apply_url_to_state`) compile on all
//! targets so route mappings are covered by native unit tests.

use uuid::Uuid;

use crate::state::AppState;
use crate::state_types::{
    AuthViewMode, CashFlowSubTab, CommitSubTab, MoneyTab, OnboardingStep, ProjectsFilter, Screen,
    SettingsSubpage,
};

/// Computes the canonical `/app/...` browser pathname for the current `AppState`.
pub fn url_for_state(state: &AppState) -> String {
    match state.current_screen {
        Screen::Auth => match state.auth_view_mode {
            AuthViewMode::Welcome => "/app".to_string(),
            AuthViewMode::Login => "/app/login".to_string(),
            AuthViewMode::Register => "/app/register".to_string(),
        },
        Screen::Terms => "/app/terms".to_string(),
        Screen::Onboarding => match state.onboarding_step {
            OnboardingStep::Choose => "/app/onboarding".to_string(),
            OnboardingStep::CreateFamily => "/app/onboarding/create".to_string(),
            OnboardingStep::FamilyCreated => "/app/onboarding/created".to_string(),
            OnboardingStep::JoinFamily => "/app/onboarding/join".to_string(),
        },
        Screen::Dashboard => match state.selected_wallet_id {
            Some(id) => format!("/app/dashboard/wallets/{id}"),
            None => "/app/dashboard".to_string(),
        },
        Screen::Transactions => {
            if let Some(id) = state.selected_loan_id {
                format!("/app/money/loans/{id}")
            } else if let Some(id) = state.selected_recurring_rule_id {
                format!("/app/money/recurring/{id}")
            } else {
                match state.money_tab {
                    MoneyTab::Overview => "/app/money".to_string(),
                    MoneyTab::CashFlow => match state.cashflow_sub_tab {
                        CashFlowSubTab::CashFlow => "/app/money/cashflow".to_string(),
                        CashFlowSubTab::Categories => "/app/money/categories".to_string(),
                    },
                    MoneyTab::Commit => match state.commit_sub_tab {
                        CommitSubTab::Loans => "/app/money/loans".to_string(),
                        CommitSubTab::Handovers => "/app/money/handovers".to_string(),
                        CommitSubTab::Recurring => "/app/money/recurring".to_string(),
                    },
                    MoneyTab::Savings => "/app/money/savings".to_string(),
                }
            }
        }
        Screen::Projects => {
            if let Some(id) = state.selected_event_id {
                format!("/app/projects/events/{id}")
            } else if let Some(id) = state.selected_project_id {
                format!("/app/projects/{id}")
            } else {
                match state.projects_filter {
                    ProjectsFilter::All => "/app/projects".to_string(),
                    ProjectsFilter::Savings => "/app/projects/savings".to_string(),
                    ProjectsFilter::Events => "/app/projects/events".to_string(),
                    ProjectsFilter::Tasks => "/app/projects/tasks".to_string(),
                }
            }
        }
        Screen::Reports => "/app/reports".to_string(),
        Screen::Loans => "/app/loans".to_string(),
        Screen::Plans => "/app/plans".to_string(),
        Screen::Notifications => "/app/notifications".to_string(),
        Screen::Members => match state.selected_member_id {
            Some(id) => format!("/app/members/{id}"),
            None => "/app/members".to_string(),
        },
        Screen::Settings => match state.settings_subpage {
            SettingsSubpage::Main => "/app/settings".to_string(),
            SettingsSubpage::Profile => "/app/settings/profile".to_string(),
            SettingsSubpage::Family => "/app/settings/family".to_string(),
            SettingsSubpage::Language => "/app/settings/language".to_string(),
            SettingsSubpage::Currency => "/app/settings/currency".to_string(),
            SettingsSubpage::Appearance => "/app/settings/appearance".to_string(),
            SettingsSubpage::Notifications => "/app/settings/notifications".to_string(),
            SettingsSubpage::Devices => "/app/settings/devices".to_string(),
            SettingsSubpage::About => "/app/settings/about".to_string(),
        },
    }
}

/// Applies a `/app/...` pathname to `state`. Returns `true` when the path matched a known route
/// applicable to the current authentication state.
pub fn apply_url_to_state(pathname: &str, state: &mut AppState) -> bool {
    let trimmed = pathname.trim_end_matches('/');
    let rest = if trimmed == "/app" || trimmed.is_empty() {
        ""
    } else if let Some(after) = trimmed.strip_prefix("/app/") {
        after
    } else {
        return false;
    };

    let segments: Vec<&str> = rest.split('/').filter(|s| !s.is_empty()).collect();

    if !state.is_authenticated {
        match segments.as_slice() {
            [] => {
                state.current_screen = Screen::Auth;
                state.auth_view_mode = AuthViewMode::Welcome;
                true
            }
            ["login"] => {
                state.current_screen = Screen::Auth;
                state.auth_view_mode = AuthViewMode::Login;
                true
            }
            ["register"] => {
                state.current_screen = Screen::Auth;
                state.auth_view_mode = AuthViewMode::Register;
                true
            }
            ["terms"] => {
                state.open_terms_screen();
                state.current_screen = Screen::Terms;
                true
            }
            _ => false,
        }
    } else {
        apply_authenticated_segments(&segments, state)
    }
}

fn apply_authenticated_segments(segments: &[&str], state: &mut AppState) -> bool {
    match segments {
        [] | ["dashboard"] => {
            state.select_screen(Screen::Dashboard);
            true
        }
        ["dashboard", "wallets", id] => {
            let Ok(wallet_id) = Uuid::parse_str(id) else {
                return false;
            };
            state.select_screen(Screen::Dashboard);
            state.selected_wallet_id = Some(wallet_id);
            true
        }
        ["money"] | ["transactions"] => {
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::Overview;
            true
        }
        ["money", "cashflow"] => {
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::CashFlow;
            state.cashflow_sub_tab = CashFlowSubTab::CashFlow;
            true
        }
        ["money", "categories"] => {
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::CashFlow;
            state.cashflow_sub_tab = CashFlowSubTab::Categories;
            true
        }
        ["money", "loans"] => {
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::Commit;
            state.commit_sub_tab = CommitSubTab::Loans;
            true
        }
        ["money", "loans", id] => {
            let Ok(loan_id) = Uuid::parse_str(id) else {
                return false;
            };
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::Commit;
            state.commit_sub_tab = CommitSubTab::Loans;
            state.selected_loan_id = Some(loan_id);
            true
        }
        ["money", "handovers"] => {
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::Commit;
            state.commit_sub_tab = CommitSubTab::Handovers;
            true
        }
        ["money", "recurring"] => {
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::Commit;
            state.commit_sub_tab = CommitSubTab::Recurring;
            true
        }
        ["money", "recurring", id] => {
            let Ok(rule_id) = Uuid::parse_str(id) else {
                return false;
            };
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::Commit;
            state.commit_sub_tab = CommitSubTab::Recurring;
            state.selected_recurring_rule_id = Some(rule_id);
            true
        }
        ["money", "savings"] => {
            state.select_screen(Screen::Transactions);
            state.money_tab = MoneyTab::Savings;
            true
        }
        ["projects"] => {
            state.select_screen(Screen::Projects);
            state.projects_filter = ProjectsFilter::All;
            true
        }
        ["projects", "savings"] => {
            state.select_screen(Screen::Projects);
            state.projects_filter = ProjectsFilter::Savings;
            true
        }
        ["projects", "events"] => {
            state.select_screen(Screen::Projects);
            state.projects_filter = ProjectsFilter::Events;
            true
        }
        ["projects", "events", id] => {
            let Ok(event_id) = Uuid::parse_str(id) else {
                return false;
            };
            state.select_screen(Screen::Projects);
            state.selected_event_id = Some(event_id);
            true
        }
        ["projects", "tasks"] => {
            state.select_screen(Screen::Projects);
            state.projects_filter = ProjectsFilter::Tasks;
            true
        }
        ["projects", id] => {
            let Ok(project_id) = Uuid::parse_str(id) else {
                return false;
            };
            state.select_screen(Screen::Projects);
            state.selected_project_id = Some(project_id);
            true
        }
        ["reports"] => {
            state.select_screen(Screen::Reports);
            true
        }
        ["loans"] => {
            state.select_screen(Screen::Loans);
            true
        }
        ["plans"] => {
            state.select_screen(Screen::Plans);
            true
        }
        ["notifications"] => {
            state.select_screen(Screen::Notifications);
            true
        }
        ["members"] => {
            state.select_screen(Screen::Members);
            true
        }
        ["members", id] => {
            let Ok(member_id) = Uuid::parse_str(id) else {
                return false;
            };
            state.select_screen(Screen::Members);
            state.selected_member_id = Some(member_id);
            true
        }
        ["settings"] => {
            state.select_screen(Screen::Settings);
            state.settings_subpage = SettingsSubpage::Main;
            true
        }
        ["settings", sub] => {
            let subpage = match *sub {
                "profile" => SettingsSubpage::Profile,
                "family" => SettingsSubpage::Family,
                "language" => SettingsSubpage::Language,
                "currency" => SettingsSubpage::Currency,
                "appearance" => SettingsSubpage::Appearance,
                "notifications" => SettingsSubpage::Notifications,
                "devices" => SettingsSubpage::Devices,
                "about" => SettingsSubpage::About,
                _ => return false,
            };
            state.select_screen(Screen::Settings);
            state.settings_subpage = subpage;
            true
        }
        ["onboarding"] => {
            state.select_screen(Screen::Onboarding);
            state.onboarding_step = OnboardingStep::Choose;
            true
        }
        ["onboarding", "create"] => {
            state.select_screen(Screen::Onboarding);
            state.onboarding_step = OnboardingStep::CreateFamily;
            true
        }
        ["onboarding", "created"] => {
            state.select_screen(Screen::Onboarding);
            state.onboarding_step = OnboardingStep::FamilyCreated;
            true
        }
        ["onboarding", "join"] => {
            state.select_screen(Screen::Onboarding);
            state.onboarding_step = OnboardingStep::JoinFamily;
            true
        }
        ["terms"] => {
            state.open_terms_screen();
            state.select_screen(Screen::Terms);
            true
        }
        _ => false,
    }
}

#[cfg(target_arch = "wasm32")]
pub mod browser {
    use std::cell::RefCell;

    use wasm_bindgen::closure::Closure;
    use wasm_bindgen::{JsCast, JsValue};

    use super::{apply_url_to_state, url_for_state};
    use crate::state::AppState;

    thread_local! {
        static LAST_SYNCED_PATH: RefCell<String> = const { RefCell::new(String::new()) };
        static PENDING_POPSTATE_PATH: RefCell<Option<String>> = const { RefCell::new(None) };
        static POPSTATE_LISTENER: RefCell<Option<Closure<dyn FnMut(web_sys::Event)>>> =
            const { RefCell::new(None) };
    }

    pub fn current_pathname() -> Option<String> {
        web_sys::window()?.location().pathname().ok()
    }

    /// Registers a `window` `popstate` listener once so browser Back/Forward buttons
    /// trigger a GPUI re-render and apply the restored pathname.
    pub fn install_popstate_listener() {
        POPSTATE_LISTENER.with(|slot| {
            if slot.borrow().is_some() {
                return;
            }
            let Some(win) = web_sys::window() else {
                return;
            };
            let cb = Closure::wrap(Box::new(move |_ev: web_sys::Event| {
                if let Some(path) = current_pathname() {
                    PENDING_POPSTATE_PATH.with(|p| {
                        *p.borrow_mut() = Some(path);
                    });
                    if let Some(w) = web_sys::window()
                        && let Ok(resize_ev) = web_sys::Event::new("resize")
                    {
                        let _ = w.dispatch_event(&resize_ev);
                    }
                }
            }) as Box<dyn FnMut(web_sys::Event)>);

            let target: &web_sys::EventTarget = win.as_ref();
            if target
                .add_event_listener_with_callback("popstate", cb.as_ref().unchecked_ref())
                .is_ok()
            {
                *slot.borrow_mut() = Some(cb);
            }
        });
    }

    /// Applies the initial browser URL when the WASM app mounts.
    pub fn apply_initial_url(state: &mut AppState) {
        if let Some(path) = current_pathname() {
            let applied = apply_url_to_state(&path, state);
            let canonical = url_for_state(state);
            if !applied || canonical != path {
                replace_url(&canonical);
            } else {
                LAST_SYNCED_PATH.with(|last| *last.borrow_mut() = canonical);
            }
        }
    }

    /// Consumes any queued `popstate` navigation and otherwise pushes the current `AppState`
    /// URL to `window.history` whenever it changes.
    pub fn sync_browser_url(state: &mut AppState) {
        let popped = PENDING_POPSTATE_PATH.with(|p| p.borrow_mut().take());
        if let Some(path) = popped {
            apply_url_to_state(&path, state);
            let canonical = url_for_state(state);
            LAST_SYNCED_PATH.with(|last| *last.borrow_mut() = canonical.clone());
            if canonical != path {
                replace_url(&canonical);
            }
            return;
        }

        let desired = url_for_state(state);
        let unchanged = LAST_SYNCED_PATH.with(|last| *last.borrow() == desired);
        if unchanged {
            return;
        }

        let current = current_pathname().unwrap_or_default();
        if current != desired
            && let Some(win) = web_sys::window()
            && let Ok(history) = win.history()
        {
            let _ = history.push_state_with_url(&JsValue::NULL, "", Some(&desired));
        }
        LAST_SYNCED_PATH.with(|last| *last.borrow_mut() = desired);
    }

    fn replace_url(path: &str) {
        if let Some(win) = web_sys::window()
            && let Ok(history) = win.history()
        {
            let _ = history.replace_state_with_url(&JsValue::NULL, "", Some(path));
        }
        LAST_SYNCED_PATH.with(|last| *last.borrow_mut() = path.to_string());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_and_parses_all_main_and_detail_routes() {
        let mut state = AppState {
            is_authenticated: true,
            ..Default::default()
        };

        assert!(apply_url_to_state("/app/projects", &mut state));
        assert_eq!(state.current_screen, Screen::Projects);
        assert_eq!(state.projects_filter, ProjectsFilter::All);
        assert_eq!(url_for_state(&state), "/app/projects");

        let event_id = Uuid::new_v4();
        assert!(apply_url_to_state(
            &format!("/app/projects/events/{event_id}"),
            &mut state
        ));
        assert_eq!(state.selected_event_id, Some(event_id));
        assert_eq!(
            url_for_state(&state),
            format!("/app/projects/events/{event_id}")
        );

        assert!(apply_url_to_state("/app/money/recurring", &mut state));
        assert_eq!(state.current_screen, Screen::Transactions);
        assert_eq!(state.money_tab, MoneyTab::Commit);
        assert_eq!(state.commit_sub_tab, CommitSubTab::Recurring);
        assert_eq!(url_for_state(&state), "/app/money/recurring");

        let member_id = Uuid::new_v4();
        assert!(apply_url_to_state(
            &format!("/app/members/{member_id}"),
            &mut state
        ));
        assert_eq!(state.current_screen, Screen::Members);
        assert_eq!(state.selected_member_id, Some(member_id));
        assert_eq!(url_for_state(&state), format!("/app/members/{member_id}"));

        assert!(apply_url_to_state("/app/settings/profile", &mut state));
        assert_eq!(state.current_screen, Screen::Settings);
        assert_eq!(state.settings_subpage, SettingsSubpage::Profile);
        assert_eq!(url_for_state(&state), "/app/settings/profile");
    }

    #[test]
    fn unauthenticated_only_allows_auth_and_terms_routes() {
        let mut state = AppState {
            is_authenticated: false,
            ..Default::default()
        };

        assert!(!apply_url_to_state("/app/projects", &mut state));
        assert_eq!(state.current_screen, Screen::Auth);

        assert!(apply_url_to_state("/app/login", &mut state));
        assert_eq!(state.auth_view_mode, AuthViewMode::Login);
        assert_eq!(url_for_state(&state), "/app/login");

        assert!(apply_url_to_state("/app/register", &mut state));
        assert_eq!(state.auth_view_mode, AuthViewMode::Register);
        assert_eq!(url_for_state(&state), "/app/register");
    }
}
