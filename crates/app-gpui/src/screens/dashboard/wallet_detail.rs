//! Full-page Wallet Detail view (`DashboardScreen` sub-view when `selected_wallet_id` is `Some`).

use gpui_kit::{
    ColorSpace, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, svg,
};
use rust_decimal::Decimal;
use umuryango_core_domain::models::{TransactionType, WalletChannel};
use umuryango_i18n::{t, t_dyn};
use uuid::Uuid;

use super::metrics::{DESKTOP_SIDEBAR_WIDTH_PX, DashboardLayoutTier};
use crate::RootView;
use crate::common::currencies::{format_display_money, format_display_signed_money};
use crate::common::{
    Avatar, AvatarSize, Badge, BadgeVariant, Button, ButtonSize, ButtonVariant, ScrollArea,
    ScrollbarMode,
};
use crate::components::dashboard::surface::{
    DashboardSurface, render_icon_well, render_rwf_inline,
};
use crate::components::icon::{AppIcon, IconSize};
use crate::components::quick_entry::QuickEntryMode;
use crate::hooks::use_mobile::viewport_width;
use crate::state::{ActiveModal, AppState};
use crate::theme::SemanticTheme;

const MASKED_AMOUNT: &str = "••••••";

pub struct WalletDetailView;

impl WalletDetailView {
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        wallet_id: Uuid,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let surface = DashboardSurface::from_theme(theme);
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
        let gap = px(if is_mobile { 16.0 } else { 18.0 });

        let Some(wallet) = state.wallets.iter().find(|w| w.id == wallet_id) else {
            return div()
                .id(id)
                .flex_1()
                .w_full()
                .h_full()
                .bg(theme.bg_canvas)
                .p(pad)
                .flex()
                .flex_col()
                .gap(px(16.0))
                .child(
                    Button::new("wallet-detail-notfound-back")
                        .variant(ButtonVariant::Ghost)
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::ArrowLeft)
                        .label(t(locale, |m| m.common.back))
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.selected_wallet_id = None;
                            cx.notify();
                        })),
                )
                .child(
                    div()
                        .text_sm()
                        .text_color(theme.text_muted)
                        .child(t(locale, |m| m.common.no_results)),
                )
                .into_any_element();
        };

        let is_family = state.active_scope.is_family();
        let can_manage = state.can_create_wallet();
        let hidden = state.hide_balances;
        let channel_label = match wallet.channel {
            WalletChannel::Bank => t(locale, |m| m.wallets.channel_bank),
            WalletChannel::MobileMoney => t(locale, |m| m.wallets.channel_momo),
            WalletChannel::CashInHand => t(locale, |m| m.wallets.channel_cash),
        };
        let channel_icon = match wallet.channel {
            WalletChannel::Bank => AppIcon::Bank,
            WalletChannel::MobileMoney => AppIcon::MobileMoney,
            WalletChannel::CashInHand => AppIcon::Cash,
        };
        let custodian = state
            .custodian_name_for_wallet(wallet)
            .unwrap_or_else(|| t(locale, |m| m.wallets.unassigned_custodian));
        let custodian_avatar = wallet
            .custodian_id
            .and_then(|cid| state.family_members.iter().find(|m| m.user_id == cid))
            .and_then(|m| m.avatar_url.clone());

        let balance_str = if hidden {
            MASKED_AMOUNT.to_string()
        } else {
            format_display_money(
                wallet.balance,
                &state.display_currency,
                state.currency_rate_from_rwf,
            )
        };

        let mut wallet_txs: Vec<_> = state
            .transactions
            .iter()
            .filter(|t| {
                t.source_wallet_id == wallet_id || t.destination_wallet_id == Some(wallet_id)
            })
            .collect();
        wallet_txs.sort_by(|a, b| b.tx_date.cmp(&a.tx_date));

        let mut total_in = Decimal::ZERO;
        let mut total_out = Decimal::ZERO;

        for tx in &wallet_txs {
            match tx.tx_type {
                TransactionType::Income if tx.source_wallet_id == wallet_id => {
                    total_in += tx.amount;
                }
                TransactionType::Expense if tx.source_wallet_id == wallet_id => {
                    total_out += tx.amount;
                }
                TransactionType::Handover => {
                    if tx.destination_wallet_id == Some(wallet_id) {
                        total_in += tx.amount;
                    } else if tx.source_wallet_id == wallet_id {
                        total_out += tx.amount;
                    }
                }
                _ => {}
            }
        }

        let in_str = if hidden {
            MASKED_AMOUNT.to_string()
        } else {
            format_display_money(
                total_in,
                &state.display_currency,
                state.currency_rate_from_rwf,
            )
        };
        let out_str = if hidden {
            MASKED_AMOUNT.to_string()
        } else {
            format_display_money(
                total_out,
                &state.display_currency,
                state.currency_rate_from_rwf,
            )
        };
        let tx_count = wallet_txs.len();

        let mut list_col = div()
            .w_full()
            .rounded(theme.radius_lg())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .overflow_hidden()
            .flex()
            .flex_col();

        if wallet_txs.is_empty() {
            list_col = list_col.child(
                div()
                    .w_full()
                    .py(px(28.0))
                    .px(px(16.0))
                    .text_sm()
                    .text_center()
                    .text_color(theme.text_muted)
                    .child(t_dyn(locale, "transactions.empty")),
            );
        } else {
            for (idx, tx) in wallet_txs.into_iter().enumerate() {
                let tx_id = tx.id;
                let is_inflow = tx.tx_type == TransactionType::Income
                    || (tx.tx_type == TransactionType::Handover
                        && tx.destination_wallet_id == Some(wallet_id));
                let sign_type = if is_inflow {
                    TransactionType::Income
                } else {
                    TransactionType::Expense
                };
                let amt_str = if hidden {
                    MASKED_AMOUNT.to_string()
                } else {
                    format_display_signed_money(
                        sign_type,
                        tx.amount,
                        &state.display_currency,
                        state.currency_rate_from_rwf,
                    )
                };
                let (amt_color, icon_bg, icon_fg, tx_icon) =
                    if tx.tx_type == TransactionType::Handover {
                        let fg = if surface.is_dark {
                            theme.accent_secondary
                        } else {
                            theme.accent_primary
                        };
                        (fg, surface.tonal_bg, fg, AppIcon::Handover)
                    } else if is_inflow {
                        (
                            surface.emerald,
                            surface.emerald_tint,
                            surface.emerald,
                            AppIcon::Income,
                        )
                    } else {
                        (
                            surface.coral,
                            surface.coral_tint,
                            surface.coral,
                            AppIcon::Expense,
                        )
                    };

                let title = tx
                    .description
                    .as_deref()
                    .map(str::trim)
                    .filter(|s| !s.is_empty())
                    .map(str::to_string)
                    .unwrap_or_else(|| {
                        if tx.category.trim().is_empty() {
                            t(locale, |m| m.transactions.general)
                        } else {
                            tx.category.clone()
                        }
                    });
                let actor = state
                    .actor_name(tx.authorized_by)
                    .unwrap_or_else(|| t(locale, |m| m.wallets.unassigned_custodian));
                let date_str = tx.tx_date.format("%b %d, %Y").to_string();
                let cat_str = if tx.tx_type == TransactionType::Handover {
                    t(locale, |m| m.transactions.handover)
                } else if tx.category.trim().is_empty() {
                    t(locale, |m| m.transactions.general)
                } else {
                    tx.category.clone()
                };

                let row_hover = surface.tile_hover_bg;
                let mut row = div()
                    .id(("wallet-detail-tx", idx))
                    .w_full()
                    .px(px(14.0))
                    .py(px(11.0))
                    .cursor_pointer()
                    .hover(move |s| s.bg(row_hover))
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
                    .gap(px(12.0));

                if idx + 1 < tx_count {
                    row = row.border_b_1().border_color(surface.divider);
                }

                list_col = list_col.child(
                    row.child(
                        div()
                            .flex_1()
                            .min_w_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(render_icon_well(
                                tx_icon,
                                IconSize::Sm,
                                icon_bg,
                                icon_fg,
                                34.0,
                                17.0,
                            ))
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
                                            .child(title),
                                    )
                                    .child(
                                        div()
                                            .truncate()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(format!("{cat_str} · {date_str} · {actor}")),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .text_color(amt_color)
                            .child(amt_str),
                    ),
                );
            }
        }

        let body = div()
            .w_full()
            .max_w(px(1100.0))
            .flex()
            .flex_col()
            .gap(gap)
            // 1. Desktop Top Navigation Bar (on mobile, Navbar::render_mobile handles this)
            .children((!is_mobile).then(|| {
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(10.0))
                    .child(
                        div()
                            .id("wallet-detail-back-nav")
                            .flex_1()
                            .min_w_0()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.state.selected_wallet_id = None;
                                cx.notify();
                            }))
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .size(px(32.0))
                                    .flex_shrink_0()
                                    .rounded_full()
                                    .bg(surface.tonal_bg)
                                    .hover(move |s| s.bg(surface.tonal_hover_bg))
                                    .flex()
                                    .items_center()
                                    .justify_center()
                                    .child(
                                        svg()
                                            .path(AppIcon::ArrowLeft.asset_path())
                                            .size(px(IconSize::Sm.px()))
                                            .text_color(theme.text_primary),
                                    ),
                            )
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(wallet.name.clone()),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .children((!wallet.is_active).then(|| {
                                Badge::new(t_dyn(locale, "wallets.inactive_badge"))
                                    .variant(BadgeVariant::Destructive)
                                    .theme(theme)
                            }))
                            .children(can_manage.then(|| {
                                Button::new("wallet-detail-edit-btn")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Xs)
                                    .icon_start(AppIcon::Settings)
                                    .label(t(locale, |m| m.wallets.edit_wallet))
                                    .theme(theme)
                                    .on_click(cx.listener(move |this, _, window, cx| {
                                        this.open_modal(
                                            ActiveModal::EditWallet { wallet_id },
                                            window,
                                            cx,
                                        );
                                    }))
                            })),
                    )
            }))
            // 2. Centered Wallet Hero (Wealthsimple / Home style)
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
                                &balance_str,
                                if is_mobile { 34.0 } else { 38.0 },
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            ))
                            .child(
                                div()
                                    .id("wallet-detail-eye-toggle")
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
                    // Centered Custodian & Channel Pill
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
                            .child(if is_family {
                                Avatar::from_profile(
                                    &custodian,
                                    custodian_avatar.as_deref(),
                                    AvatarSize::Sm,
                                    theme,
                                )
                                .into_any_element()
                            } else {
                                svg()
                                    .path(channel_icon.asset_path())
                                    .size(px(IconSize::Xs.px()))
                                    .text_color(theme.accent_primary)
                                    .into_any_element()
                            })
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_secondary)
                                    .child(if is_family {
                                        format!("{channel_label} · {custodian}")
                                    } else {
                                        channel_label.clone()
                                    }),
                            ),
                    ),
            )
            // 3. 2-Column Summary Cards (Expenses | Income)
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap(px(10.0))
                    .child(
                        div()
                            .min_w_0()
                            .p(px(14.0))
                            .rounded(theme.radius_lg())
                            .bg(surface.card_bg)
                            .border_1()
                            .border_color(surface.card_border)
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_muted)
                                    .child(t(locale, |m| m.transactions.expense)),
                            )
                            .child(render_rwf_inline(
                                &out_str,
                                18.0,
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            )),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .p(px(14.0))
                            .rounded(theme.radius_lg())
                            .bg(surface.card_bg)
                            .border_1()
                            .border_color(surface.card_border)
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::MEDIUM)
                                    .text_color(theme.text_muted)
                                    .child(t(locale, |m| m.transactions.income)),
                            )
                            .child(render_rwf_inline(
                                &in_str,
                                18.0,
                                FontWeight::BOLD,
                                theme.text_primary,
                                theme.text_muted,
                            )),
                    ),
            )
            // 4. Quick Actions Row (HomeHero tile style)
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(if is_family { 3 } else { 2 })
                    .gap(px(8.0))
                    .child(render_quick_action_tile(
                        "wallet-detail-add-expense",
                        AppIcon::Expense,
                        t(locale, |m| m.transactions.expense),
                        true,
                        theme,
                        &surface,
                        cx.listener(move |this, _, window, cx| {
                            this.open_money_entry(QuickEntryMode::Expense, window, cx);
                            this.quick_entry_form.source_wallet_id = Some(wallet_id);
                            cx.notify();
                        }),
                    ))
                    .child(render_quick_action_tile(
                        "wallet-detail-add-income",
                        AppIcon::Income,
                        t(locale, |m| m.transactions.income),
                        false,
                        theme,
                        &surface,
                        cx.listener(move |this, _, window, cx| {
                            this.open_money_entry(QuickEntryMode::Income, window, cx);
                            this.quick_entry_form.source_wallet_id = Some(wallet_id);
                            cx.notify();
                        }),
                    ))
                    .children(is_family.then(|| {
                        render_quick_action_tile(
                            "wallet-detail-handover",
                            AppIcon::Handover,
                            t(locale, |m| m.dashboard.quick_handover_short),
                            false,
                            theme,
                            &surface,
                            cx.listener(move |this, _, window, cx| {
                                this.open_quick_handover(window, cx);
                                this.quick_entry_form.source_wallet_id = Some(wallet_id);
                                cx.notify();
                            }),
                        )
                    })),
            )
            // 5. Activity Section
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(t(locale, |m| m.dashboard.recent_transactions_title)),
                    )
                    .child(list_col),
            );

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
                ScrollArea::new("wallet-detail-scroll-area")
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
                    .child(div().w_full().flex().flex_col().items_center().child(body)),
            )
            .into_any_element()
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
