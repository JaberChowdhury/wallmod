use gpui::*;

pub fn badge(text: &str, color: Rgba) -> impl IntoElement {
    div()
        .px_2()
        .py_0p5()
        .rounded_full()
        .bg(color.opacity(0.15))
        .text_color(color)
        .text_size(px(10.))
        .font_weight(FontWeight::BOLD)
        .child(text.to_string())
}
