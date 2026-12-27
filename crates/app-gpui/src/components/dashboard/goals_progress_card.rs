use gpui_kit::{
    Context, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use rust_decimal::Decimal;
use umuryango_i18n::{Locale, t};
use uuid::Uuid;

use super::surface::{DashboardSurface, render_capsule_bar, render_icon_well};
use crate::RootView;
use crate::common::{Button, ButtonSize, ButtonVariant};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::{ActiveModal, MoneyTab, Screen};
use crate::theme::SemanticTheme;

/// Navigation or modal action target when clicking `Allocate` on a goal row.
#[derive(Debug, Clone)]
pub enum GoalTarget {
    FuturePlan {
        plan_id: Uuid,
        title: String,
    },
    Project {
        project_id: Uuid,
        title: String,
        remaining: Decimal,
        wallet_name: Option<String>,
    },
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalsHeaderAction {
    None,
    AddPlan,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum GoalsFooterAction {
    None,
    ProjectsScreen,
    SwitchToSavingsTab,
}

/// Pre-formatted goal/project item rendered by [`GoalsProgressCard`].
#[derive(Debug, Clone)]
pub struct GoalProgressItem {
    pub id: Uuid,
    pub title: String,
    pub subtitle: String,
    pub pct: i32,
    pub show_pct_label: bool,
    pub target: GoalTarget,
}

/// Active family projects & future savings goals card (`Future Plans & Saving`).
pub struct GoalsProgressCard;

impl GoalsProgressCard {
    pub fn render(
        id: &'static str,
        items: &[GoalProgressItem],
        locale: Locale,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        Self::render_with_actions(
            id,
            items,
            GoalsHeaderAction::None,
            GoalsFooterAction::ProjectsScreen,
            None,
            locale,
            is_mobile,
            theme,
            cx,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_with_actions(
        id: &'static str,
        items: &[GoalProgressItem],
        header_action: GoalsHeaderAction,
        footer_action: GoalsFooterAction,
        empty_override: Option<String>,
        locale: Locale,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let pad = if is_mobile { 16.0 } else { 20.0 };
        let bar_colors = [
            surface.emerald,
            surface.emerald,
            surface.emerald,
        ];

        let mut right = div()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0));
        let mut has_right = false;

        if matches!(header_action, GoalsHeaderAction::AddPlan) {
            has_right = true;
            right = right.child(
                Button::new(format!("{id}-header-add"))
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Xs)
                    .icon_start(AppIcon::Add)
                    .label(t(locale, "money_page.add_short_btn"))
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_modal(ActiveModal::AddPlan, window, cx);
                    })),
            );
        }

        if !matches!(footer_action, GoalsFooterAction::None) {
            has_right = true;
            right = right.child(
                div()
                    .id(format!("{id}-view-all"))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .cursor_pointer()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_muted)
                    .hover(|s| s.text_color(theme.text_primary))
                    .on_click(cx.listener(move |this, _, _, cx| match footer_action {
                        GoalsFooterAction::ProjectsScreen => {
                            this.select_screen(Screen::Projects, cx);
                        }
                        GoalsFooterAction::SwitchToSavingsTab => {
                            this.set_money_tab(MoneyTab::Savings, cx);
                        }
                        GoalsFooterAction::None => {}
                    }))
                    .child(t(locale, "dashboard.view_all"))
                    .child(app_icon(
                        AppIcon::ArrowRight,
                        IconSize::Xs,
                        IconTone::Muted,
                        theme,
                    )),
            );
        }

        let mut header = div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .truncate()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(t(locale, "dashboard.future_plans_saving_title")),
            );

        if has_right {
            header = header.child(right);
        }

        let mut root = div()
            .id(id)
            .w_full()
            .h_full()
            .p(px(pad))
            .rounded(theme.radius_2xl())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(14.0))
            .child(header);

        if items.is_empty() {
            let use_add_plan = matches!(header_action, GoalsHeaderAction::AddPlan)
                || matches!(footer_action, GoalsFooterAction::SwitchToSavingsTab);
            let empty_msg = empty_override.unwrap_or_else(|| t(locale, "dashboard.no_goals_yet"));
            let btn_label = if use_add_plan {
                t(locale, "future_plans.new_plan")
            } else {
                t(locale, "projects.new_project")
            };
            root = root.child(
                div()
                    .w_full()
                    .flex_1()
                    .py(px(18.0))
                    .px(px(12.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .justify_center()
                    .gap(px(10.0))
                    .child(render_icon_well(
                        AppIcon::FuturePlans,
                        IconSize::Sm,
                        surface.tonal_bg,
                        theme.text_muted,
                        34.0,
                        10.0,
                    ))
                    .child(
                        div()
                            .text_xs()
                            .text_center()
                            .text_color(theme.text_muted)
                            .child(empty_msg),
                    )
                    .child(
                        Button::new(format!("{id}-add-goal"))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .icon_start(AppIcon::Add)
                            .label(btn_label)
                            .theme(theme)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                if use_add_plan {
                                    this.open_modal(ActiveModal::AddPlan, window, cx);
                                } else {
                                    this.select_screen(Screen::Projects, cx);
                                }
                            })),
                    ),
            );
        } else {
            let total = items.len();
            root = root.child(div().w_full().flex().flex_col().children(
                items.iter().enumerate().map(|(idx, item)| {
                    let color = bar_colors[idx % bar_colors.len()];
                    render_goal_row(
                        id,
                        idx,
                        idx + 1 < total,
                        item,
                        color,
                        locale,
                        &surface,
                        theme,
                        cx,
                    )
                }),
            ));
        }

        root
    }
}

#[allow(clippy::too_many_arguments)]
fn render_goal_row(
    card_id: &'static str,
    idx: usize,
    has_bottom_divider: bool,
    item: &GoalProgressItem,
    bar_color: Hsla,
    locale: Locale,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let target = item.target.clone();
    let alloc_label = t(locale, "dashboard.allocate_btn");
    let pct_clamped = item.pct.clamp(0, 100);
    let ratio = (pct_clamped as f32) / 100.0;

    let mut row = div()
        .w_full()
        .py(px(10.0))
        .flex()
        .flex_col()
        .gap(px(8.0));

    if has_bottom_divider {
        row = row.border_b_1().border_color(surface.divider);
    }

    row
        // Title + subtitle on left, Royal Purple Allocate pill button on right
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
                                .child(item.title.clone()),
                        )
                        .child(
                            div()
                                .w_full()
                                .truncate()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(item.subtitle.clone()),
                        ),
                )
                .child(if pct_clamped >= 100 {
                    div()
                        .flex_shrink_0()
                        .px(px(10.0))
                        .py(px(4.0))
                        .rounded(theme.radius_md())
                        .bg(surface.emerald_tint)
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(surface.emerald)
                        .child(t(locale, "dashboard.goal_funded"))
                        .into_any_element()
                } else {
                    div()
                        .id(format!("{card_id}-goal-alloc-{idx}-{}", item.id))
                        .flex_shrink_0()
                        .px(px(12.0))
                        .py(px(5.0))
                        .rounded(theme.radius_md())
                        .bg(surface.tonal_bg)
                        .border_1()
                        .border_color(surface.card_border)
                        .cursor_pointer()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_primary)
                        .hover(|s| s.bg(surface.tonal_hover_bg))
                        .on_click(cx.listener(move |this, _, window, cx| match &target {
                            GoalTarget::FuturePlan { plan_id, title } => {
                                this.open_modal(
                                    ActiveModal::AllocatePlan {
                                        plan_id: *plan_id,
                                        title: title.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            }
                            GoalTarget::Project {
                                project_id,
                                title,
                                remaining,
                                wallet_name,
                            } => {
                                this.open_modal(
                                    ActiveModal::AllocateProject {
                                        project_id: *project_id,
                                        title: title.clone(),
                                        remaining: *remaining,
                                        wallet_name: wallet_name.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            }
                        }))
                        .child(alloc_label)
                        .into_any_element()
                }),
        )
        // Chunky capsule progress bar + percentage label
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(div().flex_1().min_w_0().child(render_capsule_bar(
                    ratio,
                    7.0,
                    surface.track_bg,
                    bar_color,
                )))
                .children(if item.show_pct_label {
                    Some(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(bar_color)
                            .child(format!("{pct_clamped}%")),
                    )
                } else {
                    None
                }),
        )
}
