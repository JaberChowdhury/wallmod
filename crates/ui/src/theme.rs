use gpui::*;
use gpui_component::theme::{Theme, ThemeColor};

pub struct WallmodTheme {
    pub background: Rgba,
    pub sidebar_background: Rgba,
    pub panel_background: Rgba,
    pub primary: Rgba,
    pub text_primary: Rgba,
    pub text_muted: Rgba,
    pub border: Rgba,
}

impl Default for WallmodTheme {
    fn default() -> Self {
        Self {
            background: rgba(0x181825ff),         // Catppuccin Mocha base
            sidebar_background: rgba(0x1e1e2eff), // Catppuccin Mocha mantle
            panel_background: rgba(0x313244ff),   // Catppuccin Mocha surface0
            primary: rgba(0xcba6f7ff),            // Catppuccin Mocha mauve (purple)
            text_primary: rgba(0xcdd6f4ff),       // Catppuccin Mocha text
            text_muted: rgba(0xa6adc8ff),         // Catppuccin Mocha subtext0
            border: rgba(0x45475aff),             // Catppuccin Mocha surface1
        }
    }
}
