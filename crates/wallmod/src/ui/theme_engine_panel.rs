//! Material 3 Theme Engine panel: theme/mode/contrast/palette selection and seed color generator.
//! Uses gpui-kit-material components only.

use crate::ui::WallmodView;
use gpui_kit::*;
use gpui_kit_material::color::themes::{self, Contrast, ThemeId};
use gpui_kit_material::color::ColorRole;
use gpui_kit_material::components::{material_button, ButtonSize, ButtonVariant, ConnectedButtonGroup};
use gpui_kit_material::icons::{Icon, Symbol};
use gpui_kit_material::theme::color as mcolor;

fn h_flex() -> Div { div().flex().flex_row().items_center() }
fn v_flex() -> Div { div().flex().flex_col() }

const PRESETS: [(&str, u32); 8] = [
    ("Violet", 0x6750A4),
    ("Red", 0xB3261E),
    ("Orange", 0xE8710A),
    ("Yellow", 0xF9AB00),
    ("Green", 0x386A20),
    ("Teal", 0x006A6A),
    ("Blue", 0x0B57D0),
    ("Gray", 0x76777A),
];

pub fn render_theme_engine_panel(view: &mut WallmodView, _window: &mut Window, cx: &mut Context<WallmodView>) -> impl IntoElement {
    let engine = view.app.theme_engine.clone();
    let is_dark = engine.is_dark();
    let seeded = engine.seed_active;

    let mut root = v_flex()
        .w_full()
        .gap(px(16.))
        .p(px(16.))
        .child(
            h_flex().gap(px(8.)).items_center()
                .child(Icon::from(Symbol::PALETTE).size(px(20.)).color(mcolor(ColorRole::PRIMARY)))
                .child(div().text_size(px(22.)).font_weight(FontWeight::BOLD).text_color(mcolor(ColorRole::ON_SURFACE)).child("Material Theme Engine"))
        )
        .child(div().text_size(px(13.)).text_color(mcolor(ColorRole::ON_SURFACE_VARIANT)).child("Gold-standard theme applier and generator. Pick a reference theme, mode, contrast, palette, or generate from a seed color."));

    // Reference themes
    let theme_selected = if seeded { "" } else { engine.reference_theme.map(ThemeId::name).unwrap_or("") };
    let theme_group = ConnectedButtonGroup::new("ref-themes", "Reference themes")
        .options(themes::ALL.map(|id| (id.name(), id.name())))
        .selected(theme_selected)
        .full_width()
        .on_change(cx.listener(|this, value: &SharedString, window, cx| {
            let name = value.as_ref();
            this.app.theme_engine.reference_theme = themes::ALL.into_iter().find(|id| id.name() == name);
            if this.app.theme_engine.seed_active { this.app.theme_engine.clear_seed(); }
            this.app.is_dark_mode = this.app.theme_engine.is_dark();
            this.app.theme_engine.apply_to_window(window, cx);
            cx.notify();
        }));
    root = root.child(section("Theme", theme_group.into_any_element()));

    // Mode
    let mode_group = ConnectedButtonGroup::new("theme-mode", "Mode")
        .options([("light", "Light"), ("dark", "Dark")])
        .selected(if is_dark { "dark" } else { "light" })
        .on_change(cx.listener(|this, value: &SharedString, window, cx| {
            let dark = value.as_ref() == "dark";
            this.app.theme_engine.set_dark(dark);
            this.app.is_dark_mode = this.app.theme_engine.is_dark();
            this.app.theme_engine.apply_to_window(window, cx);
            cx.notify();
        }));
    root = root.child(section("Mode", mode_group.into_any_element()));

    // Contrast
    let contrast_sel = match engine.contrast {
        Contrast::Standard => "standard",
        Contrast::Medium => "medium",
        Contrast::High => "high",
    };
    let contrast_group = ConnectedButtonGroup::new("theme-contrast", "Contrast")
        .options([("standard", "Standard"), ("medium", "Medium"), ("high", "High")])
        .selected(contrast_sel)
        .on_change(cx.listener(|this, value: &SharedString, window, cx| {
            this.app.theme_engine.contrast = match value.as_ref() {
                "high" => Contrast::High,
                "medium" => Contrast::Medium,
                _ => Contrast::Standard,
            };
            this.app.theme_engine.reference_theme.get_or_insert(ThemeId::Baseline);
            this.app.is_dark_mode = this.app.theme_engine.is_dark();
            this.app.theme_engine.apply_to_window(window, cx);
            cx.notify();
        }));
    root = root.child(section("Contrast", contrast_group.into_any_element()));

    // Palettes
    let palette_selected = if engine.reference_theme.is_none() && !seeded { engine.palette.name() } else { "" };
    let palette_group = ConnectedButtonGroup::new("theme-palette", "Palette")
        .options(gpui_kit_material::color::palette::ALL.map(|id| (id.name(), id.name())))
        .selected(palette_selected)
        .full_width()
        .on_change(cx.listener(|this, value: &SharedString, window, cx| {
            if let Some(id) = gpui_kit_material::color::palette::ALL.into_iter().find(|id| id.name() == value.as_ref()) {
                this.app.theme_engine.palette = id;
                this.app.theme_engine.reference_theme = None;
                if this.app.theme_engine.seed_active { this.app.theme_engine.clear_seed(); }
                this.app.is_dark_mode = this.app.theme_engine.is_dark();
                this.app.theme_engine.apply_to_window(window, cx);
                cx.notify();
            }
        }));
    root = root.child(section("Palettes", palette_group.into_any_element()));

    // Seed generator
    root = root.child(render_seed_section(view, cx));

    root.into_any_element()
}

fn section(title: &'static str, content: AnyElement) -> impl IntoElement {
    v_flex()
        .gap(px(8.))
        .p(px(12.))
        .rounded(px(12.))
        .bg(mcolor(ColorRole::SURFACE_CONTAINER_LOW))
        .border_1()
        .border_color(mcolor(ColorRole::OUTLINE_VARIANT))
        .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(mcolor(ColorRole::ON_SURFACE)).child(title))
        .child(content)
}

fn render_seed_section(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
    let engine = &view.app.theme_engine;
    let seeded = engine.seed_active;
    let seed_value = engine.seed_value;
    let invalid = engine.seed_hex_invalid;
    let hex_text = engine.hex_text();
    let variant = engine.seed_variant;
    let spec = engine.seed_spec;

    let mut presets = h_flex().flex_wrap().gap(px(8.));
    for (i, (name, seed)) in PRESETS.into_iter().enumerate() {
        let selected = seeded && seed_value == seed;
        let mut swatch = material_button(format!("seed-preset-{i}"), if selected { ButtonVariant::Filled } else { ButtonVariant::Tonal })
            .button_size(ButtonSize::Small)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.app.theme_engine.choose_preset(seed);
                this.app.is_dark_mode = this.app.theme_engine.is_dark();
                this.app.theme_engine.apply_to_window(window, cx);
                cx.notify();
            }));
        // show color swatch
        swatch = swatch.child(h_flex().gap(px(6.)).items_center()
            .child(div().size(px(14.)).rounded_full().bg(gpui_kit::rgb(seed)))
            .child(name));
        presets = presets.child(swatch);
    }

    let variant_selected = match variant {
        gpui_kit_material::color::dynamic::Variant::TonalSpot => "tonal-spot",
        gpui_kit_material::color::dynamic::Variant::Neutral => "neutral",
        gpui_kit_material::color::dynamic::Variant::Vibrant => "vibrant",
        gpui_kit_material::color::dynamic::Variant::Expressive => "expressive",
        gpui_kit_material::color::dynamic::Variant::Rainbow => "rainbow",
        gpui_kit_material::color::dynamic::Variant::FruitSalad => "fruit-salad",
        gpui_kit_material::color::dynamic::Variant::Monochrome => "monochrome",
        gpui_kit_material::color::dynamic::Variant::Fidelity => "fidelity",
        gpui_kit_material::color::dynamic::Variant::Content => "content",
    };
    let variant_group = ConnectedButtonGroup::new("seed-variant", "Variant")
        .options([
            ("tonal-spot", "Tonal spot"), ("neutral", "Neutral"), ("vibrant", "Vibrant"),
            ("expressive", "Expressive"), ("rainbow", "Rainbow"), ("fruit-salad", "Fruit salad"),
            ("monochrome", "Monochrome"), ("fidelity", "Fidelity"), ("content", "Content"),
        ])
        .selected(if seeded { variant_selected } else { "" })
        .full_width()
        .on_change(cx.listener(|this, value: &SharedString, window, cx| {
            use gpui_kit_material::color::dynamic::Variant;
            this.app.theme_engine.seed_variant = match value.as_ref() {
                "neutral" => Variant::Neutral,
                "vibrant" => Variant::Vibrant,
                "expressive" => Variant::Expressive,
                "rainbow" => Variant::Rainbow,
                "fruit-salad" => Variant::FruitSalad,
                "monochrome" => Variant::Monochrome,
                "fidelity" => Variant::Fidelity,
                "content" => Variant::Content,
                _ => Variant::TonalSpot,
            };
            this.app.theme_engine.apply_seed();
            this.app.is_dark_mode = this.app.theme_engine.is_dark();
            this.app.theme_engine.apply_to_window(window, cx);
            cx.notify();
        }));

    let spec_selected = match spec {
        gpui_kit_material::color::dynamic::SpecVersion::Spec2021 => "2021",
        gpui_kit_material::color::dynamic::SpecVersion::Spec2025 => "2025",
    };
    let spec_group = ConnectedButtonGroup::new("seed-spec", "Spec")
        .options([("2021", "2021 spec"), ("2025", "2025 spec")])
        .selected(spec_selected)
        .on_change(cx.listener(|this, value: &SharedString, window, cx| {
            use gpui_kit_material::color::dynamic::SpecVersion;
            this.app.theme_engine.seed_spec = if value.as_ref() == "2025" { SpecVersion::Spec2025 } else { SpecVersion::Spec2021 };
            this.app.theme_engine.apply_seed();
            this.app.is_dark_mode = this.app.theme_engine.is_dark();
            this.app.theme_engine.apply_to_window(window, cx);
            cx.notify();
        }));

    let clear_btn = material_button("seed-clear", ButtonVariant::Outlined)
        .disabled(!seeded)
        .icon(Icon::from(Symbol::REFRESH))
        .child("Use reference theme")
        .on_click(cx.listener(|this, _, window, cx| {
            this.app.theme_engine.clear_seed();
            this.app.is_dark_mode = this.app.theme_engine.is_dark();
            this.app.theme_engine.apply_to_window(window, cx);
            cx.notify();
        }));

    let hex_display = h_flex().gap(px(8.)).items_center()
        .child(div().text_size(px(13.)).text_color(mcolor(ColorRole::ON_SURFACE_VARIANT)).child("Seed hex:"))
        .child(div().px(px(8.)).py(px(4.)).rounded(px(6.)).bg(mcolor(ColorRole::SURFACE_CONTAINER_HIGH)).text_color(mcolor(ColorRole::ON_SURFACE)).child(hex_text.clone()))
        .child(if invalid { div().text_size(px(12.)).text_color(mcolor(ColorRole::ERROR)).child("Invalid hex") } else { div() });

    // Hex input via prompt-like buttons for common colors is not enough; but TextField needs Entity<InputState> in view.
    // We'll provide preset buttons and a simple "Apply Hex" via the existing custom palette input pattern if available, else just presets+clear.
    // For full functionality, wire a TextField state in WallmodView during integration.

    v_flex()
        .gap(px(12.))
        .p(px(12.))
        .rounded(px(12.))
        .bg(mcolor(ColorRole::SURFACE_CONTAINER_LOW))
        .border_1()
        .border_color(mcolor(ColorRole::OUTLINE_VARIANT))
        .child(h_flex().gap(px(8.)).items_center()
            .child(Icon::from(Symbol::COLORIZE).size(px(18.)).color(mcolor(ColorRole::PRIMARY)))
            .child(div().text_size(px(14.)).font_weight(FontWeight::SEMIBOLD).text_color(mcolor(ColorRole::ON_SURFACE)).child("Seed color generator")))
        .child(hex_display)
        .child(presets)
        .child(variant_group)
        .child(spec_group)
        .child(h_flex().child(clear_btn))
}
