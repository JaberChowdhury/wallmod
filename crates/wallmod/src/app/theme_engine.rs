//! Material 3 theme engine: reference themes, mode/contrast, palettes, and seed-color generation.
//! Ported/adapted from gpui-kit-material gallery's GalleryShared + Color page engine.

use gpui_kit_material::color::dynamic::{SeedScheme, SpecVersion, Variant};
use gpui_kit_material::color::themes::{Contrast, ThemeId, ThemeMode};
use gpui_kit_material::color::{Appearance, PaletteId, Scheme};
use gpui_kit_material::theme;

#[derive(Clone, Debug)]
pub struct ThemeEngine {
    pub palette: PaletteId,
    pub reference_theme: Option<ThemeId>,
    pub reference_mode: ThemeMode,
    pub appearance: Appearance,
    pub seed: Option<SeedScheme>,
    pub contrast: Contrast,
    pub scale: f32,
    // Seed generator UI state
    pub seed_value: u32,
    pub seed_variant: Variant,
    pub seed_spec: SpecVersion,
    pub seed_active: bool,
    pub seed_hex_invalid: bool,
}

impl Default for ThemeEngine {
    fn default() -> Self {
        Self {
            palette: PaletteId::Paper,
            reference_theme: Some(ThemeId::Baseline),
            reference_mode: ThemeMode::Dark,
            appearance: Appearance::Dark,
            seed: None,
            contrast: Contrast::Standard,
            scale: 1.0,
            seed_value: 0x6750A4,
            seed_variant: Variant::TonalSpot,
            seed_spec: SpecVersion::Spec2021,
            seed_active: false,
            seed_hex_invalid: false,
        }
    }
}

impl ThemeEngine {
    pub fn target_scheme(&self) -> Scheme {
        if let Some(seed) = self.seed_scheme(self.reference_mode) {
            return seed;
        }
        self.reference_theme.map_or_else(
            || Scheme::from_palette(self.palette),
            |id| id.scheme(self.reference_mode, self.contrast),
        )
    }

    fn seed_scheme(&self, mode: ThemeMode) -> Option<Scheme> {
        let seed = self.seed?;
        Some(
            seed.dark(mode == ThemeMode::Dark)
                .contrast(contrast_level(self.contrast))
                .scheme(),
        )
    }

    pub fn paints_palette(&self) -> bool {
        self.reference_theme.is_none() && self.seed.is_none()
    }

    pub fn painted_mode(&self) -> ThemeMode {
        if self.paints_palette() {
            if self.palette.is_dark() { ThemeMode::Dark } else { ThemeMode::Light }
        } else {
            self.reference_mode
        }
    }

    pub fn is_dark(&self) -> bool {
        self.painted_mode() == ThemeMode::Dark
    }

    pub fn set_dark(&mut self, dark: bool) {
        let mode = if dark { ThemeMode::Dark } else { ThemeMode::Light };
        self.reference_mode = mode;
        if self.paints_palette() {
            self.palette = palette_for(self.palette, mode);
        }
    }

    pub fn choose_dark(&mut self, dark: bool) {
        self.appearance = if dark { Appearance::Dark } else { Appearance::Light };
        self.set_dark(dark);
    }

    pub fn apply_seed(&mut self) {
        self.seed_active = true;
        self.reference_theme.get_or_insert(ThemeId::Baseline);
        let seed = SeedScheme::new(self.seed_value)
            .variant(self.seed_variant)
            .spec(self.seed_spec);
        self.seed = Some(seed);
    }

    pub fn clear_seed(&mut self) {
        self.seed_active = false;
        self.seed = None;
    }

    pub fn choose_preset(&mut self, seed: u32) {
        self.seed_value = seed;
        self.seed_hex_invalid = false;
        self.apply_seed();
    }

    pub fn set_hex(&mut self, text: &str) {
        match SeedScheme::parse_hex(text) {
            Some(seed) => {
                self.seed_hex_invalid = false;
                if seed != self.seed_value || !self.seed_active {
                    self.seed_value = seed;
                    self.apply_seed();
                }
            }
            None => {
                self.seed_hex_invalid = !text.trim().is_empty();
            }
        }
    }

    pub fn hex_text(&self) -> String {
        format!("#{:06X}", self.seed_value)
    }

    pub fn apply_to_window(&self, window: &mut gpui_kit::Window, cx: &mut gpui_kit::App) {
        let scheme = self.target_scheme();
        theme::advance_component_theme(scheme, self.scale, window, cx);
    }
}

pub fn contrast_level(contrast: Contrast) -> f64 {
    match contrast {
        Contrast::Standard => 0.,
        Contrast::Medium => 0.5,
        Contrast::High => 1.,
    }
}

pub fn palette_for(palette: PaletteId, mode: ThemeMode) -> PaletteId {
    let dark = mode == ThemeMode::Dark;
    if palette.is_dark() == dark {
        return palette;
    }
    match palette {
        PaletteId::Paper => PaletteId::Ink,
        PaletteId::Ink => PaletteId::Paper,
        PaletteId::NordSnow => PaletteId::Nord,
        PaletteId::Nord => PaletteId::NordSnow,
        PaletteId::TokyoDay => PaletteId::TokyoNight,
        PaletteId::TokyoNight => PaletteId::TokyoDay,
        PaletteId::CatppuccinLatte => PaletteId::CatppuccinMocha,
        PaletteId::CatppuccinMocha => PaletteId::CatppuccinLatte,
        _ => palette,
    }
}

pub fn hex(color: gpui_kit::Rgba) -> String {
    let channel = |c: f32| (c.clamp(0., 1.) * 255.).round() as u8;
    format!("#{:02X}{:02X}{:02X}", channel(color.r), channel(color.g), channel(color.b))
}

pub fn contrast_ratio(a: gpui_kit::Rgba, b: gpui_kit::Rgba) -> f32 {
    fn luminance(color: gpui_kit::Rgba) -> f32 {
        let linear = |c: f32| {
            if c <= 0.04045 { c / 12.92 } else { ((c + 0.055) / 1.055).powf(2.4) }
        };
        0.2126 * linear(color.r) + 0.7152 * linear(color.g) + 0.0722 * linear(color.b)
    }
    let (la, lb) = (luminance(a), luminance(b));
    (la.max(lb) + 0.05) / (la.min(lb) + 0.05)
}

pub fn grade(ratio: f32) -> &'static str {
    match ratio {
        r if r >= 7. => "AAA",
        r if r >= 4.5 => "AA",
        r if r >= 3. => "AA large",
        _ => "Fails",
    }
}
