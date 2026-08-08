use gpui::*;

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
            background: rgba(0x09090bcc),         // Hum very dark with alpha
            sidebar_background: rgba(0x12121480), // Hum glass sidebar
            panel_background: rgba(0x18181b80),   // Hum glass panel
            primary: rgba(0xffffffcc),            // Bright white/silver primary
            text_primary: rgba(0xf4f4f5ff),       // Clean white text
            text_muted: rgba(0xa1a1aaff),         // Muted gray text
            border: rgba(0x27272a80),             // Translucent glass border
        }
    }
}
