//! Top header navigation component.

use crate::app::SidebarTab;
use crate::ui::WallmodView;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gpui_kit_material::color::themes::{Contrast, ThemeId, ThemeMode};
use gpui_kit_material::color::ColorRole;
use gpui_kit_material::components::{material_button, spinner, ButtonSize, ButtonVariant, LinearProgress};
use gpui_kit_material::theme as material_theme;
use gpui_kit_material::theme::color as mcolor;

#[inline]
fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

#[inline]
fn v_flex() -> Div {
    div().flex().flex_col()
}

/// Renders the primary application header bar with clean vector icons and no bracketed text.
pub fn render_header(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
    let sidebar_tab = view.app.ui.sidebar_tab;
    let is_dark = view.app.is_dark_mode;

    let is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let status_str = match &view.app.state {
        crate::app::AppState::Idle => "Ready".to_string(),
        crate::app::AppState::Loading(_, s) => s.clone(),
        crate::app::AppState::PreviewReady(_) => "Preview Updated".to_string(),
        crate::app::AppState::Notice(s) => s.clone(),
        crate::app::AppState::Error(e) => format!("Error: {}", e),
    };

    let primary = mcolor(ColorRole::PRIMARY);
    let on_surface = mcolor(ColorRole::ON_SURFACE);
    let on_surface_variant = mcolor(ColorRole::ON_SURFACE_VARIANT);
    let outline_variant = mcolor(ColorRole::OUTLINE_VARIANT);
    let surface = mcolor(ColorRole::SURFACE);
    let on_primary = mcolor(ColorRole::ON_PRIMARY);

    v_flex()
        .w_full()
        .child(
            h_flex()
                .w_full()
                .h_12()
                .px_4()
                .border_b_1()
                .border_color(outline_variant)
                .items_center()
                .justify_between()
                .on_mouse_down(MouseButton::Left, |_, window, _| {
                    window.start_window_move();
                })
                .child(
                    h_flex()
                        .gap_2()
                        .items_center()
                        .child(
                            gpui_kit::svg()
                                .path("wallmod_logo.svg")
                                .size_5()
                                .text_color(primary),
                        )
                        .child(
                            div()
                                .font_weight(FontWeight::BOLD)
                                .text_size(px(18.))
                                .text_color(on_surface)
                                .child("wallmod"),
                        )
                        .child(
                            div()
                                .text_size(px(12.))
                                .text_color(on_surface_variant)
                                .child(
                                    if !view.app.image_filename.is_empty() {
                                        if view.app.image_width > 0 && view.app.image_height > 0 {
                                            format!("{} • {}×{}", view.app.image_filename, view.app.image_width, view.app.image_height)
                                        } else {
                                            view.app.image_filename.clone()
                                        }
                                    } else {
                                        "No image loaded".to_string()
                                    }
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .gap_3()
                        .items_center()
                        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                        .child(
                            material_button("hdr_open_img", ButtonVariant::Tonal)
                                .disabled(is_loading)
                                .button_size(ButtonSize::Small)
                                .child(gpui_kit::svg().path("folder.svg").size_4().text_color(primary))
                                .child("Open Image")
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.open_image_dialog(cx);
                                })),
                        )
                        .child(
                            h_flex()
                                .gap_2()
                                .items_center()
                                .when(is_loading, |this| {
                                    this.child(spinner("hdr_spinner", "Loading", cx))
                                })
                                .child(
                                    div()
                                        .text_size(px(12.))
                                        .text_color(on_surface_variant)
                                        .child(status_str),
                                )
                                .when(is_loading, |this| {
                                    let p = if let crate::app::AppState::Loading(p, _) =
                                        &view.app.state
                                    {
                                        *p
                                    } else {
                                        0.0
                                    };
                                    this.child(
                                        div().w(px(100.0)).flex().items_center().child(
                                            LinearProgress::new("hdr_prog", "Progress")
                                                .value(Some(p))
                                                .wavy(),
                                        ),
                                    )
                                }),
                        )
                        .child(
                            material_button("btn_dark_toggle", ButtonVariant::Text)
                                .disabled(is_loading)
                                .button_size(ButtonSize::Small)
                                .on_click(cx.listener(|this, _, window, cx| {
                                    this.app.is_dark_mode = !this.app.is_dark_mode;
                                    let mode = if this.app.is_dark_mode {
                                        ThemeMode::Dark
                                    } else {
                                        ThemeMode::Light
                                    };
                                    let scheme =
                                        ThemeId::Baseline.scheme(mode, Contrast::Standard);
                                    material_theme::advance_component_theme(scheme, 1.0, window, cx);
                                    cx.notify();
                                }))
                                .child(if is_dark {
                                    gpui_kit::svg().path("sun.svg").size_5().text_color(primary)
                                } else {
                                    gpui_kit::svg().path("moon.svg").size_5().text_color(primary)
                                }),
                        )
                        .child(div().w(px(1.)).h_4().bg(outline_variant))
                        .child(window_control_btn("btn_win_min", "minus.svg", primary, surface, cx, |window, _| {
                            window.minimize_window();
                        }))
                        .child(window_control_btn_toggle(
                            "btn_win_max",
                            if view.app.ui.is_zoomed { "window-restore.svg" } else { "frame.svg" },
                            primary,
                            surface,
                            cx,
                            |this, _, window, cx| {
                                window.zoom_window();
                                this.app.ui.is_zoomed = !this.app.ui.is_zoomed;
                                cx.notify();
                            },
                        ))
                        .child(window_control_btn("btn_win_close", "close.svg", primary, surface, cx, |window, _| {
                            window.remove_window();
                        })),
                ),
        )
        .child(
            h_flex()
                .w_full()
                .h_10()
                .px_4()
                .border_b_1()
                .border_color(outline_variant)
                .items_center()
                .gap_1()
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(nav_tab(
                    "cat_cg",
                    "palette.svg",
                    "Color Grading",
                    sidebar_tab == SidebarTab::ColorGrading,
                    primary,
                    on_primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = SidebarTab::ColorGrading;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::state::WorkspaceView::Standard;
                        cx.notify();
                    },
                ))
                .child(nav_tab(
                    "cat_ps",
                    "settings.svg",
                    "Adjust & Effects",
                    sidebar_tab == SidebarTab::PhotoshopEffects,
                    primary,
                    on_primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = SidebarTab::PhotoshopEffects;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::state::WorkspaceView::Standard;
                        cx.notify();
                    },
                ))
                .child(nav_tab(
                    "cat_eng",
                    "panel-left.svg",
                    "Wallpaper Engine",
                    sidebar_tab == SidebarTab::DesktopEngine,
                    primary,
                    on_primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = SidebarTab::DesktopEngine;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::state::WorkspaceView::Standard;
                        cx.notify();
                    },
                ))
                .child(nav_tab(
                    "cat_favs",
                    "heart.svg",
                    "Favorite Colors",
                    sidebar_tab == SidebarTab::FavoriteColors,
                    primary,
                    on_primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = SidebarTab::FavoriteColors;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view =
                            crate::app::state::WorkspaceView::FavoriteColors;
                        cx.notify();
                    },
                ))
                .child(nav_tab(
                    "cat_code_render",
                    "square-terminal.svg",
                    "Code Render",
                    sidebar_tab == SidebarTab::CodeRender,
                    primary,
                    on_primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = SidebarTab::CodeRender;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::state::WorkspaceView::CodeRender;
                        cx.notify();
                    },
                ))
                .child(nav_tab(
                    "cat_theme_album",
                    "image.svg",
                    "Theme Album",
                    sidebar_tab == SidebarTab::ThemeAlbum,
                    primary,
                    on_primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = SidebarTab::ThemeAlbum;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::state::WorkspaceView::ThemeAlbum;
                        cx.notify();
                    },
                ))
                .child(nav_tab(
                    "cat_theme_engine",
                    "palette.svg",
                    "Material Theme",
                    sidebar_tab == SidebarTab::ThemeEngine,
                    primary,
                    on_primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = SidebarTab::ThemeEngine;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::state::WorkspaceView::ThemeEngine;
                        cx.notify();
                    },
                ))
                .child(div().flex_1())
                .child(more_tool_btn(
                    "btn_more_stats",
                    "Floating Stats",
                    primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.show_floating_stats = !this.app.ui.show_floating_stats;
                        cx.notify();
                    },
                ))
                .child(more_tool_btn(
                    "btn_more_export",
                    "Export & Sync",
                    primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = crate::app::SidebarTab::ExportSync;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::WorkspaceView::Standard;
                        cx.notify();
                    },
                ))
                .child(more_tool_btn(
                    "btn_more_ai",
                    "AI & Tools",
                    primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = crate::app::SidebarTab::ToolsExt;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::WorkspaceView::Standard;
                        cx.notify();
                    },
                ))
                .child(more_tool_btn(
                    "btn_more_settings",
                    "Settings",
                    primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.ui.sidebar_tab = crate::app::SidebarTab::Settings;
                        this.app.ui.option_group_tab = 0;
                        this.app.ui.workspace_view = crate::app::WorkspaceView::Standard;
                        cx.notify();
                    },
                )),
        )
}

fn nav_tab(
    id: impl Into<ElementId>,
    icon: &'static str,
    label: &'static str,
    selected: bool,
    primary: Rgba,
    on_primary: Rgba,
    cx: &mut Context<WallmodView>,
    on_click: impl Fn(&mut WallmodView, &ClickEvent, &mut Window, &mut Context<WallmodView>) + 'static,
) -> impl IntoElement {
    let variant = if selected {
        ButtonVariant::Filled
    } else {
        ButtonVariant::Text
    };
    let icon_color = if selected { on_primary } else { primary };
    material_button(id, variant)
        .button_size(ButtonSize::Small)
        .selected(selected)
        .on_click(cx.listener(on_click))
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(gpui_kit::svg().path(icon).size_4().text_color(icon_color))
                .child(label),
        )
}

fn more_tool_btn(
    id: impl Into<ElementId>,
    label: &'static str,
    primary: Rgba,
    cx: &mut Context<WallmodView>,
    on_click: impl Fn(&mut WallmodView, &ClickEvent, &mut Window, &mut Context<WallmodView>) + 'static,
) -> impl IntoElement {
    material_button(id, ButtonVariant::Text)
        .button_size(ButtonSize::Small)
        .on_click(cx.listener(on_click))
        .child(
            div()
                .text_size(px(12.))
                .text_color(primary)
                .child(label),
        )
}

fn window_control_btn(
    id: impl Into<ElementId>,
    icon: &'static str,
    primary: Rgba,
    hover_bg: Rgba,
    _cx: &mut Context<WallmodView>,
    on_click: impl Fn(&mut Window, &mut App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .p_1()
        .rounded_md()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_mouse_down(MouseButton::Left, move |_, window, cx| on_click(window, cx))
        .child(gpui_kit::svg().path(icon).size_5().text_color(primary))
}

fn window_control_btn_toggle(
    id: impl Into<ElementId>,
    icon: &'static str,
    primary: Rgba,
    hover_bg: Rgba,
    cx: &mut Context<WallmodView>,
    on_click: impl Fn(&mut WallmodView, &MouseDownEvent, &mut Window, &mut Context<WallmodView>) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .p_1()
        .rounded_md()
        .cursor_pointer()
        .hover(move |s| s.bg(hover_bg))
        .on_mouse_down(MouseButton::Left, cx.listener(on_click))
        .child(gpui_kit::svg().path(icon).size_5().text_color(primary))
}
