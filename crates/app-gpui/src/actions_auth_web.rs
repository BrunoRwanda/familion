//! Browser (`wasm32`) phone welcome and Google OAuth 2.0 actions for `RootView`.

#![cfg(target_arch = "wasm32")]

use gpui_kit::Context;
use umuryango_core_domain::models::FamilyRole;
use umuryango_core_domain::platform::{PlatformStorage, PlatformUrlOpener};
use umuryango_core_domain::scope::LedgerScope;
use umuryango_i18n::Locale;
use uuid::Uuid;

use crate::RootView;
use crate::actions_auth::resolve_post_auth_gender;
use crate::state::{AuthFocusField, AuthViewMode, OnboardingStep, Screen};
use crate::web_platform::{
    WebAuthResponse, WebCheckPhoneResponse, WebGooglePollResponse, WebGoogleStartResponse,
    WebOpenUrl, WebStorage, web_fetch_json, web_sleep_ms,
};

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
                umuryango_i18n::t(locale, "auth.google_auth_failed"),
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
                            umuryango_i18n::t(locale, "auth.google_auth_opening"),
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
                            umuryango_i18n::t(locale, "auth.google_auth_not_configured"),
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
                                    umuryango_i18n::t(locale, "auth.google_auth_failed"),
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
                                    umuryango_i18n::t(locale, "auth.google_complete_registration"),
                                    false,
                                );
                            } else {
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, "auth.google_auth_failed"),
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
                                umuryango_i18n::t(locale, "auth.google_auth_failed")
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
                        umuryango_i18n::t(locale, "auth.google_auth_cancelled"),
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

        let mut storage = WebStorage::new();
        let _ = storage.set("familion_token", &auth.token);
        crate::web_platform::request_web_notification_permission();

        let toast_key = if is_new_account {
            "auth.account_created"
        } else {
            "auth.login_success"
        };
        self.state
            .set_toast(umuryango_i18n::t(self.state.locale, toast_key), false);
        cx.notify();
    }
}
