pub mod auth;
pub mod auth_backdrop;
pub mod auth_country_picker;
pub mod auth_footer;
pub mod auth_inputs;
pub mod auth_register;
pub mod auth_views;
pub mod dashboard;
pub mod future_plans;
pub mod loans;
pub mod members;
pub mod notifications;
pub mod onboarding;
pub mod onboarding_backdrop;
pub mod onboarding_inputs;
pub mod onboarding_invites;
pub mod projects;
pub mod report;
pub mod settings;
pub mod terms;
pub mod transactions;

pub use auth::AuthScreen;
pub use dashboard::DashboardScreen;
pub use future_plans::FuturePlansScreen;
pub use loans::LoansScreen;
pub use members::MembersScreen;
pub use notifications::NotificationsScreen;
pub use onboarding::OnboardingScreen;
pub use projects::ProjectsScreen;
pub use report::ReportViewScreen;
pub use settings::SettingsScreen;
pub use terms::TermsScreen;
pub use transactions::TransactionsScreen;

use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt as _, AnyElement, Context, ElementId, IntoElement, ParentElement,
    Styled, Window, div, ease_out_quint, px,
};

use crate::RootView;
use crate::state::{AppState, Screen};

pub(crate) fn update_banner_max_width(screen: Screen) -> f32 {
    match screen {
        Screen::Auth | Screen::Onboarding => 520.0,
        Screen::Settings => 720.0,
        Screen::Terms | Screen::Notifications => 760.0,
        _ => 1440.0,
    }
}

pub(crate) fn render_animated_screen(
    root: &RootView,
    is_mobile: bool,
    window: &Window,
    cx: &Context<RootView>,
) -> AnyElement {
    let screen_element = render_active_screen(root, window, cx);
    if root.state.nav_transition_id == 0 {
        return div()
            .flex_1()
            .w_full()
            .min_h_0()
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(screen_element)
            .into_any_element();
    }

    let slide_distance = if is_mobile { 56.0 } else { 40.0 };
    let dir = if root.state.nav_transition_direction < 0 {
        -1.0
    } else {
        1.0
    };
    div()
        .flex_1()
        .w_full()
        .min_h_0()
        .overflow_hidden()
        .flex()
        .flex_col()
        .child(
            div()
                .flex_1()
                .w_full()
                .min_h_0()
                .flex()
                .flex_col()
                .child(screen_element)
                .with_animation(
                    ElementId::Name(
                        format!("app-page-transition-{}", root.state.nav_transition_id).into(),
                    ),
                    Animation::new(Duration::from_millis(240)).with_easing(ease_out_quint()),
                    move |el, delta| {
                        let offset = (1.0 - delta) * slide_distance * dir;
                        el.ml(px(offset))
                            .mr(px(-offset))
                            .opacity(0.35 + 0.65 * delta)
                    },
                ),
        )
        .into_any_element()
}

pub(crate) fn render_active_screen(
    root: &RootView,
    window: &Window,
    cx: &Context<RootView>,
) -> AnyElement {
    let state: &AppState = &root.state;
    let theme = &state.theme;
    match state.current_screen {
        Screen::Auth => AuthScreen::render(
            "screen-auth",
            state,
            &root.auth_inputs,
            theme,
            window,
            cx,
        )
        .into_any_element(),
        Screen::Onboarding => OnboardingScreen::render(
            "screen-onboarding",
            state,
            &root.onboarding_inputs,
            theme,
            window,
            cx,
        )
        .into_any_element(),
        Screen::Dashboard => DashboardScreen::render(
            "screen-dashboard",
            state,
            root.sms_capture.pending.len(),
            theme,
            window,
            cx,
        )
        .into_any_element(),
        Screen::Transactions => TransactionsScreen::render(
            "screen-txs",
            state,
            &root.money_inputs,
            &root.money_category_inputs,
            theme,
            window,
            cx,
        )
        .into_any_element(),
        Screen::Reports => {
            ReportViewScreen::render("screen-reports", state, theme, window, cx).into_any_element()
        }
        Screen::Projects => {
            ProjectsScreen::render("screen-projects", state, theme, window, cx).into_any_element()
        }
        Screen::Loans => {
            LoansScreen::render("screen-loans", state, theme, cx).into_any_element()
        }
        Screen::Plans => {
            FuturePlansScreen::render("screen-plans", state, theme, cx).into_any_element()
        }
        Screen::Notifications => {
            NotificationsScreen::render("screen-notifications", state, theme, window, cx)
                .into_any_element()
        }
        Screen::Members => {
            MembersScreen::render("screen-members", state, theme, window, cx).into_any_element()
        }
        Screen::Settings => SettingsScreen::render(
            "screen-settings",
            state,
            &root.sms_capture,
            &root.settings_inputs,
            &root.onboarding_inputs,
            theme,
            window,
            cx,
        )
        .into_any_element(),
        Screen::Terms => TermsScreen::render("screen-terms", state, theme, cx).into_any_element(),
    }
}
