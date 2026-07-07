use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::switch::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Sizable, StyledExt};

pub fn render_export_sync(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let _sidebar_tab = view.app.sidebar_tab;
    let _sub_tab = view.app.option_group_tab;
    let _selected_preset = view.app.selected_preset.clone();
    let _algo = view.app.algorithm;
    let _luma = view.app.preserve_luma;
    let _hald_lvl = view.app.hald_level;
    let sync_a = view.app.sync_alacritty;
    let sync_k = view.app.sync_kitty;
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
        .gap_3()
        .w_full()
        .child(div().text_sm().font_bold().child("Terminal Emulator Sync"))
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_sm()
                        .child("Sync Alacritty (~/.config/alacritty)"),
                )
                .child(
                    Switch::new("sw_alac")
                        .disabled(is_loading)
                        .checked(sync_a)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, val: &bool, _, cx| {
                            this.app.sync_alacritty = *val;
                            cx.notify();
                        })),
                ),
        )
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .child(div().text_sm().child("Sync Kitty (~/.config/kitty)"))
                .child(
                    Switch::new("sw_kitty")
                        .disabled(is_loading)
                        .checked(sync_k)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, val: &bool, _, cx| {
                            this.app.sync_kitty = *val;
                            cx.notify();
                        })),
                ),
        )
        .child(
            Button::new("btn_exp_term")
                .disabled(is_loading)
                .child(
                    gpui::svg()
                        .path("replace.svg")
                        .size_4()
                        .text_color(cx.theme().primary),
                )
                .child("Export Configs Now...")
                .w_full()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, _| {
                    if let Ok(home) = std::env::var("HOME") {
                        let _ = this
                            .app
                            .export_terminal_scheme(&std::path::PathBuf::from(&home));
                    }
                })),
        )
        .child(
            Button::new("btn_exp_icons")
                .disabled(is_loading)
                .child(
                    gpui::svg()
                        .path("wand.svg")
                        .size_4()
                        .text_color(cx.theme().primary),
                )
                .child("Export App Icons (Linux Ricer)")
                .w_full()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    if let Ok(home) = std::env::var("HOME") {
                        let _ = this.app.export_icon_theme(&std::path::PathBuf::from(&home));
                        this.app.state = crate::app::AppState::Notice(
                            "Icon theme generated in ~/.icons/wallmod-theme".to_string(),
                        );
                        cx.notify();
                    }
                })),
        )
        .child(div().h_px().w_full().bg(cx.theme().border).my_2())
        .child(div().text_sm().font_bold().child("Image Export"))
        .child(
            h_flex()
                .gap_2()
                .w_full()
                .child(
                    Button::new("btn_save_png")
                        .disabled(is_loading)
                        .child("PNG")
                        .small()
                        .primary()
                        .flex_1()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let out_dir = this.app.export_dir.clone();
                            cx.spawn(async move |this, cx| {
                                let mut dialog =
                                    rfd::AsyncFileDialog::new().set_file_name("wallmod_graded.png");
                                if let Some(dir) = out_dir {
                                    dialog = dialog.set_directory(&dir);
                                }
                                if let Some(file) = dialog.save_file().await {
                                    let save_path = file.path().to_path_buf();
                                    let _ = this.update(cx, |view, cx| {
                                        if let Some(ref dyn_img) = view.app.processed_dyn {
                                            let _ = dyn_img.save(save_path);
                                            view.app.state = crate::app::AppState::Notice(
                                                "Saved PNG successfully!".to_string(),
                                            );
                                        }
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                )
                .child(
                    Button::new("btn_save_jpg")
                        .disabled(is_loading)
                        .child("JPG")
                        .small()
                        .primary()
                        .flex_1()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let out_dir = this.app.export_dir.clone();
                            cx.spawn(async move |this, cx| {
                                let mut dialog =
                                    rfd::AsyncFileDialog::new().set_file_name("wallmod_graded.jpg");
                                if let Some(dir) = out_dir {
                                    dialog = dialog.set_directory(&dir);
                                }
                                if let Some(file) = dialog.save_file().await {
                                    let save_path = file.path().to_path_buf();
                                    let _ = this.update(cx, |view, cx| {
                                        if let Some(ref dyn_img) = view.app.processed_dyn {
                                            let _ = dyn_img.save(save_path);
                                            view.app.state = crate::app::AppState::Notice(
                                                "Saved JPG successfully!".to_string(),
                                            );
                                        }
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                )
                .child(
                    Button::new("btn_save_webp")
                        .disabled(is_loading)
                        .child("WEBP")
                        .small()
                        .primary()
                        .flex_1()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let out_dir = this.app.export_dir.clone();
                            cx.spawn(async move |this, cx| {
                                let mut dialog = rfd::AsyncFileDialog::new()
                                    .set_file_name("wallmod_graded.webp");
                                if let Some(dir) = out_dir {
                                    dialog = dialog.set_directory(&dir);
                                }
                                if let Some(file) = dialog.save_file().await {
                                    let save_path = file.path().to_path_buf();
                                    let _ = this.update(cx, |view, cx| {
                                        if let Some(ref dyn_img) = view.app.processed_dyn {
                                            let _ = dyn_img.save(save_path);
                                            view.app.state = crate::app::AppState::Notice(
                                                "Saved WEBP successfully!".to_string(),
                                            );
                                        }
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                ),
        )
        .child(
            h_flex()
                .gap_2()
                .w_full()
                .child(
                    Button::new("btn_save_json")
                        .disabled(is_loading)
                        .child("Palette JSON")
                        .small()
                        .outline()
                        .flex_1()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let out_dir = this.app.export_dir.clone();
                            let theme = this.app.current_theme.clone();
                            cx.spawn(async move |this, cx| {
                                let mut dialog =
                                    rfd::AsyncFileDialog::new().set_file_name("palette.json");
                                if let Some(dir) = out_dir {
                                    dialog = dialog.set_directory(&dir);
                                }
                                if let Some(file) = dialog.save_file().await {
                                    let save_path = file.path().to_path_buf();
                                    let shades = theme.get_shades();
                                    let json = format!(
                                        r#"{{ "primary": "{:?}", "shades": {:?} }}"#,
                                        shades.first(),
                                        shades
                                    );
                                    let _ = std::fs::write(save_path, json);
                                    let _ = this.update(cx, |view, cx| {
                                        view.app.state = crate::app::AppState::Notice(
                                            "Saved JSON successfully!".to_string(),
                                        );
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                )
                .child(
                    Button::new("btn_save_css")
                        .disabled(is_loading)
                        .child("Palette CSS")
                        .small()
                        .outline()
                        .flex_1()
                        .cursor_pointer()
                        .on_click(cx.listener(|this, _, _, cx| {
                            let out_dir = this.app.export_dir.clone();
                            let theme = this.app.current_theme.clone();
                            cx.spawn(async move |this, cx| {
                                let mut dialog =
                                    rfd::AsyncFileDialog::new().set_file_name("palette.css");
                                if let Some(dir) = out_dir {
                                    dialog = dialog.set_directory(&dir);
                                }
                                if let Some(file) = dialog.save_file().await {
                                    let save_path = file.path().to_path_buf();
                                    let shades = theme.get_shades();
                                    let mut css = String::from(":root {\n");
                                    for (i, shade) in shades.iter().enumerate() {
                                        css.push_str(&format!(
                                            "  --color-{}: rgb({}, {}, {});\n",
                                            i, shade[0], shade[1], shade[2]
                                        ));
                                    }
                                    css.push_str("}\n");
                                    let _ = std::fs::write(save_path, css);
                                    let _ = this.update(cx, |view, cx| {
                                        view.app.state = crate::app::AppState::Notice(
                                            "Saved CSS successfully!".to_string(),
                                        );
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                ),
        )
        .child(div().h_px().w_full().bg(cx.theme().border).my_2())
        .child(
            div()
                .text_sm()
                .font_bold()
                .child("Batch & Output Management"),
        )
        .child({
            let export_dir_label = view
                .app
                .export_dir
                .as_ref()
                .and_then(|p| p.file_name())
                .map(|n| n.to_string_lossy().to_string())
                .unwrap_or_else(|| "Default (Source)".to_string());
            h_flex()
                .items_center()
                .justify_between()
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(format!("Output Dir: {}", export_dir_label)),
                )
                .child(
                    Button::new("btn_set_out_dir")
                        .disabled(is_loading)
                        .label("Select Folder...")
                        .cursor_pointer()
                        .on_click(cx.listener(|_, _, _, cx| {
                            cx.spawn(async move |this, cx| {
                                if let Some(folder) =
                                    rfd::AsyncFileDialog::new().pick_folder().await
                                {
                                    let path = folder.path().to_path_buf();
                                    let _ = this.update(cx, |view, cx| {
                                        view.app.export_dir = Some(path);
                                        cx.notify();
                                    });
                                }
                            })
                            .detach();
                        })),
                )
        })
        .child(
            Button::new("btn_batch_scan")
                .disabled(is_loading)
                .child(
                    gpui::svg()
                        .path("folder.svg")
                        .size_4()
                        .text_color(cx.theme().primary),
                )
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
                                view.app.state = crate::app::AppState::Loading(
                                    0.5,
                                    "Batch scanning & processing folder...".to_string(),
                                );
                                cx.notify();
                            });

                            let _ = tokio::task::spawn_blocking(move || {
                                if let Ok(entries) = std::fs::read_dir(&in_path) {
                                    for entry in entries.flatten() {
                                        let path = entry.path();
                                        if let Some(ext) = path
                                            .extension()
                                            .and_then(|e| e.to_str())
                                            .map(|e| e.to_lowercase())
                                        {
                                            if ["png", "jpg", "jpeg", "webp"]
                                                .contains(&ext.as_str())
                                            {
                                                if let Ok(img) =
                                                    crate::app::helpers::open_image(&path)
                                                {
                                                    if let Ok(Some((processed, _, _, _))) =
                                                        crate::app::WallmodApp::process_image_sync(
                                                            Some(img),
                                                            theme.clone(),
                                                            params,
                                                            blur,
                                                            dither,
                                                            seam,
                                                            psort,
                                                            chain.clone(),
                                                            cmode,
                                                            bitdepth,
                                                            alg,
                                                            luma,
                                                            hald,
                                                            None,
                                                        )
                                                    {
                                                        if let Some(name) = path.file_name() {
                                                            let _ = processed
                                                                .save(target_dir.join(name));
                                                        }
                                                    }
                                                }
                                            }
                                        }
                                    }
                                }
                            })
                            .await;

                            let _ = this.update(cx, |view, cx| {
                                view.app.state = crate::app::AppState::Notice(
                                    "Batch processing complete!".to_string(),
                                );
                                cx.notify();
                            });
                        }
                    })
                    .detach();
                })),
        )
        .into_any_element()
}
