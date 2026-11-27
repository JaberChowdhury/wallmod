use crate::app::PRESET_NAMES;
use crate::ui::WallmodView;
use gpui_kit::*;
use gpui_kit_material::color::ColorRole;
use gpui_kit_material::components::{material_button, ButtonSize, ButtonVariant, MaterialSwitch};
use gpui_kit_material::theme::color as mcolor;

#[inline]
fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

#[inline]
fn v_flex() -> Div {
    div().flex().flex_col()
}

pub fn render_daemon_toggle(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let daemon = view.app.daemon_enabled;
    let day_t = view.app.day_theme.clone();
    let night_t = view.app.night_theme.clone();
    let primary = mcolor(ColorRole::PRIMARY);
    let outline_variant = mcolor(ColorRole::OUTLINE_VARIANT);
    let surface_container = mcolor(ColorRole::SURFACE_CONTAINER);

    v_flex()
        .child(
            h_flex()
                .items_center()
                .justify_between()
                .pt_2()
                .child(div().text_size(px(14.)).child("Automated Scheduler Daemon"))
                .child(
                    MaterialSwitch::new("sw_daemon", "Automated Scheduler Daemon")
                        .show_label(false)
                        .disabled(is_loading)
                        .checked(daemon)
                        .on_change(cx.listener(|this, val: &bool, _, cx| {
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
                .border_color(outline_variant)
                .rounded_lg()
                .bg(surface_container)
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .child("Daytime Theme"),
                )
                .child(preset_picker(
                    "day",
                    &day_t,
                    is_loading,
                    primary,
                    cx,
                    |this, name, cx| {
                        this.app.day_theme = name;
                        cx.notify();
                    },
                ))
                .child(
                    div()
                        .text_size(px(12.))
                        .font_weight(FontWeight::BOLD)
                        .pt_1()
                        .child("Nighttime Theme"),
                )
                .child(preset_picker(
                    "night",
                    &night_t,
                    is_loading,
                    primary,
                    cx,
                    |this, name, cx| {
                        this.app.night_theme = name;
                        cx.notify();
                    },
                ))
                .into_any_element()
        } else {
            v_flex().into_any_element()
        })
}

fn preset_picker(
    prefix: &'static str,
    current: &str,
    disabled: bool,
    _primary: Rgba,
    cx: &mut Context<WallmodView>,
    on_pick: impl Fn(&mut WallmodView, String, &mut Context<WallmodView>) + 'static + Clone,
) -> impl IntoElement {
    let current = current.to_string();
    div()
        .flex()
        .flex_row()
        .flex_wrap()
        .gap_1()
        .w_full()
        .children(PRESET_NAMES.iter().map(move |&name| {
            let selected = name == current;
            let name_owned = name.to_string();
            let on_pick = on_pick.clone();
            let id = ElementId::Name(format!("{}_{}", prefix, name).into());
            material_button(id, if selected { ButtonVariant::Filled } else { ButtonVariant::Outlined })
                .disabled(disabled)
                .button_size(ButtonSize::Small)
                .selected(selected)
                .on_click(cx.listener(move |this, _, _, cx| {
                    on_pick(this, name_owned.clone(), cx);
                }))
                .child(div().text_size(px(11.)).child(name))
        }))
}
