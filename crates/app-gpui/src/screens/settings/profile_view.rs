//! Profile settings subpage: professional header with Cloudinary avatar upload,
//! segmented tabs separating Personal Info from Email & Account.

use chrono::{Datelike, Utc};
use gpui_kit::prelude::*;
use gpui_kit::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, Styled, div, px,
};
use umuryango_i18n::{t, t_dyn};

use super::super::auth_views::{
    CONTROL_HEIGHT_PX, CONTROL_RADIUS_PX, field_bg_color, field_border_color,
    render_floating_password_input, render_floating_text_input,
};
use super::inputs::SettingsScreenInputs;
use crate::RootView;
use crate::actions_auth_oauth::days_in_month;
use crate::assets::AppAssets;
use crate::common::{
    Avatar, AvatarSize, Badge, Button, ButtonSize, ButtonVariant, Card, CardContent, CardHeader,
    CardSize, CardTitle, Label, PhoneInput, RadioGroupContainer, RadioGroupItem, Select,
    SelectItem, Spinner,
};
use crate::components::icon::{AppIcon, IconSize, IconTone};
use crate::components::money::SegmentedTabBar;
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub(super) fn render(
    state: &AppState,
    inputs: &SettingsScreenInputs,
    theme: &SemanticTheme,
    mobile: bool,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let busy = state.is_busy;
    let current_email = state
        .user_email
        .as_deref()
        .map(str::trim)
        .filter(|s| !s.is_empty());

    let display_name = if state.user_name.trim().is_empty() {
        t(loc, |m| m.settings.profile_title)
    } else {
        state.user_name.clone()
    };

    let avatar_actions = div()
        .flex()
        .flex_row()
        .flex_wrap()
        .items_center()
        .gap(px(8.0))
        .child(
            Button::new("settings-upload-avatar-btn")
                .variant(ButtonVariant::Default)
                .size(ButtonSize::Sm)
                .icon_start(AppIcon::UploadReceipt)
                .label(t(loc, |m| m.settings.upload_avatar))
                .disabled(busy)
                .theme(theme)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.upload_profile_avatar(cx);
                })),
        )
        .child(
            Button::new("settings-regen-avatar-btn")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .icon_start(AppIcon::SyncPending)
                .label(t(loc, |m| m.settings.regenerate_avatar))
                .disabled(busy)
                .theme(theme)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.regenerate_profile_avatar(cx);
                })),
        );

    let hero_card = Card::new()
        .size(CardSize::Sm)
        .py(px(18.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(14.0))
                        .child(Avatar::from_profile(
                            &state.user_name,
                            state.user_avatar_url.as_deref(),
                            AvatarSize::Xl,
                            theme,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_col()
                                .gap(px(4.0))
                                .child(
                                    div()
                                        .text_base()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .truncate()
                                        .child(display_name),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_muted)
                                        .truncate()
                                        .child(state.user_phone.clone()),
                                )
                                .children(current_email.map(|email| {
                                    div()
                                        .pt(px(2.0))
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(6.0))
                                        .child(
                                            Badge::new(email.to_string()).secondary().theme(theme),
                                        )
                                })),
                        ),
                )
                .child(avatar_actions),
        );

    let tab_labels = vec![
        t(loc, |m| m.settings.profile_tab_personal),
        t(loc, |m| m.settings.profile_tab_email),
    ];
    let active_tab = state.settings_profile_tab.min(1);
    let tab_bar = SegmentedTabBar::render(
        "settings-profile-tabs",
        &tab_labels,
        active_tab,
        theme,
        cx,
        |idx, this, _, cx| {
            this.state.settings_profile_tab = idx;
            cx.notify();
        },
    );

    let body_card: AnyElement = if active_tab == 0 {
        render_personal_card(state, inputs, theme, mobile, cx).into_any_element()
    } else {
        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(render_email_card(state, current_email, theme, cx))
            .child(render_password_card(state, inputs, theme, cx))
            .into_any_element()
    };

    div()
        .id("settings-profile-view")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(hero_card)
        .child(tab_bar)
        .child(body_card)
}

fn render_personal_card(
    state: &AppState,
    inputs: &SettingsScreenInputs,
    theme: &SemanticTheme,
    mobile: bool,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let busy = state.is_busy;

    let current_year = Utc::now().year();
    let max_year = current_year - 13;
    let min_year = current_year - 120;
    let effective_year = state.settings_profile_birth_year.unwrap_or(2000);
    let effective_month = state.settings_profile_birth_month.unwrap_or(1);
    let max_days = days_in_month(effective_year, effective_month);

    let border_col = field_border_color(theme, false);
    let bg_col = field_bg_color(theme);

    let mut day_select = Select::new("settings-dob-day-select")
        .flex_1()
        .min_w_0()
        .outlined(true)
        .radius(px(CONTROL_RADIUS_PX))
        .height_px(CONTROL_HEIGHT_PX)
        .trigger_bg(bg_col)
        .border_color(border_col)
        .focus_border_color(theme.primary_hover)
        .max_content_height(220.0)
        .disabled(busy)
        .placeholder(t(loc, |m| m.auth.dob_day))
        .theme(theme)
        .items((1u32..=max_days).map(|d| {
            let s = d.to_string();
            SelectItem::new(
                ElementId::Name(format!("settings-dob-day-{d}").into()),
                s.clone(),
                s,
            )
        }))
        .on_value_change(cx.listener(|this, val: &SharedString, _, cx| {
            this.state.settings_profile_birth_day = val.parse::<u32>().ok();
            cx.notify();
        }));
    if let Some(d) = state.settings_profile_birth_day {
        day_select = day_select.value(d.to_string());
    }

    let mut month_select = Select::new("settings-dob-month-select")
        .flex_1()
        .min_w_0()
        .outlined(true)
        .radius(px(CONTROL_RADIUS_PX))
        .height_px(CONTROL_HEIGHT_PX)
        .trigger_bg(bg_col)
        .border_color(border_col)
        .focus_border_color(theme.primary_hover)
        .max_content_height(220.0)
        .disabled(busy)
        .placeholder(t(loc, |m| m.auth.dob_month))
        .theme(theme)
        .items((1u32..=12u32).map(|m| {
            let label = t_dyn(loc, &format!("auth.month_{m}"));
            SelectItem::new(
                ElementId::Name(format!("settings-dob-month-{m}").into()),
                m.to_string(),
                label,
            )
        }))
        .on_value_change(cx.listener(|this, val: &SharedString, _, cx| {
            if let Ok(m) = val.parse::<u32>() {
                this.state.settings_profile_birth_month = Some(m);
                if let Some(day) = this.state.settings_profile_birth_day {
                    let y = this.state.settings_profile_birth_year.unwrap_or(2000);
                    let max_d = days_in_month(y, m);
                    if day > max_d {
                        this.state.settings_profile_birth_day = Some(max_d);
                    }
                }
                cx.notify();
            }
        }));
    if let Some(m) = state.settings_profile_birth_month {
        month_select = month_select.value(m.to_string());
    }

    let mut year_select = Select::new("settings-dob-year-select")
        .flex_1()
        .min_w_0()
        .outlined(true)
        .radius(px(CONTROL_RADIUS_PX))
        .height_px(CONTROL_HEIGHT_PX)
        .trigger_bg(bg_col)
        .border_color(border_col)
        .focus_border_color(theme.primary_hover)
        .max_content_height(220.0)
        .disabled(busy)
        .placeholder(t(loc, |m| m.auth.dob_year))
        .theme(theme)
        .items((min_year..=max_year).rev().map(|y| {
            let s = y.to_string();
            SelectItem::new(
                ElementId::Name(format!("settings-dob-year-{y}").into()),
                s.clone(),
                s,
            )
        }))
        .on_value_change(cx.listener(|this, val: &SharedString, _, cx| {
            if let Ok(y) = val.parse::<i32>() {
                this.state.settings_profile_birth_year = Some(y);
                if let (Some(day), Some(m)) = (
                    this.state.settings_profile_birth_day,
                    this.state.settings_profile_birth_month,
                ) {
                    let max_d = days_in_month(y, m);
                    if day > max_d {
                        this.state.settings_profile_birth_day = Some(max_d);
                    }
                }
                cx.notify();
            }
        }));
    if let Some(y) = state.settings_profile_birth_year {
        year_select = year_select.value(y.to_string());
    }

    let age_row = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(Label::new(t(loc, |m| m.auth.age_label)).theme(theme))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(day_select)
                .child(month_select)
                .child(year_select),
        );

    let selected_gender_idx = match state.settings_profile_gender_draft.as_str() {
        "FEMALE" => Some(1),
        "MALE" => Some(0),
        _ => None,
    };
    let radio_gap = if mobile { 24.0 } else { 32.0 };
    let gender_row = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(8.0))
        .child(Label::new(t(loc, |m| m.auth.gender)).theme(theme))
        .child(
            RadioGroupContainer::horizontal("settings-profile-gender-group")
                .selected_index(selected_gender_idx)
                .gap(px(radio_gap))
                .disabled(busy)
                .theme(theme)
                .item(
                    RadioGroupItem::new("settings-gender-male")
                        .primary_accent(true)
                        .label(t(loc, |m| m.auth.gender_male)),
                )
                .item(
                    RadioGroupItem::new("settings-gender-female")
                        .primary_accent(true)
                        .label(t(loc, |m| m.auth.gender_female)),
                )
                .on_change(cx.listener(|this, idx: &usize, _, cx| {
                    let code = if *idx == 1 { "FEMALE" } else { "MALE" };
                    this.set_profile_gender(code, cx);
                })),
        );

    Card::new()
        .size(CardSize::Sm)
        .gap(px(14.0))
        .py(px(18.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                CardTitle::new(t(loc, |m| m.settings.profile_tab_personal))
                    .text_base()
                    .theme(theme),
            ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(
                    render_floating_text_input(
                        "settings-profile-name-input",
                        t(loc, |m| m.auth.full_name),
                        &inputs.profile_name,
                        busy,
                        theme,
                    )
                    .on_surface()
                    .label_bg(theme.bg_surface),
                )
                .child(age_row)
                .child(gender_row)
                .child(
                    PhoneInput::new("settings-profile-phone", &inputs.profile_phone)
                        .label(t(loc, |m| m.auth.phone_number))
                        .disabled(busy)
                        .theme(theme),
                )
                .child(
                    div().pt(px(4.0)).child(
                        Button::new("settings-profile-save-btn")
                            .w_full()
                            .label(t(loc, |m| m.settings.save_profile))
                            .loading(busy)
                            .disabled(busy)
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.save_profile_settings(cx);
                            })),
                    ),
                ),
        )
}

fn render_email_card(
    state: &AppState,
    current_email: Option<&str>,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let busy = state.is_busy;
    let link_pending = state.settings_profile_google_link_pending;

    let google_btn_label = if link_pending {
        let key = if cfg!(target_os = "android") {
            "auth.google_auth_signing_in"
        } else {
            "auth.google_auth_opening"
        };
        t_dyn(loc, key)
    } else if current_email.is_some() {
        t(loc, |m| m.settings.change_google_email)
    } else {
        t(loc, |m| m.settings.link_with_google)
    };

    let hover_bg = theme.bg_canvas;
    let mut google_btn = div()
        .id("settings-google-email-btn")
        .w_full()
        .h(px(44.0))
        .px(px(14.0))
        .rounded(theme.radius_lg())
        .border_1()
        .border_color(theme.border_subtle)
        .bg(theme.bg_canvas)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(10.0))
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_primary);

    if busy || link_pending {
        google_btn = google_btn.opacity(0.65).child(
            Spinner::new()
                .size(IconSize::Sm)
                .tone(IconTone::Default)
                .theme(theme),
        );
    } else {
        google_btn = google_btn
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg.opacity(0.75)))
            .child(
                gpui_kit::img(AppAssets::GOOGLE_G_PATH)
                    .w(px(18.0))
                    .h(px(18.0))
                    .flex_shrink_0(),
            )
            .on_click(cx.listener(|this, _, _, cx| {
                this.start_google_email_link(cx);
            }));
    }
    google_btn = google_btn.child(google_btn_label);

    Card::new()
        .size(CardSize::Sm)
        .gap(px(12.0))
        .py(px(18.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                CardTitle::new(t(loc, |m| m.settings.email_google_title))
                    .text_base()
                    .theme(theme),
            ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(8.0))
                        .p(px(12.0))
                        .rounded(theme.radius_md())
                        .bg(theme.bg_canvas)
                        .border_1()
                        .border_color(theme.border_subtle.opacity(0.7))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_sm()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(if current_email.is_some() {
                                    theme.text_primary
                                } else {
                                    theme.text_muted
                                })
                                .truncate()
                                .child(
                                    current_email
                                        .map(ToOwned::to_owned)
                                        .unwrap_or_else(|| t(loc, |m| m.settings.no_email_linked)),
                                ),
                        )
                        .children(current_email.map(|_| {
                            Badge::new(t(loc, |m| m.settings.google_verified))
                                .secondary()
                                .theme(theme)
                        })),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(t(loc, |m| m.settings.email_google_only_hint)),
                )
                .child(google_btn),
        )
}

fn render_password_field_error(
    error: Option<&str>,
    theme: &SemanticTheme,
) -> Option<impl IntoElement> {
    error.map(|msg| {
        div()
            .text_xs()
            .text_color(theme.expense_color)
            .child(msg.to_string())
    })
}

fn render_password_card(
    state: &AppState,
    inputs: &SettingsScreenInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let busy = state.is_busy;

    Card::new()
        .size(CardSize::Sm)
        .gap(px(12.0))
        .py(px(18.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                CardTitle::new(t(loc, |m| m.settings.change_password_title))
                    .text_base()
                    .theme(theme),
            ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(12.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            render_floating_password_input(
                                "settings-current-password-input",
                                t(loc, |m| m.settings.current_password),
                                &inputs.profile_current_password,
                                busy,
                                loc,
                                theme,
                                cx,
                            )
                            .on_surface()
                            .label_bg(theme.bg_surface)
                            .invalid(state.settings_current_password_error.is_some()),
                        )
                        .children(render_password_field_error(
                            state.settings_current_password_error.as_deref(),
                            theme,
                        )),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            render_floating_password_input(
                                "settings-new-password-input",
                                t(loc, |m| m.settings.new_password),
                                &inputs.profile_new_password,
                                busy,
                                loc,
                                theme,
                                cx,
                            )
                            .on_surface()
                            .label_bg(theme.bg_surface)
                            .invalid(state.settings_new_password_error.is_some()),
                        )
                        .children(render_password_field_error(
                            state.settings_new_password_error.as_deref(),
                            theme,
                        )),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            render_floating_password_input(
                                "settings-confirm-password-input",
                                t(loc, |m| m.settings.confirm_new_password),
                                &inputs.profile_confirm_password,
                                busy,
                                loc,
                                theme,
                                cx,
                            )
                            .on_surface()
                            .label_bg(theme.bg_surface)
                            .invalid(state.settings_confirm_password_error.is_some()),
                        )
                        .children(render_password_field_error(
                            state.settings_confirm_password_error.as_deref(),
                            theme,
                        )),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(t(loc, |m| m.settings.change_password_hint)),
                )
                .child(
                    div().pt(px(4.0)).child(
                        Button::new("settings-change-password-btn")
                            .w_full()
                            .label(t(loc, |m| m.settings.change_password_btn))
                            .loading(busy)
                            .disabled(busy)
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.change_password(cx);
                            })),
                    ),
                ),
        )
}
