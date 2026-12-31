//! Family settings subpage: edit family metadata, invite members by phone,
//! review join requests, manage roles, create or join families, and enforce creator protection.

use gpui_kit::prelude::*;
use gpui_kit::{Context, FontWeight, IntoElement, ParentElement, Styled, div, px};
use umuryango_core_domain::models::{FamilyRelationship, FamilyRole};
use umuryango_i18n::{t, t_args, t_dyn};

use super::family_setup_card;
use super::inputs::SettingsScreenInputs;
use crate::RootView;
use crate::common::{
    Avatar, AvatarSize, Badge, Button, ButtonSize, Card, CardContent, CardHeader, CardSize,
    CardTitle, Label, PhoneInput, Textarea,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::screens::auth_views::render_floating_text_input;
use crate::screens::onboarding_inputs::OnboardingInputs;
use crate::screens::onboarding_invites::{render_my_join_requests, render_pending_invites};
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub(super) fn render(
    state: &AppState,
    inputs: &SettingsScreenInputs,
    onboarding_inputs: &OnboardingInputs,
    theme: &SemanticTheme,
    mobile: bool,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let loc = state.locale;
    let busy = state.is_busy;

    let pending_invites_card =
        (!state.pending_invites.is_empty()).then(|| render_pending_invites(state, theme, cx));
    let my_join_requests_card =
        (!state.my_join_requests.is_empty()).then(|| render_my_join_requests(state, theme));

    if state.families.is_empty() {
        return div()
            .id("settings-family-empty")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .children(pending_invites_card)
            .children(my_join_requests_card)
            .child(family_setup_card::render(
                state,
                onboarding_inputs,
                theme,
                cx,
            ))
            .into_any_element();
    }

    let setup_open = state.settings_family_setup_open;
    let mut toggle_setup_btn = Button::new("settings-toggle-family-setup-btn")
        .size(ButtonSize::Sm)
        .icon_start(if setup_open {
            AppIcon::Close
        } else {
            AppIcon::Add
        })
        .label(t(loc, |m| m.members.setup_family_btn))
        .theme(theme)
        .on_click(cx.listener(|this, _, _, cx| {
            this.toggle_settings_family_setup(cx);
        }));
    if !setup_open {
        toggle_setup_btn = toggle_setup_btn.outline();
    }

    if !state.settings_family_detail_open {
        let header_row = div()
            .w_full()
            .flex()
            .flex_row()
            .flex_wrap()
            .items_center()
            .justify_between()
            .gap(px(8.0))
            .child(
                div()
                    .text_sm()
                    .font_weight(FontWeight::BOLD)
                    .text_color(theme.text_primary)
                    .child(t(loc, |m| m.settings.family_title)),
            )
            .child(toggle_setup_btn);

        let family_cards = state.families.iter().map(|fam| {
            let fam_id = fam.id;
            let role_label = match fam.role {
                FamilyRole::Head => t(loc, |m| m.members.role_head_short),
                FamilyRole::Custodian => t(loc, |m| m.members.role_custodian_short),
                FamilyRole::Member => t(loc, |m| m.members.role_member_short),
            };
            let subtitle = fam
                .description
                .as_deref()
                .map(str::trim)
                .filter(|s| !s.is_empty())
                .map(ToOwned::to_owned)
                .or_else(|| fam.invite_code.clone())
                .unwrap_or_default();
            let hover_bg = theme.bg_canvas;

            div()
                .id(format!("settings-family-list-card-{fam_id}"))
                .w_full()
                .p(px(14.0))
                .rounded(theme.radius_xl())
                .bg(theme.bg_surface)
                .border_1()
                .border_color(theme.border_subtle)
                .cursor_pointer()
                .hover(move |s| s.bg(hover_bg.opacity(0.65)))
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(12.0))
                .on_click(cx.listener(move |this, _, _, cx| {
                    this.select_settings_family(fam_id, cx);
                }))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .flex()
                        .flex_col()
                        .gap(px(4.0))
                        .child(
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(8.0))
                                .child(
                                    div()
                                        .text_sm()
                                        .font_weight(FontWeight::BOLD)
                                        .text_color(theme.text_primary)
                                        .truncate()
                                        .child(fam.name.clone()),
                                )
                                .child(Badge::new(role_label).secondary().theme(theme)),
                        )
                        .children((!subtitle.is_empty()).then(|| {
                            div()
                                .w_full()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .truncate()
                                .child(subtitle)
                        })),
                )
                .child(app_icon(
                    AppIcon::ChevronRight,
                    IconSize::Sm,
                    IconTone::Muted,
                    theme,
                ))
        });

        return div()
            .id("settings-family-list-view")
            .w_full()
            .flex()
            .flex_col()
            .gap(px(14.0))
            .children(pending_invites_card)
            .children(my_join_requests_card)
            .child(header_row)
            .children(
                setup_open.then(|| family_setup_card::render(state, onboarding_inputs, theme, cx)),
            )
            .children(family_cards)
            .into_any_element();
    }

    let selected_fam = state
        .settings_family_id
        .and_then(|id| state.families.iter().find(|f| f.id == id))
        .or_else(|| {
            state
                .active_family_id
                .and_then(|id| state.families.iter().find(|f| f.id == id))
        })
        .unwrap_or(&state.families[0]);

    let fam_id = selected_fam.id;
    let is_head = selected_fam.role == FamilyRole::Head;
    let creator_id = selected_fam.created_by;
    let invite_code = selected_fam.invite_code.clone();

    let admin_cards = if is_head {
        let code_banner = invite_code.map(|code| {
            let feedback = t(loc, |m| m.members.code_copied);
            let code_for_copy = code.clone();
            div()
                .flex()
                .flex_row()
                .items_center()
                .justify_between()
                .gap(px(10.0))
                .p(px(12.0))
                .rounded(theme.radius_md())
                .bg(theme.bg_canvas)
                .border_1()
                .border_color(theme.border_subtle)
                .child(
                    div()
                        .flex()
                        .flex_col()
                        .gap(px(2.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(t(loc, |m| m.members.invite_code_label)),
                        )
                        .child(
                            div()
                                .text_base()
                                .font_weight(FontWeight::BOLD)
                                .text_color(theme.accent_primary)
                                .child(code),
                        ),
                )
                .child(
                    Button::new("settings-copy-fam-code")
                        .outline()
                        .size(ButtonSize::Sm)
                        .icon_start(AppIcon::Copy)
                        .label(t(loc, |m| m.members.copy_code))
                        .theme(theme)
                        .on_click(cx.listener(move |this, _, _, cx| {
                            this.copy_to_clipboard(code_for_copy.clone(), feedback.clone(), cx);
                        })),
                )
        });

        let add_member_row = if mobile {
            div()
                .flex()
                .flex_col()
                .gap(px(10.0))
                .child(
                    PhoneInput::new("settings-fam-invite-phone", &inputs.family_invite_phone)
                        .height(px(40.0))
                        .radius(theme.radius_md())
                        .disabled(busy)
                        .theme(theme),
                )
                .child(
                    Button::new("settings-add-member-btn")
                        .w_full()
                        .icon_start(AppIcon::UserPlus)
                        .label(t(loc, |m| m.settings.add_member_btn))
                        .loading(busy)
                        .disabled(busy)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.invite_family_leader(cx);
                        })),
                )
        } else {
            div()
                .flex()
                .flex_row()
                .items_end()
                .gap(px(10.0))
                .child(
                    div().flex_1().child(
                        PhoneInput::new("settings-fam-invite-phone", &inputs.family_invite_phone)
                            .height(px(40.0))
                            .radius(theme.radius_md())
                            .disabled(busy)
                            .theme(theme),
                    ),
                )
                .child(
                    Button::new("settings-add-member-btn")
                        .icon_start(AppIcon::UserPlus)
                        .label(t(loc, |m| m.settings.add_member_btn))
                        .loading(busy)
                        .disabled(busy)
                        .theme(theme)
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.invite_family_leader(cx);
                        })),
                )
        };

        Some(
            div()
                .flex()
                .flex_col()
                .gap(px(14.0))
                .child(
                    Card::new()
                        .size(CardSize::Sm)
                        .gap(px(12.0))
                        .py(px(16.0))
                        .border_1()
                        .border_color(theme.border_subtle)
                        .theme(theme)
                        .child(
                            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                                CardTitle::new(t(loc, |m| m.settings.family_details))
                                    .text_base()
                                    .theme(theme),
                            ),
                        )
                        .child(
                            CardContent::new()
                                .size(CardSize::Sm)
                                .flex()
                                .flex_col()
                                .gap(px(12.0))
                                .child(
                                    render_floating_text_input(
                                        "settings-fam-name-input",
                                        t(loc, |m| m.onboarding.family_name),
                                        &inputs.family_name,
                                        busy,
                                        theme,
                                    )
                                    .on_surface()
                                    .label_bg(theme.bg_surface),
                                )
                                .child(
                                    div()
                                        .flex()
                                        .flex_col()
                                        .gap(px(6.0))
                                        .child(
                                            Label::new(t(loc, |m| m.common.description))
                                                .theme(theme),
                                        )
                                        .child(
                                            Textarea::new(&inputs.family_desc)
                                                .outlined(true)
                                                .disabled(busy)
                                                .theme(theme),
                                        ),
                                )
                                .children(code_banner)
                                .child(
                                    Button::new("settings-save-family-btn")
                                        .w_full()
                                        .icon_start(AppIcon::Check)
                                        .label(t(loc, |m| m.settings.save_family))
                                        .loading(busy)
                                        .disabled(busy)
                                        .theme(theme)
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.save_family_settings(cx);
                                        })),
                                ),
                        ),
                )
                .child(
                    Card::new()
                        .size(CardSize::Sm)
                        .gap(px(10.0))
                        .py(px(16.0))
                        .border_1()
                        .border_color(theme.border_subtle)
                        .theme(theme)
                        .child(
                            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                                CardTitle::new(t(loc, |m| m.settings.add_member_title))
                                    .text_base()
                                    .theme(theme),
                            ),
                        )
                        .child(
                            CardContent::new()
                                .size(CardSize::Sm)
                                .flex()
                                .flex_col()
                                .gap(px(10.0))
                                .child(
                                    div()
                                        .text_xs()
                                        .text_color(theme.text_muted)
                                        .child(t(loc, |m| m.settings.add_member_hint)),
                                )
                                .child(add_member_row),
                        ),
                ),
        )
    } else {
        Some(
            div().child(
                Card::new()
                    .size(CardSize::Sm)
                    .py(px(16.0))
                    .border_1()
                    .border_color(theme.border_subtle)
                    .theme(theme)
                    .child(
                        CardContent::new()
                            .size(CardSize::Sm)
                            .flex()
                            .flex_col()
                            .gap(px(6.0))
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(selected_fam.name.clone()),
                            )
                            .children(
                                selected_fam
                                    .description
                                    .clone()
                                    .map(|d| div().text_xs().text_color(theme.text_muted).child(d)),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(t(loc, |m| m.settings.family_admin_only_hint)),
                            ),
                    ),
            ),
        )
    };

    let join_requests_card = (!state.settings_family_join_requests.is_empty()).then(|| {
        Card::new()
            .size(CardSize::Sm)
            .gap(px(12.0))
            .py(px(16.0))
            .border_1()
            .border_color(theme.primary.opacity(0.45))
            .theme(theme)
            .child(
                CardHeader::new().size(CardSize::Sm).theme(theme).child(
                    CardTitle::new(format!(
                        "{} ({})",
                        t(loc, |m| m.members.join_requests_title),
                        state.settings_family_join_requests.len()
                    ))
                    .text_base()
                    .theme(theme),
                ),
            )
            .child(
                CardContent::new()
                    .size(CardSize::Sm)
                    .flex()
                    .flex_col()
                    .gap(px(10.0))
                    .children(state.settings_family_join_requests.iter().map(|req| {
                        let req_id = req.id;
                        let role_label = req
                            .relationship_role
                            .as_deref()
                            .filter(|s| !s.trim().is_empty())
                            .map(|raw| {
                                FamilyRelationship::from_slug(raw)
                                    .map(|r| t_dyn(loc, r.i18n_key()))
                                    .unwrap_or_else(|| raw.to_string())
                            })
                            .unwrap_or_else(|| t_dyn(loc, FamilyRelationship::Other.i18n_key()));

                        let actions = if is_head {
                            div()
                                .flex()
                                .flex_row()
                                .items_center()
                                .gap(px(6.0))
                                .flex_shrink_0()
                                .child(
                                    Button::new(format!("settings-accept-req-{req_id}"))
                                        .size(ButtonSize::Xs)
                                        .icon_start(AppIcon::Check)
                                        .label(t(loc, |m| m.members.accept_request_btn))
                                        .bg(theme.income_color)
                                        .disabled(busy)
                                        .theme(theme)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.handle_accept_join_request(fam_id, req_id, cx);
                                        })),
                                )
                                .child(
                                    Button::new(format!("settings-decline-req-{req_id}"))
                                        .destructive()
                                        .size(ButtonSize::Xs)
                                        .icon_start(AppIcon::Close)
                                        .label(t(loc, |m| m.members.decline_request_btn))
                                        .disabled(busy)
                                        .theme(theme)
                                        .on_click(cx.listener(move |this, _, _, cx| {
                                            this.handle_decline_join_request(fam_id, req_id, cx);
                                        })),
                                )
                                .into_any_element()
                        } else {
                            Badge::new(t(loc, |m| m.members.pending_approval_badge))
                                .secondary()
                                .theme(theme)
                                .into_any_element()
                        };

                        div()
                            .id(format!("settings-join-req-row-{req_id}"))
                            .w_full()
                            .p(px(12.0))
                            .rounded(theme.radius_lg())
                            .bg(theme.bg_canvas)
                            .border_1()
                            .border_color(theme.border_subtle.opacity(0.65))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(10.0))
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(10.0))
                                            .min_w_0()
                                            .flex_1()
                                            .child(Avatar::from_profile(
                                                &req.full_name,
                                                req.avatar_url.as_deref(),
                                                AvatarSize::Default,
                                                theme,
                                            ))
                                            .child(
                                                div()
                                                    .flex()
                                                    .flex_col()
                                                    .min_w_0()
                                                    .child(
                                                        div()
                                                            .text_sm()
                                                            .font_weight(FontWeight::SEMIBOLD)
                                                            .text_color(theme.text_primary)
                                                            .truncate()
                                                            .child(req.full_name.clone()),
                                                    )
                                                    .child(
                                                        div()
                                                            .text_xs()
                                                            .text_color(theme.text_muted)
                                                            .truncate()
                                                            .child(req.phone.clone()),
                                                    ),
                                            ),
                                    )
                                    .child(Badge::new(role_label).secondary().theme(theme)),
                            )
                            .child(div().flex().justify_end().child(actions))
                    })),
            )
    });

    let members_count = state.settings_family_members.len();
    let members_card = Card::new()
        .size(CardSize::Sm)
        .gap(px(12.0))
        .py(px(16.0))
        .border_1()
        .border_color(theme.border_subtle)
        .theme(theme)
        .child(
            CardHeader::new().size(CardSize::Sm).theme(theme).child(
                CardTitle::new(t_args(
                    loc,
                    |m| m.dashboard.members_count_title,
                    &[("count", &members_count.to_string())],
                ))
                .text_base()
                .theme(theme),
            ),
        )
        .child(
            CardContent::new()
                .size(CardSize::Sm)
                .flex()
                .flex_col()
                .gap(px(10.0))
                .children(if state.settings_family_members.is_empty() {
                    vec![
                        div()
                            .text_xs()
                            .text_color(theme.text_muted)
                            .child(t(loc, |m| m.members.no_members))
                            .into_any_element(),
                    ]
                } else {
                    state
                        .settings_family_members
                        .iter()
                        .map(|member| {
                            let member_id = member.id;
                            let is_creator = creator_id == Some(member.user_id);
                            let role_short = match member.role {
                                FamilyRole::Head => t(loc, |m| m.members.role_head_short),
                                FamilyRole::Custodian => t(loc, |m| m.members.role_custodian_short),
                                FamilyRole::Member => t(loc, |m| m.members.role_member_short),
                            };
                            let action_controls = if is_head && !is_creator {
                                let role_buttons = [
                                    (FamilyRole::Head, "members.role_head_short"),
                                    (FamilyRole::Custodian, "members.role_custodian_short"),
                                    (FamilyRole::Member, "members.role_member_short"),
                                ]
                                .into_iter()
                                .map(|(r, r_key)| {
                                    let selected = member.role == r;
                                    let mut btn = Button::new(format!(
                                        "settings-role-{member_id}-{}",
                                        r.as_str()
                                    ))
                                    .size(ButtonSize::Xs)
                                    .label(t_dyn(loc, r_key))
                                    .disabled(busy || selected)
                                    .theme(theme)
                                    .on_click(cx.listener(move |this, _, _, cx| {
                                        this.update_settings_member_role(fam_id, member_id, r, cx);
                                    }));
                                    if !selected {
                                        btn = btn.outline();
                                    }
                                    btn
                                });
                                Some(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .flex_wrap()
                                        .items_center()
                                        .gap(px(6.0))
                                        .pt(px(4.0))
                                        .children(role_buttons)
                                        .child(
                                            Button::new(format!(
                                                "settings-remove-member-{member_id}"
                                            ))
                                            .destructive()
                                            .size(ButtonSize::Xs)
                                            .icon_start(AppIcon::UserRemove)
                                            .label(t(loc, |m| m.settings.remove_member))
                                            .disabled(busy)
                                            .theme(theme)
                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                this.remove_settings_member(fam_id, member_id, cx);
                                            })),
                                        ),
                                )
                            } else {
                                None
                            };

                            div()
                                .id(format!("settings-member-row-{member_id}"))
                                .w_full()
                                .p(px(12.0))
                                .rounded(theme.radius_lg())
                                .bg(theme.bg_canvas)
                                .border_1()
                                .border_color(theme.border_subtle.opacity(0.65))
                                .flex()
                                .flex_col()
                                .gap(px(6.0))
                                .child(
                                    div()
                                        .flex()
                                        .flex_row()
                                        .items_center()
                                        .justify_between()
                                        .gap(px(10.0))
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(10.0))
                                                .min_w_0()
                                                .flex_1()
                                                .child(Avatar::from_profile(
                                                    &member.full_name,
                                                    member.avatar_url.as_deref(),
                                                    AvatarSize::Default,
                                                    theme,
                                                ))
                                                .child(
                                                    div()
                                                        .flex()
                                                        .flex_col()
                                                        .min_w_0()
                                                        .child(
                                                            div()
                                                                .text_sm()
                                                                .font_weight(FontWeight::SEMIBOLD)
                                                                .text_color(theme.text_primary)
                                                                .truncate()
                                                                .child(member.full_name.clone()),
                                                        )
                                                        .child(
                                                            div()
                                                                .text_xs()
                                                                .text_color(theme.text_muted)
                                                                .truncate()
                                                                .child(member.phone.clone()),
                                                        ),
                                                ),
                                        )
                                        .child(
                                            div()
                                                .flex()
                                                .flex_row()
                                                .items_center()
                                                .gap(px(6.0))
                                                .flex_shrink_0()
                                                .children(is_creator.then(|| {
                                                    Badge::new(t(loc, |m| m.settings.creator_badge))
                                                        .icon_start(AppIcon::Shield)
                                                        .theme(theme)
                                                }))
                                                .child(
                                                    Badge::new(role_short).secondary().theme(theme),
                                                ),
                                        ),
                                )
                                .children(action_controls)
                                .into_any_element()
                        })
                        .collect()
                }),
        );

    div()
        .id("settings-family-view")
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .children(admin_cards)
        .children(join_requests_card)
        .child(members_card)
        .into_any_element()
}
