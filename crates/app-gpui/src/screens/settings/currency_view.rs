//! Currency subpage: select display currency (default: RWF) with live FX conversion.

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use rust_decimal::Decimal;
use rust_decimal::prelude::ToPrimitive;
use umuryango_i18n::t;

use crate::RootView;
use crate::common::countries::country_flag_path;
use crate::common::currencies::CURRENCIES;
use crate::common::{Card, CardContent, CardHeader, CardSize, CardTitle, Spinner};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::screens::dashboard::formatters::format_grouped_i128;
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub(super) fn render(
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let active_code = state.display_currency.as_str();

    let rate_summary = if active_code == "RWF" {
        t(loc, "settings.currency_default_hint")
    } else if state.currency_rate_from_rwf > Decimal::ZERO {
        let rwf_per_unit = (Decimal::ONE / state.currency_rate_from_rwf)
            .round()
            .to_i128()
            .unwrap_or(0);
        format!("1 {} ≈ {} RWF", active_code, format_grouped_i128(rwf_per_unit))
    } else {
        t(loc, "settings.currency_default_hint")
    };

    div().id("settings-currency-view").w_full().child(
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
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .gap(px(8.0))
                            .child(
                                CardTitle::new(t(loc, "settings.currency_title"))
                                    .text_base()
                                    .theme(theme),
                            )
                            .children(
                                state
                                    .currency_rate_loading
                                    .then(|| Spinner::new().size(IconSize::Sm).theme(theme)),
                            ),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(rate_summary),
                    ),
            )
            .child(
                CardContent::new()
                    .size(CardSize::Sm)
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(CURRENCIES.iter().map(|opt| {
                        let selected = active_code.eq_ignore_ascii_case(opt.code);
                        let border = if selected {
                            theme.accent_primary
                        } else {
                            theme.border_subtle
                        };
                        let hover_bg = theme.bg_surface;
                        let code = opt.code;
                        div()
                            .id(format!("settings-currency-{code}"))
                            .w_full()
                            .p(px(12.0))
                            .rounded(theme.radius_lg())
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
                                            .flex()
                                            .flex_col()
                                            .gap(px(2.0))
                                            .child(
                                                div()
                                                    .text_sm()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_primary)
                                                    .child(format!("{} ({})", opt.name, opt.code)),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .text_color(theme.text_muted)
                                                    .child(opt.symbol),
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
            ),
    )
}
