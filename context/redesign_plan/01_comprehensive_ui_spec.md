# Wallmod Redesign: Comprehensive UI Specification

This document serves as the absolute source of truth for the Wallmod redesign. It translates the aesthetic principles from the reference images into concrete layout structures that can be built using the `gpui-component` crate. The reference images do not show all features, so this spec bridges the gap between the beautiful aesthetic and the app's actual functionality.

## 1. Global Aesthetic & Design System (`crates/ui/theme.rs`)

The overall vibe is "Polished Terminal-Hacker Chic" mixed with macOS-style Client-Side Decorations (CSD). 
- **Colors:** Deep, obsidian dark mode (`#1e1e2e` style) with highly vibrant, glowing accent colors (specifically a bright neon purple/magenta for active states).
- **Typography:** Sleek, modern geometric sans-serif (Inter/SF Pro) for UI elements, paired with monospaced fonts for hex codes and analytics.
- **Shapes:** Pronounced rounded corners (large border-radius) on all containers, inputs, and image frames.
- **Borders:** Extremely subtle 1px translucent borders around inputs, floating pills, and containers to create depth without clutter.

## 2. Core Shell (Persistent Layout)

The application shell remains constant across all tabs.

### A. Window Container
- **Background:** Transparent at the OS level (Wayland/X11).
- **Frame:** Custom drawn rounded rectangle with a subtle inner border and drop shadow.

### B. Header / Top Navigation Bar
- **Left:** The Wallmod Logo + "wallmod" text in bold.
- **Center:** A floating, pill-shaped Segmented Control containing the main navigation tabs: `Home`, `Split Diff`, `Terminal`, `Gallery`, `Code Render`, `Node Pipeline`. 
  - *Active Tab Style:* The selected tab gets a vibrant purple background pill.
- **Right:** Standard CSD window controls (minimize, maximize, close) styled as 3 colored dots (macOS style).

---

## 3. Screen Specifications (Dynamic Layouts)

### Screen 1: Home / Main Preview
**Purpose:** Apply LUTs, tweak settings, and preview the final wallpaper.

* **Left Sidebar:**
  - `SOURCE IMAGE`: A dashed-border dropzone ("Drop wallpaper or click to browse"). Includes format limits ("PNG, JPG, WEBP, AVIF - max 32MB").
  - `COLOR ENGINE`: A list of themes (Catppuccin, Nord, Gruvbox, etc.). Each row displays 5 miniature color circles mapping to that theme. The active row gets a purple background.
  - `ACTIVE PALETTE`: A grid of 6 large squircle color swatches displaying the current palette, with hex codes beneath them.
  - `APPLY OPTIONS`: Toggles for "Preserve Luma" and "Set as Wallpaper". Includes a dynamic "WCAG Contrast" pill indicator (e.g., green "AA Pass").
* **Right Workspace:**
  - **Command Bar:** A floating search bar at the very top ("Search palettes or type a command... [⌘K]").
  - **Image Canvas:** A massive, beautifully rounded frame displaying the processed 4K/8K wallpaper.
  - **Metadata Footer:** A subtle bar below the image showing resolution (`3840x2160`), file size (`4.2 MB`), processing time (`112ms`), and absolute path.
  - **Progress Overlay:** A floating, translucent pill that slides up from the bottom when rendering (e.g., "73% Applying palette..." with a progress bar).

### Screen 2: Split Diff View
**Purpose:** Compare the original wallpaper against the LUT-processed wallpaper using a slider.

* **Left Sidebar:**
  - Retains the `COLOR ENGINE` and `ACTIVE PALETTE` sections.
  - `ANALYTICS` (replaces Apply Options): A beautiful rounded container displaying processing time ("340ms") and a live bar-chart histogram visualizing the image's Luminance distribution.
* **Right Workspace:**
  - **Split Canvas:** The image is split perfectly by a vertical line. 
    - Left half: Original image (floating `BEFORE` badge top-left).
    - Right half: Themed image (floating `AFTER` badge top-right).
  - **Slider Grip:** A small circular handle with a 6-dot grip icon sitting on the vertical line.
  - **Footer Controls:** "Split at" followed by pill buttons allowing quick snapping (`10%`, `30%`, `50%`, `70%`, `90%`). The active split percentage is highlighted purple.

### Screen 3: Gallery / Album Browser
**Purpose:** Multi-threaded local file scanning and image selection.

* **Left Sidebar:**
  - `SEARCH`: A rounded text input ("Filter wallpapers...").
  - `SORT BY`: A styled dropdown menu ("Recently Added").
  - `FORMAT`: A row of toggle pills (`PNG`, `JPG`, `WEBP`, `AVIF`). Active filters turn purple.
  - `STATS`: A data block showing "Total images", "Total size", and "Applied".
* **Right Workspace:**
  - `ALBUMS`: A horizontally scrolling row of album cards (e.g., "Pictures", "Downloads") showing an icon and image count.
  - `ALL WALLPAPERS`: A responsive, multi-column grid of image thumbnails.
    - *Hover State:* Hovering a thumbnail reveals a subtle overlay and an "Apply" pill button in the bottom right corner.
    - *Metadata:* Resolution is permanently visible in the bottom left of each thumbnail.

### Screen 4: Silicon Code Render (Functional Mapping)
**Purpose:** Generate beautiful syntax-highlighted code snippets against the themed wallpaper.

* **Left Sidebar:**
  - Controls for selecting the programming language.
  - Font size, padding, and corner radius sliders for the code block.
* **Right Workspace:**
  - A large text editor pane overlaid on top of the blurred wallpaper canvas.
  - The generated output preview frame.

### Screen 5: Terminal / Node Pipeline (Planned)
- The Terminal tab will allow users to preview and explicitly sync the generated color palette to `~/.config/alacritty` or Kitty.
- The Node Pipeline tab will visualize the `lutgen` / shader steps applied to the image.
