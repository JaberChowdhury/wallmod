use crate::theme::Theme;
use gpui::*;

pub fn toggle_row(theme: &Theme, label: &str, on: bool) -> impl IntoElement {
    div()
        .flex()
        .flex_row()
        .items_center()
        .justify_between()
        .child(
            div()
                .text_size(px(12.))
                .text_color(theme.text)
                .child(label.to_string()),
        )
        .child(gpui_component::switch::Switch::new(label.to_string()).checked(on))
}
