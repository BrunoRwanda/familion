//! About App subpage: brand icon, version/build info, OTA update check, and legal policy link.

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, div, px,
};
use umuryango_i18n::{t, t_args};

use crate::RootView;
use crate::common::{Button, ButtonSize, Card, CardContent, CardHeader, CardSize, CardTitle};
use crate::components::icon::{AppIcon, BrandMark, IconSize, IconTone, app_icon, brand_mark};
use crate::state::AppState;
use crate::theme::SemanticTheme;
use crate::updater::{UpdateStatus, current_build_number};

pub(super) fn render(
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let is_checking = state.updater.status.is_busy();
    let build_str = current_build_number().to_string();
    let build_label = t_args(loc, |m| m.updater.build_label, &[("build", &build_str)]);
    let version_line = format!("v{} ({})", env!("CARGO_PKG_VERSION"), build_label);

    div()
        .id("settings-about-view")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            Card::new()
                .size(CardSize::Sm)
                .gap(px(14.0))
                .py(px(18.0))
                .border_1()
                .border_color(theme.border_subtle)
                .theme(theme)
                .child(
                    CardHeader::new().size(CardSize::Sm).theme(theme).child(
                        CardTitle::new(t(loc, |m| m.settings.about_app))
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
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(14.0))
                                .child(brand_mark(BrandMark::AppIcon, 52.0))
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
                                                .child(t(loc, |m| m.common.app_name)),
                                        )
                                        .child(
                                            div()
                                                .text_xs()
                                                .text_color(theme.text_muted)
                                                .child(version_line),
                                        ),
                                ),
                        )
                        .children(match &state.updater.status {
                            UpdateStatus::UpToDate { .. } => {
                                Some(div().text_xs().text_color(theme.income_color).child(t_args(
                                    loc,
                                    |m| m.updater.up_to_date,
                                    &[
                                        ("version", env!("CARGO_PKG_VERSION")),
                                        ("build", &build_str),
                                    ],
                                )))
                            }
                            _ => None,
                        })
                        .child(
                            Button::new("settings-check-updates-btn")
                                .w_full()
                                .size(ButtonSize::Sm)
                                .icon_start(AppIcon::UpdateAvailable)
                                .label(if is_checking {
                                    t(loc, |m| m.updater.checking)
                                } else {
                                    t(loc, |m| m.updater.check_updates_btn)
                                })
                                .loading(is_checking)
                                .disabled(is_checking)
                                .theme(theme)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.check_for_updates(true, cx);
                                })),
                        ),
                ),
        )
        .child(render_developer_contact_card(loc, theme, cx))
        .child(
            Card::new()
                .size(CardSize::Sm)
                .py(px(14.0))
                .border_1()
                .border_color(theme.border_subtle)
                .theme(theme)
                .child(
                    CardContent::new().size(CardSize::Sm).child(
                        Button::new("settings-legal-policy-btn")
                            .w_full()
                            .outline()
                            .icon_start(AppIcon::Info)
                            .label(t(loc, |m| m.legal.title))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_terms_screen(cx);
                            })),
                    ),
                ),
        )
}

fn render_developer_contact_card(
    loc: umuryango_i18n::Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let links: [(&str, AppIcon, String, &str, &str); 6] = [
        (
            "about-link-website",
            AppIcon::Language,
            t(loc, |m| m.settings.dev_website),
            "Familion — Family & Personal Financial Accountability",
            "https://familion-app.vercel.app/",
        ),
        (
            "about-link-phone",
            AppIcon::Phone,
            t(loc, |m| m.settings.dev_phone),
            "+250781419525",
            "tel:+250781419525",
        ),
        (
            "about-link-whatsapp",
            AppIcon::WhatsApp,
            "WhatsApp".to_string(),
            "+250781419525",
            "https://wa.me/250781419525",
        ),
        (
            "about-link-email",
            AppIcon::Email,
            t(loc, |m| m.settings.dev_email),
            "brunorwanda4@gmail.com",
            "mailto:brunorwanda4@gmail.com",
        ),
        (
            "about-link-github",
            AppIcon::GitHub,
            "GitHub".to_string(),
            "brunorwanda4",
            "https://github.com/brunorwanda4",
        ),
        (
            "about-link-instagram",
            AppIcon::Instagram,
            "Instagram".to_string(),
            "bruno_rwanda",
            "https://instagram.com/bruno_rwanda",
        ),
    ];

    let hover_bg = theme.bg_surface;
    let rows = links.into_iter().map(|(row_id, icon, label, value, url)| {
        div()
            .id(row_id)
            .w_full()
            .p(px(12.0))
            .rounded(theme.radius_lg())
            .bg(theme.bg_canvas)
            .border_1()
            .border_color(theme.border_subtle.opacity(0.7))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg.opacity(0.8)))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.open_external_link(url, cx);
            }))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(app_icon(icon, IconSize::Sm, IconTone::Default, theme))
                    .child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(div().text_xs().text_color(theme.text_muted).child(label))
                            .child(
                                div()
                                    .w_full()
                                    .text_sm()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_primary)
                                    .child(value),
                            ),
                    ),
            )
            .child(app_icon(
                AppIcon::ChevronRight,
                IconSize::Xs,
                IconTone::Muted,
                theme,
            ))
    });

    Card::new()
        .size(CardSize::Sm)
        .gap(px(12.0))
        .py(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                CardTitle::new(t(loc, |m| m.settings.dev_contact_title))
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
                .children(rows),
        )
}
