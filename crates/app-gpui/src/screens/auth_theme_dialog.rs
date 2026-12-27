//! Theme Picker Dialog for the Auth screen, reusing Settings' Appearance
//! mode selector (System / Light / Dark) and Studio Theme Presets.

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_core_domain::models::ThemePreferenceMode;
use umuryango_i18n::t;

use crate::RootView;
use crate::common::{
    Button, ButtonSize, ButtonVariant, DialogContent, DialogDescription, DialogHeader,
    DialogOverlay, DialogPortal, DialogTitle,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::AppState;
use crate::theme::{SemanticTheme, hex_to_hsla};
use crate::theme_presets::STUDIO_PRESETS;

pub(crate) fn render_auth_theme_dialog(
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> Option<impl IntoElement> {
    if !state.auth_theme_dialog_open {
        return None;
    }

    let loc = state.locale;
    let modes = [
        (
            ThemePreferenceMode::System,
            AppIcon::Device,
            t(loc, "settings.appearance_system"),
            "auth-theme-mode-system",
        ),
        (
            ThemePreferenceMode::Light,
            AppIcon::Sun,
            t(loc, "common.light_mode"),
            "auth-theme-mode-light",
        ),
        (
            ThemePreferenceMode::Dark,
            AppIcon::Moon,
            t(loc, "common.dark_mode"),
            "auth-theme-mode-dark",
        ),
    ];

    let row_radius = theme.radius_lg();
    let hover_bg = theme.bg_elevated.opacity(0.45);

    Some(
        DialogPortal::new().priority(20).child(
            DialogOverlay::new("auth-theme-dialog-overlay")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.state.auth_theme_dialog_open = false;
                    cx.notify();
                }))
                .child(
                    DialogContent::new("auth-theme-dialog-content")
                        .show_close_button(false)
                        .w(px(420.0))
                        .max_w(px(440.0))
                        .theme(theme)
                        .child(
                            DialogHeader::new().child(
                            div()
                                .w_full()
                                .flex()
                                .flex_row()
                                .items_center()
                                .justify_between()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .gap(px(8.0))
                                        .child(app_icon(
                                            AppIcon::Palette,
                                            IconSize::Md,
                                            IconTone::AccentPrimary,
                                            theme,
                                        ))
                                        .child(
                                            DialogTitle::new(t(loc, "settings.appearance_title"))
                                                .theme(theme),
                                        ),
                                )
                                .child(
                                    Button::new("auth-theme-dialog-close")
                                        .variant(ButtonVariant::Ghost)
                                        .size(ButtonSize::IconSm)
                                        .rounded(px(8.0))
                                        .theme(theme)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.state.auth_theme_dialog_open = false;
                                            cx.notify();
                                        }))
                                        .child(app_icon(
                                            AppIcon::Close,
                                            IconSize::Sm,
                                            IconTone::Muted,
                                            theme,
                                        )),
                                ),
                        ),
                    )
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .gap(px(16.0))
                            // Mode selector (System / Light / Dark)
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_muted)
                                            .child(
                                                t(loc, "settings.appearance_mode").to_uppercase(),
                                            ),
                                    )
                                    .child(
                                        div().w_full().grid().grid_cols(3).gap(px(8.0)).children(
                                            modes.into_iter().map(|(pref, icon, label, id)| {
                                                let selected = state.theme_preference == pref;
                                                let border = if selected {
                                                    theme.accent_primary
                                                } else {
                                                    theme.border_subtle
                                                };
                                                div()
                                                    .id(id)
                                                    .min_w_0()
                                                    .p(px(10.0))
                                                    .rounded(row_radius)
                                                    .bg(theme.bg_canvas)
                                                    .border_1()
                                                    .border_color(border)
                                                    .cursor_pointer()
                                                    .hover(move |s| s.bg(hover_bg))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.set_theme_preference(
                                                                pref, window, cx,
                                                            );
                                                        },
                                                    ))
                                                    .flex()
                                                    .flex_col()
                                                    .items_center()
                                                    .gap(px(6.0))
                                                    .child(app_icon(
                                                        icon,
                                                        IconSize::Md,
                                                        if selected {
                                                            IconTone::AccentPrimary
                                                        } else {
                                                            IconTone::Muted
                                                        },
                                                        theme,
                                                    ))
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .font_weight(if selected {
                                                                FontWeight::SEMIBOLD
                                                            } else {
                                                                FontWeight::MEDIUM
                                                            })
                                                            .text_color(theme.text_primary)
                                                            .child(label),
                                                    )
                                            }),
                                        ),
                                    ),
                            )
                            // Studio Theme Presets
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_col()
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_muted)
                                                    .child(
                                                        t(loc, "settings.theme_presets_title")
                                                            .to_uppercase(),
                                                    ),
                                            )
                                            .child(
                                                DialogDescription::new(t(
                                                    loc,
                                                    "settings.theme_presets_desc",
                                                ))
                                                .theme(theme),
                                            ),
                                    )
                                    .child(
                                        div().w_full().grid().grid_cols(2).gap(px(8.0)).children(
                                            STUDIO_PRESETS.iter().copied().map(|preset| {
                                                let active =
                                                    preset.matches_config(&state.theme_config);
                                                let border = if active {
                                                    theme.accent_primary
                                                } else {
                                                    theme.border_subtle
                                                };
                                                let dot_bg = if theme.mode.is_dark() {
                                                    hex_to_hsla(preset.dark_surface)
                                                } else {
                                                    hex_to_hsla(preset.light_canvas)
                                                };
                                                let dot_primary = hex_to_hsla(preset.primary);
                                                let dot_hero = hex_to_hsla(preset.hero_accent);

                                                div()
                                                    .id(format!(
                                                        "auth-theme-preset-{}",
                                                        preset.slug
                                                    ))
                                                    .min_w_0()
                                                    .p(px(10.0))
                                                    .rounded(row_radius)
                                                    .bg(theme.bg_canvas)
                                                    .border_1()
                                                    .border_color(border)
                                                    .cursor_pointer()
                                                    .hover(move |s| s.bg(hover_bg))
                                                    .on_click(cx.listener(
                                                        move |this, _, window, cx| {
                                                            this.apply_theme_preset(
                                                                preset, window, cx,
                                                            );
                                                        },
                                                    ))
                                                    .flex()
                                                    .flex_row()
                                                    .items_center()
                                                    .justify_between()
                                                    .gap(px(8.0))
                                                    .child(
                                                        div()
                                                            .min_w_0()
                                                            .flex()
                                                            .flex_row()
                                                            .items_center()
                                                            .gap(px(8.0))
                                                            .child(
                                                                div()
                                                                    .flex()
                                                                    .flex_row()
                                                                    .items_center()
                                                                    .gap(px(3.0))
                                                                    .child(
                                                                        div()
                                                                            .size(px(10.0))
                                                                            .rounded_full()
                                                                            .bg(dot_bg)
                                                                            .border_1()
                                                                            .border_color(
                                                                                theme.border_subtle,
                                                                            ),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .size(px(10.0))
                                                                            .rounded_full()
                                                                            .bg(dot_primary),
                                                                    )
                                                                    .child(
                                                                        div()
                                                                            .size(px(10.0))
                                                                            .rounded_full()
                                                                            .bg(dot_hero),
                                                                    ),
                                                            )
                                                            .child(
                                                                div()
                                                                    .text_xs()
                                                                    .font_weight(if active {
                                                                        FontWeight::SEMIBOLD
                                                                    } else {
                                                                        FontWeight::MEDIUM
                                                                    })
                                                                    .text_color(theme.text_primary)
                                                                    .child(t(loc, preset.label_key)),
                                                            ),
                                                    )
                                                    .children(active.then(|| {
                                                        app_icon(
                                                            AppIcon::Check,
                                                            IconSize::Xs,
                                                            IconTone::AccentPrimary,
                                                            theme,
                                                        )
                                                    }))
                                            }),
                                        ),
                                    ),
                            ),
                    ),
            ),
        ),
    )
}
