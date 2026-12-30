//! Shared modal overlay for creating/updating wallets, projects, loans,
//! future plans, recurring schedules, recurring payments, and family invitations.

use gpui_kit::{
    Context, ElementId, Entity, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use rust_decimal::prelude::ToPrimitive;
use umuryango_core_domain::models::LoanDirection;
use umuryango_i18n::{Locale, Translator, terms};
use uuid::Uuid;

use super::entity_modal_details::{
    render_loan_payment_detail, render_project_detail, render_transaction_detail,
    render_wallet_detail,
};
use crate::RootView;
use crate::common::{
    Alert, AlertDescription, Button, ButtonSize, ButtonVariant, DialogContent, DialogFooter,
    DialogHeader, DialogOverlay, DialogPortal, DialogTitle, Field, FloatingInput, InputState,
    Label, MoneyInput, NativeSelect, NativeSelectOption, PhoneInput, RadioGroupContainer,
    RadioGroupItem, ScrollArea, ScrollbarMode, SheetContent, SheetOverlay, SheetPortal, SheetSide,
    Textarea, TextareaState,
};
use crate::components::entity_modal_inputs::EntityModalInputs;
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::components::project_form::ProjectForm;
use crate::components::recurring_form::RecurringForm;
use crate::components::recurring_pay_form::RecurringPayForm;
use crate::components::wallet_form::WalletForm;
use crate::screens::dashboard::formatters::format_grouped_i128;
use crate::state::{ActiveModal, AppState};
use crate::theme::{SemanticTheme, ThemeMode};

pub struct EntityModalDialog;

impl EntityModalDialog {
    pub fn render(
        id: impl Into<ElementId>,
        modal: &ActiveModal,
        state: &AppState,
        inputs: &EntityModalInputs,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let (title, icon) = match modal {
            ActiveModal::AddWallet => (
                umuryango_i18n::t(locale, |m| m.wallets.add_wallet),
                AppIcon::PersonalWallet,
            ),
            ActiveModal::EditWallet { .. } => (
                umuryango_i18n::t(locale, |m| m.wallets.edit_wallet),
                AppIcon::PersonalWallet,
            ),
            ActiveModal::AddProject => {
                let key = match state.entity_form.project_kind {
                    umuryango_core_domain::models::ProjectItemKind::Task => "projects.new_task_btn",
                    umuryango_core_domain::models::ProjectItemKind::Event => {
                        "projects.new_event_btn"
                    }
                    umuryango_core_domain::models::ProjectItemKind::Savings => {
                        "projects.new_project"
                    }
                };
                (umuryango_i18n::t_dyn(locale, key), AppIcon::Projects)
            }
            ActiveModal::EditProject { .. } => (
                umuryango_i18n::t(locale, |m| m.projects.edit_project),
                AppIcon::Projects,
            ),
            ActiveModal::ConfirmDeleteProject { .. } => (
                umuryango_i18n::t(locale, |m| m.projects.confirm_delete_title),
                AppIcon::Projects,
            ),
            ActiveModal::AllocateProject { title, .. } => (
                umuryango_i18n::t(locale, |m| m.projects.allocate_modal_title)
                    .replace("{title}", title),
                AppIcon::Projects,
            ),
            ActiveModal::AddLoan => (
                umuryango_i18n::t(locale, |m| m.loans.record_loan_btn),
                AppIcon::Loans,
            ),
            ActiveModal::RepayLoan { counterparty, .. } => (
                format!(
                    "{}: {}",
                    umuryango_i18n::t(locale, |m| m.loans.repay_btn),
                    counterparty
                ),
                AppIcon::Loans,
            ),
            ActiveModal::AddPlan => (
                umuryango_i18n::t(locale, |m| m.future_plans.new_plan),
                AppIcon::FuturePlans,
            ),
            ActiveModal::AllocatePlan { title, .. } => (
                format!(
                    "{}: {}",
                    umuryango_i18n::t(locale, |m| m.future_plans.allocate_funds),
                    title
                ),
                AppIcon::FuturePlans,
            ),
            ActiveModal::InviteMember => (
                umuryango_i18n::t(locale, |m| m.members.invite_member),
                AppIcon::Members,
            ),
            ActiveModal::AddRecurring => (
                umuryango_i18n::t(locale, |m| m.money_page.new_recurring_title),
                AppIcon::SyncPending,
            ),
            ActiveModal::EditRecurring { .. } => (
                umuryango_i18n::t(locale, |m| m.money_page.edit_recurring_title),
                AppIcon::SyncPending,
            ),
            ActiveModal::PayRecurring { .. } => (
                umuryango_i18n::t(locale, |m| m.money_page.recurring_pay_modal_title),
                AppIcon::Check,
            ),
            ActiveModal::ViewTransaction { .. } => (
                umuryango_i18n::t(locale, |m| m.transactions.detail_title),
                AppIcon::Transactions,
            ),
            ActiveModal::ViewLoanPayment { .. } => (
                umuryango_i18n::t(locale, |m| m.money_page.loan_payment_history),
                AppIcon::Loans,
            ),
            ActiveModal::ViewProject { project_id } => {
                let name = state
                    .projects
                    .iter()
                    .find(|p| p.id == *project_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| umuryango_i18n::t(locale, |m| m.projects.tab_savings));
                (name, AppIcon::FuturePlans)
            }
            ActiveModal::ViewWallet { wallet_id } => {
                let name = state
                    .wallets
                    .iter()
                    .find(|w| w.id == *wallet_id)
                    .map(|w| w.name.clone())
                    .unwrap_or_else(|| umuryango_i18n::t(locale, |m| m.wallets.title));
                (name, AppIcon::PersonalWallet)
            }
        };

        let view_tx_id = match modal {
            ActiveModal::ViewTransaction { transaction_id } => Some(*transaction_id),
            _ => None,
        };
        let view_project_id = match modal {
            ActiveModal::ViewProject { project_id } => Some(*project_id),
            _ => None,
        };
        let view_wallet_id = match modal {
            ActiveModal::ViewWallet { wallet_id } => Some(*wallet_id),
            _ => None,
        };
        let is_view_only = view_tx_id.is_some()
            || view_project_id.is_some()
            || view_wallet_id.is_some()
            || matches!(modal, ActiveModal::ViewLoanPayment { .. });
        let can_modify_tx = view_tx_id
            .and_then(|tx_id| state.transactions.iter().find(|t| t.id == tx_id))
            .is_some_and(|tx| state.is_own_transaction(tx));
        let view_project_alloc = view_project_id.and_then(|pid| {
            state.projects.iter().find(|p| p.id == pid).and_then(|p| {
                let rem = p.remaining_amount();
                (!p.is_completed
                    && p.status != umuryango_core_domain::models::ProjectStatus::Completed
                    && rem > rust_decimal::Decimal::ZERO)
                    .then(|| {
                        let wname = p
                            .linked_wallet_id
                            .map(|wid| state.wallet_name(wid))
                            .filter(|w| w != "\u{2014}");
                        (p.id, p.name.clone(), rem, wname)
                    })
            })
        });

        let submit_label = if state.is_busy {
            umuryango_i18n::t(locale, |m| m.common.loading)
        } else if matches!(modal, ActiveModal::PayRecurring { .. }) {
            umuryango_i18n::t(locale, |m| m.money_page.recurring_record_payment_btn)
        } else if matches!(modal, ActiveModal::ConfirmDeleteProject { .. }) {
            umuryango_i18n::t(locale, |m| m.money_page.action_remove)
        } else {
            umuryango_i18n::t(locale, |m| m.common.save)
        };

        let view_for_close = cx.entity().clone();

        let modal_header = DialogHeader::new().pr(px(40.0)).child(
            div()
                .flex()
                .items_center()
                .gap(px(8.0))
                .child(app_icon(icon, IconSize::Md, IconTone::AccentPrimary, theme))
                .child(DialogTitle::new(title).text_base().theme(theme)),
        );

        let modal_scroll_body = ScrollArea::new("entity-modal-body-scroll")
            .vertical()
            .scrollbar_mode(ScrollbarMode::Always)
            .theme(theme)
            .w_full()
            .flex_1()
            .min_h(px(0.0))
            .viewport_style(|s| {
                *s = std::mem::take(s).pr(px(6.0));
            })
            .child(Self::render_body(modal, state, inputs, locale, theme, cx));

        let modal_footer = if is_view_only {
            if let (Some(tx_id), true) = (view_tx_id, can_modify_tx) {
                DialogFooter::new().mt(px(4.0)).theme(theme).child(
                    div()
                        .w_full()
                        .grid()
                        .grid_cols(2)
                        .gap(px(10.0))
                        .child(
                            Button::new("entity-modal-delete-tx-btn")
                                .destructive()
                                .label(umuryango_i18n::t(locale, |m| m.money_page.action_remove))
                                .w_full()
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.close_modal(cx);
                                    this.delete_money_entry(tx_id, cx);
                                })),
                        )
                        .child(
                            Button::new("entity-modal-edit-tx-btn")
                                .label(umuryango_i18n::t(locale, |m| m.money_page.action_update))
                                .w_full()
                                .theme(theme)
                                .on_click(cx.listener(move |this, _, window, cx| {
                                    this.close_modal(cx);
                                    this.open_edit_money_entry(tx_id, window, cx);
                                })),
                        ),
                )
            } else if let Some((pid, pname, rem, wname)) = view_project_alloc {
                DialogFooter::new()
                    .mt(px(4.0))
                    .theme(theme)
                    .child(
                        Button::new("entity-modal-close-btn")
                            .outline()
                            .label(umuryango_i18n::t(locale, |m| m.common.close))
                            .flex_1()
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_modal(cx);
                            })),
                    )
                    .child(
                        Button::new("entity-modal-project-alloc-btn")
                            .icon_start(AppIcon::Add)
                            .label(umuryango_i18n::t(locale, |m| m.projects.allocate_short_btn))
                            .flex_1()
                            .theme(theme)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.open_modal(
                                    ActiveModal::AllocateProject {
                                        project_id: pid,
                                        title: pname.clone(),
                                        remaining: rem,
                                        wallet_name: wname.clone(),
                                    },
                                    window,
                                    cx,
                                );
                            })),
                    )
            } else if let Some(wid) = view_wallet_id {
                DialogFooter::new()
                    .mt(px(4.0))
                    .theme(theme)
                    .child(
                        Button::new("entity-modal-wallet-expense-btn")
                            .outline()
                            .icon_start(AppIcon::Expense)
                            .label(umuryango_i18n::t(locale, |m| m.transactions.expense))
                            .flex_1()
                            .theme(theme)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.close_modal(cx);
                                this.open_money_entry(
                                    crate::components::quick_entry::QuickEntryMode::Expense,
                                    window,
                                    cx,
                                );
                                this.quick_entry_form.source_wallet_id = Some(wid);
                                cx.notify();
                            })),
                    )
                    .child(
                        Button::new("entity-modal-wallet-income-btn")
                            .icon_start(AppIcon::Income)
                            .label(umuryango_i18n::t(locale, |m| m.transactions.income))
                            .flex_1()
                            .theme(theme)
                            .on_click(cx.listener(move |this, _, window, cx| {
                                this.close_modal(cx);
                                this.open_money_entry(
                                    crate::components::quick_entry::QuickEntryMode::Income,
                                    window,
                                    cx,
                                );
                                this.quick_entry_form.source_wallet_id = Some(wid);
                                cx.notify();
                            })),
                    )
            } else {
                DialogFooter::new().mt(px(4.0)).theme(theme).child(
                    Button::new("entity-modal-close-btn")
                        .outline()
                        .label(umuryango_i18n::t(locale, |m| m.common.close))
                        .w_full()
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_modal(cx);
                        })),
                )
            }
        } else {
            DialogFooter::new()
                .mt(px(4.0))
                .theme(theme)
                .child(
                    Button::new("entity-modal-cancel-btn")
                        .outline()
                        .label(umuryango_i18n::t(locale, |m| m.common.cancel))
                        .flex_1()
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_modal(cx);
                        })),
                )
                .child(
                    Button::new("entity-modal-submit-btn")
                        .variant(
                            if matches!(modal, ActiveModal::ConfirmDeleteProject { .. }) {
                                ButtonVariant::Destructive
                            } else {
                                ButtonVariant::Default
                            },
                        )
                        .icon_start(AppIcon::Check)
                        .loading(state.is_busy)
                        .label(submit_label)
                        .flex_1()
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.submit_entity_modal(cx);
                        })),
                )
        };

        if is_mobile {
            return SheetPortal::new()
                .priority(16)
                .child(
                    SheetOverlay::new("entity-modal-overlay")
                        .side(SheetSide::Bottom)
                        .bg(gpui_kit::hsla(0.0, 0.0, 0.0, 0.55))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.close_modal(cx);
                        }))
                        .child(
                            SheetContent::new(id)
                                .side(SheetSide::Bottom)
                                .show_close_button(true)
                                .on_close(move |_window, cx| {
                                    view_for_close.update(cx, |this, cx| {
                                        this.close_modal(cx);
                                    });
                                })
                                .px(px(20.0))
                                .pt(px(16.0))
                                .pb(px(16.0) + state.safe_area.total_bottom_px())
                                .max_h(gpui_kit::relative(0.88))
                                .rounded_t(px(24.0))
                                .rounded_b(px(0.0))
                                .gap(px(14.0))
                                .theme(theme)
                                .child(modal_header)
                                .child(modal_scroll_body)
                                .child(modal_footer),
                        ),
                )
                .into_any_element();
        }

        DialogPortal::new()
            .priority(16)
            .child(
                DialogOverlay::new("entity-modal-overlay").on_click(cx.listener(
                    |this, _, _, cx| {
                        this.close_modal(cx);
                    },
                )),
            )
            .child(
                DialogContent::new(id)
                    .show_close_button(true)
                    .on_close(move |_window, cx| {
                        view_for_close.update(cx, |this, cx| {
                            this.close_modal(cx);
                        });
                    })
                    .w(px(460.0))
                    .max_h(px(620.0))
                    .gap(px(16.0))
                    .theme(theme)
                    .child(modal_header)
                    .child(modal_scroll_body)
                    .child(modal_footer),
            )
            .into_any_element()
    }

    fn render_body(
        modal: &ActiveModal,
        state: &AppState,
        inputs: &EntityModalInputs,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let mut container = div().w_full().flex().flex_col().gap(px(12.0));

        match modal {
            ActiveModal::AddWallet => {
                container =
                    container.child(WalletForm::render_fields(state, inputs, locale, theme, cx));
            }
            ActiveModal::EditWallet { wallet_id } => {
                let is_active = state
                    .wallets
                    .iter()
                    .find(|w| w.id == *wallet_id)
                    .map(|w| w.is_active)
                    .unwrap_or(true);
                let wid = *wallet_id;
                container = container
                    .child(Self::render_floating_input(
                        "modal-edit-wallet-name",
                        umuryango_i18n::t(locale, |m| m.wallets.wallet_name),
                        &inputs.primary,
                        theme,
                    ))
                    .child(
                        div()
                            .pt(px(4.0))
                            .w_full()
                            .flex()
                            .flex_row()
                            .justify_start()
                            .child(
                                Button::new("modal-edit-wallet-toggle-active")
                                    .variant(if is_active {
                                        ButtonVariant::Destructive
                                    } else {
                                        ButtonVariant::Outline
                                    })
                                    .size(ButtonSize::Sm)
                                    .label(if is_active {
                                        umuryango_i18n::t_dyn(locale, "wallets.disable_wallet")
                                    } else {
                                        umuryango_i18n::t_dyn(locale, "wallets.enable_wallet")
                                    })
                                    .disabled(state.is_busy)
                                    .theme(theme)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.submit_update_wallet(wid, None, Some(!is_active), cx);
                                    })),
                            ),
                    );
            }
            ActiveModal::AddProject | ActiveModal::EditProject { .. } => {
                container =
                    container.child(ProjectForm::render_fields(state, inputs, locale, theme, cx));
            }
            ActiveModal::ConfirmDeleteProject { title, .. } => {
                let msg = umuryango_i18n::t_args(
                    locale,
                    |m| m.projects.confirm_delete_body,
                    &[("name", title)],
                );
                container = container.child(
                    Alert::new()
                        .icon(AppIcon::Info)
                        .theme(theme)
                        .child(AlertDescription::new(msg).theme(theme)),
                );
            }
            ActiveModal::AllocateProject {
                remaining,
                wallet_name,
                ..
            } => {
                let remaining_grouped =
                    format_grouped_i128(remaining.round().to_i128().unwrap_or(0));
                let wallets = state.active_wallets();
                let mut wallet_opts = vec![NativeSelectOption::new(
                    "__none__",
                    umuryango_i18n::t(locale, |m| m.projects.allocate_wallet_none),
                )];
                wallet_opts.extend(wallets.iter().map(|w| {
                    let bal = format_grouped_i128(w.balance.round().to_i128().unwrap_or(0));
                    NativeSelectOption::new(w.id.to_string(), format!("{} ({bal} RWF)", w.name))
                }));
                let selected_wallet_val = state
                    .entity_form
                    .project_wallet_id
                    .map(|id| id.to_string())
                    .unwrap_or_else(|| "__none__".to_string());
                let view_for_wallet = cx.entity().clone();
                let wallet_select = NativeSelect::new("modal-project-allocate-wallet")
                    .boxed(true)
                    .value(selected_wallet_val)
                    .options(wallet_opts)
                    .theme(theme)
                    .on_change(move |val, _window, cx| {
                        let parsed = if val.as_ref() == "__none__" {
                            None
                        } else {
                            Uuid::parse_str(val.as_ref()).ok()
                        };
                        view_for_wallet.update(cx, |this, cx| {
                            this.state.entity_form.project_wallet_id = parsed;
                            cx.notify();
                        });
                    });

                container = container
                    .child(
                        Alert::new().icon(AppIcon::Projects).theme(theme).child(
                            AlertDescription::new(
                                umuryango_i18n::t(locale, |m| m.projects.remaining_hint)
                                    .replace("{amount}", &remaining_grouped),
                            )
                            .theme(theme),
                        ),
                    )
                    .children(wallet_name.as_ref().map(|w| {
                        div().text_xs().text_color(theme.text_muted).child(
                            umuryango_i18n::t(locale, |m| m.projects.wallet_source_hint)
                                .replace("{wallet}", w),
                        )
                    }))
                    .child(
                        div()
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                Label::new(umuryango_i18n::t(
                                    locale,
                                    |m| m.projects.allocate_from_wallet,
                                ))
                                .theme(theme),
                            )
                            .child(wallet_select),
                    )
                    .child(Self::render_money_input(
                        "modal-project-allocate-amount",
                        umuryango_i18n::t(locale, |m| m.projects.allocate_amount_label),
                        &inputs.amount,
                        theme,
                    ));
            }
            ActiveModal::AddLoan => {
                container = container
                    .child(Self::render_loan_direction_picker(
                        state.entity_form.loan_direction,
                        locale,
                        theme,
                        cx,
                    ))
                    .child(Self::render_floating_input(
                        "modal-loan-counterparty",
                        umuryango_i18n::t(locale, |m| m.loans.counterparty),
                        &inputs.primary,
                        theme,
                    ))
                    .child(Self::render_money_input(
                        "modal-loan-amount",
                        umuryango_i18n::t(locale, |m| m.loans.principal),
                        &inputs.amount,
                        theme,
                    ))
                    .child(Self::render_textarea_input(
                        format!(
                            "{} ({})",
                            umuryango_i18n::t(locale, |m| m.common.notes),
                            umuryango_i18n::t(locale, |m| m.common.optional)
                        ),
                        &inputs.description,
                        theme,
                    ));
            }
            ActiveModal::RepayLoan { remaining, .. } => {
                container = container
                    .child(
                        Alert::new().icon(AppIcon::Loans).theme(theme).child(
                            AlertDescription::new(format!(
                                "{}: {} RWF",
                                umuryango_i18n::t(locale, |m| m.loans.remaining),
                                remaining
                            ))
                            .theme(theme),
                        ),
                    )
                    .child(Self::render_money_input(
                        "modal-repay-amount",
                        umuryango_i18n::t(locale, |m| m.loans.repay_amount),
                        &inputs.amount,
                        theme,
                    ));
            }
            ActiveModal::AddPlan => {
                container = container
                    .child(Self::render_floating_input(
                        "modal-plan-title",
                        umuryango_i18n::t(locale, |m| m.future_plans.plan_title),
                        &inputs.primary,
                        theme,
                    ))
                    .child(Self::render_money_input(
                        "modal-plan-cost",
                        umuryango_i18n::t(locale, |m| m.future_plans.estimated_cost),
                        &inputs.amount,
                        theme,
                    ))
                    .child(Self::render_textarea_input(
                        umuryango_i18n::t(locale, |m| m.projects.project_description),
                        &inputs.description,
                        theme,
                    ));
            }
            ActiveModal::AllocatePlan { .. } => {
                container = container.child(Self::render_money_input(
                    "modal-plan-allocate-amount",
                    umuryango_i18n::t(locale, |m| m.future_plans.allocate_amount),
                    &inputs.amount,
                    theme,
                ));
            }
            ActiveModal::InviteMember => {
                container = container
                    .child(
                        PhoneInput::new("modal-invite-phone", &inputs.invite_phone)
                            .label(Translator::t_dyn(locale, terms::PHONE_NUMBER, None))
                            .height(px(44.0))
                            .radius(px(10.0))
                            .disabled(state.is_busy)
                            .theme(theme),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(umuryango_i18n::t(locale, |m| m.settings.add_member_hint)),
                    );
            }
            ActiveModal::AddRecurring => {
                container = container.child(RecurringForm::render_fields(
                    false, state, inputs, locale, theme, cx,
                ));
            }
            ActiveModal::EditRecurring { .. } => {
                container = container.child(RecurringForm::render_fields(
                    true, state, inputs, locale, theme, cx,
                ));
            }
            ActiveModal::PayRecurring { rule_id } => {
                container = container.child(RecurringPayForm::render_fields(
                    *rule_id, state, inputs, locale, theme, cx,
                ));
            }
            ActiveModal::ViewTransaction { transaction_id } => {
                container = container.child(render_transaction_detail(
                    *transaction_id,
                    state,
                    locale,
                    theme,
                ));
            }
            ActiveModal::ViewLoanPayment {
                loan_id,
                amount,
                paid_at,
                actor_name,
                wallet_name,
                notes,
            } => {
                container = container.child(render_loan_payment_detail(
                    *loan_id,
                    *amount,
                    *paid_at,
                    actor_name,
                    wallet_name.as_deref(),
                    notes.as_deref(),
                    state,
                    locale,
                    theme,
                ));
            }
            ActiveModal::ViewProject { project_id } => {
                container =
                    container.child(render_project_detail(*project_id, state, locale, theme));
            }
            ActiveModal::ViewWallet { wallet_id } => {
                container = container.child(render_wallet_detail(*wallet_id, state, locale, theme));
            }
        }

        container
    }

    pub(crate) fn render_floating_input(
        id: &'static str,
        label: impl Into<SharedString>,
        input_state: &Entity<InputState>,
        theme: &SemanticTheme,
    ) -> impl IntoElement {
        let border_color = if theme.mode == ThemeMode::Dark {
            theme.text_primary.opacity(0.16)
        } else {
            theme.border_subtle
        };

        FloatingInput::new(id, label, input_state)
            .outlined()
            .radius(theme.radius_lg())
            .height_px(40.0)
            .horizontal_padding(12.0)
            .bg_color(theme.bg_canvas)
            .border_color(border_color)
            .focus_border_color(theme.primary_hover)
            .on_surface()
            .label_bg(theme.bg_surface)
            .ring(false)
            .theme(theme)
    }

    pub(crate) fn render_money_input(
        id: &'static str,
        label: impl Into<SharedString>,
        input_state: &Entity<InputState>,
        theme: &SemanticTheme,
    ) -> impl IntoElement {
        MoneyInput::new(id, input_state)
            .label(label)
            .radius(theme.radius_lg())
            .theme(theme)
    }

    pub(crate) fn render_textarea_input(
        label: impl Into<SharedString>,
        textarea_state: &Entity<TextareaState>,
        theme: &SemanticTheme,
    ) -> impl IntoElement {
        Field::new()
            .gap(px(6.0))
            .theme(theme)
            .child(Label::new(label).theme(theme))
            .child(Textarea::new(textarea_state).outlined(true).theme(theme))
    }

    fn render_loan_direction_picker(
        selected: LoanDirection,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let selected_idx = match selected {
            LoanDirection::Lent => Some(0usize),
            LoanDirection::Borrowed => Some(1usize),
        };
        let view = cx.entity().clone();

        Field::new()
            .gap(px(8.0))
            .theme(theme)
            .child(Label::new(umuryango_i18n::t(locale, |m| m.loans.direction)).theme(theme))
            .child(
                RadioGroupContainer::new("modal-loan-direction-radio")
                    .gap(px(10.0))
                    .selected_index(selected_idx)
                    .item(
                        RadioGroupItem::new("modal-loan-dir-lent")
                            .label(umuryango_i18n::t(locale, |m| m.loans.lent_out_title))
                            .primary_accent(true),
                    )
                    .item(
                        RadioGroupItem::new("modal-loan-dir-borrowed")
                            .label(umuryango_i18n::t(locale, |m| m.loans.borrowed_title))
                            .primary_accent(true),
                    )
                    .theme(theme)
                    .on_change(move |idx, _window, cx| {
                        let dir = if *idx == 1 {
                            LoanDirection::Borrowed
                        } else {
                            LoanDirection::Lent
                        };
                        view.update(cx, |this, cx| {
                            this.state.entity_form.loan_direction = dir;
                            cx.notify();
                        });
                    }),
            )
    }
}
