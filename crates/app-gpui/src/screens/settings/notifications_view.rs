//! Notifications subpage: persistent toggle switches and OS permission banner.

use gpui_kit::prelude::*;
use gpui_kit::{AnyElement, Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use umuryango_i18n::t;

use crate::RootView;
use crate::common::{
    Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader, CardSize, CardTitle, Switch,
};
use crate::components::icon::AppIcon;
use crate::components::money::SegmentedTabBar;
use crate::components::settings::SmsCaptureSection;
use crate::screens::settings::SettingsScreenInputs;
use crate::sms_capture::SmsCaptureState;
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub(super) fn render(
    state: &AppState,
    sms_capture: &SmsCaptureState,
    inputs: &SettingsScreenInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let prefs = state.notification_prefs;
    let toggles = [
        (
            "phone_notifications_enabled",
            "settings-notif-phone",
            prefs.phone_notifications_enabled,
            t(loc, |m| m.notifications_settings.enable_phone_notifications),
        ),
        (
            "transaction_alerts",
            "settings-notif-tx",
            prefs.transaction_alerts,
            t(loc, |m| m.notifications_settings.family_activity_alerts),
        ),
        (
            "reminders_enabled",
            "settings-notif-reminders",
            prefs.reminders_enabled,
            t(loc, |m| m.notifications_settings.upcoming_reminders),
        ),
        (
            "hide_balances_on_lock_screen",
            "settings-notif-hide-balances",
            prefs.hide_balances_on_lock_screen,
            t(loc, |m| {
                m.notifications_settings.hide_balances_on_lock_screen
            }),
        ),
        (
            "update_alerts",
            "settings-notif-updates",
            prefs.update_alerts,
            t(loc, |m| m.settings.notif_updates),
        ),
        (
            "sound_enabled",
            "settings-notif-sound",
            prefs.sound_enabled,
            t(loc, |m| m.settings.notif_sound),
        ),
    ];

    let tab_labels = vec![
        t(loc, |m| m.settings.notif_tab_permissions),
        t(loc, |m| m.settings.notif_tab_messages),
    ];
    let active_tab = state.settings_notifications_tab.min(1);
    let tab_bar = SegmentedTabBar::render(
        "settings-notifications-tabs",
        &tab_labels,
        active_tab,
        theme,
        cx,
        |idx, this, _, cx| {
            this.state.settings_notifications_tab = idx;
            cx.notify();
        },
    );

    let permissions_card = Card::new()
        .size(CardSize::Sm)
        .gap(px(10.0))
        .py(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        CardTitle::new(t(loc, |m| m.notifications_settings.title))
                            .text_base()
                            .theme(theme),
                    )
                    .child(
                        Button::new("settings-notif-test")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .icon_start(AppIcon::Bell)
                            .label(t(loc, |m| m.notifications_settings.send_test_btn))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.send_test_notification(cx);
                            })),
                    ),
            ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .children((!state.android_notifications_permitted).then(|| {
                    div()
                        .id("settings-notif-permission-banner")
                        .w_full()
                        .p(px(12.0))
                        .rounded(theme.radius_lg())
                        .bg(theme.warning_color.opacity(0.10))
                        .border_1()
                        .border_color(theme.warning_color.opacity(0.45))
                        .flex()
                        .flex_col()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_primary)
                                .child(t(loc, |m| {
                                    m.notifications_settings.permission_required_banner
                                })),
                        )
                        .child(
                            div().flex().flex_row().justify_end().child(
                                Button::new("settings-notif-request-permission")
                                    .size(ButtonSize::Xs)
                                    .label(t(loc, |m| {
                                        m.notifications_settings.enable_phone_notifications
                                    }))
                                    .theme(theme)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.request_android_notification_permission(cx);
                                    })),
                            ),
                        )
                }))
                .children(toggles.into_iter().map(|(key, switch_id, checked, title)| {
                    div()
                        .w_full()
                        .p(px(12.0))
                        .rounded(theme.radius_lg())
                        .bg(theme.bg_canvas)
                        .border_1()
                        .border_color(theme.border_subtle.opacity(0.65))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_primary)
                                .child(title),
                        )
                        .child(
                            Switch::new(switch_id)
                                .checked(checked)
                                .theme(theme)
                                .on_change(cx.listener(move |this, next, _, cx| {
                                    this.toggle_notification_pref(key, *next, cx);
                                })),
                        )
                })),
        );

    let body: AnyElement = if active_tab == 0 {
        permissions_card.into_any_element()
    } else {
        SmsCaptureSection::render(state, sms_capture, inputs, theme, cx).into_any_element()
    };

    div()
        .id("settings-notifications-view")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(tab_bar)
        .child(body)
}
