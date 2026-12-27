use gpui_kit::{FontWeight, Hsla, IntoElement, ParentElement, Styled, div, px};

use super::surface::DashboardSurface;
use crate::common::PresetRadius;
use crate::theme::SemanticTheme;

/// Single weekly inflow vs. outflow bar pair for [`WeeklyCashflowCard`].
#[derive(Debug, Clone)]
pub struct WeeklyCashflowBar {
    pub label: String,
    pub inflow_ratio: f32,
    pub outflow_ratio: f32,
    pub has_inflow: bool,
    pub has_outflow: bool,
}

/// Vertical grouped weekly cashflow card (`Income vs Expense`, `Wk 1..Wk 4`).
pub struct WeeklyCashflowCard;

impl WeeklyCashflowCard {
    #[allow(clippy::too_many_arguments)]
    pub fn render(
        title: &str,
        subtitle: &str,
        legend_in: &str,
        legend_out: &str,
        y_ticks: &[String; 4],
        bars: &[WeeklyCashflowBar],
        is_mobile: bool,
        theme: &SemanticTheme,
    ) -> impl IntoElement + use<> {
        let surface = DashboardSurface::from_theme(theme);
        let pad = if is_mobile { 16.0 } else { 20.0 };
        let chart_h = if is_mobile { 148.0 } else { 196.0 };
        let bar_w = if is_mobile { 13.0 } else { 17.0 };
        let y_col_w = 46.0;

        let inflow_color = theme.accent_secondary;
        let outflow_color = theme.primary_hover;
        let empty_stub_color = surface.track_bg;

        div()
            .w_full()
            .h_full()
            .p(px(pad))
            .rounded(theme.radius_xl())
            .bg(surface.card_bg)
            .border_1()
            .border_color(surface.card_border)
            .flex()
            .flex_col()
            .justify_between()
            .gap(px(14.0))
            // Header row: title/subtitle on left, In (Gold) / Out (Purple) pill legend on right
            .child(
                div()
                    .w_full()
                    .flex()
                    .flex_row()
                    .items_start()
                    .justify_between()
                    .gap(px(12.0))
                    .child(
                        div()
                            .min_w_0()
                            .flex_1()
                            .flex()
                            .flex_col()
                            .gap(px(2.0))
                            .child(
                                div()
                                    .truncate()
                                    .text_sm()
                                    .font_weight(FontWeight::BOLD)
                                    .text_color(theme.text_primary)
                                    .child(title.to_string()),
                            )
                            .child(
                                div()
                                    .truncate()
                                    .text_xs()
                                    .text_color(theme.text_muted)
                                    .child(subtitle.to_string()),
                            ),
                    )
                    .child(
                        div()
                            .flex_shrink_0()
                            .flex()
                            .flex_row()
                            .items_center()
                            .gap(px(8.0))
                            .child(render_legend_pill(inflow_color, legend_in, &surface, theme))
                            .child(render_legend_pill(
                                outflow_color,
                                legend_out,
                                &surface,
                                theme,
                            )),
                    ),
            )
            // Recessed Royal-Purple-tinted plot container
            .child(
                div()
                    .w_full()
                    .flex_1()
                    .p(px(14.0))
                    .rounded(theme.radius_lg())
                    .bg(surface.well_bg)
                    .border_1()
                    .border_color(surface.well_border)
                    .flex()
                    .flex_col()
                    .justify_between()
                    .gap(px(10.0))
                    // Y-axis + Gridlines + Bars
                    .child(
                        div()
                            .w_full()
                            .flex_1()
                            .min_h(px(chart_h))
                            .flex()
                            .flex_row()
                            .gap(px(10.0))
                            .child(
                                div()
                                    .w(px(y_col_w))
                                    .h_full()
                                    .flex_shrink_0()
                                    .flex()
                                    .flex_col()
                                    .justify_between()
                                    .items_end()
                                    .children(y_ticks.iter().map(|tick| {
                                        div()
                                            .text_size(px(10.0))
                                            .font_weight(FontWeight::MEDIUM)
                                            .text_color(theme.text_muted)
                                            .child(tick.clone())
                                    })),
                            )
                            .child(
                                div()
                                    .relative()
                                    .flex_1()
                                    .h_full()
                                    // Horizontal reference lines
                                    .child(
                                        div()
                                            .absolute()
                                            .inset_0()
                                            .flex()
                                            .flex_col()
                                            .justify_between()
                                            .children((0..4).map(|_| {
                                                div()
                                                    .w_full()
                                                    .h(px(1.0))
                                                    .bg(surface.card_border.opacity(0.65))
                                            })),
                                    )
                                    // Grouped capsule bar columns
                                    .child(
                                        div()
                                            .relative()
                                            .w_full()
                                            .h_full()
                                            .px(px(6.0))
                                            .flex()
                                            .flex_row()
                                            .justify_around()
                                            .items_end()
                                            .children(bars.iter().map(|b| {
                                                let inc_h = if b.has_inflow {
                                                    (b.inflow_ratio.clamp(0.0, 1.0) * chart_h)
                                                        .max(10.0)
                                                } else {
                                                    6.0
                                                };
                                                let out_h = if b.has_outflow {
                                                    (b.outflow_ratio.clamp(0.0, 1.0) * chart_h)
                                                        .max(10.0)
                                                } else {
                                                    6.0
                                                };
                                                div()
                                                    .h_full()
                                                    .flex()
                                                    .flex_row()
                                                    .items_end()
                                                    .gap(px(5.0))
                                                    .child(
                                                        div()
                                                            .w(px(bar_w))
                                                            .h(px(inc_h))
                                                            .rounded_tl(px(6.0))
                                                            .rounded_tr(px(6.0))
                                                            .bg(if b.has_inflow {
                                                                inflow_color
                                                            } else {
                                                                empty_stub_color
                                                            }),
                                                    )
                                                    .child(
                                                        div()
                                                            .w(px(bar_w))
                                                            .h(px(out_h))
                                                            .rounded_tl(px(6.0))
                                                            .rounded_tr(px(6.0))
                                                            .bg(if b.has_outflow {
                                                                outflow_color
                                                            } else {
                                                                empty_stub_color
                                                            }),
                                                    )
                                            })),
                                    ),
                            ),
                    )
                    // X-axis week labels aligned under plot columns
                    .child(
                        div()
                            .w_full()
                            .pl(px(y_col_w + 10.0))
                            .pr(px(6.0))
                            .flex()
                            .flex_row()
                            .justify_around()
                            .children(bars.iter().map(|b| {
                                div()
                                    .text_size(px(11.0))
                                    .font_weight(FontWeight::SEMIBOLD)
                                    .text_color(theme.text_muted)
                                    .child(b.label.clone())
                            })),
                    ),
            )
    }
}

fn render_legend_pill(
    color: Hsla,
    label: &str,
    surface: &DashboardSurface,
    theme: &SemanticTheme,
) -> impl IntoElement + use<> {
    div()
        .px(px(8.0))
        .py(px(4.0))
        .rounded(theme.radius_sm())
        .bg(surface.well_bg)
        .border_1()
        .border_color(surface.well_border)
        .flex()
        .flex_row()
        .items_center()
        .gap(px(6.0))
        .child(div().size(px(8.0)).rounded(PresetRadius::FULL).bg(color))
        .child(
            div()
                .text_size(px(11.0))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text_secondary)
                .child(label.to_string()),
        )
}
