//! Responsive Family & Personal Dashboard (`Screen::Dashboard`).
//!
//! Composes reusable Royal Purple & Royal Gold bento cards from [`crate::components::dashboard`]
//! across:
//! - Mobile (`Compact` / `NarrowMobile`, `< 680px`): single-column stacked order with 1-thumb
//!   quick actions (`+ Income`, `- Expense`, `Handover`).
//! - Tablet (`Medium`, `680px .. 1060px`) & Desktop (`Wide`, `>= 1060px`): header control strip
//!   with [`PeriodDropdown`] + quick actions, 2-column bento grid, and multi-column wallet strip.

#[path = "dashboard/formatters.rs"]
pub mod formatters;
#[path = "dashboard/metrics.rs"]
pub mod metrics;
#[path = "dashboard/wallet_detail.rs"]
pub mod wallet_detail;

use gpui_kit::{
    ColorSpace, Context, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement,
    ParentElement, StatefulInteractiveElement, Styled, Window, div, linear_color_stop,
    linear_gradient, px, svg,
};
use umuryango_i18n::{Locale, t, t_args};

use crate::RootView;
use crate::common::{Avatar, AvatarSize, ScrollArea, ScrollbarMode};
use crate::components::dashboard::{
    DashboardSurface, HomeCommitments, HomeHero, RecentTransactionsCard, RecentTxMode,
};
use crate::components::icon::{AppIcon, IconSize};
use crate::components::money::{PeriodDropdown, SmsPendingBanner};
use crate::hooks::use_mobile::viewport_width;
use crate::state::AppState;
use crate::theme::SemanticTheme;

use self::metrics::{DESKTOP_SIDEBAR_WIDTH_PX, DashboardLayoutTier, DashboardSnapshot};

pub struct DashboardScreen;

impl DashboardScreen {
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        sms_pending_count: usize,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        if let Some(wallet_id) = state.selected_wallet_id {
            return wallet_detail::WalletDetailView::render(
                "screen-wallet-detail",
                state,
                wallet_id,
                theme,
                window,
                cx,
            )
            .into_any_element();
        }
        let raw_vw = viewport_width(window);
        let sidebar_w = if state.sidebar_open && raw_vw >= 768.0 {
            DESKTOP_SIDEBAR_WIDTH_PX
        } else {
            0.0
        };
        let content_width = if raw_vw > 0.0 {
            (raw_vw - sidebar_w - state.safe_area.left - state.safe_area.right).max(320.0)
        } else if gpui_kit::is_mobile() {
            375.0
        } else {
            1200.0
        };

        let tier = DashboardLayoutTier::from_content_width(content_width);
        let is_mobile = tier.is_mobile();
        let pad = px(tier.outer_padding_px());
        let gap = px(tier.grid_gap_px());
        let now = chrono::Utc::now();
        let snap = DashboardSnapshot::compute(state, now);
        let locale = state.locale;

        let home_hero = HomeHero::render(
            state,
            &snap.balance_hero,
            snap.is_family,
            is_mobile,
            theme,
            cx,
        );

        let tx_mode = if snap.is_family {
            RecentTxMode::DetailedWithAvatar
        } else {
            RecentTxMode::CompactWithFilter(state.dashboard_tx_filter)
        };
        let recent_txs_card = RecentTransactionsCard::render(
            "dash-recent-txs",
            &snap.recent_transactions,
            tx_mode,
            locale,
            is_mobile,
            theme,
            cx,
        );

        let wallets_card = HomeHero::render_wallets_card(
            &snap.wallets,
            snap.is_family,
            state.can_create_wallet(),
            state.hide_balances,
            is_mobile,
            locale,
            theme,
            cx,
        );

        let show_onboarding_strip = state.wallets.is_empty()
            && state.transactions.is_empty()
            && !state.onboarding_strip_dismissed;

        let due_recurring_count = state.due_recurring_rules_count();

        let mut content =
            div()
                .w_full()
                .max_w(px(1440.0))
                .flex()
                .flex_col()
                .gap(gap)
                .children(SmsPendingBanner::render(
                    "dash-sms-pending-banner",
                    sms_pending_count,
                    locale,
                    theme,
                    cx,
                ))
                .children((due_recurring_count > 0).then(|| {
                    Self::render_due_recurring_banner(due_recurring_count, locale, theme, cx)
                }))
                .children(
                    show_onboarding_strip
                        .then(|| Self::render_onboarding_strip(snap.is_family, locale, theme, cx)),
                );

        let loans_card = HomeCommitments::render_loans_preview_card(state, theme, cx);
        let recurring_card = HomeCommitments::render_recurring_preview_card(state, theme, cx);

        if is_mobile {
            content = content
                .child(home_hero)
                .child(recent_txs_card)
                .child(wallets_card)
                .child(loans_card)
                .child(recurring_card)
                .children(
                    (snap.is_family && !state.family_members.is_empty()).then(|| {
                        Self::render_family_members_card(state, is_mobile, locale, theme, cx)
                    }),
                );
        } else {
            // Tablet & Desktop: Calm, focused overview (Hero + Recent Activity, Wallets, Loans + Recurring)
            content = content
                .child(Self::render_desktop_header(
                    state,
                    snap.is_family,
                    locale,
                    theme,
                    cx,
                ))
                // Row 1: Home Hero | Recent Transactions
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(gap)
                        .child(home_hero)
                        .child(recent_txs_card),
                )
                // Row 2: Clean Wallets List
                .child(wallets_card)
                // Row 3: Loans | Recurring
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(gap)
                        .child(loans_card)
                        .child(recurring_card),
                )
                .children(
                    (snap.is_family && !state.family_members.is_empty()).then(|| {
                        Self::render_family_members_card(state, is_mobile, locale, theme, cx)
                    }),
                );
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
                ScrollArea::new("dash-scroll-area")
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
                            .pt(pad)
                            .pb(pad + state.safe_area.total_bottom_px())
                            .pl(pad + state.safe_area.left_px())
                            .pr(pad + state.safe_area.right_px());
                    })
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_col()
                            .items_center()
                            .child(content),
                    ),
            )
            .into_any_element()
    }

    fn render_desktop_header(
        state: &AppState,
        is_family: bool,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let subtitle = if is_family {
            t(locale, |m| m.dashboard.overview_subtitle)
        } else {
            t(locale, |m| m.dashboard.personal_subtitle)
        };

        div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(t(locale, |m| m.dashboard.title)),
                    )
                    .child(div().text_xs().text_color(theme.text_muted).child(subtitle)),
            )
            .child(PeriodDropdown::render(
                "dash-desktop-period-dropdown",
                state,
                true,
                theme,
                cx,
            ))
    }

    fn render_onboarding_strip(
        is_family: bool,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let step_style = |id: &'static str, label: String| {
            div()
                .id(id)
                .px(px(10.0))
                .py(px(5.0))
                .rounded(theme.radius_md())
                .bg(surface.tonal_bg)
                .cursor_pointer()
                .hover(move |s| s.bg(surface.tonal_hover_bg))
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_primary)
                .child(label)
        };

        div()
            .id("dash-onboarding-strip")
            .w_full()
            .px(px(16.0))
            .py(px(10.0))
            .rounded(theme.radius_xl())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_muted)
                            .child(t(locale, |m| m.dashboard.get_started_title)),
                    )
                    .child(
                        step_style(
                            "dash-onboard-step-wallet",
                            t(locale, |m| m.dashboard.get_started_step_wallet),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(crate::state::ActiveModal::AddWallet, window, cx);
                        })),
                    )
                    .child(div().text_xs().text_color(theme.text_muted).child("→"))
                    .child(
                        step_style(
                            "dash-onboard-step-entry",
                            t(locale, |m| m.dashboard.get_started_step_entry),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_quick_entry(window, cx);
                        })),
                    )
                    .child(div().text_xs().text_color(theme.text_muted).child("→"))
                    .child(
                        step_style(
                            "dash-onboard-step-invite",
                            t(locale, |m| m.dashboard.get_started_step_invite),
                        )
                        .on_click(cx.listener(
                            move |this, _, window, cx| {
                                if is_family {
                                    this.open_modal(
                                        crate::state::ActiveModal::InviteMember,
                                        window,
                                        cx,
                                    );
                                } else {
                                    this.open_family_settings(cx);
                                }
                            },
                        )),
                    ),
            )
            .child(
                div()
                    .id("dash-onboard-dismiss")
                    .size(px(26.0))
                    .flex_shrink_0()
                    .rounded(theme.radius_sm())
                    .cursor_pointer()
                    .hover(|s| s.bg(surface.tonal_hover_bg))
                    .flex()
                    .items_center()
                    .justify_center()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.onboarding_strip_dismissed = true;
                        cx.notify();
                    }))
                    .child(
                        svg()
                            .path(AppIcon::Close.asset_path())
                            .size(px(IconSize::Xs.px()))
                            .text_color(theme.text_muted),
                    ),
            )
    }
}

#[allow(clippy::too_many_arguments)]
fn render_quick_action_pill(
    id: &'static str,
    icon: AppIcon,
    label: String,
    bg: Hsla,
    hover_bg: Hsla,
    border: Option<Hsla>,
    icon_fg: Hsla,
    text_fg: Hsla,
    full_width: bool,
    theme: &SemanticTheme,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let mut btn = div()
        .id(id)
        .h(px(34.0))
        .px(px(13.0))
        .rounded(theme.radius_md())
        .bg(bg)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .flex()
        .flex_row()
        .items_center()
        .justify_center()
        .gap(px(6.0))
        .on_click(on_click)
        .child(
            svg()
                .path(icon.asset_path())
                .size(px(IconSize::Xs.px()))
                .text_color(icon_fg),
        )
        .child(
            div()
                .truncate()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(text_fg)
                .child(label),
        );

    if let Some(border_color) = border {
        btn = btn.border_1().border_color(border_color);
    }

    if full_width {
        btn = btn.w_full().min_w_0();
    }
    btn
}

impl DashboardScreen {
    fn render_family_members_card(
        state: &AppState,
        _is_mobile: bool,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let mut list = div().w_full().flex().flex_col().gap(px(8.0));

        for m in state.family_members.iter().take(6) {
            let member_uid = m.user_id;
            let role_label = match m.role {
                umuryango_core_domain::models::FamilyRole::Head => {
                    t(locale, |m| m.members.role_head_short)
                }
                umuryango_core_domain::models::FamilyRole::Custodian => {
                    t(locale, |m| m.members.role_custodian_short)
                }
                umuryango_core_domain::models::FamilyRole::Member => {
                    t(locale, |m| m.members.role_member_short)
                }
            };
            let is_head = matches!(m.role, umuryango_core_domain::models::FamilyRole::Head);
            let role_color = if is_head {
                theme.accent_secondary
            } else {
                theme.text_muted
            };

            list = list.child(
                div()
                    .id(("dash-member-card", member_uid.as_u128() as usize))
                    .w_full()
                    .px(px(12.0))
                    .py(px(10.0))
                    .rounded(theme.radius_md())
                    .bg(theme.bg_canvas)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .cursor_pointer()
                    .hover(|s| s.border_color(theme.accent_primary))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.select_screen(crate::state::Screen::Members, cx);
                        this.open_member_detail(member_uid, cx);
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(Avatar::from_profile(
                                &m.full_name,
                                m.avatar_url.as_deref(),
                                AvatarSize::Sm,
                                theme,
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .text_xs()
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_primary)
                                    .truncate()
                                    .child(m.full_name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(role_color)
                                    .child(role_label),
                            )
                            .child(
                                svg()
                                    .path(AppIcon::ChevronRight.asset_path())
                                    .size(px(IconSize::Xs.px()))
                                    .text_color(theme.text_muted),
                            ),
                    ),
            );
        }

        div()
            .w_full()
            .p(px(16.0))
            .rounded(px(16.0))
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
                    .gap(px(8.0))
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(t(locale, |m| m.nav.members)),
                    )
                    .child(
                        div()
                            .id("dash-members-view-all")
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.select_screen(crate::state::Screen::Members, cx);
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(4.0))
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.accent_primary)
                            .child(t(locale, |m| m.dashboard.view_all))
                            .child(
                                svg()
                                    .path(AppIcon::ChevronRight.asset_path())
                                    .size(px(IconSize::Xs.px()))
                                    .text_color(theme.accent_primary),
                            ),
                    ),
            )
            .child(list)
    }

    fn render_due_recurring_banner(
        due_count: usize,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let msg = t_args(
            locale,
            |m| m.money_page.recurring_banner_pending,
            &[("count", &due_count.to_string())],
        );
        div()
            .id("dash-due-recurring-banner")
            .w_full()
            .px(px(14.0))
            .py(px(10.0))
            .rounded(px(14.0))
            .bg(surface.card_bg)
            .border_1()
            .border_color(theme.accent_primary.opacity(0.45))
            .cursor_pointer()
            .hover(|s| s.border_color(theme.accent_primary))
            .on_click(cx.listener(|this, _, _, cx| {
                this.select_screen(crate::state::Screen::Notifications, cx);
            }))
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(10.0))
            .child(
                div()
                    .min_w_0()
                    .flex_1()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .child(
                        svg()
                            .path(AppIcon::Bell.asset_path())
                            .size(px(IconSize::Sm.px()))
                            .text_color(theme.accent_primary),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary)
                            .truncate()
                            .child(msg),
                    ),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .px(px(10.0))
                    .py(px(4.0))
                    .rounded_full()
                    .bg(theme.accent_primary)
                    .text_xs()
                    .font_weight(FontWeight::BOLD)
                    .text_color(gpui_kit::white())
                    .child(t(locale, |m| m.money_page.recurring_banner_review)),
            )
    }
}
