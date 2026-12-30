//! Settings hub navigation, profile management, family leadership administration,
//! system/light/dark appearance sync, notification preferences, and device sessions.

#[cfg(not(target_arch = "wasm32"))]
use std::time::Duration;

use chrono::{Datelike, Utc};
use gpui_kit::{Context, Window, WindowAppearance};
use umuryango_core_domain::models::{FamilyRole, UpdateProfileRequest};
use uuid::Uuid;

use crate::RootView;
#[cfg(not(target_arch = "wasm32"))]
use crate::actions_auth_oauth::{can_use_browser_oauth_fallback, open_oauth_browser_url};
use crate::actions_auth_oauth::{
    normalize_registration_gender, normalize_rw_phone_input, validate_birth_date,
};
use crate::common::sanitize_phone_digits;
use crate::state::{CornerRadiusPreset, Screen, SettingsSubpage, ThemePreferenceMode};
use crate::theme::ThemeMode;

pub(crate) fn is_window_dark(window: &Window) -> bool {
    matches!(
        window.appearance(),
        WindowAppearance::Dark | WindowAppearance::VibrantDark
    )
}

/// Converts a stored phone number (e.g. `+250788123456`) into local digits for `PhoneInput`.
pub(crate) fn rw_phone_local_digits(raw: &str) -> String {
    let trimmed = raw.trim();
    if let Some(rest) = trimmed.strip_prefix("+250") {
        return sanitize_phone_digits(rest);
    }
    let digits = sanitize_phone_digits(trimmed);
    if digits.len() == 12 && digits.starts_with("250") {
        return digits[3..].to_string();
    }
    digits
}

impl RootView {
    pub(crate) fn default_settings_family_id(&self) -> Option<Uuid> {
        if let Some(fid) = self.state.settings_family_id
            && self.state.families.iter().any(|f| f.id == fid)
        {
            return Some(fid);
        }
        if let Some(active_fid) = self.state.active_family_id
            && self.state.families.iter().any(|f| f.id == active_fid)
        {
            return Some(active_fid);
        }
        self.state
            .families
            .iter()
            .find(|f| f.role == FamilyRole::Head)
            .or_else(|| self.state.families.first())
            .map(|f| f.id)
    }

    pub(crate) fn sync_settings_drafts_and_inputs(
        &mut self,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.settings_profile_name_draft = self.state.user_name.clone();
        self.state.settings_profile_phone_draft = rw_phone_local_digits(&self.state.user_phone);
        self.state.settings_profile_gender_draft =
            normalize_registration_gender(&self.state.user_gender);
        if let Some(dob) = self.state.user_birth_date {
            self.state.settings_profile_birth_day = Some(dob.day());
            self.state.settings_profile_birth_month = Some(dob.month());
            self.state.settings_profile_birth_year = Some(dob.year());
        } else {
            self.state.settings_profile_birth_day = None;
            self.state.settings_profile_birth_month = None;
            self.state.settings_profile_birth_year = None;
        }

        let target_fid = self.default_settings_family_id();
        self.state.settings_family_id = target_fid;
        if let Some(fam) = target_fid.and_then(|id| self.state.families.iter().find(|f| f.id == id))
        {
            self.state.settings_family_name_draft = fam.name.clone();
            self.state.settings_family_desc_draft = fam.description.clone().unwrap_or_default();
        } else {
            self.state.settings_family_name_draft.clear();
            self.state.settings_family_desc_draft.clear();
        }
        self.state.settings_family_invite_phone.clear();

        self.settings_inputs
            .sync_from_state(&self.state, window, cx);
    }

    pub fn open_family_settings(&mut self, cx: &mut Context<Self>) {
        self.select_screen(Screen::Settings, cx);
        self.state.settings_family_setup_open = true;
        self.open_settings_subpage(SettingsSubpage::Family, cx);
    }

    pub fn toggle_settings_family_setup(&mut self, cx: &mut Context<Self>) {
        self.state.settings_family_setup_open = !self.state.settings_family_setup_open;
        cx.notify();
    }

    pub fn set_settings_family_setup_open(&mut self, open: bool, cx: &mut Context<Self>) {
        if self.state.settings_family_setup_open != open {
            self.state.settings_family_setup_open = open;
            cx.notify();
        }
    }

    pub fn set_settings_family_setup_tab(
        &mut self,
        tab: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if self.state.is_busy {
            return;
        }
        let clamped = tab.min(1);
        self.state.settings_family_setup_tab = clamped;
        if clamped == 1 {
            self.onboarding_inputs.focus_join_code(window, cx);
        }
        cx.notify();
    }

    pub fn open_settings_subpage(&mut self, subpage: SettingsSubpage, cx: &mut Context<Self>) {
        self.state.settings_subpage = subpage;
        self.state.settings_inputs_dirty = true;
        if subpage == SettingsSubpage::Family {
            self.state.settings_family_detail_open = false;
            self.state.settings_family_setup_open = false;
            self.state.settings_family_id = self.default_settings_family_id();
            self.refresh_settings_family_members(cx);
        } else if subpage == SettingsSubpage::Devices {
            self.register_current_device(cx);
            self.refresh_devices(cx);
        } else if subpage == SettingsSubpage::Currency {
            self.refresh_currency_rates(false, cx);
        }
        cx.notify();
    }

    pub fn settings_go_back(&mut self, cx: &mut Context<Self>) {
        if self.state.settings_subpage == SettingsSubpage::Family
            && self.state.settings_family_detail_open
        {
            self.state.settings_family_detail_open = false;
            self.state.settings_family_setup_open = false;
            cx.notify();
            return;
        }
        if self.state.settings_subpage != SettingsSubpage::Main {
            self.state.settings_subpage = SettingsSubpage::Main;
            self.state.settings_family_setup_open = false;
            self.state.settings_inputs_dirty = true;
            cx.notify();
            return;
        }
        let target = self
            .state
            .settings_return_screen
            .take()
            .filter(|s| *s != Screen::Settings)
            .unwrap_or(Screen::Dashboard);
        self.select_screen(target, cx);
    }

    pub fn sync_system_appearance(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        if self.state.theme_preference != ThemePreferenceMode::System {
            return false;
        }
        let target_mode = if is_window_dark(window) {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        if self.state.theme_mode == target_mode {
            return false;
        }
        let db_lock = self.db.as_ref().and_then(|d| d.lock().ok());
        self.state.set_theme_mode(target_mode, db_lock.as_deref());
        self.state.theme.apply_to_kit(cx);
        true
    }

    pub fn set_theme_preference(
        &mut self,
        pref: ThemePreferenceMode,
        window: &Window,
        cx: &mut Context<Self>,
    ) {
        self.state.theme_preference = pref;
        let target_mode = match pref {
            ThemePreferenceMode::System => {
                if is_window_dark(window) {
                    ThemeMode::Dark
                } else {
                    ThemeMode::Light
                }
            }
            ThemePreferenceMode::Light => ThemeMode::Light,
            ThemePreferenceMode::Dark => ThemeMode::Dark,
        };
        let db_lock = self.db.as_ref().and_then(|d| d.lock().ok());
        self.state.set_theme_mode(target_mode, db_lock.as_deref());
        if let Some(ref locked) = db_lock {
            self.state.save_settings_to_db(locked);
        }
        drop(db_lock);
        self.state.theme.apply_to_kit(cx);
        cx.notify();
    }

    pub fn set_radius_preset(&mut self, preset: CornerRadiusPreset, cx: &mut Context<Self>) {
        self.state.set_radius_preset(preset);
        let db_lock = self.db.as_ref().and_then(|d| d.lock().ok());
        if let Some(ref locked) = db_lock {
            self.state.save_settings_to_db(locked);
        }
        drop(db_lock);
        self.state.theme.apply_to_kit(cx);
        cx.notify();
    }

    fn persist_and_sync_theme_config(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let cfg = self.state.theme_config.clone();
        let db_lock = self.db.as_ref().and_then(|d| d.lock().ok());
        self.state.set_theme_config(cfg.clone(), db_lock.as_deref());
        drop(db_lock);
        let brand_hex = cfg.primary;
        let hero_hex = cfg.hero_accent;
        self.settings_inputs
            .brand_hex_input
            .update(cx, |input, cx| input.set_value(brand_hex, window, cx));
        self.settings_inputs
            .hero_hex_input
            .update(cx, |input, cx| input.set_value(hero_hex, window, cx));
        self.state.theme.apply_to_kit(cx);
        cx.notify();
    }

    pub fn apply_theme_preset(
        &mut self,
        preset: crate::theme_presets::ThemePreset,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.state.theme_config = preset.to_config();
        self.persist_and_sync_theme_config(window, cx);
    }

    pub fn set_brand_accent_color(
        &mut self,
        raw_hex: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if crate::theme_presets::apply_brand_accent(&mut self.state.theme_config, raw_hex).is_none()
        {
            let msg = umuryango_i18n::t(self.state.locale, |m| m.settings.invalid_hex_toast);
            self.state.set_toast(msg, true);
            cx.notify();
            return;
        }
        self.persist_and_sync_theme_config(window, cx);
    }

    pub fn set_hero_accent_color(
        &mut self,
        raw_hex: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if crate::theme_presets::apply_hero_accent(&mut self.state.theme_config, raw_hex).is_none()
        {
            let msg = umuryango_i18n::t(self.state.locale, |m| m.settings.invalid_hex_toast);
            self.state.set_toast(msg, true);
            cx.notify();
            return;
        }
        self.persist_and_sync_theme_config(window, cx);
    }

    pub fn apply_custom_brand_hex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self
            .settings_inputs
            .brand_hex_input
            .read(cx)
            .value()
            .to_string();
        self.set_brand_accent_color(&raw, window, cx);
    }

    pub fn apply_custom_hero_hex(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let raw = self
            .settings_inputs
            .hero_hex_input
            .read(cx)
            .value()
            .to_string();
        self.set_hero_accent_color(&raw, window, cx);
    }

    pub fn reset_theme_customization(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.state.theme_config = crate::theme::ThemeConfig::default();
        self.state.set_radius_preset(CornerRadiusPreset::Default);
        self.persist_and_sync_theme_config(window, cx);
        let msg = umuryango_i18n::t(self.state.locale, |m| m.settings.appearance_reset_toast);
        self.state.set_toast(msg, false);
        cx.notify();
    }

    pub fn set_profile_gender(&mut self, gender: &str, cx: &mut Context<Self>) {
        self.state.settings_profile_gender_draft = normalize_registration_gender(gender);
        cx.notify();
    }

    pub fn save_profile_settings(&mut self, cx: &mut Context<Self>) {
        if self.state.is_busy {
            return;
        }
        let locale = self.state.locale;
        let full_name = self.state.settings_profile_name_draft.trim().to_string();
        if full_name.is_empty() {
            self.state
                .set_toast(umuryango_i18n::t(locale, |m| m.auth.full_name_required), true);
            cx.notify();
            return;
        }

        let phone = match normalize_rw_phone_input(&self.state.settings_profile_phone_draft) {
            Ok(p) => p,
            Err(key) => {
                self.state.set_toast(umuryango_i18n::t_dyn(locale, key), true);
                cx.notify();
                return;
            }
        };

        let birth_date = match (
            self.state.settings_profile_birth_day,
            self.state.settings_profile_birth_month,
            self.state.settings_profile_birth_year,
        ) {
            (None, None, None) => self.state.user_birth_date,
            (d, m, y) => match validate_birth_date(d, m, y, Utc::now().date_naive()) {
                Ok(dob) => Some(dob),
                Err(key) => {
                    self.state.set_toast(umuryango_i18n::t_dyn(locale, key), true);
                    cx.notify();
                    return;
                }
            },
        };

        let gender = normalize_registration_gender(&self.state.settings_profile_gender_draft);

        #[cfg(not(target_arch = "wasm32"))]
        {
            self.state.is_busy = true;
            cx.notify();

            let client = self.api.client.clone();
            let req = UpdateProfileRequest {
                full_name: Some(full_name),
                birth_date,
                phone: Some(phone),
                gender: Some(gender),
                avatar_url: None,
                regenerate_avatar: false,
            };
            let fut = self
                .api
                .run(async move { client.update_profile(&req).await });
            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| {
                    this.state.is_busy = false;
                    match res {
                        Ok(user) => {
                            this.apply_updated_user_profile(user);
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.profile_saved),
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
            let req = UpdateProfileRequest {
                full_name: Some(full_name),
                birth_date,
                phone: Some(phone),
                gender: Some(gender),
                avatar_url: None,
                regenerate_avatar: false,
            };
            self.patch_profile_web(req, "settings.profile_saved", cx);
        }
    }

    #[cfg(target_arch = "wasm32")]
    fn patch_profile_web(
        &mut self,
        req: UpdateProfileRequest,
        success_key: &'static str,
        cx: &mut Context<Self>,
    ) {
        let locale = self.state.locale;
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
            let url = format!("{api_base}/api/v1/auth/profile");
            let res = crate::web_platform::web_fetch_json::<umuryango_core_domain::models::User>(
                "PATCH",
                &url,
                Some(&body),
                Some(&token),
                locale,
            )
            .await;
            let _ = this.update(cx, |this, cx| {
                this.state.is_busy = false;
                match res {
                    Ok(user) => {
                        this.apply_updated_user_profile(user);
                        this.save_web_session();
                        this.state
                            .set_toast(umuryango_i18n::t_dyn(locale, success_key), false);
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

    pub fn regenerate_profile_avatar(&mut self, cx: &mut Context<Self>) {
        if self.state.is_busy {
            return;
        }
        let locale = self.state.locale;
        #[cfg(not(target_arch = "wasm32"))]
        {
            self.state.is_busy = true;
            cx.notify();
            let client = self.api.client.clone();
            let req = UpdateProfileRequest {
                full_name: None,
                birth_date: None,
                phone: None,
                gender: None,
                avatar_url: None,
                regenerate_avatar: true,
            };
            let fut = self
                .api
                .run(async move { client.update_profile(&req).await });
            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| {
                    this.state.is_busy = false;
                    match res {
                        Ok(user) => {
                            this.apply_updated_user_profile(user);
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.avatar_updated),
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
            let _ = locale;
            let req = UpdateProfileRequest {
                full_name: None,
                birth_date: None,
                phone: None,
                gender: None,
                avatar_url: None,
                regenerate_avatar: true,
            };
            self.patch_profile_web(req, "settings.avatar_updated", cx);
        }
    }

    pub fn upload_profile_avatar(&mut self, cx: &mut Context<Self>) {
        if self.state.is_busy {
            return;
        }
        let locale = self.state.locale;
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        {
            let prompt: gpui_kit::SharedString =
                umuryango_i18n::t(locale, |m| m.settings.pick_avatar_prompt).into();
            let receiver = cx.prompt_for_paths(gpui_kit::PathPromptOptions {
                files: true,
                directories: false,
                multiple: false,
                prompt: Some(prompt),
            });
            cx.spawn(async move |this, cx| {
                let Ok(Ok(Some(paths))) = receiver.await else {
                    return;
                };
                let Some(path) = paths.into_iter().next() else {
                    return;
                };
                let Ok(bytes) = std::fs::read(&path) else {
                    let _ = this.update(cx, |this, cx| {
                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                            true,
                        );
                        cx.notify();
                    });
                    return;
                };
                if bytes.is_empty() {
                    let _ = this.update(cx, |this, cx| {
                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                            true,
                        );
                        cx.notify();
                    });
                    return;
                }
                let filename = path
                    .file_name()
                    .and_then(|n| n.to_str())
                    .unwrap_or("avatar.jpg")
                    .to_string();

                let draft = match crate::avatar_crop::AvatarCropDraft::from_bytes(filename, &bytes)
                {
                    Ok(d) => d,
                    Err(_) => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                                true,
                            );
                            cx.notify();
                        });
                        return;
                    }
                };

                let _ = this.update(cx, |this, cx| {
                    this.avatar_crop = Some(draft);
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(target_os = "android")]
        {
            self.state.set_toast(
                umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                true,
            );
            cx.notify();
        }
        #[cfg(target_arch = "wasm32")]
        {
            cx.spawn(async move |this, cx| {
                let picked = crate::web_platform::web_pick_image_file().await;
                let Ok(Some((filename, bytes))) = picked else {
                    return;
                };
                if bytes.is_empty() {
                    let _ = this.update(cx, |this, cx| {
                        this.state.set_toast(
                            umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                            true,
                        );
                        cx.notify();
                    });
                    return;
                }
                let draft = match crate::avatar_crop::AvatarCropDraft::from_bytes(filename, &bytes)
                {
                    Ok(d) => d,
                    Err(_) => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                                true,
                            );
                            cx.notify();
                        });
                        return;
                    }
                };
                let _ = this.update(cx, |this, cx| {
                    this.avatar_crop = Some(draft);
                    cx.notify();
                });
            })
            .detach();
        }
    }

    pub fn adjust_avatar_crop(
        &mut self,
        delta_zoom: f32,
        delta_x: f32,
        delta_y: f32,
        rotate_90: bool,
        cx: &mut Context<Self>,
    ) {
        if let Some(ref mut draft) = self.avatar_crop {
            draft.zoom = (draft.zoom + delta_zoom).clamp(1.0, 3.0);
            draft.offset_x = (draft.offset_x + delta_x).clamp(-1.0, 1.0);
            draft.offset_y = (draft.offset_y + delta_y).clamp(-1.0, 1.0);
            if rotate_90 {
                draft.rotation_quarters = (draft.rotation_quarters + 1) % 4;
            }
            draft.refresh_preview();
            cx.notify();
        }
    }

    pub fn reset_avatar_crop(&mut self, cx: &mut Context<Self>) {
        if let Some(ref mut draft) = self.avatar_crop {
            draft.reset();
            cx.notify();
        }
    }

    pub fn cancel_avatar_crop(&mut self, cx: &mut Context<Self>) {
        self.avatar_crop = None;
        cx.notify();
    }

    pub fn confirm_avatar_crop_upload(&mut self, cx: &mut Context<Self>) {
        if self.state.is_busy {
            return;
        }
        let locale = self.state.locale;
        #[cfg(target_arch = "wasm32")]
        {
            let Some(ref draft) = self.avatar_crop else {
                return;
            };
            let bytes = match draft.export_jpeg() {
                Ok(b) => b,
                Err(_) => {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                        true,
                    );
                    cx.notify();
                    return;
                }
            };
            let Some(token) = self.state.auth_token.clone() else {
                self.handle_session_expired(cx);
                return;
            };

            self.state.is_busy = true;
            cx.notify();

            let (api_base, _) = crate::api_bridge::resolve_api_urls();
            cx.spawn(async move |this, cx| {
                let url = format!("{api_base}/api/v1/auth/profile/avatar");
                let res = crate::web_platform::web_upload_multipart_file::<
                    umuryango_core_domain::models::User,
                >(
                    &url,
                    "file",
                    "avatar.jpg",
                    "image/jpeg",
                    &bytes,
                    Some(&token),
                    locale,
                )
                .await;
                let _ = this.update(cx, |this, cx| {
                    this.state.is_busy = false;
                    match res {
                        Ok(user) => {
                            this.avatar_crop = None;
                            this.apply_updated_user_profile(user);
                            this.save_web_session();
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.avatar_updated),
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
        #[cfg(not(target_arch = "wasm32"))]
        {
            let Some(ref draft) = self.avatar_crop else {
                return;
            };
            let bytes = match draft.export_jpeg() {
                Ok(b) => b,
                Err(_) => {
                    self.state.set_toast(
                        umuryango_i18n::t(locale, |m| m.settings.avatar_invalid_file),
                        true,
                    );
                    cx.notify();
                    return;
                }
            };
            let filename = "avatar.jpg".to_string();
            let mime = "image/jpeg".to_string();

            self.state.is_busy = true;
            cx.notify();

            let client = self.api.client.clone();
            let fut = self
                .api
                .run(async move { client.upload_profile_avatar(filename, mime, bytes).await });
            cx.spawn(async move |this, cx| {
                let res = fut.await;
                let _ = this.update(cx, |this, cx| {
                    this.state.is_busy = false;
                    match res {
                        Ok(user) => {
                            this.avatar_crop = None;
                            this.apply_updated_user_profile(user);
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.avatar_updated),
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
    }

    fn apply_updated_user_profile(&mut self, user: umuryango_core_domain::models::User) {
        let user_id = user.id;
        let birth_date = user.birth_date;
        self.state.user_name = user.full_name;
        self.state.user_phone = user.phone;
        self.state.user_email = user
            .email
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        self.state.user_birth_date = birth_date;
        self.state.user_gender =
            umuryango_core_domain::models::FamilyRelationship::normalize_gender(&user.gender)
                .to_string();
        self.state.user_avatar_url = user
            .avatar_url
            .as_deref()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .map(ToOwned::to_owned);
        for member in self
            .state
            .family_members
            .iter_mut()
            .chain(self.state.settings_family_members.iter_mut())
            .filter(|m| m.user_id == user_id)
        {
            member.full_name = self.state.user_name.clone();
            member.phone = self.state.user_phone.clone();
            member.avatar_url = self.state.user_avatar_url.clone();
            member.birth_date = birth_date;
        }
        self.state.settings_inputs_dirty = true;
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref db_arc) = self.db
            && let Ok(locked) = db_arc.lock()
        {
            self.state.save_session_to_db(&locked);
            let fam_repo = crate::db_facade::FamilyCacheRepository::new(&locked);
            if let Some(fid) = self.state.active_family_id
                && !self.state.family_members.is_empty()
            {
                let _ = fam_repo.replace_family_members(fid, &self.state.family_members);
            }
            if let Some(fid) = self.state.settings_family_id
                && !self.state.settings_family_members.is_empty()
            {
                let _ = fam_repo.replace_family_members(fid, &self.state.settings_family_members);
            }
        }
        #[cfg(not(target_arch = "wasm32"))]
        if let Some(ref db_arc) = self.db
            && let Some(ref avatar_url) = self.state.user_avatar_url
            && (avatar_url.starts_with("https://") || avatar_url.starts_with("http://"))
        {
            let db_prefetch = std::sync::Arc::clone(db_arc);
            let urls = vec![avatar_url.clone()];
            drop(self.api.run(async move {
                crate::image_prefetch::prefetch_urls_into_db(db_prefetch, urls).await;
            }));
        }
    }

    #[cfg(not(target_arch = "wasm32"))]
    fn spawn_google_browser_link_poll(
        &mut self,
        state_token: String,
        locale: umuryango_i18n::Locale,
        cx: &mut Context<Self>,
    ) {
        let api = self.api.clone();
        cx.spawn(async move |this, cx| {
            for _ in 0..150 {
                cx.background_executor()
                    .timer(Duration::from_millis(1200))
                    .await;
                let still_pending = this
                    .update(cx, |this, _| {
                        this.state.settings_profile_google_link_pending
                    })
                    .unwrap_or(false);
                if !still_pending {
                    return;
                }
                let client = api.client.clone();
                let tok = state_token.clone();
                let poll_res = api
                    .run(async move { client.poll_google_auth(&tok).await })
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
                            this.state.set_toast(
                                poll.error.unwrap_or_else(|| {
                                    umuryango_i18n::t(locale, |m| m.auth.google_auth_failed)
                                }),
                                true,
                            );
                            cx.notify();
                        });
                        return;
                    }
                    Ok(_) => continue,
                    Err(err) => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.settings_profile_google_link_pending = false;
                            this.state.set_toast(err.user_message(locale), true);
                            cx.notify();
                        });
                        return;
                    }
                }
            }
            let _ = this.update(cx, |this, cx| {
                this.state.settings_profile_google_link_pending = false;
                this.state.set_toast(
                    umuryango_i18n::t(locale, |m| m.auth.google_auth_cancelled),
                    true,
                );
                cx.notify();
            });
        })
        .detach();
    }

    pub fn start_google_email_link(&mut self, cx: &mut Context<Self>) {
        if self.state.is_busy || self.state.settings_profile_google_link_pending {
            return;
        }
        let locale = self.state.locale;

        #[cfg(target_os = "android")]
        {
            self.start_google_email_link_android(locale, cx);
            return;
        }

        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        {
            self.state.settings_profile_google_link_pending = true;
            cx.notify();

            let api = self.api.clone();
            let api_base_url = api.base_url();
            let client = api.client.clone();
            let start_fut = api.run(async move {
                client.set_locale(locale).await;
                client.start_google_link(Some(locale)).await
            });

            cx.spawn(async move |this, cx| {
                let start_res = start_fut.await;
                let _ = this.update(cx, |this, cx| {
                    match start_res {
                        Ok(start)
                            if can_use_browser_oauth_fallback(&api_base_url, &start.auth_url) =>
                        {
                            if let Err(err) = open_oauth_browser_url(&start.auth_url, cx) {
                                this.state.settings_profile_google_link_pending = false;
                                this.state.set_toast(err, true);
                            } else {
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.settings.google_link_opening),
                                    false,
                                );
                                this.spawn_google_browser_link_poll(start.state, locale, cx);
                            }
                        }
                        Ok(_) => {
                            this.state.settings_profile_google_link_pending = false;
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.auth.google_auth_not_configured),
                                true,
                            );
                        }
                        Err(err) => {
                            this.state.settings_profile_google_link_pending = false;
                            let msg = match &err {
                                umuryango_api_client::ApiClientError::ServerError {
                                    status: 409,
                                    ..
                                } => umuryango_i18n::t(locale, |m| m.auth.google_auth_not_configured),
                                _ => err.user_message(locale),
                            };
                            this.state.set_toast(msg, true);
                        }
                    }
                    cx.notify();
                });
            })
            .detach();
        }
        #[cfg(target_arch = "wasm32")]
        {
            let _ = locale;
            let req = UpdateProfileRequest {
                full_name: None,
                birth_date: None,
                phone: None,
                gender: None,
                avatar_url: None,
                regenerate_avatar: true,
            };
            self.patch_profile_web(req, "settings.avatar_updated", cx);
        }
    }

    #[cfg(target_os = "android")]
    fn start_google_email_link_android(
        &mut self,
        locale: umuryango_i18n::Locale,
        cx: &mut Context<Self>,
    ) {
        use crate::actions_auth_oauth::should_fallback_android_google_to_browser;
        use crate::auth_android::{
            AndroidGoogleAuthOutcome, outcome_error_message_key, resolve_web_client_id,
            sign_in_with_google,
        };

        self.state.settings_profile_google_link_pending = true;
        self.state.set_toast(
            umuryango_i18n::t(locale, |m| m.auth.google_auth_signing_in),
            false,
        );
        cx.notify();

        let api = self.api.clone();
        let api_base_url = api.base_url();
        let compile_time_client_id = resolve_web_client_id(None);

        cx.spawn(async move |this, cx| {
            let web_client_id = match compile_time_client_id {
                Some(id) => Some(id),
                None => {
                    let client = api.client.clone();
                    let cfg_res = api
                        .run(async move {
                            client.set_locale(locale).await;
                            client.get_google_mobile_config().await
                        })
                        .await;
                    match cfg_res {
                        Ok(cfg) if !cfg.web_client_id.trim().is_empty() => {
                            Some(cfg.web_client_id)
                        }
                        Ok(_) => None,
                        Err(umuryango_api_client::ApiClientError::ServerError {
                            status: 409,
                            ..
                        }) => {
                            let _ = this.update(cx, |this, cx| {
                                this.state.settings_profile_google_link_pending = false;
                                this.state.set_toast(
                                    umuryango_i18n::t(locale, |m| m.auth.google_auth_not_configured),
                                    true,
                                );
                                cx.notify();
                            });
                            return;
                        }
                        Err(err) => {
                            tracing::warn!(
                                error = %err.user_message(locale),
                                "Failed to fetch mobile Google config for linking; trying browser fallback"
                            );
                            None
                        }
                    }
                }
            };

            let fallback_key = if let Some(ref client_id) = web_client_id {
                let outcome = sign_in_with_google(client_id).await;
                match outcome {
                    AndroidGoogleAuthOutcome::Success { id_token } => {
                        let client = api.client.clone();
                        let link_res = api
                            .run(async move {
                                client.set_locale(locale).await;
                                client.google_mobile_link(&id_token, Some(locale)).await
                            })
                            .await;

                        let _ = this.update(cx, |this, cx| {
                            this.state.settings_profile_google_link_pending = false;
                            match link_res {
                                Ok(user) => {
                                    this.apply_updated_user_profile(user);
                                    this.state.set_toast(
                                        umuryango_i18n::t(locale, |m| m.settings.google_link_success),
                                        false,
                                    );
                                }
                                Err(err) => {
                                    if err.is_unauthorized()
                                        && !matches!(
                                            err,
                                            umuryango_api_client::ApiClientError::ServerError { .. }
                                        )
                                    {
                                        this.handle_session_expired(cx);
                                        return;
                                    }
                                    let msg = match &err {
                                        umuryango_api_client::ApiClientError::ServerError {
                                            status: 401,
                                            message,
                                            ..
                                        } if message.trim().is_empty() => umuryango_i18n::t(
                                            locale,
                                            |m| m.auth.google_auth_invalid_token,
                                        ),
                                        _ => err.user_message(locale),
                                    };
                                    this.state.set_toast(msg, true);
                                }
                            }
                            cx.notify();
                        });
                        return;
                    }
                    AndroidGoogleAuthOutcome::Cancelled => {
                        let _ = this.update(cx, |this, cx| {
                            this.state.settings_profile_google_link_pending = false;
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.auth.google_auth_cancelled_native),
                                false,
                            );
                            cx.notify();
                        });
                        return;
                    }
                    other => {
                        if !should_fallback_android_google_to_browser(&other) {
                            let _ = this.update(cx, |this, cx| {
                                this.state.settings_profile_google_link_pending = false;
                                cx.notify();
                            });
                            return;
                        }
                        tracing::warn!(
                            outcome = ?other,
                            "Android Credential Manager Google link unavailable; trying browser OAuth fallback"
                        );
                        outcome_error_message_key(&other).unwrap_or("auth.google_auth_failed")
                    }
                }
            } else {
                "auth.google_auth_not_configured"
            };

            let client = api.client.clone();
            let start_res = api
                .run(async move {
                    client.set_locale(locale).await;
                    client.start_google_link(Some(locale)).await
                })
                .await;

            let _ = this.update(cx, |this, cx| {
                match start_res {
                    Ok(start) if can_use_browser_oauth_fallback(&api_base_url, &start.auth_url) => {
                        if open_oauth_browser_url(&start.auth_url, cx).is_ok() {
                            this.state.set_toast(
                                umuryango_i18n::t(locale, |m| m.settings.google_link_opening),
                                false,
                            );
                            this.spawn_google_browser_link_poll(start.state, locale, cx);
                        } else {
                            this.state.settings_profile_google_link_pending = false;
                            this.state
                                .set_toast(umuryango_i18n::t_dyn(locale, fallback_key), true);
                        }
                    }
                    Ok(_) => {
                        this.state.settings_profile_google_link_pending = false;
                        this.state
                            .set_toast(umuryango_i18n::t_dyn(locale, fallback_key), true);
                    }
                    Err(umuryango_api_client::ApiClientError::ServerError {
                        status: 409,
                        ..
                    }) => {
                        this.state.settings_profile_google_link_pending = false;
                        this.state.set_toast(
                            umuryango_i18n::t_dyn(
                                locale,
                                if web_client_id.is_some() {
                                    fallback_key
                                } else {
                                    "auth.google_auth_not_configured"
                                },
                            ),
                            true,
                        );
                    }
                    Err(err) => {
                        this.state.settings_profile_google_link_pending = false;
                        let msg = if web_client_id.is_some() {
                            umuryango_i18n::t_dyn(locale, fallback_key)
                        } else {
                            err.user_message(locale)
                        };
                        this.state.set_toast(msg, true);
                    }
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn toggle_theme(&mut self, cx: &mut Context<Self>) {
        let db_lock = self.db.as_ref().and_then(|d| d.lock().ok());
        self.state.toggle_theme(db_lock.as_deref());
        self.state.theme_preference = if self.state.theme_mode == ThemeMode::Dark {
            ThemePreferenceMode::Dark
        } else {
            ThemePreferenceMode::Light
        };
        if let Some(ref locked) = db_lock {
            self.state.save_settings_to_db(locked);
        }
        self.state.theme.apply_to_kit(cx);
        cx.notify();
    }

    pub fn set_theme_mode(&mut self, is_dark: bool, cx: &mut Context<Self>) {
        let target_mode = if is_dark {
            ThemeMode::Dark
        } else {
            ThemeMode::Light
        };
        self.state.theme_preference = if is_dark {
            ThemePreferenceMode::Dark
        } else {
            ThemePreferenceMode::Light
        };
        let db_lock = self.db.as_ref().and_then(|d| d.lock().ok());
        if self.state.theme_mode != target_mode {
            self.state.set_theme_mode(target_mode, db_lock.as_deref());
            self.state.theme.apply_to_kit(cx);
        }
        if let Some(ref locked) = db_lock {
            self.state.save_settings_to_db(locked);
        }
        cx.notify();
    }
    pub fn open_external_link(&mut self, url: &str, cx: &mut Context<Self>) {
        #[cfg(target_arch = "wasm32")]
        {
            use umuryango_core_domain::platform::PlatformUrlOpener;
            let _ = crate::web_platform::WebOpenUrl.open_url(url);
            let _ = cx;
        }
        #[cfg(all(not(target_arch = "wasm32"), target_os = "android"))]
        {
            let _ = crate::updater::android::open_external_url(url);
            let _ = cx;
        }
        #[cfg(all(not(target_arch = "wasm32"), not(target_os = "android")))]
        {
            cx.open_url(url);
        }
    }
}

#[cfg(test)]
mod tests {
    use chrono::NaiveDate;

    use super::rw_phone_local_digits;
    use crate::actions_auth_oauth::{
        normalize_registration_gender, normalize_rw_phone_input, validate_birth_date,
    };

    #[test]
    fn profile_gender_and_dob_select_validation_enforce_binary_and_age_bounds() {
        assert_eq!(normalize_registration_gender("FEMALE"), "FEMALE");
        assert_eq!(normalize_registration_gender("OTHER"), "MALE");

        let today = NaiveDate::from_ymd_opt(2026, 6, 15).unwrap();
        assert_eq!(
            validate_birth_date(None, Some(5), Some(2000), today),
            Err("auth.dob_required")
        );
        assert_eq!(
            validate_birth_date(Some(1), Some(1), Some(2020), today),
            Err("auth.dob_invalid")
        );
        assert_eq!(
            validate_birth_date(Some(20), Some(12), Some(1998), today),
            NaiveDate::from_ymd_opt(1998, 12, 20).ok_or("auth.dob_invalid")
        );
    }

    #[test]
    fn profile_phone_local_digits_roundtrips_with_rw_normalization() {
        assert_eq!(rw_phone_local_digits("+250788123456"), "788123456");
        assert_eq!(rw_phone_local_digits("250788123456"), "788123456");
        assert_eq!(rw_phone_local_digits("0788123456"), "0788123456");
        assert_eq!(
            normalize_rw_phone_input(&rw_phone_local_digits("+250788123456")),
            Ok("+250788123456".to_string())
        );
    }
}
