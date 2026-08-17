use crate::ui::WallmodView;
use backend;
use gpui::*;
use gpui_component::{
    button::Button, h_flex, v_flex, ActiveTheme, Disableable, Selectable, Sizable, StyledExt,
};

pub fn render_bit_depth_selector(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let is_loading = view.app.state.is_loading();
    let bit_depth = view.app.global_bit_depth;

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
                            this.app.global_bit_depth = backend::types::BitDepthStyle::Bit32;
                            this.trigger_async_processing(cx, "Setting 32-bit color...");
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
                            this.app.global_bit_depth = backend::types::BitDepthStyle::Bit16;
                            this.trigger_async_processing(cx, "Applying 16-bit High Color...");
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
                            this.app.global_bit_depth = backend::types::BitDepthStyle::Bit8;
                            this.trigger_async_processing(cx, "Applying 8-bit VGA style...");
                        })),
                ),
        )
}
