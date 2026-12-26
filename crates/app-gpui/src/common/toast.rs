//! Royal Purple & Gold brand-themed Toast notification stack and manager primitives.
//!
//! - `ToastViewport`: `top-4 inset-x-4 max-w-sm mx-auto` on small screens (`< 768px`),
//!   `bottom-4 right-4 max-w-sm` on larger screens (`>= 768px`) via `is_mobile`
//! - `Toast`: Royal Purple brand surface (`primary_deep` in Dark Mode, soft `primary` tint in Light Mode)
//!   with variant-aware main-color borders (`primary`, `primary_hover`, `accent_secondary`)
//! - `ToastIcon`: `32px` rounded badge well anchored in Royal Gold (`Success`, `Warning`) and
//!   Royal Purple (`Info`, `Loading`), plus high-contrast crimson (`Error`)
//! - Auto-dismisses after [`TOAST_DURATION`] (`10s`) by default.

use std::rc::Rc;

use gpui_kit::component::StyledExt as _;
pub use gpui_kit::component::notification::{
    Notification as KitNotification, NotificationList as KitNotificationList,
    NotificationSettings as KitNotificationSettings, NotificationType as KitNotificationType,
};
use gpui_kit::{
    AnyElement, App, ClickEvent, ElementId, Entity, FontWeight, Hsla, InteractiveElement,
    IntoElement, MouseButton, ParentElement, RenderOnce, SharedString, StatefulInteractiveElement,
    StyleRefinement, Styled, Window, div, hsla, px, svg,
};

pub use super::toast_manager::{
    TOAST_DURATION, ToastManager, ToastRecord, ToastType, create_toast_manager,
};
use crate::common::button::{Button, ButtonSize};
use crate::common::dialog::DialogPortal;
use crate::common::spinner::Spinner;
use crate::common::utils::{PresetTokens, overlay_surface_shadow};
use crate::components::icon::{AppIcon, IconSize};
use crate::hooks::use_mobile::{Breakpoint, is_mobile};
use crate::safe_area::SafeAreaInsets;
use crate::theme::{FONT_FAMILY, SemanticTheme};

fn resolve_theme(explicit: Option<&SemanticTheme>, cx: &App) -> SemanticTheme {
    crate::common::utils::resolve_theme(explicit, cx)
}

/// Brand-anchored Royal Purple & Royal Gold color tokens for [`Toast`] variants.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ToastPalette {
    pub surface_bg: Hsla,
    pub border: Hsla,
    pub title_fg: Hsla,
    pub desc_fg: Hsla,
    pub icon_well_bg: Hsla,
    pub icon_well_border: Hsla,
    pub icon_fg: Hsla,
    pub close_hover_bg: Hsla,
}

impl ToastPalette {
    pub fn from_theme(theme: &SemanticTheme, toast_type: ToastType) -> Self {
        let is_dark = theme.mode.is_dark();
        let white = hsla(0.0, 0.0, 1.0, 1.0);
        let dark_ink = hsla(0.0, 0.0, 0.05, 1.0);

        let (surface_bg, title_fg, desc_fg, close_hover_bg) = if is_dark {
            (
                theme.primary_deep,
                theme.text_primary,
                hsla(0.0, 0.0, 1.0, 0.78),
                theme.primary.opacity(0.45),
            )
        } else {
            (
                hsla(theme.primary.h, 0.36, 0.965, 1.0),
                theme.text_primary,
                theme.text_muted,
                theme.primary.opacity(0.12),
            )
        };

        let (border, icon_well_bg, icon_well_border, icon_fg) = match toast_type {
            ToastType::Default => (
                if is_dark {
                    theme.primary_hover.opacity(0.48)
                } else {
                    theme.primary.opacity(0.32)
                },
                theme.primary,
                theme.primary_hover.opacity(0.55),
                white,
            ),
            ToastType::Success => (
                if is_dark {
                    theme.accent_secondary.opacity(0.52)
                } else {
                    theme.primary.opacity(0.38)
                },
                theme.accent_secondary,
                theme.accent_secondary,
                dark_ink,
            ),
            ToastType::Info | ToastType::Loading => (
                if is_dark {
                    theme.primary_hover.opacity(0.55)
                } else {
                    theme.primary.opacity(0.38)
                },
                theme.primary,
                theme.primary_hover.opacity(0.65),
                white,
            ),
            ToastType::Warning => (
                theme
                    .accent_secondary
                    .opacity(if is_dark { 0.65 } else { 0.78 }),
                if is_dark {
                    theme.accent_secondary.opacity(0.18)
                } else {
                    theme.accent_secondary
                },
                theme
                    .accent_secondary
                    .opacity(if is_dark { 0.55 } else { 1.0 }),
                if is_dark {
                    theme.accent_secondary
                } else {
                    dark_ink
                },
            ),
            ToastType::Error => (
                theme
                    .expense_color
                    .opacity(if is_dark { 0.65 } else { 0.55 }),
                theme
                    .expense_color
                    .opacity(if is_dark { 0.22 } else { 0.14 }),
                theme
                    .expense_color
                    .opacity(if is_dark { 0.55 } else { 0.42 }),
                if is_dark {
                    hsla(theme.expense_color.h, theme.expense_color.s, 0.68, 1.0)
                } else {
                    theme.expense_color
                },
            ),
        };

        Self {
            surface_bg,
            border,
            title_fg,
            desc_fg,
            icon_well_bg,
            icon_well_border,
            icon_fg,
            close_hover_bg,
        }
    }
}

/// Deferred GPUI overlay layer (`ToastPortal` in `toast.tsx`).
pub type ToastPortal = DialogPortal;

/// Structural provider wrapper (`ToastProvider` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastProvider {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ToastProvider {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Default for ToastProvider {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for ToastProvider {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ToastProvider {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToastProvider {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div().refine_style(&self.style).children(self.children)
    }
}

/// Responsive viewport placement for toasts: top on small screens (`< 768px`),
/// bottom-right on larger screens (`>= 768px`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ToastPlacement {
    Top,
    BottomRight,
}

impl ToastPlacement {
    #[inline]
    pub const fn from_breakpoint(bp: Breakpoint) -> Self {
        if bp.is_mobile() {
            Self::Top
        } else {
            Self::BottomRight
        }
    }

    #[inline]
    pub fn from_width(width_px: f32) -> Self {
        Self::from_breakpoint(Breakpoint::from_width(width_px))
    }

    #[inline]
    pub fn from_window(window: &Window) -> Self {
        if is_mobile(window) {
            Self::Top
        } else {
            Self::BottomRight
        }
    }
}

/// Viewport stack container (`ToastViewport` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastViewport {
    safe_area: SafeAreaInsets,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ToastViewport {
    pub fn new() -> Self {
        Self {
            safe_area: SafeAreaInsets::zero(),
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn safe_area(mut self, safe_area: SafeAreaInsets) -> Self {
        self.safe_area = safe_area;
        self
    }
}

impl Default for ToastViewport {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for ToastViewport {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ToastViewport {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToastViewport {
    fn render(self, window: &mut Window, _cx: &mut App) -> impl IntoElement {
        match ToastPlacement::from_window(window) {
            ToastPlacement::Top => div()
                .absolute()
                .top(px(16.0) + self.safe_area.top_px())
                .left(px(16.0) + self.safe_area.left_px())
                .right(px(16.0) + self.safe_area.right_px())
                .flex()
                .flex_col()
                .items_center()
                .child(
                    div()
                        .w_full()
                        .max_w(px(384.0))
                        .flex()
                        .flex_col()
                        .gap(px(12.0))
                        .refine_style(&self.style)
                        .children(self.children),
                ),
            ToastPlacement::BottomRight => div()
                .absolute()
                .bottom(px(16.0) + self.safe_area.total_bottom_px())
                .right(px(16.0) + self.safe_area.right_px())
                .w(px(384.0))
                .flex()
                .flex_col()
                .gap(px(12.0))
                .refine_style(&self.style)
                .children(self.children),
        }
    }
}

/// Individual toast surface (`Toast` in `toast.tsx`).
#[derive(IntoElement)]
pub struct Toast {
    id: ElementId,
    toast_type: ToastType,
    theme: Option<SemanticTheme>,
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl Toast {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            toast_type: ToastType::Default,
            theme: None,
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }

    pub fn toast_type(mut self, toast_type: ToastType) -> Self {
        self.toast_type = toast_type;
        self
    }

    pub fn theme(mut self, theme: &SemanticTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }
}

impl Styled for Toast {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for Toast {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Toast {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme.as_ref(), cx);
        let tokens = PresetTokens::from_theme(&theme);
        let palette = ToastPalette::from_theme(&theme, self.toast_type);

        div()
            .id(self.id)
            .occlude()
            .w_full()
            .rounded(tokens.radius_xl)
            .border_1()
            .border_color(palette.border)
            .bg(palette.surface_bg)
            .font_family(FONT_FAMILY)
            .text_color(palette.title_fg)
            .shadow(overlay_surface_shadow(&theme))
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// Inner content layout (`ToastContent` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastContent {
    style: StyleRefinement,
    children: Vec<AnyElement>,
}

impl ToastContent {
    pub fn new() -> Self {
        Self {
            style: StyleRefinement::default(),
            children: Vec::new(),
        }
    }
}

impl Default for ToastContent {
    fn default() -> Self {
        Self::new()
    }
}

impl Styled for ToastContent {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl ParentElement for ToastContent {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for ToastContent {
    fn render(self, _window: &mut Window, _cx: &mut App) -> impl IntoElement {
        div()
            .flex()
            .w_full()
            .items_center()
            .gap(px(12.0))
            .overflow_hidden()
            .p(px(16.0))
            .refine_style(&self.style)
            .children(self.children)
    }
}

/// Status icon (`ToastIcon` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastIcon {
    toast_type: ToastType,
    theme: Option<SemanticTheme>,
}

impl ToastIcon {
    pub fn new(toast_type: ToastType) -> Self {
        Self {
            toast_type,
            theme: None,
        }
    }

    pub fn theme(mut self, theme: &SemanticTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }
}

impl RenderOnce for ToastIcon {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if matches!(self.toast_type, ToastType::Default) {
            return div().into_any_element();
        }
        let theme = resolve_theme(self.theme.as_ref(), cx);
        let palette = ToastPalette::from_theme(&theme, self.toast_type);

        let glyph = match self.toast_type {
            ToastType::Default => unreachable!(),
            ToastType::Success => svg()
                .path(AppIcon::Success.asset_path())
                .size(px(IconSize::Sm.px()))
                .text_color(palette.icon_fg)
                .into_any_element(),
            ToastType::Info => svg()
                .path(AppIcon::Info.asset_path())
                .size(px(IconSize::Sm.px()))
                .text_color(palette.icon_fg)
                .into_any_element(),
            ToastType::Warning => svg()
                .path(AppIcon::Warning.asset_path())
                .size(px(IconSize::Sm.px()))
                .text_color(palette.icon_fg)
                .into_any_element(),
            ToastType::Error => svg()
                .path(AppIcon::Error.asset_path())
                .size(px(IconSize::Sm.px()))
                .text_color(palette.icon_fg)
                .into_any_element(),
            ToastType::Loading => Spinner::new()
                .size(IconSize::Sm)
                .color(palette.icon_fg)
                .into_any_element(),
        };

        div()
            .size(px(32.0))
            .flex_shrink_0()
            .rounded(theme.radius_md())
            .border_1()
            .border_color(palette.icon_well_border)
            .bg(palette.icon_well_bg)
            .flex()
            .items_center()
            .justify_center()
            .child(glyph)
            .into_any_element()
    }
}

/// Toast heading (`ToastTitle` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastTitle {
    text: SharedString,
    theme: Option<SemanticTheme>,
    style: StyleRefinement,
}

impl ToastTitle {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            theme: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn theme(mut self, theme: &SemanticTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }
}

impl Styled for ToastTitle {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToastTitle {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme.as_ref(), cx);
        let palette = ToastPalette::from_theme(&theme, ToastType::Default);

        div()
            .font_family(FONT_FAMILY)
            .text_sm()
            .font_weight(FontWeight::SEMIBOLD)
            .text_color(palette.title_fg)
            .child(self.text)
            .refine_style(&self.style)
    }
}

/// Toast supporting text (`ToastDescription` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastDescription {
    text: SharedString,
    theme: Option<SemanticTheme>,
    style: StyleRefinement,
}

impl ToastDescription {
    pub fn new(text: impl Into<SharedString>) -> Self {
        Self {
            text: text.into(),
            theme: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn theme(mut self, theme: &SemanticTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }
}

impl Styled for ToastDescription {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToastDescription {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme.as_ref(), cx);
        let palette = ToastPalette::from_theme(&theme, ToastType::Default);

        div()
            .font_family(FONT_FAMILY)
            .text_sm()
            .text_color(palette.desc_fg)
            .child(self.text)
            .refine_style(&self.style)
    }
}

/// Action button (`ToastAction` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastAction {
    id: ElementId,
    label: SharedString,
    theme: Option<SemanticTheme>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    style: StyleRefinement,
}

impl ToastAction {
    pub fn new(id: impl Into<ElementId>, label: impl Into<SharedString>) -> Self {
        Self {
            id: id.into(),
            label: label.into(),
            theme: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn theme(mut self, theme: &SemanticTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for ToastAction {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToastAction {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme.as_ref(), cx);
        let mut btn = Button::new(self.id)
            .size(ButtonSize::Sm)
            .label(self.label)
            .theme(&theme)
            .flex_shrink_0();
        if let Some(cb) = self.on_click {
            btn = btn.on_click(move |ev, window, cx| cb(ev, window, cx));
        }
        btn.refine_style(&self.style)
    }
}

/// Dismiss button (`ToastClose` in `toast.tsx`).
#[derive(IntoElement)]
pub struct ToastClose {
    id: ElementId,
    theme: Option<SemanticTheme>,
    on_click: Option<Rc<dyn Fn(&ClickEvent, &mut Window, &mut App) + 'static>>,
    style: StyleRefinement,
}

impl ToastClose {
    pub fn new(id: impl Into<ElementId>) -> Self {
        Self {
            id: id.into(),
            theme: None,
            on_click: None,
            style: StyleRefinement::default(),
        }
    }

    pub fn theme(mut self, theme: &SemanticTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }

    pub fn on_click(
        mut self,
        handler: impl Fn(&ClickEvent, &mut Window, &mut App) + 'static,
    ) -> Self {
        self.on_click = Some(Rc::new(handler));
        self
    }
}

impl Styled for ToastClose {
    fn style(&mut self) -> &mut StyleRefinement {
        &mut self.style
    }
}

impl RenderOnce for ToastClose {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        let theme = resolve_theme(self.theme.as_ref(), cx);
        let palette = ToastPalette::from_theme(&theme, ToastType::Default);
        let hover_bg = palette.close_hover_bg;
        let hover_fg = palette.title_fg;

        let mut btn = div()
            .id(self.id)
            .size(px(28.0))
            .flex_shrink_0()
            .rounded(theme.radius_sm())
            .flex()
            .items_center()
            .justify_center()
            .cursor_pointer()
            .text_color(palette.desc_fg)
            .hover(move |s| s.bg(hover_bg).text_color(hover_fg))
            .child(
                svg()
                    .path(AppIcon::Close.asset_path())
                    .size(px(IconSize::Sm.px()))
                    .text_color(palette.desc_fg),
            );
        if let Some(cb) = self.on_click {
            btn = btn.on_click(move |ev, window, cx| cb(ev, window, cx));
        }
        btn.refine_style(&self.style)
    }
}

/// Root toast stack renderer bound to [`Entity<ToastManager>`] (`Toaster` in `toast.tsx`).
#[derive(IntoElement)]
pub struct Toaster {
    manager: Entity<ToastManager>,
    safe_area: SafeAreaInsets,
    theme: Option<SemanticTheme>,
    children: Vec<AnyElement>,
}

impl Toaster {
    pub fn new(manager: &Entity<ToastManager>) -> Self {
        Self {
            manager: manager.clone(),
            safe_area: SafeAreaInsets::zero(),
            theme: None,
            children: Vec::new(),
        }
    }

    pub fn safe_area(mut self, safe_area: SafeAreaInsets) -> Self {
        self.safe_area = safe_area;
        self
    }

    pub fn theme(mut self, theme: &SemanticTheme) -> Self {
        self.theme = Some(theme.clone());
        self
    }
}

impl ParentElement for Toaster {
    fn extend(&mut self, elements: impl IntoIterator<Item = AnyElement>) {
        self.children.extend(elements);
    }
}

impl RenderOnce for Toaster {
    fn render(self, _window: &mut Window, cx: &mut App) -> impl IntoElement {
        if self.manager.read(cx).has_unarmed_timers() {
            self.manager.update(cx, |m, cx| m.arm_timers(cx));
        }
        let theme = resolve_theme(self.theme.as_ref(), cx);
        let records: Vec<ToastRecord> = self.manager.read(cx).toasts().to_vec();

        let mut provider = ToastProvider::new().children(self.children);

        if !records.is_empty() {
            let mut viewport = ToastViewport::new().safe_area(self.safe_area);
            for item in records {
                let id = item.id;
                let mgr_close = self.manager.clone();
                let mgr_act = self.manager.clone();

                let mut text_col = div()
                    .flex()
                    .min_w_0()
                    .flex_1()
                    .flex_col()
                    .gap(px(4.0))
                    .child(ToastTitle::new(item.title).theme(&theme));

                if let Some(desc) = item.description {
                    text_col = text_col.child(ToastDescription::new(desc).theme(&theme));
                }

                let mut content = ToastContent::new();
                if !matches!(item.toast_type, ToastType::Default) {
                    content = content.child(ToastIcon::new(item.toast_type).theme(&theme));
                }
                content = content.child(text_col);

                if let Some(act_lbl) = item.action_label {
                    let cb = item.on_action;
                    content = content.child(
                        ToastAction::new(
                            ElementId::Name(format!("toast-act-{id}").into()),
                            act_lbl,
                        )
                        .theme(&theme)
                        .on_click(move |ev, window, cx| {
                            if let Some(f) = &cb {
                                f(ev, window, cx);
                            }
                            mgr_act.update(cx, |m, cx| {
                                m.dismiss(id);
                                cx.notify();
                            });
                        }),
                    );
                }

                content = content.child(
                    ToastClose::new(ElementId::Name(format!("toast-close-{id}").into()))
                        .theme(&theme)
                        .on_click(move |_ev, _window, cx| {
                            mgr_close.update(cx, |m, cx| {
                                m.dismiss(id);
                                cx.notify();
                            });
                        }),
                );

                viewport = viewport.child(
                    Toast::new(ElementId::Name(format!("toast-item-{id}").into()))
                        .toast_type(item.toast_type)
                        .theme(&theme)
                        .child(content),
                );
            }

            provider = provider.child(ToastPortal::new().priority(20).child(viewport));
        }

        provider
    }
}

#[cfg(test)]
mod tests {
    use std::time::Duration;

    use super::*;

    #[test]
    fn toast_placement_is_top_on_small_screen_and_bottom_right_on_big_screen() {
        assert_eq!(ToastPlacement::from_width(375.0), ToastPlacement::Top);
        assert_eq!(ToastPlacement::from_width(767.9), ToastPlacement::Top);
        assert_eq!(
            ToastPlacement::from_width(768.0),
            ToastPlacement::BottomRight
        );
        assert_eq!(
            ToastPlacement::from_width(1440.0),
            ToastPlacement::BottomRight
        );
    }

    #[test]
    fn toast_default_duration_is_ten_seconds_and_manager_tracks_items() {
        assert_eq!(TOAST_DURATION, Duration::from_secs(10));

        let mut mgr = ToastManager::new().max_visible(2);
        let first = mgr.success("Saved", None);
        let second = mgr.error("Failed", None);
        assert_eq!(mgr.toasts().len(), 2);
        assert_eq!(mgr.toasts()[0].duration, Some(Duration::from_secs(10)));
        assert!(mgr.has_unarmed_timers());

        let third = mgr.info("Updated", None);
        assert_eq!(mgr.toasts().len(), 2);
        assert_eq!(mgr.toasts()[0].id, second);
        assert_eq!(mgr.toasts()[1].id, third);
        assert_ne!(first, second);

        mgr.dismiss(second);
        assert_eq!(mgr.toasts().len(), 1);
        assert_eq!(mgr.toasts()[0].id, third);

        mgr.clear();
        assert!(mgr.toasts().is_empty());
        assert!(!mgr.has_unarmed_timers());
    }

    #[test]
    fn toast_palette_uses_royal_purple_and_gold_main_colors() {
        use crate::theme::{ThemeConfig, ThemeMode};

        let cfg = ThemeConfig::default();
        let dark = SemanticTheme::from_config(&cfg, ThemeMode::Dark);
        let light = SemanticTheme::from_config(&cfg, ThemeMode::Light);

        let dark_success = ToastPalette::from_theme(&dark, ToastType::Success);
        assert_eq!(dark_success.surface_bg, dark.primary_deep);
        assert_eq!(dark_success.icon_well_bg, dark.accent_secondary);

        let dark_info = ToastPalette::from_theme(&dark, ToastType::Info);
        assert_eq!(dark_info.surface_bg, dark.primary_deep);
        assert_eq!(dark_info.icon_well_bg, dark.primary);

        let light_success = ToastPalette::from_theme(&light, ToastType::Success);
        assert_eq!(light_success.surface_bg.h, light.primary.h);
        assert_eq!(light_success.icon_well_bg, light.accent_secondary);
    }
}
