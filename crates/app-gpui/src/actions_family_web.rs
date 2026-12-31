//! Browser (`wasm32`) family creation, invite acceptance, and join-request actions for `RootView`.

#![cfg(target_arch = "wasm32")]

use gpui_kit::Context;
use umuryango_core_domain::models::{Family, FamilyRelationship, FamilyRole, FamilyWithRole};
use umuryango_core_domain::scope::LedgerScope;
use umuryango_i18n::{Translator, terms};
use uuid::Uuid;

use crate::RootView;
use crate::state::{OnboardingStep, Screen, SettingsSubpage};
use crate::web_platform::web_fetch_json;

#[derive(Debug, Clone, serde::Deserialize)]
struct WebCreateFamilyResponse {
    family: Family,
    invite_code: String,
    #[serde(default)]
    #[allow(dead_code)]
    added_invites_count: usize,
}

#[derive(Debug, Clone, serde::Deserialize)]
struct WebJoinFamilyResponse {
    status: String,
    family_id: Uuid,
    family_name: String,
    role: FamilyRole,
    family: Family,
}

impl RootView {
    pub(crate) fn handle_web_create_family_submit(
        &mut self,
        name: String,
        phones: Vec<String>,
        selected_rel: FamilyRelationship,
        cx: &mut Context<Self>,
    ) {
        let Some(token) = self.state.auth_token.clone() else {
            self.handle_session_expired(cx);
            return;
        };
        let locale = self.state.locale;
        self.state.is_busy = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        let rel_slug = selected_rel.slug().to_string();
        let body = serde_json::json!({
            "name": name,
            "description": serde_json::Value::Null,
            "currency": "RWF",
            "member_phones": phones,
            "role": FamilyRole::Head,
            "relationship_role": rel_slug,
        })
        .to_string();

        cx.spawn(async move |this, cx| {
            let url = format!("{api_base}/api/v1/families");
            let res = web_fetch_json::<WebCreateFamilyResponse>(
                "POST",
                &url,
                Some(&body),
                Some(&token),
                locale,
            )
            .await;

            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(created) => {
                        let fam = created.family;
                        let code = created.invite_code;
                        let from_settings = this.state.current_screen == Screen::Settings;
                        if !this.state.families.iter().any(|f| f.id == fam.id) {
                            this.state.families.push(FamilyWithRole {
                                id: fam.id,
                                name: fam.name.clone(),
                                description: fam.description.clone(),
                                currency: fam.currency.clone(),
                                role: FamilyRole::Head,
                                relationship_role: Some(rel_slug.clone()),
                                invite_code: Some(code.clone()),
                                created_by: Some(fam.created_by),
                                joined_at: fam.created_at,
                            });
                        }
                        this.state.switch_scope(
                            LedgerScope::Family { family_id: fam.id },
                            Some(fam.name),
                            Some(code.clone()),
                            FamilyRole::Head,
                            None,
                        );
                        this.state.onboarding_family_name.clear();
                        this.state.onboarding_family_role = None;
                        this.state.onboarding_phone_draft.clear();
                        this.state.onboarding_member_phones.clear();
                        this.state.pending_onboarding_inputs_clear = true;
                        if from_settings {
                            this.state.current_screen = Screen::Settings;
                            this.state.settings_subpage = SettingsSubpage::Family;
                            this.state.settings_family_id = Some(fam.id);
                            this.state.settings_family_setup_open = false;
                            this.state.settings_inputs_dirty = true;
                        } else {
                            this.state.onboarding_step = OnboardingStep::FamilyCreated;
                            this.state.current_screen = Screen::Onboarding;
                        }
                        this.persist_navigation();
                        this.save_web_session();
                        this.state.set_toast(
                            umuryango_i18n::t_args(
                                locale,
                                |m| m.onboarding.family_created_code,
                                &[("code", &code)],
                            ),
                            false,
                        );
                        cx.notify();
                        if from_settings {
                            this.refresh_settings_family_members(cx);
                        }
                        this.refresh_active_scope(cx);
                    }
                    Err((401, _)) => {
                        this.handle_session_expired(cx);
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

    pub(crate) fn handle_web_join_family_request(
        &mut self,
        invite_code: Option<String>,
        invite_id: Option<Uuid>,
        selected_rel: FamilyRelationship,
        cx: &mut Context<Self>,
    ) {
        let Some(token) = self.state.auth_token.clone() else {
            self.handle_session_expired(cx);
            return;
        };
        let locale = self.state.locale;
        self.state.is_busy = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        let rel_slug = selected_rel.slug().to_string();
        let body = serde_json::json!({
            "invite_code": invite_code,
            "invite_id": invite_id,
            "display_name": serde_json::Value::Null,
            "role": serde_json::Value::Null,
            "relationship_role": rel_slug,
        })
        .to_string();

        cx.spawn(async move |this, cx| {
            let url = format!("{api_base}/api/v1/families/join");
            let res = web_fetch_json::<WebJoinFamilyResponse>(
                "POST",
                &url,
                Some(&body),
                Some(&token),
                locale,
            )
            .await;

            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(joined) => {
                        let from_settings = this.state.current_screen == Screen::Settings;
                        if let Some(inv_id) = invite_id {
                            this.state.pending_invites.retain(|i| i.id != inv_id);
                            this.state.onboarding_invite_roles.remove(&inv_id);
                        }
                        this.state.onboarding_join_code.clear();
                        this.state.onboarding_family_role = None;
                        this.state.pending_onboarding_inputs_clear = true;

                        if joined.status == "requested" {
                            if from_settings {
                                this.state.current_screen = Screen::Settings;
                                this.state.settings_subpage = SettingsSubpage::Family;
                                if !this.state.families.is_empty() {
                                    this.state.settings_family_setup_open = false;
                                }
                            } else {
                                this.state.onboarding_step = OnboardingStep::Choose;
                            }
                            this.persist_navigation();
                            this.save_web_session();
                            this.state.set_toast(
                                umuryango_i18n::t_args(
                                    locale,
                                    |m| m.onboarding.join_request_sent,
                                    &[("family_name", &joined.family_name)],
                                ),
                                false,
                            );
                            cx.notify();
                            this.refresh_active_scope(cx);
                        } else {
                            let fam = joined.family;
                            if !this.state.families.iter().any(|f| f.id == joined.family_id) {
                                this.state.families.push(FamilyWithRole {
                                    id: fam.id,
                                    name: fam.name.clone(),
                                    description: fam.description.clone(),
                                    currency: fam.currency.clone(),
                                    role: joined.role,
                                    relationship_role: Some(rel_slug.clone()),
                                    invite_code: fam.invite_code.clone(),
                                    created_by: Some(fam.created_by),
                                    joined_at: fam.created_at,
                                });
                            }
                            this.state.switch_scope(
                                LedgerScope::Family {
                                    family_id: joined.family_id,
                                },
                                Some(joined.family_name),
                                fam.invite_code,
                                joined.role,
                                None,
                            );
                            if from_settings {
                                this.state.current_screen = Screen::Settings;
                                this.state.settings_subpage = SettingsSubpage::Family;
                                this.state.settings_family_id = Some(joined.family_id);
                                this.state.settings_family_setup_open = false;
                                this.state.settings_inputs_dirty = true;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| {
                                        m.onboarding.joined_family_success
                                    }),
                                    false,
                                );
                            } else {
                                this.state.onboarding_step = OnboardingStep::Choose;
                                this.state.current_screen = Screen::Dashboard;
                                this.state.set_toast(
                                    Translator::t_dyn(locale, terms::CONTINUE_TO_DASHBOARD, None),
                                    false,
                                );
                            }
                            this.persist_navigation();
                            this.save_web_session();
                            cx.notify();
                            if from_settings {
                                this.refresh_settings_family_members(cx);
                            }
                            this.refresh_active_scope(cx);
                        }
                    }
                    Err((401, _)) => {
                        this.handle_session_expired(cx);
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

    pub(crate) fn handle_web_join_request_decision(
        &mut self,
        family_id: Uuid,
        request_id: Uuid,
        accept: bool,
        cx: &mut Context<Self>,
    ) {
        let Some(token) = self.state.auth_token.clone() else {
            self.handle_session_expired(cx);
            return;
        };
        let locale = self.state.locale;
        let requester_name = self
            .state
            .family_join_requests
            .iter()
            .chain(self.state.settings_family_join_requests.iter())
            .find(|r| r.id == request_id)
            .map(|r| r.full_name.clone())
            .unwrap_or_default();

        self.state.is_busy = true;
        cx.notify();

        let (api_base, _) = crate::api_bridge::resolve_api_urls();
        let action = if accept { "accept" } else { "decline" };
        let toast_key = if accept {
            "members.request_accepted_toast"
        } else {
            "members.request_declined_toast"
        };

        cx.spawn(async move |this, cx| {
            let url = format!(
                "{api_base}/api/v1/families/{family_id}/join-requests/{request_id}/{action}"
            );
            let res =
                web_fetch_json::<serde_json::Value>("POST", &url, None, Some(&token), locale).await;

            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(_) => {
                        this.state
                            .family_join_requests
                            .retain(|r| r.id != request_id);
                        this.state
                            .settings_family_join_requests
                            .retain(|r| r.id != request_id);
                        this.state.set_toast(
                            umuryango_i18n::t_dyn_args(
                                locale,
                                toast_key,
                                &[("name", &requester_name)],
                            ),
                            false,
                        );
                        this.refresh_active_scope(cx);
                        this.refresh_settings_family_members(cx);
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
