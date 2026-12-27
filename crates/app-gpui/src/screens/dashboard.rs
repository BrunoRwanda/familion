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

use gpui_kit::{
    Context, ElementId, FontWeight, Hsla, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, px, svg,
};
use umuryango_i18n::{Locale, t};

use crate::RootView;
use crate::common::{ScrollArea, ScrollbarMode};
use crate::components::dashboard::{
    BalanceHeroCard, BalanceHeroHoldActions, CategorySpendingCard, DashboardSurface,
    GoalsProgressCard, LoansPlansOverviewCard, RecentTransactionsCard, RecentTxMode,
    ScopeNetworkCard, WalletStrip,
    WalletStripVariant, WeeklyCashflowCard,
};
use crate::components::icon::{AppIcon, IconSize};
use crate::components::money::{PeriodDropdown, SmsPendingBanner};
use crate::components::quick_entry::QuickEntryMode;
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

        let cashflow_sub = t(locale, "dashboard.weekly_cash_flow_sub")
            .replace("{month}", &snap.cashflow_month_name);

        let view_income = cx.entity().clone();
        let view_expense = cx.entity().clone();
        let view_savings = cx.entity().clone();
        let view_handover = cx.entity().clone();
        let handover_label = t(locale, "dashboard.quick_handover_short");
        let view_income_hold = cx.entity().clone();
        let view_expense_hold = cx.entity().clone();
        let view_savings_hold = cx.entity().clone();
        let view_handover_hold = cx.entity().clone();
        let balance_card = BalanceHeroCard::render_interactive_with_actions(
            "dash-hero",
            &snap.balance_hero,
            None,
            false,
            is_mobile,
            theme,
            Some(Box::new(move |_, window, cx| {
                view_income.update(cx, |this, cx| {
                    this.open_money_entry(QuickEntryMode::Income, window, cx);
                });
            })),
            Some(Box::new(move |_, window, cx| {
                view_expense.update(cx, |this, cx| {
                    this.open_money_entry(QuickEntryMode::Expense, window, cx);
                });
            })),
            Some(Box::new(move |_, window, cx| {
                view_savings.update(cx, |this, cx| {
                    this.open_modal(crate::state::ActiveModal::AddPlan, window, cx);
                });
            })),
            Some(&handover_label),
            if snap.is_family {
                Some(Box::new(move |_, window, cx| {
                    view_handover.update(cx, |this, cx| {
                        this.open_quick_handover(window, cx);
                    });
                }))
            } else {
                None
            },
            BalanceHeroHoldActions {
                on_income_hold: Some(Box::new(move |_, cx| {
                    view_income_hold.update(cx, |this, cx| {
                        this.open_money_cashflow_filtered_tab(
                            crate::state::MoneyCashflowFilter::Income,
                            cx,
                        );
                    });
                })),
                on_expense_hold: Some(Box::new(move |_, cx| {
                    view_expense_hold.update(cx, |this, cx| {
                        this.open_money_cashflow_filtered_tab(
                            crate::state::MoneyCashflowFilter::Expense,
                            cx,
                        );
                    });
                })),
                on_savings_hold: Some(Box::new(move |_, cx| {
                    view_savings_hold.update(cx, |this, cx| {
                        this.open_money_savings_tab(cx);
                    });
                })),
                on_handover_hold: Some(Box::new(move |_, cx| {
                    view_handover_hold.update(cx, |this, cx| {
                        this.open_money_handovers_tab(cx);
                    });
                })),
            },
        );
        let cashflow_card = WeeklyCashflowCard::render_with_empty(
            &t(locale, "dashboard.income_vs_expense_title"),
            &cashflow_sub,
            &t(locale, "dashboard.legend_in"),
            &t(locale, "dashboard.legend_out"),
            &snap.cashflow_y_ticks,
            &snap.cashflow_bars,
            &t(locale, "dashboard.weekly_cash_flow_empty"),
            is_mobile,
            theme,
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

        let wallet_variant = if snap.is_family {
            WalletStripVariant::FamilyCustody
        } else {
            WalletStripVariant::PersonalWallets
        };
        let wallet_strip = WalletStrip::render(
            "dash-wallets",
            &snap.wallets,
            wallet_variant,
            tier,
            state.can_create_wallet(),
            locale,
            theme,
            cx,
        );

        let spending_card = CategorySpendingCard::render(
            "dash-category-spending-pie",
            &snap.total_spent_compact,
            &snap.balance_hero.currency_code,
            &snap.spending_categories,
            locale,
            is_mobile,
            theme,
        );

        let loans_card = LoansPlansOverviewCard::render(
            "dash-loans-plans",
            &snap.loans_title,
            &snap.payments_box,
            &snap.loans_box,
            snap.expense_ratio_pct,
            snap.income_ratio_pct,
            locale,
            is_mobile,
            theme,
            cx,
        );

        let network_card = ScopeNetworkCard::render(
            "dash-scope-network",
            &snap.scope_network,
            locale,
            is_mobile,
            theme,
            cx,
        );

        let show_onboarding_strip = state.wallets.is_empty()
            && state.transactions.is_empty()
            && !state.onboarding_strip_dismissed;

        let mut content = div()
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
            .children(show_onboarding_strip.then(|| {
                Self::render_onboarding_strip(snap.is_family, locale, theme, cx)
            }));

        if is_mobile {
            content = content
                .child(balance_card)
                .child(cashflow_card)
                .child(recent_txs_card)
                .child(wallet_strip);

            if snap.is_family {
                content = content
                    .child(spending_card)
                    .child(loans_card)
                    .child(GoalsProgressCard::render(
                        "dash-goals",
                        &snap.goals,
                        locale,
                        true,
                        theme,
                        cx,
                    ))
                    .child(network_card);
            } else {
                content = content
                    .child(loans_card)
                    .child(spending_card)
                    .child(network_card);
            }
        } else {
            // Tablet & Desktop Header + Bento Layout
            content = content
                .child(Self::render_desktop_header(
                    state,
                    snap.is_family,
                    locale,
                    theme,
                    cx,
                ))
                // Row 1: Balance Hero | Income vs Expense Chart
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(gap)
                        .child(balance_card)
                        .child(cashflow_card),
                )
                // Row 2: Full-width Wallets / Custody Breakdown Grid
                .child(wallet_strip)
                // Row 3: Recent Transactions | Spending by Category
                .child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(gap)
                        .child(recent_txs_card)
                        .child(spending_card),
                );

            if snap.is_family {
                content = content
                    // Row 4: Loans & Future Plans | Future Plans & Saving
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(2)
                            .gap(gap)
                            .child(loans_card)
                            .child(GoalsProgressCard::render(
                                "dash-goals",
                                &snap.goals,
                                locale,
                                false,
                                theme,
                                cx,
                            )),
                    )
                    // Row 5: Full-width Family Members Card
                    .child(network_card);
            } else {
                content = content
                    // Row 4: Personal Loans & Future Plans | Families Card
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(2)
                            .gap(gap)
                            .child(loans_card)
                            .child(network_card),
                    );
            }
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
            )
    }

    fn render_desktop_header(
        state: &AppState,
        is_family: bool,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let subtitle = if is_family {
            t(locale, "dashboard.overview_subtitle")
        } else {
            t(locale, "dashboard.personal_subtitle")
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
                            .child(t(locale, "dashboard.title")),
                    )
                    .child(div().text_xs().text_color(theme.text_muted).child(subtitle)),
            )
            .child(
                div()
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(PeriodDropdown::render(
                        "dash-desktop-period-dropdown",
                        state,
                        true,
                        theme,
                        cx,
                    ))
                    .child(render_quick_action_pill(
                        "dash-quick-income-btn",
                        AppIcon::Add,
                        t(locale, "dashboard.quick_income_btn"),
                        surface.secondary_btn_bg,
                        surface.secondary_btn_hover,
                        Some(surface.secondary_btn_border),
                        surface.emerald,
                        theme.text_primary,
                        false,
                        theme,
                        cx.listener(|this, _, window, cx| {
                            this.open_money_entry(QuickEntryMode::Income, window, cx);
                        }),
                    ))
                    .child(render_quick_action_pill(
                        "dash-quick-expense-btn",
                        AppIcon::Minus,
                        t(locale, "dashboard.quick_expense_btn"),
                        surface.secondary_btn_bg,
                        surface.secondary_btn_hover,
                        Some(surface.secondary_btn_border),
                        surface.coral,
                        theme.text_primary,
                        false,
                        theme,
                        cx.listener(|this, _, window, cx| {
                            this.open_money_entry(QuickEntryMode::Expense, window, cx);
                        }),
                    ))
                    .children(is_family.then(|| {
                        render_quick_action_pill(
                            "dash-quick-handover-btn",
                            AppIcon::Handover,
                            t(locale, "dashboard.quick_handover_short"),
                            surface.gold_card_bg,
                            surface.gold_footer_bg,
                            None,
                            surface.on_gold_ink,
                            surface.on_gold_ink,
                            false,
                            theme,
                            cx.listener(|this, _, window, cx| {
                                this.open_quick_handover(window, cx);
                            }),
                        )
                    })),
            )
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
                            .child(t(locale, "dashboard.get_started_title")),
                    )
                    .child(
                        step_style(
                            "dash-onboard-step-wallet",
                            t(locale, "dashboard.get_started_step_wallet"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(
                                crate::state::ActiveModal::AddWallet,
                                window,
                                cx,
                            );
                        })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child("→"),
                    )
                    .child(
                        step_style(
                            "dash-onboard-step-entry",
                            t(locale, "dashboard.get_started_step_entry"),
                        )
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_quick_entry(window, cx);
                        })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child("→"),
                    )
                    .child(
                        step_style(
                            "dash-onboard-step-invite",
                            t(locale, "dashboard.get_started_step_invite"),
                        )
                        .on_click(cx.listener(move |this, _, window, cx| {
                            if is_family {
                                this.open_modal(
                                    crate::state::ActiveModal::InviteMember,
                                    window,
                                    cx,
                                );
                            } else {
                                this.open_family_settings(cx);
                            }
                        })),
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
