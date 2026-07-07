use crate::theme::Theme;
use gpui::*;

pub fn card(theme: &Theme) -> Div {
    div()
        .bg(theme.bg_elevated)
        .border_1()
        .border_color(theme.border)
        .rounded_xl()
}
