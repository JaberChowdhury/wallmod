//! Histogram waveform display component.

use crate::modules::histogram::HistogramData;
use gpui_kit::*;
use gpui_kit_material::color::ColorRole;
use gpui_kit_material::theme::color as mcolor;

#[inline]
fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

#[inline]
fn v_flex() -> Div {
    div().flex().flex_col()
}

/// Renders a 64-bar frequency equalizer representing the image luma and color distribution.
pub fn render_histogram(
    data: Option<&HistogramData>,
    _cx: &mut Context<crate::ui::WallmodView>,
) -> impl IntoElement {
    let primary = mcolor(ColorRole::PRIMARY);
    let on_surface_variant = mcolor(ColorRole::ON_SURFACE_VARIANT);
    let outline_variant = mcolor(ColorRole::OUTLINE_VARIANT);
    let surface_container = mcolor(ColorRole::SURFACE_CONTAINER);
    let mut bar_color = primary;
    bar_color.a = 0.85;

    v_flex()
        .w_full()
        .p_4()
        .gap_2()
        .border_1()
        .border_color(outline_variant)
        .rounded_xl()
        .bg(surface_container)
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(14.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(primary)
                        .child("Color Waveform Histogram"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(on_surface_variant)
                        .child("Logarithmic Scale"),
                ),
        )
        .child(if let Some(hist) = data {
            let max = hist.max_count as f32;
            let max_log = if max > 0.0 { (max + 1.0).ln() } else { 1.0 };

            // Downsample 256 bins into 64 visual frequency bars
            let mut bars = [0.0f32; 64];
            for (i, bar) in bars.iter_mut().enumerate() {
                let mut sum = 0u32;
                for j in 0..4 {
                    sum += hist.luma[i * 4 + j];
                }
                let avg = sum as f32 / 4.0;
                let norm = if avg > 0.0 {
                    (avg + 1.0).ln() / max_log
                } else {
                    0.05
                };
                *bar = norm.clamp(0.05, 1.0);
            }

            h_flex()
                .w_full()
                .h_32()
                .items_end()
                .gap_px()
                .pt_2()
                .children(bars.iter().map(|&height_ratio| {
                    div()
                        .flex_1()
                        .h(gpui_kit::Length::Definite(gpui_kit::DefiniteLength::Fraction(
                            height_ratio,
                        )))
                        .rounded_t_sm()
                        .bg(bar_color)
                }))
                .into_any_element()
        } else {
            div()
                .w_full()
                .h_32()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .text_color(on_surface_variant)
                .child("No histogram computed (load an image to analyze channels)")
                .into_any_element()
        })
}
