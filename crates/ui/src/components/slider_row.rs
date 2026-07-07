use crate::theme::Theme;
use gpui::*;

pub fn slider_row(theme: &Theme, label: &str, value: f32, max: f32) -> impl IntoElement {
    let pct = (value / max).clamp(0.0, 1.0);
    div()
        .flex()
        .flex_col()
        .gap_1p5()
        .child(
            div()
                .flex()
                .flex_row()
                .justify_between()
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.text)
                        .child(label.to_string()),
                )
                .child(
                    div()
                        .text_size(px(12.))
                        .text_color(theme.accent)
                        .child(format!("{:.2}", value)),
                ),
        )
        .child(
            div()
                .h(px(6.))
                .w_full()
                .rounded_full()
                .bg(theme.bg_sidebar)
                .child(
                    div()
                        .h_full()
                        .rounded_full()
                        .bg(theme.accent)
                        .w(relative(pct)),
                ),
        )
}
