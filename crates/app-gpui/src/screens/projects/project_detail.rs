//! Dedicated Savings / Project Detail Page (`Screen::Projects` when
//! `state.selected_project_id` is `Some(project_id)`).

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement, Styled, Window, div, px,
};
use rust_decimal::Decimal;
use umuryango_core_domain::models::{Project, ProjectStatus};
use umuryango_i18n::{Locale, t};
use uuid::Uuid;

use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{
    Avatar, AvatarSize, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, Empty,
    EmptyDescription, EmptyHeader, EmptyMedia, PresetRadius, ProgressIndicator, ProgressTrack,
    ScrollArea, ScrollbarMode,
};
use crate::components::dashboard::DashboardSurface;
use crate::components::icon::AppIcon;
use crate::hooks::use_mobile::is_mobile;
use crate::screens::dashboard::formatters::format_short_month_day;
use crate::state::{ActiveModal, AppState};
use crate::theme::SemanticTheme;

pub struct ProjectDetailView;

impl ProjectDetailView {
    pub fn render(
        id: &'static str,
        state: &AppState,
        project_id: Uuid,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let mobile = is_mobile(window);
        let pad = if mobile { 14.0 } else { 24.0 };
        let gap = if mobile { 12.0 } else { 16.0 };
        let loc = state.locale;

        let Some(project) = state.projects.iter().find(|p| p.id == project_id) else {
            return render_not_found(id, state, pad, loc, theme, cx).into_any_element();
        };

        let mut content = div()
            .w_full()
            .max_w(px(960.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(gap));

        content = content.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .child(
                    Button::new("project-detail-back-btn")
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::ArrowLeft)
                        .label(t(loc, "nav.projects"))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_project_detail(cx);
                        })),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::MEDIUM)
                        .text_color(theme.text_muted)
                        .child(t(loc, "projects.tab_savings")),
                ),
        );

        content = content
            .child(render_hero_card(project, state, mobile, loc, theme, cx))
            .child(render_kpi_grid(project, state, mobile, loc, theme))
            .child(render_activity_card(project, state, mobile, loc, theme, cx));

        let pad_bottom = px(24.0) + state.safe_area.total_bottom_px();
        let pad_left = px(pad) + state.safe_area.left_px();
        let pad_right = px(pad) + state.safe_area.right_px();

        ScrollArea::new(id)
            .vertical()
            .scrollbar_mode(ScrollbarMode::Always)
            .theme(theme)
            .flex_1()
            .w_full()
            .h_full()
            .min_w_0()
            .min_h_0()
            .rounded_none()
            .bg(theme.bg_canvas)
            .font_family(theme.font_family)
            .viewport_style(move |s| {
                *s = std::mem::take(s)
                    .rounded_none()
                    .pt(px(pad))
                    .pb(pad_bottom)
                    .pl(pad_left)
                    .pr(pad_right);
            })
            .child(content)
            .into_any_element()
    }
}

fn render_hero_card(
    project: &Project,
    state: &AppState,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let pad = if mobile { 16.0 } else { 20.0 };
    let pct = project.funding_pct().clamp(0, 100);
    let is_completed = project.is_completed || project.status == ProjectStatus::Completed;
    let remaining = project.remaining_amount();
    let project_id = project.id;
    let title = project.name.clone();
    let wallet_name = project
        .linked_wallet_id
        .map(|wid| state.wallet_name(wid))
        .filter(|w| w != "\u{2014}");

    div()
        .w_full()
        .p(px(pad))
        .rounded(theme.radius_2xl())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(
                    div()
                        .min_w_0()
                        .flex_1()
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_lg()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(project.name.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.0))
                                .child(
                                    Badge::new(if is_completed {
                                        t(loc, "projects.status_completed")
                                    } else {
                                        t(loc, "projects.tab_savings")
                                    })
                                    .variant(BadgeVariant::Outline)
                                    .bg(if is_completed {
                                        surface.emerald_tint
                                    } else {
                                        theme.accent_primary.opacity(0.12)
                                    })
                                    .text_color(if is_completed {
                                        surface.emerald
                                    } else {
                                        theme.accent_primary
                                    })
                                    .theme(theme),
                                )
                                .children(
                                    wallet_name
                                        .clone()
                                        .map(|w| Badge::new(w).secondary().theme(theme)),
                                ),
                        ),
                )
                .children((!is_completed && remaining > Decimal::ZERO).then(|| {
                    Button::new("project-detail-allocate-btn")
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::Add)
                        .label(t(loc, "projects.allocate_short_btn"))
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_modal(
                                ActiveModal::AllocateProject {
                                    project_id,
                                    title: title.clone(),
                                    remaining,
                                    wallet_name: wallet_name.clone(),
                                },
                                window,
                                cx,
                            );
                        }))
                })),
        )
        .children(
            project
                .description
                .as_deref()
                .filter(|d| !d.trim().is_empty())
                .map(|d| {
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(d.to_string())
                }),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(10.0))
                .child(
                    div().flex_1().min_w_0().child(
                        ProgressTrack::new()
                            .h(px(6.0))
                            .rounded(PresetRadius::FULL)
                            .bg(theme.bg_elevated)
                            .theme(theme)
                            .child(
                                ProgressIndicator::new(pct as f32)
                                    .color(surface.emerald)
                                    .rounded(PresetRadius::FULL)
                                    .theme(theme),
                            ),
                    ),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(format!("{pct}%")),
                ),
        )
}

fn render_kpi_grid(
    project: &Project,
    state: &AppState,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let code = &state.display_currency;
    let rate = state.currency_rate_from_rwf;
    let remaining = project.remaining_amount();

    let target_date_text = project
        .target_end_date
        .map(|d| format_short_month_day(loc, d))
        .unwrap_or_else(|| "—".to_string());
    let updated_sub = format!(
        "{}: {}",
        t(loc, "money_page.loan_created_at"),
        project.created_at.format("%b %d, %Y · %H:%M")
    );

    let kpi_card = |label: String, val: String, sub: Option<String>, accent: gpui_kit::Hsla| {
        div()
            .min_w_0()
            .p(px(14.0))
            .rounded(theme.radius_lg())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .gap(px(4.0))
            .child(
                div()
                    .text_xs()
                    .font_weight(FontWeight::MEDIUM)
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(accent)
                    .child(val),
            )
            .children(sub.map(|s| {
                div()
                    .text_size(px(11.0))
                    .text_color(theme.text_muted)
                    .child(s)
            }))
    };

    div()
        .w_full()
        .grid()
        .grid_cols(if mobile { 2 } else { 4 })
        .gap(px(12.0))
        .child(kpi_card(
            t(loc, "projects.target_amount"),
            format_display_money(project.target_amount, code, rate),
            None,
            theme.text_primary,
        ))
        .child(kpi_card(
            t(loc, "projects.saved_short"),
            format_display_money(project.allocated_amount, code, rate),
            None,
            surface.emerald,
        ))
        .child(kpi_card(
            t(loc, "projects.remaining_short"),
            format_display_money(remaining, code, rate),
            None,
            if remaining > Decimal::ZERO {
                surface.coral
            } else {
                surface.emerald
            },
        ))
        .child(kpi_card(
            t(loc, "projects.target_date"),
            target_date_text,
            Some(updated_sub),
            theme.text_primary,
        ))
}

fn render_activity_card(
    project: &Project,
    state: &AppState,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let pad = if mobile { 16.0 } else { 20.0 };
    let code = &state.display_currency;
    let rate = state.currency_rate_from_rwf;
    let name_lower = project.name.trim().to_lowercase();
    let tokens: Vec<&str> = name_lower
        .split_whitespace()
        .filter(|w| w.len() >= 4)
        .collect();

    let mut matching_txs: Vec<_> = state
        .transactions
        .iter()
        .filter(|tx| {
            let desc = tx.description.as_deref().unwrap_or("").to_lowercase();
            let cat = tx.category.to_lowercase();
            (!name_lower.is_empty() && (desc.contains(&name_lower) || cat.contains(&name_lower)))
                || (!tokens.is_empty()
                    && tokens.iter().filter(|tok| desc.contains(**tok)).count()
                        >= 2.min(tokens.len()))
        })
        .collect();
    matching_txs.sort_by_key(|tx| std::cmp::Reverse(tx.tx_date));

    let count = matching_txs.len();
    let project_id = project.id;
    let title = project.name.clone();
    let remaining = project.remaining_amount();
    let wallet_name = project
        .linked_wallet_id
        .map(|wid| state.wallet_name(wid))
        .filter(|w| w != "\u{2014}");

    let mut card = div()
        .w_full()
        .p(px(pad))
        .rounded(theme.radius_2xl())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_col()
        .gap(px(12.0))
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
                        .child(t(loc, "dashboard.recent_transactions_title")),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(count.to_string()),
                ),
        );

    if matching_txs.is_empty() {
        card = card.child(
            Empty::new()
                .py(px(20.0))
                .theme(theme)
                .child(
                    EmptyHeader::new()
                        .child(EmptyMedia::new().icon(AppIcon::FuturePlans).theme(theme))
                        .child(EmptyDescription::new(t(loc, "dashboard.no_transactions_yet"))),
                )
                .children((remaining > Decimal::ZERO).then(|| {
                    Button::new("project-detail-empty-alloc-btn")
                        .outline()
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(loc, "projects.allocate_short_btn"))
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_modal(
                                ActiveModal::AllocateProject {
                                    project_id,
                                    title: title.clone(),
                                    remaining,
                                    wallet_name: wallet_name.clone(),
                                },
                                window,
                                cx,
                            );
                        }))
                })),
        );
    } else {
        let total = matching_txs.len();
        let hover_bg = surface.tonal_hover_bg;
        card = card.child(div().w_full().flex().flex_col().children(
            matching_txs.into_iter().enumerate().map(|(idx, tx)| {
                let tx_id = tx.id;
                let actor_name = state
                    .actor_name(tx.authorized_by)
                    .unwrap_or_else(|| t(loc, "wallets.unassigned_custodian"));
                let avatar_url = state.resolve_actor_avatar(&actor_name);
                let time_meta = tx.tx_date.format("%b %d · %H:%M").to_string();

                let mut row = div()
                    .id(format!("project-activity-row-{project_id}-{idx}"))
                    .w_full()
                    .px(px(8.0))
                    .py(px(10.0))
                    .rounded(theme.radius_md())
                    .cursor_pointer()
                    .hover(move |s| s.bg(hover_bg))
                    .on_click(cx.listener(move |this, _, window, cx| {
                        this.open_modal(
                            ActiveModal::ViewTransaction {
                                transaction_id: tx_id,
                            },
                            window,
                            cx,
                        );
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .flex_shrink_0()
                            .child(Avatar::from_profile(
                                &actor_name,
                                avatar_url,
                                AvatarSize::Sm,
                                theme,
                            )),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .w_full()
                                    .truncate()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(actor_name),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .truncate()
                                    .text_size(px(11.0))
                                    .text_color(theme.text_muted)
                                    .child(time_meta),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(surface.emerald)
                            .child(format_display_money(tx.amount, code, rate)),
                    );

                if idx + 1 < total {
                    row = row.border_b_1().border_color(surface.divider);
                }
                row
            }),
        ));
    }

    card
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
                .child(t(loc, "common.no_results")),
        )
        .child(
            Button::new("project-not-found-back")
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Sm)
                .icon_start(AppIcon::ArrowLeft)
                .label(t(loc, "nav.projects"))
                .theme(theme)
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_project_detail(cx);
                })),
        )
        .pb(px(24.0) + state.safe_area.total_bottom_px())
}
