use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;

pub fn render(
    view: &mut WallmodView,
    _window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    crate::ui::gowall_tab::render_gowall_tab(view, cx)
}
