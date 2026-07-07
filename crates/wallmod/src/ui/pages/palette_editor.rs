use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Sizable, StyledExt};

pub fn render(
    view: &mut WallmodView,
    window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let _split_ratio = view.app.split_diff_ratio;
    let _base_path = view.app.base_image_path.clone();
    let _preview_path = view.app.preview_path.clone();
    let is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let _hist_data = view.app.histogram_data.clone();
    let _img_name = view.app.image_filename.clone();
    let _img_w = view.app.image_width;
    let _img_h = view.app.image_height;
    let _wcag = view.app.wcag_contrast;
    let current_theme = view.app.current_theme.clone();
    let _workspace_view = view.app.workspace_view;

    if let crate::app::state::ThemeSource::CustomPalette(ref name, ref colors) = current_theme {
        let colors_clone = colors.clone();
        let selected_idx = view.app.selected_color_idx;

        v_flex().gap_4().size_full().p_6()
                                    .child(
                                        h_flex().justify_between().items_center().flex_wrap().gap_2()
                                            .child(div().text_xl().font_bold().child(format!("Edit Palette: {}", name)))
                                            .child(
                                                h_flex().gap_2()
                                                    .child(Button::new("pe_copy_raw").child("Copy Raw").small().outline().cursor_pointer().on_click(cx.listener(|view, _, _, cx| { view.copy_palette_to_clipboard(cx, "raw"); })))
                                                    .child(Button::new("pe_copy_json").child("Copy JSON").small().outline().cursor_pointer().on_click(cx.listener(|view, _, _, cx| { view.copy_palette_to_clipboard(cx, "json"); })))
                                                    .child(Button::new("pe_copy_obj").child("Copy Object").small().outline().cursor_pointer().on_click(cx.listener(|view, _, _, cx| { view.copy_palette_to_clipboard(cx, "object"); })))
                                                    .child(
                                                        Button::new("btn_apply_edited_palette").disabled(is_loading).child(gpui::svg().path("wand.svg").size_4().text_color(cx.theme().primary)).child("Apply Theme")
                                                            .primary()
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(|this, _, _, cx| {
                                                                this.trigger_async_processing(cx, "Applying edited palette...");
                                                            }))
                                                    )
                                            )
                                    )
                                    .child(div().h_px().w_full().bg(cx.theme().border))
                                    .child(
                                        h_flex().gap_6().w_full().flex_1()
                                            .child(
                                                div().flex_1().flex().flex_wrap().gap_2().content_start()
                                                    .children(colors_clone.into_iter().enumerate().map(|(i, rgb)| {
                                                        let r = rgb[0] as f32 / 255.0;
                                                        let g = rgb[1] as f32 / 255.0;
                                                        let b = rgb[2] as f32 / 255.0;
                                                        let is_selected = selected_idx == Some(i);

                                                        div().id(("palette_color", i)).w(px(48.0)).h(px(48.0)).rounded_md().border_2()
                                                            .border_color(if is_selected { cx.theme().primary } else { cx.theme().border })
                                                            .bg(gpui::Rgba { r, g, b, a: 1.0 })
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(move |view, _, _, cx| {
                                                                view.app.selected_color_idx = Some(i); view.app.needs_hex_sync = true; view.app.needs_slider_sync = true;

                                                                if let crate::app::state::ThemeSource::CustomPalette(_, ref colors) = view.app.current_theme {
                                                                    if let Some(c) = colors.get(i) {
                                                                        let r_slider = cx.new(|_| gpui_component::slider::SliderState::new().min(0.0).max(255.0).step(1.0).default_value(c[0] as f32));
                                                                        let g_slider = cx.new(|_| gpui_component::slider::SliderState::new().min(0.0).max(255.0).step(1.0).default_value(c[1] as f32));
                                                                        let b_slider = cx.new(|_| gpui_component::slider::SliderState::new().min(0.0).max(255.0).step(1.0).default_value(c[2] as f32));

                                                                        view.subscriptions.push(cx.subscribe(&r_slider, |this, _, event: &gpui_component::slider::SliderEvent, cx| if let gpui_component::slider::SliderEvent::Change(val) = event {
                                                                            if let Some(idx) = this.app.selected_color_idx {
                                                                                if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) = this.app.current_theme {
                                                                                    if let Some(c) = colors.get_mut(idx) { c[0] = val.start() as u8; }
                                                                                }
                                                                            }
                                                                            cx.notify();
                                                                        }));
                                                                        view.subscriptions.push(cx.subscribe(&g_slider, |this, _, event: &gpui_component::slider::SliderEvent, cx| if let gpui_component::slider::SliderEvent::Change(val) = event {
                                                                            if let Some(idx) = this.app.selected_color_idx {
                                                                                if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) = this.app.current_theme {
                                                                                    if let Some(c) = colors.get_mut(idx) { c[1] = val.start() as u8; }
                                                                                }
                                                                            }
                                                                            cx.notify();
                                                                        }));
                                                                        view.subscriptions.push(cx.subscribe(&b_slider, |this, _, event: &gpui_component::slider::SliderEvent, cx| if let gpui_component::slider::SliderEvent::Change(val) = event {
                                                                            if let Some(idx) = this.app.selected_color_idx {
                                                                                if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) = this.app.current_theme {
                                                                                    if let Some(c) = colors.get_mut(idx) { c[2] = val.start() as u8; }
                                                                                }
                                                                            }
                                                                            cx.notify();
                                                                        }));

                                                                        view.palette_r_slider = r_slider;
                                                                        view.palette_g_slider = g_slider;
                                                                        view.palette_b_slider = b_slider;
                                                                    }
                                                                }
                                                                cx.notify();
                                                            }))
                                                    }))
                                                    .child(
                                                        h_flex().id("btn_add_color").w(px(48.0)).h(px(48.0)).rounded_md().border_2().border_color(cx.theme().border).border_dashed()
                                                            .justify_center().items_center()
                                                            .child(gpui::svg().path("plus.svg").size_6().text_color(cx.theme().muted_foreground))
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(|view, _, _, cx| {
                                                                if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) = view.app.current_theme {
                                                                    colors.push([128, 128, 128]);
                                                                    cx.notify();
                                                                }
                                                            }))
                                                    )
                                            )
                                            .child(
                                                if let Some(idx) = selected_idx {
                                                    if let Some(rgb) = current_theme.as_custom_palette().and_then(|c| c.1.get(idx).copied()) {
                                                        let hex = format!("#{:02X}{:02X}{:02X}", rgb[0], rgb[1], rgb[2]);
                                                        if view.app.needs_hex_sync {
                                                            view.palette_hex_input.update(cx, |input, cx| {
                                                                input.set_value(hex.clone(), window, cx);
                                                            });
                                                            view.app.needs_hex_sync = false;
                                                        }
                                                        if view.app.needs_slider_sync {
                                                            view.custom_palette_color_picker.update(cx, |s, cx| {
                                                                s.set_value(gpui::Rgba {
                                                                    r: rgb[0] as f32 / 255.0,
                                                                    g: rgb[1] as f32 / 255.0,
                                                                    b: rgb[2] as f32 / 255.0,
                                                                    a: 1.0
                                                                }, window, cx);
                                                            });
                                                            view.app.needs_slider_sync = false;
                                                        }
                                                        v_flex().w(px(250.0)).gap_4().p_4().border_1().border_color(cx.theme().border).rounded_xl().bg(cx.theme().secondary)
                                                            .child(
                                                                h_flex().justify_between().items_center()
                                                                    .child(div().text_lg().font_bold().child("Modify Color"))
                                                                    .child(
                                                                        div().id("btn_delete_color").w(px(32.0)).h(px(32.0)).rounded_md().flex().justify_center().items_center()
                                                                            .hover(|this| this.bg(cx.theme().border))
                                                                            .child(gpui::svg().path("trash.svg").size_4().text_color(gpui::rgb(0xff5555)))
                                                                            .cursor_pointer()
                                                                            .on_click(cx.listener(move |view, _, _, cx| {
                                                                                if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) = view.app.current_theme {
                                                                                    if colors.len() > 1 {
                                                                                        colors.remove(idx);
                                                                                        view.app.selected_color_idx = None;
                                                                                        cx.notify();
                                                                                    } else {
                                                                                        view.app.state = crate::app::AppState::Error("Cannot delete the last color.".to_string());
                                                                                        cx.notify();
                                                                                    }
                                                                                }
                                                                            }))
                                                                    )
                                                            )
                                                            .child(
                                                                gpui_component::color_picker::ColorPicker::new(&view.custom_palette_color_picker)
                                                            )
                                                            .into_any_element()
                                                    } else {
                                                        div().into_any_element()
                                                    }
                                                } else {
                                                    v_flex().w(px(250.0)).p_4().border_1().border_color(cx.theme().border).rounded_xl().bg(cx.theme().secondary).items_center().justify_center()
                                                        .child(div().text_sm().text_color(cx.theme().muted_foreground).text_center().child("Click a color block to modify it."))
                                                        .into_any_element()
                                                }
                                            )
                                    )
                                    .into_any_element()
    } else {
        v_flex()
            .gap_4()
            .size_full()
            .p_6()
            .items_center()
            .justify_center()
            .child(
                div()
                    .text_lg()
                    .text_color(cx.theme().muted_foreground)
                    .child("Please select a Custom Palette or extract colors first."),
            )
            .into_any_element()
    }
}

#[allow(dead_code)]
fn generate_tailwind_shades(r: u8, g: u8, b: u8) -> Vec<(&'static str, [u8; 3])> {
    let mix = |c1: [u8; 3], c2: [u8; 3], weight: f32| -> [u8; 3] {
        [
            (c1[0] as f32 * weight + c2[0] as f32 * (1.0 - weight)) as u8,
            (c1[1] as f32 * weight + c2[1] as f32 * (1.0 - weight)) as u8,
            (c1[2] as f32 * weight + c2[2] as f32 * (1.0 - weight)) as u8,
        ]
    };
    let w = [255, 255, 255];
    let k = [0, 0, 0];
    let base = [r, g, b];
    vec![
        ("50", mix(w, base, 0.95)),
        ("100", mix(w, base, 0.9)),
        ("200", mix(w, base, 0.75)),
        ("300", mix(w, base, 0.6)),
        ("400", mix(w, base, 0.3)),
        ("500", base),
        ("600", mix(k, base, 0.25)),
        ("700", mix(k, base, 0.45)),
        ("800", mix(k, base, 0.65)),
        ("900", mix(k, base, 0.8)),
        ("950", mix(k, base, 0.9)),
    ]
}
