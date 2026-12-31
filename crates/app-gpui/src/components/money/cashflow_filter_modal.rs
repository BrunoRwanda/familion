//! Responsive Cash Flow filter modal: bottom `Sheet` on mobile, centered `Dialog` on desktop.

use chrono::{Datelike, Utc};
use gpui_kit::{
    AnyElement, Context, ElementId, FontWeight, InteractiveElement, IntoElement, ParentElement,
    SharedString, StatefulInteractiveElement, Styled, div, px,
};
use umuryango_i18n::{Locale, t};
use uuid::Uuid;

use crate::RootView;
use crate::common::{
    Button, ButtonSize, ButtonVariant, Calendar, CalendarSelection, DialogContent, DialogOverlay,
    DialogPortal, Label, MoneyInput, NativeSelect, NativeSelectOption, Popover, PopoverAlign,
    PopoverContent, PopoverSide, PresetRadius, SheetContent, SheetOverlay, SheetPortal, SheetSide,
};
use crate::components::icon::{AppIcon, IconSize, IconTone, app_icon};
use crate::screens::transactions::inputs::MoneyScreenInputs;
use crate::state::{AppState, CashflowTimeFilter};
use crate::theme::SemanticTheme;

const ALL_VALUE: &str = "__all__";

pub struct CashflowFilterModal;

impl CashflowFilterModal {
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
                    .id("cf-filter-modal-close")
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
                        this.state.cashflow_date_picker_open = false;
                        this.set_money_filter_menu_open(false, cx);
                    }))
                    .child(app_icon(
                        AppIcon::Close,
                        IconSize::Sm,
                        IconTone::Default,
                        theme,
                    )),
            );

        let wallets = state.active_wallets();
        let wallet_val = state
            .cashflow_wallet_filter
            .map(|id| id.to_string())
            .unwrap_or_else(|| ALL_VALUE.to_string());
        let view_for_wallet = cx.entity().clone();
        let mut wallet_options = vec![NativeSelectOption::new(
            ALL_VALUE,
            t(locale, |m| m.money_page.filter_all_wallets),
        )];
        wallet_options.extend(
            wallets
                .iter()
                .map(|w| NativeSelectOption::new(w.id.to_string(), w.name.clone())),
        );
        let wallet_select = NativeSelect::new("cf-filter-wallet-select")
            .boxed(true)
            .value(wallet_val)
            .options(wallet_options)
            .theme(theme)
            .on_change(move |val, _window, cx| {
                let parsed = if val.as_ref() == ALL_VALUE {
                    None
                } else {
                    Uuid::parse_str(val.as_ref()).ok()
                };
                view_for_wallet.update(cx, |this, cx| {
                    this.set_cashflow_wallet_filter(parsed, cx);
                });
            });

        let show_person = state.active_scope.is_family() && !state.family_members.is_empty();
        let person_col = show_person.then(|| {
            let person_val = state
                .cashflow_person_filter
                .map(|id| id.to_string())
                .unwrap_or_else(|| ALL_VALUE.to_string());
            let view_for_person = cx.entity().clone();
            let mut person_options = vec![NativeSelectOption::new(
                ALL_VALUE,
                t(locale, |m| m.money_page.filter_all_people),
            )];
            person_options.extend(state.family_members.iter().map(|m| {
                let name = m
                    .display_name
                    .as_deref()
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or(&m.full_name)
                    .to_string();
                NativeSelectOption::new(m.user_id.to_string(), name)
            }));
            let person_select = NativeSelect::new("cf-filter-person-select")
                .boxed(true)
                .value(person_val)
                .options(person_options)
                .theme(theme)
                .on_change(move |val, _window, cx| {
                    let parsed = if val.as_ref() == ALL_VALUE {
                        None
                    } else {
                        Uuid::parse_str(val.as_ref()).ok()
                    };
                    view_for_person.update(cx, |this, cx| {
                        this.set_cashflow_person_filter(parsed, cx);
                    });
                });

            div()
                .flex_1()
                .min_w(px(190.0))
                .flex()
                .flex_col()
                .gap(px(8.0))
                .child(Label::new(t(locale, |m| m.money_page.filter_person)).theme(theme))
                .child(person_select)
        });

        let time_pills = [
            (
                CashflowTimeFilter::PeriodDefault,
                "cf-modal-time-period",
                t(locale, |m| m.money_page.filter_time_period),
            ),
            (
                CashflowTimeFilter::Today,
                "cf-modal-time-today",
                t(locale, |m| m.money_page.filter_time_today),
            ),
            (
                CashflowTimeFilter::ThisWeek,
                "cf-modal-time-week",
                t(locale, |m| m.money_page.filter_time_week),
            ),
            (
                CashflowTimeFilter::LastWeek,
                "cf-modal-time-last-week",
                t(locale, |m| m.money_page.filter_time_last_week),
            ),
            (
                CashflowTimeFilter::AllTime,
                "cf-modal-time-all",
                t(locale, |m| m.dashboard.period_all_time),
            ),
        ];
        let mut time_row = div().w_full().flex().flex_row().flex_wrap().gap(px(8.0));
        for (tf, pid, label) in time_pills {
            let selected = state.cashflow_time_filter == tf;
            time_row = time_row.child(render_filter_pill(
                pid,
                label,
                selected,
                theme,
                cx.listener(move |this, _, _, cx| {
                    this.state.cashflow_date_picker_open = false;
                    this.state.cashflow_date_to_picker_open = false;
                    this.set_cashflow_time_filter(tf, cx);
                }),
            ));
        }

        let date_from_picker = render_single_date_picker(
            "cf-filter-date-from",
            t(locale, |m| m.money_page.filter_from_date),
            state.cashflow_date_from,
            None,
            state.cashflow_date_to,
            state.cashflow_date_picker_open,
            false,
            locale,
            theme,
            cx,
        );
        let date_to_picker = render_single_date_picker(
            "cf-filter-date-to",
            t(locale, |m| m.money_page.filter_to_date),
            state.cashflow_date_to,
            state.cashflow_date_from,
            None,
            state.cashflow_date_to_picker_open,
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
                    .flex_row()
                    .flex_wrap()
                    .gap(px(14.0))
                    .child(
                        div()
                            .flex_1()
                            .min_w(px(190.0))
                            .flex()
                            .flex_col()
                            .gap(px(8.0))
                            .child(
                                Label::new(t(locale, |m| m.money_page.filter_wallet)).theme(theme),
                            )
                            .child(wallet_select),
                    )
                    .children(person_col),
            )
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_col()
                    .gap(px(8.0))
                    .child(Label::new(t(locale, |m| m.money_page.filter_time)).theme(theme))
                    .child(time_row)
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
                                            "cf-filter-min-amt",
                                            &inputs.cashflow_min_amount,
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
                                            "cf-filter-max-amt",
                                            &inputs.cashflow_max_amount,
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
                Button::new("cf-filter-modal-clear")
                    .variant(ButtonVariant::Outline)
                    .size(ButtonSize::Sm)
                    .label(t(locale, |m| m.money_page.clear_filters))
                    .theme(theme)
                    .on_click(cx.listener(|this, _, window, cx| {
                        this.state.cashflow_date_picker_open = false;
                        this.state.cashflow_date_to_picker_open = false;
                        this.money_inputs.clear_cashflow_filter_inputs(window, cx);
                        this.clear_cashflow_filters(cx);
                    })),
            )
            .child(
                Button::new("cf-filter-modal-done")
                    .size(ButtonSize::Sm)
                    .label(t(locale, |m| m.common.confirm))
                    .theme(theme)
                    .on_click(cx.listener(|this, _, _, cx| {
                        this.state.cashflow_date_picker_open = false;
                        this.state.cashflow_date_to_picker_open = false;
                        this.set_money_filter_menu_open(false, cx);
                    })),
            );

        if is_mobile {
            SheetPortal::new()
                .child(
                    SheetOverlay::new("cf-filter-overlay")
                        .side(SheetSide::Bottom)
                        .bg(gpui_kit::hsla(0.0, 0.0, 0.0, 0.55))
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.state.cashflow_date_picker_open = false;
                            this.state.cashflow_date_to_picker_open = false;
                            this.set_money_filter_menu_open(false, cx);
                        }))
                        .child(
                            SheetContent::new(id)
                                .side(SheetSide::Bottom)
                                .show_close_button(false)
                                .on_close(move |_window, cx| {
                                    view_for_close.update(cx, |this, cx| {
                                        this.state.cashflow_date_picker_open = false;
                                        this.state.cashflow_date_to_picker_open = false;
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
                                        .id("cf-filter-mobile-scroll")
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
                    DialogOverlay::new("cf-filter-overlay").on_click(cx.listener(
                        |this, _, _, cx| {
                            this.state.cashflow_date_picker_open = false;
                            this.state.cashflow_date_to_picker_open = false;
                            this.set_money_filter_menu_open(false, cx);
                        },
                    )),
                )
                .child(
                    DialogContent::new(id)
                        .show_close_button(false)
                        .on_close(move |_window, cx| {
                            view_for_close.update(cx, |this, cx| {
                                this.state.cashflow_date_picker_open = false;
                                this.state.cashflow_date_to_picker_open = false;
                                this.set_money_filter_menu_open(false, cx);
                            });
                        })
                        .p(px(0.0))
                        .gap(px(0.0))
                        .w(px(500.0))
                        .max_w(px(500.0))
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
fn render_single_date_picker(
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
    let max_date = max_bound.map_or(today, |b| b.min(today));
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
        .max_date(max_date)
        .month_names(month_names)
        .weekday_labels(weekday_labels)
        .transparent_surface(true)
        .theme(theme)
        .on_select(move |sel, _window, cx| {
            if let CalendarSelection::Single(date) = sel {
                view_cal.update(cx, |this, cx| {
                    this.state.cashflow_time_filter = CashflowTimeFilter::PeriodDefault;
                    if is_to {
                        this.state.cashflow_date_to = Some(*date);
                        this.state.cashflow_date_to_picker_open = false;
                    } else {
                        this.state.cashflow_date_from = Some(*date);
                        this.state.cashflow_date_picker_open = false;
                    }
                    cx.notify();
                });
            }
        });
    if let Some(min_d) = min_bound {
        calendar = calendar.min_date(min_d);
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
                    this.state.cashflow_date_to_picker_open = next;
                    if next {
                        this.state.cashflow_date_picker_open = false;
                    }
                } else {
                    this.state.cashflow_date_picker_open = next;
                    if next {
                        this.state.cashflow_date_to_picker_open = false;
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

fn render_filter_pill(
    id: &'static str,
    label: String,
    selected: bool,
    theme: &SemanticTheme,
    on_click: impl Fn(&gpui_kit::ClickEvent, &mut gpui_kit::Window, &mut gpui_kit::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .px(px(12.0))
        .py(px(6.0))
        .rounded_full()
        .bg(if selected {
            theme.accent_primary
        } else {
            theme.bg_canvas
        })
        .border_1()
        .border_color(if selected {
            theme.accent_primary
        } else {
            theme.border_subtle
        })
        .cursor_pointer()
        .on_click(on_click)
        .text_xs()
        .font_weight(if selected {
            FontWeight::BOLD
        } else {
            FontWeight::MEDIUM
        })
        .text_color(if selected {
            gpui_kit::white()
        } else {
            theme.text_secondary
        })
        .child(label)
}
