# Silicon Rust Library Comprehensive Feature Map & To-Do

The `silicon_fork` crate inside the `wallmod` project provides an advanced engine for rendering source code into beautiful, customizable images. This document comprehensively maps out **all** available features, modules, and rendering configurations exposed by the library, merged with the project's original feature requirements.

## CLI Features & Implementation To-Do
The following features map to the required functionality of the Silicon CLI application:
- [x] **Core**: Render source code into a beautiful image offline (no internet or browser required).
- [x] **Input**: Read code from a file.
- [x] **Input**: Read code from clipboard.
- [x] **Output**: Copy the rendered result image to the clipboard.
- [x] **CLI Configuration**: Read default options from a configuration file.
- [x] **Cache Management**: Add new syntaxes and themes (via `--build-cache`).

## Core Formatting Engine (`ImageFormatterBuilder` / `ImageFormatter`)
The `ImageFormatter` handles parsing the highlighted code and generating the inner window layout.
- [x] **Font Selection (`.font(Vec<(String, f32)>)`)**: Customizes the font family and size. Uses `zed-font-kit` internally to discover system fonts and `HarfBuzz` for text shaping and ligatures. (CLI: `--font` fallback list and sizes)
- [x] **Line Offset (`.line_offset(u32)`)**: Sets the starting line index for the gutter (e.g., starting at line 10).
- [x] **Line Numbers (`.line_number(bool)`)**: Toggles the rendering of line numbers in the left gutter.
- [x] **Line Padding (`.line_pad(u32)`)**: Adds vertical spacing (in pixels) between individual lines of code for better readability.
- [x] **Code Right Padding (`.code_pad_right(u32)`)**: Adds extra horizontal spacing on the right side of the editor window.
- [x] **Window Controls (`.window_controls(bool)`)**: Renders macOS-style (red, yellow, green) window buttons at the top left of the image. (CLI: `--no-window-controls`)
- [x] **Window Title (`.window_title(Option<String>)`](.window_title(Option<String>))**: Renders a centered title string inside the title bar. (CLI: `--window-title`)
- [x] **Corner Rounding (`.round_corner(bool)`)**: Rounds the outer corners of the code editor window.
- [x] **Tab Width (`.tab_width(u8)`)**: Customizes how many spaces a tab character is rendered as.
- [x] **Line Highlighting (`.highlight_lines(Vec<u32>)`](.highlight_lines(Vec<u32>))**: Highlights specific lines by drawing a subtle background highlight block behind the code on those lines. (CLI: `--highlight-lines`)
- [x] **Shadow Adder Attachment (`.shadow_adder(ShadowAdder)`)**: Binds a configured `ShadowAdder` to handle the outer canvas rendering.

## Background & Shadow Engine (`ShadowAdder`)
The `ShadowAdder` handles everything outside the code editor window (canvas resizing, drop shadows, and backgrounds).
- [x] **Background Fill (`.background(Background)`)**:
  - `Background::Solid(Rgba<u8>)`: Solid hex colors. (CLI: `--background` transparent/solid hex support)
  - `Background::Image(RgbaImage)`: Arbitrary image buffers. The image is automatically resized to fit the canvas.
- [x] **Shadow Color (`.shadow_color(Rgba<u8>)`](.shadow_color(Rgba<u8>))**: Configures the drop-shadow's tint. (CLI: `--shadow-color`)
- [x] **Blur Radius (`.blur_radius(f32)`)**: Configures the gaussian blur intensity of the drop shadow. (CLI: `--shadow-blur-radius`)
- [x] **Padding (`.pad_horiz(u32)`, `.pad_vert(u32)`)**: Defines the outer canvas size relative to the code editor window, expanding the background space.
- [x] **Offset (`.offset_x(i32)`, `.offset_y(i32)`)**: Translates the drop shadow independently from the code window, creating directional lighting effects.

## Syntax & Themes (`syntect` / `HighlightingAssets`)
- [x] Uses `syntect` for parsing TextMate (`.tmTheme`) XML themes and `sublime-syntax` files.
- [x] `HighlightingAssets`: Manages a global cache of syntax files and themes. It can serialize and dump these assets into binary files using `bincode` and `flate2` for extremely fast startup times (`.dump_to_file()`, `.from_dump_file()`).
- [x] Themes determine the inner background color of the code window and all syntax highlighting tokens.
- [x] Custom themes can be dynamically constructed via `syntect::highlighting::ThemeSet` by parsing XML strings generated at runtime (allowing dynamic custom presets).

## Text Shaping & Rendering (`font.rs` & `hb_wrapper.rs`)
- [x] **HarfBuzz Integration**: Wraps HarfBuzz C-bindings (`hb_buffer`, `hb_font`) to accurately shape text, process kerning, and apply complex ligatures.
- [x] **Font Fallbacks**: Manages a `FontCollection` that falls back safely if a glyph is missing, utilizing `FontStyle` (Regular, Bold, Italic) properly.

## Utilities & Clipboard (`utils.rs` & `directories.rs`)
- [x] **Cross-Platform Clipboard**: `dump_image_to_clipboard` exposes functionality to write raw `DynamicImage` buffers directly to the OS clipboard, implementing specific native code for X11/Wayland, macOS, and Windows. (CLI: `--to-clipboard`)
- [x] **Configuration Directories**: Uses the `directories` crate to resolve XDG Base Directory standard paths for caching assets (`~/.cache/silicon`) and configuration files (`~/.config/silicon`). (CLI: `--config-file`)
