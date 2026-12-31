//! Dedicated full-page Country / Region Picker for phone authentication.
//!
//! Replaces cramped dropdown popovers on mobile and desktop with a clean,
//! thumb-friendly searchable list inspired by modern fintech country pickers.

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, ElementId, FontWeight, InteractiveElement, IntoElement, ObjectFit, ParentElement,
    Styled, div, px,
};

use super::auth::AuthResponsiveLayout;
use super::auth_inputs::AuthInputs;
use super::auth_views::CONTROL_HEIGHT_PX;
use crate::RootView;
use crate::common::countries::{COUNTRIES, CountryPreset, country_flag_path};
use crate::common::{Input, ScrollArea, ScrollbarMode};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::safe_area::SafeAreaInsets;
use crate::state::AppState;
use crate::theme::{SemanticTheme, ThemeMode};

const PICKER_MAX_WIDTH_PX: f32 = 440.0;

/// Filters and orders [`COUNTRIES`] for the Country Picker page.
///
/// - When `raw_query` is empty, the active country (`active_iso`) is placed first
///   at the top of the list followed by all remaining countries without duplication.
/// - When `raw_query` is non-empty, matches multi-word tokens against country name,
///   ISO-3166 alpha-2 code, and calling code (with or without `+`), ranking exact
///   and prefix matches first.
pub(crate) fn filter_and_order_countries(
    active_iso: &str,
    raw_query: &str,
) -> Vec<&'static CountryPreset> {
    let query = raw_query.trim().to_lowercase();
    if query.is_empty() {
        let mut ordered = Vec::with_capacity(COUNTRIES.len());
        if let Some(selected) = COUNTRIES
            .iter()
            .find(|c| c.iso.eq_ignore_ascii_case(active_iso))
        {
            ordered.push(selected);
        }
        for preset in COUNTRIES {
            if !preset.iso.eq_ignore_ascii_case(active_iso) {
                ordered.push(preset);
            }
        }
        return ordered;
    }

    let query_no_plus = query.trim_start_matches('+');
    let tokens: Vec<&str> = query.split_whitespace().collect();

    let mut matches: Vec<(u8, &'static CountryPreset)> = COUNTRIES
        .iter()
        .filter_map(|c| {
            let name_lower = c.name.to_lowercase();
            let iso_lower = c.iso.to_lowercase();
            let dial_digits = c.dial_code.trim_start_matches('+');

            let all_match = tokens.iter().all(|tok| {
                let tok_digits = tok.trim_start_matches('+');
                name_lower.contains(tok)
                    || iso_lower.contains(tok)
                    || c.dial_code.contains(tok)
                    || (!tok_digits.is_empty() && dial_digits.contains(tok_digits))
            });
            if !all_match {
                return None;
            }

            let rank = if iso_lower == query
                || (!query_no_plus.is_empty() && dial_digits == query_no_plus)
                || name_lower == query
            {
                0
            } else if name_lower.starts_with(&query)
                || (!query_no_plus.is_empty() && dial_digits.starts_with(query_no_plus))
            {
                1
            } else if c.iso.eq_ignore_ascii_case(active_iso) {
                2
            } else {
                3
            };
            Some((rank, c))
        })
        .collect();

    matches.sort_by_key(|(rank, _)| *rank);
    matches.into_iter().map(|(_, preset)| preset).collect()
}

/// Clickable `[Flag +250 ▾]` prefix inside `PhoneInput` that opens the dedicated Country Picker page.
pub(crate) fn render_auth_country_trigger(
    id: impl Into<ElementId>,
    state: &AppState,
    inputs: &AuthInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let is_dark = theme.mode == ThemeMode::Dark;
    let divider_color = if is_dark {
        theme.text_primary.opacity(0.14)
    } else {
        theme.border_subtle
    };
    let hover_bg = if is_dark {
        gpui_kit::white().opacity(0.06)
    } else {
        theme.bg_elevated.opacity(0.55)
    };
    let active_iso = state.auth_phone_country_iso.clone();
    let active_code = state.auth_phone_country_code.clone();
    let search_entity = inputs.country_search.clone();
    let disabled = state.is_busy;
    let search_ph = umuryango_i18n::t(state.locale, |m| m.auth.search_country_region);

    div()
        .id(id)
        .h(px(CONTROL_HEIGHT_PX))
        .px(px(12.0))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .border_r_1()
        .border_color(divider_color)
        .when(!disabled, |d| {
            d.cursor_pointer()
                .hover(move |s| s.bg(hover_bg))
                .on_click(cx.listener(move |this, _, window, cx| {
                    if this.state.is_busy {
                        return;
                    }
                    this.state.auth_phone_country_open = true;
                    this.state.auth_phone_country_query.clear();
                    let ph = search_ph.clone();
                    search_entity.update(cx, |inp, cx| {
                        inp.set_placeholder(ph, window, cx);
                        inp.set_value("", window, cx);
                        inp.focus(window, cx);
                    });
                    cx.notify();
                }))
        })
        .child(
            div()
                .size(px(22.0))
                .rounded_full()
                .overflow_hidden()
                .flex_shrink_0()
                .border_1()
                .border_color(divider_color)
                .child(
                    gpui_kit::img(country_flag_path(&active_iso))
                        .size_full()
                        .rounded_full()
                        .object_fit(ObjectFit::Cover),
                ),
        )
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_primary)
                .child(active_code),
        )
        .child(app_icon(
            AppIcon::ChevronDown,
            IconSize::Xs,
            IconTone::Muted,
            theme,
        ))
}

/// Full-page searchable Country / Region Picker view inside `AuthScreen`.
pub(crate) fn render_country_picker_page(
    state: &AppState,
    inputs: &AuthInputs,
    layout: AuthResponsiveLayout,
    safe_area: SafeAreaInsets,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let is_dark = theme.mode == ThemeMode::Dark;
    let active_iso = state.auth_phone_country_iso.clone();
    let query = state.auth_phone_country_query.clone();
    let has_query = !query.trim().is_empty();
    let filtered = filter_and_order_countries(&active_iso, &query);

    let search_entity = inputs.country_search.clone();
    let clear_search_entity = inputs.country_search.clone();
    let back_search_entity = inputs.country_search.clone();
    let back_phone_entity = inputs.phone.clone();

    let pill_bg = if is_dark {
        theme.bg_surface.opacity(0.92)
    } else {
        theme.bg_surface
    };
    let pill_border = if is_dark {
        theme.text_primary.opacity(0.12)
    } else {
        theme.border_subtle
    };
    let selected_row_bg = if is_dark {
        theme.text_primary.opacity(0.09)
    } else {
        theme.accent_primary.opacity(0.10)
    };
    let selected_row_border = if is_dark {
        theme.text_primary.opacity(0.10)
    } else {
        theme.accent_primary.opacity(0.24)
    };
    let hover_row_bg = if is_dark {
        theme.text_primary.opacity(0.05)
    } else {
        theme.bg_elevated.opacity(0.45)
    };
    let flag_ring = if is_dark {
        theme.text_primary.opacity(0.14)
    } else {
        theme.border_subtle
    };
    let badge_bg = if is_dark {
        gpui_kit::white()
    } else {
        theme.accent_primary
    };

    let horiz_gutter = if layout.is_split_card {
        0.0
    } else if layout.is_mobile {
        16.0
    } else {
        24.0
    };
    let top_pad = if layout.is_split_card {
        0.0
    } else if layout.is_mobile {
        16.0
    } else {
        24.0
    };

    // Pinned Top Header: Back button + Rounded Pill Search Bar
    let top_search_header = div()
        .w_full()
        .flex_shrink_0()
        .pt(px(top_pad) + safe_area.top_px())
        .pb(px(12.0))
        .pl(px(horiz_gutter) + safe_area.left_px())
        .pr(px(horiz_gutter) + safe_area.right_px())
        .flex()
        .justify_center()
        .child(
            div()
                .w_full()
                .max_w(px(PICKER_MAX_WIDTH_PX))
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    div()
                        .id("auth-country-picker-back-btn")
                        .size(px(44.0))
                        .rounded_full()
                        .bg(pill_bg)
                        .border_1()
                        .border_color(pill_border)
                        .flex_shrink_0()
                        .cursor_pointer()
                        .flex()
                        .items_center()
                        .justify_center()
                        .hover(move |s| s.bg(hover_row_bg))
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.state.auth_phone_country_open = false;
                            this.state.auth_phone_country_query.clear();
                            back_search_entity.update(cx, |inp, cx| inp.set_value("", window, cx));
                            back_phone_entity.update(cx, |inp, cx| inp.focus(window, cx));
                            cx.notify();
                        }))
                        .child(app_icon(
                            AppIcon::ArrowLeft,
                            IconSize::Sm,
                            IconTone::Default,
                            theme,
                        )),
                )
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .h(px(44.0))
                        .px(px(14.0))
                        .rounded_full()
                        .bg(pill_bg)
                        .border_1()
                        .border_color(pill_border)
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(app_icon(
                            AppIcon::Search,
                            IconSize::Sm,
                            IconTone::Muted,
                            theme,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .child(Input::new(&search_entity).borderless(true).theme(theme)),
                        )
                        .children(has_query.then(|| {
                            div()
                                .id("auth-country-picker-search-clear")
                                .size(px(26.0))
                                .rounded_full()
                                .flex_shrink_0()
                                .cursor_pointer()
                                .flex()
                                .items_center()
                                .justify_center()
                                .hover(move |s| s.bg(hover_row_bg))
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.state.auth_phone_country_query.clear();
                                    clear_search_entity.update(cx, |inp, cx| {
                                        inp.set_value("", window, cx);
                                        inp.focus(window, cx);
                                    });
                                    cx.notify();
                                }))
                                .child(app_icon(
                                    AppIcon::Close,
                                    IconSize::Xs,
                                    IconTone::Muted,
                                    theme,
                                ))
                        })),
                ),
        );

    // Full-Height Scrollable Country List
    let mut list_col = div()
        .w_full()
        .max_w(px(PICKER_MAX_WIDTH_PX))
        .flex()
        .flex_col()
        .gap(px(4.0));

    if filtered.is_empty() {
        list_col = list_col.child(
            div()
                .w_full()
                .py(px(40.0))
                .px(px(16.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(app_icon(
                    AppIcon::Search,
                    IconSize::Lg,
                    IconTone::Muted,
                    theme,
                ))
                .child(
                    div()
                        .text_sm()
                        .text_center()
                        .text_color(theme.text_muted)
                        .child(umuryango_i18n::t(state.locale, |m| {
                            m.auth.no_countries_found
                        })),
                ),
        );
    } else {
        for preset in filtered {
            let is_selected = preset.iso.eq_ignore_ascii_case(&active_iso);
            let iso = preset.iso;
            let code = preset.dial_code;
            let ph = preset.placeholder;
            let phone_ent = inputs.phone.clone();
            let search_ent = inputs.country_search.clone();

            let row_bg = if is_selected {
                selected_row_bg
            } else {
                gpui_kit::transparent_black()
            };

            let flag_avatar = div()
                .relative()
                .size(px(36.0))
                .flex_shrink_0()
                .child(
                    div()
                        .size(px(36.0))
                        .rounded_full()
                        .overflow_hidden()
                        .border_1()
                        .border_color(flag_ring)
                        .child(
                            gpui_kit::img(country_flag_path(iso))
                                .size_full()
                                .rounded_full()
                                .object_fit(ObjectFit::Cover),
                        ),
                )
                .children(is_selected.then(|| {
                    div()
                        .absolute()
                        .bottom(px(-1.0))
                        .right(px(-1.0))
                        .size(px(16.0))
                        .rounded_full()
                        .bg(badge_bg)
                        .border_1()
                        .border_color(theme.bg_canvas)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            gpui_kit::svg()
                                .path(AppIcon::Check.asset_path())
                                .size(px(9.5))
                                .text_color(if is_dark {
                                    theme.bg_canvas
                                } else {
                                    gpui_kit::white()
                                }),
                        )
                }));

            let mut row = div()
                .id(format!("auth-country-row-{iso}"))
                .w_full()
                .min_h(px(54.0))
                .px(px(14.0))
                .py(px(9.0))
                .rounded(px(16.0))
                .bg(row_bg)
                .cursor_pointer()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(14.0));

            if is_selected {
                row = row.border_1().border_color(selected_row_border);
            } else {
                row = row.hover(move |s| s.bg(hover_row_bg));
            }

            list_col = list_col.child(
                row.on_click(cx.listener(move |this, _, window, cx| {
                    this.select_auth_phone_country(
                        iso,
                        code,
                        ph,
                        &phone_ent,
                        &search_ent,
                        window,
                        cx,
                    );
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(14.0))
                        .child(flag_avatar)
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .truncate()
                                .text_sm()
                                .font_weight(if is_selected {
                                    FontWeight::SEMIBOLD
                                } else {
                                    FontWeight::NORMAL
                                })
                                .text_color(theme.text_primary)
                                .child(preset.name),
                        ),
                )
                .child(
                    div()
                        .flex_shrink_0()
                        .text_sm()
                        .font_weight(if is_selected {
                            FontWeight::MEDIUM
                        } else {
                            FontWeight::NORMAL
                        })
                        .text_color(if is_selected {
                            theme.text_secondary
                        } else {
                            theme.text_muted
                        })
                        .child(preset.dial_code),
                ),
            );
        }
    }

    div()
        .id("auth-country-picker-page")
        .flex_1()
        .w_full()
        .h_full()
        .min_w_0()
        .min_h_0()
        .flex()
        .flex_col()
        .child(top_search_header)
        .child(
            ScrollArea::new("auth-country-picker-scroll")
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
                        .pl(px(horiz_gutter) + safe_area.left_px())
                        .pr(px(horiz_gutter) + safe_area.right_px())
                        .pb(px(24.0) + safe_area.total_bottom_px());
                })
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_col()
                        .items_center()
                        .child(list_col),
                ),
        )
}

impl RootView {
    pub fn select_auth_phone_country(
        &mut self,
        iso: &str,
        dial_code: &str,
        placeholder: &str,
        phone_input: &gpui_kit::Entity<crate::common::InputState>,
        search_input: &gpui_kit::Entity<crate::common::InputState>,
        window: &mut gpui_kit::Window,
        cx: &mut Context<Self>,
    ) {
        self.state.auth_phone_country_iso = iso.to_string();
        self.state.auth_phone_country_code = dial_code.to_string();
        self.state.auth_phone_country_open = false;
        self.state.auth_phone_country_query.clear();
        self.state.auth_phone_error = None;
        if dial_code == "+250" && self.state.auth_phone.starts_with('0') {
            self.state.auth_phone = self.state.auth_phone.trim_start_matches('0').to_string();
        }
        let ph = placeholder.to_string();
        phone_input.update(cx, |inp, cx| {
            inp.set_placeholder(ph, window, cx);
            inp.focus(window, cx);
        });
        search_input.update(cx, |inp, cx| inp.set_value("", window, cx));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn empty_query_pins_active_country_first_without_duplicates() {
        let ordered = filter_and_order_countries("GB", "");
        assert_eq!(ordered.len(), COUNTRIES.len());
        assert_eq!(ordered[0].iso, "GB");
        let gb_count = ordered.iter().filter(|c| c.iso == "GB").count();
        assert_eq!(gb_count, 1);
    }

    #[test]
    fn query_matches_country_name_iso_and_dial_code() {
        let by_name = filter_and_order_countries("RW", "united kingdom");
        assert!(!by_name.is_empty());
        assert_eq!(by_name[0].iso, "GB");

        let by_dial = filter_and_order_countries("GB", "250");
        assert!(!by_dial.is_empty());
        assert_eq!(by_dial[0].iso, "RW");

        let by_iso = filter_and_order_countries("RW", "fr");
        assert!(by_iso.iter().any(|c| c.iso == "FR"));
    }
}
