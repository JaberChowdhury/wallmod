use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::scroll::ScrollableElement;
use gpui_component::{v_flex, ActiveTheme, StyledExt};

pub fn render_tools_ext(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
    let _is_loading = view.app.state.is_loading();
    let _sidebar_tab = view.app.sidebar_tab;
    let _sub_tab = view.app.option_group_tab;
    let _selected_preset = view.app.selected_preset.clone();
    let _algo = view.app.algorithm;
    let _luma = view.app.preserve_luma;
    let _hald_lvl = view.app.hald_level;
    let _sync_a = view.app.sync_alacritty;
    let _sync_k = view.app.sync_kitty;
    let _backend = view.app.wallpaper_backend;
    let _transition = view.app.swww_transition.clone();
    let _display = view.app.target_display.clone();
    let _blur_sigma = view.app.blur_sigma;
    let _dither = view.app.dither_enabled;
    let _psort = view.app.pixel_sort_enabled;
    let _seam_target = view.app.seam_carve_target;
    let _img_w = view.app.image_width;
    let _ps = view.app.photoshop_params;
    let _daemon = view.app.daemon_enabled;
    let _day_t = view.app.day_theme.clone();
    let _night_t = view.app.night_theme.clone();
    let _current_theme = view.app.current_theme.clone();
    let _chaining_mode = view.app.chaining_mode;
    let _bit_depth = view.app.global_bit_depth;
    let _view_entity = cx.entity().clone();

    v_flex()
        .gap_4()
        .w_full()
        .flex_1()
        .overflow_y_scrollbar()
        .child(div().h_px().w_full().bg(cx.theme().border))
        .child(
            div()
                .text_sm()
                .font_bold()
                .child("AI Super-Resolution Engine"),
        )
        .child(
            div()
                .p_3()
                .border_1()
                .border_color(cx.theme().border)
                .rounded_md()
                .bg(cx.theme().secondary)
                .text_xs()
                .child("Real-ESRGAN neural upscaling pipeline is queued in Category H roadmap."),
        )
        .child(
            div()
                .text_sm()
                .font_bold()
                .child("OCR Wallpaper Extraction"),
        )
        .child(
            div()
                .p_3()
                .border_1()
                .border_color(cx.theme().border)
                .rounded_md()
                .bg(cx.theme().secondary)
                .text_xs()
                .child(
                    "Tesseract quote and text extraction pipeline is queued in Category H roadmap.",
                ),
        )
        .into_any_element()
}
