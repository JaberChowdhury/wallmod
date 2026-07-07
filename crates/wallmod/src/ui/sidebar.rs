//! Categorized left sidebar navigation component.

use crate::app::SidebarTab;
use crate::ui::sidebars;
use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, StyledExt};

pub fn render_sidebar(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
    v_flex()
        .w(px(350.0))
        .h_full()
        .border_r_1()
        .border_color(cx.theme().border)
        .p_4()
        .gap_4()
        .child(
            if matches!(
                view.app.sidebar_tab,
                SidebarTab::ColorGrading
                    | SidebarTab::PhotoshopEffects
                    | SidebarTab::DesktopEngine
                    | SidebarTab::ToolsExt
                    | SidebarTab::ExportSync
            ) {
                h_flex()
                    .gap_1()
                    .w_full()
                    .p_1()
                    .bg(cx.theme().secondary)
                    .rounded_md()
                    .children(
                        [
                            (SidebarTab::ColorGrading, "Color"),
                            (SidebarTab::PhotoshopEffects, "Effects"),
                            (SidebarTab::DesktopEngine, "Engine"),
                            (SidebarTab::ToolsExt, "AI Tools"),
                            (SidebarTab::ExportSync, "Export"),
                        ]
                        .into_iter()
                        .map(|(tab, label)| {
                            let active = view.app.sidebar_tab == tab;
                            div()
                                .id(("sb-cat", tab as usize))
                                .px_2()
                                .py_1()
                                .rounded_sm()
                                .cursor_pointer()
                                .flex_1()
                                .flex()
                                .items_center()
                                .justify_center()
                                .text_size(px(11.0))
                                .when(active, |el| {
                                    el.bg(cx.theme().primary)
                                        .text_color(cx.theme().background)
                                        .font_weight(gpui::FontWeight::BOLD)
                                })
                                .when(!active, |el| {
                                    el.text_color(cx.theme().muted_foreground)
                                        .hover(|el| el.bg(cx.theme().background))
                                })
                                .child(label)
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.sidebar_tab = tab;
                                    this.app.option_group_tab = 0;
                                    cx.notify();
                                }))
                        }),
                    )
                    .into_any_element()
            } else {
                div()
                    .text_size(px(14.0))
                    .font_bold()
                    .text_color(cx.theme().primary)
                    .child(view.app.sidebar_tab.to_string())
                    .into_any_element()
            },
        )
        .child(div().h_px().w_full().bg(cx.theme().border))
        .child(match view.app.sidebar_tab {
            SidebarTab::CodeRender => {
                sidebars::code_render::render_code_render(view, cx).into_any_element()
            },
            SidebarTab::FavoriteColors => {
                sidebars::favorites::render_favorites(view, cx).into_any_element()
            },
            SidebarTab::ColorGrading => {
                sidebars::color_grading::render_color_grading(view, cx).into_any_element()
            },
            SidebarTab::PhotoshopEffects => {
                sidebars::photoshop_effects::render_photoshop_effects(view, cx).into_any_element()
            },
            SidebarTab::DesktopEngine => {
                sidebars::desktop_engine::render_desktop_engine(view, cx).into_any_element()
            },
            SidebarTab::ExportSync => {
                sidebars::export_sync::render_export_sync(view, cx).into_any_element()
            },
            SidebarTab::ToolsExt => {
                sidebars::tools_ext::render_tools_ext(view, cx).into_any_element()
            },
            SidebarTab::Settings => {
                sidebars::settings::render_settings(view, cx).into_any_element()
            },
        })
}
