//! Dedicated responsive Notifications Page (`Screen::Notifications`).

use chrono::Utc;
use gpui_kit::prelude::*;
use gpui_kit::{
    Context, ElementId, FontWeight, IntoElement, ParentElement, Styled, Window, div, px,
};
use umuryango_i18n::{t, t_args};

use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{
    Badge, Button, ButtonSize, ButtonVariant, Empty, EmptyDescription, EmptyHeader, EmptyMedia,
    PresetRadius, ScrollArea, ScrollbarMode,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::components::notification_row::NotificationRow;
use crate::hooks::use_mobile::is_mobile;
use crate::screens::transactions::recurring_metrics::format_frequency_label;
use crate::state::{AppState, Screen, SettingsSubpage};
use crate::theme::SemanticTheme;

pub struct NotificationsScreen;

impl NotificationsScreen {
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let mobile = is_mobile(window);
        let loc = state.locale;
        let horizontal_pad = if mobile { 12.0 } else { 24.0 };
        let top_pad = if mobile { 14.0 } else { 24.0 };

        let today = Utc::now().date_naive();
        let mut due_rules: Vec<_> = state
            .recurring_rules
            .iter()
            .filter(|r| r.is_active && r.next_due_date <= today)
            .collect();
        due_rules.sort_by_key(|r| r.next_due_date);

        let filtered: Vec<_> = state
            .notifications
            .iter()
            .filter(|n| !state.notifications_unread_only || !n.is_read)
            .collect();

        let filter_row = render_filter_pills(state, theme, cx);

        let mut body = div()
            .w_full()
            .max_w(px(760.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(16.0));

        if !mobile {
            body = body.child(render_desktop_header(state, theme, cx));
        }

        body = body.child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .flex_wrap()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .child(filter_row)
                .children(mobile.then(|| {
                    Button::new("notif-mobile-mark-all-read")
                        .outline()
                        .size(ButtonSize::Xs)
                        .icon_start(AppIcon::Check)
                        .label(t(loc, |m| m.notifications.mark_all_read))
                        .disabled(state.unread_notifications_count == 0)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mark_all_notifications_read(cx);
                        }))
                })),
        );

        if !due_rules.is_empty() {
            body = body.child(render_due_recurring_approvals(
                &due_rules, today, state, theme, cx,
            ));
        }

        if filtered.is_empty() && due_rules.is_empty() {
            body = body.child(
                Empty::new()
                    .bordered(true)
                    .p(px(32.0))
                    .bg(theme.bg_surface)
                    .theme(theme)
                    .child(
                        EmptyHeader::new()
                            .child(EmptyMedia::from_icon(AppIcon::Bell).theme(theme))
                            .child(
                                EmptyDescription::new(t(loc, |m| m.notifications.empty))
                                    .theme(theme),
                            ),
                    ),
            );
        } else if !filtered.is_empty() {
            body = body.child(div().w_full().flex().flex_col().gap(px(10.0)).children(
                filtered.into_iter().map(|item| {
                    NotificationRow::render(
                        format!("notif-page-row-{}", item.id),
                        item,
                        state,
                        false,
                        theme,
                        cx,
                    )
                }),
            ));
        }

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
                    .pt(px(top_pad))
                    .pb(px(24.0) + state.safe_area.total_bottom_px())
                    .pl(px(horizontal_pad) + state.safe_area.left_px())
                    .pr(px(horizontal_pad) + state.safe_area.right_px());
            })
            .child(body)
    }
}

fn render_desktop_header(
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0))
        .child(
            div()
                .flex()
                .flex_col()
                .gap(px(4.0))
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(10.0))
                        .child(
                            div()
                                .text_2xl()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(t(loc, |m| m.notifications.title)),
                        )
                        .children({
                            let total_unread = state.total_unread_notifications_count();
                            (total_unread > 0).then(|| {
                                Badge::new(total_unread.to_string())
                                    .px(px(7.0))
                                    .py(px(2.0))
                                    .bg(theme.primary)
                                    .text_color(gpui_kit::white())
                                    .theme(theme)
                            })
                        }),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.text_muted)
                        .child(t(loc, |m| m.notifications.subtitle)),
                ),
        )
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(8.0))
                .child(
                    Button::new("notif-desktop-mark-all-read")
                        .outline()
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::Check)
                        .label(t(loc, |m| m.notifications.mark_all_read))
                        .disabled(state.unread_notifications_count == 0)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.mark_all_notifications_read(cx);
                        })),
                )
                .child(
                    Button::new("notif-desktop-settings-btn")
                        .outline()
                        .size(ButtonSize::IconSm)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_screen(Screen::Settings, cx);
                            this.open_settings_subpage(SettingsSubpage::Notifications, cx);
                        }))
                        .child(app_icon(
                            AppIcon::Settings,
                            IconSize::Sm,
                            IconTone::Default,
                            theme,
                        )),
                ),
        )
}

fn render_filter_pills(
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let unread_only = state.notifications_unread_only;
    let unread_label = if state.unread_notifications_count > 0 {
        format!(
            "{} ({})",
            t(loc, |m| m.notifications.filter_unread),
            state.unread_notifications_count
        )
    } else {
        t(loc, |m| m.notifications.filter_unread)
    };

    div()
        .p(px(3.0))
        .rounded(PresetRadius::MD)
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border_subtle)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .child(
            Button::new("notif-filter-all")
                .size(ButtonSize::Xs)
                .variant(if !unread_only {
                    ButtonVariant::Default
                } else {
                    ButtonVariant::Ghost
                })
                .label(t(loc, |m| m.money_page.filter_all))
                .theme(theme)
                .on_click(cx.listener(|this, _, _, cx| {
                    if this.state.notifications_unread_only {
                        this.state.notifications_unread_only = false;
                        cx.notify();
                    }
                })),
        )
        .child(
            Button::new("notif-filter-unread")
                .size(ButtonSize::Xs)
                .variant(if unread_only {
                    ButtonVariant::Default
                } else {
                    ButtonVariant::Ghost
                })
                .label(unread_label)
                .theme(theme)
                .on_click(cx.listener(|this, _, _, cx| {
                    if !this.state.notifications_unread_only {
                        this.state.notifications_unread_only = true;
                        cx.notify();
                    }
                })),
        )
}

fn render_due_recurring_approvals(
    due_rules: &[&umuryango_core_domain::models::RecurringRule],
    today: chrono::NaiveDate,
    state: &AppState,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let mut section = div()
        .w_full()
        .p(px(14.0))
        .rounded(PresetRadius::LG)
        .bg(theme.bg_surface)
        .border_1()
        .border_color(theme.border_subtle)
        .flex()
        .flex_col()
        .gap(px(10.0))
        .child(
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(8.0))
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.text_primary)
                                .child(t(loc, |m| m.money_page.recurring_approval_title)),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(t(loc, |m| m.money_page.recurring_approval_subtitle)),
                        ),
                )
                .child(
                    Badge::new(due_rules.len().to_string())
                        .px(px(7.0))
                        .py(px(2.0))
                        .bg(theme.primary)
                        .text_color(gpui_kit::white())
                        .theme(theme),
                ),
        );

    for rule in due_rules {
        let rule_id = rule.id;
        let amount_str = format_display_money(
            rule.amount,
            &state.display_currency,
            state.currency_rate_from_rwf,
        );
        let freq_label = format_frequency_label(loc, rule.frequency);
        let days_overdue = (today - rule.next_due_date).num_days();
        let due_label = if days_overdue <= 0 {
            t(loc, |m| m.money_page.recurring_due_today)
        } else {
            t_args(
                loc,
                |m| m.money_page.recurring_overdue_days,
                &[("days", &days_overdue.to_string())],
            )
        };
        let linked_project_name = rule.linked_project_id.and_then(|pid| {
            state
                .projects
                .iter()
                .find(|p| p.id == pid)
                .map(|p| p.name.clone())
        });
        let linked_loan_name = rule.linked_loan_id.and_then(|lid| {
            state
                .loans
                .iter()
                .find(|l| l.id == lid)
                .map(|l| l.counterparty_name.clone())
        });

        let (question_text, yes_label, skip_label) = if let Some(ref pname) = linked_project_name {
            (
                t_args(
                    loc,
                    |m| m.money_page.recurring_ask_savings,
                    &[("amount", &amount_str), ("name", pname)],
                ),
                t(loc, |m| m.money_page.recurring_yes_saved),
                t(loc, |m| m.money_page.recurring_skip_btn),
            )
        } else if let Some(ref lname) = linked_loan_name {
            (
                t_args(
                    loc,
                    |m| m.money_page.recurring_ask_loan,
                    &[("amount", &amount_str), ("name", lname)],
                ),
                t(loc, |m| m.money_page.recurring_yes_paid),
                t(loc, |m| m.money_page.recurring_skip_not_paid),
            )
        } else if rule.tx_type == umuryango_core_domain::models::TransactionType::Income {
            (
                t_args(
                    loc,
                    |m| m.money_page.recurring_ask_income,
                    &[("amount", &amount_str)],
                ),
                t(loc, |m| m.money_page.recurring_yes_received),
                t(loc, |m| m.money_page.recurring_skip_not_received),
            )
        } else {
            (
                t_args(
                    loc,
                    |m| m.money_page.recurring_ask_expense,
                    &[("amount", &amount_str)],
                ),
                t(loc, |m| m.money_page.recurring_yes_paid),
                t(loc, |m| m.money_page.recurring_skip_not_paid),
            )
        };

        let meta_text = format!("{question_text} · {freq_label} · {due_label}");

        section = section.child(
            div()
                .id(("notif-due-recurring", rule_id.as_u128() as usize))
                .w_full()
                .p(px(12.0))
                .rounded(PresetRadius::MD)
                .bg(theme.bg_canvas)
                .border_1()
                .border_color(theme.border_subtle)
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
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::SEMIBOLD)
                                .text_color(theme.text_primary)
                                .truncate()
                                .child(rule.title.clone()),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .truncate()
                                .child(meta_text),
                        ),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .items_center()
                        .gap(px(6.0))
                        .child(
                            Button::new(("notif-skip-rec", rule_id.as_u128() as usize))
                                .outline()
                                .size(ButtonSize::Xs)
                                .label(skip_label)
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.skip_recurring_due_occurrence(rule_id, cx);
                                })),
                        )
                        .child(
                            Button::new(("notif-approve-rec", rule_id.as_u128() as usize))
                                .variant(ButtonVariant::Default)
                                .size(ButtonSize::Xs)
                                .icon_start(AppIcon::Check)
                                .label(yes_label)
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.open_pay_recurring_modal(rule_id, window, cx);
                                })),
                        ),
                ),
        );
    }

    section
}
