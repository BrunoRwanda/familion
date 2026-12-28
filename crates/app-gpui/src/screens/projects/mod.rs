//! Unified Projects, Events & Birthdays, and Household To-Do List Planning Board (`Screen::Projects`).

pub mod hero_card;
pub mod item_cards;
pub mod metrics;
pub mod project_detail;

use chrono::Utc;
use gpui_kit::{
    ColorSpace, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px,
};
use umuryango_i18n::t;

use crate::RootView;
use crate::common::{Button, ButtonSize, ScrollArea, ScrollbarMode};
use crate::components::dashboard::surface::DashboardSurface;
use crate::components::icon::AppIcon;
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
        let surface = DashboardSurface::from_theme(theme);

        let filter_pills = [
            (
                ProjectsFilter::All,
                "proj-pill-all",
                t(locale, "projects.tab_all"),
            ),
            (
                ProjectsFilter::Savings,
                "proj-pill-savings",
                t(locale, "projects.tab_savings"),
            ),
            (
                ProjectsFilter::Events,
                "proj-pill-events",
                t(locale, "projects.tab_events"),
            ),
            (
                ProjectsFilter::Tasks,
                "proj-pill-tasks",
                t(locale, "projects.tab_tasks"),
            ),
        ];
        let mut pill_row = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .gap(px(8.0));
        for (filt, pill_id, label) in filter_pills {
            let selected = filter == filt;
            let bg = if selected {
                theme.accent_primary
            } else {
                surface.card_bg
            };
            let border = if selected {
                theme.accent_primary
            } else {
                surface.card_border
            };
            let text_col = if selected {
                gpui_kit::white()
            } else {
                theme.text_secondary
            };
            pill_row = pill_row.child(
                div()
                    .id(pill_id)
                    .px(px(14.0))
                    .py(px(6.0))
                    .rounded_full()
                    .bg(bg)
                    .border_1()
                    .border_color(border)
                    .cursor_pointer()
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.set_projects_filter(filt, cx);
                    }))
                    .text_xs()
                    .font_weight(if selected {
                        FontWeight::BOLD
                    } else {
                        FontWeight::MEDIUM
                    })
                    .text_color(text_col)
                    .child(label),
            );
        }

        let mut content = div()
            .w_full()
            .max_w(px(960.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(14.0));

        if Self::show_page_header(mobile) {
            content = content.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .truncate()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(t(locale, "projects.title")),
                    )
                    .child(
                        Button::new("projects-add-btn")
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::Add)
                            .label(t(locale, "projects.new_project"))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_modal(ActiveModal::AddProject, window, cx);
                            })),
                    ),
            );
        }

        content = content
            .child(ProjectsHeroCard::render(
                &snap.hero, locale, mobile, theme, cx,
            ))
            .child(pill_row);

        if matches!(filter, ProjectsFilter::All | ProjectsFilter::Savings) {
            content = content.child(ProjectsSections::render_savings_section(
                &snap.savings_cards,
                locale,
                theme,
                cx,
            ));
        }

        if filter == ProjectsFilter::All {
            if mobile {
                content = content
                    .child(ProjectsSections::render_events_section(
                        &snap.event_rows,
                        locale,
                        theme,
                        cx,
                    ))
                    .child(ProjectsSections::render_tasks_section(
                        &snap.task_rows,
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
                            locale,
                            theme,
                            cx,
                        ))
                        .child(ProjectsSections::render_tasks_section(
                            &snap.task_rows,
                            locale,
                            theme,
                            cx,
                        )),
                );
            }
        } else if filter == ProjectsFilter::Events {
            content = content.child(ProjectsSections::render_events_section(
                &snap.event_rows,
                locale,
                theme,
                cx,
            ));
        } else if filter == ProjectsFilter::Tasks {
            content = content.child(ProjectsSections::render_tasks_section(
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
