//! Profile password change action for native and WASM builds.

use gpui_kit::Context;
use umuryango_core_domain::models::ChangePasswordRequest;

use crate::RootView;

impl RootView {
    pub fn change_password(&mut self, cx: &mut Context<Self>) {
        if self.state.is_busy {
            return;
        }
        let locale = self.state.locale;
        self.state.settings_current_password_error = None;
        self.state.settings_new_password_error = None;
        self.state.settings_confirm_password_error = None;

        let current_password = self.state.settings_current_password_draft.clone();
        let new_password = self.state.settings_new_password_draft.clone();
        let confirm_password = self.state.settings_confirm_password_draft.clone();

        if current_password.is_empty() {
            self.state.settings_current_password_error = Some(umuryango_i18n::t(locale, |m| {
                m.settings.current_password_required
            }));
            cx.notify();
            return;
        }

        if !crate::screens::auth_register::is_strong_password(&new_password) {
            self.state.settings_new_password_error =
                Some(umuryango_i18n::t(locale, |m| m.auth.password_weak));
            cx.notify();
            return;
        }

        if new_password == current_password {
            self.state.settings_new_password_error =
                Some(umuryango_i18n::t(locale, |m| m.settings.new_password_same));
            cx.notify();
            return;
        }

        if new_password != confirm_password {
            self.state.settings_confirm_password_error =
                Some(umuryango_i18n::t(locale, |m| m.auth.passwords_mismatch));
            cx.notify();
            return;
        }

        let req = ChangePasswordRequest {
            current_password: Some(current_password),
            new_password,
            confirm_password: Some(confirm_password),
        };

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.state.is_busy = true;
            cx.notify();

            let client = self.api.client.clone();
            let fut = self
                .api
                .run(async move { client.change_password(&req).await });
            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| {
                    this.state.is_busy = false;
                    match res {
                        Ok(_) => {
                            this.clear_profile_password_drafts();
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.password_changed),
                                false,
                            );
                        }
                        Err(err) => {
                            if err.is_unauthorized() {
                                this.handle_session_expired(cx);
                                return;
                            }
                            this.state.set_toast(err.user_message(locale), true);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let Some(token) = self.state.auth_token.clone() else {
                self.handle_session_expired(cx);
                return;
            };
            let Ok(body) = serde_json::to_string(&req) else {
                return;
            };
            self.state.is_busy = true;
            cx.notify();

            let (api_base, _) = crate::api_bridge::resolve_api_urls();
            cx.spawn(async move |this, cx| {
                let url = format!("{api_base}/api/v1/auth/password");
                let res = crate::web_platform::web_fetch_json::<
                    umuryango_core_domain::models::ChangePasswordResponse,
                >("PATCH", &url, Some(&body), Some(&token), locale)
                .await;
                let _ = this.update(cx, |this, cx| {
                    this.state.is_busy = false;
                    match res {
                        Ok(_) => {
                            this.clear_profile_password_drafts();
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.password_changed),
                                false,
                            );
                        }
                        Err((401, _)) => {
                            this.handle_session_expired(cx);
                            return;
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
    }

    fn clear_profile_password_drafts(&mut self) {
        self.state.settings_current_password_draft.clear();
        self.state.settings_new_password_draft.clear();
        self.state.settings_confirm_password_draft.clear();
        self.state.settings_current_password_error = None;
        self.state.settings_new_password_error = None;
        self.state.settings_confirm_password_error = None;
        self.state.settings_inputs_dirty = true;
    }
}
