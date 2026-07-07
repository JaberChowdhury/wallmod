//! Top header navigation component.

use crate::ui::WallmodView;
use gpui::prelude::FluentBuilder;
use gpui::*;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{
    button::*, h_flex, spinner::Spinner, ActiveTheme, Disableable, Sizable, StyledExt,
};

/// Renders the primary application header bar with clean vector icons and no bracketed text.
pub fn render_header(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
    let active_view = view.app.workspace_view;
    let is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let is_dark = view.app.is_dark_mode;

    let status_str = match &view.app.state {
        crate::app::AppState::Idle => "Ready".to_string(),
        crate::app::AppState::Loading(_, s) => s.clone(),
        crate::app::AppState::PreviewReady(_) => "Preview Updated".to_string(),
        crate::app::AppState::Notice(s) => s.clone(),
        crate::app::AppState::Error(e) => format!("Error: {}", e),
    };

    h_flex()
        .w_full()
        .h(px(56.0))
        .px_4()
        .border_b_1()
        .border_color(cx.theme().border)
        .items_center()
        .justify_between()
        .bg(cx.theme().background)
        .on_mouse_down(MouseButton::Left, |_, window, _| {
            window.start_window_move();
        })
        .child(
            // Left: Logo
            h_flex()
                .gap_2()
                .items_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    div()
                        .size(px(24.0))
                        .rounded_md()
                        .bg(cx.theme().primary)
                        .flex()
                        .items_center()
                        .justify_center()
                        .child(
                            div()
                                .font_bold()
                                .text_color(cx.theme().background)
                                .child("◎"),
                        ),
                )
                .child(div().font_bold().text_lg().child("wallmod"))
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child("ricer"),
                ),
        )
        .child(
            // Center: Segmented Tab control
            h_flex()
                .gap_1()
                .bg(cx.theme().secondary)
                .rounded_lg()
                .p(px(3.0))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .children(
                    [
                        (crate::app::state::WorkspaceView::Standard, "Home"),
                        (crate::app::state::WorkspaceView::SplitDiff, "Split Diff"),
                        (crate::app::state::WorkspaceView::ExtractColor, "Extract"),
                        (crate::app::state::WorkspaceView::Albums, "Gallery"),
                        (crate::app::state::WorkspaceView::CodeRender, "Code Render"),
                        (crate::app::state::WorkspaceView::NodePipeline, "Pipeline"),
                        (crate::app::state::WorkspaceView::Gowall, "Terminal"),
                        (crate::app::state::WorkspaceView::Telemetry, "Stats"),
                    ]
                    .into_iter()
                    .enumerate()
                    .map(|(i, (wv, label))| {
                        let active = active_view == wv;
                        div()
                            .id(("hdr-tab", i))
                            .px_3()
                            .py_1()
                            .rounded_md()
                            .cursor_pointer()
                            .text_size(px(12.0))
                            .when(active, |el| {
                                el.bg(cx.theme().primary)
                                    .text_color(cx.theme().background)
                                    .font_weight(gpui::FontWeight::MEDIUM)
                            })
                            .when(!active, |el| {
                                el.text_color(cx.theme().muted_foreground)
                                    .hover(|el| el.bg(cx.theme().background))
                            })
                            .child(label)
                            .on_click(cx.listener(move |this, _, _, cx| {
                                this.app.workspace_view = wv;
                                if wv == crate::app::state::WorkspaceView::CodeRender {
                                    this.app.sidebar_tab =
                                        crate::app::state::SidebarTab::CodeRender;
                                } else if wv == crate::app::state::WorkspaceView::FavoriteColors {
                                    this.app.sidebar_tab =
                                        crate::app::state::SidebarTab::FavoriteColors;
                                } else if this.app.sidebar_tab
                                    == crate::app::state::SidebarTab::CodeRender
                                    || this.app.sidebar_tab
                                        == crate::app::state::SidebarTab::FavoriteColors
                                    || this.app.sidebar_tab
                                        == crate::app::state::SidebarTab::Settings
                                {
                                    this.app.sidebar_tab =
                                        crate::app::state::SidebarTab::ColorGrading;
                                }
                                cx.notify();
                            }))
                    }),
                ),
        )
        .child(
            // Right: Loading status, theme toggle, CSD, and dropdown
            h_flex()
                .gap_3()
                .items_center()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .when(is_loading, |this| {
                            this.child(Spinner::new().small().color(cx.theme().primary))
                        })
                        .child(
                            div()
                                .text_xs()
                                .text_color(cx.theme().muted_foreground)
                                .child(status_str),
                        )
                        .when(is_loading, |this| {
                            let p = if let crate::app::AppState::Loading(p, _) = &view.app.state {
                                *p
                            } else {
                                0.0
                            };
                            this.child(
                                div().w(px(80.0)).flex().items_center().child(
                                    gpui_component::progress::Progress::new("hdr_prog")
                                        .value(p * 100.0)
                                        .loading(true),
                                ),
                            )
                        }),
                )
                .child(
                    // More Tools Dropdown
                    div().relative().child(
                        Button::new("btn_more_dropdown")
                            .child(
                                gpui::svg()
                                    .path("menu.svg")
                                    .size_4()
                                    .text_color(cx.theme().primary),
                            )
                            .small()
                            .cursor_pointer()
                            .dropdown_menu({
                                let ve = cx.entity().clone();
                                move |mut menu, window, _| {
                                    let ve1 = ve.clone();
                                    menu =
                                        menu.item(PopupMenuItem::new("Floating Stats").on_click(
                                            window.listener_for(&ve1, |this, _, _, cx| {
                                                this.app.show_floating_stats =
                                                    !this.app.show_floating_stats;
                                                cx.notify();
                                            }),
                                        ));

                                    let ve2 = ve.clone();
                                    menu = menu.item(PopupMenuItem::new("Export & Sync").on_click(
                                        window.listener_for(&ve2, |this, _, _, cx| {
                                            this.app.sidebar_tab =
                                                crate::app::SidebarTab::ExportSync;
                                            this.app.workspace_view =
                                                crate::app::state::WorkspaceView::Standard;
                                            this.app.option_group_tab = 0;
                                            cx.notify();
                                        }),
                                    ));

                                    let ve3 = ve.clone();
                                    menu =
                                        menu.item(PopupMenuItem::new("Favorite Colors").on_click(
                                            window.listener_for(&ve3, |this, _, _, cx| {
                                                this.app.sidebar_tab =
                                                    crate::app::SidebarTab::FavoriteColors;
                                                this.app.workspace_view =
                                                crate::app::state::WorkspaceView::FavoriteColors;
                                                this.app.option_group_tab = 0;
                                                cx.notify();
                                            }),
                                        ));

                                    let ve4 = ve.clone();
                                    menu = menu.item(PopupMenuItem::new("Settings").on_click(
                                        window.listener_for(&ve4, |this, _, _, cx| {
                                            this.app.sidebar_tab = crate::app::SidebarTab::Settings;
                                            this.app.workspace_view =
                                                crate::app::state::WorkspaceView::Standard;
                                            this.app.option_group_tab = 0;
                                            cx.notify();
                                        }),
                                    ));

                                    menu
                                }
                            }),
                    ),
                )
                .child(
                    Button::new("btn_dark_toggle")
                        .disabled(is_loading)
                        .child(if is_dark {
                            gpui::svg()
                                .path("sun.svg")
                                .size_5()
                                .text_color(cx.theme().primary)
                        } else {
                            gpui::svg()
                                .path("moon.svg")
                                .size_5()
                                .text_color(cx.theme().primary)
                        })
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, window, cx| {
                            let mode = if this.app.is_dark_mode {
                                gpui_component::ThemeMode::Light
                            } else {
                                gpui_component::ThemeMode::Dark
                            };
                            this.app.is_dark_mode = mode.is_dark();
                            gpui_component::Theme::change(mode, Some(window), cx);
                            cx.notify();
                        })),
                )
                .child(div().w_px().h_4().bg(cx.theme().border))
                .child(
                    // Minimize
                    div()
                        .id("btn_win_min")
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(cx.theme().secondary))
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.minimize_window();
                        })
                        .child(
                            gpui::svg()
                                .path("minus.svg")
                                .size_5()
                                .text_color(cx.theme().primary),
                        ),
                )
                .child(
                    // Maximize/Restore
                    div()
                        .id("btn_win_max")
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(cx.theme().secondary))
                        .on_mouse_down(
                            MouseButton::Left,
                            cx.listener(|this, _, window, cx| {
                                if this.app.is_zoomed {
                                    window.zoom_window();
                                    this.app.is_zoomed = false;
                                } else {
                                    window.zoom_window();
                                    this.app.is_zoomed = true;
                                }
                                cx.notify();
                            }),
                        )
                        .child(
                            gpui::svg()
                                .path(if view.app.is_zoomed {
                                    "window-restore.svg"
                                } else {
                                    "frame.svg"
                                })
                                .size_5()
                                .text_color(cx.theme().primary),
                        ),
                )
                .child(
                    // Close
                    div()
                        .id("btn_win_close")
                        .p_1()
                        .rounded_md()
                        .cursor_pointer()
                        .hover(|s| s.bg(cx.theme().secondary))
                        .on_mouse_down(MouseButton::Left, |_, window, _| {
                            window.remove_window();
                        })
                        .child(
                            gpui::svg()
                                .path("close.svg")
                                .size_5()
                                .text_color(cx.theme().primary),
                        ),
                ),
        )
}
