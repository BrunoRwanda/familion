//! Browser (`wasm32`) Google email linking flow for Profile Settings.

#![cfg(target_arch = "wasm32")]

use gpui_kit::Context;
use umuryango_core_domain::platform::PlatformUrlOpener;
use umuryango_i18n::Locale;

use crate::RootView;
use crate::web_platform::{
    WebGooglePollResponse, WebGoogleStartResponse, WebOpenUrl, web_fetch_json, web_sleep_ms,
};

impl RootView {
    pub(crate) fn start_google_email_link_web(&mut self, locale: Locale, cx: &mut Context<Self>) {
        let Some(token) = self.state.auth_token.clone() else {
            self.handle_session_expired(cx);
            return;
        };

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

        self.state.settings_profile_google_link_pending = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        cx.spawn(async move |this, cx| {
            let start_url = format!("{api_base}/api/v1/auth/google/link/start");
            let body = serde_json::json!({ "preferred_locale": locale }).to_string();
            let start_res = web_fetch_json::<WebGoogleStartResponse>(
                "POST",
                &start_url,
                Some(&body),
                Some(&token),
                locale,
            )
            .await;

            let _ = this.update(cx, |this, cx| {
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
                                this.state.settings_profile_google_link_pending = false;
                                this.state.set_toast(err, true);
                                cx.notify();
                                return;
                            }
                        }

                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.settings.google_link_opening),
                            false,
                        );
                        this.spawn_web_google_link_poll(api_base, start.state, locale, cx);
                    }
                    Err((401, _)) => {
                        if let Some(ref p) = popup_win {
                            let _ = p.close();
                        }
                        this.state.settings_profile_google_link_pending = false;
                        this.handle_session_expired(cx);
                    }
                    Err((409, _)) => {
                        if let Some(ref p) = popup_win {
                            let _ = p.close();
                        }
                        this.state.settings_profile_google_link_pending = false;
                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.auth.google_auth_not_configured),
                            true,
                        );
                    }
                    Err((_, msg)) => {
                        if let Some(ref p) = popup_win {
                            let _ = p.close();
                        }
                        this.state.settings_profile_google_link_pending = false;
                        this.state.set_toast(msg, true);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    fn spawn_web_google_link_poll(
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
                    .update(cx, |this, _| {
                        this.state.settings_profile_google_link_pending
                    })
                    .unwrap_or(false);
                if !still_pending {
                    return;
                }

                let poll_url = format!("{api_base}/api/v1/auth/google/poll?state={state_token}");
                let poll_res =
                    web_fetch_json::<WebGooglePollResponse>("GET", &poll_url, None, None, locale)
                        .await;

                match poll_res {
                    Ok(poll) if poll.status == "linked" => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.settings_profile_google_link_pending = false;
                            if let Some(user) = poll.linked_user {
                                this.apply_updated_user_profile(user);
                            }
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.google_link_success),
                                false,
                            );
                            cx.notify();
                        });
                        return;
                    }
                    Ok(poll) if poll.status == "failed" => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.settings_profile_google_link_pending = false;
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
                            this.state.settings_profile_google_link_pending = false;
                            this.state.set_toast(msg, true);
                            cx.notify();
                        });
                        return;
                    }
                }
            }

            let _ = this.update(cx, |this, cx| {
                if this.state.settings_profile_google_link_pending {
                    this.state.settings_profile_google_link_pending = false;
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
}
