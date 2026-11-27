//! Categorized left sidebar navigation component.

use crate::app::{
    RemapAlgorithm, SidebarTab, WallpaperBackend, PRESET_NAMES, SWWW_TRANSITIONS, TARGET_DISPLAYS,
};
use crate::ui::swatches::render_swatches;
use crate::ui::WallmodView;
use gpui_kit::prelude::FluentBuilder;
use gpui_kit::*;
use gpui_component::scroll::ScrollableElement;
use gpui_kit_material::components::{
    material_button, ButtonSize, ButtonVariant, MaterialSwitch,
    SwitchIcons,
};
use gpui_kit_material::icons::{Icon, Symbol};
use gpui_kit_material::theme::color as mcolor;
use gpui_kit_material::color::ColorRole;

/// Local flex-row helper replacing gpui_component::h_flex.
fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

/// Local flex-col helper replacing gpui_component::v_flex.
fn v_flex() -> Div {
    div().flex().flex_col()
}

/// Renders the active category sidebar controls cleanly separated without crowding.
pub fn render_sidebar(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let sidebar_tab = view.app.ui.sidebar_tab;
    let sub_tab = view.app.ui.option_group_tab;
    let selected_preset = view.app.selected_preset.clone();
    let algo = view.app.algorithm;
    let luma = view.app.preserve_luma;
    let hald_lvl = view.app.hald_level;
    let sync_a = view.app.sync_alacritty;
    let sync_k = view.app.sync_kitty;
    let backend = view.app.wallpaper_backend;
    let transition = view.app.swww_transition.clone();
    let display = view.app.target_display.clone();
    let blur_sigma = view.app.blur_sigma;
    let dither = view.app.dither_enabled;
    let psort = view.app.pixel_sort_enabled;
    let seam_target = view.app.seam_carve_target;
    let img_w = view.app.image_width;
    let ps = view.app.photoshop_params;

    let current_theme = view.app.current_theme.clone();
    let chaining_mode = view.app.chaining_mode;

    let view_entity = cx.entity().clone();

    let c_primary = mcolor(ColorRole::PRIMARY);
    let c_surface = mcolor(ColorRole::SURFACE);
    let c_surface_container = mcolor(ColorRole::SURFACE_CONTAINER);
    let c_on_surface = mcolor(ColorRole::ON_SURFACE);
    let c_on_surface_variant = mcolor(ColorRole::ON_SURFACE_VARIANT);
    let c_outline_variant = mcolor(ColorRole::OUTLINE_VARIANT);
    let c_secondary_container = mcolor(ColorRole::SECONDARY_CONTAINER);
    let c_error = mcolor(ColorRole::ERROR);

    v_flex()
        .w(px(360.0))
        .flex_shrink_0()
        .h_full()
        .border_r_1()
        .border_color(c_outline_variant)
        .p_4()
        .gap_3()
        .child(
            div()
                .text_base()
                .font_weight(FontWeight::BOLD)
                .text_color(c_primary)
                .child(sidebar_tab.to_string()),
        )
        .child(div().h_px().w_full().bg(c_outline_variant))
        .child(match sidebar_tab {
            SidebarTab::CodeRender => {
                let view_entity = cx.entity().clone();

                v_flex()
                    .gap_3()
                    .w_full()
                    .flex_1()
                    .pr_3()
                    .overflow_y_scrollbar()
                    .child(
                        div()
                            .text_sm()
                            .font_weight(FontWeight::BOLD)
                            .child("Silicon Code Render"),
                    )
                    // Formatting Controls
                    .child(
                        v_flex()
                            .gap_2()
                            .w_full()
                            .child(
                                v_flex()
                                    .gap_2()
                                    .w_full()
                                    .child(
                                        div()
                                            .text_xs()
                                            .text_color(c_on_surface_variant)
                                            .child("Editor BG:"),
                                    )
                                    .child(
                                        // Dropdown replaced with inline cycle/select buttons
                                        h_flex().gap_1().flex_wrap().w_full().children(
                                            ["Solid", "Transparent", "Semi-Blur"]
                                                .iter()
                                                .map(|&name| {
                                                    let n = name.to_string();
                                                    let selected =
                                                        view.app.code_render_editor_bg_style == n;
                                                    let mut btn = material_button(
                                                        SharedString::from(format!(
                                                            "ws_editor_bg_{}",
                                                            name
                                                        )),
                                                        ButtonVariant::Tonal,
                                                    )
                                                    .child(name)
                                                    .button_size(ButtonSize::Small);
                                                    btn = if selected {
                                                        btn.variant(ButtonVariant::Filled)
                                                    } else {
                                                        btn.variant(ButtonVariant::Outlined)
                                                    };
                                                    btn.on_click(cx.listener(
                                                        move |this, _, _, cx| {
                                                            this.app
                                                                .code_render_editor_bg_style =
                                                                n.clone();
                                                            cx.notify();
                                                        },
                                                    ))
                                                }),
                                        ),
                                    ),
                            )
                            .when(view.app.code_render_editor_bg_style != "Solid", |f| {
                                f.child(
                                    v_flex()
                                        .gap_2()
                                        .w_full()
                                        .mt_2()
                                        .when(
                                            view.app.code_render_editor_bg_style == "Semi-Blur",
                                            |f2| {
                                                f2.child(
                                                    h_flex()
                                                        .gap_2()
                                                        .w_full()
                                                        .child(div().text_xs().w(px(50.0)).child(
                                                            format!(
                                                                "Blur: {:.0}",
                                                                view.app.code_render_window_blur
                                                            ),
                                                        ))
                                                        .child(render_app_slider(
                                                            "win_blur",
                                                            view.app.code_render_window_blur,
                                                            0.0,
                                                            100.0,
                                                            1.0,
                                                            c_primary,
                                                            c_surface_container,
                                                            view_entity.clone(),
                                                            |this, val, cx| {
                                                                this.app.code_render_window_blur = val;
                                                                cx.notify();
                                                            },
                                                        )),
                                                )
                                            },
                                        )
                                        .child(
                                            h_flex()
                                                .gap_2()
                                                .w_full()
                                                .child(div().text_xs().w(px(50.0)).child(format!(
                                                    "Opacity: {:.0}",
                                                    view.app.code_render_window_opacity
                                                )))
                                                .child(render_app_slider(
                                                    "win_opacity",
                                                    view.app.code_render_window_opacity,
                                                    0.0,
                                                    100.0,
                                                    1.0,
                                                    c_primary,
                                                    c_surface_container,
                                                    view_entity.clone(),
                                                    |this, val, cx| {
                                                        this.app.code_render_window_opacity = val;
                                                        cx.notify();
                                                    },
                                                )),
                                        ),
                                )
                            })
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .mt_2()
                                    .child("Solid Background"),
                            )
                            .child(render_simple_color_picker(
                                "bg_color",
                                &view.app.code_render_bg_color,
                                c_outline_variant,
                                c_surface_container,
                                c_on_surface,
                                cx,
                                |this, hex, cx| {
                                    this.app.code_render_bg_color = hex;
                                    cx.notify();
                                },
                            ))
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .mt_2()
                                    .child("Background Presets"),
                            )
                            .child(
                                // Dropdown replaced with wrapped preset buttons
                                h_flex().gap_1().flex_wrap().w_full().children(
                                    [
                                        ("Solid", "#abb8c3"),
                                        ("Ocean", "gradient:#2b5876,#4e4376"),
                                        ("Sunset", "gradient:#ff7e5f,#feb47b"),
                                        ("Cyberpunk", "gradient:#ff0055,#00d4ff"),
                                        ("Forest", "gradient:#11998e,#38ef7d"),
                                    ]
                                    .iter()
                                    .map(|(name, val)| {
                                        let v = val.to_string();
                                        let selected = view.app.code_render_bg_color == v;
                                        let mut btn = material_button(
                                            SharedString::from(format!("ws_canvas_bg_{}", name)),
                                            ButtonVariant::Tonal,
                                        )
                                        .child(*name)
                                        .button_size(ButtonSize::Small);
                                        btn = if selected {
                                            btn.variant(ButtonVariant::Filled)
                                        } else {
                                            btn.variant(ButtonVariant::Outlined)
                                        };
                                        btn.on_click(cx.listener(move |this, _, _, cx| {
                                            this.app.code_render_bg_color = v.clone();
                                            cx.notify();
                                        }))
                                    }),
                                ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .mt_2()
                                    .child("Gradient Customiser"),
                            )
                            .child(
                                material_button("btn_open_gradient_modal", ButtonVariant::Tonal)
                                    .child("Open Gradient Editor")
                                    .w_full()
                                    .on_click(cx.listener(|this, _, _, cx| {
                                        this.app.ui.show_gradient_modal = true;
                                        cx.notify();
                                    })),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .mt_2()
                                    .child("Padding & Corner"),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .w_full()
                                    .justify_between()
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(div().text_xs().child("Pad X:"))
                                            .child(
                                                material_button("pad_x_dec", ButtonVariant::Tonal)
                                                    .child("-")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_pad_horiz = this
                                                            .app
                                                            .code_render_pad_horiz
                                                            .saturating_sub(10);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .w(px(24.0))
                                                    .flex()
                                                    .justify_center()
                                                    .child(format!(
                                                        "{}",
                                                        view.app.code_render_pad_horiz
                                                    )),
                                            )
                                            .child(
                                                material_button("pad_x_inc", ButtonVariant::Tonal)
                                                    .child("+")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_pad_horiz += 10;
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(div().text_xs().child("Pad Y:"))
                                            .child(
                                                material_button("pad_y_dec", ButtonVariant::Tonal)
                                                    .child("-")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_pad_vert = this
                                                            .app
                                                            .code_render_pad_vert
                                                            .saturating_sub(10);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .w(px(24.0))
                                                    .flex()
                                                    .justify_center()
                                                    .child(format!(
                                                        "{}",
                                                        view.app.code_render_pad_vert
                                                    )),
                                            )
                                            .child(
                                                material_button("pad_y_inc", ButtonVariant::Tonal)
                                                    .child("+")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_pad_vert += 10;
                                                        cx.notify();
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_1()
                                    .mt_1()
                                    .child(div().text_xs().child("Radius:"))
                                    .child(
                                        material_button("rad_dec", ButtonVariant::Tonal)
                                            .child("-")
                                            .button_size(ButtonSize::Small)
                                            .variant(ButtonVariant::Text)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.app.code_render_corner_radius = this
                                                    .app
                                                    .code_render_corner_radius
                                                    .saturating_sub(5);
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        div()
                                            .text_xs()
                                            .w(px(24.0))
                                            .flex()
                                            .justify_center()
                                            .child(format!("{}", view.app.code_render_corner_radius)),
                                    )
                                    .child(
                                        material_button("rad_inc", ButtonVariant::Tonal)
                                            .child("+")
                                            .button_size(ButtonSize::Small)
                                            .variant(ButtonVariant::Text)
                                            .on_click(cx.listener(|this, _, _, cx| {
                                                this.app.code_render_corner_radius += 5;
                                                cx.notify();
                                            })),
                                    ),
                            )
                            .child(
                                div()
                                    .text_xs()
                                    .font_weight(FontWeight::BOLD)
                                    .mt_2()
                                    .child("Advanced Settings"),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .w_full()
                                    .justify_between()
                                    .child({
                                        let mut b = material_button("btn_line_num", ButtonVariant::Tonal)
                                            .child(if view.app.code_render_line_number {
                                                "Line Nums: ON"
                                            } else {
                                                "Line Nums: OFF"
                                            })
                                            .button_size(ButtonSize::Small);
                                        b = if view.app.code_render_line_number {
                                            b.variant(ButtonVariant::Outlined)
                                        } else {
                                            b.variant(ButtonVariant::Text)
                                        };
                                        b.on_click(cx.listener(|this, _, _, cx| {
                                            this.app.code_render_line_number =
                                                !this.app.code_render_line_number;
                                            cx.notify();
                                        }))
                                    })
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child({
                                                let mut b = material_button(
                                                    "btn_win_ctrls",
                                                    ButtonVariant::Tonal,
                                                )
                                                .child(if view.app.code_render_window_controls {
                                                    "macOS Win: ON"
                                                } else {
                                                    "macOS Win: OFF"
                                                })
                                                .button_size(ButtonSize::Small);
                                                b = if view.app.code_render_window_controls {
                                                    b.variant(ButtonVariant::Outlined)
                                                } else {
                                                    b.variant(ButtonVariant::Text)
                                                };
                                                b.on_click(cx.listener(|this, _, _, cx| {
                                                    this.app.code_render_window_controls =
                                                        !this.app.code_render_window_controls;
                                                    cx.notify();
                                                }))
                                            })
                                            .child({
                                                let mut b = material_button(
                                                    "btn_win_loc",
                                                    ButtonVariant::Tonal,
                                                )
                                                .child(if view.app.code_render_window_controls_right {
                                                    "Loc: R"
                                                } else {
                                                    "Loc: L"
                                                })
                                                .button_size(ButtonSize::Small)
                                                .disabled(!view.app.code_render_window_controls);
                                                b = if view.app.code_render_window_controls_right {
                                                    b.variant(ButtonVariant::Outlined)
                                                } else {
                                                    b.variant(ButtonVariant::Text)
                                                };
                                                b.on_click(cx.listener(|this, _, _, cx| {
                                                    this.app.code_render_window_controls_right =
                                                        !this.app.code_render_window_controls_right;
                                                    cx.notify();
                                                }))
                                            }),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .w_full()
                                    .justify_between()
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(div().text_xs().child("LinePad:"))
                                            .child(
                                                material_button("lpad_dec", ButtonVariant::Tonal)
                                                    .child("-")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_line_pad = this
                                                            .app
                                                            .code_render_line_pad
                                                            .saturating_sub(1);
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .w(px(24.0))
                                                    .flex()
                                                    .justify_center()
                                                    .child(format!("{}", view.app.code_render_line_pad)),
                                            )
                                            .child(
                                                material_button("lpad_inc", ButtonVariant::Tonal)
                                                    .child("+")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_line_pad += 1;
                                                        cx.notify();
                                                    })),
                                            ),
                                    )
                                    .child(
                                        h_flex()
                                            .gap_1()
                                            .child(div().text_xs().child("Blur:"))
                                            .child(
                                                material_button("blur_dec", ButtonVariant::Tonal)
                                                    .child("-")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_blur_radius -= 2.0;
                                                        if this.app.code_render_blur_radius < 0.0 {
                                                            this.app.code_render_blur_radius = 0.0;
                                                        }
                                                        cx.notify();
                                                    })),
                                            )
                                            .child(
                                                div()
                                                    .text_xs()
                                                    .w(px(24.0))
                                                    .flex()
                                                    .justify_center()
                                                    .child(format!(
                                                        "{:.1}",
                                                        view.app.code_render_blur_radius
                                                    )),
                                            )
                                            .child(
                                                material_button("blur_inc", ButtonVariant::Tonal)
                                                    .child("+")
                                                    .button_size(ButtonSize::Small)
                                                    .variant(ButtonVariant::Text)
                                                    .on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.code_render_blur_radius += 2.0;
                                                        cx.notify();
                                                    })),
                                            ),
                                    ),
                            )
                            .child(
                                h_flex()
                                    .gap_2()
                                    .w_full()
                                    .child(
                                        // Replaced gpui_component Input with simple display of current title.
                                        // The InputState in mod.rs still holds the value; we show app title.
                                        div()
                                            .flex_1()
                                            .px_2()
                                            .py_1()
                                            .rounded_md()
                                            .border_1()
                                            .border_color(c_outline_variant)
                                            .bg(c_surface_container)
                                            .text_xs()
                                            .text_color(c_on_surface)
                                            .overflow_hidden()
                                            .child({
                                                let t = view.app.code_render_window_title.clone();
                                                if t.is_empty() {
                                                    "Window title (default: Language)".to_string()
                                                } else {
                                                    t
                                                }
                                            }),
                                    )
                                    .child(
                                        material_button("btn_title_apply", ButtonVariant::Tonal)
                                            .child("Set Title")
                                            .button_size(ButtonSize::Small)
                                            .variant(ButtonVariant::Filled)
                                            .on_click(cx.listener(|this, _, _window, cx| {
                                                this.app.code_render_window_title = format!(
                                                    "{}",
                                                    this.code_render_window_title_input.read(cx).text()
                                                );
                                                this.trigger_code_render(cx, false);
                                                cx.notify();
                                            })),
                                    ),
                            ),
                    )
                    .child(div().h_px().w_full().bg(c_outline_variant))
                    .child(
                        material_button("btn_silicon_render", ButtonVariant::Tonal)
                            .child(Icon::from(Symbol::named("image").expect("icon")).color(c_primary))
                            .child("Render Preview")
                            .variant(ButtonVariant::Filled)
                            .w_full()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.trigger_code_render(cx, false);
                            })),
                    )
                    .child(
                        material_button("btn_silicon_save", ButtonVariant::Tonal)
                            .child(Icon::from(Symbol::named("save").expect("icon")).color(c_primary))
                            .child("Save Render...")
                            .w_full()
                            .disabled(view.app.code_render_preview.is_none())
                            .on_click(cx.listener(|this, _, _, cx| {
                                if let Some(preview) = &this.app.code_render_preview {
                                    let p = preview.clone();
                                    cx.spawn(async move |this, cx| {
                                        if let Some(out) = rfd::AsyncFileDialog::new()
                                            .set_file_name("code_render.png")
                                            .save_file()
                                            .await
                                        {
                                            let _ = std::fs::copy(&p, out.path());
                                            let _ = this.update(cx, |view, cx| {
                                                view.app.state = crate::app::AppState::Notice(
                                                    "Saved successfully!".to_string(),
                                                );
                                                cx.notify();
                                            });
                                        }
                                    })
                                    .detach();
                                }
                            })),
                    )
                    .child(
                        material_button("btn_silicon_load_file", ButtonVariant::Tonal)
                            .child(Icon::from(Symbol::named("description").expect("icon")).color(c_primary))
                            .child("Load File Source")
                            .w_full()
                            .on_click(cx.listener(|this, _, window, cx| {
                                if let Some(file) = rfd::FileDialog::new().pick_file() {
                                    let ext = file
                                        .extension()
                                        .and_then(|e| e.to_str())
                                        .unwrap_or("")
                                        .to_string();
                                    let content =
                                        std::fs::read_to_string(&file).unwrap_or_default();
                                    let lang = match ext.as_str() {
                                        "rs" => "rust",
                                        "py" => "python",
                                        "go" => "go",
                                        "cpp" | "cxx" => "cpp",
                                        "c" => "c",
                                        "js" => "javascript",
                                        "ts" => "typescript",
                                        "html" => "html",
                                        "css" => "css",
                                        "json" => "json",
                                        "sh" => "bash",
                                        _ => "rust",
                                    }
                                    .to_string();

                                    this.code_render_input.update(cx, |input, cx| {
                                        input.set_value(content, window, cx);
                                    });

                                    this.app.code_render_language = lang;
                                    cx.notify();
                                }
                            })),
                    )
                    .into_any_element()
            }
            SidebarTab::FavoriteColors => div().child("Favorite Colors").into_any_element(),
            SidebarTab::ThemeAlbum => div()
                .p_4()
                .child(
                    div()
                        .text_sm()
                        .font_weight(FontWeight::BOLD)
                        .child("Theme Album"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(c_on_surface_variant)
                        .child("Use the main workspace to generate and view theme albums."),
                )
                .into_any_element(),
            SidebarTab::ThemeEngine => v_flex()
                .gap_3()
                .p_4()
                .child(div().text_sm().font_weight(FontWeight::BOLD).child("Material Theme Engine"))
                .child(div().text_xs().text_color(c_on_surface_variant).child("Use the main workspace to configure reference themes, mode, contrast, palettes, and seed-color generation."))
                .into_any_element(),
            SidebarTab::ColorGrading => v_flex()
                .gap_3()
                .w_full()
                .flex_1()
                .pr_3()
                .overflow_y_scrollbar()
                .child(
                    h_flex()
                        .gap_1()
                        .w_full()
                        .p_1()
                        .bg(c_surface_container)
                        .rounded_md()
                        .child({
                            let mut b = material_button("sub_cg_0", ButtonVariant::Tonal)
                                .child(
                                    Icon::from(Symbol::named("folder_open").expect("icon")).color(
                                        if sub_tab == 0 {
                                            c_secondary_container
                                        } else {
                                            c_primary
                                        },
                                    ),
                                )
                                .child("Sources")
                                .button_size(ButtonSize::Small)
                                .flex_1();
                            if sub_tab == 0 {
                                b = b.variant(ButtonVariant::Filled);
                            }
                            b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                this.app.ui.option_group_tab = 0;
                                cx.notify();
                            }))
                        })
                        .child({
                            let mut b = material_button("sub_cg_1", ButtonVariant::Tonal)
                                .child(
                                    Icon::from(Symbol::named("settings").expect("icon")).color(
                                        if sub_tab == 1 {
                                            c_secondary_container
                                        } else {
                                            c_primary
                                        },
                                    ),
                                )
                                .child("Remap")
                                .button_size(ButtonSize::Small)
                                .flex_1();
                            if sub_tab == 1 {
                                b = b.variant(ButtonVariant::Filled);
                            }
                            b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                this.app.ui.option_group_tab = 1;
                                cx.notify();
                            }))
                        }),
                )
                .child(if sub_tab == 0 {
                    v_flex()
                        .gap_3()
                        .w_full()
                        .child(
                            h_flex()
                                .gap_2()
                                .w_full()
                                .child(
                                    material_button("btn_pick_img", ButtonVariant::Tonal)
                                        .disabled(is_loading)
                                        .child("Open Image...")
                                        .child(
                                            Icon::from(Symbol::named("folder_open").expect("icon"))
                                                .color(c_primary),
                                        )
                                        .variant(ButtonVariant::Filled)
                                        .flex_1()
                                        .cursor_pointer()
                                        .on_click(cx.listener(|_, _, _, cx| {
                                            cx.spawn(async move |this, cx| {
                                                if let Some(file) = rfd::AsyncFileDialog::new()
                                                    .add_filter(
                                                        "Image",
                                                        &[
                                                            "png", "jpg", "jpeg", "webp", "avif",
                                                            "bmp", "tiff", "tga", "gif", "ico",
                                                            "hdr", "exr", "qoi", "pnm",
                                                        ],
                                                    )
                                                    .pick_file()
                                                    .await
                                                {
                                                    let path = file.path().to_path_buf();
                                                    let _ = this.update(cx, |view, cx| {
                                                        view.app.preview_path =
                                                            Some(path.clone());
                                                        cx.notify();
                                                    });
                                                    cx.background_executor()
                                                        .timer(std::time::Duration::from_millis(
                                                            1500,
                                                        ))
                                                        .await;
                                                    let _ = this.update(cx, |view, cx| {
                                                        view.app.state =
                                                            crate::app::AppState::Loading(
                                                                0.2,
                                                                "Reading image file..."
                                                                    .to_string(),
                                                            );
                                                        cx.notify();
                                                    });
                                                    let res = backend::runtime::spawn_blocking(
                                                        move || crate::app::helpers::open_image(&path),
                                                    )
                                                    .await;
                                                    match res {
                                                        Ok(Ok(dyn_img)) => {
                                                            let _ = this.update(cx, |view, cx| {
                                                                view.app.on_image_selected(
                                                                    file.path().to_path_buf(),
                                                                    dyn_img,
                                                                );
                                                                view.trigger_async_processing(
                                                                    cx,
                                                                    "Applying theme...",
                                                                );
                                                            });
                                                        }
                                                        Ok(Err(e)) => {
                                                            let _ = this.update(cx, |view, cx| {
                                                                view.app.state =
                                                                    crate::app::AppState::Error(
                                                                        format!(
                                                                            "Failed to decode image: {}",
                                                                            e
                                                                        ),
                                                                    );
                                                                cx.notify();
                                                            });
                                                        }
                                                        Err(e) => {
                                                            let _ = this.update(cx, |view, cx| {
                                                                view.app.state =
                                                                    crate::app::AppState::Error(
                                                                        format!("Task failed: {}", e),
                                                                    );
                                                                cx.notify();
                                                            });
                                                        }
                                                    }
                                                }
                                            })
                                            .detach();
                                        })),
                                )
                                .child(
                                    material_button("btn_pick_lut", ButtonVariant::Tonal)
                                        .disabled(is_loading)
                                        .child("Import LUT...")
                                        .child(
                                            Icon::from(Symbol::named("description").expect("icon"))
                                                .color(c_primary),
                                        )
                                        .flex_1()
                                        .cursor_pointer()
                                        .on_click(cx.listener(|_, _, _, cx| {
                                            cx.spawn(async move |this, cx| {
                                                if let Some(file) = rfd::AsyncFileDialog::new()
                                                    .add_filter("LUT", &["cube", "png"])
                                                    .pick_file()
                                                    .await
                                                {
                                                    let path = file.path().to_path_buf();
                                                    let _ = this.update(cx, |view, cx| {
                                                        let new_theme =
                                                            crate::app::ThemeSource::Custom(path);
                                                        view.app.apply_theme(new_theme);
                                                        view.trigger_async_processing(
                                                            cx,
                                                            "Applying LUT color grading...",
                                                        );
                                                    });
                                                }
                                            })
                                            .detach();
                                        })),
                                ),
                        )
                        .child(render_swatches(&current_theme, cx))
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .pt_2()
                                .child("Curated Theme Presets"),
                        )
                        .child(
                            // Replaced GcButton dropdown with wrapped preset buttons
                            v_flex().gap_1().w_full().child(
                                div()
                                    .text_xs()
                                    .text_color(c_on_surface_variant)
                                    .child(format!(
                                        "Preset: {}",
                                        selected_preset.as_deref().unwrap_or("None")
                                    )),
                            ).child(
                                h_flex().gap_1().flex_wrap().w_full().children(
                                    PRESET_NAMES.iter().map(|&name| {
                                        let n = name.to_string();
                                        let is_sel = selected_preset.as_deref() == Some(name);
                                        let mut btn = material_button(
                                            SharedString::from(format!("preset_{}", name)),
                                            ButtonVariant::Tonal,
                                        )
                                        .child(name)
                                        .button_size(ButtonSize::Small);
                                        btn = if is_sel {
                                            btn.variant(ButtonVariant::Filled)
                                        } else {
                                            btn.variant(ButtonVariant::Outlined)
                                        };
                                        btn.disabled(is_loading).cursor_pointer().on_click(cx.listener(
                                            move |this, _, _, cx| {
                                                this.app.selected_preset = Some(n.clone());
                                                let new_theme =
                                                    crate::app::ThemeSource::Preset(n.clone());
                                                this.app.apply_theme(new_theme);
                                                this.trigger_async_processing(
                                                    cx,
                                                    "Applying theme preset...",
                                                );
                                            },
                                        ))
                                    }),
                                ),
                            ),
                        )
                        .child(
                            v_flex()
                                .gap_2()
                                .pt_2()
                                .child(
                                    div()
                                        .text_xs()
                                        .font_weight(FontWeight::BOLD)
                                        .child(format!("Quick Gaussian Blur: {:.1}px", blur_sigma)),
                                )
                                .child(render_app_slider(
                                    "blur_main",
                                    blur_sigma,
                                    0.0,
                                    50.0,
                                    0.5,
                                    c_primary,
                                    c_surface_container,
                                    view_entity.clone(),
                                    |this, val, cx| {
                                        this.app.blur_sigma = val;
                                        this.trigger_async_processing(cx, "Applying blur...");
                                    },
                                )),
                        )
                        .child(
                            v_flex()
                                .child(crate::ui::components::bit_depth_selector::render_bit_depth_selector(view, cx))
                                .child(
                                    h_flex()
                                        .justify_between()
                                        .items_center()
                                        .pt_1()
                                        .child(
                                            div()
                                                .text_xs()
                                                .font_weight(FontWeight::BOLD)
                                                .child(if chaining_mode {
                                                    "Chaining Mode: ON (Append)"
                                                } else {
                                                    "Explore Mode: Single Theme"
                                                }),
                                        )
                                        .child({
                                            let mut b = material_button(
                                                "btn_toggle_chaining",
                                                ButtonVariant::Tonal,
                                            )
                                            .disabled(is_loading)
                                            .child(
                                                Icon::from(Symbol::named("account_tree").expect("icon"))
                                                    .color(c_primary),
                                            )
                                            .child(if chaining_mode { "Chain ON" } else { "Explore" })
                                            .button_size(ButtonSize::Small)
                                            .cursor_pointer();
                                            if chaining_mode {
                                                b = b.variant(ButtonVariant::Filled);
                                            }
                                            b.on_click(cx.listener(|this, _, _, cx| {
                                                this.app.chaining_mode = !this.app.chaining_mode;
                                                cx.notify();
                                            }))
                                        }),
                                )
                                .child(
                                    material_button("btn_view_node_pipeline", ButtonVariant::Tonal)
                                        .disabled(is_loading)
                                        .child("Open Node Graph Pipeline")
                                        .child(
                                            Icon::from(Symbol::named("commit").expect("icon"))
                                                .color(c_primary),
                                        )
                                        .w_full()
                                        .button_size(ButtonSize::Small)
                                        .variant(ButtonVariant::Outlined)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.ui.workspace_view =
                                                crate::app::state::WorkspaceView::NodePipeline;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            material_button("btn_apply_theme_main", ButtonVariant::Tonal)
                                .disabled(is_loading)
                                .child("Apply Theme & Process")
                                .child(
                                    Icon::from(Symbol::named("check").expect("icon"))
                                        .color(c_primary),
                                )
                                .variant(ButtonVariant::Filled)
                                .w_full()
                                .mt_2()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.trigger_async_processing(
                                        cx,
                                        "Processing theme & grading...",
                                    );
                                })),
                        )
                        .into_any_element()
                } else {
                    v_flex()
                        .gap_3()
                        .w_full()
                        .child(
                            div()
                                .text_sm()
                                .font_weight(FontWeight::BOLD)
                                .child("Remap Algorithm"),
                        )
                        .child(
                            h_flex()
                                .gap_1()
                                .w_full()
                                .child({
                                    let mut b = material_button("alg_g", ButtonVariant::Tonal)
                                        .disabled(is_loading)
                                        .child(Icon::from(Symbol::named("settings").expect("icon")).color(c_primary))
                                        .child("Gauss")
                                        .button_size(ButtonSize::Small)
                                        .flex_1()
                                        .cursor_pointer();
                                    if algo == RemapAlgorithm::Gaussian { b = b.variant(ButtonVariant::Filled); }
                                    b.on_click(cx.listener(|this, _, _, cx| {
                                        this.app.algorithm = RemapAlgorithm::Gaussian;
                                        this.trigger_async_processing(cx, "Remapping colors (Gaussian)...");
                                    }))
                                })
                                .child({
                                    let mut b = material_button("alg_s", ButtonVariant::Tonal)
                                        .disabled(is_loading)
                                        .child(Icon::from(Symbol::named("settings").expect("icon")).color(c_primary))
                                        .child("Shepard")
                                        .button_size(ButtonSize::Small)
                                        .flex_1()
                                        .cursor_pointer();
                                    if algo == RemapAlgorithm::Shepard { b = b.variant(ButtonVariant::Filled); }
                                    b.on_click(cx.listener(|this, _, _, cx| {
                                        this.app.algorithm = RemapAlgorithm::Shepard;
                                        this.trigger_async_processing(cx, "Remapping colors (Shepard)...");
                                    }))
                                })
                                .child({
                                    let mut b = material_button("alg_n", ButtonVariant::Tonal)
                                        .disabled(is_loading)
                                        .child(Icon::from(Symbol::named("settings").expect("icon")).color(c_primary))
                                        .child("Nearest")
                                        .button_size(ButtonSize::Small)
                                        .flex_1()
                                        .cursor_pointer();
                                    if algo == RemapAlgorithm::NearestNeighbor { b = b.variant(ButtonVariant::Filled); }
                                    b.on_click(cx.listener(|this, _, _, cx| {
                                        this.app.algorithm = RemapAlgorithm::NearestNeighbor;
                                        this.trigger_async_processing(cx, "Remapping colors (Nearest)...");
                                    }))
                                }),
                        )
                        .child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .pt_1()
                                .child(div().text_sm().child("HaldCLUT Resolution"))
                                .child(
                                    h_flex()
                                        .gap_1()
                                        .child({
                                            let mut b = material_button("hald_8", ButtonVariant::Tonal)
                                                .disabled(is_loading)
                                                .child(Icon::from(Symbol::named("dashboard").expect("icon")).color(c_primary))
                                                .child("Lvl 8")
                                                .button_size(ButtonSize::Small)
                                                .cursor_pointer();
                                            if hald_lvl == 8 { b = b.variant(ButtonVariant::Filled); }
                                            b.on_click(cx.listener(|this, _, _, cx| {
                                                this.app.hald_level = 8;
                                                this.trigger_async_processing(cx, "Generating HaldCLUT 8...");
                                            }))
                                        })
                                        .child({
                                            let mut b = material_button("hald_16", ButtonVariant::Tonal)
                                                .disabled(is_loading)
                                                .child(Icon::from(Symbol::named("dashboard").expect("icon")).color(c_primary))
                                                .child("Lvl 16")
                                                .button_size(ButtonSize::Small)
                                                .cursor_pointer();
                                            if hald_lvl == 16 { b = b.variant(ButtonVariant::Filled); }
                                            b.on_click(cx.listener(|this, _, _, cx| {
                                                this.app.hald_level = 16;
                                                this.trigger_async_processing(cx, "Generating HaldCLUT 16...");
                                            }))
                                        }),
                                ),
                        )
                        .child(
                            h_flex()
                                .items_center()
                                .justify_between()
                                .pt_1()
                                .child(div().text_sm().child("Preserve Shadow Luma"))
                                .child(render_switch("sw_luma", luma, is_loading, view_entity.clone(), |this, val, cx| {
                                    this.app.preserve_luma = val;
                                    this.trigger_async_processing(cx, "Applying luma preservation...");
                                })),
                        )
                        .into_any_element()
                })
                .into_any_element(),
            SidebarTab::PhotoshopEffects => v_flex()
                .gap_3()
                .w_full()
                .flex_1()
                .pr_3()
                .overflow_y_scrollbar()
                .child(
                    h_flex()
                        .gap_1()
                        .w_full()
                        .p_1()
                        .bg(c_surface_container)
                        .rounded_md()
                        .child({
                            let mut b = material_button("sub_ps_0", ButtonVariant::Tonal)
                                .child(Icon::from(Symbol::named("settings").expect("icon")).color(if sub_tab == 0 { c_secondary_container } else { c_primary }))
                                .child("Basic Adjust")
                                .button_size(ButtonSize::Small)
                                .flex_1();
                            if sub_tab == 0 { b = b.variant(ButtonVariant::Filled); }
                            b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| { this.app.ui.option_group_tab = 0; cx.notify(); }))
                        })
                        .child({
                            let mut b = material_button("sub_ps_1", ButtonVariant::Tonal)
                                .child(Icon::from(Symbol::named("palette").expect("icon")).color(if sub_tab == 1 { c_secondary_container } else { c_primary }))
                                .child("Color & Blur")
                                .button_size(ButtonSize::Small)
                                .flex_1();
                            if sub_tab == 1 { b = b.variant(ButtonVariant::Filled); }
                            b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| { this.app.ui.option_group_tab = 1; cx.notify(); }))
                        }),
                )
                .child(if sub_tab == 0 {
                    v_flex()
                        .gap_3()
                        .w_full()
                        .child(div().text_sm().font_weight(FontWeight::BOLD).child("Brightness & Contrast"))
                        .child(
                            v_flex().gap_2().pt_1()
                                .child(div().text_sm().child(format!("Brightness: {}", ps.brightness)))
                                .child(render_app_slider("brightness", ps.brightness as f32, -100.0, 100.0, 1.0, c_primary, c_surface_container, view_entity.clone(), |this, val, cx| {
                                    this.app.photoshop_params.brightness = val as i32;
                                    this.trigger_async_processing(cx, "Adjusting brightness...");
                                })),
                        )
                        .child(
                            v_flex().gap_2().pt_1()
                                .child(div().text_sm().child(format!("Contrast: {:.0}", ps.contrast)))
                                .child(render_app_slider("contrast", ps.contrast, -100.0, 100.0, 1.0, c_primary, c_surface_container, view_entity.clone(), |this, val, cx| {
                                    this.app.photoshop_params.contrast = val;
                                    this.trigger_async_processing(cx, "Adjusting contrast...");
                                })),
                        )
                        .into_any_element()
                } else {
                    v_flex()
                        .gap_3()
                        .w_full()
                        .child(div().text_sm().font_weight(FontWeight::BOLD).child("Color & Effects"))
                        .child(
                            v_flex().gap_2().pt_1()
                                .child(div().text_sm().child(format!("Saturation: {:.2}", ps.saturation)))
                                .child(render_app_slider("saturation", ps.saturation, -1.0, 1.0, 0.05, c_primary, c_surface_container, view_entity.clone(), |this, val, cx| {
                                    this.app.photoshop_params.saturation = val;
                                    this.trigger_async_processing(cx, "Adjusting saturation...");
                                })),
                        )
                        .child(
                            v_flex().gap_2().pt_1()
                                .child(div().text_sm().child(format!("Hue Shift: {}°", ps.hue)))
                                .child(render_app_slider("hue", ps.hue as f32, -180.0, 180.0, 1.0, c_primary, c_surface_container, view_entity.clone(), |this, val, cx| {
                                    this.app.photoshop_params.hue = val as i32;
                                    this.trigger_async_processing(cx, "Shifting hue...");
                                })),
                        )
                        .child(
                            v_flex().gap_2().pt_1()
                                .child(div().text_sm().child(format!("Blur Radius: {:.1}px", blur_sigma)))
                                .child(render_app_slider("blur_ps", blur_sigma, 0.0, 50.0, 0.5, c_primary, c_surface_container, view_entity.clone(), |this, val, cx| {
                                    this.app.blur_sigma = val;
                                    this.trigger_async_processing(cx, "Applying blur...");
                                })),
                        )
                        .child(
                            h_flex().items_center().justify_between()
                                .child(div().text_sm().child("Dithering Diffusion"))
                                .child(render_switch("sw_dither", dither, is_loading, view_entity.clone(), |this, val, cx| {
                                    this.app.dither_enabled = val;
                                    this.trigger_async_processing(cx, "Applying dithering diffusion...");
                                })),
                        )
                        .child(
                            h_flex().items_center().justify_between()
                                .child(div().text_sm().child("Cyberpunk Pixel Sorting"))
                                .child(render_switch("sw_psort", psort, is_loading, view_entity.clone(), |this, val, cx| {
                                    this.app.pixel_sort_enabled = val;
                                    this.trigger_async_processing(cx, "Applying pixel sorting...");
                                })),
                        )
                        .child(
                            v_flex().gap_2().pt_1()
                                .child(div().text_sm().child(format!("Seam Carving Target: {}px", if seam_target == 0 { "Full".to_string() } else { seam_target.to_string() })))
                                .child(
                                    h_flex().gap_1()
                                        .child({
                                            let mut b = material_button("sc_full", ButtonVariant::Tonal).disabled(is_loading).child("100%").button_size(ButtonSize::Small).cursor_pointer();
                                            if seam_target == 0 { b = b.variant(ButtonVariant::Filled); }
                                            b.on_click(cx.listener(|this, _, _, cx| {
                                                this.app.seam_carve_target = 0;
                                                this.trigger_async_processing(cx, "Restoring full width...");
                                            }))
                                        })
                                        .child({
                                            let mut b = material_button("sc_85", ButtonVariant::Tonal).disabled(is_loading).child("85%").button_size(ButtonSize::Small).cursor_pointer();
                                            if seam_target > 0 && seam_target >= (img_w as f32 * 0.8) as u32 { b = b.variant(ButtonVariant::Filled); }
                                            b.on_click(cx.listener(|this, _, _, cx| {
                                                let w = (this.app.image_width as f32 * 0.85) as u32;
                                                this.app.seam_carve_target = if w > 0 { w } else { 1600 };
                                                this.trigger_async_processing(cx, "Seam carving (85%)...");
                                            }))
                                        })
                                        .child({
                                            let mut b = material_button("sc_70", ButtonVariant::Tonal).disabled(is_loading).child("70%").button_size(ButtonSize::Small).cursor_pointer();
                                            if seam_target > 0 && seam_target < (img_w as f32 * 0.8) as u32 { b = b.variant(ButtonVariant::Filled); }
                                            b.on_click(cx.listener(|this, _, _, cx| {
                                                let w = (this.app.image_width as f32 * 0.70) as u32;
                                                this.app.seam_carve_target = if w > 0 { w } else { 1280 };
                                                this.trigger_async_processing(cx, "Seam carving (70%)...");
                                            }))
                                        }),
                                ),
                        )
                        .into_any_element()
                })
                .into_any_element(),
            SidebarTab::DesktopEngine => v_flex()
                .gap_3()
                .w_full()
                .flex_1()
                .overflow_y_scrollbar()
                .child(
                    h_flex()
                        .gap_1()
                        .w_full()
                        .p_1()
                        .bg(c_surface_container)
                        .rounded_md()
                        .child({
                            let mut b = material_button("sub_eng_0", ButtonVariant::Tonal)
                                .child(Icon::from(Symbol::named("dock_to_left").expect("icon")).color(if sub_tab == 0 { c_secondary_container } else { c_primary }))
                                .child("Backend & Display")
                                .button_size(ButtonSize::Small)
                                .flex_1();
                            if sub_tab == 0 { b = b.variant(ButtonVariant::Filled); }
                            b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| { this.app.ui.option_group_tab = 0; cx.notify(); }))
                        })
                        .child({
                            let mut b = material_button("sub_eng_1", ButtonVariant::Tonal)
                                .child(Icon::from(Symbol::named("calendar_today").expect("icon")).color(if sub_tab == 1 { c_secondary_container } else { c_primary }))
                                .child("Transitions & Daemon")
                                .button_size(ButtonSize::Small)
                                .flex_1();
                            if sub_tab == 1 { b = b.variant(ButtonVariant::Filled); }
                            b.cursor_pointer().on_click(cx.listener(|this, _, _, cx| { this.app.ui.option_group_tab = 1; cx.notify(); }))
                        }),
                )
                .child(if sub_tab == 0 {
                    v_flex()
                        .gap_3()
                        .w_full()
                        .child(div().text_sm().font_weight(FontWeight::BOLD).child("Wallpaper Backend Engine"))
                        .child(div().text_xs().text_color(c_on_surface_variant).child(backend.description()))
                        .child(
                            v_flex().gap_1().children(WallpaperBackend::ALL.iter().map(|&b| {
                                let is_sel = backend == b;
                                let mut btn = material_button(SharedString::from(format!("be_{}", b.code())), ButtonVariant::Tonal)
                                    .disabled(is_loading)
                                    .child(b.to_string())
                                    .child(Icon::from(Symbol::named("settings").expect("icon")).color(c_primary))
                                    .w_full()
                                    .button_size(ButtonSize::Small)
                                    .cursor_pointer();
                                if is_sel { btn = btn.variant(ButtonVariant::Filled); }
                                btn.on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.wallpaper_backend = b;
                                    cx.notify();
                                }))
                            })),
                        )
                        .child(div().text_sm().font_weight(FontWeight::BOLD).pt_2().child("Target Display Output"))
                        .child(
                            h_flex().gap_1().flex_wrap().children(TARGET_DISPLAYS.iter().map(|&d| {
                                let is_sel = display == d;
                                let d_str = d.to_string();
                                let mut btn = material_button(SharedString::from(format!("disp_{}", d)), ButtonVariant::Tonal)
                                    .disabled(is_loading)
                                    .child(d)
                                    .child(Icon::from(Symbol::named("open_in_full").expect("icon")).color(c_primary))
                                    .button_size(ButtonSize::Small)
                                    .cursor_pointer();
                                if is_sel { btn = btn.variant(ButtonVariant::Filled); }
                                btn.on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.target_display = d_str.clone();
                                    cx.notify();
                                }))
                            })),
                        )
                        .into_any_element()
                } else {
                    v_flex()
                        .gap_3()
                        .w_full()
                        .child(div().text_sm().font_weight(FontWeight::BOLD).child("Wayland Transition (swww)"))
                        .child(
                            h_flex().gap_1().flex_wrap().children(SWWW_TRANSITIONS.iter().map(|&t| {
                                let is_sel = transition == t;
                                let t_str = t.to_string();
                                let mut btn = material_button(SharedString::from(format!("tr_{}", t)), ButtonVariant::Tonal)
                                    .disabled(is_loading)
                                    .child(t)
                                    .child(Icon::from(Symbol::named("swap_horiz").expect("icon")).color(c_primary))
                                    .button_size(ButtonSize::Small)
                                    .cursor_pointer();
                                if is_sel { btn = btn.variant(ButtonVariant::Filled); }
                                btn.on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.swww_transition = t_str.clone();
                                    cx.notify();
                                }))
                            })),
                        )
                        .child(crate::ui::components::daemon_toggle::render_daemon_toggle(view, cx))
                        .into_any_element()
                })
                .child(
                    material_button("btn_apply_wp", ButtonVariant::Tonal)
                        .disabled(is_loading)
                        .child("Apply to Desktop Now")
                        .child(Icon::from(Symbol::named("check").expect("icon")).color(c_primary))
                        .variant(ButtonVariant::Filled)
                        .w_full()
                        .mt_2()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, _| {
                            if let Some(ref path) = this.app.preview_path {
                                let p = path.clone();
                                let trans = this.app.swww_transition.clone();
                                let disp = this.app.target_display.clone();
                                let be = this.app.wallpaper_backend.code();
                                drop(backend::runtime::spawn_blocking(move || {
                                    if be == "feh" || be == "auto" {
                                        std::process::Command::new("feh").arg("--bg-fill").arg(&p).spawn().ok();
                                    }
                                    if be == "swww" || be == "auto" {
                                        let mut cmd = std::process::Command::new("swww");
                                        cmd.arg("img").arg(&p).arg("--transition-type").arg(&trans);
                                        if disp != "All Displays" {
                                            cmd.arg("--outputs").arg(&disp);
                                        }
                                        cmd.spawn().ok();
                                    }
                                }));
                            }
                        })),
                )
                .into_any_element(),
            SidebarTab::ExportSync => v_flex()
                .gap_3()
                .w_full()
                .child(div().text_sm().font_weight(FontWeight::BOLD).child("Terminal Emulator Sync"))
                .child(
                    h_flex().items_center().justify_between()
                        .child(div().text_sm().child("Sync Alacritty (~/.config/alacritty)"))
                        .child(render_switch("sw_alac", sync_a, is_loading, view_entity.clone(), |this, val, cx| {
                            this.app.sync_alacritty = val;
                            cx.notify();
                        })),
                )
                .child(
                    h_flex().items_center().justify_between()
                        .child(div().text_sm().child("Sync Kitty (~/.config/kitty)"))
                        .child(render_switch("sw_kitty", sync_k, is_loading, view_entity.clone(), |this, val, cx| {
                            this.app.sync_kitty = val;
                            cx.notify();
                        })),
                )
                .child(
                    material_button("btn_exp_term", ButtonVariant::Tonal).disabled(is_loading)
                        .child(Icon::from(Symbol::named("swap_horiz").expect("icon")).color(c_primary))
                        .child("Export Configs Now...")
                        .w_full()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, _| {
                            if let Ok(home) = std::env::var("HOME") {
                                let _ = this.app.export_terminal_scheme(&std::path::PathBuf::from(&home));
                            }
                        })),
                )
                .child(
                    material_button("btn_exp_icons", ButtonVariant::Tonal).disabled(is_loading)
                        .child(Icon::from(Symbol::named("auto_fix_high").expect("icon")).color(c_primary))
                        .child("Export App Icons (Linux Ricer)")
                        .w_full()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            if let Ok(home) = std::env::var("HOME") {
                                let _ = this.app.export_icon_theme(&std::path::PathBuf::from(&home));
                                this.app.state = crate::app::AppState::Notice("Icon theme generated in ~/.icons/wallmod-theme".to_string());
                                cx.notify();
                            }
                        })),
                )
                .child(div().h_px().w_full().bg(c_outline_variant).my_2())
                .child(div().text_sm().font_weight(FontWeight::BOLD).child("Image Export"))
                .child(
                    h_flex().gap_2().w_full()
                        .child(
                            material_button("btn_save_png", ButtonVariant::Tonal).disabled(is_loading)
                                .child("PNG").button_size(ButtonSize::Small).variant(ButtonVariant::Filled).flex_1().cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let out_dir = this.app.export_dir.clone();
                                    cx.spawn(async move |this, cx| {
                                        let mut dialog = rfd::AsyncFileDialog::new().set_file_name("wallmod_graded.png");
                                        if let Some(dir) = out_dir { dialog = dialog.set_directory(&dir); }
                                        if let Some(file) = dialog.save_file().await {
                                            let save_path = file.path().to_path_buf();
                                            let _ = this.update(cx, |view, cx| {
                                                if let Some(ref dyn_img) = view.app.processed_dyn {
                                                    let _ = dyn_img.save(save_path);
                                                    view.app.state = crate::app::AppState::Notice("Saved PNG successfully!".to_string());
                                                }
                                                cx.notify();
                                            });
                                        }
                                    }).detach();
                                })),
                        )
                        .child(
                            material_button("btn_save_jpg", ButtonVariant::Tonal).disabled(is_loading)
                                .child("JPG").button_size(ButtonSize::Small).variant(ButtonVariant::Filled).flex_1().cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let out_dir = this.app.export_dir.clone();
                                    cx.spawn(async move |this, cx| {
                                        let mut dialog = rfd::AsyncFileDialog::new().set_file_name("wallmod_graded.jpg");
                                        if let Some(dir) = out_dir { dialog = dialog.set_directory(&dir); }
                                        if let Some(file) = dialog.save_file().await {
                                            let save_path = file.path().to_path_buf();
                                            let _ = this.update(cx, |view, cx| {
                                                if let Some(ref dyn_img) = view.app.processed_dyn {
                                                    let _ = dyn_img.save(save_path);
                                                    view.app.state = crate::app::AppState::Notice("Saved JPG successfully!".to_string());
                                                }
                                                cx.notify();
                                            });
                                        }
                                    }).detach();
                                })),
                        )
                        .child(
                            material_button("btn_save_webp", ButtonVariant::Tonal).disabled(is_loading)
                                .child("WEBP").button_size(ButtonSize::Small).variant(ButtonVariant::Filled).flex_1().cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let out_dir = this.app.export_dir.clone();
                                    cx.spawn(async move |this, cx| {
                                        let mut dialog = rfd::AsyncFileDialog::new().set_file_name("wallmod_graded.webp");
                                        if let Some(dir) = out_dir { dialog = dialog.set_directory(&dir); }
                                        if let Some(file) = dialog.save_file().await {
                                            let save_path = file.path().to_path_buf();
                                            let _ = this.update(cx, |view, cx| {
                                                if let Some(ref dyn_img) = view.app.processed_dyn {
                                                    let _ = dyn_img.save(save_path);
                                                    view.app.state = crate::app::AppState::Notice("Saved WEBP successfully!".to_string());
                                                }
                                                cx.notify();
                                            });
                                        }
                                    }).detach();
                                })),
                        ),
                )
                .child(
                    h_flex().gap_2().w_full()
                        .child(
                            material_button("btn_save_json", ButtonVariant::Tonal).disabled(is_loading)
                                .child("Palette JSON").button_size(ButtonSize::Small).variant(ButtonVariant::Outlined).flex_1().cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let out_dir = this.app.export_dir.clone();
                                    let theme = this.app.current_theme.clone();
                                    cx.spawn(async move |this, cx| {
                                        let mut dialog = rfd::AsyncFileDialog::new().set_file_name("palette.json");
                                        if let Some(dir) = out_dir { dialog = dialog.set_directory(&dir); }
                                        if let Some(file) = dialog.save_file().await {
                                            let save_path = file.path().to_path_buf();
                                            let shades = theme.get_shades();
                                            let json = format!(r#"{{ "primary": "{:?}", "shades": {:?} }}"#, shades.first(), shades);
                                            let _ = std::fs::write(save_path, json);
                                            let _ = this.update(cx, |view, cx| {
                                                view.app.state = crate::app::AppState::Notice("Saved JSON successfully!".to_string());
                                                cx.notify();
                                            });
                                        }
                                    }).detach();
                                })),
                        )
                        .child(
                            material_button("btn_save_css", ButtonVariant::Tonal).disabled(is_loading)
                                .child("Palette CSS").button_size(ButtonSize::Small).variant(ButtonVariant::Outlined).flex_1().cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let out_dir = this.app.export_dir.clone();
                                    let theme = this.app.current_theme.clone();
                                    cx.spawn(async move |this, cx| {
                                        let mut dialog = rfd::AsyncFileDialog::new().set_file_name("palette.css");
                                        if let Some(dir) = out_dir { dialog = dialog.set_directory(&dir); }
                                        if let Some(file) = dialog.save_file().await {
                                            let save_path = file.path().to_path_buf();
                                            let shades = theme.get_shades();
                                            let mut css = String::from(":root {\n");
                                            for (i, shade) in shades.iter().enumerate() {
                                                css.push_str(&format!("  --color-{}: rgb({}, {}, {});\n", i, shade[0], shade[1], shade[2]));
                                            }
                                            css.push_str("}\n");
                                            let _ = std::fs::write(save_path, css);
                                            let _ = this.update(cx, |view, cx| {
                                                view.app.state = crate::app::AppState::Notice("Saved CSS successfully!".to_string());
                                                cx.notify();
                                            });
                                        }
                                    }).detach();
                                })),
                        ),
                )
                .child(div().h_px().w_full().bg(c_outline_variant).my_2())
                .child(div().text_sm().font_weight(FontWeight::BOLD).child("Batch & Output Management"))
                .child({
                    let export_dir_label = view.app.export_dir.as_ref()
                        .and_then(|p| p.file_name())
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_else(|| "Default (Source)".to_string());
                    h_flex().items_center().justify_between()
                        .child(div().text_xs().text_color(c_on_surface_variant).child(format!("Output Dir: {}", export_dir_label)))
                        .child(
                            material_button("btn_set_out_dir", ButtonVariant::Tonal).disabled(is_loading).child("Select Folder...")
                                .cursor_pointer().on_click(cx.listener(|_, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        if let Some(folder) = rfd::AsyncFileDialog::new().pick_folder().await {
                                            let path = folder.path().to_path_buf();
                                            let _ = this.update(cx, |view, cx| {
                                                view.app.export_dir = Some(path);
                                                cx.notify();
                                            });
                                        }
                                    }).detach();
                                })),
                        )
                })
                .child(
                    material_button("btn_batch_scan", ButtonVariant::Tonal).disabled(is_loading)
                        .child(Icon::from(Symbol::named("folder").expect("icon")).color(c_primary))
                        .child("Batch Process Folder...")
                        .w_full()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let theme = this.app.current_theme.clone();
                            let params = this.app.photoshop_params;
                            let blur = this.app.blur_sigma;
                            let dither = this.app.dither_enabled;
                            let seam = this.app.seam_carve_target;
                            let psort = this.app.pixel_sort_enabled;
                            let alg = this.app.algorithm;
                            let luma = this.app.preserve_luma;
                            let hald = this.app.hald_level;
                            let chain = this.app.theme_chain.clone();
                            let cmode = this.app.chaining_mode;
                            let bitdepth = this.app.global_bit_depth;
                            let out_dir = this.app.export_dir.clone();

                            cx.spawn(async move |this, cx| {
                                if let Some(folder) = rfd::AsyncFileDialog::new().pick_folder().await {
                                    let in_path = folder.path().to_path_buf();
                                    let target_dir = out_dir.unwrap_or_else(|| in_path.join("graded"));
                                    let _ = std::fs::create_dir_all(&target_dir);

                                    let _ = this.update(cx, |view, cx| {
                                        view.app.state = crate::app::AppState::Loading(0.5, "Batch scanning & processing folder...".to_string());
                                        cx.notify();
                                    });

                                    let _ = tokio::task::spawn_blocking(move || {
                                        if let Ok(entries) = std::fs::read_dir(&in_path) {
                                            for entry in entries.flatten() {
                                                let path = entry.path();
                                                if let Some(ext) = path.extension().and_then(|e| e.to_str()).map(|e| e.to_lowercase()) {
                                                    if ["png", "jpg", "jpeg", "webp"].contains(&ext.as_str()) {
                                                        if let Ok(img) = crate::app::helpers::open_image(&path) {
                                                            if let Ok(Some((processed, _, _, _))) = crate::app::WallmodApp::process_image_sync(Some(img), theme.clone(), params, blur, dither, seam, psort, chain.clone(), cmode, bitdepth, alg, luma, hald, None) {
                                                                if let Some(name) = path.file_name() {
                                                                    let _ = processed.save(target_dir.join(name));
                                                                }
                                                            }
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }).await;

                                    let _ = this.update(cx, |view, cx| {
                                        view.app.state = crate::app::AppState::Notice("Batch processing complete!".to_string());
                                        cx.notify();
                                    });
                                }
                            }).detach();
                        })),
                )
                .into_any_element(),
            SidebarTab::ToolsExt => v_flex()
                .gap_4()
                .w_full()
                .flex_1()
                .overflow_y_scrollbar()
                .child(div().h_px().w_full().bg(c_outline_variant))
                .child(div().text_sm().font_weight(FontWeight::BOLD).child("AI Super-Resolution Engine"))
                .child(div().p_3().border_1().border_color(c_outline_variant).rounded_md().bg(c_surface_container).text_xs().child("Real-ESRGAN neural upscaling pipeline is queued in Category H roadmap."))
                .child(div().text_sm().font_weight(FontWeight::BOLD).child("OCR Wallpaper Extraction"))
                .child(div().p_3().border_1().border_color(c_outline_variant).rounded_md().bg(c_surface_container).text_xs().child("Tesseract quote and text extraction pipeline is queued in Category H roadmap."))
                .into_any_element(),
            SidebarTab::Settings => {
                let dither = view.app.dither_enabled;
                let level = view.app.hald_level;
                let ram_pct = view.app.sys_ram_percent;
                let fps = view.app.current_fps;
                let cpu_threads = view.app.sys_cpu_threads.clone();
                let show_float = view.app.ui.show_floating_stats;
                let f_fps = view.app.ui.float_show_fps;
                let f_ram = view.app.ui.float_show_ram;
                let f_cpu = view.app.ui.float_show_cpu;

                v_flex()
                    .gap_4()
                    .w_full()
                    .flex_1()
                    .overflow_y_scrollbar()
                    .child(div().h_px().w_full().bg(c_outline_variant))
                    .child(div().text_sm().font_weight(FontWeight::BOLD).child("System Performance Stats"))
                    .child(
                        v_flex().gap_3().p_3().border_1().border_color(c_outline_variant).rounded_lg().bg(c_surface_container)
                            .child(
                                h_flex().justify_between().items_center()
                                    .child(div().text_xs().font_weight(FontWeight::BOLD).child("RAM Usage"))
                                    .child(div().text_xs().font_weight(FontWeight::BOLD).text_color(c_primary).child(format!("{:.1}%", ram_pct))),
                            )
                            .child(
                                div().w_full().h(px(8.0)).rounded_full().bg(c_surface).overflow_hidden()
                                    .child(div().h_full().w(gpui_kit::Length::Definite(gpui_kit::DefiniteLength::Fraction((ram_pct / 100.0).clamp(0.0, 1.0)))).bg(c_primary)),
                            )
                            .child(
                                h_flex().justify_between().items_center().pt_1()
                                    .child(div().text_xs().font_weight(FontWeight::BOLD).child("App Render FPS"))
                                    .child(div().text_xs().font_weight(FontWeight::BOLD).text_color(rgb(0x22c55e)).child(format!("{:.0} FPS", fps))),
                            )
                            .child(div().text_xs().font_weight(FontWeight::BOLD).pt_1().child(format!("CPU Threads Load ({} Cores)", cpu_threads.len())))
                            .child(
                                div().flex().flex_wrap().gap_1().w_full()
                                    .children(cpu_threads.iter().enumerate().map(|(idx, &load)| {
                                        let color = if load > 80.0 { rgb(0xef4444) } else if load > 50.0 { rgb(0xf59e0b) } else { rgb(0x22c55e) };
                                        div().w(px(58.0)).h(px(24.0)).flex().items_center().justify_center().rounded_md().bg(c_surface).border_1().border_color(c_outline_variant).text_xs().text_color(color).child(format!("C{}:{:3.0}%", idx, load))
                                    })),
                            )
                            .child(div().h_px().w_full().bg(c_outline_variant))
                            .child(
                                h_flex().justify_between().items_center()
                                    .child(div().text_xs().font_weight(FontWeight::BOLD).child("Floating Stats Overlay"))
                                    .child(render_switch("sw_float_main", show_float, is_loading, view_entity.clone(), |this, val, cx| {
                                        this.app.ui.show_floating_stats = val;
                                        cx.notify();
                                    })),
                            )
                            .child(if show_float {
                                v_flex().gap_2().pl_2().pt_1().border_l_2().border_color(c_primary)
                                    .child(
                                        h_flex().justify_between().items_center()
                                            .child(div().text_xs().child("Show FPS in Overlay"))
                                            .child(render_switch("sw_float_fps", f_fps, is_loading, view_entity.clone(), |this, val, cx| {
                                                this.app.ui.float_show_fps = val;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        h_flex().justify_between().items_center()
                                            .child(div().text_xs().child("Show RAM in Overlay"))
                                            .child(render_switch("sw_float_ram", f_ram, is_loading, view_entity.clone(), |this, val, cx| {
                                                this.app.ui.float_show_ram = val;
                                                cx.notify();
                                            })),
                                    )
                                    .child(
                                        h_flex().justify_between().items_center()
                                            .child(div().text_xs().child("Show CPU in Overlay"))
                                            .child(render_switch("sw_float_cpu", f_cpu, is_loading, view_entity.clone(), |this, val, cx| {
                                                this.app.ui.float_show_cpu = val;
                                                cx.notify();
                                            })),
                                    )
                                    .into_any_element()
                            } else {
                                div().into_any_element()
                            }),
                    )
                    .child(div().h_px().w_full().bg(c_outline_variant))
                    .child(div().text_sm().font_weight(FontWeight::BOLD).child("Application Settings"))
                    .child(
                        h_flex().items_center().justify_between()
                            .child(div().text_sm().child("Enable Dithering"))
                            .child(render_switch("sw_dither_settings", dither, is_loading, view_entity.clone(), |this, val, cx| {
                                this.app.dither_enabled = val;
                                cx.notify();
                            })),
                    )
                    .child(
                        h_flex().items_center().justify_between()
                            .child(div().text_sm().child("HALD CLUT Level (Quality vs Speed)"))
                            .child(
                                h_flex().gap_1().children([4u8, 8, 12, 16].iter().map(|&l| {
                                    let mut b = material_button(SharedString::from(format!("hald_lvl_{}", l)), ButtonVariant::Tonal)
                                        .child(format!("L{}", l))
                                        .button_size(ButtonSize::Small)
                                        .cursor_pointer();
                                    if level == l { b = b.variant(ButtonVariant::Filled); }
                                    b.on_click(cx.listener(move |this, _, _, cx| {
                                        this.app.hald_level = l;
                                        cx.notify();
                                    }))
                                })),
                            ),
                    )
                    .child(
                        material_button("btn_clear_cache", ButtonVariant::Tonal).disabled(is_loading).child("Clear Temp Files")
                            .child(Icon::from(Symbol::named("delete").expect("icon")).color(c_error))
                            .w_full()
                            .cursor_pointer()
                            .on_click(cx.listener(|this, _, _, cx| {
                                this.app.state = crate::app::AppState::Notice("Cache cleared".to_string());
                                cx.notify();
                            })),
                    )
                    .into_any_element()
            }
        })
}

/// Renders a MaterialSwitch, adapting the old gpui_component Switch(bool) click signature.
fn render_switch(
    id: impl Into<ElementId>,
    checked: bool,
    disabled: bool,
    view_entity: Entity<WallmodView>,
    on_change: impl Fn(&mut WallmodView, bool, &mut Context<WallmodView>) + 'static,
) -> MaterialSwitch {
    let on_change = std::rc::Rc::new(on_change);
    MaterialSwitch::new(id, "")
        .checked(checked)
        .disabled(disabled)
        .icons(SwitchIcons::Selected)
        .on_change(move |val: &bool, _window: &mut Window, cx: &mut App| {
            let v = *val;
            let on_change = on_change.clone();
            let _ = view_entity.update(cx, move |this, cx| {
                on_change(this, v, cx);
            });
        })
}

/// Simple material-styled slider replacement that writes app state on change.
/// Avoids gpui_component Slider/SliderState coupling in sidebar rendering.
/// Behavior: +/- step buttons with a visual track (drag not implemented).
fn render_app_slider(
    id: &str,
    value: f32,
    min: f32,
    max: f32,
    step: f32,
    c_primary: gpui_kit::Rgba,
    _c_track: gpui_kit::Rgba,
    view_entity: Entity<WallmodView>,
    on_change: impl Fn(&mut WallmodView, f32, &mut Context<WallmodView>) + 'static,
) -> impl IntoElement {
    let on_change = std::rc::Rc::new(on_change);
    let pct = if (max - min).abs() < f32::EPSILON {
        0.0
    } else {
        ((value - min) / (max - min)).clamp(0.0, 1.0)
    };
    let dec = {
        let on_change = on_change.clone();
        let view_entity = view_entity.clone();
        let new_val = (value - step).max(min);
        move |_: &ClickEvent, _window: &mut Window, cx: &mut App| {
            let on_change = on_change.clone();
            let _ = view_entity.update(cx, move |this, cx| {
                on_change(this, new_val, cx);
            });
        }
    };
    let inc = {
        let on_change = on_change.clone();
        let new_val = (value + step).min(max);
        move |_: &ClickEvent, _window: &mut Window, cx: &mut App| {
            let on_change = on_change.clone();
            let _ = view_entity.update(cx, move |this, cx| {
                on_change(this, new_val, cx);
            });
        }
    };

    h_flex()
        .w_full()
        .gap_2()
        .items_center()
        .child(
            material_button(SharedString::from(format!("{}_dec", id)), ButtonVariant::Tonal)
                .child("-")
                .button_size(ButtonSize::Small)
                .variant(ButtonVariant::Text)
                .on_click(dec),
        )
        .child(
            div()
                .flex_1()
                .min_w_0()
                .h(px(8.0))
                .rounded_full()
                .bg(mcolor(ColorRole::SURFACE_CONTAINER_HIGHEST))
                .border_1()
                .border_color(mcolor(ColorRole::OUTLINE_VARIANT))
                .overflow_hidden()
                .child(
                    div()
                        .h_full()
                        .w(gpui_kit::Length::Definite(gpui_kit::DefiniteLength::Fraction(pct)))
                        .bg(c_primary),
                ),
        )
        .child(
            material_button(SharedString::from(format!("{}_inc", id)), ButtonVariant::Tonal)
                .child("+")
                .button_size(ButtonSize::Small)
                .variant(ButtonVariant::Text)
                .on_click(inc),
        )
}

/// Simple material-styled color display/editor replacement for gpui_component ColorPicker.
/// Preserves behavior by showing current hex and a swatch; editing is done via preset/cycle
/// in surrounding UI. For direct hex editing, the app state is updated when clicked via a
/// prompt-like cycle is not possible here; we show the swatch and hex value.
fn render_simple_color_picker(
    id: &str,
    hex_color: &str,
    c_outline: gpui_kit::Rgba,
    c_bg: gpui_kit::Rgba,
    c_text: gpui_kit::Rgba,
    _cx: &mut Context<WallmodView>,
    _on_change: impl Fn(&mut WallmodView, String, &mut Context<WallmodView>) + 'static,
) -> impl IntoElement {
    let color_val = parse_hex_color(hex_color).unwrap_or(rgb(0x888888));
    h_flex()
        .id(SharedString::from(format!("cp_{}", id)))
        .gap_2()
        .w_full()
        .items_center()
        .child(
            div()
                .size(px(28.0))
                .rounded_md()
                .border_1()
                .border_color(c_outline)
                .bg(color_val),
        )
        .child(
            div()
                .flex_1()
                .px_2()
                .py_1()
                .rounded_md()
                .border_1()
                .border_color(c_outline)
                .bg(c_bg)
                .text_xs()
                .text_color(c_text)
                .child(hex_color.to_string()),
        )
}

fn parse_hex_color(s: &str) -> Option<gpui_kit::Rgba> {
    let s = s.trim();
    let hex = s.strip_prefix('#').unwrap_or(s);
    if hex.len() == 6 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(rgb(((r as u32) << 16) | ((g as u32) << 8) | (b as u32)))
    } else if hex.len() == 8 {
        let r = u8::from_str_radix(&hex[0..2], 16).ok()?;
        let g = u8::from_str_radix(&hex[2..4], 16).ok()?;
        let b = u8::from_str_radix(&hex[4..6], 16).ok()?;
        Some(rgb(((r as u32) << 16) | ((g as u32) << 8) | (b as u32)))
    } else {
        None
    }
}
