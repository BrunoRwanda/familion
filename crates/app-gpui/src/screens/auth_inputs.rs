//! Editable input entities for the Welcome / Login / 3-Step Register forms.
//!
//! Every keystroke is mirrored into `AppState` (`auth_*` fields) so the submit
//! handlers keep reading plain strings, and Enter in any field dispatches the
//! active step/form action.
//!
//! `full_name`, `password`, and `confirm_password` omit static placeholders because
//! they are paired with [`crate::common::FloatingInput`], whose spring-animated label
//! serves as the resting prompt.

use gpui_kit::component::input::{InputEvent, InputState};
use gpui_kit::{AppContext, Context, Entity, Subscription, Window};
use umuryango_i18n::Locale;

use crate::RootView;
use crate::common::phone_input_state;
use crate::state::{AppState, AuthFocusField, AuthViewMode};

pub struct AuthInputs {
    pub full_name: Entity<InputState>,
    pub phone: Entity<InputState>,
    pub country_search: Entity<InputState>,
    pub password: Entity<InputState>,
    pub confirm_password: Entity<InputState>,
    _subscriptions: Vec<Subscription>,
}

impl AuthInputs {
    pub fn new(locale: Locale, window: &mut Window, cx: &mut Context<RootView>) -> Self {
        let search_ph = umuryango_i18n::t(locale, |m| m.auth.search_country_region);
        let full_name = cx.new(|cx| InputState::new(window, cx));
        let phone = cx.new(|cx| phone_input_state("788 000 000", window, cx));
        let country_search = cx.new(|cx| InputState::new(window, cx).placeholder(search_ph));
        let password = cx.new(|cx| InputState::new(window, cx).masked(true));
        let confirm_password = cx.new(|cx| InputState::new(window, cx).masked(true));

        let subscriptions = vec![
            bind(
                &full_name,
                |s, v| {
                    s.auth_full_name = v;
                    s.auth_full_name_error = None;
                },
                cx,
            ),
            bind_phone(&phone, cx),
            bind_country_search(&country_search, &phone, window, cx),
            bind(
                &password,
                |s, v| {
                    s.auth_password = v;
                    s.auth_password_error = None;
                    s.auth_confirm_password_error = None;
                },
                cx,
            ),
            bind(
                &confirm_password,
                |s, v| {
                    s.auth_confirm_password = v;
                    s.auth_confirm_password_error = None;
                },
                cx,
            ),
        ];

        Self {
            full_name,
            phone,
            country_search,
            password,
            confirm_password,
            _subscriptions: subscriptions,
        }
    }

    pub fn set_phone_placeholder(
        &self,
        placeholder: &str,
        window: &mut Window,
        cx: &mut Context<RootView>,
    ) {
        let ph = placeholder.to_string();
        self.phone
            .update(cx, |input, cx| input.set_placeholder(ph, window, cx));
    }

    pub fn focus_field(
        &self,
        field: AuthFocusField,
        window: &mut Window,
        cx: &mut Context<RootView>,
    ) {
        let target = match field {
            AuthFocusField::Phone => &self.phone,
            AuthFocusField::Password => &self.password,
            AuthFocusField::FullName => &self.full_name,
        };
        target.update(cx, |input, cx| input.focus(window, cx));
    }

    pub fn clear_passwords(&self, window: &mut Window, cx: &mut Context<RootView>) {
        self.password
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.confirm_password
            .update(cx, |input, cx| input.set_value("", window, cx));
    }

    pub fn clear_all(&self, window: &mut Window, cx: &mut Context<RootView>) {
        self.full_name
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.phone
            .update(cx, |input, cx| input.set_value("", window, cx));
        self.clear_passwords(window, cx);
    }
}

fn bind_country_search(
    input: &Entity<InputState>,
    phone_input: &Entity<InputState>,
    window: &Window,
    cx: &mut Context<RootView>,
) -> Subscription {
    let phone_ent = phone_input.clone();
    cx.subscribe_in(
        input,
        window,
        move |this, input, event: &InputEvent, window, cx| match event {
            InputEvent::Change => {
                this.state.auth_phone_country_query = input.read(cx).value().to_string();
                cx.notify();
            }
            InputEvent::PressEnter { .. } => {
                let matches = super::auth_country_picker::filter_and_order_countries(
                    &this.state.auth_phone_country_iso,
                    &this.state.auth_phone_country_query,
                );
                if let Some(first) = matches.first() {
                    this.select_auth_phone_country(
                        first.iso,
                        first.dial_code,
                        first.placeholder,
                        &phone_ent,
                        input,
                        window,
                        cx,
                    );
                }
            }
            InputEvent::Focus | InputEvent::Blur => {
                cx.notify();
            }
        },
    )
}

/// Mirrors phone input into `AppState`, auto-normalizing leading `0` for `+250` and clearing errors.
fn bind_phone(input: &Entity<InputState>, cx: &mut Context<RootView>) -> Subscription {
    cx.subscribe(
        input,
        move |this, input, event: &InputEvent, cx| match event {
            InputEvent::Change => {
                let raw = input.read(cx).value().to_string();
                let normalized = if this.state.auth_phone_country_code == "+250" {
                    raw.trim_start_matches('0').to_string()
                } else {
                    raw
                };
                this.state.auth_phone = normalized;
                this.state.auth_phone_error = None;
                cx.notify();
            }
            InputEvent::PressEnter { .. } => match this.state.auth_view_mode {
                AuthViewMode::Welcome => this.handle_welcome_continue(cx),
                AuthViewMode::Login => this.handle_login_submit(cx),
                AuthViewMode::Register => {
                    if this.state.auth_register_step < 3 {
                        this.handle_register_next_step(cx);
                    } else {
                        this.handle_register_submit(cx);
                    }
                }
            },
            InputEvent::Focus | InputEvent::Blur => {
                cx.notify();
            }
        },
    )
}

/// Mirrors an input's value into `AppState`, refreshes focus borders, and dispatches Enter.
fn bind(
    input: &Entity<InputState>,
    apply: fn(&mut AppState, String),
    cx: &mut Context<RootView>,
) -> Subscription {
    cx.subscribe(
        input,
        move |this, input, event: &InputEvent, cx| match event {
            InputEvent::Change => {
                let value = input.read(cx).value().to_string();
                apply(&mut this.state, value);
            }
            InputEvent::PressEnter { .. } => match this.state.auth_view_mode {
                AuthViewMode::Welcome => this.handle_welcome_continue(cx),
                AuthViewMode::Login => this.handle_login_submit(cx),
                AuthViewMode::Register => {
                    if this.state.auth_register_step < 3 {
                        this.handle_register_next_step(cx);
                    } else {
                        this.handle_register_submit(cx);
                    }
                }
            },
            InputEvent::Focus | InputEvent::Blur => {
                cx.notify();
            }
        },
    )
}
