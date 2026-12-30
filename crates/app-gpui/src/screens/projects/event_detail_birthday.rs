//! Auto-generated birthday event detail sections (hero, celebrant metadata, and related plans).

use chrono::Datelike;
use gpui_kit::{
    ColorSpace, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px,
};
use umuryango_core_domain::models::ProjectItemKind;
use umuryango_i18n::{Locale, t, t_dyn};

use crate::RootView;
use crate::common::{
    Avatar, AvatarSize, Badge, Button, ButtonSize, Empty, EmptyDescription, EmptyHeader, EmptyMedia,
};
use crate::components::dashboard::DashboardSurface;
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::screens::dashboard::formatters::format_short_month_day;
use crate::state::{ActiveModal, AppState};
use crate::theme::SemanticTheme;

use super::event_detail::{
    BirthdayEventDetail, find_related_events_for_birthday, render_calendar_badge,
    render_desktop_back_title, render_meta_row,
};

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_birthday_event_content(
    birthday: &BirthdayEventDetail,
    state: &AppState,
    mobile: bool,
    gap: f32,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let member_uid = birthday.member_user_id;
    let next_date_iso = birthday.next_date.format("%Y-%m-%d").to_string();
    let next_date_iso_mobile = next_date_iso.clone();
    let next_date_iso_empty = next_date_iso.clone();

    let age_subtitle = if birthday.turning_age > 0 {
        let key = if birthday.is_today {
            "projects.birthday_turned_age_today"
        } else {
            "projects.birthday_turning_age"
        };
        t_dyn(loc, key).replace("{age}", &birthday.turning_age.to_string())
    } else {
        t(loc, |m| m.projects.birthday_badge)
    };

    let mut content = div()
        .w_full()
        .max_w(px(960.0))
        .mx_auto()
        .flex()
        .flex_col()
        .gap(px(gap));

    if !mobile {
        content = content.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(render_desktop_back_title(
                    "birthday-detail-back-btn",
                    birthday.title.clone(),
                    theme,
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .children(birthday.can_view_member.then(|| {
                            Button::new("birthday-detail-view-member-btn")
                                .outline()
                                .size(ButtonSize::Sm)
                                .icon_start(AppIcon::User)
                                .label(t(loc, |m| m.projects.birthday_view_member))
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.open_member_detail(member_uid, cx);
                                }))
                        }))
                        .child(
                            Button::new("birthday-detail-plan-event-btn")
                                .size(ButtonSize::Sm)
                                .icon_start(AppIcon::Add)
                                .label(t(loc, |m| m.projects.birthday_plan_event))
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_modal(ActiveModal::AddProject, window, cx);
                                    this.set_project_modal_kind(ProjectItemKind::Event, window, cx);
                                    this.set_project_modal_date(&next_date_iso, cx);
                                })),
                        ),
                ),
        );
    }

    let hero_bg = linear_gradient(
        135.0,
        linear_color_stop(theme.primary.opacity(0.22), 0.0),
        linear_color_stop(surface.card_bg, 0.72),
    )
    .color_space(ColorSpace::Oklab);

    let hero = div()
        .w_full()
        .p(px(18.0))
        .rounded(theme.radius_lg())
        .bg(hero_bg)
        .border_1()
        .border_color(if birthday.is_today {
            theme.primary.opacity(0.65)
        } else {
            theme.primary.opacity(0.35)
        })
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
                .child(render_calendar_badge(
                    &birthday.month_badge,
                    &birthday.day_badge,
                    birthday.is_today,
                    theme,
                ))
                .child(div().flex_shrink_0().child(Avatar::from_profile(
                    &birthday.member_name,
                    birthday.avatar_url.as_deref(),
                    AvatarSize::Lg,
                    theme,
                )))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(birthday.title.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    Badge::new(birthday.countdown_text.clone())
                                        .secondary()
                                        .theme(theme),
                                )
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::MEDIUM)
                                        .text_color(theme.text_secondary)
                                        .child(age_subtitle),
                                ),
                        ),
                ),
        )
        .children(mobile.then(|| {
            div()
                .w_full()
                .grid()
                .grid_cols(if birthday.can_view_member { 2 } else { 1 })
                .gap(px(8.0))
                .children(birthday.can_view_member.then(|| {
                    Button::new("birthday-detail-mobile-member-btn")
                        .outline()
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::User)
                        .label(t(loc, |m| m.projects.birthday_view_member))
                        .w_full()
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.open_member_detail(member_uid, cx);
                        }))
                }))
                .child(
                    Button::new("birthday-detail-mobile-plan-btn")
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::Add)
                        .label(t(loc, |m| m.projects.birthday_plan_event))
                        .w_full()
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_modal(ActiveModal::AddProject, window, cx);
                            this.set_project_modal_kind(ProjectItemKind::Event, window, cx);
                            this.set_project_modal_date(&next_date_iso_mobile, cx);
                        })),
                )
        }));

    let next_date_text = format!(
        "{}, {} · {}",
        format_short_month_day(loc, birthday.next_date),
        birthday.next_date.year(),
        birthday.countdown_text
    );
    let birth_date_text = format!(
        "{}, {}",
        format_short_month_day(loc, birthday.birth_date),
        birthday.birth_date.year()
    );

    let mut details_card = div()
        .w_full()
        .p(px(16.0))
        .rounded(theme.radius_lg())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(t(loc, |m| m.projects.birthday_details_title)),
        )
        .child(render_meta_row(
            t(loc, |m| m.projects.birthday_celebrant_label),
            birthday.member_name.clone(),
            false,
            &surface,
            theme,
        ))
        .child(render_meta_row(
            t(loc, |m| m.projects.birthday_next_date_label),
            next_date_text,
            true,
            &surface,
            theme,
        ))
        .child(render_meta_row(
            t(loc, |m| m.projects.birthday_birth_date_label),
            birth_date_text,
            true,
            &surface,
            theme,
        ))
        .child(render_meta_row(
            t(loc, |m| m.projects.birthday_age_label),
            birthday.turning_age.to_string(),
            true,
            &surface,
            theme,
        ));

    if let Some(ref phone) = birthday.phone {
        details_card = details_card.child(render_meta_row(
            t(loc, |m| m.auth.phone_number),
            phone.clone(),
            true,
            &surface,
            theme,
        ));
    }

    let related = find_related_events_for_birthday(state, birthday);
    let mut related_card = div()
        .w_full()
        .p(px(16.0))
        .rounded(theme.radius_lg())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(t(loc, |m| m.projects.birthday_related_events)),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(related.len().to_string()),
                ),
        );

    if related.is_empty() {
        related_card = related_card.child(
            Empty::new()
                .py(px(18.0))
                .theme(theme)
                .child(
                    EmptyHeader::new()
                        .child(EmptyMedia::new().icon(AppIcon::Calendar).theme(theme))
                        .child(EmptyDescription::new(t(loc, |m| {
                            m.projects.birthday_no_related_events
                        }))),
                )
                .child(
                    Button::new("birthday-related-empty-plan-btn")
                        .outline()
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(loc, |m| m.projects.birthday_plan_event))
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_modal(ActiveModal::AddProject, window, cx);
                            this.set_project_modal_kind(ProjectItemKind::Event, window, cx);
                            this.set_project_modal_date(&next_date_iso_empty, cx);
                        })),
                ),
        );
    } else {
        related_card = related_card.child(div().w_full().flex().flex_col().gap(px(8.0)).children(
            related.into_iter().map(|proj| {
                let pid = proj.id;
                let is_event = proj.item_kind == ProjectItemKind::Event;
                let is_linked = proj.is_linked_to_savings();
                let status_text = if is_linked {
                    t(loc, |m| m.projects.linked_funded_pct)
                        .replace("{pct}", &proj.funding_pct().to_string())
                } else {
                    t(loc, |m| m.projects.no_money_needed)
                };
                let subtitle = proj
                    .assigned_to
                    .and_then(|uid| state.actor_name(uid))
                    .map(|n| t(loc, |m| m.projects.assigned_to_prefix).replace("{name}", &n));

                div()
                    .id(format!("birthday-related-item-{pid}"))
                    .w_full()
                    .p(px(10.0))
                    .rounded(theme.radius_md())
                    .bg(theme.bg_canvas)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.primary.opacity(0.65)))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        if is_event {
                            this.open_event_detail(pid, cx);
                        } else {
                            this.open_project_detail(pid, cx);
                        }
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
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
                                    .truncate()
                                    .text_sm()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(proj.name.clone()),
                            )
                            .children(subtitle.map(|sub| {
                                div()
                                    .w_full()
                                    .truncate()
                                    .text_size(px(11.0))
                                    .text_color(theme.text_muted)
                                    .child(sub)
                            })),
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
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(if is_linked {
                                        theme.income_color
                                    } else {
                                        theme.text_muted
                                    })
                                    .child(status_text),
                            )
                            .child(app_icon(
                                AppIcon::ChevronRight,
                                IconSize::Xs,
                                IconTone::Muted,
                                theme,
                            )),
                    )
            }),
        ));
    }

    content.child(hero).child(details_card).child(related_card)
}
