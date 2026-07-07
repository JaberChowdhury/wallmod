//! Main workspace presentation dispatcher with global loading and error overlays.

use crate::app::state::WorkspaceView;
use crate::ui::pages;
use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::ButtonVariants;
use gpui_component::{h_flex, v_flex, ActiveTheme, StyledExt};

pub fn render_workspace(
    view: &mut WallmodView,
    window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let loading_msg = match &view.app.state {
        crate::app::AppState::Loading(_, s) => s.clone(),
        _ => "Processing...".to_string(),
    };
    let error_msg = match &view.app.state {
        crate::app::AppState::Error(e) => Some(e.clone()),
        _ => None,
    };

    div()
        .size_full()
        .relative()
        .child(
            match view.app.workspace_view {
                WorkspaceView::Standard => pages::home::render(view, window, cx).into_any_element(),
                WorkspaceView::SplitDiff => pages::split_diff::render(view, window, cx).into_any_element(),
                WorkspaceView::Telemetry => pages::telemetry::render(view, window, cx).into_any_element(),
                WorkspaceView::ExtractColor => pages::extract_color::render(view, window, cx).into_any_element(),
                WorkspaceView::FavoriteColors => pages::favorites::render_favorites(view, window, cx).into_any_element(),
                WorkspaceView::PaletteEditor => pages::palette_editor::render(view, window, cx).into_any_element(),
                WorkspaceView::Albums => pages::gallery::render(view, window, cx).into_any_element(),
                WorkspaceView::NodePipeline => pages::node_pipeline::render(view, window, cx).into_any_element(),
                WorkspaceView::CodeRender => pages::code_render::render(view, window, cx).into_any_element(),
                WorkspaceView::Gowall => pages::terminal::render(view, window, cx).into_any_element(),
            }
        )
        .children(if is_loading {
            Some(
                v_flex()
                    .absolute()
                    .inset_0()
                    .bg(gpui::Rgba { r: 0.04, g: 0.04, b: 0.06, a: 0.35 })
                    .items_center()
                    .justify_center()
                    .child(
                        v_flex()
                            .px_8()
                            .py_6()
                            .rounded_2xl()
                            .bg(cx.theme().background.opacity(0.96))
                            .border_1()
                            .border_color(cx.theme().primary.opacity(0.4))
                            .shadow_2xl()
                            .items_center()
                            .gap_4()
                            .child(
                                h_flex()
                                    .gap_4()
                                    .items_center()
                                    .child(div().rounded_full().bg(gpui::Rgba { r: 0.2, g: 0.8, b: 1.0, a: 0.9 })
                                        .with_animation(
                                            "dot1",
                                            Animation::new(std::time::Duration::from_secs_f32(1.2)).repeat(),
                                            |this, delta| {
                                                let scale = 1.0 + (delta * std::f32::consts::PI * 2.0).sin() * 0.5;
                                                this.w(px(14.0 * scale)).h(px(14.0 * scale))
                                            }
                                        )
                                    )
                                    .child(div().rounded_full().bg(gpui::Rgba { r: 0.6, g: 0.4, b: 1.0, a: 0.9 })
                                        .with_animation(
                                            "dot2",
                                            Animation::new(std::time::Duration::from_secs_f32(1.2)).repeat(),
                                            |this, delta| {
                                                let scale = 1.0 + ((delta + 0.33) * std::f32::consts::PI * 2.0).sin() * 0.5;
                                                this.w(px(14.0 * scale)).h(px(14.0 * scale))
                                            }
                                        )
                                    )
                                    .child(div().rounded_full().bg(gpui::Rgba { r: 1.0, g: 0.3, b: 0.6, a: 0.9 })
                                        .with_animation(
                                            "dot3",
                                            Animation::new(std::time::Duration::from_secs_f32(1.2)).repeat(),
                                            |this, delta| {
                                                let scale = 1.0 + ((delta + 0.66) * std::f32::consts::PI * 2.0).sin() * 0.5;
                                                this.w(px(14.0 * scale)).h(px(14.0 * scale))
                                            }
                                        )
                                    )
                            )
                            .child(
                                div()
                                    .text_sm()
                                    .font_bold()
                                    .text_color(cx.theme().foreground)
                                    .child(loading_msg)
                            )
                    )
                    .into_any_element()
            )
        } else {
            error_msg.map(|err| {
                v_flex()
                    .absolute()
                    .inset_0()
                    .bg(gpui::Rgba { r: 0.0, g: 0.0, b: 0.0, a: 0.85 })
                    .items_center()
                    .justify_center()
                    .child(
                        v_flex()
                            .w(px(460.0))
                            .p_6()
                            .gap_4()
                            .bg(cx.theme().secondary)
                            .border_1()
                            .border_color(gpui::Rgba { r: 0.9, g: 0.2, b: 0.2, a: 0.8 })
                            .rounded_2xl()
                            .shadow_2xl()
                            .items_center()
                            .child(gpui::svg().path("circle-alert.svg").size_12().text_color(gpui::Rgba { r: 0.9, g: 0.2, b: 0.2, a: 1.0 }))
                            .child(div().text_lg().font_bold().text_color(cx.theme().foreground).child("Processing Diagnostic Error"))
                            .child(div().text_sm().text_center().text_color(cx.theme().muted_foreground).child(err.to_string()))
                            .child(div().h_px().w_full().bg(cx.theme().border))
                            .child(div().text_xs().text_color(cx.theme().muted_foreground).child("Troubleshooting: Ensure image format is supported or try a lower resolution target."))
                            .child(
                                gpui_component::button::Button::new("btn_err_dismiss")
                                    .child(gpui::svg().path("check.svg").size_4().text_color(cx.theme().primary))
                                    .child("Dismiss & Return")
                                    .primary()
                                    .cursor_pointer()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.app.state = crate::app::AppState::Idle;
                                        cx.notify();
                                    }))
                            )
                    )
                    .into_any_element()
            })
        })
}
