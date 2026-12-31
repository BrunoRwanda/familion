//! Browser (`wasm32`) phone welcome and Google OAuth 2.0 actions for `RootView`.

#![cfg(target_arch = "wasm32")]

use std::collections::HashMap;

use gpui_kit::Context;
use umuryango_core_domain::models::{
    FamilyJoinRequestView, FamilyMemberView, FamilyRole, FamilyWithRole, FuturePlan, Loan,
    MoneyCategory, PendingFamilyInvite, Project, Transaction, User, UserNotificationView, Wallet,
    WalletChannel,
};
use umuryango_core_domain::platform::{PlatformStorage, PlatformUrlOpener};
use umuryango_core_domain::scope::LedgerScope;
use umuryango_i18n::Locale;
use uuid::Uuid;

use crate::RootView;
use crate::actions_auth::resolve_post_auth_gender;
use crate::api_bridge::ScopeSnapshot;
use crate::state::{AppState, AuthFocusField, AuthViewMode, OnboardingStep, Screen};
use crate::web_platform::{
    WebAuthResponse, WebCheckPhoneResponse, WebGooglePollResponse, WebGoogleStartResponse,
    WebOpenUrl, WebStorage, web_fetch_json, web_sleep_ms,
};

const WEB_SESSION_KEY: &str = "familion_session";
const WEB_TOKEN_KEY: &str = "familion_token";

#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
struct WebSavedSession {
    token: String,
    user_id: Uuid,
    user_name: String,
    user_phone: String,
    user_gender: String,
    #[serde(default)]
    user_avatar_url: Option<String>,
    #[serde(default)]
    user_email: Option<String>,
    locale: Locale,
    active_scope: LedgerScope,
    #[serde(default)]
    active_family_id: Option<Uuid>,
    #[serde(default)]
    active_family_name: Option<String>,
    #[serde(default)]
    active_family_invite_code: Option<String>,
    active_role: FamilyRole,
    #[serde(default)]
    families: Vec<FamilyWithRole>,
    #[serde(default)]
    pending_invites: Vec<PendingFamilyInvite>,
    current_screen: Screen,
}

pub(crate) fn clear_web_session() {
    let mut storage = WebStorage::new();
    let _ = storage.remove(WEB_SESSION_KEY);
    let _ = storage.remove(WEB_TOKEN_KEY);
}

pub(crate) fn restore_web_session_into_state(state: &mut AppState) -> Option<String> {
    let storage = WebStorage::new();
    if let Some(raw) = storage.get(WEB_SESSION_KEY)
        && let Ok(saved) = serde_json::from_str::<WebSavedSession>(&raw)
        && !saved.token.trim().is_empty()
    {
        state.auth_token = Some(saved.token.clone());
        state.is_authenticated = true;
        state.user_id = saved.user_id;
        state.user_name = saved.user_name;
        state.user_phone = saved.user_phone;
        state.user_gender = saved.user_gender;
        state.user_avatar_url = saved.user_avatar_url;
        state.user_email = saved.user_email;
        state.locale = saved.locale;
        state.active_scope = saved.active_scope;
        state.active_family_id = saved.active_family_id;
        state.active_family_name = saved.active_family_name;
        state.active_family_invite_code = saved.active_family_invite_code;
        state.active_role = saved.active_role;
        state.families = saved.families;
        state.pending_invites = saved.pending_invites;
        state.current_screen = match saved.current_screen {
            Screen::Auth => Screen::Dashboard,
            other => other,
        };
        state.settings_inputs_dirty = true;
        return Some(saved.token);
    }

    if let Some(token) = storage.get(WEB_TOKEN_KEY)
        && !token.trim().is_empty()
    {
        state.auth_token = Some(token.clone());
        state.is_authenticated = true;
        state.current_screen = Screen::Dashboard;
        state.settings_inputs_dirty = true;
        return Some(token);
    }

    None
}

impl RootView {
    pub(crate) fn handle_web_phone_welcome(
        &mut self,
        normalized_phone: String,
        locale: Locale,
        cx: &mut Context<Self>,
    ) {
        self.state.is_busy = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        cx.spawn(async move |this, cx| {
            let url = format!("{api_base}/api/v1/auth/check-phone");
            let body = serde_json::json!({ "phone": normalized_phone }).to_string();
            let res =
                web_fetch_json::<WebCheckPhoneResponse>("POST", &url, Some(&body), None, locale)
                    .await;

            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(resp) => {
                        this.state.auth_phone = resp.normalized_phone.clone();
                        this.state.auth_password.clear();
                        this.state.auth_confirm_password.clear();
                        this.state.pending_auth_clear_passwords = true;
                        this.state.pending_auth_focus = Some(if resp.exists {
                            AuthFocusField::Password
                        } else {
                            AuthFocusField::FullName
                        });
                        if resp.exists {
                            this.set_auth_view_mode(AuthViewMode::Login, cx);
                        } else {
                            this.state.auth_register_step = 1;
                            this.set_auth_view_mode(AuthViewMode::Register, cx);
                        }
                    }
                    Err((_, msg)) => {
                        this.state.set_toast(msg, true);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub(crate) fn handle_web_google_auth(&mut self, locale: Locale, cx: &mut Context<Self>) {
        // Open the OAuth tab synchronously during the user click gesture so browsers
        // (Chrome/Edge/Safari) do not block it as an asynchronous popup.
        let popup_win = web_sys::window()
            .and_then(|w| w.open_with_url_and_target("about:blank", "_blank").ok())
            .flatten();

        if popup_win.is_none() {
            self.state.set_toast(
                umuryango_i18n::t(locale, |m| m.auth.google_auth_failed),
                true,
            );
            cx.notify();
            return;
        }

        self.state.is_busy = true;
        self.state.google_oauth_pending = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        cx.spawn(async move |this, cx| {
            let start_url = format!("{api_base}/api/v1/auth/google/start");
            let body = serde_json::json!({ "preferred_locale": locale }).to_string();
            let start_res = web_fetch_json::<WebGoogleStartResponse>(
                "POST",
                &start_url,
                Some(&body),
                None,
                locale,
            )
            .await;

            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match start_res {
                    Ok(start) => {
                        let navigated = popup_win
                            .as_ref()
                            .and_then(|p| p.location().set_href(&start.auth_url).ok())
                            .is_some();

                        if !navigated {
                            if let Some(ref p) = popup_win {
                                let _ = p.close();
                            }
                            if let Err(err) = WebOpenUrl.open_url(&start.auth_url) {
                                this.state.google_oauth_pending = false;
                                this.state.set_toast(err, true);
                                cx.notify();
                                return;
                            }
                        }

                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.auth.google_auth_opening),
                            false,
                        );
                        this.spawn_web_google_auth_poll(api_base, start.state, locale, cx);
                    }
                    Err((409, _)) => {
                        if let Some(ref p) = popup_win {
                            let _ = p.close();
                        }
                        this.state.google_oauth_pending = false;
                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.auth.google_auth_not_configured),
                            true,
                        );
                    }
                    Err((_, msg)) => {
                        if let Some(ref p) = popup_win {
                            let _ = p.close();
                        }
                        this.state.google_oauth_pending = false;
                        this.state.set_toast(msg, true);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn spawn_web_google_auth_poll(
        &mut self,
        api_base: String,
        state_token: String,
        locale: Locale,
        cx: &mut Context<Self>,
    ) {
        cx.spawn(async move |this, cx| {
            for _ in 0..150 {
                web_sleep_ms(1200).await;

                let still_pending = this
                    .update(cx, |this, _| this.state.google_oauth_pending)
                    .unwrap_or(false);
                if !still_pending {
                    return;
                }

                let poll_url = format!("{api_base}/api/v1/auth/google/poll?state={state_token}");
                let poll_res =
                    web_fetch_json::<WebGooglePollResponse>("GET", &poll_url, None, None, locale)
                        .await;

                match poll_res {
                    Ok(poll) if poll.status == "completed" => {
                        if let Some(auth) = poll.auth {
                            let _ = this.update(cx, |this, cx| {
                                this.state.google_oauth_pending = false;
                                this.apply_web_auth_response(
                                    auth,
                                    String::new(),
                                    poll.is_new_account,
                                    cx,
                                );
                            });
                        } else {
                            let _ = this.update(cx, |this, cx| {
                                this.state.google_oauth_pending = false;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.auth.google_auth_failed),
                                    true,
                                );
                                cx.notify();
                            });
                        }
                        return;
                    }
                    Ok(poll) if poll.status == "needs_registration" || poll.needs_registration => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.google_oauth_pending = false;
                            if let Some(profile) = poll.google_profile {
                                let name = profile.full_name.trim().to_string();
                                let avatar = profile
                                    .avatar_url
                                    .as_deref()
                                    .map(str::trim)
                                    .filter(|s| !s.is_empty())
                                    .map(ToOwned::to_owned);
                                this.state.auth_google_signup_token =
                                    Some(profile.google_signup_token);
                                this.state.auth_google_email = profile.email;
                                this.state.auth_google_avatar_url = avatar;
                                this.state.auth_full_name = name.clone();
                                this.state.pending_auth_full_name_prefill = Some(name.clone());
                                this.state.auth_terms_accepted = false;
                                this.state.auth_birth_day = None;
                                this.state.auth_birth_month = None;
                                this.state.auth_birth_year = None;
                                this.state.auth_gender = "MALE".to_string();
                                this.state.auth_password.clear();
                                this.state.auth_confirm_password.clear();
                                this.state.pending_auth_clear_passwords = true;
                                this.state.pending_auth_focus = Some(if name.is_empty() {
                                    AuthFocusField::FullName
                                } else {
                                    AuthFocusField::Phone
                                });
                                this.state.auth_register_step = 1;
                                this.set_auth_view_mode(AuthViewMode::Register, cx);
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| {
                                        m.auth.google_complete_registration
                                    }),
                                    false,
                                );
                            } else {
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.auth.google_auth_failed),
                                    true,
                                );
                            }
                            cx.notify();
                        });
                        return;
                    }
                    Ok(poll) if poll.status == "failed" => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.google_oauth_pending = false;
                            let msg = poll.error.unwrap_or_else(|| {
                                umuryango_i18n::t(locale, |m| m.auth.google_auth_failed)
                            });
                            this.state.set_toast(msg, true);
                            cx.notify();
                        });
                        return;
                    }
                    Ok(_) => continue,
                    Err((_, msg)) => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.google_oauth_pending = false;
                            this.state.set_toast(msg, true);
                            cx.notify();
                        });
                        return;
                    }
                }
            }

            let _ = this.update(cx, |this, cx| {
                if this.state.google_oauth_pending {
                    this.state.google_oauth_pending = false;
                    this.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.auth.google_auth_cancelled),
                        true,
                    );
                    cx.notify();
                }
            });
        })
        .detach();
    }

    pub(crate) fn apply_web_auth_response(
        &mut self,
        auth: WebAuthResponse,
        fallback_phone: String,
        is_new_account: bool,
        cx: &mut Context<Self>,
    ) {
        let user_id = auth
            .user
            .as_ref()
            .map(|u| u.id)
            .or(auth.user_id)
            .unwrap_or_else(Uuid::nil);
        let user_name = auth
            .user
            .as_ref()
            .map(|u| u.full_name.clone())
            .or(auth.full_name)
            .unwrap_or_default();
        let user_phone = auth
            .user
            .as_ref()
            .and_then(|u| u.phone_number.clone())
            .unwrap_or(fallback_phone);
        let user_gender = resolve_post_auth_gender(
            auth.user.as_ref().map(|u| u.gender.as_str()),
            &self.state.auth_gender,
            is_new_account,
        );
        let user_avatar_url = auth
            .user
            .as_ref()
            .and_then(|u| u.avatar_url.clone())
            .map(|s| s.trim().to_string())
            .filter(|s| !s.is_empty());
        let user_email = auth
            .user
            .as_ref()
            .and_then(|u| u.email.as_deref())
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        let user_birth_date = auth.user.as_ref().and_then(|u| u.birth_date);

        if let Some(loc) = auth
            .user
            .as_ref()
            .map(|u| u.preferred_locale)
            .or(auth.locale)
        {
            self.state.locale = loc;
        }

        self.state.user_id = user_id;
        self.state.user_name = user_name;
        self.state.user_phone = user_phone;
        self.state.user_gender = user_gender;
        self.state.user_avatar_url = user_avatar_url;
        self.state.user_email = user_email;
        self.state.user_birth_date = user_birth_date;
        self.state.settings_inputs_dirty = true;
        self.state.auth_token = Some(auth.token.clone());
        self.state.is_authenticated = true;
        self.state.auth_mode_register = false;
        self.state.auth_view_mode = AuthViewMode::Welcome;
        self.state.auth_register_step = 1;
        self.state.auth_gender = "MALE".to_string();
        self.state.auth_terms_accepted = false;
        self.state.terms_return_screen = None;
        self.state.auth_prefs_open = false;
        self.state.google_oauth_pending = false;
        self.state.onboarding_step = OnboardingStep::Choose;
        self.state.onboarding_family_role = None;
        self.state.onboarding_family_name.clear();
        self.state.onboarding_join_code.clear();
        self.state.auth_password.clear();
        self.state.auth_confirm_password.clear();
        self.state.auth_birth_day = None;
        self.state.auth_birth_month = None;
        self.state.auth_birth_year = None;
        self.state.auth_google_signup_token = None;
        self.state.auth_google_email = None;
        self.state.auth_google_avatar_url = None;
        self.state.pending_auth_full_name_prefill = None;
        self.state.pending_auth_clear_passwords = true;
        self.state.pending_auth_focus = None;
        self.state.families = auth.families;
        self.state.pending_invites = auth.pending_invites;

        if !is_new_account && let Some(first_fam) = self.state.families.first().cloned() {
            self.state.active_scope = LedgerScope::Family {
                family_id: first_fam.id,
            };
            self.state.active_family_id = Some(first_fam.id);
            self.state.active_family_name = Some(first_fam.name);
            self.state.active_family_invite_code = first_fam.invite_code;
            self.state.active_role = first_fam.role;
            self.state.current_screen = Screen::Dashboard;
        } else {
            self.state.active_scope = LedgerScope::Personal { user_id };
            self.state.active_family_id = None;
            self.state.active_family_name = None;
            self.state.active_family_invite_code = None;
            self.state.active_role = FamilyRole::Member;
            self.state.current_screen = if is_new_account || !self.state.pending_invites.is_empty()
            {
                Screen::Onboarding
            } else {
                Screen::Dashboard
            };
        }

        self.save_web_session();
        crate::web_platform::request_web_notification_permission();

        let toast_key = if is_new_account {
            "auth.account_created"
        } else {
            "auth.login_success"
        };
        self.state
            .set_toast(umuryango_i18n::t_dyn(self.state.locale, toast_key), false);
        cx.notify();
        self.refresh_web_active_scope(cx);
    }

    pub(crate) fn save_web_session(&self) {
        let Some(token) = self.state.auth_token.clone() else {
            return;
        };
        let saved = WebSavedSession {
            token,
            user_id: self.state.user_id,
            user_name: self.state.user_name.clone(),
            user_phone: self.state.user_phone.clone(),
            user_gender: self.state.user_gender.clone(),
            user_avatar_url: self.state.user_avatar_url.clone(),
            user_email: self.state.user_email.clone(),
            locale: self.state.locale,
            active_scope: self.state.active_scope,
            active_family_id: self.state.active_family_id,
            active_family_name: self.state.active_family_name.clone(),
            active_family_invite_code: self.state.active_family_invite_code.clone(),
            active_role: self.state.active_role,
            families: self.state.families.clone(),
            pending_invites: self.state.pending_invites.clone(),
            current_screen: self.state.current_screen,
        };
        if let Ok(json) = serde_json::to_string(&saved) {
            let mut storage = WebStorage::new();
            let _ = storage.set(WEB_SESSION_KEY, &json);
            let _ = storage.set(WEB_TOKEN_KEY, &saved.token);
        }
    }

    pub(crate) fn verify_web_restored_session(&mut self, token: String, cx: &mut Context<Self>) {
        let locale = self.state.locale;
        let (api_base, _) = crate::api_bridge::resolve_api_urls();

        cx.spawn(async move |this, cx| {
            let me_url = format!("{api_base}/api/v1/auth/me");
            let me_res = web_fetch_json::<User>("GET", &me_url, None, Some(&token), locale).await;

            match me_res {
                Ok(user) => {
                    let fam_url = format!("{api_base}/api/v1/families");
                    let families = web_fetch_json::<Vec<FamilyWithRole>>(
                        "GET",
                        &fam_url,
                        None,
                        Some(&token),
                        locale,
                    )
                    .await
                    .ok();

                    let _ = this.update(cx, |this, cx| {
                        this.state.user_id = user.id;
                        this.state.user_name = user.full_name;
                        this.state.user_phone = user.phone_number.unwrap_or_default();
                        this.state.user_gender = resolve_post_auth_gender(
                            Some(user.gender.as_str()),
                            &this.state.user_gender,
                            false,
                        );
                        this.state.user_avatar_url = user
                            .avatar_url
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        this.state.user_email = user
                            .email
                            .map(|s| s.trim().to_string())
                            .filter(|s| !s.is_empty());
                        this.state.user_birth_date = user.birth_date;
                        this.state.locale = user.preferred_locale;
                        this.state.is_authenticated = true;
                        this.state.auth_token = Some(token);
                        if let Some(fams) = families {
                            this.state.families = fams;
                            if this.state.active_family_id.is_none()
                                && let Some(first) = this.state.families.first().cloned()
                            {
                                this.state.active_scope = LedgerScope::Family {
                                    family_id: first.id,
                                };
                                this.state.active_family_id = Some(first.id);
                                this.state.active_family_name = Some(first.name);
                                this.state.active_family_invite_code = first.invite_code;
                                this.state.active_role = first.role;
                            }
                        }
                        if this.state.current_screen == Screen::Auth {
                            this.state.current_screen = Screen::Dashboard;
                        }
                        this.state.settings_inputs_dirty = true;
                        this.save_web_session();
                        cx.notify();
                        this.refresh_web_active_scope(cx);
                    });
                }
                Err((401, _)) => {
                    let _ = this.update(cx, |this, cx| {
                        clear_web_session();
                        this.state.reset_session();
                        this.state
                            .set_toast(umuryango_i18n::t(locale, |m| m.auth.session_expired), true);
                        cx.notify();
                    });
                }
                Err(_) => {
                    // Keep optimistic cached web session if backend is temporarily unreachable
                }
            }
        })
        .detach();
    }

    pub(crate) fn handle_web_login(
        &mut self,
        phone: String,
        password: String,
        locale: Locale,
        cx: &mut Context<Self>,
    ) {
        self.state.is_busy = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        let body = serde_json::json!({
            "phone": phone,
            "login": phone,
            "email": serde_json::Value::Null,
            "password": password,
        })
        .to_string();

        cx.spawn(async move |this, cx| {
            let url = format!("{api_base}/api/v1/auth/login");
            let res =
                web_fetch_json::<WebAuthResponse>("POST", &url, Some(&body), None, locale).await;
            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(auth) => {
                        this.apply_web_auth_response(auth, phone, false, cx);
                    }
                    Err((_, msg)) => {
                        this.state.set_toast(msg, true);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn handle_web_register_submit(
        &mut self,
        full_name: String,
        phone: String,
        gender: String,
        password: String,
        confirm: String,
        birth_date: chrono::NaiveDate,
        locale: Locale,
        cx: &mut Context<Self>,
    ) {
        self.state.is_busy = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        let body = serde_json::json!({
            "full_name": full_name,
            "phone": Some(&phone),
            "phone_number": Some(&phone),
            "gender": Some(&gender),
            "password": password,
            "confirm_password": Some(&confirm),
            "email": self.state.auth_google_email,
            "avatar_url": self.state.auth_google_avatar_url,
            "preferred_locale": Some(locale),
            "birth_date": Some(birth_date),
            "google_signup_token": self.state.auth_google_signup_token,
        })
        .to_string();

        cx.spawn(async move |this, cx| {
            let url = format!("{api_base}/api/v1/auth/register");
            let res =
                web_fetch_json::<WebAuthResponse>("POST", &url, Some(&body), None, locale).await;
            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(auth) => {
                        this.apply_web_auth_response(auth, phone, true, cx);
                    }
                    Err((_, msg)) => {
                        this.state.set_toast(msg, true);
                        cx.notify();
                    }
                }
            });
        })
        .detach();
    }

    pub(crate) fn handle_session_expired(&mut self, cx: &mut Context<Self>) {
        let locale = self.state.locale;
        clear_web_session();
        self.state.reset_session();
        self.state
            .set_toast(umuryango_i18n::t(locale, |m| m.auth.session_expired), true);
        cx.notify();
    }

    pub(crate) fn refresh_web_active_scope(&mut self, cx: &mut Context<Self>) {
        if !self.state.is_authenticated {
            return;
        }
        let Some(token) = self.state.auth_token.clone() else {
            return;
        };
        let scope = self.state.active_scope;
        let locale = self.state.locale;
        let (api_base, _) = crate::api_bridge::resolve_api_urls();

        let scope_qs = match scope {
            LedgerScope::Personal { .. } => "scope=personal".to_string(),
            LedgerScope::Family { family_id } => format!("scope=family&family_id={family_id}"),
        };

        cx.spawn(async move |this, cx| {
            let me_url = format!("{api_base}/api/v1/auth/me");
            let me_res = web_fetch_json::<User>("GET", &me_url, None, Some(&token), locale).await;
            if let Err((401, _)) = me_res {
                let _ = this.update(cx, |this, cx| {
                    clear_web_session();
                    this.state.reset_session();
                    this.state
                        .set_toast(umuryango_i18n::t(locale, |m| m.auth.session_expired), true);
                    cx.notify();
                });
                return;
            }

            let wallets_url = format!("{api_base}/api/v1/wallets?{scope_qs}");
            let wallets_res = web_fetch_json::<Vec<WebCustodyWalletView>>(
                "GET",
                &wallets_url,
                None,
                Some(&token),
                locale,
            )
            .await;
            if let Err((401, _)) = wallets_res {
                let _ = this.update(cx, |this, cx| {
                    clear_web_session();
                    this.state.reset_session();
                    this.state
                        .set_toast(umuryango_i18n::t(locale, |m| m.auth.session_expired), true);
                    cx.notify();
                });
                return;
            }

            let mut wallets = Vec::new();
            let mut custodian_names = HashMap::new();
            if let Ok(views) = wallets_res {
                wallets.reserve(views.len());
                for view in views {
                    let wid = view.id;
                    let (wallet, cname) = view.into_wallet();
                    if let Some(name) = cname {
                        custodian_names.insert(wid, name);
                    }
                    wallets.push(wallet);
                }
            }

            let categories = web_fetch_json::<Vec<MoneyCategory>>(
                "GET",
                &format!("{api_base}/api/v1/categories?{scope_qs}"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let transactions = web_fetch_json::<Vec<Transaction>>(
                "GET",
                &format!("{api_base}/api/v1/transactions?{scope_qs}"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let projects = web_fetch_json::<Vec<Project>>(
                "GET",
                &format!("{api_base}/api/v1/projects?{scope_qs}"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let loans = web_fetch_json::<Vec<Loan>>(
                "GET",
                &format!("{api_base}/api/v1/loans?{scope_qs}"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let future_plans = web_fetch_json::<Vec<FuturePlan>>(
                "GET",
                &format!("{api_base}/api/v1/plans?{scope_qs}"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let families_res = web_fetch_json::<Vec<FamilyWithRole>>(
                "GET",
                &format!("{api_base}/api/v1/families"),
                None,
                Some(&token),
                locale,
            )
            .await;

            let pending_invites = web_fetch_json::<Vec<PendingFamilyInvite>>(
                "GET",
                &format!("{api_base}/api/v1/families/pending-invites"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let my_join_requests = web_fetch_json::<Vec<FamilyJoinRequestView>>(
                "GET",
                &format!("{api_base}/api/v1/families/join-requests"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let notifications = web_fetch_json::<Vec<UserNotificationView>>(
                "GET",
                &format!("{api_base}/api/v1/families/notifications"),
                None,
                Some(&token),
                locale,
            )
            .await
            .unwrap_or_default();

            let (members, family_join_requests) = match scope {
                LedgerScope::Family { family_id } => {
                    let m = web_fetch_json::<Vec<FamilyMemberView>>(
                        "GET",
                        &format!("{api_base}/api/v1/families/{family_id}/members"),
                        None,
                        Some(&token),
                        locale,
                    )
                    .await
                    .unwrap_or_default();
                    let r = web_fetch_json::<Vec<FamilyJoinRequestView>>(
                        "GET",
                        &format!("{api_base}/api/v1/families/{family_id}/join-requests"),
                        None,
                        Some(&token),
                        locale,
                    )
                    .await
                    .unwrap_or_default();
                    (m, r)
                }
                LedgerScope::Personal { .. } => (Vec::new(), Vec::new()),
            };

            let _ = this.update(cx, |this, cx| {
                let families = families_res.unwrap_or_else(|_| this.state.families.clone());
                let snap = ScopeSnapshot {
                    scope,
                    current_user: me_res.ok(),
                    wallets,
                    custodian_names,
                    categories,
                    transactions,
                    projects,
                    loans,
                    future_plans,
                    members,
                    families,
                    pending_invites,
                    family_join_requests,
                    my_join_requests,
                    notifications,
                    pending_sync_count: 0,
                };
                this.state.apply_scope_snapshot(snap);
                this.save_web_session();
                cx.notify();
            });
        })
        .detach();
    }
}

#[derive(Debug, Clone, serde::Deserialize)]
struct WebCustodyWalletView {
    id: Uuid,
    scope: LedgerScope,
    channel: WalletChannel,
    name: String,
    account_number: Option<String>,
    currency: String,
    balance: rust_decimal::Decimal,
    custodian_id: Option<Uuid>,
    custodian_name: Option<String>,
    is_active: bool,
    created_at: chrono::DateTime<chrono::Utc>,
    updated_at: chrono::DateTime<chrono::Utc>,
}

impl WebCustodyWalletView {
    fn into_wallet(self) -> (Wallet, Option<String>) {
        let custodian_name = self.custodian_name;
        let wallet = Wallet {
            id: self.id,
            scope: self.scope,
            channel: self.channel,
            name: self.name,
            account_number: self.account_number,
            currency: self.currency,
            balance: self.balance,
            custodian_id: self.custodian_id,
            is_active: self.is_active,
            created_at: self.created_at,
            updated_at: self.updated_at,
        };
        (wallet, custodian_name)
    }
}
