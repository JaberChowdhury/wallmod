use gpui::{rgb, Rgba};
use gpui_component::ThemeMode;

/// All color tokens the UI draws from. Two instances exist (dark/light);
/// everything else in the app reads through this struct instead of hard
/// coding hex values, so switching `ThemeMode` re-themes the whole window.
#[derive(Debug, Clone, Copy)]
pub struct Theme {
    // surfaces
    pub bg: Rgba,          // window background / content area
    pub bg_sidebar: Rgba,  // left sidebar panel
    pub bg_elevated: Rgba, // cards, inputs, list rows
    pub bg_hover: Rgba,
    pub border: Rgba,

    // text
    pub text: Rgba,
    pub text_muted: Rgba,
    pub text_faint: Rgba,

    // brand / accent
    pub accent: Rgba,    // mauve/lavender - primary buttons, active tab
    pub accent_fg: Rgba, // text/icon color drawn on top of `accent`

    // semantic swatches (used for terminal preview + status colors)
    pub red: Rgba,
    pub green: Rgba,
    pub yellow: Rgba,
    pub blue: Rgba,
    pub magenta: Rgba,
    pub cyan: Rgba,
    pub peach: Rgba,
}

impl Theme {
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark => Theme::dark(),
            ThemeMode::Light => Theme::light(),
        }
    }

    /// Catppuccin Mocha derived palette — matches the screenshots.
    pub fn dark() -> Self {
        Theme {
            bg: rgb(0x1e1e2e),
            bg_sidebar: rgb(0x181825),
            bg_elevated: rgb(0x292a3d),
            bg_hover: rgb(0x33344a),
            border: rgb(0x313244),

            text: rgb(0xcdd6f4),
            text_muted: rgb(0xa6adc8),
            text_faint: rgb(0x6c7086),

            accent: rgb(0xcba6f7),
            accent_fg: rgb(0x1e1e2e),

            red: rgb(0xf38ba8),
            green: rgb(0xa6e3a1),
            yellow: rgb(0xf9e2af),
            blue: rgb(0x89b4fa),
            magenta: rgb(0xcba6f7),
            cyan: rgb(0x94e2d5),
            peach: rgb(0xfab387),
        }
    }

    /// Catppuccin Latte derived palette — the light-mode counterpart.
    pub fn light() -> Self {
        Theme {
            bg: rgb(0xeff1f5),
            bg_sidebar: rgb(0xe6e9ef),
            bg_elevated: rgb(0xffffff),
            bg_hover: rgb(0xdce0e8),
            border: rgb(0xccd0da),

            text: rgb(0x4c4f69),
            text_muted: rgb(0x6c6f85),
            text_faint: rgb(0x9ca0b0),

            accent: rgb(0x8839ef),
            accent_fg: rgb(0xffffff),

            red: rgb(0xd20f39),
            green: rgb(0x40a02b),
            yellow: rgb(0xdf8e1d),
            blue: rgb(0x1e66f5),
            magenta: rgb(0x8839ef),
            cyan: rgb(0x179299),
            peach: rgb(0xfe640b),
        }
    }
}
