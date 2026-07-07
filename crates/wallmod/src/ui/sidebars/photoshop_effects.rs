use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::scroll::ScrollableElement;
use gpui_component::slider::Slider;
use gpui_component::switch::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Selectable, Sizable, StyledExt};

pub fn render_photoshop_effects(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let _sidebar_tab = view.app.sidebar_tab;
    let sub_tab = view.app.option_group_tab;
    let _selected_preset = view.app.selected_preset.clone();
    let _algo = view.app.algorithm;
    let _luma = view.app.preserve_luma;
    let _hald_lvl = view.app.hald_level;
    let _sync_a = view.app.sync_alacritty;
    let _sync_k = view.app.sync_kitty;
    let _backend = view.app.wallpaper_backend;
    let _transition = view.app.swww_transition.clone();
    let _display = view.app.target_display.clone();
    let blur_sigma = view.app.blur_sigma;
    let dither = view.app.dither_enabled;
    let psort = view.app.pixel_sort_enabled;
    let seam_target = view.app.seam_carve_target;
    let img_w = view.app.image_width;
    let ps = view.app.photoshop_params;
    let _daemon = view.app.daemon_enabled;
    let _day_t = view.app.day_theme.clone();
    let _night_t = view.app.night_theme.clone();
    let _current_theme = view.app.current_theme.clone();
    let _chaining_mode = view.app.chaining_mode;
    let _bit_depth = view.app.global_bit_depth;
    let _view_entity = cx.entity().clone();

    v_flex()
        .gap_3()
        .w_full()
        .flex_1()
        .overflow_y_scrollbar()
        .child(
            h_flex()
                .gap_1()
                .w_full()
                .p_1()
                .bg(cx.theme().secondary)
                .rounded_md()
                .child(
                    Button::new("sub_ps_0")
                        .child(gpui::svg().path("settings.svg").size_4().text_color(
                            if sub_tab == 0 {
                                cx.theme().secondary
                            } else {
                                cx.theme().primary
                            },
                        ))
                        .child("Basic Adjust")
                        .small()
                        .flex_1()
                        .selected(sub_tab == 0)
                        .when(sub_tab == 0, |this| this.primary())
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.option_group_tab = 0;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("sub_ps_1")
                        .child(gpui::svg().path("palette.svg").size_4().text_color(
                            if sub_tab == 1 {
                                cx.theme().secondary
                            } else {
                                cx.theme().primary
                            },
                        ))
                        .child("Color & Blur")
                        .small()
                        .flex_1()
                        .selected(sub_tab == 1)
                        .when(sub_tab == 1, |this| this.primary())
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.option_group_tab = 1;
                            cx.notify();
                        })),
                ),
        )
        .child(if sub_tab == 0 {
            v_flex()
                .gap_3()
                .w_full()
                .child(div().text_sm().font_bold().child("Brightness & Contrast"))
                .child(
                    v_flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            div()
                                .text_sm()
                                .child(format!("Brightness: {}", ps.brightness)),
                        )
                        .child(Slider::new(&view.brightness_slider).disabled(is_loading)),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            div()
                                .text_sm()
                                .child(format!("Contrast: {:.0}", ps.contrast)),
                        )
                        .child(Slider::new(&view.contrast_slider).disabled(is_loading)),
                )
        } else {
            v_flex()
                .gap_3()
                .w_full()
                .child(div().text_sm().font_bold().child("Color & Effects"))
                .child(
                    v_flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            div()
                                .text_sm()
                                .child(format!("Saturation: {:.2}", ps.saturation)),
                        )
                        .child(Slider::new(&view.saturation_slider).disabled(is_loading)),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .pt_1()
                        .child(div().text_sm().child(format!("Hue Shift: {}°", ps.hue)))
                        .child(Slider::new(&view.hue_slider).disabled(is_loading)),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .pt_1()
                        .child(
                            div()
                                .text_sm()
                                .child(format!("Blur Radius: {:.1}px", blur_sigma)),
                        )
                        .child(Slider::new(&view.blur_slider).disabled(is_loading)),
                )
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().child("Dithering Diffusion"))
                        .child(
                            Switch::new("sw_dither")
                                .disabled(is_loading)
                                .checked(dither)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, val: &bool, _, cx| {
                                    this.app.dither_enabled = *val;
                                    this.trigger_async_processing(
                                        cx,
                                        "Applying dithering diffusion...",
                                    );
                                })),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .child(div().text_sm().child("Cyberpunk Pixel Sorting"))
                        .child(
                            Switch::new("sw_psort")
                                .disabled(is_loading)
                                .checked(psort)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, val: &bool, _, cx| {
                                    this.app.pixel_sort_enabled = *val;
                                    this.trigger_async_processing(cx, "Applying pixel sorting...");
                                })),
                        ),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .pt_1()
                        .child(div().text_sm().child(format!(
                            "Seam Carving Target: {}px",
                            if seam_target == 0 {
                                "Full".to_string()
                            } else {
                                seam_target.to_string()
                            }
                        )))
                        .child(
                            h_flex()
                                .gap_1()
                                .child(
                                    Button::new("sc_full")
                                        .disabled(is_loading)
                                        .child("100%")
                                        .small()
                                        .selected(seam_target == 0)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.seam_carve_target = 0;
                                            this.trigger_async_processing(
                                                cx,
                                                "Restoring full width...",
                                            );
                                        })),
                                )
                                .child(
                                    Button::new("sc_85")
                                        .disabled(is_loading)
                                        .child("85%")
                                        .small()
                                        .selected(
                                            seam_target > 0
                                                && seam_target >= (img_w as f32 * 0.8) as u32,
                                        )
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let w = (this.app.image_width as f32 * 0.85) as u32;
                                            this.app.seam_carve_target =
                                                if w > 0 { w } else { 1600 };
                                            this.trigger_async_processing(
                                                cx,
                                                "Seam carving (85%)...",
                                            );
                                        })),
                                )
                                .child(
                                    Button::new("sc_70")
                                        .disabled(is_loading)
                                        .child("70%")
                                        .small()
                                        .selected(
                                            seam_target > 0
                                                && seam_target < (img_w as f32 * 0.8) as u32,
                                        )
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            let w = (this.app.image_width as f32 * 0.70) as u32;
                                            this.app.seam_carve_target =
                                                if w > 0 { w } else { 1280 };
                                            this.trigger_async_processing(
                                                cx,
                                                "Seam carving (70%)...",
                                            );
                                        })),
                                ),
                        ),
                )
        })
        .into_any_element()
}
