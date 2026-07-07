use crate::theme::Theme;
use gpui::*;

pub fn stat_row(theme: &Theme, label: &str, value: String) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .px_3()
        .py_2()
        .rounded_md()
        .bg(theme.bg_elevated)
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.text_muted)
                .child(label.to_string()),
        )
        .child(
            div()
                .text_size(px(12.))
                .font_weight(FontWeight::SEMIBOLD)
                .text_color(theme.text)
                .child(value),
        )
}
