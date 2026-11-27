//! Color swatch component displaying active palette shades.

use crate::app::ThemeSource;
use gpui_kit::*;
use gpui_kit_material::color::ColorRole;
use gpui_kit_material::components::{material_button, ButtonSize, ButtonVariant};
use gpui_kit_material::theme::color as mcolor;

#[inline]
fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

#[inline]
fn v_flex() -> Div {
    div().flex().flex_col()
}

/// Renders a color swatch card representing the top shades of the selected theme palette.
pub fn render_swatches(
    current_theme: &ThemeSource,
    cx: &mut Context<crate::ui::WallmodView>,
) -> impl IntoElement {
    let shades = current_theme.get_shades();
    let primary = mcolor(ColorRole::PRIMARY);
    let on_surface_variant = mcolor(ColorRole::ON_SURFACE_VARIANT);
    let outline_variant = mcolor(ColorRole::OUTLINE_VARIANT);
    let surface_container = mcolor(ColorRole::SURFACE_CONTAINER);

    let hex_shades: Vec<String> = shades
        .iter()
        .map(|rgb| format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]))
        .collect();

    let hex_for_raw = hex_shades.clone();
    let hex_for_json = hex_shades.clone();
    let hex_for_obj = hex_shades.clone();

    v_flex()
        .w_full()
        .p_3()
        .gap_2()
        .border_1()
        .border_color(outline_variant)
        .rounded_lg()
        .bg(surface_container)
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(on_surface_variant)
                        .child("ACTIVE PALETTE SHADES"),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .text_color(primary)
                        .child(current_theme.display_name()),
                ),
        )
        .child(if shades.is_empty() {
            div()
                .w_full()
                .h_6()
                .flex()
                .items_center()
                .justify_center()
                .text_size(px(12.))
                .text_color(on_surface_variant)
                .child("No Theme Selected (Original Colors)")
                .into_any_element()
        } else {
            h_flex()
                .w_full()
                .h_6()
                .gap_1()
                .children(shades.iter().take(8).map(|&rgb| {
                    let color = rgb_to_hsla(rgb[0], rgb[1], rgb[2]);
                    let mut border = outline_variant;
                    border.a = 0.3;
                    div()
                        .flex_1()
                        .h_full()
                        .rounded_sm()
                        .bg(color)
                        .border_1()
                        .border_color(border)
                }))
                .into_any_element()
        })
        .child(
            h_flex()
                .gap_1()
                .w_full()
                .child(
                    material_button("btn_copy_hex", ButtonVariant::Outlined)
                        .button_size(ButtonSize::Small)
                        .flex_1()
                        .on_click(cx.listener(move |_, _, _, cx| {
                            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(
                                hex_for_raw.join(", "),
                            ));
                        }))
                        .child("Copy Hex"),
                )
                .child(
                    material_button("btn_copy_json", ButtonVariant::Outlined)
                        .button_size(ButtonSize::Small)
                        .flex_1()
                        .on_click(cx.listener(move |_, _, _, cx| {
                            let entries = hex_for_json
                                .iter()
                                .map(|s| format!("\"{}\"", s))
                                .collect::<Vec<_>>()
                                .join(",\n  ");
                            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(format!(
                                "[\n  {}\n]",
                                entries
                            )));
                        }))
                        .child("Copy JSON"),
                )
                .child(
                    material_button("btn_copy_obj", ButtonVariant::Outlined)
                        .button_size(ButtonSize::Small)
                        .flex_1()
                        .on_click(cx.listener(move |_, _, _, cx| {
                            let entries: Vec<String> = hex_for_obj
                                .iter()
                                .enumerate()
                                .map(|(i, s)| format!("  \"color_{}\": \"{}\"", i + 1, s))
                                .collect();
                            cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(format!(
                                "{{\n{}\n}}",
                                entries.join(",\n")
                            )));
                        }))
                        .child("Copy Obj"),
                ),
        )
        .child(
            material_button("btn_edit_palette", ButtonVariant::Tonal)
                .button_size(ButtonSize::Small)
                .w_full()
                .on_click(cx.listener(|view, _, _, cx| {
                    if let ThemeSource::CustomPalette(_, _) = view.app.current_theme {
                        // Already a custom palette
                    } else {
                        let shades = view.app.current_theme.get_shades();
                        let new_theme = ThemeSource::CustomPalette(
                            format!("Custom {}", view.app.current_theme.display_name()),
                            shades,
                        );
                        view.app.apply_theme(new_theme);
                        view.app.selected_preset = None;
                    }
                    view.app.ui.workspace_view = crate::app::WorkspaceView::PaletteEditor;
                    view.app.ui.selected_color_idx = None;
                    cx.notify();
                }))
                .child(
                    h_flex()
                        .gap_1()
                        .items_center()
                        .child(gpui_kit::svg().path("wand.svg").size_4().text_color(primary))
                        .child("Edit Palette..."),
                ),
        )
}

/// Helper to convert 8-bit RGB to GPUI Hsla color.
fn rgb_to_hsla(r: u8, g: u8, b: u8) -> Hsla {
    let rf = r as f32 / 255.0;
    let gf = g as f32 / 255.0;
    let bf = b as f32 / 255.0;

    let max = rf.max(gf).max(bf);
    let min = rf.min(gf).min(bf);
    let delta = max - min;

    let l = (max + min) / 2.0;

    let s = if delta == 0.0 {
        0.0
    } else {
        delta / (1.0 - (2.0 * l - 1.0).abs())
    };

    let mut h = if delta == 0.0 {
        0.0
    } else if max == rf {
        ((gf - bf) / delta).rem_euclid(6.0) / 6.0
    } else if max == gf {
        ((bf - rf) / delta + 2.0) / 6.0
    } else {
        ((rf - gf) / delta + 4.0) / 6.0
    };

    if h < 0.0 {
        h += 1.0;
    }

    Hsla { h, s, l, a: 1.0 }
}
