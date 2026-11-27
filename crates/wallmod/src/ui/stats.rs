//! Floating statistics panel for the UI.

use crate::ui::WallmodView;
use gpui_kit::*;
use gpui_kit_material::color::ColorRole;
use gpui_kit_material::theme::color as mcolor;

#[inline]
fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

pub fn render_floating_stats(
    app: &crate::app::WallmodApp,
    _cx: &mut Context<WallmodView>,
) -> AnyElement {
    let primary = mcolor(ColorRole::PRIMARY);
    let on_surface = mcolor(ColorRole::ON_SURFACE);
    let on_surface_variant = mcolor(ColorRole::ON_SURFACE_VARIANT);
    let outline_variant = mcolor(ColorRole::OUTLINE_VARIANT);
    let surface_container = mcolor(ColorRole::SURFACE_CONTAINER);

    let avg_cpu = if app.sys_cpu_threads.is_empty() {
        0.0
    } else {
        app.sys_cpu_threads.iter().sum::<f32>() / app.sys_cpu_threads.len() as f32
    };

    let mut items = Vec::new();
    if app.ui.float_show_fps {
        items.push(
            h_flex()
                .justify_between()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(on_surface_variant)
                        .child("FPS"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0x22c55e))
                        .child(format!("{:.0}", app.current_fps)),
                )
                .into_any_element(),
        );
    }
    if app.ui.float_show_ram {
        items.push(
            h_flex()
                .justify_between()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(on_surface_variant)
                        .child("RAM"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(primary)
                        .child(format!("{:.1}%", app.sys_ram_percent)),
                )
                .into_any_element(),
        );
    }
    if app.ui.float_show_cpu {
        items.push(
            h_flex()
                .justify_between()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(on_surface_variant)
                        .child("CPU (Avg)"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(primary)
                        .child(format!("{:.0}%", avg_cpu)),
                )
                .into_any_element(),
        );
    }
    if items.is_empty() {
        items.push(
            div()
                .text_size(px(12.))
                .text_color(on_surface_variant)
                .child("No stats enabled")
                .into_any_element(),
        );
    }

    let mut panel_bg = surface_container;
    panel_bg.a = 0.80;
    let mut panel_border = outline_variant;
    panel_border.a = 0.4;
    let mut divider = outline_variant;
    divider.a = 0.5;

    div()
        .absolute()
        .bottom_6()
        .right_6()
        .p_3()
        .gap_2()
        .flex()
        .flex_col()
        .min_w(px(130.0))
        .rounded_xl()
        .bg(panel_bg)
        .border_1()
        .border_color(panel_border)
        .shadow_2xl()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .pb_1()
                .border_b_1()
                .border_color(divider)
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(on_surface)
                        .child("SYSTEM STATS"),
                )
                .child(gpui_kit::svg().path("monitor.svg").size_3().text_color(primary)),
        )
        .children(items)
        .into_any_element()
}
