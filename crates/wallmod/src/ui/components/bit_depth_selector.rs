use crate::ui::WallmodView;
use backend;
use gpui_kit::*;
use gpui_kit_material::color::ColorRole;
use gpui_kit_material::components::{material_button, ButtonSize, ButtonVariant};
use gpui_kit_material::theme::color as mcolor;

#[inline]
fn h_flex() -> Div {
    div().flex().flex_row().items_center()
}

#[inline]
fn v_flex() -> Div {
    div().flex().flex_col()
}

pub fn render_bit_depth_selector(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let bit_depth = view.app.global_bit_depth;
    let primary = mcolor(ColorRole::PRIMARY);
    let outline_variant = mcolor(ColorRole::OUTLINE_VARIANT);

    v_flex()
        .gap_2()
        .pt_2()
        .border_t_1()
        .border_color(outline_variant)
        .child(
            div()
                .text_size(px(14.))
                .font_weight(FontWeight::BOLD)
                .child("Retro Bit-Depth & Style"),
        )
        .child(
            h_flex()
                .gap_1()
                .w_full()
                .child(bit_depth_btn(
                    "bd_32",
                    "monitor.svg",
                    "32-bit",
                    bit_depth == backend::types::BitDepthStyle::Bit32,
                    is_loading,
                    primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.global_bit_depth = backend::types::BitDepthStyle::Bit32;
                        this.trigger_async_processing(cx, "Setting 32-bit color...");
                    },
                ))
                .child(bit_depth_btn(
                    "bd_16",
                    "cpu.svg",
                    "16-bit",
                    bit_depth == backend::types::BitDepthStyle::Bit16,
                    is_loading,
                    primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.global_bit_depth = backend::types::BitDepthStyle::Bit16;
                        this.trigger_async_processing(cx, "Applying 16-bit High Color...");
                    },
                ))
                .child(bit_depth_btn(
                    "bd_8",
                    "layers.svg",
                    "8-bit",
                    bit_depth == backend::types::BitDepthStyle::Bit8,
                    is_loading,
                    primary,
                    cx,
                    |this, _, _, cx| {
                        this.app.global_bit_depth = backend::types::BitDepthStyle::Bit8;
                        this.trigger_async_processing(cx, "Applying 8-bit VGA style...");
                    },
                )),
        )
}

fn bit_depth_btn(
    id: impl Into<ElementId>,
    icon: &'static str,
    label: &'static str,
    selected: bool,
    disabled: bool,
    primary: Rgba,
    cx: &mut Context<WallmodView>,
    on_click: impl Fn(&mut WallmodView, &ClickEvent, &mut Window, &mut Context<WallmodView>) + 'static,
) -> impl IntoElement {
    material_button(id, ButtonVariant::Tonal)
        .disabled(disabled)
        .button_size(ButtonSize::Small)
        .toggle(true)
        .toggle_on_click(false)
        .selected(selected)
        .flex_1()
        .on_click(cx.listener(on_click))
        .child(
            h_flex()
                .gap_1()
                .items_center()
                .child(gpui_kit::svg().path(icon).size_4().text_color(primary))
                .child(label),
        )
}
