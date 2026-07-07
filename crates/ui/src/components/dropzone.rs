use crate::theme::Theme;
use gpui::*;

pub fn dropzone(theme: &Theme) -> impl IntoElement {
    div()
        .flex()
        .flex_col()
        .items_center()
        .justify_center()
        .gap_2()
        .py_8()
        .rounded_lg()
        .border_1()
        .border_dashed()
        .border_color(theme.border)
        .bg(theme.bg_sidebar)
        .child(div().text_size(px(24.)).text_color(theme.accent).child("🖼"))
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.text)
                .font_weight(FontWeight::MEDIUM)
                .child("Drop wallpaper or click to browse"),
        )
        .child(
            div()
                .text_size(px(10.))
                .text_color(theme.text_faint)
                .child("PNG, JPG, WEBP, AVIF - max 32MB"),
        )
}
