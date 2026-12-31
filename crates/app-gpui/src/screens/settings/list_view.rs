//! Root Settings grouped vertical list matching the clean mobile-first reference design.

use gpui_kit::prelude::*;
use gpui_kit::{Context, InteractiveElement, IntoElement, ParentElement, Styled, div, px};
use umuryango_core_domain::models::{FamilyRole, ThemePreferenceMode};
use umuryango_i18n::{Locale, t};

use super::SettingsScreenInputs;
use super::{settings_list_row, settings_list_row_with_leading, settings_section_label};
use crate::RootView;
use crate::common::avatar::normalize_avatar_url;
use crate::common::currencies::CURRENCIES;
use crate::common::{Avatar, AvatarSize, Button, Input, Separator};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::{AppState, SettingsSubpage};
use crate::theme::SemanticTheme;

fn matches_query(
    query: &str,
    title: &str,
    subtitle: Option<&str>,
    value: Option<&str>,
    keywords: &str,
) -> bool {
    if query.is_empty() {
        return true;
    }
    let haystack = format!(
        "{} {} {} {}",
        title,
        subtitle.unwrap_or(""),
        value.unwrap_or(""),
        keywords
    )
    .to_lowercase();
    query
        .split_whitespace()
        .all(|token| haystack.contains(token))
}

pub(super) fn render(
    state: &AppState,
    inputs: &SettingsScreenInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let query = inputs
        .settings_search
        .read(cx)
        .value()
        .trim()
        .to_lowercase();
    let language_value = match loc {
        Locale::En => t(loc, |m| m.auth.locale_english),
        Locale::Rw => t(loc, |m| m.auth.locale_kinyarwanda),
    };
    let appearance_value = match state.theme_preference {
        ThemePreferenceMode::System => t(loc, |m| m.settings.appearance_system),
        ThemePreferenceMode::Light => t(loc, |m| m.common.light_mode),
        ThemePreferenceMode::Dark => t(loc, |m| m.common.dark_mode),
    };
    let active_family_sub = state
        .active_family_name
        .clone()
        .or_else(|| state.families.first().map(|f| f.name.clone()))
        .unwrap_or_else(|| t(loc, |m| m.settings.none_family));

    let family_badge = state
        .families
        .iter()
        .find(|f| Some(f.id) == state.settings_family_id || Some(f.id) == state.active_family_id)
        .or_else(|| state.families.first())
        .map(|f| match f.role {
            FamilyRole::Head => t(loc, |m| m.members.role_head_short),
            FamilyRole::Custodian => t(loc, |m| m.members.role_custodian_short),
            FamilyRole::Member => t(loc, |m| m.members.role_member_short),
        });

    let profile_sub = {
        let mut parts = Vec::new();
        if !state.user_name.trim().is_empty() {
            parts.push(state.user_name.trim().to_string());
        }
        if !state.user_phone.trim().is_empty() {
            parts.push(state.user_phone.trim().to_string());
        }
        if parts.is_empty() {
            None
        } else {
            Some(parts.join(" · "))
        }
    };

    let profile_leading = if normalize_avatar_url(state.user_avatar_url.as_deref()).is_some() {
        Avatar::from_profile(
            &state.user_name,
            state.user_avatar_url.as_deref(),
            AvatarSize::Sm,
            theme,
        )
        .into_any_element()
    } else {
        app_icon(AppIcon::User, IconSize::Md, IconTone::Muted, theme).into_any_element()
    };

    let unread_val = (state.unread_notifications_count > 0)
        .then(|| state.unread_notifications_count.to_string());
    let devices_val =
        (!state.user_devices.is_empty()).then(|| state.user_devices.len().to_string());
    let version_val = format!("v{}", env!("CARGO_PKG_VERSION"));

    let profile_title = t(loc, |m| m.settings.profile_title);
    let family_title = t(loc, |m| m.settings.family_title);
    let language_title = t(loc, |m| m.settings.language_short);
    let currency_title = t(loc, |m| m.settings.currency_title);
    let appearance_title = t(loc, |m| m.settings.appearance_title);
    let notifications_title = t(loc, |m| m.notifications.title);
    let devices_title = t(loc, |m| m.settings.devices_title);
    let about_title = t(loc, |m| m.settings.about_app);

    let currency_keywords = {
        let mut kw = String::from(
            "currency money rwanda rwandan franc dollar euro pound kenya uganda tanzania burundi congo south africa nigeria ghana uae china canada switzerland rate exchange fx ifaranga amafaranga",
        );
        for c in CURRENCIES {
            kw.push(' ');
            kw.push_str(c.code);
            kw.push(' ');
            kw.push_str(c.name);
            kw.push(' ');
            kw.push_str(c.symbol);
            kw.push(' ');
            kw.push_str(c.country_iso);
        }
        kw
    };

    let show_profile = matches_query(
        &query,
        &profile_title,
        profile_sub.as_deref(),
        None,
        "account profile name phone rwanda +250 avatar photo password security gender male female birthday email umwirondoro telefoni izina ijambobanga",
    );
    let show_family = matches_query(
        &query,
        &family_title,
        Some(&active_family_sub),
        family_badge.as_deref(),
        "family umuryango kigali rwanda invite join members role head custodian description leader abanyamuryango ubutumire",
    );
    let show_account = show_profile || show_family;

    let show_language = matches_query(
        &query,
        &language_title,
        None,
        Some(&language_value),
        "language locale english kinyarwanda ikinyarwanda rwanda ururimi translation",
    );
    let show_currency = !state.is_currency_offline()
        && matches_query(
            &query,
            &currency_title,
            None,
            Some(&state.display_currency),
            &currency_keywords,
        );
    let appearance_keywords = format!(
        "appearance theme dark light system mode color colors hex preset palette brand accent balance hero gold emerald sapphire slate obsidian rose purple corner radius sharp subtle default rounded pill border shape customize ui amabara umukara urumuri imiterere {} {} {} {} {} {} {} {} {}",
        t(loc, |m| m.settings.appearance_mode),
        t(loc, |m| m.settings.theme_presets_title),
        t(loc, |m| m.settings.brand_color_title),
        t(loc, |m| m.settings.hero_color_title),
        t(loc, |m| m.settings.corner_radius),
        t(loc, |m| m.settings.corner_radius_desc),
        t(loc, |m| m.settings.radius_sharp),
        t(loc, |m| m.settings.radius_rounded),
        t(loc, |m| m.settings.radius_pill),
    );
    let show_appearance = matches_query(
        &query,
        &appearance_title,
        None,
        Some(&appearance_value),
        &appearance_keywords,
    );
    let show_notifications = matches_query(
        &query,
        &notifications_title,
        None,
        unread_val.as_deref(),
        "notifications alerts sound push lock screen hide balance sms momo mtn airtel bank share reminders integuza ibibutsa",
    );
    let show_preferences = show_language || show_currency || show_appearance || show_notifications;

    let show_devices = matches_query(
        &query,
        &devices_title,
        None,
        devices_val.as_deref(),
        "devices security sessions login active windows android phone desktop ibikoresho",
    );
    let show_about = matches_query(
        &query,
        &about_title,
        None,
        Some(&version_val),
        "about app version update check ota release notes terms privacy legal familion rwanda ibyerekeye verisiyo",
    );
    let show_security = show_devices || show_about;
    let has_any_match = show_account || show_preferences || show_security;

    let search_input_entity = inputs.settings_search.clone();
    let has_query = !query.is_empty();

    div()
        .id("settings-main-list")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(4.0))
        // Clean flat search bar (no floating label) with instant clear button
        .child(
            div().pb(px(10.0)).child(
                div()
                    .w_full()
                    .h(px(38.0))
                    .px(px(12.0))
                    .rounded(theme.radius_lg())
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(app_icon(
                        AppIcon::Search,
                        IconSize::Sm,
                        IconTone::Muted,
                        theme,
                    ))
                    .child(
                        div().flex_1().min_w_0().child(
                            Input::new(&inputs.settings_search)
                                .borderless(true)
                                .theme(theme),
                        ),
                    )
                    .children(has_query.then(|| {
                        div()
                            .id("settings-search-clear")
                            .flex_shrink_0()
                            .size(px(22.0))
                            .rounded(theme.radius_sm())
                            .cursor_pointer()
                            .flex()
                            .items_center()
                            .justify_center()
                            .hover(|s| s.bg(theme.bg_elevated))
                            .on_click(move |_, window, cx| {
                                search_input_entity.update(cx, |input, cx| {
                                    input.set_value("", window, cx);
                                });
                            })
                            .child(app_icon(
                                AppIcon::Close,
                                IconSize::Xs,
                                IconTone::Muted,
                                theme,
                            ))
                    })),
            ),
        )
        // Account group
        .children(
            show_account
                .then(|| settings_section_label(t(loc, |m| m.settings.section_account), theme)),
        )
        .children(show_profile.then(|| {
            settings_list_row_with_leading(
                "settings-row-profile",
                profile_leading,
                profile_title,
                profile_sub,
                None,
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::Profile, cx);
                }),
            )
        }))
        .children(show_family.then(|| {
            settings_list_row(
                "settings-row-family",
                AppIcon::FamilyLedger,
                family_title,
                Some(active_family_sub),
                family_badge,
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::Family, cx);
                }),
            )
        }))
        .children((show_account && show_preferences).then(|| {
            div()
                .py(px(6.0))
                .child(Separator::horizontal().theme(theme))
        }))
        // Preferences group
        .children(
            show_preferences
                .then(|| settings_section_label(t(loc, |m| m.settings.preferences_title), theme)),
        )
        .children(show_language.then(|| {
            settings_list_row(
                "settings-row-language",
                AppIcon::Language,
                language_title,
                None,
                Some(language_value),
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::Language, cx);
                }),
            )
        }))
        .children(show_currency.then(|| {
            settings_list_row(
                "settings-row-currency",
                AppIcon::PersonalWallet,
                currency_title,
                None,
                Some(state.display_currency.clone()),
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::Currency, cx);
                }),
            )
        }))
        .children(show_appearance.then(|| {
            settings_list_row(
                "settings-row-appearance",
                AppIcon::Moon,
                appearance_title,
                None,
                Some(appearance_value),
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::Appearance, cx);
                }),
            )
        }))
        .children(show_notifications.then(|| {
            settings_list_row(
                "settings-row-notifications",
                AppIcon::Bell,
                notifications_title,
                None,
                unread_val,
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::Notifications, cx);
                }),
            )
        }))
        .children(
            ((show_account || show_preferences) && show_security).then(|| {
                div()
                    .py(px(6.0))
                    .child(Separator::horizontal().theme(theme))
            }),
        )
        // Security & App group
        .children(
            show_security.then(|| {
                settings_section_label(t(loc, |m| m.settings.section_security_app), theme)
            }),
        )
        .children(show_devices.then(|| {
            settings_list_row(
                "settings-row-devices",
                AppIcon::Device,
                devices_title,
                None,
                devices_val,
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::Devices, cx);
                }),
            )
        }))
        .children(show_about.then(|| {
            settings_list_row(
                "settings-row-about",
                AppIcon::Info,
                about_title,
                None,
                Some(version_val),
                theme,
                cx.listener(|this, _, _, cx| {
                    this.open_settings_subpage(SettingsSubpage::About, cx);
                }),
            )
        }))
        .children((!has_any_match).then(|| {
            div()
                .w_full()
                .py(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(theme.text_muted)
                .child(t(loc, |m| m.common.no_results))
        }))
        // Destructive Log Out CTA
        .children(query.is_empty().then(|| {
            div().pt(px(16.0)).child(
                Button::new("settings-logout-btn")
                    .w_full()
                    .destructive()
                    .icon_start(AppIcon::Logout)
                    .label(t(loc, |m| m.auth.logout))
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.handle_logout(window, cx);
                    })),
            )
        }))
}
