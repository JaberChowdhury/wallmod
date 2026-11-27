use gpui_kit::*;

/// Material 3-inspired theme tokens for Wallmod.
/// Keeps layout/structure unchanged while mapping the app to a Material palette.
#[derive(Clone, Debug)]
pub struct WallmodTheme {
    pub background: Rgba,
    pub surface: Rgba,
    pub surface_container: Rgba,
    pub surface_container_high: Rgba,
    pub primary: Rgba,
    pub on_primary: Rgba,
    pub secondary_container: Rgba,
    pub on_surface: Rgba,
    pub on_surface_variant: Rgba,
    pub outline: Rgba,
    pub outline_variant: Rgba,
    pub error: Rgba,
}

impl Default for WallmodTheme {
    fn default() -> Self {
        Self::dark()
    }
}

impl WallmodTheme {
    pub fn dark() -> Self {
        Self {
            background: rgba(0x141218ff),
            surface: rgba(0x141218ff),
            surface_container: rgba(0x211f26ff),
            surface_container_high: rgba(0x2b2930ff),
            primary: rgba(0xd0bcffff),
            on_primary: rgba(0x381e72ff),
            secondary_container: rgba(0x4a4458ff),
            on_surface: rgba(0xe6e0e9ff),
            on_surface_variant: rgba(0xcac4d0ff),
            outline: rgba(0x938f99ff),
            outline_variant: rgba(0x49454fff),
            error: rgba(0xf2b8b5ff),
        }
    }

    pub fn light() -> Self {
        Self {
            background: rgba(0xfef7ffff),
            surface: rgba(0xfef7ffff),
            surface_container: rgba(0xf3edf7ff),
            surface_container_high: rgba(0xece6f0ff),
            primary: rgba(0x6750a4ff),
            on_primary: rgba(0xffffffff),
            secondary_container: rgba(0xe8def8ff),
            on_surface: rgba(0x1d1b20ff),
            on_surface_variant: rgba(0x49454fff),
            outline: rgba(0x79747eff),
            outline_variant: rgba(0xcac4d0ff),
            error: rgba(0xb3261eff),
        }
    }

    /// Returns the theme for the given dark/light mode.
    pub fn for_dark(is_dark: bool) -> Self {
        if is_dark {
            Self::dark()
        } else {
            Self::light()
        }
    }
}
