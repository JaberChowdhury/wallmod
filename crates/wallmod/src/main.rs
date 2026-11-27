// wallmod — Wallpaper Theme Changer (Ricer Edition)
//
// Material 3 UI powered by gpui-kit-material, with layout/structure preserved.

pub mod app;
pub mod modules;
pub mod render;
pub mod ui;
pub mod wallpaper;

use anyhow::Result;
use gpui_kit::prelude::*;
use gpui_kit::{
    px, size, App, AssetSource, SharedString, WindowBackgroundAppearance, WindowBounds,
    WindowDecorations, WindowKind, WindowOptions,
};
use gpui_kit_material::color::themes::{Contrast, ThemeId, ThemeMode};
use gpui_kit_material::theme;
use std::borrow::Cow;
use std::fs;
use std::path::PathBuf;
use ui::WallmodView;

struct AppAssets {
    base: PathBuf,
}

impl AssetSource for AppAssets {
    fn load(&self, path: &str) -> Result<Option<Cow<'static, [u8]>>> {
        fs::read(self.base.join(path))
            .map(|data| Some(Cow::Owned(data)))
            .map_err(|err| err.into())
    }

    fn list(&self, path: &str) -> Result<Vec<SharedString>> {
        fs::read_dir(self.base.join(path))
            .map(|entries| {
                entries
                    .filter_map(|entry| {
                        entry
                            .ok()
                            .and_then(|entry| entry.file_name().into_string().ok())
                            .map(SharedString::from)
                    })
                    .collect()
            })
            .map_err(|err| err.into())
    }
}

fn main() {
    let assets = AppAssets {
        base: PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../../assets"),
    };

    gpui_kit::application().with_assets(assets).run(|cx: &mut App| {
        gpui_kit::init(cx);
        gpui_kit_material::init(cx);

        let scheme = ThemeId::Baseline.scheme(ThemeMode::Dark, Contrast::Standard);
        theme::init_component_theme(scheme, 1.0, cx);

        let font_bytes = include_bytes!("../../../fonts/Iceberg-Regular.ttf");
        let _ = cx.text_system().add_fonts(vec![Cow::Borrowed(font_bytes)]);

        let icon_path = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("assets")
            .join("wallmod_logo.jpg");
        let icon = image::open(&icon_path)
            .ok()
            .map(|img| std::sync::Arc::new(img.into_rgba8()));

        let mut window_options = WindowOptions::default();
        window_options.window_bounds =
            Some(WindowBounds::centered(None, size(px(1200.), px(800.)), cx));
        window_options.titlebar = None;
        window_options.window_decorations = Some(WindowDecorations::Client);
        window_options.window_background = WindowBackgroundAppearance::Blurred;
        window_options.app_id = Some("wallmod".to_string());
        window_options.window_min_size = Some(size(px(900.), px(600.)));
        window_options.kind = WindowKind::Normal;
        window_options.is_movable = true;
        window_options.is_minimizable = true;
        window_options.is_resizable = true;
        window_options.icon = icon;

        gpui_kit::open_window(window_options, cx, |window, cx| {
            window.set_rem_size(px(14.0));
            cx.new(|cx| WallmodView::new(window, cx))
        })
        .expect("Failed to open window");
    });
}
