use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::{v_flex, ActiveTheme, StyledExt};

pub fn render(
    view: &mut WallmodView,
    _window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let _split_ratio = view.app.split_diff_ratio;
    let _base_path = view.app.base_image_path.clone();
    let preview_path = view.app.preview_path.clone();
    let _is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let _hist_data = view.app.histogram_data.clone();
    let _img_name = view.app.image_filename.clone();
    let _img_w = view.app.image_width;
    let _img_h = view.app.image_height;
    let _wcag = view.app.wcag_contrast;
    let _current_theme = view.app.current_theme.clone();
    let _workspace_view = view.app.workspace_view;

    if let Some(path) = preview_path {
        div()
            .size_full()
            .relative()
            .border_1()
            .border_color(cx.theme().border)
            .rounded_lg()
            .overflow_hidden()
            .child(img(path).size_full().object_fit(ObjectFit::Contain))
            .into_any_element()
    } else {
        v_flex()
            .gap_4()
            .items_center()
            .justify_center()
            .p_12()
            .border_1()
            .border_color(cx.theme().border)
            .rounded_xl()
            .bg(cx.theme().secondary)
            .child(
                gpui::svg()
                    .path("inbox.svg")
                    .size_12()
                    .text_color(cx.theme().muted_foreground),
            )
            .child(div().text_lg().font_bold().child("No Image Loaded"))
            .child(
                div()
                    .text_sm()
                    .text_color(cx.theme().muted_foreground)
                    .child("Click 'Open Image...' in Color Grading tab to begin color grading."),
            )
            .into_any_element()
    }
}
