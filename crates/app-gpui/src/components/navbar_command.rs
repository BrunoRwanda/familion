use gpui_kit::{
    Context, ElementId, InteractiveElement, IntoElement, ParentElement, StatefulInteractiveElement,
    Styled, div, px,
};
use umuryango_i18n::{Locale, t, t_dyn};

use crate::RootView;
use crate::common::currencies::format_display_money;
use crate::common::{
    Command, CommandDialog, CommandEmpty, CommandGroup, CommandItem, CommandList, CommandSeparator,
    Input, Kbd,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::components::navbar::NavbarInputs;
use crate::components::wallet_card::WalletCard;
use crate::state::{
    ActiveModal, AppState, CashFlowSubTab, CommitSubTab, MoneyCashflowFilter, MoneyTab,
    ProjectsFilter, Screen, SettingsSubpage,
};
use crate::theme::{SemanticTheme, ThemeMode};

pub(crate) fn render_command_dialog(
    id: impl Into<ElementId>,
    state: &AppState,
    inputs: &NavbarInputs,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let query = state.command_query.trim().to_lowercase();
    let is_family_scope = state.active_scope.is_family();
    let active_family_id = state.active_scope.family_id();
    let is_dark = state.theme_mode == ThemeMode::Dark;

    let matches_query = |label: &str| query.is_empty() || label.to_lowercase().contains(&query);

    let mut workspace_items = Vec::new();
    let personal_label = t(loc, |m| m.scopes.personal_workspace);
    if matches_query(&personal_label) {
        workspace_items.push(
            CommandItem::new("cmd-ws-personal", personal_label)
                .icon(AppIcon::PersonalWallet)
                .checked(!is_family_scope)
                .theme(theme)
                .on_select(cx.listener(|this, _, _, cx| {
                    this.switch_to_personal_scope(cx);
                }))
                .into_any_element(),
        );
    }
    for fam in &state.families {
        if matches_query(&fam.name) {
            let fid = fam.id;
            workspace_items.push(
                CommandItem::new(format!("cmd-ws-fam-{fid}"), fam.name.clone())
                    .icon(AppIcon::FamilyLedger)
                    .checked(active_family_id == Some(fid))
                    .theme(theme)
                    .on_select(cx.listener(move |this, _, _, cx| {
                        this.switch_to_family_by_id(fid, cx);
                    }))
                    .into_any_element(),
            );
        }
    }
    let setup_family_label = t(loc, |m| m.members.setup_family_btn);
    if matches_query(&setup_family_label) {
        workspace_items.push(
            CommandItem::new("cmd-ws-onboarding", setup_family_label)
                .icon(AppIcon::Add)
                .theme(theme)
                .on_select(cx.listener(|this, _, _, cx| {
                    this.open_family_settings(cx);
                }))
                .into_any_element(),
        );
    }

    let perms = state.active_user_permissions();

    #[derive(Clone, Copy)]
    enum NavCmdTarget {
        Screen(Screen),
        Transactions(MoneyTab, CashFlowSubTab),
        Projects(ProjectsFilter),
        Settings(SettingsSubpage),
    }

    let mut nav_entries: Vec<(&'static str, NavCmdTarget, AppIcon, String)> = vec![(
        "cmd-nav-dashboard",
        NavCmdTarget::Screen(Screen::Dashboard),
        AppIcon::Dashboard,
        t(loc, |m| m.nav.home),
    )];
    if perms.can_view_income || perms.can_view_expenses {
        nav_entries.push((
            "cmd-nav-cashflow",
            NavCmdTarget::Transactions(MoneyTab::CashFlow, CashFlowSubTab::CashFlow),
            AppIcon::Transactions,
            t(loc, |m| m.money_page.tab_cashflow),
        ));
        nav_entries.push((
            "cmd-nav-categories",
            NavCmdTarget::Transactions(MoneyTab::CashFlow, CashFlowSubTab::Categories),
            AppIcon::Filter,
            t(loc, |m| m.money_page.subtab_categories),
        ));
        nav_entries.push((
            "cmd-nav-recurring",
            NavCmdTarget::Transactions(MoneyTab::Commit, CashFlowSubTab::CashFlow),
            AppIcon::SyncPending,
            t_dyn(loc, "money_page.tab_recurring"),
        ));
    }
    if perms.can_view_loans {
        nav_entries.push((
            "cmd-nav-loans",
            NavCmdTarget::Screen(Screen::Loans),
            AppIcon::Loans,
            t(loc, |m| m.nav.loans),
        ));
    }
    if perms.can_view_plans {
        nav_entries.push((
            "cmd-nav-projects",
            NavCmdTarget::Projects(ProjectsFilter::Savings),
            AppIcon::Projects,
            t(loc, |m| m.nav.projects),
        ));
        nav_entries.push((
            "cmd-nav-events",
            NavCmdTarget::Projects(ProjectsFilter::Events),
            AppIcon::Calendar,
            t_dyn(loc, "projects.filter_events"),
        ));
        nav_entries.push((
            "cmd-nav-tasks",
            NavCmdTarget::Projects(ProjectsFilter::Tasks),
            AppIcon::Check,
            t_dyn(loc, "projects.filter_tasks"),
        ));
    }
    if perms.can_view_reports {
        nav_entries.push((
            "cmd-nav-reports",
            NavCmdTarget::Screen(Screen::Reports),
            AppIcon::Reports,
            t(loc, |m| m.nav.reports),
        ));
    }
    nav_entries.extend([
        (
            "cmd-nav-notifications",
            NavCmdTarget::Screen(Screen::Notifications),
            AppIcon::Bell,
            t(loc, |m| m.nav.notifications),
        ),
        (
            "cmd-nav-members",
            NavCmdTarget::Screen(Screen::Members),
            AppIcon::Members,
            t(loc, |m| m.nav.members),
        ),
        (
            "cmd-nav-settings",
            NavCmdTarget::Screen(Screen::Settings),
            AppIcon::Settings,
            t(loc, |m| m.nav.settings),
        ),
    ]);
    if !query.is_empty() {
        nav_entries.extend([
            (
                "cmd-nav-set-profile",
                NavCmdTarget::Settings(SettingsSubpage::Profile),
                AppIcon::User,
                t(loc, |m| m.settings.profile_title),
            ),
            (
                "cmd-nav-set-family",
                NavCmdTarget::Settings(SettingsSubpage::Family),
                AppIcon::Members,
                t(loc, |m| m.settings.family_title),
            ),
            (
                "cmd-nav-set-appearance",
                NavCmdTarget::Settings(SettingsSubpage::Appearance),
                AppIcon::Palette,
                t(loc, |m| m.settings.appearance_title),
            ),
            (
                "cmd-nav-set-language",
                NavCmdTarget::Settings(SettingsSubpage::Language),
                AppIcon::Language,
                t(loc, |m| m.settings.language_short),
            ),
            (
                "cmd-nav-set-notifications",
                NavCmdTarget::Settings(SettingsSubpage::Notifications),
                AppIcon::Bell,
                t(loc, |m| m.notifications.title),
            ),
        ]);
    }

    let mut nav_items = Vec::new();
    for (item_id, target, icon, label) in nav_entries {
        if matches_query(&label) {
            let is_checked = match target {
                NavCmdTarget::Screen(s) => state.current_screen == s,
                NavCmdTarget::Transactions(mt, ct) => {
                    state.current_screen == Screen::Transactions
                        && state.money_tab == mt
                        && state.cashflow_sub_tab == ct
                }
                NavCmdTarget::Projects(pf) => {
                    state.current_screen == Screen::Projects && state.projects_filter == pf
                }
                NavCmdTarget::Settings(sub) => {
                    state.current_screen == Screen::Settings && state.settings_subpage == sub
                }
            };
            nav_items.push(
                CommandItem::new(item_id, label)
                    .icon(icon)
                    .checked(is_checked)
                    .theme(theme)
                    .on_select(cx.listener(move |this, _, _, cx| {
                        this.state.show_command_palette = false;
                        match target {
                            NavCmdTarget::Screen(screen) => this.select_screen(screen, cx),
                            NavCmdTarget::Transactions(mt, ct) => {
                                this.state.money_tab = mt;
                                if mt == MoneyTab::Commit {
                                    this.state.commit_sub_tab = CommitSubTab::Recurring;
                                }
                                this.state.cashflow_sub_tab = ct;
                                this.state.money_cashflow_filter = MoneyCashflowFilter::All;
                                this.select_screen(Screen::Transactions, cx);
                            }
                            NavCmdTarget::Projects(pf) => {
                                this.set_projects_filter(pf, cx);
                                this.select_screen(Screen::Projects, cx);
                            }
                            NavCmdTarget::Settings(sub) => {
                                this.select_screen(Screen::Settings, cx);
                                this.open_settings_subpage(sub, cx);
                            }
                        }
                    }))
                    .into_any_element(),
            );
        }
    }

    // Search Members, Projects/Tasks/Events, and Loans when typing a query
    if !query.is_empty() {
        if is_family_scope {
            for member in state.family_members.iter().take(12) {
                if matches_query(&member.full_name) {
                    let uid = member.user_id;
                    nav_items.push(
                        CommandItem::new(format!("cmd-member-{uid}"), member.full_name.clone())
                            .icon(AppIcon::User)
                            .theme(theme)
                            .on_select(cx.listener(move |this, _, _, cx| {
                                this.state.show_command_palette = false;
                                this.open_member_detail(uid, cx);
                            }))
                            .into_any_element(),
                    );
                }
            }
        }
        if perms.can_view_plans {
            for proj in state.projects.iter().take(20) {
                if matches_query(&proj.name) {
                    let pf = match proj.item_kind {
                        umuryango_core_domain::models::ProjectItemKind::Event => {
                            ProjectsFilter::Events
                        }
                        umuryango_core_domain::models::ProjectItemKind::Task => {
                            ProjectsFilter::Tasks
                        }
                        _ => ProjectsFilter::Savings,
                    };
                    let icon = match pf {
                        ProjectsFilter::Events => AppIcon::Calendar,
                        ProjectsFilter::Tasks => AppIcon::Check,
                        _ => AppIcon::Projects,
                    };
                    nav_items.push(
                        CommandItem::new(format!("cmd-proj-{}", proj.id), proj.name.clone())
                            .icon(icon)
                            .theme(theme)
                            .on_select(cx.listener(move |this, _, _, cx| {
                                this.state.show_command_palette = false;
                                this.set_projects_filter(pf, cx);
                                this.select_screen(Screen::Projects, cx);
                            }))
                            .into_any_element(),
                    );
                }
            }
        }
        if perms.can_view_loans {
            for loan in state.loans.iter().take(15) {
                if matches_query(&loan.counterparty_name) {
                    nav_items.push(
                        CommandItem::new(
                            format!("cmd-loan-{}", loan.id),
                            loan.counterparty_name.clone(),
                        )
                        .icon(AppIcon::Loans)
                        .theme(theme)
                        .on_select(cx.listener(|this, _, _, cx| {
                            this.state.show_command_palette = false;
                            this.select_screen(Screen::Loans, cx);
                        }))
                        .into_any_element(),
                    );
                }
            }
        }
    }

    let mut wallet_items = Vec::new();
    for wallet in &state.wallets {
        let balance_text = format_display_money(
            wallet.balance,
            &state.display_currency,
            state.currency_rate_from_rwf,
        );
        let search_haystack = format!("{} {}", wallet.name, balance_text);
        if matches_query(&search_haystack) {
            let icon = WalletCard::channel_icon(wallet.channel);
            wallet_items.push(
                CommandItem::new(format!("cmd-wallet-{}", wallet.id), wallet.name.clone())
                    .icon(icon)
                    .shortcut(balance_text)
                    .theme(theme)
                    .on_select(cx.listener(|this, _, _, cx| {
                        this.select_screen(Screen::Dashboard, cx);
                    }))
                    .into_any_element(),
            );
        }
    }

    let mut action_items = Vec::new();
    let quick_log_label = t(loc, |m| m.dashboard.quick_log_btn);
    if matches_query(&quick_log_label) {
        action_items.push(
            CommandItem::new("cmd-act-quick-entry", quick_log_label)
                .icon(AppIcon::Add)
                .theme(theme)
                .on_select(cx.listener(|this, _, window, cx| {
                    this.state.show_command_palette = false;
                    this.open_quick_entry(window, cx);
                }))
                .into_any_element(),
        );
    }
    if state.can_create_wallet() {
        let add_wallet_label = t(loc, |m| m.wallets.add_wallet);
        if matches_query(&add_wallet_label) {
            action_items.push(
                CommandItem::new("cmd-act-add-wallet", add_wallet_label)
                    .icon(AppIcon::PersonalWallet)
                    .theme(theme)
                    .on_select(cx.listener(|this, _, window, cx| {
                        this.state.show_command_palette = false;
                        this.open_modal(ActiveModal::AddWallet, window, cx);
                    }))
                    .into_any_element(),
            );
        }
    }
    let theme_label = t_dyn(
        loc,
        if is_dark {
            "common.light_mode"
        } else {
            "common.dark_mode"
        },
    );
    if matches_query(&theme_label) {
        action_items.push(
            CommandItem::new("cmd-act-theme", theme_label)
                .icon(if is_dark { AppIcon::Sun } else { AppIcon::Moon })
                .theme(theme)
                .on_select(cx.listener(|this, _, _, cx| {
                    this.state.show_command_palette = false;
                    this.toggle_theme(cx);
                }))
                .into_any_element(),
        );
    }

    let has_any = !workspace_items.is_empty()
        || !nav_items.is_empty()
        || !wallet_items.is_empty()
        || !action_items.is_empty();

    let mut list = CommandList::new("navbar-command-list");
    if !has_any {
        list = list.child(CommandEmpty::new(t(loc, |m| m.nav.command_empty)).theme(theme));
    } else {
        let mut needs_sep = false;
        if !workspace_items.is_empty() {
            list = list.child(
                CommandGroup::new()
                    .heading(t(loc, |m| m.nav.workspaces_group))
                    .theme(theme)
                    .children(workspace_items),
            );
            needs_sep = true;
        }
        if !nav_items.is_empty() {
            if needs_sep {
                list = list.child(
                    div()
                        .flex_shrink_0()
                        .child(CommandSeparator::new().theme(theme)),
                );
            }
            list = list.child(
                CommandGroup::new()
                    .heading(t(loc, |m| m.nav.command_navigation))
                    .theme(theme)
                    .children(nav_items),
            );
            needs_sep = true;
        }
        if !wallet_items.is_empty() {
            if needs_sep {
                list = list.child(
                    div()
                        .flex_shrink_0()
                        .child(CommandSeparator::new().theme(theme)),
                );
            }
            list = list.child(
                CommandGroup::new()
                    .heading(t(loc, |m| m.wallets.title))
                    .theme(theme)
                    .children(wallet_items),
            );
            needs_sep = true;
        }
        if !action_items.is_empty() {
            if needs_sep {
                list = list.child(
                    div()
                        .flex_shrink_0()
                        .child(CommandSeparator::new().theme(theme)),
                );
            }
            list = list.child(
                CommandGroup::new()
                    .heading(t(loc, |m| m.nav.command_actions))
                    .theme(theme)
                    .children(action_items),
            );
        }
    }

    let has_query = !query.is_empty();
    let clear_search_entity = inputs.command_search.clone();
    let hover_pill_bg = theme.bg_elevated.opacity(0.75);

    let search_header = div()
        .w_full()
        .flex_shrink_0()
        .h(px(54.0))
        .px(px(14.0))
        .border_b_1()
        .border_color(theme.border_subtle)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(10.0))
        .child(app_icon(
            AppIcon::Search,
            IconSize::Sm,
            IconTone::Muted,
            theme,
        ))
        .child(
            div().flex_1().min_w_0().child(
                Input::new(&inputs.command_search)
                    .borderless(true)
                    .theme(theme),
            ),
        )
        .children(has_query.then(|| {
            div()
                .id("navbar-command-clear-btn")
                .size(px(28.0))
                .rounded_full()
                .flex_shrink_0()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .hover(move |s| s.bg(hover_pill_bg))
                .on_click(cx.listener(move |this, _, window, cx| {
                    this.state.command_query.clear();
                    clear_search_entity.update(cx, |inp, cx| {
                        inp.set_value("", window, cx);
                        inp.focus(window, cx);
                    });
                    cx.notify();
                }))
                .child(app_icon(
                    AppIcon::Close,
                    IconSize::Xs,
                    IconTone::Muted,
                    theme,
                ))
        }))
        .child(
            div()
                .id("navbar-command-close-btn")
                .size(px(30.0))
                .rounded(theme.radius_md())
                .bg(theme.bg_elevated.opacity(0.45))
                .flex_shrink_0()
                .cursor_pointer()
                .flex()
                .items_center()
                .justify_center()
                .hover(move |s| s.bg(hover_pill_bg))
                .on_click(cx.listener(|this, _, window, cx| {
                    this.set_command_palette_open(false, window, cx);
                }))
                .child(app_icon(
                    AppIcon::Close,
                    IconSize::Sm,
                    IconTone::Muted,
                    theme,
                )),
        );

    CommandDialog::new(id)
        .open(state.show_command_palette)
        .theme(theme)
        .on_open_change(cx.listener(|this, next, window, cx| {
            this.set_command_palette_open(*next, window, cx);
        }))
        .child(
            Command::new("navbar-command-surface")
                .theme(theme)
                .child(search_header)
                .child(list),
        )
}

fn search_shortcut_label() -> &'static str {
    if cfg!(target_os = "macos") {
        "⌘K"
    } else {
        "Ctrl K"
    }
}

pub(crate) fn render_search_trigger(
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    div()
        .id("navbar-search-trigger")
        .h(px(34.0))
        .w(px(260.0))
        .px(px(12.0))
        .rounded(theme.radius_md())
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0))
        .border_1()
        .border_color(theme.border_subtle)
        .bg(theme.bg_surface)
        .cursor_pointer()
        .hover(|s| s.border_color(theme.primary.opacity(0.45)))
        .on_click(cx.listener(|this, _, window, cx| {
            this.open_command_palette(window, cx);
        }))
        .child(app_icon(
            AppIcon::Search,
            IconSize::Sm,
            IconTone::Muted,
            theme,
        ))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_xs()
                .text_color(theme.text_muted)
                .truncate()
                .child(t(loc, |m| m.nav.search_placeholder)),
        )
        .child(
            Kbd::new(search_shortcut_label())
                .theme(theme)
                .h(px(20.0))
                .px(px(6.0)),
        )
}
