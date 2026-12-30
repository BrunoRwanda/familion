//! Wealthsimple-inspired calm, Mother-first Home hero, 2-column summary cards,
//! 1-tap quick actions (Expense, Income, Handover/Savings, Reports), and
//! grouped Wallets list.

use gpui_kit::{
    Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, div, px, svg,
};
use umuryango_i18n::{Locale, t, t_dyn};

use super::balance_hero_card::BalanceHeroData;
use super::surface::{DashboardSurface, render_icon_well, render_rwf_inline};
use super::wallet_strip::WalletStripItem;
use crate::RootView;
use crate::common::{Avatar, AvatarSize, Button, ButtonSize, ButtonVariant};
use crate::components::icon::{AppIcon, IconSize};
use crate::components::quick_entry::QuickEntryMode;
use crate::state::{ActiveModal, AppState, MoneyCashflowFilter, Screen};
use crate::theme::SemanticTheme;

const MASKED_AMOUNT: &str = "••••••";

pub struct HomeHero;

impl HomeHero {
    /// Renders the centered Net Worth / Total Balance hero with privacy eye-toggle,
    /// scope pill (`Family · 4 Wallets`), 2-column summary cards (`Expenses` | `Income`),
    /// and 4-button quick-action row.
    pub fn render(
        state: &AppState,
        data: &BalanceHeroData,
        is_family: bool,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let locale = state.locale;
        let hidden = state.hide_balances;

        let scope_label = if is_family {
            state
                .active_family_name
                .clone()
                .unwrap_or_else(|| t_dyn(locale, "common.family"))
        } else {
            t_dyn(locale, "common.personal")
        };
        let scope_icon = if is_family {
            AppIcon::FamilyLedger
        } else {
            AppIcon::PersonalWallet
        };

        let balance_display = if hidden {
            MASKED_AMOUNT.to_string()
        } else {
            data.total_balance_text.clone()
        };
        let expenses_display = if hidden {
            MASKED_AMOUNT.to_string()
        } else if data.expenses_value_text.ends_with(&data.currency_code) {
            data.expenses_value_text.clone()
        } else {
            format!("{} {}", data.expenses_value_text, data.currency_code)
        };
        let income_display = if hidden {
            MASKED_AMOUNT.to_string()
        } else if data.income_value_text.ends_with(&data.currency_code) {
            data.income_value_text.clone()
        } else {
            format!("{} {}", data.income_value_text, data.currency_code)
        };

        let card_bg = surface.card_bg;
        let card_hover = surface.tile_hover_bg;
        let card_border = surface.card_border;

        div()
            .id("home-hero-section")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(if is_mobile { 16.0 } else { 18.0 }))
            // 1. Centered Net Worth Hero
            .child(
                div()
                    .w_full()
                    .pt(px(if is_mobile { 10.0 } else { 6.0 }))
                    .pb(px(4.0))
                    .flex()
                    .flex_col()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_center()
                            .gap(px(10.0))
                            .child(render_rwf_inline(
                                &balance_display,
                                if is_mobile { 34.0 } else { 38.0 },
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            ))
                            .child(
                                div()
                                    .id("home-balance-eye-toggle")
                                    .size(px(30.0))
                                    .rounded_full()
                                    .bg(surface.tonal_bg)
                                    .cursor_pointer()
                                    .hover(move |s| s.bg(surface.tonal_hover_bg))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.state.hide_balances = !this.state.hide_balances;
                                        cx.notify();
                                    }))
                                    .child(
                                        svg()
                                            .path(
                                                if hidden {
                                                    AppIcon::EyeSlash
                                                } else {
                                                    AppIcon::Eye
                                                }
                                                .asset_path(),
                                            )
                                            .size(px(IconSize::Sm.px()))
                                            .text_color(theme.text_muted),
                                    ),
                            ),
                    )
                    // Centered scope + wallet count pill
                    .child(
                        div()
                            .px(px(12.0))
                            .py(px(5.0))
                            .rounded_full()
                            .bg(surface.card_bg)
                            .border_1()
                            .border_color(surface.card_border)
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(
                                svg()
                                    .path(scope_icon.asset_path())
                                    .size(px(IconSize::Xs.px()))
                                    .text_color(theme.accent_primary),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_secondary)
                                    .child(format!("{scope_label} · {}", data.wallets_badge_text)),
                            ),
                    ),
            )
            // 2. 2-Column Summary Cards (Expenses | Income)
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap(px(10.0))
                    // Left: Expenses
                    .child(
                        div()
                            .id("home-summary-expenses-card")
                            .min_w_0()
                            .p(px(14.0))
                            .rounded(theme.radius_lg())
                            .bg(card_bg)
                            .border_1()
                            .border_color(card_border)
                            .cursor_pointer()
                            .hover(move |s| s.bg(card_hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_money_cashflow_filtered_tab(
                                    MoneyCashflowFilter::Expense,
                                    cx,
                                );
                            }))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_muted)
                                    .child(data.expenses_label.clone()),
                            )
                            .child(render_rwf_inline(
                                &expenses_display,
                                18.0,
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            )),
                    )
                    // Right: Income
                    .child(
                        div()
                            .id("home-summary-income-card")
                            .min_w_0()
                            .p(px(14.0))
                            .rounded(theme.radius_lg())
                            .bg(card_bg)
                            .border_1()
                            .border_color(card_border)
                            .cursor_pointer()
                            .hover(move |s| s.bg(card_hover))
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.open_money_cashflow_filtered_tab(
                                    MoneyCashflowFilter::Income,
                                    cx,
                                );
                            }))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_muted)
                                    .child(data.income_label.clone()),
                            )
                            .child(render_rwf_inline(
                                &income_display,
                                18.0,
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            )),
                    ),
            )
            // 3. 4-Button Quick Actions Row (Expense, Income, Handover/Savings, Reports)
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(4)
                    .gap(px(8.0))
                    .child(render_quick_action_tile(
                        "home-qa-expense",
                        AppIcon::Expense,
                        t(locale, |m| m.transactions.expense),
                        true,
                        theme,
                        &surface,
                        cx.listener(|this, _, window, cx| {
                            this.open_money_entry(QuickEntryMode::Expense, window, cx);
                        }),
                    ))
                    .child(render_quick_action_tile(
                        "home-qa-income",
                        AppIcon::Income,
                        t(locale, |m| m.transactions.income),
                        false,
                        theme,
                        &surface,
                        cx.listener(|this, _, window, cx| {
                            this.open_money_entry(QuickEntryMode::Income, window, cx);
                        }),
                    ))
                    .child(if is_family {
                        render_quick_action_tile(
                            "home-qa-handover",
                            AppIcon::Handover,
                            t(locale, |m| m.dashboard.quick_handover_short),
                            false,
                            theme,
                            &surface,
                            cx.listener(|this, _, window, cx| {
                                this.open_quick_handover(window, cx);
                            }),
                        )
                        .into_any_element()
                    } else {
                        render_quick_action_tile(
                            "home-qa-savings",
                            AppIcon::Projects,
                            t_dyn(locale, "dashboard.savings"),
                            false,
                            theme,
                            &surface,
                            cx.listener(|this, _, window, cx| {
                                this.open_modal(ActiveModal::AddPlan, window, cx);
                            }),
                        )
                        .into_any_element()
                    })
                    .child(render_quick_action_tile(
                        "home-qa-reports",
                        AppIcon::Reports,
                        t(locale, |m| m.nav.reports),
                        false,
                        theme,
                        &surface,
                        cx.listener(|this, _, _, cx| {
                            this.select_screen(Screen::Reports, cx);
                        }),
                    )),
            )
    }

    /// Renders a clean, grouped single-column Wallets card (Wealthsimple Accounts style)
    /// so every wallet name, custodian, and balance is immediately readable without horizontal scroll.
    pub fn render_wallets_card(
        wallets: &[WalletStripItem],
        is_family: bool,
        can_create_wallet: bool,
        hide_balances: bool,
        is_mobile: bool,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let title = if is_family {
            t(locale, |m| m.dashboard.custody_breakdown)
        } else {
            t_dyn(locale, "dashboard.my_wallets")
        };

        let list_body = if wallets.is_empty() {
            div()
                .w_full()
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .py(px(24.0))
                .px(px(16.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(8.0))
                .child(
                    div()
                        .text_sm()
                        .text_center()
                        .text_color(theme.text_muted)
                        .child(t_dyn(locale, "dashboard.no_wallets_yet")),
                )
                .into_any_element()
        } else if is_mobile {
            let total = wallets.len();
            let mut list_col = div()
                .w_full()
                .rounded(theme.radius_lg())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
                .overflow_hidden()
                .flex()
                .flex_col();

            for (idx, w) in wallets.iter().enumerate() {
                let is_last = idx + 1 == total;
                let row_hover = surface.tile_hover_bg;
                let bal_display = if hide_balances {
                    MASKED_AMOUNT.to_string()
                } else {
                    w.balance_text.clone()
                };
                let subtitle = if is_family {
                    format!("{} · {}", w.custodian_short_name, w.channel_upper)
                } else {
                    w.channel_upper.clone()
                };

                let wallet_id = w.id;
                let mut row = div()
                    .id(("home-wallet-row", idx))
                    .w_full()
                    .px(px(14.0))
                    .py(px(12.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(row_hover))
                    .on_click(cx.listener(move |this, _, _, cx| {
                        this.state.selected_wallet_id = Some(wallet_id);
                        cx.notify();
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0));

                if !is_last {
                    row = row.border_b_1().border_color(surface.divider);
                }

                let left_leading = if is_family {
                    Avatar::from_profile(
                        &w.custodian_name,
                        w.custodian_avatar_url.as_deref(),
                        AvatarSize::Sm,
                        theme,
                    )
                    .into_any_element()
                } else {
                    render_icon_well(
                        w.channel_icon,
                        IconSize::Sm,
                        surface.well_bg,
                        theme.text_primary,
                        34.0,
                        f32::from(theme.radius_md()),
                    )
                    .into_any_element()
                };

                list_col = list_col.child(
                    row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(left_leading)
                            .child(
                                div()
                                    .flex_1()
                                    .min_w_0()
                                    .flex()
                                    .flex_col()
                                    .gap(px(2.0))
                                    .child(
                                        div()
                                            .truncate()
                                            .text_sm()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_primary)
                                            .child(w.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(subtitle),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .items_center()
                            .child(render_rwf_inline(
                                &bal_display,
                                14.0,
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            )),
                    ),
                );
            }
            list_col.into_any_element()
        } else {
            // Desktop: 2-column grid of clean wallet cards
            div()
                .w_full()
                .grid()
                .grid_cols(2)
                .gap(px(10.0))
                .children(wallets.iter().enumerate().map(|(idx, w)| {
                    let row_hover = surface.tile_hover_bg;
                    let bal_display = if hide_balances {
                        MASKED_AMOUNT.to_string()
                    } else {
                        w.balance_text.clone()
                    };
                    let subtitle = if is_family {
                        format!("{} · {}", w.custodian_short_name, w.channel_upper)
                    } else {
                        w.channel_upper.clone()
                    };

                    let left_leading = if is_family {
                        Avatar::from_profile(
                            &w.custodian_name,
                            w.custodian_avatar_url.as_deref(),
                            AvatarSize::Sm,
                            theme,
                        )
                        .into_any_element()
                    } else {
                        render_icon_well(
                            w.channel_icon,
                            IconSize::Sm,
                            surface.well_bg,
                            theme.text_primary,
                            34.0,
                            f32::from(theme.radius_md()),
                        )
                        .into_any_element()
                    };

                    let wallet_id = w.id;
                    div()
                        .id(("home-wallet-card", idx))
                        .min_w_0()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.card_bg)
                        .border_1()
                        .border_color(surface.card_border)
                        .cursor_pointer()
                        .hover(move |s| s.bg(row_hover))
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.state.selected_wallet_id = Some(wallet_id);
                            cx.notify();
                        }))
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .gap(px(12.0))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(10.0))
                                .child(left_leading)
                                .child(
                                    div()
                                        .flex_1()
                                        .min_w_0()
                                        .flex()
                                        .flex_col()
                                        .gap(px(2.0))
                                        .child(
                                            div()
                                                .truncate()
                                                .text_sm()
                                                .font_weight(FontWeight::SEMIBOLD)
                                                .text_color(theme.text_primary)
                                                .child(w.name.clone()),
                                        )
                                        .child(
                                            div()
                                                .truncate()
                                                .text_xs()
                                                .text_color(theme.text_muted)
                                                .child(subtitle),
                                        ),
                                ),
                        )
                        .child(div().flex_shrink_0().flex().items_center().child(
                            render_rwf_inline(
                                &bal_display,
                                14.0,
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            ),
                        ))
                }))
                .into_any_element()
        };

        div()
            .id("home-wallets-section")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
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
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(title),
                    )
                    .children(can_create_wallet.then(|| {
                        Button::new("home-add-wallet-btn")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Xs)
                            .icon_start(AppIcon::Add)
                            .label(t(locale, |m| m.wallets.add_wallet))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_modal(ActiveModal::AddWallet, window, cx);
                            }))
                    })),
            )
            .child(list_body)
    }
}

fn render_quick_action_tile(
    id: &'static str,
    icon: AppIcon,
    label: String,
    highlighted: bool,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let box_bg = if highlighted {
        theme.accent_primary
    } else {
        surface.card_bg
    };
    let box_hover = if highlighted {
        theme.primary_hover
    } else {
        surface.tile_hover_bg
    };
    let icon_color = if highlighted {
        gpui_kit::white()
    } else {
        theme.text_primary
    };

    div()
        .id(id)
        .min_w_0()
        .cursor_pointer()
        .on_click(on_click)
        .flex()
        .flex_col()
        .items_center()
        .gap(px(6.0))
        .child(
            div()
                .w_full()
                .h(px(48.0))
                .rounded(theme.radius_lg())
                .bg(box_bg)
                .border_1()
                .border_color(if highlighted {
                    theme.accent_primary
                } else {
                    surface.card_border
                })
                .hover(move |s| s.bg(box_hover))
                .flex()
                .items_center()
                .justify_center()
                .child(
                    svg()
                        .path(icon.asset_path())
                        .size(px(IconSize::Md.px()))
                        .text_color(icon_color),
                ),
        )
        .child(
            div()
                .w_full()
                .truncate()
                .text_center()
                .text_size(px(11.5))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_secondary)
                .child(label),
        )
}
