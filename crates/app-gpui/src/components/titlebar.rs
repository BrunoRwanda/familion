//! Unified 48px desktop titlebar & workspace header for Familion.
//!
//! Combines window controls, brand/app menu, sidebar toggle, navigation history,
//! command search, workspace breadcrumb, sync status, notifications, page actions,
//! and quick handover into a single flat bar aligned with the sidebar.

use gpui_kit::{
    ClickEvent, Context, ElementId, FontWeight, InteractiveElement, IntoElement, MouseButton,
    ParentElement, StatefulInteractiveElement, Styled, Window, WindowControlArea, div, px,
};
use umuryango_core_domain::SyncStatus;
use umuryango_core_domain::models::FamilyRole;
use umuryango_i18n::{Locale, t, t_dyn};

use crate::RootView;
use crate::common::tooltip::{TooltipContent, TooltipSide};
use crate::common::{
    DropdownMenu, DropdownMenuContent, DropdownMenuGroup, DropdownMenuItem, DropdownMenuSeparator,
    DropdownMenuTrigger, PopoverAlign, PopoverSide, PresetRadius,
};
use crate::components::icon::{
    AppIcon, BrandMark, IconSize, IconTone, app_icon, brand_mark, locale_flag,
};
use crate::components::lang_toggle::LangToggle;
use crate::components::navbar::{Navbar, build_workspace_menu_content};
use crate::components::quick_entry::QuickEntryMode;
use crate::state::{ActiveModal, AppState, Screen, SettingsSubpage};
use crate::theme::{SemanticTheme, ThemeMode};

/// Fixed height of the unified desktop titlebar in logical pixels.
pub const DESKTOP_TITLEBAR_HEIGHT: f32 = 48.0;

const WINDOW_CONTROL_WIDTH: f32 = 44.0;
const SIDEBAR_WIDTH_PX: f32 = 240.0;

/// Returns `true` on desktop targets where the custom integrated GPUI titlebar is rendered.
#[inline]
pub const fn is_desktop_titlebar_enabled() -> bool {
    cfg!(all(
        not(target_arch = "wasm32"),
        not(target_os = "android"),
        not(target_os = "ios")
    ))
}

pub struct TitleBar;

impl TitleBar {
    /// Slim titlebar used on public screens (Auth, Onboarding, Terms) or mobile-width desktop windows.
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        theme: &SemanticTheme,
        is_maximized: bool,
    ) -> impl IntoElement {
        let loc = state.locale;
        let (sync_color, sync_label) = resolve_sync_status(&state.sync_status, loc, theme);

        div()
            .id(id)
            .w_full()
            .h(px(DESKTOP_TITLEBAR_HEIGHT))
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .bg(theme.bg_canvas)
            .border_b_1()
            .border_color(theme.border_subtle)
            .font_family(theme.font_family)
            .text_color(theme.text_primary)
            .rounded_none()
            .child(
                div()
                    .id("titlebar-brand-drag")
                    .h_full()
                    .px(px(12.0))
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(8.0))
                    .flex_shrink_0()
                    .window_control_area(WindowControlArea::Drag)
                    .child(brand_mark(BrandMark::Logo, 18.0))
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(theme.text_primary)
                            .child(t(loc, |m| m.common.app_name)),
                    )
                    .child(render_sync_indicator(
                        "titlebar-public-sync",
                        &state.sync_status,
                        sync_color,
                        sync_label,
                        theme,
                    )),
            )
            .child(render_drag_spacer("titlebar-drag-spacer"))
            .child(render_window_controls(loc, theme, is_maximized))
    }

    /// Unified 48px desktop bar merging titlebar, app menu, history, search, breadcrumb,
    /// sync status, notifications, page actions, handover, and window controls.
    pub fn render_unified(
        id: impl Into<ElementId>,
        state: &AppState,
        theme: &SemanticTheme,
        is_maximized: bool,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let loc = state.locale;
        let (sync_color, sync_label) = resolve_sync_status(&state.sync_status, loc, theme);
        let hover_bg = soft_hover_bg(theme);

        let mut left_cluster = div()
            .h_full()
            .px(px(12.0))
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .child(render_app_menu(state, hover_bg, theme, cx))
            .child(render_bar_icon_btn(
                "titlebar-sidebar-toggle",
                AppIcon::PanelLeft,
                t(loc, |m| m.window.toggle_sidebar),
                true,
                hover_bg,
                theme,
                cx.listener(|this, _, _, cx| this.toggle_sidebar(cx)),
            ))
            .child(render_bar_icon_btn(
                "titlebar-nav-back",
                AppIcon::ArrowLeft,
                t(loc, |m| m.nav.go_back),
                state.can_go_back(),
                hover_bg,
                theme,
                cx.listener(|this, _, _, cx| this.navigate_back(cx)),
            ))
            .child(render_bar_icon_btn(
                "titlebar-nav-forward",
                AppIcon::ArrowRight,
                t(loc, |m| m.nav.go_forward),
                state.can_go_forward(),
                hover_bg,
                theme,
                cx.listener(|this, _, _, cx| this.navigate_forward(cx)),
            ));

        if state.sidebar_open {
            left_cluster = left_cluster.w(px(SIDEBAR_WIDTH_PX));
        }

        div()
            .id(id)
            .w_full()
            .h(px(DESKTOP_TITLEBAR_HEIGHT))
            .flex_shrink_0()
            .flex()
            .flex_row()
            .items_center()
            .bg(theme.bg_canvas)
            .border_b_1()
            .border_color(theme.border_subtle)
            .font_family(theme.font_family)
            .text_color(theme.text_primary)
            .rounded_none()
            .child(left_cluster)
            .child(render_breadcrumb(state, hover_bg, theme, cx))
            .child(render_drag_spacer("titlebar-drag-spacer"))
            .child(
                div()
                    .h_full()
                    .pr(px(8.0))
                    .flex_shrink_0()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(4.0))
                    .child(render_bar_icon_btn(
                        "titlebar-search-btn",
                        AppIcon::Search,
                        t(loc, |m| m.nav.search_shortcut),
                        true,
                        hover_bg,
                        theme,
                        cx.listener(|this, _, window, cx| this.open_command_palette(window, cx)),
                    ))
                    .child(render_sync_indicator(
                        "titlebar-sync-status",
                        &state.sync_status,
                        sync_color,
                        sync_label,
                        theme,
                    ))
                    .child(render_notifications_btn(state, hover_bg, theme, cx))
                    .child(render_page_actions_menu(state, hover_bg, theme, cx))
                    .children(
                        state
                            .active_scope
                            .is_family()
                            .then(|| render_handover_text_btn(loc, hover_bg, theme, cx)),
                    ),
            )
            .child(render_window_controls(loc, theme, is_maximized))
    }
}

fn soft_hover_bg(theme: &SemanticTheme) -> gpui_kit::Hsla {
    if theme.mode.is_dark() {
        gpui_kit::white().opacity(0.08)
    } else {
        theme.text_primary.opacity(0.06)
    }
}

fn resolve_sync_status(
    status: &SyncStatus,
    loc: Locale,
    theme: &SemanticTheme,
) -> (gpui_kit::Hsla, String) {
    match status {
        SyncStatus::Synced => (theme.income_color, t(loc, |m| m.common.synced)),
        SyncStatus::PendingSync(n) => (
            theme.accent_secondary,
            t(loc, |m| m.common.sync_pending).replace("{count}", &n.to_string()),
        ),
        SyncStatus::Offline => (theme.expense_color, t(loc, |m| m.common.offline)),
    }
}

fn render_drag_spacer(id: &'static str) -> impl IntoElement {
    let spacer = div()
        .id(id)
        .flex_1()
        .h_full()
        .window_control_area(WindowControlArea::Drag);

    #[cfg(not(target_os = "windows"))]
    let spacer = spacer.on_mouse_down(MouseButton::Left, |ev, window, _| {
        if ev.click_count == 2 {
            window.zoom_window();
        }
    });

    #[cfg(target_os = "windows")]
    let _ = MouseButton::Left;

    spacer
}

fn render_app_menu(
    state: &AppState,
    hover_bg: gpui_kit::Hsla,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let is_dark = state.theme_mode == ThemeMode::Dark;
    let next_loc = LangToggle::next_locale(loc);
    let tooltip_theme = theme.clone();
    let tip = t(loc, |m| m.nav.app_menu);

    let trigger = DropdownMenuTrigger::new("titlebar-app-menu-trigger").child(
        div()
            .id("titlebar-app-menu-btn")
            .h(px(30.0))
            .px(px(6.0))
            .rounded(theme.radius_md())
            .flex()
            .flex_row()
            .items_center()
            .gap(px(4.0))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .tooltip(move |window, cx| {
                TooltipContent::new(tip.clone())
                    .side(TooltipSide::Bottom)
                    .theme(&tooltip_theme)
                    .build(window, cx)
            })
            .child(brand_mark(BrandMark::Logo, 18.0))
            .child(app_icon(
                AppIcon::ChevronDown,
                IconSize::Xs,
                IconTone::Muted,
                theme,
            )),
    );

    let content = DropdownMenuContent::new()
        .side(PopoverSide::Bottom)
        .align(PopoverAlign::Start)
        .side_offset(6.0)
        .w(px(216.0))
        .theme(theme)
        .child(
            DropdownMenuGroup::new()
                .child(
                    DropdownMenuItem::new("titlebar-app-settings", t(loc, |m| m.nav.settings))
                        .icon(AppIcon::Settings)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_screen(Screen::Settings, cx);
                        })),
                )
                .child(
                    DropdownMenuItem::new("titlebar-app-lang", t(next_loc, |m| m.meta.name))
                        .icon(AppIcon::Language)
                        .child(
                            div()
                                .ml_auto()
                                .flex()
                                .items_center()
                                .child(locale_flag(next_loc, 14.0)),
                        )
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.toggle_locale(cx);
                        })),
                )
                .child(
                    DropdownMenuItem::new(
                        "titlebar-app-theme",
                        t_dyn(
                            loc,
                            if is_dark {
                                "common.light_mode"
                            } else {
                                "common.dark_mode"
                            },
                        ),
                    )
                    .icon(if is_dark { AppIcon::Sun } else { AppIcon::Moon })
                    .theme(theme)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.toggle_theme(cx);
                    })),
                )
                .child(
                    DropdownMenuItem::new("titlebar-app-about", t(loc, |m| m.nav.about_app))
                        .icon(AppIcon::Info)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.select_screen(Screen::Settings, cx);
                            this.open_settings_subpage(SettingsSubpage::About, cx);
                        })),
                ),
        )
        .child(DropdownMenuSeparator::new().theme(theme))
        .child(
            DropdownMenuItem::new("titlebar-app-logout", t(loc, |m| m.auth.logout))
                .icon(AppIcon::ArrowRight)
                .destructive()
                .theme(theme)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.handle_logout(window, cx);
                })),
        );

    DropdownMenu::new("titlebar-app-menu")
        .open(state.app_menu_open)
        .on_open_change(cx.listener(|this, next: &bool, _, cx| {
            this.state.app_menu_open = *next;
            cx.notify();
        }))
        .trigger(trigger)
        .content(content)
}

#[allow(clippy::too_many_arguments)]
fn render_bar_icon_btn(
    id: &'static str,
    icon: AppIcon,
    tooltip: String,
    enabled: bool,
    hover_bg: gpui_kit::Hsla,
    theme: &SemanticTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    let tooltip_theme = theme.clone();
    let mut btn = div()
        .id(id)
        .size(px(30.0))
        .rounded(theme.radius_md())
        .flex()
        .items_center()
        .justify_center()
        .tooltip(move |window, cx| {
            TooltipContent::new(tooltip.clone())
                .side(TooltipSide::Bottom)
                .theme(&tooltip_theme)
                .build(window, cx)
        })
        .child(app_icon(icon, IconSize::Md, IconTone::Muted, theme));

    if enabled {
        btn = btn
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .on_click(on_click);
    } else {
        btn = btn.opacity(0.35);
    }

    btn
}

fn render_breadcrumb(
    state: &AppState,
    hover_bg: gpui_kit::Hsla,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let family_title = Navbar::workspace_title(state);
    let page_title = state.current_screen.label(loc);
    let tip = t(loc, |m| m.nav.switch_workspace);
    let tooltip_theme = theme.clone();

    let trigger = DropdownMenuTrigger::new("titlebar-breadcrumb-ws-trigger").child(
        div()
            .id("titlebar-breadcrumb-ws-btn")
            .h(px(28.0))
            .px(px(8.0))
            .max_w(px(210.0))
            .rounded(theme.radius_md())
            .flex()
            .flex_row()
            .items_center()
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .tooltip(move |window, cx| {
                TooltipContent::new(tip.clone())
                    .side(TooltipSide::Bottom)
                    .theme(&tooltip_theme)
                    .build(window, cx)
            })
            .child(
                div()
                    .min_w_0()
                    .truncate()
                    .text_xs()
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_primary)
                    .child(family_title),
            ),
    );

    let ws_dropdown = DropdownMenu::new("titlebar-breadcrumb-ws-dropdown")
        .open(state.families_menu_open)
        .on_open_change(cx.listener(|this, next, _, cx| {
            this.set_families_menu_open(*next, cx);
        }))
        .trigger(trigger)
        .content(build_workspace_menu_content(
            state,
            PopoverAlign::Start,
            false,
            theme,
            cx,
        ));

    div()
        .pl(px(8.0))
        .flex_shrink_0()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(4.0))
        .child(ws_dropdown)
        .child(div().text_xs().text_color(theme.text_muted).child("/"))
        .child(
            div()
                .px(px(6.0))
                .max_w(px(180.0))
                .truncate()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(page_title),
        )
}

fn render_sync_indicator(
    id: &'static str,
    status: &SyncStatus,
    sync_color: gpui_kit::Hsla,
    sync_label: String,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let show_text = !matches!(status, SyncStatus::Synced);
    let tooltip_theme = theme.clone();
    let tip = sync_label.clone();

    div()
        .id(id)
        .h(px(28.0))
        .px(px(6.0))
        .rounded(theme.radius_md())
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .tooltip(move |window, cx| {
            TooltipContent::new(tip.clone())
                .side(TooltipSide::Bottom)
                .theme(&tooltip_theme)
                .build(window, cx)
        })
        .child(
            div()
                .id("titlebar-sync-dot")
                .size(px(7.0))
                .rounded(PresetRadius::FULL)
                .flex_shrink_0()
                .bg(sync_color),
        )
        .children(show_text.then(|| {
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(sync_label)
        }))
}

fn render_notifications_btn(
    state: &AppState,
    hover_bg: gpui_kit::Hsla,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let unread = state.total_unread_notifications_count();
    let is_active = state.current_screen == Screen::Notifications;
    let tip = t(state.locale, |m| m.nav.notifications);
    let tooltip_theme = theme.clone();

    let badge_text = if unread > 9 {
        Some("9+".to_string())
    } else if unread > 0 {
        Some(unread.to_string())
    } else {
        None
    };

    div()
        .id("titlebar-notifications-btn")
        .relative()
        .size(px(30.0))
        .rounded(theme.radius_md())
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .tooltip(move |window, cx| {
            TooltipContent::new(tip.clone())
                .side(TooltipSide::Bottom)
                .theme(&tooltip_theme)
                .build(window, cx)
        })
        .on_click(cx.listener(|this, _, _, cx| this.toggle_notifications(cx)))
        .child(app_icon(
            AppIcon::Bell,
            IconSize::Md,
            if is_active {
                IconTone::AccentPrimary
            } else {
                IconTone::Muted
            },
            theme,
        ))
        .children(badge_text.map(|txt| {
            div()
                .absolute()
                .top(px(2.0))
                .right(px(2.0))
                .min_w(px(14.0))
                .h(px(14.0))
                .px(px(3.0))
                .rounded(PresetRadius::FULL)
                .bg(theme.accent_primary)
                .flex()
                .items_center()
                .justify_center()
                .text_xs()
                .font_weight(FontWeight::BOLD)
                .text_color(if theme.mode.is_dark() {
                    gpui_kit::rgb(0x120D1E).into()
                } else {
                    gpui_kit::white()
                })
                .child(txt)
        }))
}

fn render_page_actions_menu(
    state: &AppState,
    hover_bg: gpui_kit::Hsla,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let tip = t(loc, |m| m.nav.page_actions);
    let tooltip_theme = theme.clone();
    let dot_color = theme.text_muted;

    let trigger = DropdownMenuTrigger::new("titlebar-page-actions-trigger").child(
        div()
            .id("titlebar-page-actions-btn")
            .size(px(30.0))
            .rounded(theme.radius_md())
            .flex()
            .flex_col()
            .items_center()
            .justify_center()
            .gap(px(2.5))
            .cursor_pointer()
            .hover(move |s| s.bg(hover_bg))
            .tooltip(move |window, cx| {
                TooltipContent::new(tip.clone())
                    .side(TooltipSide::Bottom)
                    .theme(&tooltip_theme)
                    .build(window, cx)
            })
            .child(
                div()
                    .size(px(3.0))
                    .rounded(PresetRadius::FULL)
                    .bg(dot_color),
            )
            .child(
                div()
                    .size(px(3.0))
                    .rounded(PresetRadius::FULL)
                    .bg(dot_color),
            )
            .child(
                div()
                    .size(px(3.0))
                    .rounded(PresetRadius::FULL)
                    .bg(dot_color),
            ),
    );

    let mut group = DropdownMenuGroup::new();
    match state.current_screen {
        Screen::Dashboard | Screen::Transactions => {
            group = group
                .child(
                    DropdownMenuItem::new(
                        "titlebar-act-income",
                        t(loc, |m| m.dashboard.quick_income_btn),
                    )
                    .icon(AppIcon::Add)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_money_entry(QuickEntryMode::Income, window, cx);
                    })),
                )
                .child(
                    DropdownMenuItem::new(
                        "titlebar-act-expense",
                        t(loc, |m| m.dashboard.quick_expense_btn),
                    )
                    .icon(AppIcon::Minus)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_money_entry(QuickEntryMode::Expense, window, cx);
                    })),
                );
            if state.can_create_wallet() {
                group = group.child(
                    DropdownMenuItem::new("titlebar-act-wallet", t(loc, |m| m.wallets.add_wallet))
                        .icon(AppIcon::PersonalWallet)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, window, cx| {
                            this.open_modal(ActiveModal::AddWallet, window, cx);
                        })),
                );
            }
        }
        Screen::Projects => {
            group = group.child(
                DropdownMenuItem::new("titlebar-act-project", t(loc, |m| m.projects.new_project))
                    .icon(AppIcon::Add)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_modal(ActiveModal::AddProject, window, cx);
                    })),
            );
        }
        Screen::Loans => {
            group = group.child(
                DropdownMenuItem::new("titlebar-act-loan", t_dyn(loc, "loans.add_loan"))
                    .icon(AppIcon::Add)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_modal(ActiveModal::AddLoan, window, cx);
                    })),
            );
        }
        Screen::Plans => {
            group = group.child(
                DropdownMenuItem::new("titlebar-act-plan", t(loc, |m| m.future_plans.new_plan))
                    .icon(AppIcon::Add)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_modal(ActiveModal::AddPlan, window, cx);
                    })),
            );
        }
        Screen::Members => {
            if state.active_scope.is_family() && state.active_role == FamilyRole::Head {
                group = group.child(
                    DropdownMenuItem::new(
                        "titlebar-act-invite",
                        t(loc, |m| m.members.invite_short_btn),
                    )
                    .icon(AppIcon::UserPlus)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.open_modal(ActiveModal::InviteMember, window, cx);
                    })),
                );
            }
        }
        Screen::Notifications => {
            group = group.child(
                DropdownMenuItem::new("titlebar-act-read-all", t(loc, |m| m.nav.mark_all_read))
                    .icon(AppIcon::Check)
                    .theme(theme)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.mark_all_notifications_read_backend(cx);
                    })),
            );
        }
        _ => {}
    }

    group = group.child(
        DropdownMenuItem::new("titlebar-act-refresh", t(loc, |m| m.common.refresh))
            .icon(AppIcon::SyncPending)
            .theme(theme)
            .on_click(cx.listener(|this, _, _, cx| {
                this.refresh_active_scope(cx);
            })),
    );

    let content = DropdownMenuContent::new()
        .side(PopoverSide::Bottom)
        .align(PopoverAlign::End)
        .side_offset(6.0)
        .w(px(200.0))
        .theme(theme)
        .child(group);

    DropdownMenu::new("titlebar-page-actions-menu")
        .open(state.page_menu_open)
        .on_open_change(cx.listener(|this, next: &bool, _, cx| {
            this.state.page_menu_open = *next;
            cx.notify();
        }))
        .trigger(trigger)
        .content(content)
}

fn render_handover_text_btn(
    loc: Locale,
    hover_bg: gpui_kit::Hsla,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let tip = t(loc, |m| m.nav.handover_tooltip);
    let tooltip_theme = theme.clone();

    div()
        .id("titlebar-handover-btn")
        .h(px(30.0))
        .px(px(10.0))
        .rounded(theme.radius_md())
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .tooltip(move |window, cx| {
            TooltipContent::new(tip.clone())
                .side(TooltipSide::Bottom)
                .theme(&tooltip_theme)
                .build(window, cx)
        })
        .on_click(cx.listener(|this, _, window, cx| this.open_quick_handover(window, cx)))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_primary)
                .child(t(loc, |m| m.dashboard.quick_handover_short)),
        )
}

fn render_window_controls(
    loc: Locale,
    theme: &SemanticTheme,
    is_maximized: bool,
) -> impl IntoElement {
    let hover_neutral = soft_hover_bg(theme);
    let hover_close = theme.expense_color;

    let min_tip = t(loc, |m| m.window.minimize);
    let min_theme = theme.clone();
    let min_btn = div()
        .id("titlebar-window-min")
        .w(px(WINDOW_CONTROL_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .hover(move |s| s.bg(hover_neutral))
        .tooltip(move |window, cx| {
            TooltipContent::new(min_tip.clone())
                .side(TooltipSide::Bottom)
                .theme(&min_theme)
                .build(window, cx)
        })
        .window_control_area(WindowControlArea::Min)
        .child(app_icon(
            AppIcon::WindowMinimize,
            IconSize::Xs,
            IconTone::Muted,
            theme,
        ));
    #[cfg(not(target_os = "windows"))]
    let min_btn = min_btn.on_click(|_, window, _| window.minimize_window());

    let (max_icon, max_tip) = if is_maximized {
        (AppIcon::WindowRestore, t(loc, |m| m.window.restore))
    } else {
        (AppIcon::WindowMaximize, t(loc, |m| m.window.maximize))
    };
    let max_theme = theme.clone();
    let max_btn = div()
        .id("titlebar-window-max")
        .w(px(WINDOW_CONTROL_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .hover(move |s| s.bg(hover_neutral))
        .tooltip(move |window, cx| {
            TooltipContent::new(max_tip.clone())
                .side(TooltipSide::Bottom)
                .theme(&max_theme)
                .build(window, cx)
        })
        .window_control_area(WindowControlArea::Max)
        .child(app_icon(max_icon, IconSize::Xs, IconTone::Muted, theme));
    #[cfg(not(target_os = "windows"))]
    let max_btn = max_btn.on_click(|_, window, _| window.zoom_window());

    let close_tip = t(loc, |m| m.window.close);
    let close_theme = theme.clone();
    let close_btn = div()
        .id("titlebar-window-close")
        .w(px(WINDOW_CONTROL_WIDTH))
        .h_full()
        .flex()
        .items_center()
        .justify_center()
        .cursor_pointer()
        .rounded_none()
        .hover(move |s| s.bg(hover_close))
        .tooltip(move |window, cx| {
            TooltipContent::new(close_tip.clone())
                .side(TooltipSide::Bottom)
                .theme(&close_theme)
                .build(window, cx)
        })
        .window_control_area(WindowControlArea::Close)
        .child(app_icon(
            AppIcon::Close,
            IconSize::Xs,
            IconTone::Muted,
            theme,
        ));
    #[cfg(not(target_os = "windows"))]
    let close_btn = close_btn.on_click(|_, window, _| window.remove_window());

    div()
        .flex()
        .flex_row()
        .items_center()
        .h_full()
        .flex_shrink_0()
        .child(min_btn)
        .child(max_btn)
        .child(close_btn)
}
