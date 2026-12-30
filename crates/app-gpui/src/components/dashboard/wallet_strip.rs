use gpui_kit::{
    AnyElement, App, Context, ElementId, FontWeight, InteractiveElement, IntoElement,
    ParentElement, RenderOnce, ScrollEvent, ScrollHandle, StatefulInteractiveElement, Styled,
    Window, div, point, px,
};
use umuryango_i18n::{Locale, t};
use uuid::Uuid;

use super::surface::{DashboardSurface, render_capsule_bar, render_icon_well, render_rwf_inline};
use crate::RootView;
use crate::common::{Avatar, AvatarSize, Button, ButtonSize, ButtonVariant};
use crate::components::icon::{AppIcon, IconSize};
use crate::screens::dashboard::formatters::DashboardLayoutTier;
use crate::state::{ActiveModal, Screen};
use crate::theme::SemanticTheme;

const MOBILE_TILE_WIDTH_PX: f32 = 228.0;
const MOBILE_TILE_GAP_PX: f32 = 10.0;
const MOBILE_SCROLL_STEP_PX: f32 = MOBILE_TILE_WIDTH_PX + MOBILE_TILE_GAP_PX;

/// Visual variant for [`WalletStrip`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum WalletStripVariant {
    /// Family scope: custodian avatar + short name + recency, `{Wallet} · {CHANNEL}`, bold balance + share bar.
    FamilyCustody,
    /// Personal scope: channel icon + `{CHANNEL}`, `{Wallet}`, bold balance + recency + share bar.
    PersonalWallets,
}

/// Pre-formatted wallet card item rendered by [`WalletStrip`].
#[derive(Debug, Clone)]
pub struct WalletStripItem {
    pub id: Uuid,
    pub name: String,
    pub channel_upper: String,
    pub channel_icon: AppIcon,
    pub balance_text: String,
    pub share_pct: i32,
    pub recency_label: String,
    pub custodian_name: String,
    pub custodian_short_name: String,
    pub custodian_avatar_url: Option<String>,
}

/// Computes the target `offset.x` after stepping one wallet tile left (`direction > 0.0`)
/// or right (`direction < 0.0`).
fn compute_horizontal_step(current_x: f32, max_x: f32, direction: f32) -> f32 {
    if direction > 0.0 {
        (current_x + MOBILE_SCROLL_STEP_PX).min(0.0)
    } else if direction < 0.0 {
        let next = current_x - MOBILE_SCROLL_STEP_PX;
        if max_x > 1.0 { next.max(-max_x) } else { next }
    } else {
        current_x
    }
}

/// Returns `true` when a scroll gesture is predominantly horizontal so the strip consumes it
/// instead of letting it bubble to the outer vertical page scroller.
fn should_consume_horizontal_scroll(delta_x: f32, delta_y: f32) -> bool {
    let abs_x = delta_x.abs();
    abs_x > 0.0 && abs_x >= delta_y.abs()
}

/// Responsive wallet strip: horizontal scroll strip on mobile, 2/3-col grid on Tablet/Desktop.
pub struct WalletStrip;

impl WalletStrip {
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        id: &'static str,
        wallets: &[WalletStripItem],
        variant: WalletStripVariant,
        tier: DashboardLayoutTier,
        can_create_wallet: bool,
        locale: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let surface = DashboardSurface::from_theme(theme);
        let is_mobile = tier.is_mobile();
        let title = match variant {
            WalletStripVariant::FamilyCustody => t(locale, |m| m.dashboard.custody_breakdown_title),
            WalletStripVariant::PersonalWallets => t(locale, |m| m.dashboard.my_wallets_title),
        };
        let channels_label = matches!(variant, WalletStripVariant::PersonalWallets).then(|| {
            if wallets.len() == 1 {
                t(locale, |m| m.dashboard.private_channels_single)
            } else {
                t(locale, |m| m.dashboard.private_channels_count)
                    .replace("{count}", &wallets.len().to_string())
            }
        });

        let add_wallet_action = (is_mobile && can_create_wallet).then(|| {
            Button::new(format!("{id}-header-add-wallet"))
                .variant(ButtonVariant::Outline)
                .size(ButtonSize::Xs)
                .icon_start(AppIcon::Add)
                .label(t(locale, |m| m.wallets.add_wallet))
                .theme(theme)
                .on_click(cx.listener(|this, _, window, cx| {
                    this.open_modal(ActiveModal::AddWallet, window, cx);
                }))
                .into_any_element()
        });

        if is_mobile && !wallets.is_empty() {
            let tiles = wallets
                .iter()
                .map(|item| {
                    render_wallet_tile(item, variant, true, locale, &surface, theme, cx)
                        .into_any_element()
                })
                .collect();

            return MobileWalletStrip {
                id,
                title,
                channels_label,
                action: add_wallet_action,
                tiles,
                theme: theme.clone(),
            }
            .into_any_element();
        }

        let header = render_strip_header(
            &title,
            channels_label.as_deref(),
            add_wallet_action,
            None,
            theme,
        );

        let body = if wallets.is_empty() && !can_create_wallet {
            div()
                .w_full()
                .p(px(18.0))
                .rounded(theme.radius_2xl())
                .bg(surface.card_bg)
                .border_1()
                .border_color(surface.card_border)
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
                        .gap(px(12.0))
                        .child(render_icon_well(
                            AppIcon::PersonalWallet,
                            IconSize::Md,
                            surface.tonal_bg,
                            theme.text_muted,
                            36.0,
                            10.0,
                        ))
                        .child(
                            div()
                                .flex_1()
                                .min_w_0()
                                .text_xs()
                                .text_color(theme.text_muted)
                                .child(t(locale, |m| m.wallets.no_wallets)),
                        ),
                )
                .into_any_element()
        } else {
            let cols = match tier {
                DashboardLayoutTier::Wide => 3,
                _ => 2,
            };
            let mut grid = div()
                .w_full()
                .grid()
                .grid_cols(cols)
                .gap(px(12.0))
                .children(wallets.iter().map(|item| {
                    render_wallet_tile(item, variant, false, locale, &surface, theme, cx)
                        .into_any_element()
                }));

            if can_create_wallet {
                grid = grid.child(render_add_wallet_slot(id, locale, &surface, theme, cx));
            }

            grid.into_any_element()
        };

        div()
            .id(id)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(header)
            .child(body)
            .into_any_element()
    }
}

#[derive(IntoElement)]
struct MobileWalletStrip {
    id: &'static str,
    title: String,
    channels_label: Option<String>,
    action: Option<AnyElement>,
    tiles: Vec<AnyElement>,
    theme: SemanticTheme,
}

impl RenderOnce for MobileWalletStrip {
    fn render(self, window: &mut Window, cx: &mut App) -> impl IntoElement {
        let scroll_state = window.use_keyed_state(
            ElementId::Name(format!("{}-scroll-handle", self.id).into()),
            cx,
            |_, _| ScrollHandle::new(),
        );
        let scroll_handle = scroll_state.read(cx).clone();

        let current_offset = scroll_handle.offset();
        let current_x = f32::from(current_offset.x);
        let bounds_w = f32::from(scroll_handle.bounds().size.width);
        let max_x = f32::from(scroll_handle.max_offset().x);
        let tile_count = self.tiles.len();
        let layout_measured = bounds_w > 0.0;
        let show_controls = if layout_measured {
            max_x > 1.0
        } else {
            tile_count > 1
        };
        let can_scroll_left = current_x < -1.0;
        let can_scroll_right = if layout_measured {
            max_x > 1.0 && current_x > -(max_x - 1.0)
        } else {
            tile_count > 1
        };

        let controls = show_controls.then(|| {
            let left_handle = scroll_handle.clone();
            let right_handle = scroll_handle.clone();
            div()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(4.0))
                .child(
                    Button::new(format!("{}-scroll-left", self.id))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::IconXs)
                        .icon(AppIcon::ChevronLeft)
                        .disabled(!can_scroll_left)
                        .theme(&self.theme)
                        .on_click(move |_, window, _| {
                            let cur = left_handle.offset();
                            let next_x = compute_horizontal_step(
                                f32::from(cur.x),
                                f32::from(left_handle.max_offset().x),
                                1.0,
                            );
                            left_handle.set_offset(point(px(next_x), cur.y));
                            window.refresh();
                        }),
                )
                .child(
                    Button::new(format!("{}-scroll-right", self.id))
                        .variant(ButtonVariant::Outline)
                        .size(ButtonSize::IconXs)
                        .icon(AppIcon::ChevronRight)
                        .disabled(!can_scroll_right)
                        .theme(&self.theme)
                        .on_click(move |_, window, _| {
                            let cur = right_handle.offset();
                            let next_x = compute_horizontal_step(
                                f32::from(cur.x),
                                f32::from(right_handle.max_offset().x),
                                -1.0,
                            );
                            right_handle.set_offset(point(px(next_x), cur.y));
                            window.refresh();
                        }),
                )
                .into_any_element()
        });

        let header = render_strip_header(
            &self.title,
            self.channels_label.as_deref(),
            self.action,
            controls,
            &self.theme,
        );

        let strip = div()
            .id(format!("{}-scroll", self.id))
            .w_full()
            .track_scroll(&scroll_handle)
            .overflow_x_scroll()
            .restrict_scroll_to_axis()
            .on_scroll(move |event: &ScrollEvent, window, cx| {
                let delta = event.delta.pixel_delta(window.line_height());
                if should_consume_horizontal_scroll(f32::from(delta.x), f32::from(delta.y)) {
                    cx.stop_propagation();
                }
            })
            .flex()
            .flex_row()
            .gap(px(MOBILE_TILE_GAP_PX))
            .children(self.tiles);

        div()
            .id(self.id)
            .w_full()
            .flex()
            .flex_col()
            .gap(px(10.0))
            .child(header)
            .child(strip)
    }
}

fn render_strip_header(
    title: &str,
    channels_label: Option<&str>,
    action: Option<AnyElement>,
    controls: Option<AnyElement>,
    theme: &SemanticTheme,
) -> impl IntoElement {
    let mut right = div()
        .flex_shrink_0()
        .flex()
        .flex_row()
        .items_center()
        .gap(px(8.0));
    let mut has_right = false;

    if let Some(label) = channels_label {
        has_right = true;
        right = right.child(
            div()
                .text_xs()
                .text_color(theme.text_muted)
                .child(label.to_string()),
        );
    }

    if let Some(act) = action {
        has_right = true;
        right = right.child(act);
    }

    if let Some(ctrl) = controls {
        has_right = true;
        right = right.child(ctrl);
    }

    div()
        .w_full()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(8.0))
        .child(
            div()
                .min_w_0()
                .flex_1()
                .truncate()
                .text_sm()
                .font_weight(FontWeight::BOLD)
                .text_color(theme.text_primary)
                .child(title.to_string()),
        )
        .children(has_right.then_some(right))
}

fn render_wallet_tile(
    item: &WalletStripItem,
    variant: WalletStripVariant,
    is_mobile: bool,
    locale: Locale,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let hover_bg = surface.tonal_hover_bg;
    let hover_border = theme.primary_hover.opacity(0.45);
    let share_ratio = (item.share_pct.clamp(0, 100) as f32) / 100.0;
    let share_label = t(locale, |m| m.dashboard.custody_share_pct)
        .replace("{pct}", &item.share_pct.clamp(0, 100).to_string());

    let mut card = div()
        .id(format!("dash-wallet-{}", item.id))
        .p(px(16.0))
        .rounded(theme.radius_2xl())
        .bg(surface.card_bg)
        .border_1()
        .border_color(surface.card_border)
        .flex()
        .flex_col()
        .justify_between()
        .gap(px(12.0))
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).border_color(hover_border))
        .on_click(cx.listener(|this, _, _, cx| {
            this.select_screen(Screen::Transactions, cx);
        }));

    if is_mobile {
        card = card.w(px(MOBILE_TILE_WIDTH_PX)).flex_shrink_0();
    } else {
        card = card.w_full().min_w_0();
    }

    let channel_badge = render_icon_well(
        item.channel_icon,
        IconSize::Sm,
        surface.tonal_bg,
        theme.text_secondary,
        32.0,
        10.0,
    );

    let recency_pill = div()
        .flex_shrink_0()
        .px(px(8.0))
        .py(px(3.0))
        .rounded(theme.radius_sm())
        .bg(surface.tonal_bg)
        .text_xs()
        .font_weight(FontWeight::MEDIUM)
        .text_color(theme.text_muted)
        .child(item.recency_label.clone());

    let share_footer = div()
        .w_full()
        .flex()
        .flex_col()
        .gap(px(6.0))
        .child(
            div()
                .w_full()
                .flex()
                .flex_row()
                .items_baseline()
                .justify_between()
                .gap(px(8.0))
                .child(render_rwf_inline(
                    &item.balance_text,
                    17.0,
                    FontWeight::BOLD,
                    theme.text_primary,
                    theme.text_muted,
                ))
                .child(
                    div()
                        .flex_shrink_0()
                        .text_xs()
                        .font_weight(FontWeight::SEMIBOLD)
                        .text_color(theme.text_muted)
                        .child(share_label),
                ),
        )
        .child(render_capsule_bar(
            share_ratio,
            5.0,
            surface.track_bg,
            theme.primary_hover,
        ));

    match variant {
        WalletStripVariant::FamilyCustody => card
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
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(Avatar::from_profile(
                                &item.custodian_name,
                                item.custodian_avatar_url.as_deref(),
                                AvatarSize::Sm,
                                theme,
                            ))
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.0))
                                    .child(
                                        div()
                                            .w_full()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            .child(item.custodian_short_name.clone()),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .truncate()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(format!(
                                                "{} · {}",
                                                item.name, item.channel_upper
                                            )),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(6.0))
                            .child(recency_pill)
                            .child(channel_badge),
                    ),
            )
            .child(share_footer),
        WalletStripVariant::PersonalWallets => card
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
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(10.0))
                            .child(channel_badge)
                            .child(
                                div()
                                    .min_w_0()
                                    .flex_1()
                                    .flex()
                                    .flex_col()
                                    .gap(px(1.0))
                                    .child(
                                        div()
                                            .w_full()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::BOLD)
                                            .text_color(theme.text_primary)
                                            .child(item.name.clone()),
                                    )
                                    .child(
                                        div()
                                            .w_full()
                                            .truncate()
                                            .text_xs()
                                            .font_weight(FontWeight::SEMIBOLD)
                                            .text_color(theme.text_muted)
                                            .child(item.channel_upper.clone()),
                                    ),
                            ),
                    )
                    .child(recency_pill),
            )
            .child(share_footer),
    }
}

fn render_add_wallet_slot(
    id: &'static str,
    locale: Locale,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> AnyElement {
    let hover_bg = surface.tonal_hover_bg;
    let hover_border = theme.primary_hover.opacity(0.45);
    div()
        .id(format!("{id}-add-wallet-slot"))
        .w_full()
        .min_w_0()
        .min_h(px(108.0))
        .p(px(16.0))
        .rounded(theme.radius_2xl())
        .bg(surface.tonal_bg.opacity(0.65))
        .border_1()
        .border_color(surface.card_border)
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg).border_color(hover_border))
        .on_click(cx.listener(|this, _, window, cx| {
            this.open_modal(ActiveModal::AddWallet, window, cx);
        }))
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap(px(8.0))
        .child(render_icon_well(
            AppIcon::Add,
            IconSize::Sm,
            surface.track_bg,
            theme.text_secondary,
            32.0,
            10.0,
        ))
        .child(
            div()
                .text_xs()
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_secondary)
                .child(t(locale, |m| m.wallets.add_wallet)),
        )
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::{MOBILE_SCROLL_STEP_PX, compute_horizontal_step, should_consume_horizontal_scroll};

    #[test]
    fn horizontal_step_scrolls_and_clamps_within_bounds() {
        assert_eq!(
            compute_horizontal_step(0.0, 500.0, -1.0),
            -MOBILE_SCROLL_STEP_PX
        );
        assert_eq!(compute_horizontal_step(-350.0, 400.0, -1.0), -400.0);
        assert_eq!(
            compute_horizontal_step(-350.0, 400.0, 1.0),
            -350.0 + MOBILE_SCROLL_STEP_PX
        );
        assert_eq!(compute_horizontal_step(-50.0, 400.0, 1.0), 0.0);
    }

    #[test]
    fn horizontal_scroll_consumption_ignores_vertical_dominant_gestures() {
        assert!(should_consume_horizontal_scroll(-24.0, 0.0));
        assert!(should_consume_horizontal_scroll(18.0, -6.0));
        assert!(!should_consume_horizontal_scroll(0.0, -32.0));
        assert!(!should_consume_horizontal_scroll(4.0, -28.0));
        assert!(!should_consume_horizontal_scroll(0.0, 0.0));
    }
}
