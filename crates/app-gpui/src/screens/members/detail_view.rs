use gpui_kit::prelude::*;
use gpui_kit::{
    ColorSpace, Context, FontWeight, InteractiveElement, IntoElement, ParentElement,
    StatefulInteractiveElement, Styled, Window, div, linear_color_stop, linear_gradient, px,
};
use umuryango_core_domain::models::FamilyRole;
use umuryango_i18n::{Locale, t};

use super::detail_metrics::MemberDetailSnapshot;
use super::detail_sections::{
    render_analytics_and_plans_grid, render_member_permissions_card, render_transactions_section,
    render_wallets_section,
};
use crate::RootView;
use crate::common::{
    Avatar, AvatarSize, Button, ButtonSize, ButtonVariant, Empty, EmptyContent, EmptyDescription,
    EmptyHeader, EmptyMedia, ScrollArea, ScrollbarMode,
};
use crate::components::dashboard::surface::{DashboardSurface, render_rwf_inline};
use crate::components::icon::AppIcon;
use crate::hooks::use_mobile::is_mobile;
use crate::screens::dashboard::formatters::DashboardLayoutTier;
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub struct MemberDetailView;

impl MemberDetailView {
    pub fn render(
        id: &'static str,
        state: &AppState,
        target_user_id: uuid::Uuid,
        theme: &SemanticTheme,
        window: &Window,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let mobile = is_mobile(window);
        let tier = DashboardLayoutTier::from_content_width(f32::from(window.viewport_size().width));
        let pad = if mobile { 14.0 } else { 24.0 };
        let gap = if mobile { 12.0 } else { 16.0 };
        let loc = state.locale;

        let Some(snap) = MemberDetailSnapshot::compute(state, target_user_id, theme) else {
            return render_not_found(id, state, mobile, pad, loc, theme, cx).into_any_element();
        };

        let mut content = div()
            .w_full()
            .max_w(px(960.0))
            .mx_auto()
            .flex()
            .flex_col()
            .gap(px(gap));

        if !mobile {
            content = content.child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_center()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        Button::new("member-detail-back-btn")
                            .variant(ButtonVariant::Outline)
                            .size(ButtonSize::Sm)
                            .icon_start(AppIcon::ArrowLeft)
                            .label(t(loc, "members.back_to_members"))
                            .theme(theme)
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.close_member_detail(cx);
                            })),
                    )
                    .child(
                        div()
                            .text_xs()
                            .font_weight(FontWeight::MEDIUM)
                            .text_color(theme.text_muted)
                            .child(t(loc, "members.detail_title")),
                    ),
            );
        }

        content = content
            .child(render_profile_hero(&snap, tier, loc, theme, cx))
            .child(render_wallets_section(&snap, tier, loc, theme, cx))
            .child(render_analytics_and_plans_grid(
                &snap, tier, gap, loc, theme, cx,
            ))
            .child(render_transactions_section(
                &snap,
                state.member_detail_tx_filter,
                mobile,
                loc,
                theme,
                cx,
            ))
            .children(
                (state.is_family_admin() && !snap.is_you)
                    .then(|| render_member_permissions_card(state, &snap, tier, loc, theme, cx)),
            );

        let pad_bottom = px(24.0) + state.safe_area.total_bottom_px();
        let pad_left = px(pad) + state.safe_area.left_px();
        let pad_right = px(pad) + state.safe_area.right_px();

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
                ScrollArea::new("member-detail-scroll")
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
                            .pt(px(pad))
                            .pb(pad_bottom)
                            .pl(pad_left)
                            .pr(pad_right);
                    })
                    .child(content),
            )
            .into_any_element()
    }
}

fn render_not_found(
    id: &'static str,
    state: &AppState,
    mobile: bool,
    pad: f32,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let pad_bottom = px(24.0) + state.safe_area.total_bottom_px();
    let pad_left = px(pad) + state.safe_area.left_px();
    let pad_right = px(pad) + state.safe_area.right_px();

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
                .pt(px(pad))
                .pb(pad_bottom)
                .pl(pad_left)
                .pr(pad_right);
        })
        .child(
            div().w_full().max_w(px(640.0)).mx_auto().child(
                Empty::new()
                    .bordered(true)
                    .p(px(if mobile { 20.0 } else { 32.0 }))
                    .rounded(theme.radius_xl())
                    .bg(theme.bg_surface)
                    .theme(theme)
                    .child(
                        EmptyHeader::new()
                            .child(EmptyMedia::from_icon(AppIcon::Members).theme(theme))
                            .child(
                                EmptyDescription::new(t(loc, "members.member_not_found"))
                                    .theme(theme),
                            ),
                    )
                    .child(
                        EmptyContent::new().child(
                            Button::new("member-not-found-back-btn")
                                .size(ButtonSize::Sm)
                                .icon_start(AppIcon::ArrowLeft)
                                .label(t(loc, "members.back_to_members"))
                                .theme(theme)
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.close_member_detail(cx);
                                })),
                        ),
                    ),
            ),
        )
}

fn render_profile_hero(
    snap: &MemberDetailSnapshot,
    tier: DashboardLayoutTier,
    loc: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let pad = if tier.is_mobile() { 16.0 } else { 20.0 };
    let role_color = match snap.role {
        FamilyRole::Head => theme.income_color,
        FamilyRole::Custodian => theme.primary_hover,
        FamilyRole::Member => theme.text_muted,
    };
    let member_id = snap.member_id;
    let next_role = snap.next_role;

    let mut role_pill = div()
        .id(format!("member-detail-role-{member_id}"))
        .px(px(10.0))
        .py(px(4.0))
        .rounded(theme.radius_md())
        .bg(role_color.opacity(0.16))
        .border_1()
        .border_color(role_color.opacity(0.45))
        .text_size(px(11.0))
        .font_weight(FontWeight::SEMIBOLD)
        .text_color(role_color)
        .child(snap.role_full_label.clone());

    if snap.can_cycle_role {
        role_pill = role_pill
            .cursor_pointer()
            .hover(|s| s.bg(role_color.opacity(0.28)))
            .on_click(cx.listener(move |this, _, _, cx| {
                this.handle_update_member_role(member_id, next_role, cx);
            }));
    }

    let rel_badge = snap.relationship_label.as_ref().map(|rel| {
        div()
            .px(px(9.0))
            .py(px(4.0))
            .rounded(theme.radius_md())
            .bg(theme.primary_deep.opacity(0.55))
            .border_1()
            .border_color(theme.primary.opacity(0.45))
            .text_size(px(11.0))
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(theme.text_primary)
            .child(rel.clone())
    });

    let mut meta_parts = vec![snap.phone.clone(), snap.wallets_count_label.clone()];
    if let Some(ref bday) = snap.birthday_label {
        meta_parts.push(bday.clone());
    }

    let surface = DashboardSurface::from_theme(theme);
    let inc_num = snap
        .income_total_text
        .trim_end_matches(" RWF")
        .trim()
        .to_string();
    let exp_num = snap
        .expense_total_text
        .trim_end_matches(" RWF")
        .trim()
        .to_string();
    let _ = pad;

    div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(14.0))
        .child(
            div()
                .w_full()
                .py(px(6.0))
                .flex()
                .flex_col()
                .items_center()
                .gap(px(10.0))
                .child(Avatar::from_profile(
                    &snap.name,
                    snap.avatar_url.as_deref(),
                    AvatarSize::Xl,
                    theme,
                ))
                .child(
                    div()
                        .text_xl()
                        .font_weight(FontWeight::BOLD)
                        .text_color(theme.text_primary)
                        .child(snap.name.clone()),
                )
                .child(
                    div()
                        .flex()
                        .flex_row()
                        .flex_wrap()
                        .items_center()
                        .justify_center()
                        .gap(px(6.0))
                        .children(rel_badge)
                        .child(role_pill),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(theme.text_muted)
                        .child(meta_parts.join(" · ")),
                ),
        )
        .child(
            div()
                .w_full()
                .grid()
                .grid_cols(2)
                .gap(px(10.0))
                .child(
                    div()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.card_bg)
                        .border_1()
                        .border_color(surface.card_border)
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(t(loc, "members.income_label")),
                        )
                        .child(render_rwf_inline(
                            &inc_num,
                            if tier.is_mobile() { 18.0 } else { 20.0 },
                            FontWeight::BOLD,
                            surface.emerald,
                            theme.text_muted,
                        )),
                )
                .child(
                    div()
                        .p(px(14.0))
                        .rounded(theme.radius_lg())
                        .bg(surface.card_bg)
                        .border_1()
                        .border_color(surface.card_border)
                        .flex()
                        .flex_col()
                        .gap(px(6.0))
                        .child(
                            div()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(t(loc, "members.expenses_label")),
                        )
                        .child(render_rwf_inline(
                            &exp_num,
                            if tier.is_mobile() { 18.0 } else { 20.0 },
                            FontWeight::BOLD,
                            surface.coral,
                            theme.text_muted,
                        )),
                ),
        )
}

fn render_kpi_box(
    label: String,
    value: String,
    subtitle: String,
    value_color: gpui_kit::Hsla,
    theme: &SemanticTheme,
) -> impl IntoElement {
    div()
        .min_w_0()
        .p(px(12.0))
        .rounded(theme.radius_lg())
        .bg(theme.bg_canvas)
        .border_1()
        .border_color(theme.border_subtle.opacity(0.85))
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(
            div()
                .truncate()
                .text_size(px(11.0))
                .font_weight(FontWeight::MEDIUM)
                .text_color(theme.text_muted)
                .child(label),
        )
        .child(
            div()
                .truncate()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(value_color)
                .child(value),
        )
        .child(
            div()
                .truncate()
                .text_size(px(10.5))
                .text_color(theme.text_muted)
                .child(subtitle),
        )
}
