//! Currency subpage: select display currency (default: RWF) and view live `1$` exchange rates
//! across all world countries simultaneously when online. Hides currencies and disables
//! currency switching whenever the device has no internet connection.

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use umuryango_i18n::t;

use super::SettingsScreenInputs;
use crate::RootView;
use crate::common::countries::country_flag_path;
use crate::common::currencies::{CURRENCIES, format_usd_benchmark_line};
use crate::common::{
    Button, ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyDescription, EmptyHeader,
    EmptyMedia, EmptyTitle, Input, Spinner,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub(super) fn render(
    state: &AppState,
    inputs: &SettingsScreenInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;

    // When offline, do not display or allow selecting currencies.
    if state.is_currency_offline() {
        return div()
            .id("settings-currency-offline")
            .w_full()
            .py(px(16.0))
            .child(
                Empty::new()
                    .bordered(true)
                    .theme(theme)
                    .bg(theme.bg_surface)
                    .p(px(28.0))
                    .child(
                        EmptyHeader::new()
                            .child(EmptyMedia::from_icon(AppIcon::SyncOffline).theme(theme))
                            .child(
                                EmptyTitle::new(t(loc, "settings.currency_offline_title"))
                                    .theme(theme),
                            )
                            .child(
                                EmptyDescription::new(t(loc, "settings.currency_offline_desc"))
                                    .theme(theme),
                            ),
                    )
                    .child(
                        EmptyContent::new().child(
                            Button::new("settings-currency-retry-btn")
                                .variant(ButtonVariant::Outline)
                                .size(ButtonSize::Sm)
                                .icon_start(AppIcon::SyncOnline)
                                .label(t(loc, "updater.retry"))
                                .loading(state.currency_rate_loading)
                                .theme(theme)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.refresh_currency_rates(true, cx);
                                })),
                        ),
                    ),
            )
            .into_any_element();
    }

    let loading_label = t(loc, "settings.currency_loading_rates");

    // Initial live check before rates arrive: wait for confirmed internet + live 1$ data
    if state.currency_rate_loading && state.currency_usd_rates.is_empty() {
        return div()
            .id("settings-currency-loading")
            .w_full()
            .py(px(40.0))
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(10.0))
            .child(Spinner::new().size(IconSize::Md).theme(theme))
            .child(
                div()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(loading_label),
            )
            .into_any_element();
    }

    let active_code = state.display_currency.as_str();
    let query = inputs.currency_search.read(cx).value().trim().to_lowercase();
    let has_query = !query.is_empty();
    let search_entity = inputs.currency_search.clone();

    let filtered: Vec<_> = CURRENCIES
        .iter()
        .filter(|opt| {
            if query.is_empty() {
                return true;
            }
            let hay = format!(
                "{} {} {} {} {}",
                opt.code, opt.name, opt.symbol, opt.country_iso, opt.countries
            )
            .to_lowercase();
            query.split_whitespace().all(|tok| hay.contains(tok))
        })
        .collect();

    let benchmark_hint = t(loc, "settings.currency_usd_base_hint");

    div()
        .id("settings-currency-view")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(10.0))
        // Search bar
        .child(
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
                        Input::new(&inputs.currency_search)
                            .borderless(true)
                            .theme(theme),
                    ),
                )
                .children(has_query.then(|| {
                    div()
                        .id("settings-currency-search-clear")
                        .flex_shrink_0()
                        .size(px(22.0))
                        .rounded(theme.radius_sm())
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(|s| s.bg(theme.bg_elevated))
                        .on_click(move |_, window, cx| {
                            search_entity.update(cx, |input, cx| {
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
        )
        // Compact live $1 benchmark strip + manual refresh trigger
        .child(
            div()
                .w_full()
                .px(px(12.0))
                .py(px(8.0))
                .rounded(theme.radius_md())
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle.opacity(0.65))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .truncate()
                        .child(benchmark_hint),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .flex()
                        .items_center()
                        .child(if state.currency_rate_loading {
                            Spinner::new()
                                .size(IconSize::Sm)
                                .theme(theme)
                                .into_any_element()
                        } else {
                            Button::new("settings-currency-refresh-btn")
                                .variant(ButtonVariant::Ghost)
                                .size(ButtonSize::IconSm)
                                .theme(theme)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.refresh_currency_rates(true, cx);
                                }))
                                .child(app_icon(
                                    AppIcon::SyncOnline,
                                    IconSize::Sm,
                                    IconTone::Muted,
                                    theme,
                                ))
                                .into_any_element()
                        }),
                ),
        )
        // All-country currency rows with live 1$ rate on every row simultaneously
        .child(if filtered.is_empty() {
            div()
                .w_full()
                .py(px(24.0))
                .flex()
                .items_center()
                .justify_center()
                .text_sm()
                .text_color(theme.text_muted)
                .child(t(loc, "common.no_results"))
                .into_any_element()
        } else {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(filtered.into_iter().map(|opt| {
                    let selected = active_code.eq_ignore_ascii_case(opt.code);
                    let border = if selected {
                        theme.accent_primary
                    } else {
                        theme.border_subtle
                    };
                    let hover_bg = theme.bg_elevated.opacity(0.45);
                    let code = opt.code;
                    let sub_text = format_usd_benchmark_line(opt, &state.currency_usd_rates)
                        .unwrap_or_else(|| opt.symbol.to_string());

                    div()
                        .id(format!("settings-currency-{code}"))
                        .w_full()
                        .p(px(12.0))
                        .rounded(theme.radius_lg())
                        .bg(theme.bg_surface)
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
                            this.set_display_currency(code, cx);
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
                                    gpui_kit::img(country_flag_path(opt.country_iso))
                                        .w(px(24.0))
                                        .h(px(16.0))
                                        .rounded(px(2.0))
                                        .flex_shrink_0(),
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
                                                .w_full()
                                                .min_w_0()
                                                .truncate()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child(format!("{} ({})", opt.name, opt.code)),
                                        )
                                        .child(
                                            div()
                                                .w_full()
                                                .min_w_0()
                                                .truncate()
                                                .text_xs()
                                                .text_color(if selected {
                                                    theme.text_secondary
                                                } else {
                                                    theme.text_muted
                                                })
                                                .child(sub_text),
                                        ),
                                ),
                        )
                        .children(selected.then(|| {
                            div().flex_shrink_0().child(app_icon(
                                AppIcon::Check,
                                IconSize::Md,
                                IconTone::AccentPrimary,
                                theme,
                            ))
                        }))
                }))
                .into_any_element()
        })
        .into_any_element()
}
