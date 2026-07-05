use silicon::assets::HighlightingAssets;
use silicon::formatter::ImageFormatterBuilder;
use silicon::utils::ShadowAdder;
use syntect::easy::HighlightLines;
use syntect::util::LinesWithEndings;

use std::sync::OnceLock;

static ASSETS: OnceLock<HighlightingAssets> = OnceLock::new();

pub fn render_code_to_image(
    code: &str,
    lang: &str,
    theme_name: &str,
    bg_color: &str,
    pad_horiz: u32,
    pad_vert: u32,
    corner_radius: u32,
    font_name: &str,
    favorites: &[String],
    line_number: bool,
    line_offset: u32,
    line_pad: u32,
    window_controls: bool,
    window_controls_right: bool,
    window_title: &str,
    window_blur: f32,
    window_opacity: f32,
    tab_width: u8,
    shadow_color: &str,
    blur_radius: f32,
    shadow_offset_x: i32,
    shadow_offset_y: i32,
    editor_bg_style: &str,
) -> Result<std::path::PathBuf, String> {
    let ha = ASSETS.get_or_init(HighlightingAssets::new);
    let ps = &ha.syntax_set;

    let syntax = ps
        .find_syntax_by_name(lang)
        .or_else(|| ps.find_syntax_by_extension(lang))
        .or_else(|| ps.find_syntax_by_token(lang))
        .or_else(|| ps.syntaxes().first())
        .ok_or_else(|| "No syntax available".to_string())?;

    let custom_theme;
    let theme = if theme_name == "Custom Preset" {
        let bg = favorites
            .first()
            .cloned()
            .unwrap_or_else(|| "#1e1e1e".to_string());
        let fg = favorites
            .get(1)
            .cloned()
            .unwrap_or_else(|| "#ffffff".to_string());
        let kw = favorites
            .get(2)
            .cloned()
            .unwrap_or_else(|| "#ff79c6".to_string());
        let func = favorites
            .get(3)
            .cloned()
            .unwrap_or_else(|| "#50fa7b".to_string());
        let str_col = favorites
            .get(4)
            .cloned()
            .unwrap_or_else(|| "#f1fa8c".to_string());

        let xml = format!(
            r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple Computer//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>name</key><string>Custom Preset</string>
    <key>settings</key>
    <array>
        <dict>
            <key>settings</key>
            <dict>
                <key>background</key><string>{bg}</string>
                <key>foreground</key><string>{fg}</string>
            </dict>
        </dict>
        <dict>
            <key>scope</key><string>keyword, storage</string>
            <key>settings</key><dict><key>foreground</key><string>{kw}</string></dict>
        </dict>
        <dict>
            <key>scope</key><string>entity.name.function</string>
            <key>settings</key><dict><key>foreground</key><string>{func}</string></dict>
        </dict>
        <dict>
            <key>scope</key><string>string</string>
            <key>settings</key><dict><key>foreground</key><string>{str_col}</string></dict>
        </dict>
    </array>
</dict>
</plist>"#
        );
        custom_theme = syntect::highlighting::ThemeSet::load_from_reader(
            &mut std::io::Cursor::new(xml.as_bytes()),
        )
        .unwrap();
        &custom_theme
    } else {
        let ts = &ha.theme_set;
        ts.themes
            .get(theme_name)
            .or_else(|| ts.themes.get("Dracula"))
            .or_else(|| ts.themes.values().next())
            .ok_or_else(|| "No themes available".to_string())?
    };

    let mut theme = theme.clone();
    if editor_bg_style == "Transparent" {
        if let Some(mut bg) = theme.settings.background {
            bg.a = (255.0 * (window_opacity / 100.0)) as u8;
            theme.settings.background = Some(bg);
        }
    } else if editor_bg_style == "Semi-Blur" {
        if let Some(mut bg) = theme.settings.background {
            bg.a = (255.0 * (window_opacity / 100.0)) as u8;
            theme.settings.background = Some(bg);
        }
    }

    let mut h = HighlightLines::new(syntax, &theme);
    let highlight = LinesWithEndings::from(code)
        .map(|line| h.highlight_line(line, ps))
        .collect::<Result<Vec<_>, _>>()
        .map_err(|e| format!("Highlight error: {}", e))?;

    use silicon::utils::{Background, ToRgba};

    let background = if bg_color.starts_with("gradient_adv:") {
        let json_str = bg_color.trim_start_matches("gradient_adv:");
        let config: crate::app::GradientConfig = serde_json::from_str(json_str).unwrap_or_default();

        let width = 512;
        let height = 512;
        let mut grad_img = silicon::image::RgbaImage::new(width, height);

        // CSS angle math: 0deg = Up, 90deg = Right. We need to convert.
        // CSS angle a: angle in standard math is (90 - a).
        // Since Y goes down, the standard angle needs further adjustment.
        let math_angle = (90.0 - config.angle).to_radians();
        let dir_x = math_angle.cos();
        let dir_y = -math_angle.sin(); // negative because Y goes down

        let length = (width as f32 * dir_x.abs()) + (height as f32 * dir_y.abs());

        let stops = if config.stops.is_empty() {
            vec![
                crate::app::GradientStop {
                    color: "#000000".into(),
                    position: 0.0,
                },
                crate::app::GradientStop {
                    color: "#ffffff".into(),
                    position: 100.0,
                },
            ]
        } else {
            config.stops.clone()
        };

        for y in 0..height {
            for x in 0..width {
                let dx = x as f32 - (width as f32 / 2.0);
                let dy = y as f32 - (height as f32 / 2.0);
                let proj = dx * dir_x + dy * dir_y;
                let t = ((proj / length) + 0.5).clamp(0.0, 1.0) * 100.0;

                let mut left_stop = &stops[0];
                let mut right_stop = &stops[stops.len() - 1];

                for i in 0..stops.len() - 1 {
                    if t >= stops[i].position && t <= stops[i + 1].position {
                        left_stop = &stops[i];
                        right_stop = &stops[i + 1];
                        break;
                    }
                }

                if t < stops[0].position {
                    right_stop = left_stop;
                }
                if t > stops[stops.len() - 1].position {
                    left_stop = right_stop;
                }

                let range = right_stop.position - left_stop.position;
                let mix = if range > 0.0 {
                    (t - left_stop.position) / range
                } else {
                    0.0
                };

                let c1 = left_stop
                    .color
                    .as_str()
                    .to_rgba()
                    .unwrap_or_else(|_| "#000000".to_rgba().unwrap());
                let c2 = right_stop
                    .color
                    .as_str()
                    .to_rgba()
                    .unwrap_or_else(|_| "#000000".to_rgba().unwrap());

                let r = (c1[0] as f32 * (1.0 - mix) + c2[0] as f32 * mix) as u8;
                let g = (c1[1] as f32 * (1.0 - mix) + c2[1] as f32 * mix) as u8;
                let b = (c1[2] as f32 * (1.0 - mix) + c2[2] as f32 * mix) as u8;
                let a = (c1[3] as f32 * (1.0 - mix) + c2[3] as f32 * mix) as u8;

                grad_img.put_pixel(x, y, silicon::image::Rgba([r, g, b, a]));
            }
        }
        Background::Image(grad_img)
    } else if bg_color.starts_with("gradient:") {
        let parts: Vec<&str> = bg_color
            .trim_start_matches("gradient:")
            .split(',')
            .collect();
        let c1 = parts
            .first()
            .unwrap_or(&"#ff0000")
            .to_rgba()
            .unwrap_or_else(|_| "#abb8c3".to_rgba().unwrap());
        let c2 = parts
            .get(1)
            .unwrap_or(&"#0000ff")
            .to_rgba()
            .unwrap_or_else(|_| "#abb8c3".to_rgba().unwrap());

        let mut grad_img = silicon::image::RgbaImage::new(256, 1);
        for x in 0..256 {
            let t = x as f32 / 255.0;
            let r = (c1[0] as f32 * (1.0 - t) + c2[0] as f32 * t) as u8;
            let g = (c1[1] as f32 * (1.0 - t) + c2[1] as f32 * t) as u8;
            let b = (c1[2] as f32 * (1.0 - t) + c2[2] as f32 * t) as u8;
            let a = (c1[3] as f32 * (1.0 - t) + c2[3] as f32 * t) as u8;
            grad_img.put_pixel(x, 0, silicon::image::Rgba([r, g, b, a]));
        }
        Background::Image(grad_img)
    } else {
        Background::Solid(
            bg_color
                .to_rgba()
                .unwrap_or_else(|_| "#abb8c3".to_rgba().unwrap()),
        )
    };

    // NOTE: For fonts, Silicon's default builder handles embedded Hack if no font is passed.
    // Passing a custom font relies on FontConfig being available on the system.
    let mut font_vec = Vec::new();
    if !font_name.is_empty() && font_name.to_lowercase() != "hack" {
        font_vec.push((font_name.to_string(), 26.0));
    }

    let shadow_color_rgba = shadow_color
        .to_rgba()
        .unwrap_or_else(|_| "#55000000".to_rgba().unwrap());

    let shadow = ShadowAdder::default()
        .background(background)
        .shadow_color(shadow_color_rgba)
        .blur_radius(blur_radius)
        .offset_x(shadow_offset_x)
        .offset_y(shadow_offset_y)
        .pad_horiz(pad_horiz)
        .pad_vert(pad_vert)
        .window_blur_radius(if editor_bg_style == "Semi-Blur" {
            window_blur
        } else {
            0.0
        });

    let mut builder = ImageFormatterBuilder::<String>::new()
        .shadow_adder(shadow)
        .line_number(line_number)
        .line_offset(line_offset)
        .line_pad(line_pad)
        .window_controls(window_controls)
        .window_controls_align_right(window_controls_right)
        .window_title(Some(if window_title.is_empty() {
            lang.to_string()
        } else {
            window_title.to_string()
        }))
        .tab_width(tab_width)
        .corner_radius(corner_radius);

    if !font_vec.is_empty() {
        builder = builder.font(font_vec);
    }

    let mut formatter = builder
        .build()
        .map_err(|e| format!("Formatter build error: {}", e))?;

    let image = formatter.format(&highlight, &theme);

    let out_path = std::env::temp_dir().join(format!(
        "wallmod_render_{}.png",
        std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_millis()
    ));

    image
        .save(&out_path)
        .map_err(|e| format!("Save error: {}", e))?;
    Ok(out_path)
}
