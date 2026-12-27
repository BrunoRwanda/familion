//! Shared modal overlay for creating/updating wallets, projects, loans,
//! future plans, recurring schedules, recurring payments, and family invitations.

use gpui_kit::prelude::*;
use gpui_kit::{
    Context, ElementId, Entity, IntoElement, ParentElement, SharedString, Styled, div, px,
};
use rust_decimal::prelude::ToPrimitive;
use umuryango_core_domain::models::{LoanDirection, TransactionType};
use umuryango_i18n::{Locale, Translator, terms};

use crate::RootView;
use crate::common::{
    Alert, AlertDescription, Badge, BadgeVariant, Button, DialogContent, DialogFooter, DialogHeader,
    DialogOverlay, DialogPortal, DialogTitle, Field, FloatingInput, InputState, Label, MoneyInput,
    PhoneInput, RadioGroupContainer, RadioGroupItem, Textarea, TextareaState,
};
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::components::entity_modal_inputs::EntityModalInputs;
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::components::project_form::ProjectForm;
use crate::components::recurring_form::RecurringForm;
use crate::components::recurring_pay_form::RecurringPayForm;
use crate::components::wallet_form::WalletForm;
use crate::common::currencies::format_display_signed_money;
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
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let locale = state.locale;
        let (title, icon) = match modal {
            ActiveModal::AddWallet => (
                umuryango_i18n::t(locale, "wallets.add_wallet"),
                AppIcon::PersonalWallet,
            ),
            ActiveModal::AddProject => (
                umuryango_i18n::t(locale, "projects.new_project"),
                AppIcon::Projects,
            ),
            ActiveModal::AllocateProject { title, .. } => (
                umuryango_i18n::t(locale, "projects.allocate_modal_title")
                    .replace("{title}", title),
                AppIcon::Projects,
            ),
            ActiveModal::AddLoan => (
                umuryango_i18n::t(locale, "loans.record_loan_btn"),
                AppIcon::Loans,
            ),
            ActiveModal::RepayLoan { counterparty, .. } => (
                format!(
                    "{}: {}",
                    umuryango_i18n::t(locale, "loans.repay_btn"),
                    counterparty
                ),
                AppIcon::Loans,
            ),
            ActiveModal::AddPlan => (
                umuryango_i18n::t(locale, "future_plans.new_plan"),
                AppIcon::FuturePlans,
            ),
            ActiveModal::AllocatePlan { title, .. } => (
                format!(
                    "{}: {}",
                    umuryango_i18n::t(locale, "future_plans.allocate_funds"),
                    title
                ),
                AppIcon::FuturePlans,
            ),
            ActiveModal::InviteMember => (
                umuryango_i18n::t(locale, "members.invite_member"),
                AppIcon::Members,
            ),
            ActiveModal::AddRecurring => (
                umuryango_i18n::t(locale, "money_page.new_recurring_title"),
                AppIcon::SyncPending,
            ),
            ActiveModal::EditRecurring { .. } => (
                umuryango_i18n::t(locale, "money_page.edit_recurring_title"),
                AppIcon::SyncPending,
            ),
            ActiveModal::PayRecurring { .. } => (
                umuryango_i18n::t(locale, "money_page.recurring_pay_modal_title"),
                AppIcon::Check,
            ),
            ActiveModal::ViewTransaction { .. } => (
                umuryango_i18n::t(locale, "transactions.detail_title"),
                AppIcon::Transactions,
            ),
            ActiveModal::ViewLoanPayment { .. } => (
                umuryango_i18n::t(locale, "money_page.loan_payment_history"),
                AppIcon::Loans,
            ),
            ActiveModal::ViewProject { project_id } => {
                let name = state
                    .projects
                    .iter()
                    .find(|p| p.id == *project_id)
                    .map(|p| p.name.clone())
                    .unwrap_or_else(|| umuryango_i18n::t(locale, "projects.tab_savings"));
                (name, AppIcon::FuturePlans)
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
        let is_view_only = view_tx_id.is_some()
            || view_project_id.is_some()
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
            umuryango_i18n::t(locale, "common.loading")
        } else if matches!(modal, ActiveModal::PayRecurring { .. }) {
            umuryango_i18n::t(locale, "money_page.recurring_record_payment_btn")
        } else {
            umuryango_i18n::t(locale, "common.save")
        };

        let view_for_close = cx.entity().clone();

        DialogPortal::new().priority(16).child(
            DialogOverlay::new("entity-modal-overlay")
                .on_click(cx.listener(|this, _, _, cx| {
                    this.close_modal(cx);
                }))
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
                        // Header
                        .child(
                            DialogHeader::new().pr(px(40.0)).child(
                                div()
                                    .flex()
                                    .items_center()
                                    .gap(px(8.0))
                                    .child(app_icon(
                                        icon,
                                        IconSize::Md,
                                        IconTone::AccentPrimary,
                                        theme,
                                    ))
                                    .child(DialogTitle::new(title).text_base().theme(theme)),
                            ),
                        )
                        // Scrollable Body
                        .child(
                            div()
                                .id("entity-modal-body-scroll")
                                .w_full()
                                .flex_1()
                                .min_h(px(0.0))
                                .overflow_y_scroll()
                                .child(Self::render_body(modal, state, inputs, locale, theme, cx)),
                        )
                        // Footer buttons
                        .child(if is_view_only {
                            if let (Some(tx_id), true) = (view_tx_id, can_modify_tx) {
                                DialogFooter::new()
                                    .mt(px(4.0))
                                    .theme(theme)
                                    .child(
                                        Button::new("entity-modal-delete-tx-btn")
                                            .destructive()
                                            .label(umuryango_i18n::t(
                                                locale,
                                                "money_page.action_remove",
                                            ))
                                            .flex_1()
                                            .theme(theme)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.close_modal(cx);
                                                this.delete_money_entry(tx_id, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("entity-modal-edit-tx-btn")
                                            .label(umuryango_i18n::t(
                                                locale,
                                                "money_page.action_update",
                                            ))
                                            .flex_1()
                                            .theme(theme)
                                            .on_click(cx.listener(move |this, _, window, cx| {
                                                this.close_modal(cx);
                                                this.open_edit_money_entry(tx_id, window, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("entity-modal-close-btn")
                                            .outline()
                                            .label(umuryango_i18n::t(locale, "common.close"))
                                            .flex_1()
                                            .theme(theme)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.close_modal(cx);
                                            })),
                                    )
                            } else if let Some((pid, pname, rem, wname)) = view_project_alloc {
                                DialogFooter::new()
                                    .mt(px(4.0))
                                    .theme(theme)
                                    .child(
                                        Button::new("entity-modal-close-btn")
                                            .outline()
                                            .label(umuryango_i18n::t(locale, "common.close"))
                                            .flex_1()
                                            .theme(theme)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.close_modal(cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("entity-modal-project-alloc-btn")
                                            .icon_start(AppIcon::Add)
                                            .label(umuryango_i18n::t(
                                                locale,
                                                "projects.allocate_short_btn",
                                            ))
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
                            } else {
                                DialogFooter::new()
                                    .mt(px(4.0))
                                    .theme(theme)
                                    .child(
                                        Button::new("entity-modal-close-btn")
                                            .outline()
                                            .label(umuryango_i18n::t(locale, "common.close"))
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
                                        .label(umuryango_i18n::t(locale, "common.cancel"))
                                        .flex_1()
                                        .theme(theme)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.close_modal(cx);
                                        })),
                                )
                                .child(
                                    Button::new("entity-modal-submit-btn")
                                        .icon_start(AppIcon::Check)
                                        .loading(state.is_busy)
                                        .label(submit_label)
                                        .flex_1()
                                        .theme(theme)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.submit_entity_modal(cx);
                                        })),
                                )
                        }),
                ),
        )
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
            ActiveModal::AddProject => {
                container =
                    container.child(ProjectForm::render_fields(state, inputs, locale, theme, cx));
            }
            ActiveModal::AllocateProject {
                remaining,
                wallet_name,
                ..
            } => {
                let remaining_grouped =
                    format_grouped_i128(remaining.round().to_i128().unwrap_or(0));
                container = container
                    .child(
                        Alert::new().icon(AppIcon::Projects).theme(theme).child(
                            AlertDescription::new(
                                umuryango_i18n::t(locale, "projects.remaining_hint")
                                    .replace("{amount}", &remaining_grouped),
                            )
                            .theme(theme),
                        ),
                    )
                    .children(wallet_name.as_ref().map(|w| {
                        div().text_xs().text_color(theme.text_muted).child(
                            umuryango_i18n::t(locale, "projects.wallet_source_hint")
                                .replace("{wallet}", w),
                        )
                    }))
                    .child(Self::render_money_input(
                        "modal-project-allocate-amount",
                        umuryango_i18n::t(locale, "projects.allocate_amount_label"),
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
                        umuryango_i18n::t(locale, "loans.counterparty"),
                        &inputs.primary,
                        theme,
                    ))
                    .child(Self::render_money_input(
                        "modal-loan-amount",
                        umuryango_i18n::t(locale, "loans.principal"),
                        &inputs.amount,
                        theme,
                    ))
                    .child(Self::render_textarea_input(
                        format!(
                            "{} ({})",
                            umuryango_i18n::t(locale, "common.notes"),
                            umuryango_i18n::t(locale, "common.optional")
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
                                umuryango_i18n::t(locale, "loans.remaining"),
                                remaining
                            ))
                            .theme(theme),
                        ),
                    )
                    .child(Self::render_money_input(
                        "modal-repay-amount",
                        umuryango_i18n::t(locale, "loans.repay_amount"),
                        &inputs.amount,
                        theme,
                    ));
            }
            ActiveModal::AddPlan => {
                container = container
                    .child(Self::render_floating_input(
                        "modal-plan-title",
                        umuryango_i18n::t(locale, "future_plans.plan_title"),
                        &inputs.primary,
                        theme,
                    ))
                    .child(Self::render_money_input(
                        "modal-plan-cost",
                        umuryango_i18n::t(locale, "future_plans.estimated_cost"),
                        &inputs.amount,
                        theme,
                    ))
                    .child(Self::render_textarea_input(
                        umuryango_i18n::t(locale, "projects.project_description"),
                        &inputs.description,
                        theme,
                    ));
            }
            ActiveModal::AllocatePlan { .. } => {
                container = container.child(Self::render_money_input(
                    "modal-plan-allocate-amount",
                    umuryango_i18n::t(locale, "future_plans.allocate_amount"),
                    &inputs.amount,
                    theme,
                ));
            }
            ActiveModal::InviteMember => {
                container = container
                    .child(
                        PhoneInput::new("modal-invite-phone", &inputs.invite_phone)
                            .label(Translator::t(locale, terms::PHONE_NUMBER, None))
                            .height(px(44.0))
                            .radius(px(10.0))
                            .disabled(state.is_busy)
                            .theme(theme),
                    )
                    .child(
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(umuryango_i18n::t(locale, "settings.add_member_hint")),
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
                container = container.child(render_project_detail(
                    *project_id,
                    state,
                    locale,
                    theme,
                ));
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
            .child(Label::new(umuryango_i18n::t(locale, "loans.direction")).theme(theme))
            .child(
                RadioGroupContainer::new("modal-loan-direction-radio")
                    .gap(px(10.0))
                    .selected_index(selected_idx)
                    .item(
                        RadioGroupItem::new("modal-loan-dir-lent")
                            .label(umuryango_i18n::t(locale, "loans.lent_out_title"))
                            .primary_accent(true),
                    )
                    .item(
                        RadioGroupItem::new("modal-loan-dir-borrowed")
                            .label(umuryango_i18n::t(locale, "loans.borrowed_title"))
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

fn render_transaction_detail(
    tx_id: uuid::Uuid,
    state: &AppState,
    locale: Locale,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let surface = DashboardSurface::from_theme(theme);
    let Some(tx) = state.transactions.iter().find(|t| t.id == tx_id) else {
        return div()
            .py(px(12.0))
            .text_xs()
            .text_color(theme.text_muted)
            .child(umuryango_i18n::t(locale, "common.no_results"))
            .into_any_element();
    };

    let (type_label, type_color, type_bg, type_icon) = match tx.tx_type {
        TransactionType::Income => (
            umuryango_i18n::t(locale, "transactions.income"),
            surface.emerald,
            surface.emerald_tint,
            AppIcon::Income,
        ),
        TransactionType::Expense => (
            umuryango_i18n::t(locale, "transactions.expense"),
            surface.coral,
            surface.coral_tint,
            AppIcon::Expense,
        ),
        TransactionType::Handover => (
            umuryango_i18n::t(locale, "transactions.handover"),
            if surface.is_dark {
                theme.accent_secondary
            } else {
                theme.accent_primary
            },
            theme.accent_primary.opacity(0.12),
            AppIcon::Handover,
        ),
    };

    let amount_str = format_display_signed_money(
        tx.tx_type,
        tx.amount,
        &state.display_currency,
        state.currency_rate_from_rwf,
    );
    let category_str = if tx.category.trim().is_empty() {
        umuryango_i18n::t(locale, "transactions.general")
    } else {
        tx.category.clone()
    };
    let source_wallet = state.wallet_name(tx.source_wallet_id);
    let dest_wallet = tx.destination_wallet_id.map(|id| state.wallet_name(id));
    let actor = state
        .actor_name(tx.authorized_by)
        .unwrap_or_else(|| umuryango_i18n::t(locale, "wallets.unassigned_custodian"));
    let date_str = tx.tx_date.format("%Y-%m-%d · %H:%M").to_string();

    let detail_row = |label: String, value: String| {
        div()
            .w_full()
            .py(px(8.0))
            .border_b_1()
            .border_color(surface.divider)
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_right()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(value),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        // Highlighted amount + type badge header
        .child(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.tonal_bg)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            Badge::new(type_label)
                                .variant(BadgeVariant::Outline)
                                .icon_start(type_icon)
                                .bg(type_bg)
                                .text_color(type_color)
                                .theme(theme),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(date_str),
                        ),
                )
                .child(render_rwf_inline(
                    &amount_str,
                    22.0,
                    gpui_kit::FontWeight::BOLD,
                    type_color,
                    theme.text_muted,
                )),
        )
        // Structured metadata rows
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(detail_row(
                    umuryango_i18n::t(locale, "transactions.category"),
                    category_str,
                ))
                .children(tx.description.as_deref().filter(|s| !s.trim().is_empty()).map(
                    |desc| {
                        detail_row(
                            umuryango_i18n::t(locale, "transactions.description"),
                            desc.to_string(),
                        )
                    },
                ))
                .child(detail_row(
                    umuryango_i18n::t(locale, "transactions.from_wallet"),
                    source_wallet,
                ))
                .children(dest_wallet.map(|to_w| {
                    detail_row(umuryango_i18n::t(locale, "transactions.to_wallet"), to_w)
                }))
                .children(tx.paid_to.as_deref().filter(|s| !s.trim().is_empty()).map(
                    |paid| {
                        detail_row(
                            umuryango_i18n::t(locale, "transactions.paid_to"),
                            paid.to_string(),
                        )
                    },
                ))
                .child(detail_row(
                    umuryango_i18n::t(locale, "transactions.authorized_by"),
                    actor,
                )),
        )
        .into_any_element()
}

#[allow(clippy::too_many_arguments)]
fn render_loan_payment_detail(
    loan_id: uuid::Uuid,
    amount: rust_decimal::Decimal,
    paid_at: chrono::DateTime<chrono::Utc>,
    actor_name: &str,
    wallet_name: Option<&str>,
    notes: Option<&str>,
    state: &AppState,
    locale: Locale,
    theme: &SemanticTheme,
) -> gpui_kit::AnyElement {
    let surface = DashboardSurface::from_theme(theme);
    let loan = state.loans.iter().find(|l| l.id == loan_id);
    let counterparty = loan
        .map(|l| l.counterparty_name.as_str())
        .unwrap_or("—");
    let direction = loan
        .map(|l| l.direction)
        .unwrap_or(LoanDirection::Lent);

    let (dir_label, accent, tint) = match direction {
        LoanDirection::Lent => (
            umuryango_i18n::t(locale, "loans.lent_out_title"),
            surface.emerald,
            surface.emerald_tint,
        ),
        LoanDirection::Borrowed => (
            umuryango_i18n::t(locale, "loans.borrowed_title"),
            surface.coral,
            surface.coral_tint,
        ),
    };

    let (paid_by, received_label, received_val) = match direction {
        LoanDirection::Lent => (
            counterparty.to_string(),
            umuryango_i18n::t(locale, "money_page.loan_received_by"),
            actor_name.to_string(),
        ),
        LoanDirection::Borrowed => (
            actor_name.to_string(),
            umuryango_i18n::t(locale, "money_page.loan_paid_to"),
            counterparty.to_string(),
        ),
    };

    let amount_str = crate::common::currencies::format_display_money(
        amount,
        &state.display_currency,
        state.currency_rate_from_rwf,
    );
    let date_str = paid_at.format("%Y-%m-%d · %H:%M").to_string();

    let detail_row = |label: String, value: String| {
        div()
            .w_full()
            .py(px(8.0))
            .border_b_1()
            .border_color(surface.divider)
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_right()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(value),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.tonal_bg)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            Badge::new(dir_label)
                                .variant(BadgeVariant::Outline)
                                .icon_start(AppIcon::Loans)
                                .bg(tint)
                                .text_color(accent)
                                .theme(theme),
                        )
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(date_str.clone()),
                        ),
                )
                .child(render_rwf_inline(
                    &amount_str,
                    22.0,
                    gpui_kit::FontWeight::BOLD,
                    surface.emerald,
                    theme.text_muted,
                )),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(detail_row(
                    umuryango_i18n::t(locale, "money_page.loan_paid_by"),
                    paid_by,
                ))
                .child(detail_row(received_label, received_val))
                .children(wallet_name.map(|w| {
                    detail_row(
                        umuryango_i18n::t(locale, "transactions.from_wallet"),
                        w.to_string(),
                    )
                }))
                .children(
                    notes
                        .filter(|n| !n.trim().is_empty())
                        .map(|n| {
                            detail_row(
                                umuryango_i18n::t(locale, "transactions.description"),
                                n.to_string(),
                            )
                        }),
                ),
        )
        .into_any_element()
}

fn render_project_detail(
    project_id: uuid::Uuid,
    state: &AppState,
    locale: Locale,
    theme: &SemanticTheme,
) -> gpui_kit::AnyElement {
    let surface = DashboardSurface::from_theme(theme);
    let Some(project) = state.projects.iter().find(|p| p.id == project_id) else {
        return div()
            .py(px(12.0))
            .text_xs()
            .text_color(theme.text_muted)
            .child(umuryango_i18n::t(locale, "common.no_results"))
            .into_any_element();
    };

    let code = &state.display_currency;
    let rate = state.currency_rate_from_rwf;
    let pct = project.funding_pct().clamp(0, 100);
    let is_completed = project.is_completed
        || project.status == umuryango_core_domain::models::ProjectStatus::Completed;

    let allocated_str =
        crate::common::currencies::format_display_money(project.allocated_amount, code, rate);
    let target_str =
        crate::common::currencies::format_display_money(project.target_amount, code, rate);
    let remaining_str =
        crate::common::currencies::format_display_money(project.remaining_amount(), code, rate);
    let target_date_str = project
        .target_end_date
        .map(|d| d.format("%b %d, %Y").to_string())
        .unwrap_or_else(|| "—".to_string());
    let wallet_name = project
        .linked_wallet_id
        .map(|wid| state.wallet_name(wid))
        .filter(|w| w != "\u{2014}");
    let updated_str = project.updated_at.format("%b %d, %Y · %H:%M").to_string();

    let detail_row = |label: String, value: String| {
        div()
            .w_full()
            .py(px(8.0))
            .border_b_1()
            .border_color(surface.divider)
            .flex()
            .flex_row()
            .items_start()
            .justify_between()
            .gap(px(12.0))
            .child(
                div()
                    .flex_shrink_0()
                    .text_xs()
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .text_right()
                    .text_xs()
                    .font_weight(gpui_kit::FontWeight::MEDIUM)
                    .text_color(theme.text_primary)
                    .child(value),
            )
    };

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(12.0))
        .child(
            div()
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_lg())
                .bg(surface.tonal_bg)
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(
                    div()
                        .w_full()
                        .flex()
                        .flex_row()
                        .items_center()
                        .justify_between()
                        .child(
                            Badge::new(if is_completed {
                                umuryango_i18n::t(locale, "projects.status_completed")
                            } else {
                                umuryango_i18n::t(locale, "projects.tab_savings")
                            })
                            .variant(BadgeVariant::Outline)
                            .icon_start(AppIcon::FuturePlans)
                            .bg(if is_completed {
                                surface.emerald_tint
                            } else {
                                theme.accent_primary.opacity(0.12)
                            })
                            .text_color(if is_completed {
                                surface.emerald
                            } else {
                                theme.accent_primary
                            })
                            .theme(theme),
                        )
                        .child(
                            div()
                                .text_xs()
                                .font_weight(gpui_kit::FontWeight::BOLD)
                                .text_color(surface.emerald)
                                .child(format!("{pct}%")),
                        ),
                )
                .child(render_rwf_inline(
                    &allocated_str,
                    22.0,
                    gpui_kit::FontWeight::BOLD,
                    theme.text_primary,
                    theme.text_muted,
                )),
        )
        .child(
            div()
                .w_full()
                .flex()
                .flex_col()
                .child(detail_row(
                    umuryango_i18n::t(locale, "projects.target_amount"),
                    target_str,
                ))
                .child(detail_row(
                    umuryango_i18n::t(locale, "projects.remaining_short"),
                    remaining_str,
                ))
                .child(detail_row(
                    umuryango_i18n::t(locale, "projects.target_date"),
                    target_date_str,
                ))
                .children(wallet_name.map(|w| {
                    detail_row(umuryango_i18n::t(locale, "projects.linked_wallet"), w)
                }))
                .child(detail_row(
                    umuryango_i18n::t(locale, "money_page.loan_created_at"),
                    updated_str,
                ))
                .children(
                    project
                        .description
                        .as_deref()
                        .filter(|d| !d.trim().is_empty())
                        .map(|desc| {
                            detail_row(
                                umuryango_i18n::t(locale, "projects.project_description"),
                                desc.to_string(),
                            )
                        }),
                ),
        )
        .into_any_element()
}
