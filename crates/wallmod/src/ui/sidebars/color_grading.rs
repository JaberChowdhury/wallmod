use crate::app::PRESET_NAMES;
use crate::ui::swatches::render_swatches;
use crate::ui::WallmodView;
use backend::types::RemapAlgorithm;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::scroll::ScrollableElement;
use gpui_component::slider::Slider;
use gpui_component::switch::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Selectable, Sizable, StyledExt};

pub fn render_color_grading(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let _sidebar_tab = view.app.sidebar_tab;
    let sub_tab = view.app.option_group_tab;
    let selected_preset = view.app.selected_preset.clone();
    let algo = view.app.algorithm;
    let luma = view.app.preserve_luma;
    let hald_lvl = view.app.hald_level;
    let _sync_a = view.app.sync_alacritty;
    let _sync_k = view.app.sync_kitty;
    let _backend = view.app.wallpaper_backend;
    let _transition = view.app.swww_transition.clone();
    let _display = view.app.target_display.clone();
    let blur_sigma = view.app.blur_sigma;
    let _dither = view.app.dither_enabled;
    let _psort = view.app.pixel_sort_enabled;
    let _seam_target = view.app.seam_carve_target;
    let _img_w = view.app.image_width;
    let _ps = view.app.photoshop_params;
    let _daemon = view.app.daemon_enabled;
    let _day_t = view.app.day_theme.clone();
    let _night_t = view.app.night_theme.clone();
    let current_theme = view.app.current_theme.clone();
    let chaining_mode = view.app.chaining_mode;
    let bit_depth = view.app.global_bit_depth;
    let view_entity = cx.entity().clone();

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
                    Button::new("sub_cg_0")
                        .child(gpui::svg().path("folder-open.svg").size_4().text_color(
                            if sub_tab == 0 {
                                cx.theme().secondary
                            } else {
                                cx.theme().primary
                            },
                        ))
                        .child("Sources & Presets")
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
                    Button::new("sub_cg_1")
                        .child(gpui::svg().path("settings.svg").size_4().text_color(
                            if sub_tab == 1 {
                                cx.theme().secondary
                            } else {
                                cx.theme().primary
                            },
                        ))
                        .child("Remap Engine")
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
                .child(
                    h_flex()
                        .gap_2()
                        .w_full()
                        .child(
                            Button::new("btn_pick_img")
                                .disabled(is_loading)
                                .label("Open Image...")
                                .child(
                                    gpui::svg()
                                        .path("folder-open.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .primary()
                                .flex_1()
                                .cursor_pointer()
                                .on_click(cx.listener(|_, _, _, cx| {
                                    cx.spawn(async move |this, cx| {
                                        if let Some(file) = rfd::AsyncFileDialog::new()
                                            .add_filter(
                                                "Image",
                                                &[
                                                    "png", "jpg", "jpeg", "webp", "avif", "bmp",
                                                    "tiff", "tga", "gif", "ico", "hdr", "exr",
                                                    "qoi", "pnm",
                                                ],
                                            )
                                            .pick_file()
                                            .await
                                        {
                                            let path = file.path().to_path_buf();
                                            let _ = this.update(cx, |view, cx| {
                                                view.app.preview_path = Some(path.clone());
                                                cx.notify();
                                            });
                                            cx.background_executor()
                                                .timer(std::time::Duration::from_millis(1500))
                                                .await;
                                            let _ = this.update(cx, |view, cx| {
                                                view.app.state = crate::app::AppState::Loading(
                                                    0.2,
                                                    "Reading image file...".to_string(),
                                                );
                                                cx.notify();
                                            });
                                            let res = backend::runtime::spawn_blocking(move || {
                                                crate::app::helpers::open_image(&path)
                                            })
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
                                                },
                                                Ok(Err(e)) => {
                                                    let _ = this.update(cx, |view, cx| {
                                                        view.app.state =
                                                            crate::app::AppState::Error(format!(
                                                                "Failed to decode image: {}",
                                                                e
                                                            ));
                                                        cx.notify();
                                                    });
                                                },
                                                Err(e) => {
                                                    let _ = this.update(cx, |view, cx| {
                                                        view.app.state =
                                                            crate::app::AppState::Error(format!(
                                                                "Task failed: {}",
                                                                e
                                                            ));
                                                        cx.notify();
                                                    });
                                                },
                                            }
                                        }
                                    })
                                    .detach();
                                })),
                        )
                        .child(
                            Button::new("btn_pick_lut")
                                .disabled(is_loading)
                                .label("Import LUT...")
                                .child(
                                    gpui::svg()
                                        .path("file.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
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
                        .font_bold()
                        .pt_2()
                        .child("Curated Theme Presets"),
                )
                .child(
                    Button::new("btn_preset_dropdown")
                        .disabled(is_loading)
                        .label(format!(
                            "Preset: {}",
                            selected_preset.as_deref().unwrap_or("None")
                        ))
                        .child(
                            gpui::svg()
                                .path("palette.svg")
                                .size_4()
                                .text_color(cx.theme().primary),
                        )
                        .w_full()
                        .outline()
                        .dropdown_menu({
                            let ve = view_entity.clone();
                            move |mut menu, window, _| {
                                for &name in PRESET_NAMES.iter() {
                                    let n = name.to_string();
                                    let ve = ve.clone();
                                    menu = menu.item(PopupMenuItem::new(name).on_click(
                                        window.listener_for(&ve, move |this, _, _, cx| {
                                            this.app.selected_preset = Some(n.clone());
                                            let new_theme =
                                                crate::app::ThemeSource::Preset(n.clone());
                                            this.app.apply_theme(new_theme);
                                            this.trigger_async_processing(
                                                cx,
                                                "Applying theme preset...",
                                            );
                                        }),
                                    ));
                                }
                                menu
                            }
                        }),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .pt_2()
                        .child(
                            div()
                                .text_xs()
                                .font_bold()
                                .child(format!("Quick Gaussian Blur: {:.1}px", blur_sigma)),
                        )
                        .child(Slider::new(&view.blur_slider).disabled(is_loading)),
                )
                .child(
                    v_flex()
                        .gap_2()
                        .pt_2()
                        .border_t_1()
                        .border_color(cx.theme().border)
                        .child(div().text_sm().font_bold().child("Retro Bit-Depth & Style"))
                        .child(
                            h_flex()
                                .gap_1()
                                .w_full()
                                .child(
                                    Button::new("bd_32")
                                        .disabled(is_loading)
                                        .child(
                                            gpui::svg()
                                                .path("monitor.svg")
                                                .size_4()
                                                .text_color(cx.theme().primary),
                                        )
                                        .child("32-bit")
                                        .small()
                                        .flex_1()
                                        .selected(bit_depth == backend::types::BitDepthStyle::Bit32)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.global_bit_depth =
                                                backend::types::BitDepthStyle::Bit32;
                                            this.trigger_async_processing(
                                                cx,
                                                "Setting 32-bit color...",
                                            );
                                        })),
                                )
                                .child(
                                    Button::new("bd_16")
                                        .disabled(is_loading)
                                        .child(
                                            gpui::svg()
                                                .path("cpu.svg")
                                                .size_4()
                                                .text_color(cx.theme().primary),
                                        )
                                        .child("16-bit")
                                        .small()
                                        .flex_1()
                                        .selected(bit_depth == backend::types::BitDepthStyle::Bit16)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.global_bit_depth =
                                                backend::types::BitDepthStyle::Bit16;
                                            this.trigger_async_processing(
                                                cx,
                                                "Applying 16-bit High Color...",
                                            );
                                        })),
                                )
                                .child(
                                    Button::new("bd_8")
                                        .disabled(is_loading)
                                        .child(
                                            gpui::svg()
                                                .path("layers.svg")
                                                .size_4()
                                                .text_color(cx.theme().primary),
                                        )
                                        .child("8-bit")
                                        .small()
                                        .flex_1()
                                        .selected(bit_depth == backend::types::BitDepthStyle::Bit8)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.global_bit_depth =
                                                backend::types::BitDepthStyle::Bit8;
                                            this.trigger_async_processing(
                                                cx,
                                                "Applying 8-bit VGA style...",
                                            );
                                        })),
                                ),
                        )
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .pt_1()
                                .child(div().text_xs().font_bold().child(if chaining_mode {
                                    "Chaining Mode: ON (Append)"
                                } else {
                                    "Explore Mode: Single Theme"
                                }))
                                .child(
                                    Button::new("btn_toggle_chaining")
                                        .disabled(is_loading)
                                        .child(
                                            gpui::svg()
                                                .path("git-branch.svg")
                                                .size_4()
                                                .text_color(cx.theme().primary),
                                        )
                                        .label(if chaining_mode { "Chain ON" } else { "Explore" })
                                        .small()
                                        .selected(chaining_mode)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.chaining_mode = !this.app.chaining_mode;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            Button::new("btn_view_node_pipeline")
                                .disabled(is_loading)
                                .label("Open Node Graph Pipeline")
                                .child(
                                    gpui::svg()
                                        .path("git-commit.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .w_full()
                                .small()
                                .outline()
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.app.workspace_view =
                                        crate::app::state::WorkspaceView::NodePipeline;
                                    cx.notify();
                                })),
                        ),
                )
                .child(
                    Button::new("btn_apply_theme_main")
                        .disabled(is_loading)
                        .label("Apply Theme & Process")
                        .child(
                            gpui::svg()
                                .path("check.svg")
                                .size_4()
                                .text_color(cx.theme().primary),
                        )
                        .primary()
                        .w_full()
                        .mt_2()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            this.trigger_async_processing(cx, "Processing theme & grading...");
                        })),
                )
        } else {
            v_flex()
                .gap_3()
                .w_full()
                .child(div().text_sm().font_bold().child("Remap Algorithm"))
                .child(
                    h_flex()
                        .gap_1()
                        .w_full()
                        .child(
                            Button::new("alg_g")
                                .disabled(is_loading)
                                .child(
                                    gpui::svg()
                                        .path("settings.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .child("Gauss")
                                .small()
                                .flex_1()
                                .selected(algo == RemapAlgorithm::Gaussian)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.app.algorithm = RemapAlgorithm::Gaussian;
                                    this.trigger_async_processing(
                                        cx,
                                        "Remapping colors (Gaussian)...",
                                    );
                                })),
                        )
                        .child(
                            Button::new("alg_s")
                                .disabled(is_loading)
                                .child(
                                    gpui::svg()
                                        .path("settings.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .child("Shepard")
                                .small()
                                .flex_1()
                                .selected(algo == RemapAlgorithm::Shepard)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.app.algorithm = RemapAlgorithm::Shepard;
                                    this.trigger_async_processing(
                                        cx,
                                        "Remapping colors (Shepard)...",
                                    );
                                })),
                        )
                        .child(
                            Button::new("alg_n")
                                .disabled(is_loading)
                                .child(
                                    gpui::svg()
                                        .path("settings.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .child("Nearest")
                                .small()
                                .flex_1()
                                .selected(algo == RemapAlgorithm::NearestNeighbor)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    this.app.algorithm = RemapAlgorithm::NearestNeighbor;
                                    this.trigger_async_processing(
                                        cx,
                                        "Remapping colors (Nearest)...",
                                    );
                                })),
                        ),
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
                                .child(
                                    Button::new("hald_8")
                                        .disabled(is_loading)
                                        .child(
                                            gpui::svg()
                                                .path("layout-dashboard.svg")
                                                .size_4()
                                                .text_color(cx.theme().primary),
                                        )
                                        .child("Lvl 8")
                                        .small()
                                        .selected(hald_lvl == 8)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.hald_level = 8;
                                            this.trigger_async_processing(
                                                cx,
                                                "Generating HaldCLUT 8...",
                                            );
                                        })),
                                )
                                .child(
                                    Button::new("hald_16")
                                        .disabled(is_loading)
                                        .child(
                                            gpui::svg()
                                                .path("layout-dashboard.svg")
                                                .size_4()
                                                .text_color(cx.theme().primary),
                                        )
                                        .child("Lvl 16")
                                        .small()
                                        .selected(hald_lvl == 16)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, _, _, cx| {
                                            this.app.hald_level = 16;
                                            this.trigger_async_processing(
                                                cx,
                                                "Generating HaldCLUT 16...",
                                            );
                                        })),
                                ),
                        ),
                )
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .pt_1()
                        .child(div().text_sm().child("Preserve Shadow Luma"))
                        .child(
                            Switch::new("sw_luma")
                                .disabled(is_loading)
                                .checked(luma)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, val: &bool, _, cx| {
                                    this.app.preserve_luma = *val;
                                    this.trigger_async_processing(
                                        cx,
                                        "Applying luma preservation...",
                                    );
                                })),
                        ),
                )
        })
        .into_any_element()
}
