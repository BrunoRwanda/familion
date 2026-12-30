use std::time::Duration;

use gpui_kit::{
    Animation, AnimationExt as _, Context, ElementId, InteractiveElement, IntoElement,
    ParentElement, Styled, Window, div, ease_out_quint, px,
};

use super::auth_backdrop::AuthBackdrop;
use super::auth_country_picker::render_country_picker_page;
use super::auth_footer::render_auth_footer;
use super::auth_inputs::AuthInputs;
use super::auth_register::render_register_view;
use super::auth_theme_dialog::render_auth_theme_dialog;
use super::auth_views::{render_login_view, render_welcome_view};
use crate::RootView;
use crate::common::utils::StyleComposeExt as _;
use crate::common::{Button, ButtonSize, ScrollArea, ScrollbarMode};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::hooks::use_mobile::{MOBILE_BREAKPOINT, viewport_height, viewport_width};
use crate::safe_area::SafeAreaInsets;
use crate::state::{AppState, AuthViewMode};
use crate::theme::{SemanticTheme, ThemeMode};
use crate::updater::ui::UpdateBanner;

const AUTH_MAX_WIDTH_PX: f32 = 380.0;
const SPLIT_CARD_MIN_WIDTH_PX: f32 = 760.0;
const WIDE_DESKTOP_WIDTH_PX: f32 = 1080.0;
const NARROW_SCREEN_WIDTH_PX: f32 = 420.0;
const ULTRA_NARROW_WIDTH_PX: f32 = 360.0;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct AuthResponsiveLayout {
    pub is_mobile: bool,
    pub is_narrow: bool,
    pub is_split_card: bool,
    pub split_left_pad: f32,
    pub center_vertically: bool,
    pub outer_px: f32,
    pub top_bar_pt: f32,
    pub body_pt: f32,
    pub body_pb: f32,
    pub section_gap: f32,
    pub form_gap: f32,
    pub logo_size: f32,
    pub wordmark_width: f32,
}

impl AuthResponsiveLayout {
    pub fn compute(raw_vw: f32, raw_vh: f32, safe_area: SafeAreaInsets, is_register: bool) -> Self {
        let (vw, vh) = if raw_vw > 0.0 && raw_vh > 0.0 {
            (raw_vw, raw_vh)
        } else if gpui_kit::is_mobile() {
            (375.0, 667.0)
        } else {
            (1280.0, 800.0)
        };

        let usable_w = (vw - safe_area.left - safe_area.right).max(260.0);
        let usable_h = (vh - safe_area.top - safe_area.total_bottom()).max(300.0);

        let is_mobile = vw < MOBILE_BREAKPOINT;
        let is_narrow = usable_w < NARROW_SCREEN_WIDTH_PX;
        let is_ultra_narrow = usable_w < ULTRA_NARROW_WIDTH_PX;
        let is_split_card = !is_mobile && vw >= SPLIT_CARD_MIN_WIDTH_PX;
        let split_left_pad = if vw >= WIDE_DESKTOP_WIDTH_PX {
            64.0
        } else {
            36.0
        };

        let min_center_height = if is_register { 560.0 } else { 520.0 };
        let center_vertically = usable_h >= min_center_height;
        let compact_vertical = is_mobile || !center_vertically;

        let outer_px = if is_ultra_narrow {
            24.0
        } else if is_mobile {
            28.0
        } else {
            32.0
        };

        let top_bar_pt = if !center_vertically {
            8.0
        } else if is_mobile {
            26.0
        } else {
            24.0
        };
        let body_pt = if center_vertically { 8.0 } else { 4.0 };
        let body_pb = if center_vertically { 8.0 } else { 16.0 };

        let section_gap = if is_split_card {
            22.0
        } else if !center_vertically {
            14.0
        } else if compact_vertical {
            28.0
        } else {
            36.0
        };
        let form_gap = if compact_vertical || is_split_card {
            12.0
        } else {
            14.0
        };
        let logo_size = if is_split_card {
            64.0
        } else if !center_vertically {
            48.0
        } else if compact_vertical {
            76.0
        } else {
            92.0
        };
        let wordmark_width = if is_split_card {
            172.0
        } else if !center_vertically {
            148.0
        } else if compact_vertical {
            190.0
        } else {
            220.0
        };

        Self {
            is_mobile,
            is_narrow,
            is_split_card,
            split_left_pad,
            center_vertically,
            outer_px,
            top_bar_pt,
            body_pt,
            body_pb,
            section_gap,
            form_gap,
            logo_size,
            wordmark_width,
        }
    }
}

pub struct AuthScreen;

impl AuthScreen {
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        inputs: &AuthInputs,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let is_register = state.auth_view_mode == AuthViewMode::Register;
        let show_back = state.auth_view_mode != AuthViewMode::Welcome;
        let mut effective_safe_area = state.safe_area;
        if UpdateBanner::is_visible(&state.updater.status) {
            effective_safe_area.top = 0.0;
        }
        let layout = AuthResponsiveLayout::compute(
            viewport_width(window),
            viewport_height(window),
            effective_safe_area,
            is_register,
        );

        if state.auth_phone_country_open {
            let picker_el = div()
                .flex_1()
                .w_full()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .child(render_country_picker_page(
                    state,
                    inputs,
                    layout,
                    if layout.is_split_card {
                        SafeAreaInsets::zero()
                    } else {
                        effective_safe_area
                    },
                    theme,
                    cx,
                ))
                .with_animation(
                    ElementId::Name("auth-country-picker-anim".into()),
                    Animation::new(Duration::from_millis(200)).with_easing(ease_out_quint()),
                    |el, delta| {
                        let shift = (1.0 - delta) * 18.0;
                        el.mt(px(shift)).opacity(delta)
                    },
                );

            if layout.is_split_card {
                let is_dark = theme.mode == ThemeMode::Dark;
                let card_bg = if is_dark {
                    theme.bg_surface.opacity(0.88)
                } else {
                    theme.bg_surface.opacity(0.92)
                };
                let card_border = if is_dark {
                    theme.primary_hover.opacity(0.28)
                } else {
                    theme.primary.opacity(0.18)
                };

                return div()
                    .id(id)
                    .relative()
                    .flex_1()
                    .w_full()
                    .h_full()
                    .min_w_0()
                    .min_h_0()
                    .flex()
                    .flex_col()
                    .bg(theme.bg_canvas)
                    .font_family(theme.font_family)
                    .child(AuthBackdrop::render(window, theme))
                    .child(
                        div()
                            .flex_1()
                            .w_full()
                            .min_w_0()
                            .min_h_0()
                            .flex()
                            .flex_col()
                            .justify_center()
                            .items_start()
                            .py(px(28.0))
                            .pl(px(layout.split_left_pad) + effective_safe_area.left_px())
                            .pr(px(32.0) + effective_safe_area.right_px())
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(420.0))
                                    .h(px(620.0))
                                    .max_h_full()
                                    .rounded(px(24.0))
                                    .border_1()
                                    .border_color(card_border)
                                    .bg(card_bg)
                                    .shadow_lg()
                                    .p(px(22.0))
                                    .flex()
                                    .flex_col()
                                    .child(picker_el),
                            ),
                    );
            }

            return div()
                .id(id)
                .relative()
                .flex_1()
                .w_full()
                .h_full()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .bg(theme.bg_canvas)
                .font_family(theme.font_family)
                .child(AuthBackdrop::render(window, theme))
                .child(picker_el);
        }

        let (mode_key, raw_body) = match state.auth_view_mode {
            AuthViewMode::Welcome => (
                "welcome",
                render_welcome_view(state, inputs, layout, theme, window, cx).into_any_element(),
            ),
            AuthViewMode::Login => (
                "login",
                render_login_view(state, inputs, layout, theme, window, cx).into_any_element(),
            ),
            AuthViewMode::Register => (
                "register",
                render_register_view(state, inputs, layout, theme, cx).into_any_element(),
            ),
        };

        let dir = if state.auth_step_direction < 0 {
            -1.0
        } else {
            1.0
        };
        let body_content = div()
            .w_full()
            .flex()
            .justify_center()
            .child(raw_body)
            .with_animation(
                ElementId::Name(format!("auth-view-anim-{mode_key}").into()),
                Animation::new(Duration::from_millis(220)).with_easing(ease_out_quint()),
                move |el, delta| {
                    let shift = (1.0 - delta) * 20.0 * dir;
                    el.ml(px(shift)).mr(px(-shift)).opacity(delta)
                },
            );

        if layout.is_split_card {
            let is_dark = theme.mode == ThemeMode::Dark;
            let card_bg = if is_dark {
                theme.bg_surface.opacity(0.88)
            } else {
                theme.bg_surface.opacity(0.92)
            };
            let card_border = if is_dark {
                theme.primary_hover.opacity(0.28)
            } else {
                theme.primary.opacity(0.18)
            };

            return div()
                .id(id)
                .relative()
                .flex_1()
                .w_full()
                .h_full()
                .min_w_0()
                .min_h_0()
                .flex()
                .flex_col()
                .bg(theme.bg_canvas)
                .font_family(theme.font_family)
                .child(AuthBackdrop::render(window, theme))
                // Top-right theme toggle floating over the studio backdrop
                .child(
                    div()
                        .w_full()
                        .flex_shrink_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_end()
                        .pt(px(20.0) + effective_safe_area.top_px())
                        .px(px(28.0))
                        .child(
                            Button::new("auth-top-theme-toggle")
                                .ghost()
                                .size(ButtonSize::IconSm)
                                .rounded(px(10.0))
                                .theme(theme)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.state.auth_theme_dialog_open = true;
                                    cx.notify();
                                }))
                                .child(app_icon(
                                    AppIcon::Palette,
                                    IconSize::Md,
                                    IconTone::Muted,
                                    theme,
                                )),
                        ),
                )
                // Left-aligned floating auth card (Teams-inspired split layout)
                .child(
                    ScrollArea::new("auth-scroll-body")
                        .vertical()
                        .scrollbar_mode(ScrollbarMode::Always)
                        .theme(theme)
                        .flex_1()
                        .w_full()
                        .min_w_0()
                        .min_h_0()
                        .rounded_none()
                        .viewport_style(move |s| {
                            *s = std::mem::take(s)
                                .rounded_none()
                                .pt(px(8.0))
                                .pb(px(28.0) + effective_safe_area.total_bottom_px())
                                .pl(px(layout.split_left_pad) + effective_safe_area.left_px())
                                .pr(px(32.0) + effective_safe_area.right_px());
                        })
                        .child(
                            div()
                                .w_full()
                                .min_h_full()
                                .flex()
                                .flex_col()
                                .items_start()
                                .cx_when(layout.center_vertically, |d| d.justify_center())
                                .cx_when(!layout.center_vertically, |d| d.justify_start())
                                .child(
                                    div()
                                        .w_full()
                                        .max_w(px(420.0))
                                        .rounded(px(24.0))
                                        .border_1()
                                        .border_color(card_border)
                                        .bg(card_bg)
                                        .shadow_lg()
                                        .p(px(28.0))
                                        .flex()
                                        .flex_col()
                                        .gap(px(18.0))
                                        .children(show_back.then(|| {
                                            div().w_full().flex().justify_start().child(
                                                Button::new("auth-top-back-btn")
                                                    .ghost()
                                                    .size(ButtonSize::Sm)
                                                    .rounded(px(10.0))
                                                    .icon_start(AppIcon::ArrowLeft)
                                                    .theme(theme)
                                                    .disabled(state.is_busy)
                                                    .child(umuryango_i18n::t(
                                                        state.locale,
                                                        |m| m.common.back,
                                                    ))
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.handle_auth_back(cx)
                                                    })),
                                            )
                                        }))
                                        .child(body_content)
                                        .child(
                                            div()
                                                .w_full()
                                                .pt(px(6.0))
                                                .child(render_auth_footer(state, theme, cx)),
                                        ),
                                ),
                        ),
                )
                .children(render_auth_theme_dialog(state, theme, cx));
        }

        div()
            .id(id)
            .relative()
            .flex_1()
            .w_full()
            .h_full()
            .min_w_0()
            .min_h_0()
            .flex()
            .flex_col()
            .bg(theme.bg_canvas)
            .font_family(theme.font_family)
            // Geometric dark/light SVG backdrop
            .child(AuthBackdrop::render(window, theme))
            // Top Bar: Back button (when navigating away from Welcome) on left + standalone Theme toggle on right
            .child(
                div()
                    .w_full()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .pt(px(layout.top_bar_pt) + effective_safe_area.top_px())
                    .pb(px(8.0))
                    .pl(px(layout.outer_px) + effective_safe_area.left_px())
                    .pr(px(layout.outer_px) + effective_safe_area.right_px())
                    .child(if show_back {
                        Button::new("auth-top-back-btn")
                            .ghost()
                            .size(ButtonSize::Sm)
                            .rounded(px(10.0))
                            .icon_start(AppIcon::ArrowLeft)
                            .theme(theme)
                            .disabled(state.is_busy)
                            .child(umuryango_i18n::t(state.locale, |m| m.common.back))
                            .on_click(cx.listener(|this, _, _, cx| this.handle_auth_back(cx)))
                            .into_any_element()
                    } else {
                        div().h(px(36.0)).w(px(1.0)).into_any_element()
                    })
                    .child(
                        Button::new("auth-top-theme-toggle")
                            .ghost()
                            .size(ButtonSize::IconSm)
                            .rounded(px(10.0))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.auth_theme_dialog_open = true;
                                cx.notify();
                            }))
                            .child(app_icon(
                                AppIcon::Palette,
                                IconSize::Md,
                                IconTone::Muted,
                                theme,
                            )),
                    ),
            )
            // Scrollable Main Body
            .child(
                ScrollArea::new("auth-scroll-body")
                    .vertical()
                    .scrollbar_mode(ScrollbarMode::Always)
                    .theme(theme)
                    .flex_1()
                    .w_full()
                    .min_w_0()
                    .min_h_0()
                    .rounded_none()
                    .viewport_style(move |s| {
                        *s = std::mem::take(s)
                            .rounded_none()
                            .pt(px(layout.body_pt))
                            .pb(if layout.center_vertically {
                                px(layout.body_pb)
                            } else {
                                px(layout.body_pb) + effective_safe_area.total_bottom_px()
                            })
                            .pl(px(layout.outer_px) + effective_safe_area.left_px())
                            .pr(px(layout.outer_px) + effective_safe_area.right_px());
                    })
                    .child(
                        div()
                            .w_full()
                            .min_h_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .cx_when(layout.center_vertically, |d| d.justify_center())
                            .cx_when(!layout.center_vertically, |d| d.justify_start())
                            .child(
                                div()
                                    .w_full()
                                    .max_w(px(AUTH_MAX_WIDTH_PX))
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .items_center()
                                    .child(body_content),
                            )
                            .children((!layout.center_vertically).then(|| {
                                div()
                                    .w_full()
                                    .mt(px(20.0))
                                    .child(render_auth_footer(state, theme, cx))
                            })),
                    ),
            )
            // Bottom Auth Footer (Language & Theme Popover + Terms · Privacy) on taller viewports
            .children(layout.center_vertically.then(|| {
                div()
                    .w_full()
                    .flex_shrink_0()
                    .pt(px(6.0))
                    .pb(px(32.0) + effective_safe_area.total_bottom_px())
                    .pl(px(layout.outer_px) + effective_safe_area.left_px())
                    .pr(px(layout.outer_px) + effective_safe_area.right_px())
                    .child(render_auth_footer(state, theme, cx))
            }))
            .children(render_auth_theme_dialog(state, theme, cx))
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use umuryango_i18n::Locale;

    #[test]
    fn small_phone_layout_uses_compact_logo_and_wordmark() {
        let layout = AuthResponsiveLayout::compute(375.0, 667.0, SafeAreaInsets::zero(), false);
        assert!(layout.is_mobile);
        assert!(layout.is_narrow);
        assert!(layout.center_vertically);
        assert_eq!(layout.outer_px, 28.0);
        assert_eq!(layout.logo_size, 76.0);
        assert_eq!(layout.wordmark_width, 190.0);
    }

    #[test]
    fn ultra_narrow_phone_reduces_outer_gutter() {
        let layout = AuthResponsiveLayout::compute(320.0, 568.0, SafeAreaInsets::zero(), true);
        assert!(layout.is_mobile);
        assert!(layout.is_narrow);
        assert!(layout.center_vertically);
        assert_eq!(layout.outer_px, 24.0);
    }

    #[test]
    fn short_viewport_or_open_ime_disables_vertical_centering() {
        let mut insets = SafeAreaInsets::zero();
        insets.ime_height = 360.0;
        let layout = AuthResponsiveLayout::compute(390.0, 844.0, insets, true);
        assert!(!layout.center_vertically);
    }

    #[test]
    fn desktop_layout_preserves_generous_spacing_and_uses_split_card() {
        let layout = AuthResponsiveLayout::compute(1280.0, 800.0, SafeAreaInsets::zero(), false);
        assert!(!layout.is_mobile);
        assert!(!layout.is_narrow);
        assert!(layout.is_split_card);
        assert_eq!(layout.split_left_pad, 64.0);
        assert!(layout.center_vertically);
        assert_eq!(layout.outer_px, 32.0);
        assert_eq!(layout.logo_size, 64.0);
        assert_eq!(layout.wordmark_width, 172.0);
    }

    #[test]
    fn auth_bilingual_keys_exist_in_both_locales() {
        for key in [
            "auth.welcome_back",
            "auth.continue_with_google",
            "auth.or",
            "auth.continue_btn",
            "auth.next_btn",
            "auth.show_password",
            "auth.hide_password",
            "legal.title",
            "legal.free_app_title",
            "legal.free_app_body",
            "legal.no_selling_or_sharing_title",
            "legal.no_selling_or_sharing_body",
            "legal.private_families_codes_title",
            "legal.private_families_codes_body",
            "legal.same_family_visibility_title",
            "legal.same_family_visibility_body",
            "legal.local_neon_storage_title",
            "legal.local_neon_storage_body",
            "legal.user_security_title",
            "legal.user_security_body",
            "legal.data_safety_truth_title",
            "legal.data_safety_truth_body",
            "legal.consent_checkbox",
            "legal.read_terms",
            "legal.consent_required",
            "auth.google_auth_opening",
            "auth.google_auth_signing_in",
            "auth.google_auth_failed",
            "auth.google_auth_cancelled",
            "auth.google_auth_cancelled_native",
            "auth.google_auth_no_account",
            "auth.google_auth_invalid_token",
            "auth.google_auth_not_configured",
            "auth.google_complete_registration",
            "auth.google_signup_expired",
            "auth.register_step1_desc",
            "auth.register_step2_desc",
            "auth.register_step3_desc",
            "auth.age_label",
            "auth.dob_day",
            "auth.dob_month",
            "auth.dob_year",
            "auth.dob_required",
            "auth.dob_invalid",
            "auth.email_already_exists",
            "auth.month_1",
            "auth.month_2",
            "auth.month_3",
            "auth.month_4",
            "auth.month_5",
            "auth.month_6",
            "auth.month_7",
            "auth.month_8",
            "auth.month_9",
            "auth.month_10",
            "auth.month_11",
            "auth.month_12",
            "auth.phone_required",
            "auth.phone_invalid",
            "auth.password_required",
            "auth.passwords_mismatch",
            "auth.google_no_password_hint",
            "auth.language_label",
            "auth.theme_label",
            "auth.locale_english",
            "auth.locale_kinyarwanda",
            "auth.search_country_region",
            "auth.select_country",
            "auth.no_countries_found",
            "common.light_mode",
            "common.dark_mode",
        ] {
            let en = umuryango_i18n::t_dyn(Locale::En, key);
            let rw = umuryango_i18n::t_dyn(Locale::Rw, key);
            assert_ne!(en, key, "Missing English key {key}");
            assert_ne!(rw, key, "Missing Kinyarwanda key {key}");
        }
    }
}
