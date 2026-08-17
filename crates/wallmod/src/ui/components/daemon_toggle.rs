use crate::app::PRESET_NAMES;
use crate::ui::WallmodView;
use gpui::*;
use gpui_component::{
    button::Button,
    h_flex,
    menu::{DropdownMenu as _, PopupMenuItem},
    switch::Switch,
    v_flex, ActiveTheme, Disableable, Sizable, StyledExt,
};

pub fn render_daemon_toggle(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let daemon = view.app.daemon_enabled;
    let day_t = view.app.day_theme.clone();
    let night_t = view.app.night_theme.clone();
    let view_entity = cx.entity().clone();

    v_flex()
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
}
