use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Sizable, StyledExt};

pub fn render_code_render(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let _is_loading = view.app.state.is_loading();
    let _sidebar_tab = view.app.sidebar_tab;
    let _sub_tab = view.app.option_group_tab;
    let _selected_preset = view.app.selected_preset.clone();
    let _algo = view.app.algorithm;
    let _luma = view.app.preserve_luma;
    let _hald_lvl = view.app.hald_level;
    let _sync_a = view.app.sync_alacritty;
    let _sync_k = view.app.sync_kitty;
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

    let langs = [
        "rust",
        "python",
        "go",
        "cpp",
        "c",
        "javascript",
        "typescript",
        "html",
        "css",
        "json",
        "bash",
    ];
    let themes = [
        "Dracula",
        "GitHub",
        "Monokai Extended",
        "Solarized (dark)",
        "Solarized (light)",
        "1337",
        "Coldark-Dark",
        "Custom Preset",
    ];
    let fonts = [
        "Hack",
        "Fira Code",
        "JetBrains Mono",
        "Cascadia Code",
        "Roboto Mono",
    ];
    let view_entity = cx.entity().clone();

    v_flex().gap_4().w_full().p_4()
                        .child(div().text_sm().font_bold().child("Silicon Code Render"))

                        // Theme Dropdown
                        .child(
                            v_flex().gap_1().relative()
                                .child(div().text_xs().font_bold().child("Theme"))
                                .child(
                                    Button::new("btn_theme_dropdown")
                                        .label(view.app.code_render_theme.to_string())
                                        .child(gpui::svg().path("chevron-down.svg").size_4().text_color(cx.theme().primary))
                                        .secondary()
                                        .w_full()
                                        .dropdown_menu({
                                            let ve = view_entity.clone();
                                            move |mut menu, window, _| {
                                                for &name in themes.iter() {
                                                    let n = name.to_string();
                                                    let ve = ve.clone();
                                                    menu = menu.item(
                                                        PopupMenuItem::new(name).on_click(window.listener_for(&ve, move |this, _, _, cx| {
                                                            this.app.code_render_theme = n.clone();
                                                            cx.notify();
                                                        }))
                                                    );
                                                }
                                                menu
                                            }
                                        })
                                )
                        )

                        // Language Dropdown
                        .child(
                            v_flex().gap_1().relative()
                                .child(div().text_xs().font_bold().child("Language"))
                                .child(
                                    Button::new("btn_lang_dropdown")
                                        .label(view.app.code_render_language.to_string())
                                        .child(gpui::svg().path("chevron-down.svg").size_4().text_color(cx.theme().primary))
                                        .secondary()
                                        .w_full()
                                        .dropdown_menu({
                                            let ve = view_entity.clone();
                                            move |mut menu, window, _| {
                                                for &name in langs.iter() {
                                                    let n = name.to_string();
                                                    let ve = ve.clone();
                                                    menu = menu.item(
                                                        PopupMenuItem::new(name).on_click(window.listener_for(&ve, move |this, _, _, cx| {
                                                            this.app.code_render_language = n.clone();
                                                            cx.notify();
                                                        }))
                                                    );
                                                }
                                                menu
                                            }
                                        })
                                )
                        )

                        // Font Dropdown
                        .child(
                            v_flex().gap_1().relative()
                                .child(div().text_xs().font_bold().child("Font"))
                                .child(
                                    Button::new("btn_font_dropdown")
                                        .label(view.app.code_render_font.to_string())
                                        .child(gpui::svg().path("chevron-down.svg").size_4().text_color(cx.theme().primary))
                                        .secondary()
                                        .w_full()
                                        .dropdown_menu({
                                            let ve = view_entity.clone();
                                            move |mut menu, window, _| {
                                                for &name in fonts.iter() {
                                                    let n = name.to_string();
                                                    let ve = ve.clone();
                                                    menu = menu.item(
                                                        PopupMenuItem::new(name).on_click(window.listener_for(&ve, move |this, _, _, cx| {
                                                            this.app.code_render_font = n.clone();
                                                            cx.notify();
                                                        }))
                                                    );
                                                }
                                                menu
                                            }
                                        })
                                )
                        )

                        // Formatting Controls
                        .child(
                            v_flex().gap_2().w_full()
                                .child(div().text_xs().font_bold().child("Background Color"))
                                .child(
                                    gpui_component::color_picker::ColorPicker::new(&view.bg_color_picker)
                                )
                                .child(div().text_xs().font_bold().mt_2().child("Padding & Corner"))
                                .child(
                                    h_flex().gap_2().w_full().justify_between()
                                        .child(
                                            h_flex().gap_1()
                                                .child(div().text_xs().child("Pad X:"))
                                                .child(Button::new("pad_x_dec").child("-").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_pad_horiz = this.app.code_render_pad_horiz.saturating_sub(10); cx.notify(); })))
                                                .child(div().text_xs().w(px(24.0)).flex().justify_center().child(format!("{}", view.app.code_render_pad_horiz)))
                                                .child(Button::new("pad_x_inc").child("+").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_pad_horiz += 10; cx.notify(); })))
                                        )
                                        .child(
                                            h_flex().gap_1()
                                                .child(div().text_xs().child("Pad Y:"))
                                                .child(Button::new("pad_y_dec").child("-").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_pad_vert = this.app.code_render_pad_vert.saturating_sub(10); cx.notify(); })))
                                                .child(div().text_xs().w(px(24.0)).flex().justify_center().child(format!("{}", view.app.code_render_pad_vert)))
                                                .child(Button::new("pad_y_inc").child("+").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_pad_vert += 10; cx.notify(); })))
                                        )
                                )
                                .child(
                                    h_flex().gap_1().mt_1()
                                        .child(div().text_xs().child("Radius:"))
                                        .child(Button::new("rad_dec").child("-").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_corner_radius = this.app.code_render_corner_radius.saturating_sub(5); cx.notify(); })))
                                        .child(div().text_xs().w(px(24.0)).flex().justify_center().child(format!("{}", view.app.code_render_corner_radius)))
                                        .child(Button::new("rad_inc").child("+").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_corner_radius += 5; cx.notify(); })))
                                )
                                .child(div().text_xs().font_bold().mt_2().child("Advanced Settings"))
                                .child(
                                    h_flex().gap_2().w_full().justify_between()
                                        .child(
                                            Button::new("btn_line_num")
                                                .child(if view.app.code_render_line_number { "Line Nums: ON" } else { "Line Nums: OFF" })
                                                .small()
                                                .when(view.app.code_render_line_number, |b| b.outline())
                                                .when(!view.app.code_render_line_number, |b| b.ghost())
                                                .on_click(cx.listener(|this, _, _, cx| { this.app.code_render_line_number = !this.app.code_render_line_number; cx.notify(); }))
                                        )
                                        .child(
                                            Button::new("btn_win_ctrls")
                                                .child(if view.app.code_render_window_controls { "macOS Win: ON" } else { "macOS Win: OFF" })
                                                .small()
                                                .when(view.app.code_render_window_controls, |b| b.outline())
                                                .when(!view.app.code_render_window_controls, |b| b.ghost())
                                                .on_click(cx.listener(|this, _, _, cx| { this.app.code_render_window_controls = !this.app.code_render_window_controls; cx.notify(); }))
                                        )
                                )
                                .child(
                                    h_flex().gap_2().w_full().justify_between()
                                        .child(
                                            h_flex().gap_1()
                                                .child(div().text_xs().child("LinePad:"))
                                                .child(Button::new("lpad_dec").child("-").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_line_pad = this.app.code_render_line_pad.saturating_sub(1); cx.notify(); })))
                                                .child(div().text_xs().w(px(24.0)).flex().justify_center().child(format!("{}", view.app.code_render_line_pad)))
                                                .child(Button::new("lpad_inc").child("+").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_line_pad += 1; cx.notify(); })))
                                        )
                                        .child(
                                            h_flex().gap_1()
                                                .child(div().text_xs().child("Blur:"))
                                                .child(Button::new("blur_dec").child("-").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_blur_radius -= 2.0; if this.app.code_render_blur_radius < 0.0 { this.app.code_render_blur_radius = 0.0; } cx.notify(); })))
                                                .child(div().text_xs().w(px(24.0)).flex().justify_center().child(format!("{:.1}", view.app.code_render_blur_radius)))
                                                .child(Button::new("blur_inc").child("+").small().ghost().on_click(cx.listener(|this, _, _, cx| { this.app.code_render_blur_radius += 2.0; cx.notify(); })))
                                        )
                                )
                        )

                        .child(div().h_px().w_full().bg(cx.theme().border))

                        .child(
                            Button::new("btn_silicon_render")
                                .child(gpui::svg().path("image.svg").size_4().text_color(cx.theme().primary))
                                .child("Render Preview")
                                .primary()
                                .w_full()
                                .on_click(cx.listener(|this, _, _, cx| {
                                    let code_text = this.code_render_input.read(cx).text().to_string();
                                    if code_text.trim().is_empty() {
                                        this.app.state = crate::app::AppState::Notice("Code is empty.".to_string());
                                        cx.notify();
                                        return;
                                    }

                                    let lang = this.app.code_render_language.clone();
                                    let theme = this.app.code_render_theme.clone();
                                    let bg_color = this.app.code_render_bg_color.clone();
                                    let pad_horiz = this.app.code_render_pad_horiz;
                                    let pad_vert = this.app.code_render_pad_vert;
                                    let radius = this.app.code_render_corner_radius;
                                    let font = this.app.code_render_font.clone();
                                    let favorites = this.app.favorite_colors.clone();
                                    let line_number = this.app.code_render_line_number;
                                    let line_offset = this.app.code_render_line_offset;
                                    let line_pad = this.app.code_render_line_pad;
                                    let window_controls = this.app.code_render_window_controls;
                                    let tab_width = this.app.code_render_tab_width;
                                    let shadow_color = this.app.code_render_shadow_color.clone();
                                    let blur_radius = this.app.code_render_blur_radius;
                                    let shadow_offset_x = this.app.code_render_shadow_offset_x;
                                    let shadow_offset_y = this.app.code_render_shadow_offset_y;

                                    this.app.state = crate::app::AppState::Loading(0.0, "Rendering Code...".to_string());
                                    cx.notify();

                                    let (tx, rx) = std::sync::mpsc::channel::<Result<std::path::PathBuf, String>>();
                                    std::thread::spawn(move || {
                                        let res = crate::render::render_code_to_image(
                                            &code_text, &lang, &theme, &bg_color, pad_horiz, pad_vert, radius, &font, &favorites,
                                            line_number, line_offset, line_pad, window_controls, tab_width, &shadow_color, blur_radius, shadow_offset_x, shadow_offset_y
                                        );
                                        let _ = tx.send(res);
                                    });

                                    let task = cx.spawn(async move |this, cx| {
                                        loop {
                                            cx.background_executor().timer(std::time::Duration::from_millis(50)).await;
                                            match rx.try_recv() {
                                                Ok(Ok(path)) => {
                                                    let _ = cx.update(|cx| this.update(cx, |view, cx| {
                                                        view.app.code_render_preview = Some(path);
                                                        view.app.state = crate::app::AppState::Idle;
                                                        cx.notify();
                                                    }));
                                                    break;
                                                }
                                                Ok(Err(msg)) => {
                                                    let _ = cx.update(|cx| this.update(cx, |view, cx| {
                                                        view.app.state = crate::app::AppState::Notice(msg);
                                                        cx.notify();
                                                    }));
                                                    break;
                                                }
                                                Err(std::sync::mpsc::TryRecvError::Empty) => continue,
                                                Err(_) => break,
                                            }
                                        }
                                    });
                                    task.detach();
                                    cx.notify();
                                }))
                        )
                        .child(
                            Button::new("btn_silicon_save")
                                .child(gpui::svg().path("save.svg").size_4().text_color(cx.theme().primary))
                                .child("Save Render...")
                                .secondary()
                                .w_full()
                                .disabled(view.app.code_render_preview.is_none())
                                .on_click(cx.listener(|this, _, _, cx| {
                                    if let Some(preview) = &this.app.code_render_preview {
                                        let p = preview.clone();
                                        cx.spawn(async move |this, cx| {
                                            if let Some(out) = rfd::AsyncFileDialog::new().set_file_name("code_render.png").save_file().await {
                                                let _ = std::fs::copy(&p, out.path());
                                                let _ = this.update(cx, |view, cx| {
                                                    view.app.state = crate::app::AppState::Notice("Saved successfully!".to_string());
                                                    cx.notify();
                                                });
                                            }
                                        }).detach();
                                    }
                                }))
                        )
                        .child(
                            Button::new("btn_silicon_load_file")
                                .child(gpui::svg().path("file.svg").size_4().text_color(cx.theme().primary))
                                .child("Load File Source")
                                .secondary()
                                .w_full()
                                .on_click(cx.listener(|this, _, window, cx| {
                                    if let Some(file) = rfd::FileDialog::new().pick_file() {
                                        let ext = file.extension().and_then(|e| e.to_str()).unwrap_or("").to_string();
                                        let content = std::fs::read_to_string(&file).unwrap_or_default();
                                        let lang = match ext.as_str() {
                                            "rs" => "rust", "py" => "python", "go" => "go", "cpp" | "cxx" => "cpp", "c" => "c",
                                            "js" => "javascript", "ts" => "typescript", "html" => "html", "css" => "css", "json" => "json", "sh" => "bash",
                                            _ => "rust"
                                        }.to_string();

                                        this.code_render_input.update(cx, |input, cx| {
                                            input.set_value(content, window, cx);
                                        });

                                        this.app.code_render_language = lang;
                                        cx.notify();
                                    }
                                }))
                        )
                        .into_any_element()
}
