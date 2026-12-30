//! Shared notification item card displaying actor `Avatar`, overlaid event `AppIcon`,
//! timestamp, unread indicator, and direct navigation to the target screen.

use chrono::Utc;
use gpui_kit::{
    Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_core_domain::BirthdayReminderStage;
use umuryango_core_domain::models::ProjectItemKind;
use umuryango_core_domain::realtime::RealtimeEvent;
use uuid::Uuid;

use crate::RootView;
use crate::common::{Avatar, AvatarSize, PresetRadius};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::screens::projects::event_detail::birthday_event_id;
use crate::state::{
    AppState, CashFlowSubTab, MoneyCashflowFilter, MoneyTab, NotificationItem, ProjectsFilter,
    Screen, SettingsSubpage,
};
use crate::theme::SemanticTheme;
use crate::updater::UpdateStatus;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct NotificationEventMeta {
    pub icon: AppIcon,
    pub tone: IconTone,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotificationTarget {
    Screen(Screen),
    TransactionsTab(CashFlowSubTab, MoneyCashflowFilter),
    ProjectsFilter(Screen, ProjectsFilter),
    EventDetail(Uuid),
    ProjectDetail(Uuid),
    LoanDetail(Uuid),
    MemberDetail(Uuid),
    WalletDetail(Uuid),
    SettingsSubpage(SettingsSubpage),
    AppUpdate,
}

pub fn notification_event_meta(event: &RealtimeEvent) -> NotificationEventMeta {
    let (icon, tone) = match event {
        RealtimeEvent::IncomeAdded { .. } => (AppIcon::Income, IconTone::Income),
        RealtimeEvent::ExpenseLogged { .. } => (AppIcon::Expense, IconTone::Expense),
        RealtimeEvent::HandoverCompleted { .. } => (AppIcon::Handover, IconTone::Default),
        RealtimeEvent::ProjectOrLoanUpdated { entity_type, .. } => {
            if entity_type.eq_ignore_ascii_case("loan") {
                (AppIcon::Loans, IconTone::Default)
            } else {
                (AppIcon::Projects, IconTone::Default)
            }
        }
        RealtimeEvent::FamilyJoinRequested { .. } => (AppIcon::UserPlus, IconTone::Info),
        RealtimeEvent::FamilyJoinApproved { .. } => (AppIcon::Check, IconTone::Income),
        RealtimeEvent::FamilyJoinDeclined { .. } => (AppIcon::Close, IconTone::Expense),
        RealtimeEvent::FamilyActivity { activity_kind, .. } => match activity_kind.as_str() {
            "project_created" | "project_allocated" | "event_created" | "task_created" => {
                (AppIcon::Projects, IconTone::Default)
            }
            "project_completed" => (AppIcon::Projects, IconTone::Income),
            "loan_created" | "loan_repaid" => (AppIcon::Loans, IconTone::Default),
            "plan_created" | "plan_allocated" => (AppIcon::FuturePlans, IconTone::Income),
            "wallet_created" => (AppIcon::PersonalWallet, IconTone::Income),
            "category_created" | "category_updated" | "transaction_updated" => {
                (AppIcon::Transactions, IconTone::Default)
            }
            "category_deleted" | "transaction_deleted" => (AppIcon::Transactions, IconTone::Muted),
            "member_joined" => (AppIcon::UserPlus, IconTone::Income),
            "member_role_updated" => (AppIcon::Members, IconTone::Default),
            "member_removed" | "join_declined" => (AppIcon::UserRemove, IconTone::Expense),
            "family_updated" => (AppIcon::FamilyLedger, IconTone::Default),
            _ => (AppIcon::Bell, IconTone::Muted),
        },
        RealtimeEvent::BirthdayReminder { stage, .. } => (
            AppIcon::Calendar,
            if matches!(
                stage,
                BirthdayReminderStage::DayOf | BirthdayReminderStage::OneDay
            ) {
                IconTone::Info
            } else {
                IconTone::Default
            },
        ),
        RealtimeEvent::AppUpdateAvailable { is_mandatory, .. } => (
            AppIcon::UpdateAvailable,
            if *is_mandatory {
                IconTone::Expense
            } else {
                IconTone::Income
            },
        ),
    };

    NotificationEventMeta { icon, tone }
}

fn find_project_or_event_target(
    title: &str,
    state: &AppState,
    fallback_filter: ProjectsFilter,
) -> NotificationTarget {
    let needle = title.trim();
    if !needle.is_empty()
        && let Some(project) = state
            .projects
            .iter()
            .find(|p| p.name.trim().eq_ignore_ascii_case(needle))
    {
        return match project.item_kind {
            ProjectItemKind::Event => NotificationTarget::EventDetail(project.id),
            ProjectItemKind::Savings => NotificationTarget::ProjectDetail(project.id),
            ProjectItemKind::Task => {
                NotificationTarget::ProjectsFilter(Screen::Projects, ProjectsFilter::Tasks)
            }
        };
    }
    NotificationTarget::ProjectsFilter(Screen::Projects, fallback_filter)
}

fn find_loan_target(title: &str, state: &AppState) -> NotificationTarget {
    let needle = title.trim();
    if !needle.is_empty()
        && let Some(loan) = state
            .loans
            .iter()
            .find(|l| l.counterparty_name.trim().eq_ignore_ascii_case(needle))
    {
        return NotificationTarget::LoanDetail(loan.id);
    }
    NotificationTarget::Screen(Screen::Loans)
}

fn find_member_target(name: &str, state: &AppState) -> NotificationTarget {
    let needle = name.trim();
    if !needle.is_empty()
        && let Some(member) = state.family_members.iter().find(|m| {
            m.is_active
                && (m.full_name.trim().eq_ignore_ascii_case(needle)
                    || m.display_name
                        .as_deref()
                        .is_some_and(|d| d.trim().eq_ignore_ascii_case(needle)))
        })
    {
        return NotificationTarget::MemberDetail(member.user_id);
    }
    NotificationTarget::Screen(Screen::Members)
}

fn find_wallet_target(name: &str, state: &AppState) -> NotificationTarget {
    let needle = name.trim();
    if !needle.is_empty()
        && let Some(wallet) = state
            .wallets
            .iter()
            .find(|w| w.name.trim().eq_ignore_ascii_case(needle))
    {
        return NotificationTarget::WalletDetail(wallet.id);
    }
    NotificationTarget::Screen(Screen::Dashboard)
}

pub fn notification_target(event: &RealtimeEvent, state: &AppState) -> NotificationTarget {
    match event {
        RealtimeEvent::IncomeAdded { .. } => NotificationTarget::TransactionsTab(
            CashFlowSubTab::CashFlow,
            MoneyCashflowFilter::Income,
        ),
        RealtimeEvent::ExpenseLogged { .. } => NotificationTarget::TransactionsTab(
            CashFlowSubTab::CashFlow,
            MoneyCashflowFilter::Expense,
        ),
        RealtimeEvent::HandoverCompleted { .. } => NotificationTarget::TransactionsTab(
            CashFlowSubTab::CashFlow,
            MoneyCashflowFilter::Handover,
        ),
        RealtimeEvent::ProjectOrLoanUpdated {
            entity_type, title, ..
        } => {
            if entity_type.eq_ignore_ascii_case("loan") {
                find_loan_target(title, state)
            } else {
                find_project_or_event_target(title, state, ProjectsFilter::Savings)
            }
        }
        RealtimeEvent::FamilyJoinRequested { .. }
        | RealtimeEvent::FamilyJoinApproved { .. }
        | RealtimeEvent::FamilyJoinDeclined { .. } => NotificationTarget::Screen(Screen::Members),
        RealtimeEvent::FamilyActivity {
            activity_kind,
            target_name,
            ..
        } => match activity_kind.as_str() {
            "project_created" | "project_allocated" | "project_completed" | "plan_created"
            | "plan_allocated" => {
                find_project_or_event_target(target_name, state, ProjectsFilter::Savings)
            }
            "event_created" => {
                find_project_or_event_target(target_name, state, ProjectsFilter::Events)
            }
            "task_created" => {
                NotificationTarget::ProjectsFilter(Screen::Projects, ProjectsFilter::Tasks)
            }
            "loan_created" | "loan_repaid" => find_loan_target(target_name, state),
            "wallet_created" => find_wallet_target(target_name, state),
            "category_created" | "category_updated" | "category_deleted" => {
                NotificationTarget::TransactionsTab(
                    CashFlowSubTab::Categories,
                    MoneyCashflowFilter::All,
                )
            }
            "transaction_updated" | "transaction_deleted" => NotificationTarget::TransactionsTab(
                CashFlowSubTab::CashFlow,
                MoneyCashflowFilter::All,
            ),
            "member_joined" | "member_role_updated" => find_member_target(target_name, state),
            "member_removed" | "join_declined" => NotificationTarget::Screen(Screen::Members),
            "family_updated" => NotificationTarget::SettingsSubpage(SettingsSubpage::Family),
            _ => NotificationTarget::Screen(Screen::Dashboard),
        },
        RealtimeEvent::BirthdayReminder { member_user_id, .. } => {
            NotificationTarget::EventDetail(birthday_event_id(*member_user_id))
        }
        RealtimeEvent::AppUpdateAvailable { .. } => NotificationTarget::AppUpdate,
    }
}

pub struct NotificationRow;

impl NotificationRow {
    pub fn render(
        id: impl Into<ElementId>,
        item: &NotificationItem,
        state: &AppState,
        compact: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let meta = notification_event_meta(&item.event);
        let target = notification_target(&item.event, state);
        let actor_profile = item.event.actor_profile();
        let today = Utc::now().date_naive();
        let formatted_time = if item.timestamp.date_naive() == today {
            item.timestamp.format("%H:%M").to_string()
        } else {
            item.timestamp.format("%b %d, %H:%M").to_string()
        };

        let actor_title = actor_profile
            .map(|(name, _)| name.to_string())
            .unwrap_or_else(|| "Familion".to_string());

        let media = if let Some((actor_name, embedded_avatar)) = actor_profile {
            let resolved_avatar =
                embedded_avatar.or_else(|| state.resolve_actor_avatar(actor_name));
            div()
                .relative()
                .w(px(40.0))
                .h(px(40.0))
                .flex_shrink_0()
                .child(Avatar::from_profile(
                    actor_name,
                    resolved_avatar,
                    AvatarSize::Lg,
                    theme,
                ))
                .child(
                    div()
                        .absolute()
                        .bottom(px(-2.0))
                        .right(px(-2.0))
                        .w(px(20.0))
                        .h(px(20.0))
                        .rounded(PresetRadius::FULL)
                        .bg(theme.bg_surface)
                        .border_1()
                        .border_color(theme.border_subtle)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(app_icon(meta.icon, IconSize::Xs, meta.tone, theme)),
                )
                .into_any_element()
        } else {
            div()
                .w(px(40.0))
                .h(px(40.0))
                .flex_shrink_0()
                .rounded(PresetRadius::FULL)
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle)
                .flex()
                .items_center()
                .justify_center()
                .child(app_icon(meta.icon, IconSize::Md, meta.tone, theme))
                .into_any_element()
        };

        let pad = if compact { 10.0 } else { 14.0 };
        let row_bg = if item.is_read {
            theme.bg_surface
        } else {
            theme.bg_elevated
        };
        let row_border = if item.is_read {
            theme.border_subtle
        } else {
            theme.ring.opacity(0.45)
        };
        let hover_bg = theme.bg_elevated;
        let hover_border = theme.ring.opacity(0.75);

        div()
            .id(id)
            .w_full()
            .p(px(pad))
            .rounded(theme.radius_lg())
            .bg(row_bg)
            .border_1()
            .border_color(row_border)
            .flex()
            .flex_row()
            .items_start()
            .gap(px(12.0))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg).border_color(hover_border))
            .on_click(cx.listener(move |this, _, _, cx| match target {
                NotificationTarget::Screen(screen) => {
                    this.select_screen(screen, cx);
                }
                NotificationTarget::TransactionsTab(sub_tab, filter) => {
                    this.state.money_tab = MoneyTab::CashFlow;
                    this.state.cashflow_sub_tab = sub_tab;
                    this.state.money_cashflow_filter = filter;
                    this.select_screen(Screen::Transactions, cx);
                }
                NotificationTarget::ProjectsFilter(screen, filter) => {
                    this.set_projects_filter(filter, cx);
                    this.select_screen(screen, cx);
                }
                NotificationTarget::EventDetail(event_id) => {
                    this.open_event_detail(event_id, cx);
                }
                NotificationTarget::ProjectDetail(project_id) => {
                    this.open_project_detail(project_id, cx);
                }
                NotificationTarget::LoanDetail(loan_id) => {
                    this.open_loan_detail(loan_id, cx);
                }
                NotificationTarget::MemberDetail(member_id) => {
                    this.open_member_detail(member_id, cx);
                }
                NotificationTarget::WalletDetail(wallet_id) => {
                    this.select_screen(Screen::Dashboard, cx);
                    this.state.selected_wallet_id = Some(wallet_id);
                    cx.notify();
                }
                NotificationTarget::SettingsSubpage(subpage) => {
                    this.select_screen(Screen::Settings, cx);
                    this.open_settings_subpage(subpage, cx);
                }
                NotificationTarget::AppUpdate => {
                    if matches!(this.state.updater.status, UpdateStatus::Available { .. }) {
                        this.start_binary_update(cx);
                    } else {
                        this.select_screen(Screen::Settings, cx);
                        this.open_settings_subpage(SettingsSubpage::About, cx);
                    }
                }
            }))
            .child(media)
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(4.0))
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
                                    .min_w_0()
                                    .truncate()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .child(actor_title),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .gap(px(6.0))
                                    .flex_shrink_0()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(formatted_time),
                                    )
                                    .children((!item.is_read).then(|| {
                                        div()
                                            .w(px(8.0))
                                            .h(px(8.0))
                                            .rounded(PresetRadius::FULL)
                                            .bg(theme.income_color)
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .text_sm()
                            .font_weight(if item.is_read {
                                FontWeight::NORMAL
                            } else {
                                FontWeight::MEDIUM
                            })
                            .text_color(if item.is_read {
                                theme.text_secondary
                            } else {
                                theme.text_primary
                            })
                            .child(item.message.clone()),
                    ),
            )
    }
}

#[cfg(test)]
mod tests {
    use chrono::{NaiveDate, TimeZone};
    use rust_decimal::Decimal;
    use umuryango_core_domain::models::{FamilyMemberView, FamilyRole, Project, ProjectStatus};
    use umuryango_core_domain::scope::LedgerScope;
    use uuid::Uuid;

    use super::*;

    #[test]
    fn birthday_reminder_uses_calendar_icon_and_routes_to_event_detail() {
        let state = AppState::default();
        let mama_uid = Uuid::new_v4();
        let day_of_event = RealtimeEvent::BirthdayReminder {
            family_id: Uuid::new_v4(),
            member_user_id: mama_uid,
            member_name: "Mama".to_string(),
            member_avatar_url: None,
            birthday_date: NaiveDate::from_ymd_opt(2026, 12, 6).unwrap(),
            stage: BirthdayReminderStage::DayOf,
            turning_age: Some(50),
        };
        assert_eq!(
            notification_event_meta(&day_of_event),
            NotificationEventMeta {
                icon: AppIcon::Calendar,
                tone: IconTone::Info,
            }
        );
        assert_eq!(
            notification_target(&day_of_event, &state),
            NotificationTarget::EventDetail(birthday_event_id(mama_uid))
        );

        let keza_uid = Uuid::new_v4();
        let one_month_event = RealtimeEvent::BirthdayReminder {
            family_id: Uuid::new_v4(),
            member_user_id: keza_uid,
            member_name: "Keza".to_string(),
            member_avatar_url: None,
            birthday_date: NaiveDate::from_ymd_opt(2027, 1, 6).unwrap(),
            stage: BirthdayReminderStage::OneMonth,
            turning_age: Some(25),
        };
        assert_eq!(
            notification_event_meta(&one_month_event),
            NotificationEventMeta {
                icon: AppIcon::Calendar,
                tone: IconTone::Default,
            }
        );
        assert_eq!(
            notification_target(&one_month_event, &state),
            NotificationTarget::EventDetail(birthday_event_id(keza_uid))
        );
    }

    #[test]
    fn family_activity_notifications_route_to_matching_detail_pages() {
        let family_id = Uuid::new_v4();
        let now = Utc.with_ymd_and_hms(2026, 12, 30, 12, 0, 0).unwrap();
        let mut state = AppState::default();

        let event_id = Uuid::new_v4();
        let project_id = Uuid::new_v4();
        let member_uid = Uuid::new_v4();

        state.projects.push(Project {
            id: event_id,
            scope: LedgerScope::Family { family_id },
            name: "Mama Diane Birthday Dinner".to_string(),
            description: None,
            item_kind: ProjectItemKind::Event,
            connect_to_savings: true,
            linked_wallet_id: None,
            assigned_to: None,
            is_completed: false,
            target_amount: Decimal::from(250_000),
            allocated_amount: Decimal::from(180_000),
            status: ProjectStatus::InProgress,
            start_date: None,
            target_end_date: NaiveDate::from_ymd_opt(2026, 12, 30),
            target_time: None,
            created_by: member_uid,
            created_at: now,
            updated_at: now,
        });
        state.projects.push(Project {
            id: project_id,
            scope: LedgerScope::Family { family_id },
            name: "Nyamata Plot Downpayment".to_string(),
            description: None,
            item_kind: ProjectItemKind::Savings,
            connect_to_savings: true,
            linked_wallet_id: None,
            assigned_to: None,
            is_completed: false,
            target_amount: Decimal::from(5_000_000),
            allocated_amount: Decimal::from(1_000_000),
            status: ProjectStatus::InProgress,
            start_date: None,
            target_end_date: None,
            target_time: None,
            created_by: member_uid,
            created_at: now,
            updated_at: now,
        });
        state.family_members.push(FamilyMemberView {
            id: Uuid::new_v4(),
            family_id,
            user_id: member_uid,
            full_name: "Eric Niyonzima".to_string(),
            avatar_url: None,
            birth_date: None,
            phone: "+250788000009".to_string(),
            display_name: None,
            role: FamilyRole::Member,
            relationship_role: None,
            is_active: true,
            joined_at: now,
        });

        let ev_notif = RealtimeEvent::FamilyActivity {
            family_id,
            activity_kind: "event_created".to_string(),
            target_name: "Mama Diane Birthday Dinner".to_string(),
            actor_name: "Clarisse".to_string(),
            actor_avatar_url: None,
        };
        assert_eq!(
            notification_target(&ev_notif, &state),
            NotificationTarget::EventDetail(event_id)
        );

        let proj_notif = RealtimeEvent::FamilyActivity {
            family_id,
            activity_kind: "project_allocated".to_string(),
            target_name: "Nyamata Plot Downpayment".to_string(),
            actor_name: "Jean Bosco".to_string(),
            actor_avatar_url: None,
        };
        assert_eq!(
            notification_target(&proj_notif, &state),
            NotificationTarget::ProjectDetail(project_id)
        );

        let member_notif = RealtimeEvent::FamilyActivity {
            family_id,
            activity_kind: "member_role_updated".to_string(),
            target_name: "Eric Niyonzima".to_string(),
            actor_name: "Jean Bosco".to_string(),
            actor_avatar_url: None,
        };
        assert_eq!(
            notification_target(&member_notif, &state),
            NotificationTarget::MemberDetail(member_uid)
        );
    }
}
