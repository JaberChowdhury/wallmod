//! Universal Config Exporter trait and concrete implementations for terminal synchronization.

use crate::error::AppError;
use std::future::Future;
use std::path::Path;
use std::pin::Pin;

/// Trait for universal theme synchronization across desktop environment apps.
pub trait ThemeExporter: Send + Sync {
    fn name(&self) -> &'static str;
    fn export<'a>(
        &'a self,
        shades: &'a [[u8; 3]],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>>;
}

pub struct AlacrittyExporter;

impl ThemeExporter for AlacrittyExporter {
    fn name(&self) -> &'static str {
        "Alacritty"
    }

    fn export<'a>(
        &'a self,
        shades: &'a [[u8; 3]],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>> {
        Box::pin(async move {
            let home = std::env::var("HOME")
                .map_err(|_| AppError::Io("Could not resolve $HOME".to_string()))?;
            let dir = Path::new(&home).join(".config").join("alacritty");
            if !dir.exists() {
                tokio::fs::create_dir_all(&dir).await?;
            }
            let file_path = dir.join("alacritty.toml");

            let existing_content = tokio::fs::read_to_string(&file_path)
                .await
                .unwrap_or_default();
            let mut new_lines = Vec::new();
            let mut current_section = String::new();
            let mut primary_found = false;
            let mut normal_found = false;

            for line in existing_content.lines() {
                let trimmed = line.trim_start();
                if trimmed.starts_with('[') && trimmed.contains(']') {
                    current_section = trimmed.to_string();
                    new_lines.push(line.to_string());

                    if current_section.starts_with("[colors.primary]") {
                        primary_found = true;
                        new_lines.push("background = \"#09090b\"".to_string());
                        new_lines.push("foreground = \"#fafafa\"".to_string());
                    } else if current_section.starts_with("[colors.normal]") {
                        normal_found = true;
                        let names = [
                            "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
                        ];
                        for (i, name) in names.iter().enumerate() {
                            let rgb = shades.get(i % shades.len()).unwrap_or(&[128, 128, 128]);
                            new_lines.push(format!(
                                "{} = \"#{:02x}{:02x}{:02x}\"",
                                name, rgb[0], rgb[1], rgb[2]
                            ));
                        }
                    }
                    continue;
                }

                let is_primary = current_section.starts_with("[colors.primary]");
                let is_normal = current_section.starts_with("[colors.normal]");

                if is_primary {
                    if trimmed.starts_with("background") || trimmed.starts_with("foreground") {
                        continue;
                    }
                }

                if is_normal {
                    let keys = [
                        "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
                    ];
                    if keys.iter().any(|k| trimmed.starts_with(k)) {
                        continue;
                    }
                }

                new_lines.push(line.to_string());
            }

            if !primary_found {
                new_lines.push("\n[colors.primary]".to_string());
                new_lines.push("background = \"#09090b\"".to_string());
                new_lines.push("foreground = \"#fafafa\"".to_string());
            }
            if !normal_found {
                new_lines.push("\n[colors.normal]".to_string());
                let names = [
                    "black", "red", "green", "yellow", "blue", "magenta", "cyan", "white",
                ];
                for (i, name) in names.iter().enumerate() {
                    let rgb = shades.get(i % shades.len()).unwrap_or(&[128, 128, 128]);
                    new_lines.push(format!(
                        "{} = \"#{:02x}{:02x}{:02x}\"",
                        name, rgb[0], rgb[1], rgb[2]
                    ));
                }
            }

            let mut toml_content = new_lines.join("\n");
            if !toml_content.ends_with('\n') {
                toml_content.push('\n');
            }

            tokio::fs::write(&file_path, toml_content).await?;
            Ok(())
        })
    }
}

pub struct KittyExporter;

impl ThemeExporter for KittyExporter {
    fn name(&self) -> &'static str {
        "Kitty"
    }

    fn export<'a>(
        &'a self,
        shades: &'a [[u8; 3]],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>> {
        Box::pin(async move {
            let home = std::env::var("HOME")
                .map_err(|_| AppError::Io("Could not resolve $HOME".to_string()))?;
            let dir = Path::new(&home).join(".config").join("kitty");
            if !dir.exists() {
                tokio::fs::create_dir_all(&dir).await?;
            }
            let file_path = dir.join("kitty.conf");

            let existing_content = tokio::fs::read_to_string(&file_path)
                .await
                .unwrap_or_default();
            let mut new_lines = Vec::new();
            for line in existing_content.lines() {
                let trimmed = line.trim_start();
                if trimmed.starts_with("background ")
                    || trimmed.starts_with("foreground ")
                    || (trimmed.starts_with("color")
                        && trimmed[5..]
                            .chars()
                            .next()
                            .map_or(false, |c| c.is_digit(10)))
                {
                    continue;
                }
                new_lines.push(line.to_string());
            }

            let mut conf_content = new_lines.join("\n");
            if !conf_content.ends_with('\n') && !conf_content.is_empty() {
                conf_content.push('\n');
            }

            conf_content.push_str("\n# Automatically generated by wallmod Theme Exporter\n");
            conf_content.push_str("background #09090b\n");
            conf_content.push_str("foreground #fafafa\n");
            for i in 0..8 {
                let rgb = shades.get(i % shades.len()).unwrap_or(&[128, 128, 128]);
                conf_content.push_str(&format!(
                    "color{} #{:02x}{:02x}{:02x}\n",
                    i, rgb[0], rgb[1], rgb[2]
                ));
            }

            tokio::fs::write(&file_path, conf_content).await?;
            Ok(())
        })
    }
}

pub struct WezTermExporter;

impl ThemeExporter for WezTermExporter {
    fn name(&self) -> &'static str {
        "WezTerm"
    }

    fn export<'a>(
        &'a self,
        shades: &'a [[u8; 3]],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>> {
        Box::pin(async move {
            let home = std::env::var("HOME")
                .map_err(|_| AppError::Io("Could not resolve $HOME".to_string()))?;
            let dir = Path::new(&home)
                .join(".config")
                .join("wezterm")
                .join("colors");
            if !dir.exists() {
                tokio::fs::create_dir_all(&dir).await?;
            }
            let file_path = dir.join("wallmod.toml");

            let mut conf_content = String::new();
            conf_content.push_str("[colors]\n");
            conf_content.push_str("background = \"#09090b\"\n");
            conf_content.push_str("foreground = \"#fafafa\"\n");
            conf_content.push_str("ansi = [\n");
            for i in 0..8 {
                let rgb = shades.get(i % shades.len()).unwrap_or(&[128, 128, 128]);
                conf_content.push_str(&format!(
                    "    \"#{:02x}{:02x}{:02x}\",\n",
                    rgb[0], rgb[1], rgb[2]
                ));
            }
            conf_content.push_str("]\n");

            tokio::fs::write(&file_path, conf_content).await?;
            Ok(())
        })
    }
}

pub struct GhosttyExporter;

impl ThemeExporter for GhosttyExporter {
    fn name(&self) -> &'static str {
        "Ghostty"
    }

    fn export<'a>(
        &'a self,
        shades: &'a [[u8; 3]],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>> {
        Box::pin(async move {
            let home = std::env::var("HOME")
                .map_err(|_| AppError::Io("Could not resolve $HOME".to_string()))?;
            let dir = Path::new(&home).join(".config").join("ghostty");
            if !dir.exists() {
                tokio::fs::create_dir_all(&dir).await?;
            }
            let file_path = dir.join("config");

            let existing_content = tokio::fs::read_to_string(&file_path)
                .await
                .unwrap_or_default();
            let mut new_lines = Vec::new();
            for line in existing_content.lines() {
                let trimmed = line.trim_start();
                if trimmed.starts_with("background =")
                    || trimmed.starts_with("foreground =")
                    || trimmed.starts_with("palette =")
                {
                    continue;
                }
                new_lines.push(line.to_string());
            }

            let mut conf_content = new_lines.join("\n");
            if !conf_content.ends_with('\n') && !conf_content.is_empty() {
                conf_content.push('\n');
            }

            conf_content.push_str("\n# Automatically generated by wallmod Theme Exporter\n");
            conf_content.push_str("background = #09090b\n");
            conf_content.push_str("foreground = #fafafa\n");
            for i in 0..8 {
                let rgb = shades.get(i % shades.len()).unwrap_or(&[128, 128, 128]);
                conf_content.push_str(&format!(
                    "palette = {}={:02x}{:02x}{:02x}\n",
                    i, rgb[0], rgb[1], rgb[2]
                ));
            }

            tokio::fs::write(&file_path, conf_content).await?;
            Ok(())
        })
    }
}

pub struct KonsoleExporter;

impl ThemeExporter for KonsoleExporter {
    fn name(&self) -> &'static str {
        "Konsole"
    }

    fn export<'a>(
        &'a self,
        shades: &'a [[u8; 3]],
    ) -> Pin<Box<dyn Future<Output = Result<(), AppError>> + Send + 'a>> {
        Box::pin(async move {
            let home = std::env::var("HOME")
                .map_err(|_| AppError::Io("Could not resolve $HOME".to_string()))?;
            let dir = Path::new(&home)
                .join(".local")
                .join("share")
                .join("konsole");
            if !dir.exists() {
                tokio::fs::create_dir_all(&dir).await?;
            }
            let file_path = dir.join("Wallmod.colorscheme");

            let mut conf_content = String::new();
            conf_content.push_str("[Background]\nColor=9,9,11\n\n");
            conf_content.push_str("[Foreground]\nColor=250,250,250\n\n");

            for i in 0..8 {
                let rgb = shades.get(i % shades.len()).unwrap_or(&[128, 128, 128]);
                conf_content.push_str(&format!(
                    "[Color{}]\nColor={},{},{}\n\n",
                    i, rgb[0], rgb[1], rgb[2]
                ));
            }

            tokio::fs::write(&file_path, conf_content).await?;
            Ok(())
        })
    }
}
