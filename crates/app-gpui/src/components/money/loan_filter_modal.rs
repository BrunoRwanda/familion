//! Responsive Loans & Debts filter modal: bottom `Sheet` on mobile, centered `Dialog` on desktop.

use chrono::{Datelike, Utc};
use gpui_kit::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use umuryango_i18n::{Locale, t};

use crate::RootView;
use crate::common::{
    Button, ButtonSize, ButtonVariant, Calendar, CalendarSelection, DialogContent, DialogOverlay,
    DialogPortal, Label, MoneyInput, Popover, PopoverAlign, PopoverContent, PopoverSide,
    PresetRadius, SheetContent, SheetOverlay, SheetPortal, SheetSide,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::screens::transactions::inputs::MoneyScreenInputs;
use crate::state::AppState;
use crate::theme::SemanticTheme;

pub struct LoanFilterModal;

impl LoanFilterModal {
    pub fn render(
        id: impl Into<ElementId>,
        state: &AppState,
        inputs: &MoneyScreenInputs,
        is_mobile: bool,
        theme: &SemanticTheme,
        cx: &Context<RootView>,
    ) -> AnyElement {
        let locale = state.locale;
        let view_for_close = cx.entity().clone();

        let header = div()
            .w_full()
            .px(px(if is_mobile { 20.0 } else { 24.0 }))
            .py(px(if is_mobile { 14.0 } else { 18.0 }))
            .border_b_1()
            .border_color(theme.border_subtle)
            .flex()
            .flex_row()
            .items_center()
            .justify_between()
            .child(
                div()
                    .flex()
                    .flex_row()
                    .items_center()
                    .gap(px(10.0))
                    .child(app_icon(
                        AppIcon::Filter,
                        IconSize::Sm,
                        IconTone::AccentPrimary,
                        theme,
                    ))
                    .child(
                        div()
                            .text_base()
                            .font_weight(FontWeight::BOLD)
                            .text_color(theme.text_primary)
                            .child(t(locale, |m| m.common.filter)),
                    ),
            )
            .child(
                div()
                    .id("loan-filter-modal-close")
                    .size(px(32.0))
                    .rounded(PresetRadius::FULL)
                    .bg(theme.bg_elevated)
                    .border_1()
                    .border_color(theme.border_subtle)
                    .flex()
                    .items_center()
                    .justify_center()
                    .cursor_pointer()
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.loan_date_from_picker_open = false;
                        this.state.loan_date_to_picker_open = false;
                        this.set_money_filter_menu_open(false, cx);
                    }))
                    .child(app_icon(
                        AppIcon::Close,
                        IconSize::Sm,
                        IconTone::Default,
                        theme,
                    )),
            );

        let date_from_picker = render_loan_date_picker(
            "loan-filter-date-from",
            t(locale, |m| m.money_page.filter_from_date),
            state.loan_date_from,
            None,
            state.loan_date_to,
            state.loan_date_from_picker_open,
            false,
            locale,
            theme,
            cx,
        );
        let date_to_picker = render_loan_date_picker(
            "loan-filter-date-to",
            t(locale, |m| m.money_page.filter_to_date),
            state.loan_date_to,
            state.loan_date_from,
            None,
            state.loan_date_to_picker_open,
            true,
            locale,
            theme,
            cx,
        );

        let body = div()
            .w_full()
            .px(px(if is_mobile { 20.0 } else { 24.0 }))
            .py(px(18.0))
            .flex()
            .flex_col()
            .gap(px(16.0))
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(Label::new(t(locale, |m| m.money_page.filter_time)).theme(theme))
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(2)
                            .gap(px(10.0))
                            .child(date_from_picker)
                            .child(date_to_picker),
                    ),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(Label::new(t(locale, |m| m.money_page.filter_amount)).theme(theme))
                    .child(
                        div()
                            .w_full()
                            .grid()
                            .grid_cols(2)
                            .gap(px(10.0))
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(t(locale, |m| m.money_page.filter_min_amount)),
                                    )
                                    .child(
                                        MoneyInput::new(
                                            "loan-filter-min-amt",
                                            &inputs.loan_min_amount,
                                        )
                                        .theme(theme),
                                    ),
                            )
                            .child(
                                div()
                                    .flex()
                                    .flex_col()
                                    .gap(px(4.0))
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(theme.text_muted)
                                            .child(t(locale, |m| m.money_page.filter_max_amount)),
                                    )
                                    .child(
                                        MoneyInput::new(
                                            "loan-filter-max-amt",
                                            &inputs.loan_max_amount,
                                        )
                                        .theme(theme),
                                    ),
                            ),
                    ),
            );

        let footer = div()
            .w_full()
            .px(px(if is_mobile { 20.0 } else { 24.0 }))
            .py(px(if is_mobile { 14.0 } else { 18.0 }))
            .border_t_1()
            .border_color(theme.border_subtle)
            .flex()
            .flex_row()
            .justify_end()
            .items_center()
            .gap(px(10.0))
            .child(
                Button::new("loan-filter-modal-clear")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .label(t(locale, |m| m.money_page.clear_filters))
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.loan_date_from_picker_open = false;
                        this.state.loan_date_to_picker_open = false;
                        this.money_inputs.clear_loan_filter_inputs(window, cx);
                        this.clear_loan_filters(cx);
                    })),
            )
            .child(
                Button::new("loan-filter-modal-done")
                    .size(ButtonSize::Sm)
                    .label(t(locale, |m| m.common.confirm))
                    .theme(theme)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.loan_date_from_picker_open = false;
                        this.state.loan_date_to_picker_open = false;
                        this.set_money_filter_menu_open(false, cx);
                    })),
            );

        if is_mobile {
            SheetPortal::new()
                .child(
                    SheetOverlay::new("loan-filter-overlay")
                        .side(SheetSide::Bottom)
                        .bg(gpui_kit::hsla(0.0, 0.0, 0.0, 0.55))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.loan_date_from_picker_open = false;
                            this.state.loan_date_to_picker_open = false;
                            this.set_money_filter_menu_open(false, cx);
                        }))
                        .child(
                            SheetContent::new(id)
                                .side(SheetSide::Bottom)
                                .show_close_button(false)
                                .on_close(move |_window, cx| {
                                    view_for_close.update(cx, |this, cx| {
                                        this.state.loan_date_from_picker_open = false;
                                        this.state.loan_date_to_picker_open = false;
                                        this.set_money_filter_menu_open(false, cx);
                                    });
                                })
                                .p(px(0.0))
                                .gap(px(0.0))
                                .pb(state.safe_area.total_bottom_px())
                                .rounded_t(px(24.0))
                                .rounded_b(px(0.0))
                                .bg(theme.bg_surface)
                                .border_t_1()
                                .border_color(theme.border_subtle)
                                .theme(theme)
                                .child(header)
                                .child(
                                    div()
                                        .id("loan-filter-mobile-scroll")
                                        .w_full()
                                        .flex_1()
                                        .min_h(px(0.0))
                                        .overflow_y_scroll()
                                        .child(body),
                                )
                                .child(footer),
                        ),
                )
                .into_any_element()
        } else {
            DialogPortal::new()
                .child(
                    DialogOverlay::new("loan-filter-overlay").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.state.loan_date_from_picker_open = false;
                            this.state.loan_date_to_picker_open = false;
                            this.set_money_filter_menu_open(false, cx);
                        },
                    )),
                )
                .child(
                    DialogContent::new(id)
                        .show_close_button(false)
                        .on_close(move |_window, cx| {
                            view_for_close.update(cx, |this, cx| {
                                this.state.loan_date_from_picker_open = false;
                                this.state.loan_date_to_picker_open = false;
                                this.set_money_filter_menu_open(false, cx);
                            });
                        })
                        .p(px(0.0))
                        .gap(px(0.0))
                        .w(px(480.0))
                        .max_w(px(480.0))
                        .bg(theme.bg_surface)
                        .border_1()
                        .border_color(theme.border_subtle)
                        .theme(theme)
                        .child(header)
                        .child(body)
                        .child(footer),
                )
                .into_any_element()
        }
    }
}

#[allow(clippy::too_many_arguments)]
fn render_loan_date_picker(
    id: &'static str,
    label: String,
    value: Option<chrono::NaiveDate>,
    min_bound: Option<chrono::NaiveDate>,
    max_bound: Option<chrono::NaiveDate>,
    is_open: bool,
    is_to: bool,
    locale: Locale,
    theme: &SemanticTheme,
    cx: &Context<RootView>,
) -> impl IntoElement {
    let today = Utc::now().date_naive();
    let display_label = value
        .map(|d| d.to_string())
        .unwrap_or_else(|| "YYYY-MM-DD".to_string());
    let has_date = value.is_some();

    let month_names: [SharedString; 12] = [
        t(locale, |m| m.auth.month_1).into(),
        t(locale, |m| m.auth.month_2).into(),
        t(locale, |m| m.auth.month_3).into(),
        t(locale, |m| m.auth.month_4).into(),
        t(locale, |m| m.auth.month_5).into(),
        t(locale, |m| m.auth.month_6).into(),
        t(locale, |m| m.auth.month_7).into(),
        t(locale, |m| m.auth.month_8).into(),
        t(locale, |m| m.auth.month_9).into(),
        t(locale, |m| m.auth.month_10).into(),
        t(locale, |m| m.auth.month_11).into(),
        t(locale, |m| m.auth.month_12).into(),
    ];
    let weekday_labels: [SharedString; 7] = [
        t(locale, |m| m.projects.wk_sun).into(),
        t(locale, |m| m.projects.wk_mon).into(),
        t(locale, |m| m.projects.wk_tue).into(),
        t(locale, |m| m.projects.wk_wed).into(),
        t(locale, |m| m.projects.wk_thu).into(),
        t(locale, |m| m.projects.wk_fri).into(),
        t(locale, |m| m.projects.wk_sat).into(),
    ];

    let view_cal = cx.entity().clone();
    let anchor = value.unwrap_or(today);
    let mut calendar = Calendar::new(format!("{id}-cal"))
        .selected_date(value)
        .initial_month(anchor.year(), anchor.month())
        .month_names(month_names)
        .weekday_labels(weekday_labels)
        .transparent_surface(true)
        .theme(theme)
        .on_select(move |sel, _window, cx| {
            if let CalendarSelection::Single(date) = sel {
                view_cal.update(cx, |this, cx| {
                    if is_to {
                        this.state.loan_date_to = Some(*date);
                        this.state.loan_date_to_picker_open = false;
                    } else {
                        this.state.loan_date_from = Some(*date);
                        this.state.loan_date_from_picker_open = false;
                    }
                    cx.notify();
                });
            }
        });
    if let Some(min_d) = min_bound {
        calendar = calendar.min_date(min_d);
    }
    if let Some(max_d) = max_bound {
        calendar = calendar.max_date(max_d);
    }

    let border_color = if is_open || has_date {
        theme.accent_primary
    } else {
        theme.border_subtle
    };

    let trigger = div()
        .id(format!("{id}-trigger"))
        .w_full()
        .h(px(40.0))
        .px(px(10.0))
        .rounded(theme.radius_lg())
        .bg(theme.bg_canvas)
        .border_1()
        .border_color(border_color)
        .cursor_pointer()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .gap(px(6.0))
        .child(
            div()
                .flex_1()
                .min_w_0()
                .flex()
                .flex_row()
                .items_center()
                .gap(px(6.0))
                .child(app_icon(
                    AppIcon::Calendar,
                    IconSize::Sm,
                    IconTone::AccentPrimary,
                    theme,
                ))
                .child(
                    div()
                        .flex_1()
                        .min_w_0()
                        .truncate()
                        .text_xs()
                        .text_color(if has_date {
                            theme.text_primary
                        } else {
                            theme.text_muted
                        })
                        .child(display_label),
                ),
        )
        .child(app_icon(
            AppIcon::ChevronDown,
            IconSize::Xs,
            IconTone::Muted,
            theme,
        ));

    let view_open = cx.entity().clone();
    let popover = Popover::new(format!("{id}-popover"))
        .w_full()
        .open(is_open)
        .on_open_change(move |open, _window, cx| {
            let next = *open;
            view_open.update(cx, |this, cx| {
                if is_to {
                    this.state.loan_date_to_picker_open = next;
                    if next {
                        this.state.loan_date_from_picker_open = false;
                    }
                } else {
                    this.state.loan_date_from_picker_open = next;
                    if next {
                        this.state.loan_date_to_picker_open = false;
                    }
                }
                cx.notify();
            });
        })
        .trigger(trigger)
        .content(
            PopoverContent::new()
                .side(PopoverSide::Top)
                .align(if is_to {
                    PopoverAlign::End
                } else {
                    PopoverAlign::Start
                })
                .side_offset(6.0)
                .theme(theme)
                .child(calendar),
        );

    div()
        .flex()
        .flex_col()
        .gap(px(4.0))
        .child(div().text_xs().text_color(theme.text_muted).child(label))
        .child(popover)
}
