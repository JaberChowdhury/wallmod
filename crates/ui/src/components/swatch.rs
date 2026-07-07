use gpui::*;

pub fn swatch_chip(hex: &str, size: f32) -> impl IntoElement {
    let color = parse_hex(hex);
    div()
        .flex()
        .flex_col()
        .gap_1()
        .items_center()
        .child(div().size(px(size)).rounded_md().bg(color))
        .child(
            div()
                .text_size(px(9.))
                .font_family("monospace")
                .child(hex.to_string()),
        )
}

fn parse_hex(hex: &str) -> Rgba {
    let hex = hex.trim_start_matches('#');
    let v = u32::from_str_radix(hex, 16).unwrap_or(0);
    rgb(v)
}
