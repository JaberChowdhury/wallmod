use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;

pub fn render_favorites(
    _view: &mut WallmodView,
    _cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    div().child("Favorite Colors")
}
