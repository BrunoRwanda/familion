//! Dedicated Event & Birthday Detail Page (`Screen::Projects` when
//! `state.selected_event_id` is `Some(event_id)`).

use chrono::{Datelike, NaiveDate, Utc};
use gpui_kit::{
    ColorSpace, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, svg,
};
use umuryango_core_domain::models::{Project, ProjectItemKind, ProjectStatus};
use umuryango_core_domain::next_birthday_occurrence;
use umuryango_i18n::{Locale, t};
use uuid::Uuid;

use crate::RootView;
use crate::common::{Button, ButtonSize, ButtonVariant, ScrollArea, ScrollbarMode};
use crate::components::dashboard::DashboardSurface;
use crate::components::icon::{AppIcon, IconSize};
use crate::hooks::use_mobile::is_mobile;
use crate::screens::dashboard::formatters::month_short_name;
use crate::state::AppState;
use crate::theme::SemanticTheme;

use super::event_detail_birthday::render_birthday_event_content;
use super::event_detail_custom::render_custom_event_content;
use super::metrics::{
    BIRTHDAY_EVENT_ID_SALT, collect_birthday_candidates, format_relative_countdown,
};

#[derive(Debug, Clone)]
pub struct BirthdayEventDetail {
    pub event_id: Uuid,
    pub member_user_id: Uuid,
    pub member_name: String,
    pub title: String,
    pub birth_date: NaiveDate,
    pub next_date: NaiveDate,
    pub turning_age: u32,
    pub is_today: bool,
    pub month_badge: String,
    pub day_badge: String,
    pub countdown_text: String,
    pub avatar_url: Option<String>,
    pub phone: Option<String>,
    pub can_view_member: bool,
}

#[inline]
pub fn birthday_event_id(user_id: Uuid) -> Uuid {
    Uuid::from_u128(user_id.as_u128() ^ BIRTHDAY_EVENT_ID_SALT)
}

/// Resolves the localized display title for an event detail page (custom event or birthday).
pub fn resolve_event_title(state: &AppState, event_id: Uuid) -> Option<String> {
    if let Some(project) = state
        .projects
        .iter()
        .find(|p| p.id == event_id && p.item_kind == ProjectItemKind::Event)
    {
        return Some(project.name.clone());
    }
    find_birthday_event(state, event_id, Utc::now().date_naive()).map(|b| b.title)
}

/// Looks up an auto-generated birthday event by its deterministic synthetic `event_id`.
pub fn find_birthday_event(
    state: &AppState,
    event_id: Uuid,
    today: NaiveDate,
) -> Option<BirthdayEventDetail> {
    let locale = state.locale;
    for (uid, name, dob) in collect_birthday_candidates(state) {
        if birthday_event_id(uid) != event_id {
            continue;
        }
        let occ = next_birthday_occurrence(dob, today)?;
        let is_today = occ.days_until == 0;
        let title = if name.is_empty() {
            t(locale, |m| m.projects.birthday_my_title)
        } else {
            t(locale, |m| m.projects.birthday_event_title).replace("{name}", &name)
        };
        let countdown_text = if is_today {
            t(locale, |m| m.projects.birthday_today_badge)
        } else {
            format_relative_countdown(locale, occ.next_date, today)
        };
        let member = state
            .family_members
            .iter()
            .find(|m| m.user_id == uid && m.is_active);
        let display_name = if name.is_empty() {
            state.user_name.trim().to_string()
        } else {
            name
        };
        let avatar_url = member
            .and_then(|m| m.avatar_url.clone())
            .or_else(|| state.resolve_actor_avatar(&display_name).map(str::to_owned));
        let phone = member
            .map(|m| m.phone.trim().to_string())
            .filter(|s| !s.is_empty());

        return Some(BirthdayEventDetail {
            event_id,
            member_user_id: uid,
            member_name: display_name,
            title,
            birth_date: dob,
            next_date: occ.next_date,
            turning_age: occ.turning_age,
            is_today,
            month_badge: month_short_name(locale, occ.next_date.month()).to_uppercase(),
            day_badge: format!("{:02}", occ.next_date.day()),
            countdown_text,
            avatar_url,
            phone,
            can_view_member: state.active_scope.is_family() && member.is_some(),
        });
    }
    None
}

/// Finds custom events or savings projects that relate to a birthday (same month/day or mentioning
/// the celebrant's name).
pub fn find_related_events_for_birthday<'a>(
    state: &'a AppState,
    birthday: &BirthdayEventDetail,
) -> Vec<&'a Project> {
    let name_lower = birthday.member_name.trim().to_lowercase();
    let name_tokens: Vec<&str> = name_lower
        .split_whitespace()
        .filter(|w| w.len() >= 3)
        .collect();

    let mut matches: Vec<&Project> = state
        .projects
        .iter()
        .filter(|p| {
            matches!(
                p.item_kind,
                ProjectItemKind::Event | ProjectItemKind::Savings
            )
        })
        .filter(|p| {
            let same_calendar_day = p.target_end_date.is_some_and(|d| {
                d.month() == birthday.next_date.month() && d.day() == birthday.next_date.day()
            });
            let hay = format!(
                "{} {}",
                p.name.to_lowercase(),
                p.description.as_deref().unwrap_or("").to_lowercase()
            );
            let mentions_name = (!name_lower.is_empty() && hay.contains(&name_lower))
                || (!name_tokens.is_empty() && name_tokens.iter().any(|tok| hay.contains(*tok)));
            same_calendar_day || mentions_name
        })
        .collect();

    matches.sort_by_key(|p| {
        (
            p.is_completed || p.status == ProjectStatus::Completed,
            p.target_end_date.unwrap_or(NaiveDate::MAX),
        )
    });
    matches
}

pub struct EventDetailView;

impl EventDetailView {
    pub fn render(
        id: &'static str,
        state: &AppState,
        event_id: Uuid,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let mobile = is_mobile(window);
        let pad = if mobile { 14.0 } else { 24.0 };
        let gap = if mobile { 12.0 } else { 16.0 };
        let loc = state.locale;
        let today = Utc::now().date_naive();

        let body = if let Some(event) = state
            .projects
            .iter()
            .find(|p| p.id == event_id && p.item_kind == ProjectItemKind::Event)
        {
            render_custom_event_content(event, state, today, mobile, gap, loc, theme, cx)
                .into_any_element()
        } else if let Some(birthday) = find_birthday_event(state, event_id, today) {
            render_birthday_event_content(&birthday, state, mobile, gap, loc, theme, cx)
                .into_any_element()
        } else {
            return render_not_found(id, state, pad, loc, theme, cx).into_any_element();
        };

        let pad_bottom = px(24.0) + state.safe_area.total_bottom_px();
        let pad_left = px(pad) + state.safe_area.left_px();
        let pad_right = px(pad) + state.safe_area.right_px();

        let top_glow = linear_gradient(
            180.0,
            linear_color_stop(
                theme
                    .primary
                    .opacity(if theme.mode.is_dark() { 0.24 } else { 0.10 }),
                0.0,
            ),
            linear_color_stop(theme.bg_canvas.opacity(0.0), 0.36),
        )
        .color_space(ColorSpace::Oklab);

        div()
            .id(id)
            .relative()
            .flex_1()
            .w_full()
            .h_full()
            .min_w_0()
            .min_h_0()
            .bg(theme.bg_canvas)
            .font_family(theme.font_family)
            .child(div().absolute().inset_0().bg(top_glow))
            .child(
                ScrollArea::new("event-detail-scroll-area")
                    .vertical()
                    .scrollbar_mode(ScrollbarMode::Always)
                    .theme(theme)
                    .w_full()
                    .h_full()
                    .min_w_0()
                    .min_h_0()
                    .rounded_none()
                    .viewport_style(move |s| {
                        *s = std::mem::take(s)
                            .rounded_none()
                            .pt(px(pad))
                            .pb(pad_bottom)
                            .pl(pad_left)
                            .pr(pad_right);
                    })
                    .child(body),
            )
            .into_any_element()
    }
}

pub(crate) fn render_desktop_back_title(
    id: &'static str,
    title: String,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    div()
        .id(id)
        .cursor_pointer()
        .on_click(cx.listener(|this, _, _, cx| {
            this.close_event_detail(cx);
        }))
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .child(
            div()
                .size(px(32.0))
                .rounded_full()
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(AppIcon::ArrowLeft.asset_path())
                        .size(px(IconSize::Sm.px()))
                        .text_color(theme.text_primary),
                ),
        )
        .child(
            div()
                .text_lg()
                .font_weight(FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(title),
        )
}

pub(crate) fn render_calendar_badge(
    month: &str,
    day: &str,
    highlight: bool,
    theme: &SemanticTheme,
) -> impl IntoElement {
    div()
        .w(px(52.0))
        .h(px(52.0))
        .flex_shrink_0()
        .rounded(theme.radius_md())
        .bg(if highlight {
            theme.primary_hover
        } else {
            theme.primary
        })
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .child(
            div()
                .text_size(px(10.0))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui_kit::white())
                .child(month.to_string()),
        )
        .child(
            div()
                .text_size(px(18.0))
                .font_weight(FontWeight::BOLD)
                .text_color(gpui_kit::white())
                .child(day.to_string()),
        )
}

pub(crate) fn render_meta_row(
    label: String,
    value: String,
    top_divider: bool,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let mut row = div()
        .w_full()
        .pt(px(if top_divider { 10.0 } else { 2.0 }))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(div().text_xs().text_color(theme.text_muted).child(label))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_primary)
                .child(value),
        );

    if top_divider {
        row = row.border_t_1().border_color(surface.divider);
    }
    row
}

fn render_not_found(
    id: &'static str,
    state: &AppState,
    pad: f32,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    div()
        .id(id)
        .flex_1()
        .h_full()
        .p(px(pad))
        .bg(theme.bg_canvas)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(12.0))
        .child(
            div()
                .text_sm()
                .text_color(theme.text_muted)
                .child(t(loc, |m| m.common.no_results)),
        )
        .child(
            Button::new("event-not-found-back")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .icon_start(AppIcon::ArrowLeft)
                .label(t(loc, |m| m.projects.tab_events))
                .theme(theme)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_event_detail(cx);
                })),
        )
        .pb(px(24.0) + state.safe_area.total_bottom_px())
}

#[cfg(test)]
mod tests {
    use chrono::TimeZone;
    use rust_decimal::Decimal;
    use umuryango_core_domain::models::{FamilyMemberView, FamilyRole};
    use umuryango_core_domain::scope::LedgerScope;

    use super::*;

    #[test]
    fn resolves_custom_and_birthday_event_titles_and_related_events() {
        let family_id = Uuid::new_v4();
        let mama_uid = Uuid::new_v4();
        let now = Utc.with_ymd_and_hms(2026, 12, 30, 9, 0, 0).unwrap();
        let today = now.date_naive();

        let mut state = AppState {
            user_id: Uuid::new_v4(),
            active_scope: LedgerScope::Family { family_id },
            locale: Locale::En,
            ..Default::default()
        };

        state.family_members.push(FamilyMemberView {
            id: Uuid::new_v4(),
            family_id,
            user_id: mama_uid,
            full_name: "Mama Diane".to_string(),
            avatar_url: None,
            birth_date: NaiveDate::from_ymd_opt(1983, 12, 30),
            phone: "+250788123456".to_string(),
            display_name: None,
            role: FamilyRole::Custodian,
            relationship_role: Some("mother".to_string()),
            is_active: true,
            joined_at: now,
        });

        let dinner_id = Uuid::new_v4();
        state.projects.push(Project {
            id: dinner_id,
            scope: LedgerScope::Family { family_id },
            name: "Mama Diane Birthday Dinner".to_string(),
            description: Some("Family dinner at Kigali".to_string()),
            item_kind: ProjectItemKind::Event,
            connect_to_savings: true,
            linked_wallet_id: None,
            assigned_to: None,
            is_completed: false,
            target_amount: Decimal::from(200_000),
            allocated_amount: Decimal::from(144_000),
            status: ProjectStatus::InProgress,
            start_date: None,
            target_end_date: NaiveDate::from_ymd_opt(2026, 12, 30),
            target_time: None,
            created_by: mama_uid,
            created_at: now,
            updated_at: now,
        });

        assert_eq!(
            resolve_event_title(&state, dinner_id).as_deref(),
            Some("Mama Diane Birthday Dinner")
        );

        let bday_id = birthday_event_id(mama_uid);
        let bday = find_birthday_event(&state, bday_id, today).expect("birthday should resolve");
        assert_eq!(bday.title, "Mama Diane's Birthday");
        assert_eq!(bday.turning_age, 43);
        assert!(bday.is_today);
        assert!(bday.can_view_member);

        let related = find_related_events_for_birthday(&state, &bday);
        assert_eq!(related.len(), 1);
        assert_eq!(related[0].id, dinner_id);
        assert!(resolve_event_title(&state, Uuid::new_v4()).is_none());
    }
}
