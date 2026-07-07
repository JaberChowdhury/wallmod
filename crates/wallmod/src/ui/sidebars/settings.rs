use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::scroll::ScrollableElement;
use gpui_component::switch::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, StyledExt};

pub fn render_settings(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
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
    let view_entity = cx.entity().clone();

    let dither = view.app.dither_enabled;
    let level = view.app.hald_level;
    let ram_pct = view.app.sys_ram_percent;
    let fps = view.app.current_fps;
    let cpu_threads = view.app.sys_cpu_threads.clone();
    let show_float = view.app.show_floating_stats;
    let f_fps = view.app.float_show_fps;
    let f_ram = view.app.float_show_ram;
    let f_cpu = view.app.float_show_cpu;

    v_flex()
        .gap_4()
        .w_full()
        .flex_1()
        .overflow_y_scrollbar()
        .child(div().h_px().w_full().bg(cx.theme().border))
        .child(
            div()
                .text_sm()
                .font_bold()
                .child("System Performance Stats"),
        )
        .child(
            v_flex()
                .gap_3()
                .p_3()
                .border_1()
                .border_color(cx.theme().border)
                .rounded_lg()
                .bg(cx.theme().secondary)
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(div().text_xs().font_bold().child("RAM Usage"))
                        .child(
                            div()
                                .text_xs()
                                .font_bold()
                                .text_color(cx.theme().primary)
                                .child(format!("{:.1}%", ram_pct)),
                        ),
                )
                .child(
                    div()
                        .w_full()
                        .h(px(8.0))
                        .rounded_full()
                        .bg({
                            let mut b = cx.theme().background;
                            b.a = 1.0;
                            b
                        })
                        .overflow_hidden()
                        .child(
                            div()
                                .h_full()
                                .w(gpui::Length::Definite(gpui::DefiniteLength::Fraction(
                                    (ram_pct / 100.0).clamp(0.0, 1.0),
                                )))
                                .bg(cx.theme().primary),
                        ),
                )
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .pt_1()
                        .child(div().text_xs().font_bold().child("App Render FPS"))
                        .child(
                            div()
                                .text_xs()
                                .font_bold()
                                .text_color(gpui::rgb(0x22c55e))
                                .child(format!("{:.0} FPS", fps)),
                        ),
                )
                .child(
                    div()
                        .text_xs()
                        .font_bold()
                        .pt_1()
                        .child(format!("CPU Threads Load ({} Cores)", cpu_threads.len())),
                )
                .child(div().flex().flex_wrap().gap_1().w_full().children(
                    cpu_threads.iter().enumerate().map(|(idx, &load)| {
                        let color = if load > 80.0 {
                            gpui::rgb(0xef4444)
                        } else if load > 50.0 {
                            gpui::rgb(0xf59e0b)
                        } else {
                            gpui::rgb(0x22c55e)
                        };
                        div()
                            .w(px(58.0))
                            .h(px(24.0))
                            .flex()
                            .items_center()
                            .justify_center()
                            .rounded_md()
                            .bg({
                                let mut b = cx.theme().background;
                                b.a = 1.0;
                                b
                            })
                            .border_1()
                            .border_color(cx.theme().border)
                            .text_xs()
                            .text_color(color)
                            .child(format!("C{}:{:3.0}%", idx, load))
                    }),
                ))
                .child(div().h_px().w_full().bg(cx.theme().border))
                .child(
                    h_flex()
                        .justify_between()
                        .items_center()
                        .child(div().text_xs().font_bold().child("Floating Stats Overlay"))
                        .child(
                            Switch::new("sw_float_main")
                                .disabled(is_loading)
                                .checked(show_float)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, val: &bool, _, cx| {
                                    this.app.show_floating_stats = *val;
                                    cx.notify();
                                })),
                        ),
                )
                .child(if show_float {
                    v_flex()
                        .gap_2()
                        .pl_2()
                        .pt_1()
                        .border_l_2()
                        .border_color(cx.theme().primary)
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(div().text_xs().child("Show FPS in Overlay"))
                                .child(
                                    Switch::new("sw_float_fps")
                                        .disabled(is_loading)
                                        .checked(f_fps)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, val: &bool, _, cx| {
                                            this.app.float_show_fps = *val;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(div().text_xs().child("Show RAM in Overlay"))
                                .child(
                                    Switch::new("sw_float_ram")
                                        .disabled(is_loading)
                                        .checked(f_ram)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, val: &bool, _, cx| {
                                            this.app.float_show_ram = *val;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .child(
                            h_flex()
                                .justify_between()
                                .items_center()
                                .child(div().text_xs().child("Show CPU in Overlay"))
                                .child(
                                    Switch::new("sw_float_cpu")
                                        .disabled(is_loading)
                                        .checked(f_cpu)
                                        .cursor_pointer()
                                        .on_click(cx.listener(|this, val: &bool, _, cx| {
                                            this.app.float_show_cpu = *val;
                                            cx.notify();
                                        })),
                                ),
                        )
                        .into_any_element()
                } else {
                    div().into_any_element()
                }),
        )
        .child(div().h_px().w_full().bg(cx.theme().border))
        .child(div().text_sm().font_bold().child("Application Settings"))
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .child(div().text_sm().child("Enable Dithering"))
                .child(
                    Switch::new("sw_dither")
                        .disabled(is_loading)
                        .checked(dither)
                        .cursor_pointer()
                        .on_click(cx.listener(|this, val: &bool, _, cx| {
                            this.app.dither_enabled = *val;
                            cx.notify();
                        })),
                ),
        )
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .child(div().text_sm().child("HALD CLUT Level (Quality vs Speed)"))
                .child(
                    Button::new("btn_hald_level")
                        .label(format!("Level {}", level))
                        .dropdown_menu({
                            let ve = view_entity.clone();
                            move |mut menu, window, _| {
                                for l in [4, 8, 12, 16] {
                                    let ve = ve.clone();
                                    menu = menu.item(
                                        PopupMenuItem::new(format!("Level {}", l)).on_click(
                                            window.listener_for(&ve, move |this, _, _, cx| {
                                                this.app.hald_level = l;
                                                cx.notify();
                                            }),
                                        ),
                                    );
                                }
                                menu
                            }
                        }),
                ),
        )
        .child(
            Button::new("btn_clear_cache")
                .disabled(is_loading)
                .label("Clear Temp Files")
                .child(
                    gpui::svg()
                        .path("trash.svg")
                        .size_4()
                        .text_color(gpui::rgb(0xff5555)),
                )
                .w_full()
                .cursor_pointer()
                .on_click(cx.listener(|this, _, _, cx| {
                    this.app.state = crate::app::AppState::Notice("Cache cleared".to_string());
                    cx.notify();
                })),
        )
        .into_any_element()
}
