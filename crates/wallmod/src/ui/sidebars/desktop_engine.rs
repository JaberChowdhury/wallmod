use crate::app::{WallpaperBackend, PRESET_NAMES, SWWW_TRANSITIONS, TARGET_DISPLAYS};
use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::menu::{DropdownMenu as _, PopupMenuItem};
use gpui_component::scroll::ScrollableElement;
use gpui_component::switch::*;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Selectable, Sizable, StyledExt};

pub fn render_desktop_engine(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let _sidebar_tab = view.app.sidebar_tab;
    let sub_tab = view.app.option_group_tab;
    let _selected_preset = view.app.selected_preset.clone();
    let _algo = view.app.algorithm;
    let _luma = view.app.preserve_luma;
    let _hald_lvl = view.app.hald_level;
    let _sync_a = view.app.sync_alacritty;
    let _sync_k = view.app.sync_kitty;
    let backend = view.app.wallpaper_backend;
    let transition = view.app.swww_transition.clone();
    let display = view.app.target_display.clone();
    let _blur_sigma = view.app.blur_sigma;
    let _dither = view.app.dither_enabled;
    let _psort = view.app.pixel_sort_enabled;
    let _seam_target = view.app.seam_carve_target;
    let _img_w = view.app.image_width;
    let _ps = view.app.photoshop_params;
    let daemon = view.app.daemon_enabled;
    let day_t = view.app.day_theme.clone();
    let night_t = view.app.night_theme.clone();
    let _current_theme = view.app.current_theme.clone();
    let _chaining_mode = view.app.chaining_mode;
    let _bit_depth = view.app.global_bit_depth;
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
                    Button::new("sub_eng_0")
                        .child(gpui::svg().path("panel-left.svg").size_4().text_color(
                            if sub_tab == 0 {
                                cx.theme().secondary
                            } else {
                                cx.theme().primary
                            },
                        ))
                        .child("Backend & Display")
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
                    Button::new("sub_eng_1")
                        .child(gpui::svg().path("calendar.svg").size_4().text_color(
                            if sub_tab == 1 {
                                cx.theme().secondary
                            } else {
                                cx.theme().primary
                            },
                        ))
                        .child("Transitions & Daemon")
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
                    div()
                        .text_sm()
                        .font_bold()
                        .child("Wallpaper Backend Engine"),
                )
                .child(
                    div()
                        .text_xs()
                        .text_color(cx.theme().muted_foreground)
                        .child(backend.description()),
                )
                .child(
                    v_flex()
                        .gap_1()
                        .children(WallpaperBackend::ALL.iter().map(|&b| {
                            let is_sel = backend == b;
                            Button::new(SharedString::from(format!("be_{}", b.code())))
                                .disabled(is_loading)
                                .label(b.to_string())
                                .child(
                                    gpui::svg()
                                        .path("settings.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .w_full()
                                .small()
                                .selected(is_sel)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.wallpaper_backend = b;
                                    cx.notify();
                                }))
                        })),
                )
                .child(
                    div()
                        .text_sm()
                        .font_bold()
                        .pt_2()
                        .child("Target Display Output"),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .flex_wrap()
                        .children(TARGET_DISPLAYS.iter().map(|&d| {
                            let is_sel = display == d;
                            let d_str = d.to_string();
                            Button::new(SharedString::from(format!("disp_{}", d)))
                                .disabled(is_loading)
                                .label(d)
                                .child(
                                    gpui::svg()
                                        .path("maximize.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .small()
                                .selected(is_sel)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.target_display = d_str.clone();
                                    cx.notify();
                                }))
                        })),
                )
        } else {
            v_flex()
                .gap_3()
                .w_full()
                .child(
                    div()
                        .text_sm()
                        .font_bold()
                        .child("Wayland Transition (swww)"),
                )
                .child(
                    h_flex()
                        .gap_1()
                        .flex_wrap()
                        .children(SWWW_TRANSITIONS.iter().map(|&t| {
                            let is_sel = transition == t;
                            let t_str = t.to_string();
                            Button::new(SharedString::from(format!("tr_{}", t)))
                                .disabled(is_loading)
                                .label(t)
                                .child(
                                    gpui::svg()
                                        .path("replace.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .small()
                                .selected(is_sel)
                                .cursor_pointer()
                                .on_click(cx.listener(move |this, _, _, cx| {
                                    this.app.swww_transition = t_str.clone();
                                    cx.notify();
                                }))
                        })),
                )
                .child(
                    h_flex()
                        .items_center()
                        .justify_between()
                        .pt_2()
                        .child(div().text_sm().child("Automated Scheduler Daemon"))
                        .child(
                            Switch::new("sw_daemon")
                                .disabled(is_loading)
                                .checked(daemon)
                                .cursor_pointer()
                                .on_click(cx.listener(|this, val: &bool, _, cx| {
                                    this.app.daemon_enabled = *val;
                                    cx.notify();
                                })),
                        ),
                )
                .child(if daemon {
                    v_flex()
                        .gap_2()
                        .p_3()
                        .border_1()
                        .border_color(cx.theme().border)
                        .rounded_lg()
                        .bg(cx.theme().secondary)
                        .child(div().text_xs().font_bold().child("Daytime Theme"))
                        .child(
                            Button::new("btn_day_dropdown")
                                .disabled(is_loading)
                                .label(format!("Day: {}", day_t))
                                .child(
                                    gpui::svg()
                                        .path("sun.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .w_full()
                                .small()
                                .outline()
                                .dropdown_menu({
                                    let ve = view_entity.clone();
                                    move |mut menu, window, _| {
                                        for &name in PRESET_NAMES.iter() {
                                            let n = name.to_string();
                                            let ve = ve.clone();
                                            menu = menu.item(PopupMenuItem::new(name).on_click(
                                                window.listener_for(&ve, move |this, _, _, cx| {
                                                    this.app.day_theme = n.clone();
                                                    cx.notify();
                                                }),
                                            ));
                                        }
                                        menu
                                    }
                                }),
                        )
                        .child(div().text_xs().font_bold().pt_1().child("Nighttime Theme"))
                        .child(
                            Button::new("btn_night_dropdown")
                                .disabled(is_loading)
                                .label(format!("Night: {}", night_t))
                                .child(
                                    gpui::svg()
                                        .path("moon.svg")
                                        .size_4()
                                        .text_color(cx.theme().primary),
                                )
                                .w_full()
                                .small()
                                .outline()
                                .dropdown_menu({
                                    let ve = view_entity.clone();
                                    move |mut menu, window, _| {
                                        for &name in PRESET_NAMES.iter() {
                                            let n = name.to_string();
                                            let ve = ve.clone();
                                            menu = menu.item(PopupMenuItem::new(name).on_click(
                                                window.listener_for(&ve, move |this, _, _, cx| {
                                                    this.app.night_theme = n.clone();
                                                    cx.notify();
                                                }),
                                            ));
                                        }
                                        menu
                                    }
                                }),
                        )
                } else {
                    v_flex()
                })
        })
        .child(
            Button::new("btn_apply_wp")
                .disabled(is_loading)
                .label("Apply to Desktop Now")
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
                .on_click(cx.listener(|this, _, _, _| {
                    if let Some(ref path) = this.app.preview_path {
                        let p = path.clone();
                        let trans = this.app.swww_transition.clone();
                        let disp = this.app.target_display.clone();
                        let be = this.app.wallpaper_backend.code();
                        drop(backend::runtime::spawn_blocking(move || {
                            if be == "feh" || be == "auto" {
                                std::process::Command::new("feh")
                                    .arg("--bg-fill")
                                    .arg(&p)
                                    .spawn()
                                    .ok();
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
        .into_any_element()
}
