//! View builders for the Welcome and Login (`WELCOME BACK`) screens plus
//! shared rounded input and action button helpers.

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, Window,
    div, px, rgb,
};
use umuryango_i18n::Locale;

use super::auth::AuthResponsiveLayout;
use super::auth_inputs::AuthInputs;
use crate::RootView;
use crate::assets::AppAssets;
use crate::common::countries::{COUNTRIES, country_flag_path, find_country_by_iso};
use crate::common::{
    FloatingInput, Input, InputState, PhoneInput, Popover, PopoverAlign, PopoverContent,
    PopoverSide, PopoverTrigger, Separator, Spinner, text_mask_toggle,
};
use crate::components::icon::{
    AppIcon, BrandMark, IconSize, IconTone, app_icon, brand_mark, brand_wordmark,
};
use crate::state::AppState;
use crate::theme::{SemanticTheme, ThemeMode, hex_to_hsla};

pub(crate) const CONTROL_HEIGHT_PX: f32 = 48.0;
pub(crate) const CONTROL_RADIUS_PX: f32 = 12.0;

fn is_phone_ready(country_iso: &str, country_code: &str, raw_phone: &str) -> bool {
    let digits: String = raw_phone.chars().filter(char::is_ascii_digit).collect();
    let trimmed = if country_code == "+250" {
        digits.trim_start_matches('0')
    } else {
        digits.as_str()
    };
    let min_len = find_country_by_iso(country_iso)
        .map(|p| p.min_digits)
        .unwrap_or(7);
    trimmed.len() >= min_len
}

pub(crate) fn render_welcome_view(
    state: &AppState,
    inputs: &AuthInputs,
    layout: AuthResponsiveLayout,
    theme: &SemanticTheme,
    _window: &Window,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let is_dark = theme.mode == ThemeMode::Dark;
    let lion_mark = if is_dark {
        BrandMark::Logo
    } else {
        BrandMark::LogoBlack
    };
    let wordmark = if is_dark {
        BrandMark::TextLogoWhite
    } else {
        BrandMark::TextLogoBlack
    };
    let google_label = umuryango_i18n::t(state.locale, "auth.continue_with_google");
    let continue_label = umuryango_i18n::t(state.locale, "auth.continue_btn");
    let tagline = umuryango_i18n::t(state.locale, "auth.welcome_tagline");
    let otp_helper = umuryango_i18n::t(state.locale, "auth.welcome_otp_helper");
    let divider_color = divider_stroke(theme);
    let phone_ready = is_phone_ready(
        &state.auth_phone_country_iso,
        &state.auth_phone_country_code,
        &state.auth_phone,
    );
    let has_phone_error = state.auth_phone_error.is_some();

    let country_prefix = render_welcome_country_picker(state, inputs, theme, cx);

    div()
        .id("auth-welcome-view")
        .w_full()
        .max_w(px(360.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(layout.section_gap))
        // Brand emblem + FAMILION wordmark + concise tagline
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(brand_mark(lion_mark, layout.logo_size))
                .child(brand_wordmark(wordmark, layout.wordmark_width))
                .child(
                    div()
                        .text_xs()
                        .text_center()
                        .text_color(theme.text_muted)
                        .child(tagline),
                ),
        )
        // Action stack
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(layout.form_gap))
                .child(render_google_button(
                    google_label,
                    state.google_oauth_pending,
                    state.is_busy || state.google_oauth_pending,
                    theme,
                    cx,
                ))
                // OR horizontal separator
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(12.0))
                        .my(px(2.0))
                        .child(
                            div()
                                .flex_1()
                                .child(Separator::horizontal().color(divider_color)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(FontWeight::MEDIUM)
                                .text_color(theme.text_muted)
                                .child(umuryango_i18n::t(state.locale, "auth.or")),
                        )
                        .child(
                            div()
                                .flex_1()
                                .child(Separator::horizontal().color(divider_color)),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            PhoneInput::new("auth-welcome-phone", &inputs.phone)
                                .country_code(state.auth_phone_country_code.clone())
                                .country_prefix(country_prefix)
                                .disabled(state.is_busy)
                                .invalid(has_phone_error)
                                .theme(theme),
                        )
                        .children(state.auth_phone_error.as_ref().map(|err| {
                            div()
                                .px(px(4.0))
                                .text_xs()
                                .text_color(if is_dark {
                                    hex_to_hsla("#F87171")
                                } else {
                                    theme.expense_color
                                })
                                .child(err.clone())
                        })),
                )
                .child(render_smart_gold_cta(
                    "auth-welcome-continue-btn",
                    continue_label,
                    phone_ready,
                    state.is_busy,
                    theme,
                    cx.listener(|this, _, _, cx| this.handle_welcome_continue(cx)),
                ))
                .child(
                    div()
                        .w_full()
                        .text_center()
                        .text_size(px(11.5))
                        .text_color(theme.text_muted)
                        .child(otp_helper),
                ),
        )
}

fn render_welcome_country_picker(
    state: &AppState,
    inputs: &AuthInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let is_dark = theme.mode == ThemeMode::Dark;
    let divider_color = divider_stroke(theme);
    let hover_bg = if is_dark {
        gpui_kit::white().opacity(0.06)
    } else {
        theme.bg_elevated.opacity(0.55)
    };
    let active_iso = state.auth_phone_country_iso.clone();
    let active_code = state.auth_phone_country_code.clone();
    let phone_entity = inputs.phone.clone();
    let search_entity = inputs.country_search.clone();
    let query = state.auth_phone_country_query.trim().to_lowercase();

    let trigger = PopoverTrigger::new("auth-phone-country-trigger").child(
        div()
            .id("auth-phone-country-trigger-btn")
            .h(px(CONTROL_HEIGHT_PX))
            .px(px(12.0))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(6.0))
            .border_r_1()
            .border_color(divider_color)
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .child(
                gpui_kit::img(country_flag_path(&active_iso))
                    .w(px(21.0))
                    .h(px(14.0))
                    .rounded(px(2.0))
                    .flex_shrink_0(),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(active_code.clone()),
            )
            .child(app_icon(
                AppIcon::ChevronDown,
                IconSize::Xs,
                IconTone::Muted,
                theme,
            )),
    );

    let filtered: Vec<_> = COUNTRIES
        .iter()
        .filter(|c| {
            query.is_empty()
                || c.name.to_lowercase().contains(&query)
                || c.iso.to_lowercase().contains(&query)
                || c.dial_code.contains(&query)
        })
        .collect();

    let mut list = div()
        .id("auth-country-list-scroll")
        .w_full()
        .max_h(px(240.0))
        .overflow_y_scroll()
        .flex()
        .flex_col()
        .gap(px(2.0));

    if filtered.is_empty() {
        list = list.child(
            div()
                .w_full()
                .py(px(14.0))
                .text_xs()
                .text_center()
                .text_color(theme.text_muted)
                .child(umuryango_i18n::t(state.locale, "nav.command_empty")),
        );
    } else {
        for preset in filtered {
            let is_selected = preset.iso.eq_ignore_ascii_case(&active_iso);
            let iso = preset.iso;
            let code = preset.dial_code;
            let ph = preset.placeholder;
            let phone_ent = phone_entity.clone();
            let search_ent = search_entity.clone();
            let row_bg = if is_selected {
                theme.accent_primary.opacity(if is_dark { 0.18 } else { 0.10 })
            } else {
                gpui_kit::transparent_black()
            };

            list = list.child(
                div()
                    .id(format!("auth-country-opt-{iso}"))
                    .w_full()
                    .px(px(8.0))
                    .py(px(6.0))
                    .rounded(px(8.0))
                    .bg(row_bg)
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.state.auth_phone_country_iso = iso.to_string();
                        this.state.auth_phone_country_code = code.to_string();
                        this.state.auth_phone_country_open = false;
                        this.state.auth_phone_country_query.clear();
                        this.state.auth_phone_error = None;
                        phone_ent.update(cx, |inp, cx| inp.set_placeholder(ph, window, cx));
                        search_ent.update(cx, |inp, cx| inp.set_value("", window, cx));
                        cx.notify();
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(8.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                gpui_kit::img(country_flag_path(iso))
                                    .w(px(21.0))
                                    .h(px(14.0))
                                    .rounded(px(2.0))
                                    .flex_shrink_0(),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .truncate()
                                    .text_xs()
                                    .font_weight(if is_selected {
                                        FontWeight::SEMIBOLD
                                    } else {
                                        FontWeight::MEDIUM
                                    })
                                    .text_color(theme.text_primary)
                                    .child(preset.name),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(preset.dial_code),
                            )
                            .children(is_selected.then(|| {
                                app_icon(
                                    AppIcon::Check,
                                    IconSize::Xs,
                                    IconTone::AccentPrimary,
                                    theme,
                                )
                            })),
                    ),
            );
        }
    }

    let search_bar = div()
        .w_full()
        .px(px(8.0))
        .h(px(34.0))
        .rounded(px(8.0))
        .bg(theme.bg_canvas)
        .border_1()
        .border_color(divider_color)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(app_icon(AppIcon::Search, IconSize::Xs, IconTone::Muted, theme))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .child(Input::new(&inputs.country_search).borderless(true).theme(theme)),
        );

    let content = PopoverContent::new()
        .side(PopoverSide::Bottom)
        .align(PopoverAlign::Start)
        .side_offset(6.0)
        .w(px(280.0))
        .p(px(8.0))
        .gap(px(8.0))
        .rounded(px(12.0))
        .border_1()
        .border_color(divider_color)
        .theme(theme)
        .child(search_bar)
        .child(list);

    Popover::new("auth-phone-country-dropdown")
        .open(state.auth_phone_country_open)
        .on_open_change(cx.listener(|this, open: &bool, _, cx| {
            this.state.auth_phone_country_open = *open;
            if !*open {
                this.state.auth_phone_country_query.clear();
            }
            cx.notify();
        }))
        .trigger(trigger)
        .content(content)
}

pub(crate) fn render_login_view(
    state: &AppState,
    inputs: &AuthInputs,
    layout: AuthResponsiveLayout,
    theme: &SemanticTheme,
    _window: &Window,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let title = umuryango_i18n::t(state.locale, "auth.welcome_back").to_uppercase();
    let submit_label = if state.is_busy {
        umuryango_i18n::t(state.locale, "auth.logging_in")
    } else {
        umuryango_i18n::t(state.locale, "auth.login_btn")
    };
    let header_gap = layout.section_gap + 22.0;

    div()
        .id("auth-login-view")
        .w_full()
        .max_w(px(360.0))
        .flex()
        .flex_col()
        .items_center()
        .gap(px(header_gap))
        // Lion mark + WELCOME BACK
        .child(
            div()
                .flex()
                .flex_col()
                .items_center()
                .gap(px(14.0))
                .child(brand_mark(BrandMark::Logo, layout.logo_size))
                .child(
                    div()
                        .w_full()
                        .text_center()
                        .text_xl()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .child(title),
                ),
        )
        // Login fields + Login button
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(layout.form_gap))
                .child(
                    PhoneInput::new("auth-login-phone", &inputs.phone)
                        .disabled(state.is_busy)
                        .theme(theme),
                )
                .child(render_floating_password_input(
                    "auth-login-password",
                    umuryango_i18n::t(state.locale, "auth.password"),
                    &inputs.password,
                    state.is_busy,
                    state.locale,
                    theme,
                    cx,
                ))
                .child(render_primary_cta(
                    "auth-login-submit-btn",
                    submit_label,
                    state.is_busy,
                    theme,
                    cx.listener(|this, _, _, cx| this.handle_login_submit(cx)),
                )),
        )
}

fn render_google_button(
    label: String,
    loading: bool,
    disabled: bool,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let is_dark = theme.mode == ThemeMode::Dark;
    let bg = gpui_kit::white();
    let hover_bg = rgb(0xf5f3f4);
    let fg = rgb(0x0b090a);
    let border = if is_dark {
        gpui_kit::white().opacity(0.12)
    } else {
        theme.border_subtle
    };

    let mut btn = div()
        .id("auth-google-btn")
        .w_full()
        .h(px(CONTROL_HEIGHT_PX))
        .px(px(16.0))
        .rounded(px(CONTROL_RADIUS_PX))
        .border_1()
        .border_color(border)
        .bg(bg)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(10.0))
        .font_family(theme.font_family)
        .text_sm()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(fg);

    if loading {
        btn = btn.child(Spinner::new().size(IconSize::Sm).color(fg));
    } else {
        btn = btn.child(
            gpui_kit::img(AppAssets::GOOGLE_G_PATH)
                .w(px(18.0))
                .h(px(18.0))
                .flex_shrink_0(),
        );
    }

    if disabled {
        btn = btn.opacity(0.65);
    } else {
        btn = btn
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click(cx.listener(|this, _, _, cx| this.handle_google_auth(cx)));
    }

    btn.child(label)
}

fn render_smart_gold_cta(
    id: &'static str,
    label: String,
    enabled: bool,
    loading: bool,
    theme: &SemanticTheme,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let gold = hex_to_hsla("#FFC700");
    let gold_hover = hex_to_hsla("#D1A00A");
    let dark_ink = hex_to_hsla("#09090B");
    let is_dark = theme.mode == ThemeMode::Dark;

    let (bg, fg) = if enabled || loading {
        (gold, dark_ink)
    } else if is_dark {
        (gold.opacity(0.22), gpui_kit::white().opacity(0.45))
    } else {
        (gold.opacity(0.32), dark_ink.opacity(0.45))
    };

    let mut btn = div()
        .id(id)
        .w_full()
        .h(px(CONTROL_HEIGHT_PX))
        .px(px(16.0))
        .rounded(px(CONTROL_RADIUS_PX))
        .bg(bg)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .font_family(theme.font_family)
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .text_color(fg);

    if loading {
        btn = btn
            .opacity(0.82)
            .child(Spinner::new().size(IconSize::Sm).color(dark_ink));
    } else if enabled {
        btn = btn
            .cursor_pointer()
            .hover(move |s| s.bg(gold_hover))
            .on_click(on_click);
    }

    btn.child(label)
}

pub(crate) fn render_primary_cta(
    id: &'static str,
    label: String,
    loading: bool,
    theme: &SemanticTheme,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let gold = hex_to_hsla("#FFC700");
    let gold_hover = hex_to_hsla("#D1A00A");
    let dark_ink = hex_to_hsla("#09090B");

    let mut btn = div()
        .id(id)
        .w_full()
        .h(px(CONTROL_HEIGHT_PX))
        .px(px(16.0))
        .rounded(px(CONTROL_RADIUS_PX))
        .bg(gold)
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .font_family(theme.font_family)
        .text_sm()
        .font_weight(FontWeight::BOLD)
        .text_color(dark_ink);

    if loading {
        btn = btn
            .opacity(0.75)
            .child(Spinner::new().size(IconSize::Sm).color(dark_ink));
    } else {
        btn = btn
            .cursor_pointer()
            .hover(move |s| s.bg(gold_hover))
            .on_click(on_click);
    }

    btn.child(label)
}

pub(crate) fn render_back_square_button(
    id: &'static str,
    disabled: bool,
    theme: &SemanticTheme,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let bg = theme.text_primary;
    let hover_bg = bg.opacity(0.9);
    let mut btn = div()
        .id(id)
        .w(px(56.0))
        .h(px(CONTROL_HEIGHT_PX))
        .flex_shrink_0()
        .rounded(px(CONTROL_RADIUS_PX))
        .bg(bg)
        .flex()
        .items_center()
        .justify_center()
        .child(app_icon(
            AppIcon::ArrowLeft,
            IconSize::Md,
            IconTone::OnPrimaryButton,
            theme,
        ));

    if disabled {
        btn = btn.opacity(0.55);
    } else {
        btn = btn
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click(on_click);
    }

    btn
}

pub(crate) fn render_floating_text_input(
    id: &'static str,
    label: impl Into<gpui_kit::SharedString>,
    state: &Entity<InputState>,
    disabled: bool,
    theme: &SemanticTheme,
) -> FloatingInput {
    FloatingInput::new(id, label, state)
        .outlined()
        .radius(px(CONTROL_RADIUS_PX))
        .height_px(CONTROL_HEIGHT_PX)
        .horizontal_padding(14.0)
        .bg_color(field_bg_color(theme))
        .border_color(field_border_color(theme, false))
        .focus_border_color(theme.primary_hover)
        .label_bg(theme.bg_canvas)
        .ring(false)
        .disabled(disabled)
        .theme(theme)
}

pub(super) fn render_floating_password_input(
    id: &'static str,
    label: impl Into<gpui_kit::SharedString>,
    state: &Entity<InputState>,
    disabled: bool,
    locale: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> FloatingInput {
    let show_lbl = umuryango_i18n::t(locale, "auth.show_password");
    let hide_lbl = umuryango_i18n::t(locale, "auth.hide_password");

    render_floating_text_input(id, label, state, disabled, theme)
        .suffix(text_mask_toggle(id, state, show_lbl, hide_lbl, theme, cx))
}

pub(super) fn render_mode_switch_link(
    id: &'static str,
    label: String,
    theme: &SemanticTheme,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let hover_color = theme.text_primary;
    div().w_full().pt(px(2.0)).flex().justify_center().child(
        div()
            .id(id)
            .px(px(8.0))
            .py(px(4.0))
            .text_xs()
            .text_color(theme.text_muted)
            .cursor_pointer()
            .hover(move |s| s.text_color(hover_color))
            .on_click(on_click)
            .child(label),
    )
}

pub(crate) fn field_bg_color(theme: &SemanticTheme) -> gpui_kit::Hsla {
    if theme.mode == ThemeMode::Dark {
        theme.bg_surface.opacity(0.88)
    } else {
        theme.bg_surface
    }
}

pub(crate) fn field_border_color(theme: &SemanticTheme, is_focused: bool) -> gpui_kit::Hsla {
    if is_focused {
        theme.primary_hover
    } else if theme.mode == ThemeMode::Dark {
        theme.text_primary.opacity(0.14)
    } else {
        theme.border_subtle
    }
}

pub(crate) fn divider_stroke(theme: &SemanticTheme) -> gpui_kit::Hsla {
    if theme.mode == ThemeMode::Dark {
        theme.text_primary.opacity(0.14)
    } else {
        theme.border_subtle
    }
}
