use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Selectable, Sizable, StyledExt};

pub fn render(
    view: &mut WallmodView,
    _window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let split_ratio = view.app.split_diff_ratio;
    let base_path = view.app.base_image_path.clone();
    let preview_path = view.app.preview_path.clone();
    let is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let _hist_data = view.app.histogram_data.clone();
    let _img_name = view.app.image_filename.clone();
    let _img_w = view.app.image_width;
    let _img_h = view.app.image_height;
    let _wcag = view.app.wcag_contrast;
    let _current_theme = view.app.current_theme.clone();
    let _workspace_view = view.app.workspace_view;

    v_flex()
        .size_full()
        .gap_3()
        .child(
            h_flex()
                .gap_2()
                .items_center()
                .justify_center()
                .w_full()
                .child(div().text_xs().font_bold().child("Split Comparison:"))
                .child(
                    Button::new("split_10")
                        .disabled(is_loading)
                        .child(
                            gpui::svg()
                                .path("eye.svg")
                                .size_4()
                                .text_color(cx.theme().primary),
                        )
                        .child("10% Orig")
                        .small()
                        .selected((split_ratio - 0.1).abs() < 0.01)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.split_diff_ratio = 0.1;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("split_30")
                        .disabled(is_loading)
                        .child(
                            gpui::svg()
                                .path("eye.svg")
                                .size_4()
                                .text_color(cx.theme().primary),
                        )
                        .child("30% Orig")
                        .small()
                        .selected((split_ratio - 0.3).abs() < 0.01)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.split_diff_ratio = 0.3;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("split_50")
                        .disabled(is_loading)
                        .child(
                            gpui::svg()
                                .path("eye.svg")
                                .size_4()
                                .text_color(cx.theme().primary),
                        )
                        .child("50% / 50%")
                        .small()
                        .selected((split_ratio - 0.5).abs() < 0.01)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.split_diff_ratio = 0.5;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("split_70")
                        .disabled(is_loading)
                        .child(
                            gpui::svg()
                                .path("eye.svg")
                                .size_4()
                                .text_color(cx.theme().primary),
                        )
                        .child("70% Orig")
                        .small()
                        .selected((split_ratio - 0.7).abs() < 0.01)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.split_diff_ratio = 0.7;
                            cx.notify();
                        })),
                )
                .child(
                    Button::new("split_90")
                        .disabled(is_loading)
                        .child(
                            gpui::svg()
                                .path("eye.svg")
                                .size_4()
                                .text_color(cx.theme().primary),
                        )
                        .child("90% Orig")
                        .small()
                        .selected((split_ratio - 0.9).abs() < 0.01)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.app.split_diff_ratio = 0.9;
                            cx.notify();
                        })),
                ),
        )
        .child(
            h_flex()
                .flex_1()
                .w_full()
                .gap_3()
                .overflow_hidden()
                .child(
                    v_flex()
                        .w(relative(split_ratio))
                        .h_full()
                        .gap_1()
                        .child(div().text_xs().font_bold().child("Original Base Image"))
                        .child(if let Some(bp) = base_path {
                            div()
                                .size_full()
                                .border_1()
                                .border_color(cx.theme().border)
                                .rounded_lg()
                                .overflow_hidden()
                                .child(img(bp).size_full().object_fit(ObjectFit::Contain))
                                .into_any_element()
                        } else {
                            div().child("None").into_any_element()
                        }),
                )
                .child(div().w_1().h_full().bg(cx.theme().primary))
                .child(
                    v_flex()
                        .w(relative(1.0 - split_ratio))
                        .h_full()
                        .gap_1()
                        .child(div().text_xs().font_bold().child("Processed Graded Output"))
                        .child(if let Some(pp) = preview_path {
                            div()
                                .size_full()
                                .border_1()
                                .border_color(cx.theme().border)
                                .rounded_lg()
                                .overflow_hidden()
                                .child(img(pp).size_full().object_fit(ObjectFit::Contain))
                                .into_any_element()
                        } else {
                            div().child("None").into_any_element()
                        }),
                ),
        )
        .into_any_element()
}
