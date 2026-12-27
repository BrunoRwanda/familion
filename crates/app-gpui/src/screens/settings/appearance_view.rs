//! Appearance subpage: Live Preview, Theme Mode, Studio Theme Presets,
//! Brand Accent Swatches + Custom #HEX, Hero Balance Card Swatches + Custom #HEX,
//! and Corner Roundness selector.

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, Entity, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
    svg,
};
use umuryango_core_domain::models::{CornerRadiusPreset, ThemePreferenceMode};
use umuryango_i18n::{Locale, t};

use super::SettingsScreenInputs;
use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{
    Button, ButtonSize, ButtonVariant, Card, CardContent, CardDescription, CardHeader, CardSize,
    CardTitle, Input, InputState,
};
use crate::components::dashboard::DashboardSurface;
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::AppState;
use crate::theme::{SemanticTheme, ThemeConfig, hex_to_hsla};
use crate::theme_presets::{
    BRAND_ACCENT_SWATCHES, HERO_CARD_SWATCHES, STUDIO_PRESETS, is_light_hsla,
};

pub(super) fn render(
    state: &AppState,
    inputs: &SettingsScreenInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let is_custom = state.theme_config != ThemeConfig::default()
        || state.radius_preset != CornerRadiusPreset::Default;

    div()
        .id("settings-appearance-view")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(render_live_preview_card(state, is_custom, loc, theme, cx))
        .child(render_theme_mode_card(state, loc, theme, cx))
        .child(render_studio_presets_card(state, loc, theme, cx))
        .child(render_color_swatches_card(
            "settings-brand-color-card",
            t(loc, "settings.brand_color_title"),
            t(loc, "settings.brand_color_desc"),
            &state.theme_config.primary,
            BRAND_ACCENT_SWATCHES,
            &inputs.brand_hex_input,
            true,
            loc,
            theme,
            cx,
        ))
        .child(render_color_swatches_card(
            "settings-hero-color-card",
            t(loc, "settings.hero_color_title"),
            t(loc, "settings.hero_color_desc"),
            &state.theme_config.hero_accent,
            HERO_CARD_SWATCHES,
            &inputs.hero_hex_input,
            false,
            loc,
            theme,
            cx,
        ))
        .child(render_corner_radius_card(state, loc, theme, cx))
}

fn render_live_preview_card(
    state: &AppState,
    is_custom: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let sample_balance = format_display_money(
        rust_decimal::Decimal::from(1_250_000),
        &state.display_currency,
        state.currency_rate_from_rwf,
    );

    Card::new()
        .size(CardSize::Sm)
        .gap(px(12.0))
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
                    .gap(px(8.0))
                    .child(
                        CardTitle::new(t(loc, "settings.live_preview_label"))
                            .text_base()
                            .theme(theme),
                    )
                    .children(is_custom.then(|| {
                        Button::new("settings-appearance-reset-btn")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .label(t(loc, "settings.reset_appearance_btn"))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.reset_theme_customization(window, cx);
                            }))
                    })),
            ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    div()
                        .w_full()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.gold_card_bg)
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex()
                                .flex_col()
                                .gap(px(2.0))
                                .child(
                                    div()
                                        .text_size(px(10.0))
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(surface.on_gold_muted)
                                        .child(t(loc, "dashboard.current_balance_caps")),
                                )
                                .child(
                                    div()
                                        .text_lg()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(surface.on_gold_ink)
                                        .child(sample_balance),
                                ),
                        )
                        .child(
                            div()
                                .px(px(12.0))
                                .py(px(6.0))
                                .rounded(theme.radius_md())
                                .bg(theme.primary)
                                .text_xs()
                                .font_weight(FontWeight::BOLD)
                                .text_color(surface.on_purple_ink)
                                .child(t(loc, "dashboard.handover_btn")),
                        ),
                ),
        )
}

fn render_theme_mode_card(
    state: &AppState,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let modes = [
        (
            ThemePreferenceMode::System,
            AppIcon::Device,
            t(loc, "settings.appearance_system"),
            t(loc, "settings.appearance_system_desc"),
            "settings-theme-system",
        ),
        (
            ThemePreferenceMode::Light,
            AppIcon::Sun,
            t(loc, "common.light_mode"),
            t(loc, "settings.light_theme_desc"),
            "settings-theme-light",
        ),
        (
            ThemePreferenceMode::Dark,
            AppIcon::Moon,
            t(loc, "common.dark_mode"),
            t(loc, "settings.dark_theme_desc"),
            "settings-theme-dark",
        ),
    ];
    let row_radius = theme.radius_lg();

    Card::new()
        .size(CardSize::Sm)
        .gap(px(10.0))
        .py(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                CardTitle::new(t(loc, "settings.appearance_mode"))
                    .text_base()
                    .theme(theme),
            ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(modes.into_iter().map(|(pref, icon, title, desc, row_id)| {
                    let selected = state.theme_preference == pref;
                    let border = if selected {
                        theme.accent_primary
                    } else {
                        theme.border_subtle
                    };
                    let hover_bg = theme.bg_elevated.opacity(0.45);
                    div()
                        .id(row_id)
                        .w_full()
                        .p(px(12.0))
                        .rounded(row_radius)
                        .bg(theme.bg_canvas)
                        .border_1()
                        .border_color(border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(hover_bg))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.set_theme_preference(pref, window, cx);
                        }))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(12.0))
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
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child(title),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_muted)
                                                .child(desc),
                                        ),
                                ),
                        )
                        .children(selected.then(|| {
                            app_icon(
                                AppIcon::Check,
                                IconSize::Md,
                                IconTone::AccentPrimary,
                                theme,
                            )
                        }))
                })),
        )
}

fn render_studio_presets_card(
    state: &AppState,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let row_radius = theme.radius_lg();

    Card::new()
        .size(CardSize::Sm)
        .gap(px(10.0))
        .py(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new()
                .size(CardSize::Sm)
                .theme(theme)
                .child(
                    CardTitle::new(t(loc, "settings.theme_presets_title"))
                        .text_base()
                        .theme(theme),
                )
                .child(
                    CardDescription::new(t(loc, "settings.theme_presets_desc"))
                        .text_xs()
                        .theme(theme),
                ),
        )
        .child(
            CardContent::new().size(CardSize::Sm).child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap(px(8.0))
                    .children(STUDIO_PRESETS.iter().copied().map(|preset| {
                        let active = preset.matches_config(&state.theme_config);
                        let border = if active {
                            theme.accent_primary
                        } else {
                            theme.border_subtle
                        };
                        let hover_bg = theme.bg_elevated.opacity(0.45);
                        let dot_bg = if theme.mode.is_dark() {
                            hex_to_hsla(preset.dark_surface)
                        } else {
                            hex_to_hsla(preset.light_canvas)
                        };
                        let dot_primary = hex_to_hsla(preset.primary);
                        let dot_hero = hex_to_hsla(preset.hero_accent);

                        div()
                            .id(format!("settings-preset-{}", preset.slug))
                            .min_w_0()
                            .p(px(12.0))
                            .rounded(row_radius)
                            .bg(theme.bg_canvas)
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.apply_theme_preset(preset, window, cx);
                            }))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(6.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(5.0))
                                            .child(
                                                div()
                                                    .size(px(14.0))
                                                    .rounded_full()
                                                    .bg(dot_bg)
                                                    .border_1()
                                                    .border_color(theme.border_subtle),
                                            )
                                            .child(
                                                div()
                                                    .size(px(14.0))
                                                    .rounded_full()
                                                    .bg(dot_primary),
                                            )
                                            .child(
                                                div()
                                                    .size(px(14.0))
                                                    .rounded_full()
                                                    .bg(dot_hero),
                                            ),
                                    )
                                    .children(active.then(|| {
                                        app_icon(
                                            AppIcon::Check,
                                            IconSize::Sm,
                                            IconTone::AccentPrimary,
                                            theme,
                                        )
                                    })),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .w_full()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            .child(t(loc, preset.label_key)),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .truncate()
                                            .text_size(px(11.0))
                                            .text_color(theme.text_muted)
                                            .child(t(loc, preset.desc_key)),
                                    ),
                            )
                    })),
            ),
        )
}

#[allow(clippy::too_many_arguments)]
fn render_color_swatches_card(
    card_id: &'static str,
    title: String,
    desc: String,
    active_hex: &str,
    swatches: &'static [(&'static str, &'static str)],
    hex_input: &Entity<InputState>,
    is_brand: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let active_preview_color = hex_to_hsla(active_hex);

    Card::new()
        .size(CardSize::Sm)
        .gap(px(10.0))
        .py(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new()
                .size(CardSize::Sm)
                .theme(theme)
                .child(CardTitle::new(title).text_base().theme(theme))
                .child(CardDescription::new(desc).text_xs().theme(theme)),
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
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .gap(px(10.0))
                        .children(swatches.iter().enumerate().map(|(idx, (_label, hex))| {
                            let selected = active_hex.eq_ignore_ascii_case(hex);
                            let swatch_hsla = hex_to_hsla(hex);
                            let check_ink = if is_light_hsla(swatch_hsla) {
                                hex_to_hsla("#18131F")
                            } else {
                                gpui_kit::white()
                            };
                            let hex_code = *hex;

                            div()
                                .id(format!("{card_id}-swatch-{idx}"))
                                .size(px(32.0))
                                .rounded(theme.radius_md())
                                .bg(swatch_hsla)
                                .border_2()
                                .border_color(if selected {
                                    theme.text_primary
                                } else {
                                    theme.border_subtle
                                })
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if is_brand {
                                        this.set_brand_accent_color(hex_code, window, cx);
                                    } else {
                                        this.set_hero_accent_color(hex_code, window, cx);
                                    }
                                }))
                                .children(selected.then(|| {
                                    svg()
                                        .path(AppIcon::Check.asset_path())
                                        .size(px(14.0))
                                        .text_color(check_ink)
                                }))
                        })),
                )
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .h(px(36.0))
                                .px(px(10.0))
                                .rounded(theme.radius_lg())
                                .bg(theme.bg_canvas)
                                .border_1()
                                .border_color(theme.border_subtle)
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .size(px(16.0))
                                        .flex_shrink_0()
                                        .rounded(px(4.0))
                                        .bg(active_preview_color)
                                        .border_1()
                                        .border_color(theme.border_subtle),
                                )
                                .child(
                                    div().flex_1().min_w_0().child(
                                        Input::new(hex_input).borderless(true).theme(theme),
                                    ),
                                ),
                        )
                        .child(
                            Button::new(format!("{card_id}-apply-hex"))
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .label(t(loc, "settings.apply_hex_btn"))
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    if is_brand {
                                        this.apply_custom_brand_hex(window, cx);
                                    } else {
                                        this.apply_custom_hero_hex(window, cx);
                                    }
                                })),
                        ),
                ),
        )
}

fn render_corner_radius_card(
    state: &AppState,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let radius_options = [
        (
            CornerRadiusPreset::Sharp,
            t(loc, "settings.radius_sharp"),
            t(loc, "settings.radius_sharp_desc"),
            "settings-radius-sharp",
        ),
        (
            CornerRadiusPreset::Subtle,
            t(loc, "settings.radius_subtle"),
            t(loc, "settings.radius_subtle_desc"),
            "settings-radius-subtle",
        ),
        (
            CornerRadiusPreset::Default,
            t(loc, "settings.radius_default"),
            t(loc, "settings.radius_default_desc"),
            "settings-radius-default",
        ),
        (
            CornerRadiusPreset::Rounded,
            t(loc, "settings.radius_rounded"),
            t(loc, "settings.radius_rounded_desc"),
            "settings-radius-rounded",
        ),
        (
            CornerRadiusPreset::Pill,
            t(loc, "settings.radius_pill"),
            t(loc, "settings.radius_pill_desc"),
            "settings-radius-pill",
        ),
    ];
    let row_radius = theme.radius_lg();

    Card::new()
        .size(CardSize::Sm)
        .gap(px(10.0))
        .py(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new()
                .size(CardSize::Sm)
                .theme(theme)
                .child(
                    CardTitle::new(t(loc, "settings.corner_radius"))
                        .text_base()
                        .theme(theme),
                )
                .child(
                    CardDescription::new(t(loc, "settings.corner_radius_desc"))
                        .text_xs()
                        .theme(theme),
                ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(radius_options.into_iter().map(
                    |(preset, title, desc, row_id)| {
                        let selected = state.radius_preset == preset;
                        let border = if selected {
                            theme.accent_primary
                        } else {
                            theme.border_subtle
                        };
                        let preview_border = if selected {
                            theme.accent_primary
                        } else {
                            theme.text_muted
                        };
                        let preview_bg = if selected {
                            theme.accent_primary.opacity(0.14)
                        } else {
                            theme.bg_surface
                        };
                        let hover_bg = theme.bg_elevated.opacity(0.45);
                        let preview_radius = px(preset.base_px().min(14.0));
                        div()
                            .id(row_id)
                            .w_full()
                            .p(px(12.0))
                            .rounded(row_radius)
                            .bg(theme.bg_canvas)
                            .border_1()
                            .border_color(border)
                            .cursor_pointer()
                            .hover(move |s| s.bg(hover_bg))
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(12.0))
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.set_radius_preset(preset, cx);
                            }))
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(12.0))
                                    .child(
                                        div()
                                            .size(px(28.0))
                                            .flex_shrink_0()
                                            .rounded(preview_radius)
                                            .border_2()
                                            .border_color(preview_border)
                                            .bg(preview_bg),
                                    )
                                    .child(
                                        div()
                                            .flex_1()
                                            .min_w_0()
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_primary)
                                                    .child(title),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.text_muted)
                                                    .child(desc),
                                            ),
                                    ),
                            )
                            .children(selected.then(|| {
                                app_icon(
                                    AppIcon::Check,
                                    IconSize::Md,
                                    IconTone::AccentPrimary,
                                    theme,
                                )
                            }))
                    },
                )),
        )
}
