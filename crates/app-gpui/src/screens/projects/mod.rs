//! Unified Projects, Events & Birthdays, and Household To-Do List Planning Board (`Screen::Projects`).

pub mod event_detail;
pub mod event_detail_birthday;
pub mod event_detail_custom;
pub mod hero_card;
pub mod item_cards;
pub mod metrics;
pub mod project_detail;

use chrono::Utc;
use gpui_kit::{
    ColorSpace, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, svg,
};
use umuryango_i18n::t;

use crate::RootView;
use crate::common::{Button, ButtonSize, ScrollArea, ScrollbarMode};
use crate::components::icon::{AppIcon, IconSize};
use crate::hooks::use_mobile::is_mobile;
use crate::state::{ActiveModal, AppState, ProjectsFilter};
use crate::theme::SemanticTheme;

use self::hero_card::ProjectsHeroCard;
use self::item_cards::ProjectsSections;
use self::metrics::ProjectsBoardSnapshot;

pub struct ProjectsScreen;

impl ProjectsScreen {
    pub const fn show_page_header(mobile: bool) -> bool {
        !mobile
    }

    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        if let Some(event_id) = state.selected_event_id {
            return event_detail::EventDetailView::render(
                "screen-event-detail",
                state,
                event_id,
                theme,
                window,
                cx,
            )
            .into_any_element();
        }
        if let Some(project_id) = state.selected_project_id {
            return project_detail::ProjectDetailView::render(
                "screen-project-detail",
                state,
                project_id,
                theme,
                window,
                cx,
            )
            .into_any_element();
        }
        let mobile = is_mobile(window);
        let locale = state.locale;
        let now = Utc::now();
        let snap = ProjectsBoardSnapshot::compute(state, now, theme);

        let h_pad = if mobile { 14.0 } else { 24.0 };
        let top_pad = if mobile { 14.0 } else { 24.0 };
        let filter = state.projects_filter;
        let is_subpage = filter != ProjectsFilter::All;
        let page_title = match filter {
            ProjectsFilter::All => t(locale, |m| m.projects.title),
            ProjectsFilter::Savings => t(locale, |m| m.projects.tab_savings),
            ProjectsFilter::Events => t(locale, |m| m.projects.tab_events),
            ProjectsFilter::Tasks => t(locale, |m| m.projects.tab_tasks),
        };

        let mut content = div()
            .w_full()
            .max_w(px(960.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(14.0));

        if Self::show_page_header(mobile) {
            let left_title = if is_subpage {
                div()
                    .id("projects-subpage-back-btn")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.set_projects_filter(ProjectsFilter::All, cx);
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
                            .child(page_title),
                    )
                    .into_any_element()
            } else {
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_xl()
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(page_title)
                    .into_any_element()
            };

            content = content.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(left_title)
                    .child(
                        Button::new("projects-add-btn")
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::Add)
                            .label(match filter {
                                ProjectsFilter::Tasks => t(locale, |m| m.projects.new_task_btn),
                                ProjectsFilter::Events => t(locale, |m| m.projects.new_event_btn),
                                _ => t(locale, |m| m.projects.new_project),
                            })
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_modal(ActiveModal::AddProject, window, cx);
                            })),
                    ),
            );
        }

        if filter == ProjectsFilter::All {
            content = content
                .child(ProjectsHeroCard::render(
                    &snap.hero, locale, mobile, theme, cx,
                ))
                .child(ProjectsSections::render_savings_section(
                    &snap.savings_cards,
                    Some(3),
                    Some(ProjectsFilter::Savings),
                    locale,
                    theme,
                    cx,
                ));

            if mobile {
                content = content
                    .child(ProjectsSections::render_events_section(
                        &snap.event_rows,
                        Some(3),
                        Some(ProjectsFilter::Events),
                        locale,
                        theme,
                        cx,
                    ))
                    .child(ProjectsSections::render_tasks_section(
                        &snap.task_rows,
                        Some(3),
                        Some(ProjectsFilter::Tasks),
                        locale,
                        theme,
                        cx,
                    ));
            } else {
                content = content.child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(px(14.0))
                        .child(ProjectsSections::render_events_section(
                            &snap.event_rows,
                            Some(3),
                            Some(ProjectsFilter::Events),
                            locale,
                            theme,
                            cx,
                        ))
                        .child(ProjectsSections::render_tasks_section(
                            &snap.task_rows,
                            Some(3),
                            Some(ProjectsFilter::Tasks),
                            locale,
                            theme,
                            cx,
                        )),
                );
            }
        } else if filter == ProjectsFilter::Savings {
            content = content
                .child(ProjectsHeroCard::render(
                    &snap.hero, locale, mobile, theme, cx,
                ))
                .child(ProjectsSections::render_savings_section(
                    &snap.savings_cards,
                    None,
                    None,
                    locale,
                    theme,
                    cx,
                ));
        } else if filter == ProjectsFilter::Events {
            content = content.child(ProjectsSections::render_events_section(
                &snap.event_rows,
                None,
                None,
                locale,
                theme,
                cx,
            ));
        } else if filter == ProjectsFilter::Tasks {
            content = content.child(ProjectsSections::render_tasks_page(
                &snap.task_rows,
                locale,
                theme,
                cx,
            ));
        }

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
                ScrollArea::new("projects-scroll-area")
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
                            .pt(px(top_pad))
                            .pb(px(28.0) + state.safe_area.total_bottom_px())
                            .pl(px(h_pad) + state.safe_area.left_px())
                            .pr(px(h_pad) + state.safe_area.right_px());
                    })
                    .child(content),
            )
            .into_any_element()
    }
}

#[cfg(test)]
mod tests {
    use super::ProjectsScreen;

    #[test]
    fn projects_page_header_renders_only_on_non_mobile() {
        assert!(ProjectsScreen::show_page_header(false));
        assert!(!ProjectsScreen::show_page_header(true));
    }
}
