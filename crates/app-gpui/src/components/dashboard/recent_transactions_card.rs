use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px,
};
use umuryango_core_domain::models::TransactionType;
use umuryango_i18n::{Locale, t};

use super::surface::{DashboardSurface, render_icon_well};
use crate::RootView;
use crate::common::{Avatar, AvatarSize, Button, ButtonSize, ButtonVariant};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::state::{ActiveModal, DashboardTxFilter, Screen};
use crate::theme::SemanticTheme;

/// Display mode for [`RecentTransactionsCard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecentTxMode {
    /// Family scope: shows circular custodian avatar + authorizer `(Role)` on right.
    DetailedWithAvatar,
    /// Personal scope: shows `[All | Income | Expense]` filter pills in header and compact 2-line rows.
    CompactWithFilter(DashboardTxFilter),
}

/// Destination for the bottom `View All` link in [`RecentTransactionsCard`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RecentTxFooterAction {
    TransactionsScreen,
    SwitchToCashFlow,
}

/// Pre-formatted item rendered by [`RecentTransactionsCard`].
#[derive(Debug, Clone)]
pub struct RecentTxItem {
    pub id: uuid::Uuid,
    pub title: String,
    pub subtitle: String,
    pub amount_text: String,
    pub tx_type: TransactionType,
    pub actor_name: String,
    pub actor_avatar_url: Option<String>,
    pub actor_role_short: String,
}

/// Recent transactions card supporting Family detailed rows and Personal filtered compact rows.
pub struct RecentTransactionsCard;

impl RecentTransactionsCard {
    pub fn render(
        id: &'static str,
        items: &[RecentTxItem],
        mode: RecentTxMode,
        locale: Locale,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        Self::render_with_footer(
            id,
            items,
            mode,
            RecentTxFooterAction::TransactionsScreen,
            locale,
            is_mobile,
            theme,
            cx,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn render_with_footer(
        id: &'static str,
        items: &[RecentTxItem],
        mode: RecentTxMode,
        footer_action: RecentTxFooterAction,
        locale: Locale,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let pad = if is_mobile { 16.0 } else { 20.0 };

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
            .gap(px(14.0));

        // Header row with filter pills / + / View all ->
        let mut right_controls = div()
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(10.0));

        if let RecentTxMode::CompactWithFilter(active_filter) = mode {
            right_controls = right_controls.child(render_filter_pills(
                active_filter,
                locale,
                &surface,
                theme,
                cx,
            ));
        }

        if !items.is_empty() {
            right_controls = right_controls.child(
                Button::new(format!("{id}-header-add"))
                    .variant(ButtonVariant::Ghost)
                    .size(ButtonSize::IconXs)
                    .icon(AppIcon::Add)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_quick_entry(window, cx);
                    })),
            );
        }

        right_controls = right_controls.child(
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
                    RecentTxFooterAction::TransactionsScreen => {
                        this.select_screen(Screen::Transactions, cx);
                    }
                    RecentTxFooterAction::SwitchToCashFlow => {
                        this.open_money_cashflow_ledger_tab(cx);
                    }
                }))
                .child(t(locale, |m| m.dashboard.view_all))
                .child(app_icon(
                    AppIcon::ArrowRight,
                    IconSize::Xs,
                    IconTone::Muted,
                    theme,
                )),
        );

        let header = div()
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
                    .child(t(locale, |m| m.dashboard.recent_transactions_title)),
            )
            .child(right_controls);

        root = root.child(header);

        // Rows or compact empty state
        if items.is_empty() {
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
                        AppIcon::Transactions,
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
                            .child(t(locale, |m| m.dashboard.no_recent_activity)),
                    )
                    .child(
                        Button::new(format!("{id}-quick-log"))
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .icon_start(AppIcon::Add)
                            .label(t(locale, |m| m.dashboard.quick_log_btn))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_quick_entry(window, cx);
                            })),
                    ),
            );
        } else {
            let show_avatar = matches!(mode, RecentTxMode::DetailedWithAvatar);
            let total = items.len();
            let mut list = div().w_full().flex().flex_col();
            for (idx, item) in items.iter().enumerate() {
                let tx_id = item.id;
                let hover_bg = surface.tonal_hover_bg;
                let mut row_wrap = div()
                    .id(format!("{id}-tx-row-{tx_id}"))
                    .w_full()
                    .px(px(6.0))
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
                    }));
                if idx + 1 < total {
                    row_wrap = row_wrap.border_b_1().border_color(surface.divider);
                }
                list = list.child(row_wrap.child(render_tx_item(item, show_avatar, theme)));
            }
            root = root.child(list);
        }

        root
    }
}

fn render_filter_pills(
    active: DashboardTxFilter,
    locale: Locale,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let options = [
        (
            "dash-tx-filter-all",
            DashboardTxFilter::All,
            t(locale, |m| m.dashboard.filter_all),
        ),
        (
            "dash-tx-filter-inc",
            DashboardTxFilter::Income,
            t(locale, |m| m.dashboard.filter_income),
        ),
        (
            "dash-tx-filter-exp",
            DashboardTxFilter::Expense,
            t(locale, |m| m.dashboard.filter_expense),
        ),
    ];

    div()
        .flex_shrink_0()
        .p(px(2.0))
        .rounded(theme.radius_md())
        .bg(surface.tonal_bg)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(2.0))
        .children(options.into_iter().map(|(id, filter, label)| {
            let is_active = active == filter;
            div()
                .id(id)
                .px(px(10.0))
                .py(px(4.0))
                .rounded(theme.radius_sm())
                .bg(if is_active {
                    theme.primary
                } else {
                    gpui_kit::transparent_black()
                })
                .cursor_pointer()
                .text_xs()
                .font_weight(if is_active {
                    FontWeight::BOLD
                } else {
                    FontWeight::MEDIUM
                })
                .text_color(if is_active {
                    gpui_kit::white()
                } else {
                    theme.text_muted
                })
                .hover(|s| {
                    if is_active {
                        s.bg(theme.primary_hover)
                    } else {
                        s.text_color(theme.text_primary)
                    }
                })
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.set_dashboard_tx_filter(filter, cx);
                }))
                .child(label)
        }))
}

pub fn render_tx_item(
    item: &RecentTxItem,
    show_avatar: bool,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let (amount_color, dir_icon, well_bg, icon_fg) = match item.tx_type {
        TransactionType::Income => (
            surface.emerald,
            AppIcon::Income,
            surface.emerald_tint,
            surface.emerald,
        ),
        TransactionType::Expense => (
            surface.coral,
            AppIcon::Expense,
            surface.coral_tint,
            surface.coral,
        ),
        TransactionType::Handover => (
            if surface.is_dark {
                theme.accent_secondary
            } else {
                theme.primary
            },
            AppIcon::Handover,
            surface.gold_card_bg.opacity(0.14),
            if surface.is_dark {
                theme.accent_secondary
            } else {
                surface.on_gold_ink
            },
        ),
    };

    let mut row = div()
        .w_full()
        .py(px(10.0))
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(10.0));

    let mut left = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.0));

    if show_avatar {
        left = left.child(Avatar::from_profile(
            &item.actor_name,
            item.actor_avatar_url.as_deref(),
            AvatarSize::Default,
            theme,
        ));
    } else {
        left = left.child(render_icon_well(
            dir_icon,
            IconSize::Sm,
            well_bg,
            icon_fg,
            32.0,
            10.0,
        ));
    }

    left = left.child(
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
                    .font_weight(FontWeight::SEMIBOLD)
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
    );

    let mut right = div()
        .flex_shrink_0()
        .flex()
        .flex_col()
        .items_end()
        .gap(px(2.0))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(amount_color)
                .child(item.amount_text.clone()),
        );

    if show_avatar && !item.actor_role_short.is_empty() {
        right = right.child(
            div()
                .text_xs()
                .text_color(theme.text_muted)
                .child(item.actor_role_short.clone()),
        );
    }

    row = row.child(left).child(right);
    row
}
