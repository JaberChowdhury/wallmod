use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Sizable, StyledExt};

pub fn render(
    view: &mut WallmodView,
    _window: &mut Window,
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
    let _current_theme = view.app.current_theme.clone();
    let _workspace_view = view.app.workspace_view;

    let extracted_cols = view.app.extracted_colors.clone();
    v_flex().gap_4().size_full().p_6()
                                .child(
                                    h_flex().justify_between().items_center()
                                        .child(div().text_xl().font_bold().child("Dominant Color Analytics"))
                                        .child(
                                            h_flex().gap_2()
                                                .child(
                                                    if extracted_cols.is_some() {
                                                        Button::new("btn_apply_extracted").disabled(is_loading).child(gpui::svg().path("wand.svg").size_4().text_color(cx.theme().primary)).child("Use as Preset")
                                                            .primary()
                                                            .cursor_pointer()
                                                            .on_click(cx.listener(|this, _, _, cx| {
                                                                if let Some(extracted) = &this.app.extracted_colors {
                                                                    let colors: Vec<[u8; 3]> = extracted.iter().filter_map(|(hex, _)| {
                                                                        let s = hex.trim_start_matches('#');
                                                                        if s.len() == 6 {
                                                                            let r = u8::from_str_radix(&s[0..2], 16).ok()?;
                                                                            let g = u8::from_str_radix(&s[2..4], 16).ok()?;
                                                                            let b = u8::from_str_radix(&s[4..6], 16).ok()?;
                                                                            Some([r, g, b])
                                                                        } else {
                                                                            None
                                                                        }
                                                                    }).collect();
                                                                    let new_theme = crate::app::state::ThemeSource::CustomPalette("Extracted".to_string(), colors);
                                                                    this.app.apply_theme(new_theme);
                                                                    this.app.selected_preset = None;
                                                                    this.app.workspace_view = crate::app::state::WorkspaceView::PaletteEditor;
                                                                    this.app.selected_color_idx = None;
                                                                    this.trigger_async_processing(cx, "Applying extracted palette...");
                                                                }
                                                            }))
                                                            .into_any_element()
                                                    } else {
                                                        div().into_any_element()
                                                    }
                                                )
                                                .child(
                                                    Button::new("btn_extract_cols").disabled(is_loading).child(gpui::svg().path("palette.svg").size_4().text_color(cx.theme().primary)).child("Extract k-Means Colors")
                                                        .primary()
                                                        .cursor_pointer()
                                                        .on_click(cx.listener(|this, _, _, cx| {
                                                            this.trigger_async_extraction(cx);
                                                        }))
                                                )
                                        )
                                )
                                .child(div().h_px().w_full().bg(cx.theme().border))
                                .child(
                                    if let Some(cols) = extracted_cols {
                                        v_flex().gap_6().w_full()
                                            .child(
                                                h_flex().w_full().h(px(32.0)).rounded_xl().overflow_hidden().border_1().border_color(cx.theme().border.opacity(0.3))
                                                    .children(cols.iter().map(|(hex, pct)| {
                                                        let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0);
                                                        let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0);
                                                        let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0);
                                                        div().h_full().bg(gpui::Rgba { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: 1.0 })
                                                            .w(gpui::relative(if pct.is_nan() { 0.0 } else { pct.clamp(0.0, 1.0) }))
                                                    }))
                                            )
                                            .child(
                                                div().flex().flex_wrap().gap_4().w_full()
                                                    .children(cols.clone().into_iter().map(|(hex, pct)| {
                                                        let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0);
                                                        let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0);
                                                        let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0);
                                                        let pct_display = format!("{:.1}%", pct * 100.0);

                                                        v_flex().gap_2().w(px(140.0)).p_3().border_1().border_color(cx.theme().border).rounded_lg().bg(cx.theme().secondary)
                                                            .child(
                                                                h_flex().gap_3().items_center().justify_between()
                                                                    .child(
                                                                        h_flex().gap_3().items_center()
                                                                            .child(div().w(px(16.0)).h(px(16.0)).rounded_full().bg(gpui::Rgba { r: r as f32 / 255.0, g: g as f32 / 255.0, b: b as f32 / 255.0, a: 1.0 }).border_1().border_color(cx.theme().border.opacity(0.5)))
                                                                            .child(div().text_sm().font_bold().child(hex.clone()))
                                                                    )
                                                                    .child({
                                                                        let hex_clone = hex.clone();
                                                                        let is_fav = view.app.favorite_colors.contains(&hex_clone);
                                                                        let mut b = Button::new(format!("fav_{}", hex_clone.clone()))
                                                                            .child(gpui::svg().path(if is_fav { "heart-filled.svg" } else { "heart.svg" }).size_4().text_color(if is_fav { cx.theme().background } else { cx.theme().muted_foreground }));
                                                                        if is_fav {
                                                                            b = b.child(div().text_xs().child("Saved")).primary();
                                                                        } else {
                                                                            b = b.ghost();
                                                                        }

                                                                        b.small()
                                                                            .cursor_pointer()
                                                                            .on_click(cx.listener(move |this, _, _, cx| {
                                                                                if this.app.favorite_colors.contains(&hex_clone) {
                                                                                    this.app.favorite_colors.retain(|x| x != &hex_clone);
                                                                                } else {
                                                                                    this.app.favorite_colors.push(hex_clone.clone());
                                                                                }
                                                                                cx.notify();
                                                                            }))
                                                                    })
                                                            )
                                                            .child(
                                                                h_flex().justify_between()
                                                                    .child(div().text_xs().text_color(cx.theme().muted_foreground).child(format!("{},{},{}", r, g, b)))
                                                                    .child(div().text_xs().font_bold().text_color(cx.theme().primary).child(pct_display))
                                                            )
                                                    }))
                                            )
                                            .child(div().w_full().h_px().bg(cx.theme().border))
                                            .child(div().text_sm().font_bold().child("Generated Shades (Tailwind-like)"))
                                            .child(
                                                v_flex().gap_4().w_full().children(cols.clone().into_iter().map(|(hex, _pct)| {
                                                    let r = u8::from_str_radix(&hex[1..3], 16).unwrap_or(0);
                                                    let g = u8::from_str_radix(&hex[3..5], 16).unwrap_or(0);
                                                    let b = u8::from_str_radix(&hex[5..7], 16).unwrap_or(0);

                                                    let shades = generate_tailwind_shades(r, g, b);

                                                    v_flex().gap_2().w_full()
                                                        .child(div().text_xs().font_bold().text_color(cx.theme().muted_foreground).child(hex.clone()))
                                                        .child(
                                                            h_flex().gap_1().w_full().h(px(40.0)).rounded_lg().overflow_hidden().border_1().border_color(cx.theme().border)
                                                                .children(shades.into_iter().map(|(label, rgb)| {
                                                                    let hex_shade = format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]);
                                                                    v_flex().flex_1().h_full().bg(gpui::Rgba { r: rgb[0] as f32 / 255.0, g: rgb[1] as f32 / 255.0, b: rgb[2] as f32 / 255.0, a: 1.0 })
                                                                        .justify_center().items_center()
                                                                        .child(div().text_xs().font_bold().text_color(
                                                                            if rgb[0] as u32 + rgb[1] as u32 + rgb[2] as u32 > 382 { gpui::Rgba { r: 0.1, g: 0.1, b: 0.1, a: 1.0 } } else { gpui::Rgba { r: 0.9, g: 0.9, b: 0.9, a: 1.0 } }
                                                                        ).child(label))
                                                                        .child(div().text_xs().text_color(
                                                                            if rgb[0] as u32 + rgb[1] as u32 + rgb[2] as u32 > 382 { gpui::Rgba { r: 0.3, g: 0.3, b: 0.3, a: 1.0 } } else { gpui::Rgba { r: 0.7, g: 0.7, b: 0.7, a: 1.0 } }
                                                                        ).child(hex_shade))
                                                                }))
                                                        )
                                                }))
                                            )
                                            .into_any_element()
                                    } else {
                                        div().flex_1().flex().items_center().justify_center().text_color(cx.theme().muted_foreground)
                                            .child("No colors extracted. Click the button above to run the K-Means extraction algorithm.")
                                            .into_any_element()
                                    }
                                )
                                .into_any_element()
}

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
