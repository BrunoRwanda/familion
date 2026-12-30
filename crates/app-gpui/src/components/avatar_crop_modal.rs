//! Modal dialog for cropping, zooming, panning, and rotating a selected avatar photo
//! before automatically resizing it to 512x512 and uploading to Cloudinary.

use gpui_kit::{
    Context, FontWeight, ImageSource, InteractiveElement, IntoElement, MouseButton, ObjectFit,
    ParentElement, Styled, StyledImage as _, div, img, px,
};
use umuryango_i18n::{Locale, t};

use crate::RootView;
use crate::avatar_crop::AvatarCropDraft;
use crate::common::{Button, ButtonSize, ButtonVariant, PresetRadius};
use crate::components::icon::AppIcon;
use crate::theme::SemanticTheme;

pub struct AvatarCropModal;

impl AvatarCropModal {
    pub fn render(
        draft: &AvatarCropDraft,
        busy: bool,
        loc: Locale,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> impl IntoElement {
        let preview_el = if let Some(ref image) = draft.preview_image {
            img(ImageSource::Image(image.clone()))
                .w(px(164.0))
                .h(px(164.0))
                .object_fit(ObjectFit::Cover)
                .rounded(PresetRadius::FULL)
                .into_any_element()
        } else {
            div()
                .w(px(164.0))
                .h(px(164.0))
                .rounded(PresetRadius::FULL)
                .bg(theme.bg_canvas)
                .into_any_element()
        };

        let zoom_pct = format!("{:.1}x", draft.zoom);

        div()
            .id("avatar-crop-modal-backdrop")
            .absolute()
            .inset_0()
            .bg(theme.bg_canvas.opacity(0.78))
            .flex()
            .items_center()
            .justify_center()
            .p(px(16.0))
            .on_mouse_down(MouseButton::Left, |_, _, cx| {
                cx.stop_propagation();
            })
            .child(
                div()
                    .id("avatar-crop-modal-card")
                    .w_full()
                    .max_w(px(400.0))
                    .p(px(20.0))
                    .rounded(theme.radius_xl())
                    .bg(theme.bg_surface)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .flex()
                    .flex_col()
                    .gap(px(16.0))
                    .child(
                        div()
                            .w_full()
                            .flex()
                            .flex_row()
                            .items_center()
                            .justify_between()
                            .child(
                                div()
                                    .text_base()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(t(loc, |m| m.settings.crop_title)),
                            )
                            .child(
                                Button::new("avatar-crop-close-btn")
                                    .variant(ButtonVariant::Ghost)
                                    .size(ButtonSize::Xs)
                                    .icon_start(AppIcon::Close)
                                    .disabled(busy)
                                    .theme(theme)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_avatar_crop(cx);
                                    })),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .py(px(8.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .child(
                                div()
                                    .p(px(4.0))
                                    .rounded(PresetRadius::FULL)
                                    .border_2()
                                    .border_color(theme.primary)
                                    .bg(theme.bg_canvas)
                                    .child(preview_el),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .p(px(12.0))
                            .rounded(theme.radius_lg())
                            .bg(theme.bg_canvas)
                            .border_1()
                            .border_color(theme.border_subtle.opacity(0.75))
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
                                    .gap(px(8.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.text_secondary)
                                            .child(t(loc, |m| m.settings.crop_zoom)),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(6.0))
                                            .child(
                                                Button::new("avatar-crop-zoom-out")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Xs)
                                                    .icon_start(AppIcon::Minus)
                                                    .disabled(busy)
                                                    .theme(theme)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.adjust_avatar_crop(
                                                            -0.25, 0.0, 0.0, false, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .min_w(px(40.0))
                                                    .text_center()
                                                    .text_xs()
                                                    .font_weight(FontWeight::SEMIBOLD)
                                                    .text_color(theme.text_primary)
                                                    .child(zoom_pct),
                                            )
                                            .child(
                                                Button::new("avatar-crop-zoom-in")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Xs)
                                                    .icon_start(AppIcon::Add)
                                                    .disabled(busy)
                                                    .theme(theme)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.adjust_avatar_crop(
                                                            0.25, 0.0, 0.0, false, cx,
                                                        );
                                                    })),
                                            ),
                                    ),
                            )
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
                                            .text_xs()
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.text_secondary)
                                            .child(t(loc, |m| m.settings.crop_position)),
                                    )
                                    .child(
                                        div()
                                            .flex()
                                            .flex_row()
                                            .items_center()
                                            .gap(px(4.0))
                                            .child(
                                                Button::new("avatar-crop-left")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Xs)
                                                    .icon_start(AppIcon::ArrowLeft)
                                                    .disabled(busy)
                                                    .theme(theme)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.adjust_avatar_crop(
                                                            0.0, -0.2, 0.0, false, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                Button::new("avatar-crop-up")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Xs)
                                                    .icon_start(AppIcon::ArrowUp)
                                                    .disabled(busy)
                                                    .theme(theme)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.adjust_avatar_crop(
                                                            0.0, 0.0, -0.2, false, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                Button::new("avatar-crop-down")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Xs)
                                                    .icon_start(AppIcon::ArrowDown)
                                                    .disabled(busy)
                                                    .theme(theme)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.adjust_avatar_crop(
                                                            0.0, 0.0, 0.2, false, cx,
                                                        );
                                                    })),
                                            )
                                            .child(
                                                Button::new("avatar-crop-right")
                                                    .variant(ButtonVariant::Outline)
                                                    .size(ButtonSize::Xs)
                                                    .icon_start(AppIcon::ArrowRight)
                                                    .disabled(busy)
                                                    .theme(theme)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.adjust_avatar_crop(
                                                            0.0, 0.2, 0.0, false, cx,
                                                        );
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                div()
                                    .w_full()
                                    .flex()
                                    .flex_row()
                                    .items_center()
                                    .justify_between()
                                    .gap(px(8.0))
                                    .child(
                                        Button::new("avatar-crop-rotate-btn")
                                            .variant(ButtonVariant::Outline)
                                            .size(ButtonSize::Xs)
                                            .icon_start(AppIcon::SyncPending)
                                            .label(t(loc, |m| m.settings.crop_rotate))
                                            .disabled(busy)
                                            .theme(theme)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.adjust_avatar_crop(0.0, 0.0, 0.0, true, cx);
                                            })),
                                    )
                                    .child(
                                        Button::new("avatar-crop-reset-btn")
                                            .variant(ButtonVariant::Ghost)
                                            .size(ButtonSize::Xs)
                                            .label(t(loc, |m| m.settings.crop_reset))
                                            .disabled(busy)
                                            .theme(theme)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.reset_avatar_crop(cx);
                                            })),
                                    ),
                            ),
                    )
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(2)
                            .gap(px(10.0))
                            .child(
                                Button::new("avatar-crop-cancel-btn")
                                    .variant(ButtonVariant::Outline)
                                    .size(ButtonSize::Sm)
                                    .w_full()
                                    .label(t(loc, |m| m.common.cancel))
                                    .disabled(busy)
                                    .theme(theme)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.cancel_avatar_crop(cx);
                                    })),
                            )
                            .child(
                                Button::new("avatar-crop-save-btn")
                                    .variant(ButtonVariant::Default)
                                    .size(ButtonSize::Sm)
                                    .w_full()
                                    .label(t(loc, |m| m.settings.crop_save_upload))
                                    .loading(busy)
                                    .disabled(busy)
                                    .theme(theme)
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.confirm_avatar_crop_upload(cx);
                                    })),
                            ),
                    ),
            )
    }
}
