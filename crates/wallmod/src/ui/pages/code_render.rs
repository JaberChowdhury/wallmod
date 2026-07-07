use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, StyledExt};

pub fn render(
    view: &mut WallmodView,
    _window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let _split_ratio = view.app.split_diff_ratio;
    let _base_path = view.app.base_image_path.clone();
    let _preview_path = view.app.preview_path.clone();
    let _is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let _hist_data = view.app.histogram_data.clone();
    let _img_name = view.app.image_filename.clone();
    let _img_w = view.app.image_width;
    let _img_h = view.app.image_height;
    let _wcag = view.app.wcag_contrast;
    let _current_theme = view.app.current_theme.clone();
    let _workspace_view = view.app.workspace_view;

    let input_view = view.code_render_input.clone();
    h_flex()
        .size_full()
        .gap_4()
        .p_4()
        .child(
            v_flex()
                .flex_1()
                .h_full()
                .gap_2()
                .child(div().text_sm().font_bold().child("Source Code Editor"))
                .child(
                    div()
                        .flex_1()
                        .w_full()
                        .border_1()
                        .border_color(cx.theme().border)
                        .rounded_lg()
                        .bg(cx.theme().background)
                        .overflow_hidden()
                        .child(
                            gpui_component::input::Input::new(&input_view)
                                .w_full()
                                .h_full(),
                        ),
                ),
        )
        .child(
            v_flex()
                .flex_1()
                .h_full()
                .gap_2()
                .child(div().text_sm().font_bold().child("Silicon Preview"))
                .child(
                    div()
                        .flex_1()
                        .w_full()
                        .border_1()
                        .border_color(cx.theme().border)
                        .rounded_lg()
                        .bg(cx.theme().background)
                        .overflow_hidden()
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(if let Some(preview_path) = &view.app.code_render_preview {
                            img(preview_path.clone())
                                .size_full()
                                .object_fit(ObjectFit::Contain)
                                .into_any_element()
                        } else {
                            div()
                                .text_sm()
                                .text_color(cx.theme().muted_foreground)
                                .child(
                                    "No preview generated. Click 'Render Preview' in the sidebar.",
                                )
                                .into_any_element()
                        }),
                ),
        )
        .into_any_element()
}
