use crate::app::state::WorkspaceView;
use crate::app::WallmodApp;
use crate::ui::WallmodView;
use gpui::prelude::*;
use gpui::*;
use gpui_component::button::*;
use gpui_component::scroll::ScrollableElement;
use gpui_component::{h_flex, v_flex, ActiveTheme, Disableable, Sizable, StyledExt};

pub fn render(
    view: &mut WallmodView,
    _window: &mut Window,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    let selected_album = view.app.selected_album.clone();
    let album_images = view.app.album_images.clone();
    let albums = view.app.albums.clone();

    let _split_ratio = view.app.split_diff_ratio;
    let _base_path = view.app.base_image_path.clone();
    let _preview_path = view.app.preview_path.clone();
    let is_loading = matches!(view.app.state, crate::app::AppState::Loading(_, _));
    let _hist_data = view.app.histogram_data.clone();
    let _img_name = view.app.image_filename.clone();
    let _img_w = view.app.image_width;
    let _img_h = view.app.image_height;
    let _wcag = view.app.wcag_contrast;
    let _current_theme = view.app.current_theme.clone();
    let _workspace_view = view.app.workspace_view;

    v_flex().gap_4().size_full()
                                .child(
                                    h_flex().justify_between().items_center()
                                        .child(
                                            if let Some(ref sel) = selected_album {
                                                h_flex().gap_2().items_center()
                                                    .child(Button::new("btn_back_alb").disabled(is_loading).child(gpui::svg().path("arrow-left.svg").size_4().text_color(cx.theme().primary)).child("Back to Albums").small().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                                        this.app.selected_album = None;
                                                        this.app.album_images.clear();
                                                        cx.notify();
                                                    })))
                                                    .child(div().text_lg().font_bold().child(format!("Album: {}", sel.file_name().and_then(|n| n.to_str()).unwrap_or("Folder"))))
                                            } else {
                                                h_flex().child(div().text_lg().font_bold().child("System Wallpaper Albums"))
                                            }
                                        )
                                        .child(Button::new("btn_scan_gal").disabled(is_loading).child(gpui::svg().path("search.svg").size_4().text_color(cx.theme().primary)).child("Scan System Gallery").primary().cursor_pointer().on_click(cx.listener(|this, _, _, cx| {
                                            this.app.albums = WallmodApp::scan_system_gallery();
                                            this.app.selected_album = None;
                                            cx.notify();
                                        })))
                                )
                                .child(
                                    if selected_album.is_some() {
                                        if album_images.is_empty() {
                                            div().p_8().text_center().text_color(cx.theme().muted_foreground).child("No images found in this album folder.").into_any_element()
                                        } else {
                                            div().flex_1().w_full().overflow_y_scrollbar()
                                                .child(
                                                    h_flex().flex_wrap().gap_4().children(album_images.iter().enumerate().map(|(idx, img_p)| {
                                                        let p_clone = img_p.clone();
                                                        let name = img_p.file_name().and_then(|n| n.to_str()).unwrap_or("Image").to_string();
                                                        div()
                                                            .id(format!("alb_img_{}", idx))
                                                            .w(px(180.0)).h(px(160.0))
                                                            .p_2().border_1().border_color(cx.theme().border).rounded_lg().bg(cx.theme().secondary)
                                                            .flex().flex_col().justify_between().items_center().cursor_pointer()
                                                            .cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                                let p = p_clone.clone();
                                                                this.app.preview_path = Some(p.clone());
                                                                this.app.workspace_view = WorkspaceView::Standard;
                                                                cx.notify();
                                                                cx.spawn(async move |this, cx| {
                                                                    cx.background_executor().timer(std::time::Duration::from_millis(1500)).await;
                                                                    let _ = this.update(cx, |view, cx| {
                                                                        view.app.state = crate::app::AppState::Loading(0.2, "Loading full image...".to_string());
                                                                        cx.notify();
                                                                    });
                                                                    let res = backend::runtime::spawn_blocking({ let p = p.clone(); move || crate::app::helpers::open_image(&p) }).await;
                                                                    match res {
                                                                        Ok(Ok(dyn_img)) => {
                                                                            let _ = this.update(cx, |view, cx| {
                                                                                view.app.on_image_selected(p, dyn_img);
                                                                                view.trigger_async_processing(cx, "Processing album image...");
                                                                            });
                                                                        }
                                                                        Ok(Err(e)) => {
                                                                            let _ = this.update(cx, |view, cx| {
                                                                                view.app.state = crate::app::AppState::Error(format!("Failed to decode image: {}", e));
                                                                                cx.notify();
                                                                            });
                                                                        }
                                                                        Err(e) => {
                                                                            let _ = this.update(cx, |view, cx| {
                                                                                view.app.state = crate::app::AppState::Error(format!("Task failed: {}", e));
                                                                                cx.notify();
                                                                            });
                                                                        }
                                                                    }
                                                                }).detach();
                                                            }))
                                                            .child(div().w_full().h(px(110.0)).overflow_hidden().rounded_md().child(img(img_p.clone()).size_full().object_fit(ObjectFit::Cover)))
                                                            .child(div().text_xs().truncate().w_full().text_center().pt_1().child(name))
                                                    }))
                                                )
                                                .into_any_element()
                                        }
                                    } else if albums.is_empty() {
                                        div().p_8().text_center().text_color(cx.theme().muted_foreground).child("No albums loaded. Click 'Scan System Gallery' above to discover system wallpapers.").into_any_element()
                                    } else {
                                        div().flex_1().w_full().overflow_y_scrollbar()
                                            .child(
                                                h_flex().flex_wrap().gap_4().children(albums.iter().enumerate().map(|(idx, alb)| {
                                                    let folder_path = alb.folder_path.clone();
                                                    let name = alb.folder_name.clone();
                                                    let count = alb.image_count;
                                                    let cover = alb.cover_image.clone();
                                                    div()
                                                        .id(format!("alb_folder_{}", idx))
                                                        .w(px(220.0)).h(px(180.0))
                                                        .p_3().border_1().border_color(cx.theme().border).rounded_xl().bg(cx.theme().secondary)
                                                        .flex().flex_col().justify_between().cursor_pointer()
                                                        .cursor_pointer().on_click(cx.listener(move |this, _, _, cx| {
                                                            let imgs = WallmodApp::scan_album_images(&folder_path);
                                                            this.app.selected_album = Some(folder_path.clone());
                                                            this.app.album_images = imgs;
                                                            cx.notify();
                                                        }))
                                                        .child(
                                                            if let Some(cp) = cover {
                                                                div().w_full().h(px(120.0)).overflow_hidden().rounded_lg().child(img(cp).size_full().object_fit(ObjectFit::Cover)).into_any_element()
                                                            } else {
                                                                div().w_full().h(px(120.0)).flex().items_center().justify_center().bg(cx.theme().background).rounded_lg().child(gpui::svg().path("folder.svg").size_8().text_color(cx.theme().muted_foreground)).into_any_element()
                                                            }
                                                        )
                                                        .child(
                                                            h_flex().justify_between().items_center().w_full().pt_2()
                                                                .child(div().text_sm().font_bold().truncate().child(name))
                                                                .child(div().text_xs().text_color(cx.theme().muted_foreground).child(format!("{} imgs", count)))
                                                        )
                                                }))
                                            )
                                            .into_any_element()
                                    }
                                )
                                .into_any_element()
}
