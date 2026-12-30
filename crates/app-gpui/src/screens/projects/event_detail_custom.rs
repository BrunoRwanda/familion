//! Custom / scheduled event detail sections (hero, metadata, funding progress, and activity).

use chrono::{Datelike, NaiveDate};
use gpui_kit::{
    ColorSpace, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, linear_color_stop, linear_gradient, px,
};
use rust_decimal::Decimal;
use umuryango_core_domain::models::{Project, ProjectStatus};
use umuryango_i18n::{Locale, t};

use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{
    Avatar, AvatarSize, Badge, Button, ButtonSize, Empty, EmptyDescription, EmptyHeader,
    EmptyMedia, PresetRadius, ProgressIndicator, ProgressTrack,
};
use crate::components::dashboard::DashboardSurface;
use crate::components::icon::AppIcon;
use crate::screens::dashboard::formatters::{format_short_month_day, month_short_name};
use crate::state::{ActiveModal, AppState};
use crate::theme::SemanticTheme;

use super::event_detail::{render_calendar_badge, render_desktop_back_title, render_meta_row};
use super::metrics::format_relative_countdown;

#[allow(clippy::too_many_arguments)]
pub(crate) fn render_custom_event_content(
    event: &Project,
    state: &AppState,
    today: NaiveDate,
    mobile: bool,
    gap: f32,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let event_id = event.id;
    let is_linked = event.is_linked_to_savings();
    let is_completed = event.is_completed || event.status == ProjectStatus::Completed;
    let remaining = event.remaining_amount();
    let title_for_alloc = event.name.clone();
    let title_for_delete = event.name.clone();
    let wallet_name = event
        .linked_wallet_id
        .map(|wid| state.wallet_name(wid))
        .filter(|w| w != "\u{2014}");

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
                    "event-detail-back-btn",
                    event.name.clone(),
                    theme,
                    cx,
                ))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(8.0))
                        .children(
                            (is_linked && !is_completed && remaining > Decimal::ZERO).then(|| {
                                Button::new("event-detail-allocate-btn")
                                    .size(ButtonSize::Sm)
                                    .icon_start(AppIcon::Add)
                                    .label(t(loc, |m| m.projects.allocate_short_btn))
                                    .theme(theme)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_modal(
                                            ActiveModal::AllocateProject {
                                                project_id: event_id,
                                                title: title_for_alloc.clone(),
                                                remaining,
                                                wallet_name: wallet_name.clone(),
                                            },
                                            window,
                                            cx,
                                        );
                                    }))
                            }),
                        )
                        .child(
                            Button::new("event-detail-toggle-complete-btn")
                                .outline()
                                .size(ButtonSize::Sm)
                                .label(if is_completed {
                                    t(loc, |m| m.projects.event_reopen)
                                } else {
                                    t(loc, |m| m.projects.event_mark_complete)
                                })
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.toggle_project_task_completion(event_id, cx);
                                })),
                        )
                        .child(
                            Button::new("event-detail-edit-btn")
                                .outline()
                                .size(ButtonSize::Sm)
                                .label(t(loc, |m| m.money_page.action_update))
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_modal(
                                        ActiveModal::EditProject {
                                            project_id: event_id,
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new("event-detail-delete-btn")
                                .destructive()
                                .size(ButtonSize::Sm)
                                .label(t(loc, |m| m.money_page.action_remove))
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_modal(
                                        ActiveModal::ConfirmDeleteProject {
                                            project_id: event_id,
                                            title: title_for_delete.clone(),
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        ),
                ),
        );
    }

    content = content
        .child(render_custom_event_hero(
            event, state, today, mobile, loc, theme, cx,
        ))
        .child(render_custom_event_details_card(
            event, state, today, loc, theme,
        ));

    if is_linked {
        content = content
            .child(render_event_funding_card(event, state, mobile, loc, theme))
            .child(render_event_activity_card(
                event, state, mobile, loc, theme, cx,
            ));
    }

    content
}

fn render_custom_event_hero(
    event: &Project,
    state: &AppState,
    today: NaiveDate,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let event_id = event.id;
    let is_linked = event.is_linked_to_savings();
    let is_completed = event.is_completed || event.status == ProjectStatus::Completed;
    let remaining = event.remaining_amount();
    let title_for_alloc = event.name.clone();
    let title_for_delete = event.name.clone();
    let wallet_for_alloc = event
        .linked_wallet_id
        .map(|wid| state.wallet_name(wid))
        .filter(|w| w != "\u{2014}");

    let (month_badge, day_badge, countdown_label) = match event.target_end_date {
        Some(d) => (
            month_short_name(loc, d.month()).to_uppercase(),
            format!("{:02}", d.day()),
            format_relative_countdown(loc, d, today),
        ),
        None => (
            t(loc, |m| m.projects.upcoming_caps)
                .chars()
                .take(3)
                .collect::<String>(),
            "--".to_string(),
            t(loc, |m| m.projects.ongoing_label),
        ),
    };

    let status_label = if is_completed {
        t(loc, |m| m.projects.status_completed)
    } else if is_linked {
        t(loc, |m| m.projects.linked_funded_pct).replace("{pct}", &event.funding_pct().to_string())
    } else {
        t(loc, |m| m.projects.no_money_needed)
    };

    let desc_opt = event
        .description
        .as_deref()
        .map(str::trim)
        .filter(|d| !d.is_empty());

    let hero_bg = linear_gradient(
        135.0,
        linear_color_stop(theme.primary.opacity(0.18), 0.0),
        linear_color_stop(surface.card_bg, 0.72),
    )
    .color_space(ColorSpace::Oklab);

    div()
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
                .gap(px(14.0))
                .child(render_calendar_badge(
                    &month_badge,
                    &day_badge,
                    false,
                    theme,
                ))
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
                                .child(event.name.clone()),
                        )
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .flex_wrap()
                                .items_center()
                                .gap(px(6.0))
                                .child(Badge::new(countdown_label).secondary().theme(theme))
                                .child(
                                    div()
                                        .px(px(8.0))
                                        .py(px(2.0))
                                        .rounded_full()
                                        .bg(if is_linked || is_completed {
                                            surface.emerald.opacity(0.16)
                                        } else {
                                            theme.bg_elevated
                                        })
                                        .text_xs()
                                        .font_weight(FontWeight::SEMIBOLD)
                                        .text_color(if is_linked || is_completed {
                                            surface.emerald
                                        } else {
                                            theme.text_muted
                                        })
                                        .child(status_label),
                                ),
                        ),
                ),
        )
        .children(desc_opt.map(|d| {
            div()
                .w_full()
                .p(px(12.0))
                .rounded(theme.radius_md())
                .bg(theme.bg_canvas.opacity(0.7))
                .border_1()
                .border_color(theme.border_subtle)
                .text_xs()
                .text_color(theme.text_secondary)
                .child(d.to_string())
        }))
        .children(mobile.then(|| {
            div()
                .w_full()
                .flex()
                .flex_col()
                .gap(px(8.0))
                .children(
                    (is_linked && !is_completed && remaining > Decimal::ZERO).then(|| {
                        Button::new("event-detail-mobile-allocate-btn")
                            .w_full()
                            .icon_start(AppIcon::Add)
                            .label(t(loc, |m| m.projects.allocate_short_btn))
                            .theme(theme)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_modal(
                                    ActiveModal::AllocateProject {
                                        project_id: event_id,
                                        title: title_for_alloc.clone(),
                                        remaining,
                                        wallet_name: wallet_for_alloc.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            }))
                    }),
                )
                .child(
                    Button::new("event-detail-mobile-toggle-btn")
                        .outline()
                        .size(ButtonSize::Sm)
                        .w_full()
                        .label(if is_completed {
                            t(loc, |m| m.projects.event_reopen)
                        } else {
                            t(loc, |m| m.projects.event_mark_complete)
                        })
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.toggle_project_task_completion(event_id, cx);
                        })),
                )
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(px(8.0))
                        .child(
                            Button::new("event-detail-mobile-edit-btn")
                                .outline()
                                .size(ButtonSize::Sm)
                                .label(t(loc, |m| m.money_page.action_update))
                                .w_full()
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_modal(
                                        ActiveModal::EditProject {
                                            project_id: event_id,
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        )
                        .child(
                            Button::new("event-detail-mobile-delete-btn")
                                .destructive()
                                .size(ButtonSize::Sm)
                                .label(t(loc, |m| m.money_page.action_remove))
                                .w_full()
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_modal(
                                        ActiveModal::ConfirmDeleteProject {
                                            project_id: event_id,
                                            title: title_for_delete.clone(),
                                        },
                                        window,
                                        cx,
                                    );
                                })),
                        ),
                )
        }))
}

fn render_custom_event_details_card(
    event: &Project,
    state: &AppState,
    today: NaiveDate,
    loc: Locale,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let date_value = match event.target_end_date {
        Some(d) => format!(
            "{}, {} · {}",
            format_short_month_day(loc, d),
            d.year(),
            format_relative_countdown(loc, d, today)
        ),
        None => t(loc, |m| m.projects.ongoing_label),
    };
    let organizer_value = event
        .assigned_to
        .and_then(|uid| state.actor_name(uid))
        .unwrap_or_else(|| t(loc, |m| m.projects.unassigned_member));
    let creator_value = state
        .actor_name(event.created_by)
        .unwrap_or_else(|| t(loc, |m| m.projects.unassigned_member));
    let status_value = if event.is_completed || event.status == ProjectStatus::Completed {
        t(loc, |m| m.projects.status_completed)
    } else if event.status == ProjectStatus::InProgress {
        t(loc, |m| m.projects.status_in_progress)
    } else {
        t(loc, |m| m.projects.status_active)
    };
    let wallet_name = event
        .linked_wallet_id
        .map(|wid| state.wallet_name(wid))
        .filter(|w| w != "\u{2014}");
    let budget_value = if event.is_linked_to_savings() {
        let pct_label = t(loc, |m| m.projects.linked_funded_pct)
            .replace("{pct}", &event.funding_pct().to_string());
        match wallet_name {
            Some(w) => format!("{pct_label} · {w}"),
            None => pct_label,
        }
    } else {
        t(loc, |m| m.projects.no_money_needed)
    };

    div()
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
                .child(t(loc, |m| m.projects.event_details_title)),
        )
        .child(render_meta_row(
            t(loc, |m| m.projects.event_date_label),
            date_value,
            false,
            &surface,
            theme,
        ))
        .child(render_meta_row(
            t(loc, |m| m.projects.organizer_label),
            organizer_value,
            true,
            &surface,
            theme,
        ))
        .child(render_meta_row(
            t(loc, |m| m.projects.event_budget_label),
            budget_value,
            true,
            &surface,
            theme,
        ))
        .child(render_meta_row(
            t(loc, |m| m.projects.event_status_label),
            status_value,
            true,
            &surface,
            theme,
        ))
        .child(render_meta_row(
            t(loc, |m| m.projects.event_created_by_label),
            creator_value,
            true,
            &surface,
            theme,
        ))
}

fn render_event_funding_card(
    event: &Project,
    state: &AppState,
    mobile: bool,
    loc: Locale,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let pct = event.funding_pct().clamp(0, 100);
    let code = &state.display_currency;
    let rate = state.currency_rate_from_rwf;
    let remaining = event.remaining_amount();

    let kpi_card = |label: String, val: String, accent: gpui_kit::Hsla| {
        div()
            .min_w_0()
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
    };

    let cols = if mobile { 2 } else { 3 };

    div()
        .w_full()
        .p(px(16.0))
        .rounded(theme.radius_lg())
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
                        .child(t(loc, |m| m.projects.event_funding_title)),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(surface.emerald)
                        .child(format!("{pct}%")),
                ),
        )
        .child(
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
        )
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(cols)
                .gap(px(10.0))
                .child(kpi_card(
                    t(loc, |m| m.projects.target_amount),
                    format_display_money(event.target_amount, code, rate),
                    theme.text_primary,
                ))
                .child(kpi_card(
                    t(loc, |m| m.projects.saved_caps),
                    format_display_money(event.allocated_amount, code, rate),
                    surface.emerald,
                ))
                .child(kpi_card(
                    t(loc, |m| m.projects.remaining_caps),
                    format_display_money(remaining, code, rate),
                    if remaining <= Decimal::ZERO {
                        surface.emerald
                    } else {
                        surface.coral
                    },
                )),
        )
}

fn render_event_activity_card(
    event: &Project,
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
    let name_lower = event.name.trim().to_lowercase();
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
    let event_id = event.id;
    let title = event.name.clone();
    let remaining = event.remaining_amount();
    let wallet_name = event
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
                        .child(t(loc, |m| m.dashboard.recent_transactions_title)),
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
                        .child(EmptyMedia::new().icon(AppIcon::Calendar).theme(theme))
                        .child(EmptyDescription::new(t(loc, |m| {
                            m.transactions.no_transactions
                        }))),
                )
                .children((remaining > Decimal::ZERO).then(|| {
                    Button::new("event-detail-empty-alloc-btn")
                        .outline()
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Add)
                        .label(t(loc, |m| m.projects.allocate_short_btn))
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, window, cx| {
                            this.open_modal(
                                ActiveModal::AllocateProject {
                                    project_id: event_id,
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
                    .unwrap_or_else(|| t(loc, |m| m.wallets.unassigned_custodian));
                let avatar_url = state.resolve_actor_avatar(&actor_name);
                let time_meta = tx.tx_date.format("%b %d · %H:%M").to_string();

                let mut row = div()
                    .id(format!("event-activity-row-{event_id}-{idx}"))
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
                    .child(div().flex_shrink_0().child(Avatar::from_profile(
                        &actor_name,
                        avatar_url,
                        AvatarSize::Sm,
                        theme,
                    )))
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
