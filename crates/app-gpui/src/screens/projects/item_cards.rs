//! Section cards for Savings Projects, Upcoming Events & Birthdays, and Household To-Do Tasks.

use gpui_kit::{
    ColorSpace, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px,
};
use umuryango_i18n::{Locale, t, t_args};

use crate::RootView;
use crate::common::{
    Badge, Button, ButtonSize, ButtonVariant, Checkbox, PresetRadius, ProgressIndicator,
    ProgressTrack,
};
use crate::components::dashboard::surface::DashboardSurface;
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::{ActiveModal, ProjectsFilter};
use crate::theme::SemanticTheme;

use super::metrics::{EventRowItem, SavingsCardItem, TaskRowItem};

pub struct ProjectsSections;

impl ProjectsSections {
    pub fn render_savings_section(
        items: &[SavingsCardItem],
        max_items: Option<usize>,
        view_all_filter: Option<ProjectsFilter>,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let visible: Vec<&SavingsCardItem> = match max_items {
            Some(n) => items.iter().take(n).collect(),
            None => items.iter().collect(),
        };

        let mut card = div()
            .w_full()
            .p(px(14.0))
            .rounded(theme.radius_lg())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .gap(px(6.0));

        if let Some(target) = view_all_filter {
            card = card.child(render_section_header(
                "projects-hub-savings-header",
                t(locale, |m| m.projects.tab_savings),
                items.len(),
                Some(target),
                locale,
                theme,
                cx,
            ));
        }

        card.child(if visible.is_empty() {
            render_section_empty(
                "projects-empty-savings",
                &t(locale, |m| m.projects.empty_savings),
                locale,
                theme,
                cx,
            )
            .into_any_element()
        } else {
            div()
                .w_full()
                .flex()
                .flex_col()
                .children(visible.iter().enumerate().map(|(idx, item)| {
                    render_savings_card(idx, idx > 0, item, locale, &surface, theme, cx)
                }))
                .into_any_element()
        })
    }

    pub fn render_events_section(
        items: &[EventRowItem],
        max_items: Option<usize>,
        view_all_filter: Option<ProjectsFilter>,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let visible: Vec<&EventRowItem> = match max_items {
            Some(n) => items.iter().take(n).collect(),
            None => items.iter().collect(),
        };

        div()
            .w_full()
            .p(px(14.0))
            .rounded(theme.radius_lg())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(render_section_header(
                "projects-hub-events-header",
                t(locale, |m| m.projects.section_events),
                items.len(),
                view_all_filter,
                locale,
                theme,
                cx,
            ))
            .child(if visible.is_empty() {
                render_section_empty(
                    "projects-empty-events",
                    &t(locale, |m| m.projects.empty_events),
                    locale,
                    theme,
                    cx,
                )
                .into_any_element()
            } else {
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(
                        visible
                            .into_iter()
                            .map(|item| render_event_row(item, theme, cx)),
                    )
                    .into_any_element()
            })
    }

    pub fn render_tasks_section(
        items: &[TaskRowItem],
        max_items: Option<usize>,
        view_all_filter: Option<ProjectsFilter>,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let visible: Vec<&TaskRowItem> = match max_items {
            Some(n) => items.iter().take(n).collect(),
            None => items.iter().collect(),
        };

        div()
            .w_full()
            .p(px(14.0))
            .rounded(theme.radius_lg())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(render_section_header(
                "projects-hub-tasks-header",
                t(locale, |m| m.projects.section_tasks),
                items.len(),
                view_all_filter,
                locale,
                theme,
                cx,
            ))
            .child(if visible.is_empty() {
                render_section_empty(
                    "projects-empty-tasks",
                    &t(locale, |m| m.projects.empty_tasks),
                    locale,
                    theme,
                    cx,
                )
                .into_any_element()
            } else {
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .children(
                        visible
                            .into_iter()
                            .map(|item| render_task_row(item, theme, cx)),
                    )
                    .into_any_element()
            })
    }

    pub fn render_tasks_page(
        items: &[TaskRowItem],
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let total = items.len();
        let completed_items: Vec<&TaskRowItem> = items.iter().filter(|t| t.is_completed).collect();
        let pending_items: Vec<&TaskRowItem> = items.iter().filter(|t| !t.is_completed).collect();
        let done = completed_items.len();
        let pending = pending_items.len();
        let pct: f32 = if total == 0 {
            0.0
        } else {
            ((done as f32 / total as f32) * 100.0).clamp(0.0, 100.0)
        };

        let ratio_text = t_args(
            locale,
            |m| m.report.tasks_completed_ratio,
            &[("done", &done.to_string()), ("total", &total.to_string())],
        );

        let hero_bg = linear_gradient(
            135.0,
            linear_color_stop(theme.primary.opacity(0.20), 0.0),
            linear_color_stop(surface.card_bg, 0.72),
        )
        .color_space(ColorSpace::Oklab);

        let hero = div()
            .w_full()
            .p(px(18.0))
            .rounded(theme.radius_lg())
            .bg(hero_bg)
            .border_1()
            .border_color(theme.primary.opacity(0.35))
            .flex()
            .flex_col()
            .gap(px(14.0))
            .child(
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
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_muted)
                                    .child(t(locale, |m| m.projects.tasks_progress_title)),
                            )
                            .child(
                                div()
                                    .px(px(8.0))
                                    .py(px(2.0))
                                    .rounded_full()
                                    .bg(surface.emerald.opacity(0.16))
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(surface.emerald)
                                    .child(format!("{pct:.0}%")),
                            ),
                    )
                    .child(
                        Button::new("tasks-hero-add-btn")
                            .variant(ButtonVariant::Default)
                            .size(ButtonSize::Xs)
                            .icon_start(AppIcon::Add)
                            .label(t(locale, |m| m.projects.new_task_btn))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_modal(ActiveModal::AddProject, window, cx);
                            })),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
                    .child(
                        div()
                            .text_2xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(format!("{done} / {total}")),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(ratio_text),
                    ),
            )
            .child(
                ProgressTrack::new()
                    .h(px(7.0))
                    .rounded_full()
                    .theme(theme)
                    .child(
                        ProgressIndicator::new(pct)
                            .bg(surface.emerald)
                            .rounded_full()
                            .theme(theme),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap(px(10.0))
                    .child(
                        div()
                            .p(px(12.0))
                            .rounded(theme.radius_md())
                            .bg(theme.bg_canvas)
                            .border_1()
                            .border_color(theme.border_subtle)
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(theme.text_muted)
                                    .child(t(locale, |m| m.projects.tasks_pending_label)),
                            )
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.accent_secondary)
                                    .child(pending.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .p(px(12.0))
                            .rounded(theme.radius_md())
                            .bg(theme.bg_canvas)
                            .border_1()
                            .border_color(theme.border_subtle)
                            .flex()
                            .flex_col()
                            .gap(px(4.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .text_color(theme.text_muted)
                                    .child(t(locale, |m| m.projects.status_completed)),
                            )
                            .child(
                                div()
                                    .text_lg()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(surface.emerald)
                                    .child(done.to_string()),
                            ),
                    ),
            );

        let mut page = div().w_full().flex().flex_col().gap(px(14.0)).child(hero);

        if items.is_empty() {
            page = page.child(
                div()
                    .w_full()
                    .p(px(16.0))
                    .rounded(theme.radius_lg())
                    .bg(surface.card_bg)
                    .border_1()
                    .border_color(surface.card_border)
                    .child(render_section_empty(
                        "projects-empty-tasks-page",
                        &t(locale, |m| m.projects.empty_tasks),
                        locale,
                        theme,
                        cx,
                    )),
            );
            return page;
        }

        if !pending_items.is_empty() {
            page = page.child(
                div()
                    .w_full()
                    .p(px(14.0))
                    .rounded(theme.radius_lg())
                    .bg(surface.card_bg)
                    .border_1()
                    .border_color(surface.card_border)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(render_section_header(
                        "projects-tasks-todo-header",
                        t(locale, |m| m.projects.tasks_todo_title),
                        pending,
                        None,
                        locale,
                        theme,
                        cx,
                    ))
                    .child(
                        div().w_full().flex().flex_col().gap(px(8.0)).children(
                            pending_items
                                .into_iter()
                                .map(|item| render_task_row(item, theme, cx)),
                        ),
                    ),
            );
        }

        if !completed_items.is_empty() {
            page = page.child(
                div()
                    .w_full()
                    .p(px(14.0))
                    .rounded(theme.radius_lg())
                    .bg(surface.card_bg)
                    .border_1()
                    .border_color(surface.card_border)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(render_section_header(
                        "projects-tasks-done-header",
                        t(locale, |m| m.projects.status_completed),
                        done,
                        None,
                        locale,
                        theme,
                        cx,
                    ))
                    .child(
                        div().w_full().flex().flex_col().gap(px(8.0)).children(
                            completed_items
                                .into_iter()
                                .map(|item| render_task_row(item, theme, cx)),
                        ),
                    ),
            );
        }

        page
    }
}

fn render_section_header(
    id: &'static str,
    title: String,
    count: usize,
    view_all_filter: Option<ProjectsFilter>,
    locale: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let right_el = if let Some(target) = view_all_filter {
        div()
            .id(format!("{id}-view-all"))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                this.set_projects_filter(target, cx);
            }))
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .text_xs()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.accent_primary)
            .child(t(locale, |m| m.dashboard.view_all))
            .child(app_icon(
                AppIcon::ChevronRight,
                IconSize::Xs,
                IconTone::AccentPrimary,
                theme,
            ))
            .into_any_element()
    } else {
        div()
            .text_xs()
            .text_color(theme.text_muted)
            .child(count.to_string())
            .into_any_element()
    };

    div()
        .id(id)
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(title),
                )
                .children(view_all_filter.is_some().then(|| {
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(count.to_string())
                })),
        )
        .child(right_el)
}

fn render_savings_card(
    idx: usize,
    has_top_divider: bool,
    item: &SavingsCardItem,
    locale: Locale,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let project_id = item.id;
    let title_for_modal = item.title.clone();
    let remaining = item.remaining;
    let wallet_name = item.wallet_name.clone();
    let hover_bg = surface.tile_hover_bg;

    let mut row = div()
        .id(format!("savings-project-card-{idx}-{project_id}"))
        .w_full()
        .py(px(10.0))
        .rounded(theme.radius_md())
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg));
    if has_top_divider {
        row = row.border_t_1().border_color(surface.divider);
    }
    row.on_click(cx.listener(move |this, _, _, cx| {
        this.open_project_detail(project_id, cx);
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
            .gap(px(10.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(item.title.clone()),
            )
            .child(if item.is_completed {
                Badge::new(t(locale, |m| m.projects.status_completed))
                    .secondary()
                    .theme(theme)
                    .into_any_element()
            } else {
                div()
                    .id(format!("savings-allocate-btn-{project_id}"))
                    .flex_shrink_0()
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded_full()
                    .bg(surface.tonal_bg)
                    .border_1()
                    .border_color(surface.card_border)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.accent_primary))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        cx.stop_propagation();
                        this.open_modal(
                            ActiveModal::AllocateProject {
                                project_id,
                                title: title_for_modal.clone(),
                                remaining,
                                wallet_name: wallet_name.clone(),
                            },
                            window,
                            cx,
                        );
                    }))
                    .child(app_icon(
                        AppIcon::Add,
                        IconSize::Xs,
                        IconTone::AccentPrimary,
                        theme,
                    ))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.accent_primary)
                            .child(t(locale, |m| m.projects.allocate_short_btn)),
                    )
                    .into_any_element()
            }),
    )
    .child(
        div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(format!("{} · {}", item.progress_text, item.subtitle)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(item.bar_color)
                    .child(format!("{}%", item.pct.clamp(0, 100))),
            ),
    )
    .child(
        ProgressTrack::new()
            .h(px(4.0))
            .rounded(PresetRadius::FULL)
            .bg(theme.bg_elevated)
            .theme(theme)
            .child(
                ProgressIndicator::new(item.pct.clamp(0, 100) as f32)
                    .color(item.bar_color)
                    .rounded(PresetRadius::FULL)
                    .theme(theme),
            ),
    )
}

fn render_event_row(
    item: &EventRowItem,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let project_id = item.id;
    let is_linked = item.is_linked;
    let is_birthday = item.is_birthday;
    let is_birthday_today = item.is_birthday_today;
    let title_for_modal = item.title.clone();
    let remaining = item.remaining;
    let wallet_name = item.wallet_name.clone();

    let mut row = div()
        .id(format!("event-project-row-{project_id}"))
        .w_full()
        .p(px(10.0))
        .rounded(theme.radius_md())
        .bg(theme.bg_canvas)
        .border_1()
        .border_color(if is_birthday_today {
            theme.primary.opacity(0.65)
        } else {
            theme.border_subtle
        })
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        // Red rounded MMM / DD calendar badge
        .child(
            div()
                .w(px(38.0))
                .h(px(38.0))
                .flex_shrink_0()
                .rounded(theme.radius_md())
                .bg(if is_birthday_today {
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
                        .text_size(px(8.5))
                        .font_weight(FontWeight::BOLD)
                        .text_color(gpui_kit::white())
                        .child(item.month_badge.clone()),
                )
                .child(
                    div()
                        .text_size(px(13.0))
                        .font_weight(FontWeight::BOLD)
                        .text_color(gpui_kit::white())
                        .child(item.day_badge.clone()),
                ),
        )
        // Event Title + optional organizer/birthday details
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
                        .child(item.title.clone()),
                )
                .children(item.organizer_subtitle.as_ref().map(|sub| {
                    div()
                        .w_full()
                        .truncate()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .child(sub.clone())
                })),
        )
        // Right Status: Linked X% Funded (green), Birthday countdown/Today, or No Money Needed
        .child(
            div()
                .flex_shrink_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(5.0))
                .children(is_birthday.then(|| {
                    app_icon(
                        AppIcon::Calendar,
                        IconSize::Xs,
                        if is_birthday_today {
                            IconTone::AccentPrimary
                        } else {
                            IconTone::Muted
                        },
                        theme,
                    )
                }))
                .child(
                    div()
                        .text_xs()
                        .font_weight(if is_birthday_today {
                            FontWeight::BOLD
                        } else if is_linked {
                            FontWeight::SEMIBOLD
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if is_linked {
                            theme.income_color
                        } else if is_birthday_today {
                            theme.primary
                        } else {
                            theme.text_muted
                        })
                        .child(item.status_text.clone()),
                ),
        );

    if is_linked {
        row = row
            .cursor_pointer()
            .hover(|s| s.border_color(theme.primary.opacity(0.65)))
            .on_click(cx.listener(move |this, _, window, cx| {
                this.open_modal(
                    ActiveModal::AllocateProject {
                        project_id,
                        title: title_for_modal.clone(),
                        remaining,
                        wallet_name: wallet_name.clone(),
                    },
                    window,
                    cx,
                );
            }));
    }

    row
}

fn render_task_row(
    item: &TaskRowItem,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let project_id = item.id;
    let is_completed = item.is_completed;
    let view_row = cx.entity().clone();
    let view_cb = cx.entity().clone();

    div()
        .id(format!("task-project-row-{project_id}"))
        .w_full()
        .px(px(10.0))
        .py(px(11.0))
        .rounded(theme.radius_md())
        .bg(theme.bg_canvas)
        .border_1()
        .border_color(theme.border_subtle)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0))
        .cursor_pointer()
        .hover(|s| s.border_color(theme.primary.opacity(0.65)))
        .on_click(move |_, _, cx| {
            view_row.update(cx, |this, cx| {
                this.toggle_project_task_completion(project_id, cx);
            });
        })
        .child(
            Checkbox::new(format!("task-checkbox-{project_id}"))
                .checked(is_completed)
                .checked_color(theme.income_color)
                .box_radius(theme.radius_sm())
                .theme(theme)
                .on_change(move |_, _, cx| {
                    view_cb.update(cx, |this, cx| {
                        this.toggle_project_task_completion(project_id, cx);
                    });
                }),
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
                        .truncate()
                        .text_sm()
                        .font_weight(if is_completed {
                            FontWeight::NORMAL
                        } else {
                            FontWeight::MEDIUM
                        })
                        .text_color(if is_completed {
                            theme.text_muted
                        } else {
                            theme.text_primary
                        })
                        .child(item.title.clone()),
                )
                .children(item.assignee_subtitle.as_ref().map(|sub| {
                    div()
                        .w_full()
                        .truncate()
                        .text_size(px(11.0))
                        .text_color(theme.text_muted)
                        .child(sub.clone())
                })),
        )
        .child(
            div()
                .flex_shrink_0()
                .px(px(8.0))
                .py(px(4.0))
                .rounded_full()
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle)
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(app_icon(
                    AppIcon::Calendar,
                    IconSize::Xs,
                    if is_completed {
                        IconTone::Muted
                    } else {
                        IconTone::AccentPrimary
                    },
                    theme,
                ))
                .child(
                    div()
                        .text_size(px(11.0))
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(if is_completed {
                            theme.text_muted
                        } else {
                            theme.text_secondary
                        })
                        .child(item.due_label.clone()),
                ),
        )
}

fn render_section_empty(
    id: &'static str,
    message: &str,
    locale: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    div()
        .w_full()
        .py(px(18.0))
        .px(px(14.0))
        .rounded(theme.radius_lg())
        .bg(theme.bg_canvas)
        .border_1()
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(10.0))
        .child(
            div()
                .text_center()
                .text_xs()
                .text_color(theme.text_muted)
                .child(message.to_string()),
        )
        .child(
            Button::new(id)
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .icon_start(AppIcon::Add)
                .label(t(locale, |m| m.projects.new_project))
                .theme(theme)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_modal(ActiveModal::AddProject, window, cx);
                })),
        )
}
