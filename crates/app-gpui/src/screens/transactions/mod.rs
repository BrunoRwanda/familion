//! Unified Money page (`Screen::Transactions`) with a distinct, compact Hub
//! organized by Cash Flow, Commitments (`Loans & Debts`, `Handovers`, `Recurring`),
//! and Savings & Goals — opening dedicated sub-pages with zero nested tabs.

pub mod cashflow_tab;
pub mod categories;
pub mod commit_tab;
pub mod inputs;
pub mod loan_detail;
pub mod metrics;
pub mod overview_tab;
pub mod recurring_detail;
pub mod recurring_metrics;
pub mod recurring_tab;
pub mod savings_tab;

use chrono::Utc;
use gpui_kit::{
    ColorSpace, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px, svg,
};
use umuryango_i18n::{Locale, t};

use crate::RootView;
use crate::common::{Button, ButtonSize, ButtonVariant, ScrollArea, ScrollbarMode};
use crate::components::dashboard::WeeklyCashflowCard;
use crate::components::dashboard::surface::{DashboardSurface, render_icon_well};
use crate::components::icon::{AppIcon, IconSize};
use crate::components::money::{MoneyCategoryInputs, PeriodDropdown};
use crate::components::quick_entry::QuickEntryMode;
use crate::hooks::use_mobile::viewport_width;
use crate::screens::dashboard::formatters::{DESKTOP_SIDEBAR_WIDTH_PX, DashboardLayoutTier};
use crate::state::{AppState, CashFlowSubTab, CommitSubTab, MoneyCashflowFilter, MoneyTab};
use crate::theme::SemanticTheme;

use self::cashflow_tab::render_cashflow_tab;
use self::commit_tab::render_commit_tab;
use self::inputs::MoneyScreenInputs;
use self::metrics::MoneyPageSnapshot;
use self::recurring_detail::RecurringDetailView;
use self::savings_tab::render_savings_tab;

pub struct TransactionsScreen;

impl TransactionsScreen {
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        inputs: &MoneyScreenInputs,
        category_inputs: &MoneyCategoryInputs,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        if let Some(loan_id) = state.selected_loan_id {
            return loan_detail::LoanDetailView::render(
                "screen-loan-detail",
                state,
                loan_id,
                theme,
                window,
                cx,
            )
            .into_any_element();
        }
        if let Some(rule_id) = state.selected_recurring_rule_id {
            return RecurringDetailView::render(
                "screen-recurring-detail",
                state,
                rule_id,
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
        let gap = px(if is_mobile { 16.0 } else { 18.0 });
        let snap = MoneyPageSnapshot::compute(state, Utc::now());

        let mut content = div().w_full().max_w(px(1100.0)).flex().flex_col().gap(gap);

        if state.money_tab == MoneyTab::Overview {
            if !is_mobile {
                content = content.child(Self::render_desktop_header(state, &snap, theme, cx));
            }
            content = content.child(Self::render_money_hub(state, &snap, is_mobile, theme, cx));
        } else {
            if !is_mobile {
                content = content.child(Self::render_desktop_subpage_header(state, theme, cx));
            }
            let subpage = match state.money_tab {
                MoneyTab::CashFlow => {
                    render_cashflow_tab(&snap, state, inputs, category_inputs, is_mobile, theme, cx)
                        .into_any_element()
                }
                MoneyTab::Commit => {
                    render_commit_tab(&snap, state, inputs, is_mobile, theme, cx).into_any_element()
                }
                MoneyTab::Savings => {
                    render_savings_tab(&snap, state, is_mobile, theme, cx).into_any_element()
                }
                MoneyTab::Overview => unreachable!(),
            };
            content = content.child(subpage);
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
                ScrollArea::new("money-scroll-area")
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

    fn render_money_hub(
        state: &AppState,
        snap: &MoneyPageSnapshot,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let surface = DashboardSurface::from_theme(theme);

        let cashflow_sub = t(locale, |m| m.dashboard.weekly_cash_flow_sub)
            .replace("{month}", &snap.cashflow_month_name);
        let weekly_chart = WeeklyCashflowCard::render(
            &t(locale, |m| m.dashboard.income_vs_expense_title),
            &cashflow_sub,
            &t(locale, |m| m.dashboard.legend_in),
            &t(locale, |m| m.dashboard.legend_out),
            &snap.cashflow_y_ticks,
            &snap.cashflow_bars,
            is_mobile,
            theme,
        );

        let cashflow_summary = format!(
            "{} {}",
            snap.cashflow_rows.len(),
            t(locale, |m| m.transactions.title)
        );

        // 1. Cash Flow Section (2-column grid: Cash Flow | Categories)
        let cashflow_section = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(section_label(
                t(locale, |m| m.money_page.tab_cashflow),
                theme,
            ))
            .child(
                div()
                    .w_full()
                    .grid()
                    .grid_cols(2)
                    .gap(px(10.0))
                    .child(render_hub_grid_card(
                        "money-hub-cashflow",
                        AppIcon::Transactions,
                        t(locale, |m| m.money_page.subtab_cashflow),
                        cashflow_summary,
                        surface.emerald_tint,
                        surface.emerald,
                        theme,
                        &surface,
                        cx.listener(|this, _, _, cx| {
                            this.open_money_cashflow_filtered_tab(MoneyCashflowFilter::All, cx);
                        }),
                    ))
                    .child(render_hub_grid_card(
                        "money-hub-categories",
                        AppIcon::Filter,
                        t(locale, |m| m.money_page.subtab_categories),
                        t(locale, |m| m.money_page.manage_categories_btn),
                        surface.tonal_bg,
                        theme.accent_primary,
                        theme,
                        &surface,
                        cx.listener(|this, _, _, cx| {
                            this.open_money_categories_tab(cx);
                        }),
                    )),
            );

        // 2. Commitments Section (Loans & Debts, Handovers, Recurring)
        let mut commit_list = div()
            .w_full()
            .rounded(theme.radius_lg())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .overflow_hidden()
            .flex()
            .flex_col()
            .child(render_hub_nav_row(
                "money-hub-loans",
                AppIcon::Loans,
                t(locale, |m| m.money_page.subtab_loans),
                snap.commit_loans.len().to_string(),
                surface.coral_tint,
                surface.coral,
                true,
                theme,
                &surface,
                cx.listener(|this, _, _, cx| {
                    this.set_money_tab(MoneyTab::Commit, cx);
                    this.set_commit_sub_tab(CommitSubTab::Loans, cx);
                }),
            ));

        if snap.is_family {
            commit_list = commit_list.child(render_hub_nav_row(
                "money-hub-handovers",
                AppIcon::Handover,
                t(locale, |m| m.money_page.subtab_handovers),
                format!(
                    "{} · {}",
                    snap.commit_handovers.len(),
                    snap.handovers_total_text
                ),
                surface.tonal_bg,
                if surface.is_dark {
                    theme.accent_secondary
                } else {
                    theme.accent_primary
                },
                true,
                theme,
                &surface,
                cx.listener(|this, _, _, cx| {
                    this.open_money_handovers_tab(cx);
                }),
            ));
        }

        commit_list = commit_list.child(render_hub_nav_row(
            "money-hub-recurring",
            AppIcon::SyncPending,
            t(locale, |m| m.money_page.subtab_recurring),
            snap.recurring_items.len().to_string(),
            surface.tonal_bg,
            theme.accent_primary,
            false,
            theme,
            &surface,
            cx.listener(|this, _, _, cx| {
                this.set_money_tab(MoneyTab::Commit, cx);
                this.set_commit_sub_tab(CommitSubTab::Recurring, cx);
            }),
        ));

        let commit_section = div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(section_label(t(locale, |m| m.money_page.tab_commit), theme))
            .child(commit_list);

        // 3. Savings & Goals Section
        let savings_card = div()
            .w_full()
            .rounded(theme.radius_lg())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .overflow_hidden()
            .child(render_hub_nav_row(
                "money-hub-savings",
                AppIcon::FuturePlans,
                t(locale, |m| m.money_page.tab_savings),
                snap.savings_goals.len().to_string(),
                surface.emerald_tint,
                surface.emerald,
                false,
                theme,
                &surface,
                cx.listener(|this, _, _, cx| {
                    this.open_money_savings_tab(cx);
                }),
            ));

        div()
            .w_full()
            .flex()
            .flex_col()
            .gap(px(if is_mobile { 16.0 } else { 18.0 }))
            .child(cashflow_section)
            .child(commit_section)
            .child(savings_card)
            .child(weekly_chart)
    }

    fn render_desktop_header(
        state: &AppState,
        snap: &MoneyPageSnapshot,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let page_title = if snap.is_family {
            t(locale, |m| m.money_page.family_title)
        } else {
            t(locale, |m| m.money_page.personal_title)
        };
        let page_subtitle = if snap.is_family {
            t(locale, |m| m.money_page.family_subtitle)
        } else {
            t(locale, |m| m.money_page.personal_subtitle)
        };

        div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .justify_between()
            .items_center()
            .gap(px(12.0))
            .child(
                div()
                    .flex()
                    .flex_col()
                    .gap(px(2.0))
                    .child(
                        div()
                            .text_xl()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(page_title),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(page_subtitle),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_wrap()
                    .items_center()
                    .gap(px(8.0))
                    .child(PeriodDropdown::render(
                        "money-desktop-period",
                        state,
                        true,
                        theme,
                        cx,
                    ))
                    .child(
                        Button::new("money-desktop-add-income")
                            .outline()
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::Income)
                            .label(t(locale, |m| m.money_page.add_income_btn))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_money_entry(QuickEntryMode::Income, window, cx);
                            })),
                    )
                    .child(
                        Button::new("money-desktop-log-expense")
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::Add)
                            .label(t(locale, |m| m.money_page.log_expense_btn))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, window, cx| {
                                this.open_money_entry(QuickEntryMode::Expense, window, cx);
                            })),
                    ),
            )
    }

    fn render_desktop_subpage_header(
        state: &AppState,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let title = subpage_title(state, locale);
        let show_period = state.money_tab == MoneyTab::CashFlow
            && state.cashflow_sub_tab == CashFlowSubTab::CashFlow;

        div()
            .w_full()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .id("money-subpage-back-btn")
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.select_screen(crate::state::Screen::Dashboard, cx);
                    }))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(
                        div()
                            .size(px(32.0))
                            .rounded_full()
                            .bg(theme.bg_surface)
                            .border_1()
                            .border_color(theme.border_subtle)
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
                            .text_lg()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(title),
                    ),
            )
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .children(show_period.then(|| {
                        PeriodDropdown::render(
                            "money-subpage-desktop-period",
                            state,
                            true,
                            theme,
                            cx,
                        )
                    }))
                    .children(
                        (state.money_tab == MoneyTab::CashFlow
                            && state.cashflow_sub_tab == CashFlowSubTab::CashFlow)
                            .then(|| {
                                Button::new("money-subpage-categories-btn")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .icon_start(AppIcon::Filter)
                                    .label(t(locale, |m| m.money_page.subtab_categories))
                                    .theme(theme)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.open_money_categories_tab(cx);
                                    }))
                            }),
                    ),
            )
    }
}

fn section_label(label: String, theme: &SemanticTheme) -> impl IntoElement {
    div()
        .text_xs()
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(theme.text_muted)
        .child(label.to_uppercase())
}

fn subpage_title(state: &AppState, locale: Locale) -> String {
    match state.money_tab {
        MoneyTab::Overview => t(locale, |m| m.nav.money),
        MoneyTab::CashFlow => match state.cashflow_sub_tab {
            CashFlowSubTab::CashFlow => t(locale, |m| m.money_page.subtab_cashflow),
            CashFlowSubTab::Categories => t(locale, |m| m.money_page.subtab_categories),
        },
        MoneyTab::Commit => match state.commit_sub_tab {
            CommitSubTab::Loans => t(locale, |m| m.money_page.subtab_loans),
            CommitSubTab::Handovers => t(locale, |m| m.money_page.subtab_handovers),
            CommitSubTab::Recurring => t(locale, |m| m.money_page.subtab_recurring),
        },
        MoneyTab::Savings => t(locale, |m| m.money_page.tab_savings),
    }
}

fn render_hub_grid_card(
    id: &'static str,
    icon: AppIcon,
    title: String,
    subtitle: String,
    icon_bg: gpui_kit::Hsla,
    icon_fg: gpui_kit::Hsla,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let card_hover = surface.tile_hover_bg;
    div()
        .id(id)
        .min_w_0()
        .p(px(14.0))
        .rounded(theme.radius_lg())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .cursor_pointer()
        .hover(move |s| s.bg(card_hover))
        .on_click(on_click)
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
                .child(render_icon_well(
                    icon,
                    IconSize::Sm,
                    icon_bg,
                    icon_fg,
                    34.0,
                    10.0,
                ))
                .child(
                    svg()
                        .path(AppIcon::ChevronRight.asset_path())
                        .size(px(IconSize::Xs.px()))
                        .text_color(theme.text_muted),
                ),
        )
        .child(
            div()
                .min_w_0()
                .flex()
                .flex_col()
                .gap(px(2.0))
                .child(
                    div()
                        .truncate()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(title),
                )
                .child(
                    div()
                        .truncate()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(subtitle),
                ),
        )
}

fn render_hub_nav_row(
    id: &'static str,
    icon: AppIcon,
    title: String,
    subtitle: String,
    icon_bg: gpui_kit::Hsla,
    icon_fg: gpui_kit::Hsla,
    show_divider: bool,
    theme: &SemanticTheme,
    surface: &DashboardSurface,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let row_hover = surface.tile_hover_bg;
    let mut row = div()
        .id(id)
        .w_full()
        .px(px(14.0))
        .py(px(12.0))
        .cursor_pointer()
        .hover(move |s| s.bg(row_hover))
        .on_click(on_click)
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(12.0));

    if show_divider {
        row = row.border_b_1().border_color(surface.divider);
    }

    row.child(
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(12.0))
            .child(render_icon_well(
                icon,
                IconSize::Sm,
                icon_bg,
                icon_fg,
                36.0,
                10.0,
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
                            .child(subtitle),
                    ),
            ),
    )
    .child(
        svg()
            .path(AppIcon::ChevronRight.asset_path())
            .size(px(IconSize::Sm.px()))
            .text_color(theme.text_muted),
    )
}
