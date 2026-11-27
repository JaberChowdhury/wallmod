//! Centralized GPUI UI Presentation Layer.
//! Refactored into clean modular components following standard software engineering practices.

pub mod components;
pub mod header;
pub mod histogram;
pub mod sidebar;
pub mod swatches;
pub mod workspace;
pub mod theme_engine_panel;

use crate::app::WallmodApp;
use gpui_kit::prelude::*;
use gpui_kit::{
    div, px, rgb, AnyElement, Context, Div, Entity, FontWeight, IntoElement, Render, Styled,
    Subscription, Window,
};
use gpui_kit::base::{ColorPickerEvent, ColorPickerState};
use gpui_kit::base::input::{InputEvent, InputState, TextareaState};
use gpui_kit::base::slider::{SliderEvent, SliderState};
use gpui_kit_material::theme::color as mcolor;
use gpui_kit_material::color::ColorRole;

fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

fn v_flex() -> Div {
    div().flex().flex_col()
}

pub struct WallmodView {
    pub app: WallmodApp,
    pub blur_slider: Entity<SliderState>,
    pub brightness_slider: Entity<SliderState>,
    pub contrast_slider: Entity<SliderState>,
    pub saturation_slider: Entity<SliderState>,
    pub hue_slider: Entity<SliderState>,
    pub gradient_angle_slider: Entity<SliderState>,
    pub palette_r_slider: Entity<SliderState>,
    pub palette_g_slider: Entity<SliderState>,
    pub palette_b_slider: Entity<SliderState>,
    pub palette_hex_input: Entity<InputState>,
    pub code_render_input: Entity<TextareaState>,
    pub gradient_css_input: Entity<InputState>,
    pub code_render_window_title_input: Entity<InputState>,
    pub code_render_window_blur_slider: Entity<SliderState>,
    pub code_render_window_opacity_slider: Entity<SliderState>,
    pub gradient_stop_color_pickers: Vec<Entity<gpui_kit::base::ColorPickerState>>,
    pub gradient_stop_pos_inputs: Vec<Entity<InputState>>,
    pub bg_color_picker: Entity<gpui_kit::base::ColorPickerState>,
    pub bg_gradient_c1_picker: Entity<gpui_kit::base::ColorPickerState>,
    pub bg_gradient_c2_picker: Entity<gpui_kit::base::ColorPickerState>,
    pub custom_palette_color_picker: Entity<gpui_kit::base::ColorPickerState>,
    pub shader_inputs: std::collections::HashMap<usize, [Entity<InputState>; 4]>,
    pub subscriptions: Vec<Subscription>,
}

impl WallmodView {
    pub fn new(window: &mut gpui_kit::Window, cx: &mut Context<Self>) -> Self {
        let blur_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(50.0)
                .step(0.5)
                .default_value(0.0)
        });
        let brightness_slider = cx.new(|_| {
            SliderState::new()
                .min(-100.0)
                .max(100.0)
                .step(1.0)
                .default_value(0.0)
        });
        let contrast_slider = cx.new(|_| {
            SliderState::new()
                .min(-100.0)
                .max(100.0)
                .step(1.0)
                .default_value(0.0)
        });
        let saturation_slider = cx.new(|_| {
            SliderState::new()
                .min(-1.0)
                .max(1.0)
                .step(0.05)
                .default_value(0.0)
        });
        let hue_slider = cx.new(|_| {
            SliderState::new()
                .min(-180.0)
                .max(180.0)
                .step(1.0)
                .default_value(0.0)
        });

        let gradient_angle_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(360.0)
                .step(1.0)
                .default_value(45.0)
        });

        let mut subscriptions = Vec::new();

        subscriptions.push(cx.subscribe(
            &blur_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(val) => {
                    this.app.blur_sigma = val.start();
                    cx.notify();
                },
                SliderEvent::Release(val) => {
                    this.app.blur_sigma = val.start();
                    this.trigger_async_processing(cx, "Applying blur...");
                },
            },
        ));

        subscriptions.push(
            cx.subscribe(
                &brightness_slider,
                |this, _, event: &SliderEvent, cx| match event {
                    SliderEvent::Change(val) => {
                        this.app.photoshop_params.brightness = val.start() as i32;
                        cx.notify();
                    },
                    SliderEvent::Release(val) => {
                        this.app.photoshop_params.brightness = val.start() as i32;
                        this.trigger_async_processing(cx, "Adjusting brightness...");
                    },
                },
            ),
        );

        subscriptions.push(
            cx.subscribe(
                &contrast_slider,
                |this, _, event: &SliderEvent, cx| match event {
                    SliderEvent::Change(val) => {
                        this.app.photoshop_params.contrast = val.start();
                        cx.notify();
                    },
                    SliderEvent::Release(val) => {
                        this.app.photoshop_params.contrast = val.start();
                        this.trigger_async_processing(cx, "Adjusting contrast...");
                    },
                },
            ),
        );

        subscriptions.push(
            cx.subscribe(
                &saturation_slider,
                |this, _, event: &SliderEvent, cx| match event {
                    SliderEvent::Change(val) => {
                        this.app.photoshop_params.saturation = val.start();
                        cx.notify();
                    },
                    SliderEvent::Release(val) => {
                        this.app.photoshop_params.saturation = val.start();
                        this.trigger_async_processing(cx, "Adjusting saturation...");
                    },
                },
            ),
        );

        subscriptions.push(cx.subscribe(
            &hue_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(val) => {
                    this.app.photoshop_params.hue = val.start() as i32;
                    cx.notify();
                },
                SliderEvent::Release(val) => {
                    this.app.photoshop_params.hue = val.start() as i32;
                    this.trigger_async_processing(cx, "Shifting hue...");
                },
            },
        ));

        subscriptions.push(cx.subscribe(
            &gradient_angle_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(val) => {
                    this.app.code_render_advanced_gradient.angle = val.start();
                    cx.notify();
                },
                SliderEvent::Release(val) => {
                    this.app.code_render_advanced_gradient.angle = val.start();
                    cx.notify();
                },
            },
        ));

        let palette_r_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(255.0)
                .step(1.0)
                .default_value(128.0)
        });
        let palette_g_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(255.0)
                .step(1.0)
                .default_value(128.0)
        });
        let palette_b_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(255.0)
                .step(1.0)
                .default_value(128.0)
        });

        subscriptions.push(
            cx.subscribe(&palette_r_slider, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    if let Some(idx) = this.app.ui.selected_color_idx {
                        if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) =
                            this.app.current_theme
                        {
                            if let Some(c) = colors.get_mut(idx) {
                                c[0] = val.start() as u8;
                            }
                        }
                    }
                    this.app.ui.needs_hex_sync = true;
                    cx.notify();
                }
            }),
        );
        subscriptions.push(
            cx.subscribe(&palette_g_slider, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    if let Some(idx) = this.app.ui.selected_color_idx {
                        if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) =
                            this.app.current_theme
                        {
                            if let Some(c) = colors.get_mut(idx) {
                                c[1] = val.start() as u8;
                            }
                        }
                    }
                    this.app.ui.needs_hex_sync = true;
                    cx.notify();
                }
            }),
        );
        subscriptions.push(
            cx.subscribe(&palette_b_slider, |this, _, event: &SliderEvent, cx| {
                if let SliderEvent::Change(val) = event {
                    if let Some(idx) = this.app.ui.selected_color_idx {
                        if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) =
                            this.app.current_theme
                        {
                            if let Some(c) = colors.get_mut(idx) {
                                c[2] = val.start() as u8;
                            }
                        }
                    }
                    this.app.ui.needs_hex_sync = true;
                    cx.notify();
                }
            }),
        );

        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_secs(60))
                .await;
            let _ = this.update(cx, |view, cx| {
                if view.app.daemon_enabled && view.app.check_daemon_tick() {
                    view.trigger_async_processing(cx, "Automated time-of-day theme shift...");
                }
            });
        })
        .detach();

        cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(500))
                .await;
            let _ = this.update(cx, |view, cx| {
                view.app.update_system_stats();
                if view.app.ui.sidebar_tab == crate::app::state::SidebarTab::Settings {
                    cx.notify();
                }
            });
        })
        .detach();

        let palette_hex_input = cx
            .new(|cx| InputState::new(window, cx).default_value("#1A1A1A"));

        subscriptions.push(cx.subscribe(
            &palette_hex_input,
            |this, _, event: &InputEvent, cx| {
                if let InputEvent::Change = event {
                    let text = this.palette_hex_input.read(cx).text().to_string();
                    if text.len() == 7 && text.starts_with('#') {
                        if let (Ok(r), Ok(g), Ok(b)) = (
                            u8::from_str_radix(&text[1..3], 16),
                            u8::from_str_radix(&text[3..5], 16),
                            u8::from_str_radix(&text[5..7], 16),
                        ) {
                            if let Some(idx) = this.app.ui.selected_color_idx {
                                if let crate::app::state::ThemeSource::CustomPalette(
                                    _,
                                    ref mut colors,
                                ) = this.app.current_theme
                                {
                                    if let Some(c) = colors.get_mut(idx) {
                                        c[0] = r;
                                        c[1] = g;
                                        c[2] = b;
                                    }
                                }
                            }
                            this.app.ui.needs_slider_sync = true;
                        }
                    }
                    cx.notify();
                }
            },
        ));

        let code_render_input = cx.new(|cx| {
            TextareaState::new(window, cx)
                .placeholder("Enter code here or select a file...")
        });

        let gradient_css_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("e.g. linear-gradient(90deg, #ff0000 0%, #00ff00 100%)")
        });
        let code_render_window_title_input = cx.new(|cx| {
            InputState::new(window, cx)
                .placeholder("Window title (default: Language)")
        });
        let code_render_window_blur_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(50.0)
        });

        let code_render_window_opacity_slider = cx.new(|_| {
            SliderState::new()
                .min(0.0)
                .max(100.0)
                .step(1.0)
                .default_value(50.0)
        });

        subscriptions.push(cx.subscribe(
            &code_render_window_blur_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(val) => {
                    this.app.code_render_window_blur = val.start();
                    cx.notify();
                },
                SliderEvent::Release(val) => {
                    this.app.code_render_window_blur = val.start();
                    this.trigger_code_render(cx, false);
                },
            },
        ));

        subscriptions.push(cx.subscribe(
            &code_render_window_opacity_slider,
            |this, _, event: &SliderEvent, cx| match event {
                SliderEvent::Change(val) => {
                    this.app.code_render_window_opacity = val.start();
                    cx.notify();
                },
                SliderEvent::Release(val) => {
                    this.app.code_render_window_opacity = val.start();
                    this.trigger_code_render(cx, false);
                },
            },
        ));

        subscriptions.push(cx.subscribe(
            &code_render_input,
            |_this, _, event: &InputEvent, _cx| {
                if let InputEvent::Change = event {
                    // Live preview disabled per user request
                }
            },
        ));

        let bg_color_picker =
            cx.new(|cx| ColorPickerState::new(window, cx));
        subscriptions.push(cx.subscribe(&bg_color_picker, |this, _, ev, cx| {
            let ColorPickerEvent::Change(hsla) = ev;
            if let Some(color) = hsla {
                let rgba = gpui_kit::Rgba::from(*color);
                let r = (rgba.r * 255.0) as u8;
                let g = (rgba.g * 255.0) as u8;
                let b = (rgba.b * 255.0) as u8;
                let a = (rgba.a * 255.0) as u8;
                if a == 255 {
                    this.app.code_render_bg_color = format!("#{r:02x}{g:02x}{b:02x}");
                } else {
                    this.app.code_render_bg_color = format!("#{r:02x}{g:02x}{b:02x}{a:02x}");
                }
                cx.notify();
            }
        }));

        let bg_gradient_c1_picker =
            cx.new(|cx| ColorPickerState::new(window, cx));
        subscriptions.push(cx.subscribe(&bg_gradient_c1_picker, |this, _, ev, cx| {
            let ColorPickerEvent::Change(hsla) = ev;
            if let Some(color) = hsla {
                let rgba = gpui_kit::Rgba::from(*color);
                let r = (rgba.r * 255.0) as u8;
                let g = (rgba.g * 255.0) as u8;
                let b = (rgba.b * 255.0) as u8;
                let a = (rgba.a * 255.0) as u8;
                let hex = if a == 255 {
                    format!("#{r:02x}{g:02x}{b:02x}")
                } else {
                    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
                };
                this.app.code_render_bg_grad_c1 = hex;
                this.app.code_render_bg_color = format!(
                    "gradient:{},{}",
                    this.app.code_render_bg_grad_c1, this.app.code_render_bg_grad_c2
                );
                this.trigger_code_render(cx, true);
                cx.notify();
            }
        }));

        let bg_gradient_c2_picker =
            cx.new(|cx| ColorPickerState::new(window, cx));
        subscriptions.push(cx.subscribe(&bg_gradient_c2_picker, |this, _, ev, cx| {
            let ColorPickerEvent::Change(hsla) = ev;
            if let Some(color) = hsla {
                let rgba = gpui_kit::Rgba::from(*color);
                let r = (rgba.r * 255.0) as u8;
                let g = (rgba.g * 255.0) as u8;
                let b = (rgba.b * 255.0) as u8;
                let a = (rgba.a * 255.0) as u8;
                let hex = if a == 255 {
                    format!("#{r:02x}{g:02x}{b:02x}")
                } else {
                    format!("#{r:02x}{g:02x}{b:02x}{a:02x}")
                };
                this.app.code_render_bg_grad_c2 = hex;
                this.app.code_render_bg_color = format!(
                    "gradient:{},{}",
                    this.app.code_render_bg_grad_c1, this.app.code_render_bg_grad_c2
                );
                this.trigger_code_render(cx, true);
                cx.notify();
            }
        }));

        let custom_palette_color_picker =
            cx.new(|cx| ColorPickerState::new(window, cx));
        subscriptions.push(
            cx.subscribe(&custom_palette_color_picker, |this, _, ev, cx| {
                let ColorPickerEvent::Change(hsla) = ev;
                if let Some(color) = hsla {
                    let rgba = gpui_kit::Rgba::from(*color);
                    if let Some(idx) = this.app.ui.selected_color_idx {
                        if let crate::app::state::ThemeSource::CustomPalette(_, ref mut colors) =
                            this.app.current_theme
                        {
                            if let Some(c) = colors.get_mut(idx) {
                                c[0] = (rgba.r * 255.0) as u8;
                                c[1] = (rgba.g * 255.0) as u8;
                                c[2] = (rgba.b * 255.0) as u8;
                            }
                        }
                    }
                    cx.notify();
                }
            }),
        );

        Self {
            app: WallmodApp::new(),
            blur_slider,
            brightness_slider,
            contrast_slider,
            saturation_slider,
            hue_slider,
            gradient_angle_slider,
            palette_r_slider,
            palette_g_slider,
            palette_b_slider,
            palette_hex_input,
            code_render_input,
            gradient_css_input,
            code_render_window_title_input,
            code_render_window_blur_slider,
            code_render_window_opacity_slider,
            gradient_stop_color_pickers: Vec::new(),
            gradient_stop_pos_inputs: Vec::new(),
            bg_color_picker,
            bg_gradient_c1_picker,
            bg_gradient_c2_picker,
            custom_palette_color_picker,
            shader_inputs: std::collections::HashMap::new(),
            subscriptions,
        }
    }

    pub fn trigger_node_processing(&mut self, cx: &mut Context<Self>, msg: &str) {
        if self.app.auto_apply_nodes {
            self.trigger_async_processing(cx, msg);
        } else {
            self.app.state = crate::app::AppState::Notice(
                "Pipeline modified (Manual Trigger Mode). Click '▶ Apply Pipeline' to render."
                    .to_string(),
            );
            cx.notify();
        }
    }

    pub fn copy_palette_to_clipboard(&mut self, cx: &mut Context<Self>, format: &str) {
        let shades = self.app.current_theme.get_shades();
        if shades.is_empty() {
            self.app.state =
                crate::app::AppState::Notice("No palette shades available to copy.".to_string());
            cx.notify();
            return;
        }
        let hex_shades: Vec<String> = shades
            .iter()
            .map(|rgb| format!("#{:02x}{:02x}{:02x}", rgb[0], rgb[1], rgb[2]))
            .collect();
        let formatted = match format {
            "json" => format!(
                "[\n  {}\n]",
                hex_shades
                    .iter()
                    .map(|s| format!("\"{}\"", s))
                    .collect::<Vec<_>>()
                    .join(",\n  ")
            ),
            "object" => {
                let entries: Vec<String> = hex_shades
                    .iter()
                    .enumerate()
                    .map(|(i, s)| format!("  \"color_{}\": \"{}\"", i + 1, s))
                    .collect();
                format!("{{\n{}\n}}", entries.join(",\n"))
            },
            _ => hex_shades.join(", "),
        };
        cx.write_to_clipboard(gpui_kit::ClipboardItem::new_string(formatted.clone()));
        self.app.state = crate::app::AppState::Notice(format!(
            "Copied {} format to clipboard!",
            format.to_uppercase()
        ));
        cx.notify();
    }

    pub fn trigger_async_processing(&mut self, cx: &mut Context<Self>, msg: &str) {
        self.app.state = crate::app::AppState::Loading(0.5, msg.to_string());
        cx.notify();

        let _base_image_dyn = self.app.base_image_dyn.clone();
        let current_theme = self.app.current_theme.clone();
        let photoshop_params = self.app.photoshop_params;
        let blur_sigma = self.app.blur_sigma;
        let dither_enabled = self.app.dither_enabled;
        let seam_carve_target = self.app.seam_carve_target;
        let pixel_sort_enabled = self.app.pixel_sort_enabled;
        let theme_chain = self.app.theme_chain.clone();
        let chaining_mode = self.app.chaining_mode;
        let global_bit_depth = self.app.global_bit_depth;
        let base_image_dyn = match self.app.base_image_dyn.clone() {
            Some(img) => img,
            None => {
                self.app.state = crate::app::AppState::Idle;
                cx.notify();
                return;
            },
        };
        let algorithm = self.app.algorithm;
        let preserve_luma = self.app.preserve_luma;
        let hald_level = self.app.hald_level;

        let is_done = std::sync::Arc::new(std::sync::atomic::AtomicBool::new(false));
        let is_done_bg = is_done.clone();
        let is_done_ui = is_done.clone();
        let status_tracker = std::sync::Arc::new(std::sync::Mutex::new(None::<String>));
        let status_tracker_bg = status_tracker.clone();
        let status_tracker_ui = status_tracker.clone();

        cx.spawn(async move |this_view, cx| {
            while !is_done_ui.load(std::sync::atomic::Ordering::Relaxed) {
                cx.background_executor()
                    .timer(std::time::Duration::from_millis(50))
                    .await;
                if let Ok(lock) = status_tracker_ui.lock() {
                    if let Some(msg) = lock.clone() {
                        let _ = this_view.update(cx, |view: &mut WallmodView, cx| {
                            view.app.ui.processing_status = Some(msg);
                            cx.notify();
                        });
                    }
                }
            }
        })
        .detach();

        let on_progress = Box::new(move |msg: String| {
            if let Ok(mut lock) = status_tracker_bg.lock() {
                *lock = Some(msg);
            }
        }) as Box<dyn Fn(String) + Send>;

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(100))
                .await;

            let result = cx
                .background_executor()
                .spawn(async move {
                    let res = crate::app::WallmodApp::process_image_sync(
                        Some(base_image_dyn.clone()),
                        current_theme,
                        photoshop_params,
                        blur_sigma,
                        dither_enabled,
                        seam_carve_target,
                        pixel_sort_enabled,
                        theme_chain,
                        chaining_mode,
                        global_bit_depth,
                        algorithm,
                        preserve_luma,
                        hald_level,
                        Some(on_progress),
                    );
                    is_done_bg.store(true, std::sync::atomic::Ordering::Relaxed);
                    res
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(Some((processed_dyn, temp_path, histogram, wcag_contrast))) => {
                        view.app
                            .update_preview(processed_dyn, temp_path, histogram, wcag_contrast);
                        view.app.ui.processing_status = None;
                    },
                    Ok(None) => {
                        view.app.state = crate::app::AppState::Idle;
                        view.app.ui.processing_status = None;
                    },
                    Err(err) => {
                        eprintln!("Processing error: {}", err);
                        view.app.state = crate::app::AppState::Error(err);
                        view.app.ui.processing_status = None;
                    },
                }
                cx.notify();
            });
        })
        .detach();
    }

    pub fn trigger_async_extraction(&mut self, cx: &mut Context<Self>) {
        if self.app.base_image_dyn.is_none() {
            return;
        }
        self.app.state =
            crate::app::AppState::Loading(0.5, "Extracting dominant colors...".to_string());
        cx.notify();

        let base_image_dyn = self.app.base_image_dyn.clone().unwrap();
        let algorithm = self.app.algorithm;

        cx.spawn(async move |this, cx| {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(100))
                .await;

            let result = cx
                .background_executor()
                .spawn(async move {
                    crate::modules::extractor::extract_dominant_colors(
                        &base_image_dyn,
                        8,
                        algorithm as usize,
                    )
                })
                .await;

            let _ = this.update(cx, |view, cx| {
                match result {
                    Ok(colors) => {
                        view.app.extracted_colors = Some(colors);
                        view.app.state = crate::app::AppState::Idle;
                    },
                    Err(err) => {
                        eprintln!("Extraction error: {}", err);
                        view.app.state = crate::app::AppState::Error(err);
                    },
                }
                cx.notify();
            });
        })
        .detach();
    }
}

fn render_floating_tracker(
    app: &crate::app::WallmodApp,
    _cx: &mut Context<WallmodView>,
) -> AnyElement {
    let (status_text, is_idle) = match &app.ui.processing_status {
        Some(msg) => (msg.clone(), false),
        None => {
            if matches!(
                app.state,
                crate::app::AppState::Idle | crate::app::AppState::PreviewReady(_)
            ) {
                ("Idle".to_string(), true)
            } else {
                ("Processing...".to_string(), false)
            }
        },
    };

    let bg_color: gpui_kit::Rgba = if is_idle {
        gpui_kit::rgba(0x4d9900e6)
    } else {
        mcolor(ColorRole::SURFACE_CONTAINER)
    };
    div()
        .absolute()
        .bottom(px(16.0))
        .right(px(16.0))
        .w(px(250.0))
        .p_4()
        .rounded_xl()
        .bg(bg_color)
        .border_1()
        .border_color(mcolor(ColorRole::OUTLINE_VARIANT))
        .shadow_lg()
        .child(
            v_flex()
                .gap_2()
                .items_center()
                .child(div().text_sm().font_weight(FontWeight::BOLD).child(if is_idle {
                    "Pipeline Ready"
                } else {
                    "Pipeline Running"
                }))
                .child(
                    div()
                        .text_xs()
                        .text_color(if is_idle {
                            gpui_kit::rgba(0x000000ff)
                        } else {
                            mcolor(ColorRole::ON_SURFACE_VARIANT)
                        })
                        .child(status_text),
                ),
        )
        .into_any_element()
}

fn render_floating_stats(
    app: &crate::app::WallmodApp,
    _cx: &mut Context<WallmodView>,
) -> AnyElement {
    let avg_cpu = if app.sys_cpu_threads.is_empty() {
        0.0
    } else {
        app.sys_cpu_threads.iter().sum::<f32>() / app.sys_cpu_threads.len() as f32
    };

    let mut items = Vec::new();
    if app.ui.float_show_fps {
        items.push(
            h_flex()
                .justify_between()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(mcolor(ColorRole::ON_SURFACE_VARIANT))
                        .child("FPS"),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(rgb(0x22c55e))
                        .child(format!("{:.0}", app.current_fps)),
                )
                .into_any_element(),
        );
    }
    if app.ui.float_show_ram {
        items.push(
            h_flex()
                .justify_between()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(mcolor(ColorRole::ON_SURFACE_VARIANT))
                        .child("RAM"),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(mcolor(ColorRole::PRIMARY))
                        .child(format!("{:.1}%", app.sys_ram_percent)),
                )
                .into_any_element(),
        );
    }
    if app.ui.float_show_cpu {
        items.push(
            h_flex()
                .justify_between()
                .gap_4()
                .items_center()
                .child(
                    div()
                        .text_xs()
                        .text_color(mcolor(ColorRole::ON_SURFACE_VARIANT))
                        .child("CPU (Avg)"),
                )
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(mcolor(ColorRole::PRIMARY))
                        .child(format!("{:.0}%", avg_cpu)),
                )
                .into_any_element(),
        );
    }
    if items.is_empty() {
        items.push(
            div()
                .text_xs()
                .text_color(mcolor(ColorRole::ON_SURFACE_VARIANT))
                .child("No stats enabled")
                .into_any_element(),
        );
    }

    div()
        .absolute()
        .bottom_6()
        .right_6()
        .p_3()
        .gap_2()
        .flex()
        .flex_col()
        .min_w(px(130.0))
        .rounded_xl()
        .bg(mcolor(ColorRole::SURFACE_CONTAINER).opacity(0.80))
        .border_1()
        .border_color(mcolor(ColorRole::OUTLINE_VARIANT).opacity(0.4))
        .shadow_2xl()
        .child(
            h_flex()
                .justify_between()
                .items_center()
                .pb_1()
                .border_b_1()
                .border_color(mcolor(ColorRole::OUTLINE_VARIANT).opacity(0.5))
                .child(
                    div()
                        .text_xs()
                        .font_weight(FontWeight::BOLD)
                        .text_color(mcolor(ColorRole::ON_SURFACE))
                        .child("SYSTEM STATS"),
                )
                .child(
                    gpui_kit::svg()
                        .path("monitor.svg")
                        .size_3()
                        .text_color(mcolor(ColorRole::PRIMARY)),
                ),
        )
        .children(items)
        .into_any_element()
}

impl Render for WallmodView {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        self.app.record_frame();
        let hide_sidebar = matches!(
            self.app.ui.sidebar_tab,
            crate::app::SidebarTab::ThemeAlbum
                | crate::app::SidebarTab::ThemeEngine
                | crate::app::SidebarTab::FavoriteColors
        );
        div()
            .size_full()
            .relative()
            .child(
                v_flex()
                    .size_full()
                    .bg(mcolor(ColorRole::SURFACE))
                    .text_color(mcolor(ColorRole::ON_SURFACE))
                    .child(header::render_header(self, cx))
                    .child(
                        h_flex()
                            .flex_1()
                            .w_full()
                            .overflow_hidden()
                            .when(!hide_sidebar, |this| this.child(sidebar::render_sidebar(self, cx)))
                            .child(workspace::render_workspace(self, window, cx)),
                    ),
            )
            .children(if self.app.ui.show_floating_stats {
                Some(render_floating_stats(&self.app, cx))
            } else {
                None
            })
            .children(if self.app.ui.show_progress_panel {
                Some(render_floating_tracker(&self.app, cx))
            } else {
                None
            })
    }
}

impl WallmodView {
    pub fn trigger_code_render(&mut self, cx: &mut Context<Self>, silent: bool) {
        let code_text = self.code_render_input.read(cx).text().to_string();
        if code_text.trim().is_empty() {
            if !silent {
                self.app.state = crate::app::AppState::Notice("Code is empty.".to_string());
                cx.notify();
            }
            return;
        }

        let lang = self.app.code_render_language.clone();
        let theme = self.app.code_render_theme.clone();
        let bg_color = self.app.code_render_bg_color.clone();
        let pad_horiz = self.app.code_render_pad_horiz;
        let pad_vert = self.app.code_render_pad_vert;
        let radius = self.app.code_render_corner_radius;
        let font = self.app.code_render_font.clone();
        let favorites = self.app.favorite_colors.clone();
        let line_number = self.app.code_render_line_number;
        let line_offset = self.app.code_render_line_offset;
        let line_pad = self.app.code_render_line_pad;
        let window_controls = self.app.code_render_window_controls;
        let window_controls_right = self.app.code_render_window_controls_right;
        let window_title = self.app.code_render_window_title.clone();
        let window_blur = self.app.code_render_window_blur;
        let window_opacity = self.app.code_render_window_opacity;
        let tab_width = self.app.code_render_tab_width;
        let shadow_color = self.app.code_render_shadow_color.clone();
        let blur_radius = self.app.code_render_blur_radius;
        let shadow_offset_x = self.app.code_render_shadow_offset_x;
        let shadow_offset_y = self.app.code_render_shadow_offset_y;
        let editor_bg_style = self.app.code_render_editor_bg_style.clone();

        if !silent {
            self.app.state = crate::app::AppState::Loading(0.0, "Rendering Code...".to_string());
            cx.notify();
        }

        let (tx, rx) = std::sync::mpsc::channel::<Result<std::path::PathBuf, String>>();
        std::thread::spawn(move || {
            let res = crate::render::render_code_to_image(
                &code_text,
                &lang,
                &theme,
                &bg_color,
                pad_horiz,
                pad_vert,
                radius,
                &font,
                &favorites,
                line_number,
                line_offset,
                line_pad,
                window_controls,
                window_controls_right,
                &window_title,
                window_blur,
                window_opacity,
                tab_width,
                &shadow_color,
                blur_radius,
                shadow_offset_x,
                shadow_offset_y,
                &editor_bg_style,
            );
            let _ = tx.send(res);
        });

        let task = cx.spawn(async move |this, cx| loop {
            cx.background_executor()
                .timer(std::time::Duration::from_millis(50))
                .await;
            match rx.try_recv() {
                Ok(Ok(path)) => {
                    let _ = cx.update(|cx| {
                        this.update(cx, |view, cx| {
                            view.app.code_render_preview = Some(path);
                            if !silent {
                                view.app.state = crate::app::AppState::Idle;
                            }
                            cx.notify();
                        })
                    });
                    break;
                },
                Ok(Err(msg)) => {
                    let _ = cx.update(|cx| {
                        this.update(cx, |view, cx| {
                            if !silent {
                                view.app.state = crate::app::AppState::Notice(msg);
                            }
                            cx.notify();
                        })
                    });
                    break;
                },
                Err(std::sync::mpsc::TryRecvError::Empty) => continue,
                Err(_) => break,
            }
        });
        task.detach();
    }

    pub fn open_image_from_path(&mut self, path: std::path::PathBuf, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            let path_clone = path.clone();
            let res = backend::runtime::spawn_blocking(move || {
                crate::app::helpers::open_image(&path_clone)
            })
            .await;
            match res {
                Ok(Ok(dyn_img)) => {
                    let _ = this.update(cx, |view, cx| {
                        view.app.on_image_selected(path, dyn_img);
                        view.trigger_async_processing(cx, "Applying theme...");
                    });
                },
                Ok(Err(e)) => {
                    let _ = this.update(cx, |view, _cx| {
                        view.app.state =
                            crate::app::AppState::Error(format!("Failed to decode image: {}", e));
                    });
                },
                Err(e) => {
                    let _ = this.update(cx, |view, _cx| {
                        view.app.state =
                            crate::app::AppState::Error(format!("Thread panicked: {}", e));
                    });
                },
            }
        })
        .detach();
    }

    pub fn open_image_dialog(&mut self, cx: &mut Context<Self>) {
        cx.spawn(async move |this, cx| {
            if let Some(file) = rfd::AsyncFileDialog::new()
                .add_filter(
                    "Image",
                    &[
                        "png", "jpg", "jpeg", "webp", "avif", "bmp", "tiff", "tga", "gif", "ico",
                        "hdr", "exr", "qoi", "pnm",
                    ],
                )
                .pick_file()
                .await
            {
                let path = file.path().to_path_buf();
                let _ = this.update(cx, |view, cx| {
                    view.open_image_from_path(path, cx);
                });
            }
        })
        .detach();
    }
}
