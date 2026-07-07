# UI Migration Plan: Monolith → Modular Reference Architecture

**Author:** Antigravity AI
**Date:** 2026-07-07
**Reference:** `/home/jaber/Downloads/wallmod` (the "reference project")
**Target:** `/home/jaber/Documents/code/wallmod` (the "current project")

---

## 0. Objective

Surgically transplant the clean, modular UI architecture and **Catppuccin Mocha/Latte** themed
aesthetic from the reference project into our production project—**without touching the backend,
state machine, or async pipelines**. All image processing, LUT grading, caching, GPU shaders,
and config exporting logic remain 100% intact.

> **GOLDEN RULE:** Only `crates/wallmod/src/ui/` and `crates/ui/` are modified. Every file
> under `crates/backend/`, `crates/wallmod/src/app/`, `crates/wallmod/src/modules/`,
> `crates/wallmod/src/render.rs`, and `crates/wallmod/src/wallpaper.rs` is **read-only**
> throughout this entire plan.

---

## 1. Current State Diagnosis

### Current File Inventory (Problem Areas)

| File | Lines | Bytes | Problem |
|:-----|------:|------:|:--------|
| `crates/wallmod/src/ui/sidebar.rs` | 1,157 | 91 KB | Monolith — all 10 workspace sidebars in one file |
| `crates/wallmod/src/ui/workspace.rs` | 1,330 | 123 KB | Monolith — all 10 workspace content panes in one file |
| `crates/wallmod/src/ui/mod.rs` | 831 | 29 KB | Too large — mixes view struct, subscriptions, and all action handlers |
| `crates/wallmod/src/ui/header.rs` | 439 | 21 KB | Acceptable but tab navigation mixed with window chrome |
| `crates/ui/src/theme.rs` | 27 | 923 B | Missing Latte (light) tokens, no `ThemeMode`-aware switching |

### What The Reference Project Gets Right

- Each page (`Home`, `SplitDiff`, `Gallery`, `CodeRender`, `NodePipeline`, `Terminal`) lives
  in its own focused **~3–6 KB** file under `src/pages/`.
- Sidebar panels are **per-page functions**, not a single mega-`match` statement.
- The `Theme` struct is a standalone, composable value passed down explicitly.
- The `Root` render fn is **11 lines** total — just composition, zero logic.

---

## 2. What We Are NOT Changing

| Path | Status |
|:-----|:-------|
| `crates/backend/src/` | LOCKED — all 15 real processing modules |
| `crates/wallmod/src/app/mod.rs` | LOCKED — `WallmodApp`, `SidebarTab`, `AppState`, message handling |
| `crates/wallmod/src/app/state.rs` | LOCKED — `WorkspaceView`, `ThemeSource`, `PipelineOp`, `AppTab` |
| `crates/wallmod/src/app/gowall_state.rs` | LOCKED |
| `crates/wallmod/src/app/helpers.rs` | LOCKED |
| `crates/wallmod/src/modules/` | LOCKED — blur, extractor, histogram, photoshop, compressor |
| `crates/wallmod/src/render.rs` | LOCKED — code render pipeline |
| `crates/wallmod/src/wallpaper.rs` | LOCKED — wallpaper setter |
| `crates/wallmod/src/main.rs` | LOCKED |
| `Cargo.toml` (root + all crates) | LOCKED — all dependency pins stay identical |

---

## 3. Target File Structure After Migration

```
crates/
  ui/
    src/
      lib.rs              (unchanged skeleton)
      theme.rs            [REWRITE] Full Catppuccin Mocha + Latte token set
      components/
        mod.rs            [REWRITE] export all shared widgets
        badge.rs          [IMPLEMENT] floating "BEFORE"/"AFTER" badges, status pills
        card.rs           [IMPLEMENT] rounded container with subtle border
        dropzone.rs       [NEW] dashed-border drag-and-drop target
        swatch.rs         [NEW] color swatch chip (squircle + hex label)
        stat_row.rs       [NEW] label + value metadata row
        slider_row.rs     [NEW] label + gpui-component Slider in one line
        toggle_row.rs     [NEW] label + gpui-component Switch in one line

  wallmod/
    src/
      main.rs             (LOCKED)
      app/                (LOCKED)
      modules/            (LOCKED)
      render.rs           (LOCKED)
      wallpaper.rs        (LOCKED)
      ui/
        mod.rs            [SLIM DOWN] Keep WallmodView struct + Render impl only
        header.rs         [REFACTOR] Pill-shaped segmented tab control in center
        sidebar.rs        [REFACTOR] Thin dispatcher → per-page sidebar fn
        workspace.rs      [REFACTOR] Thin dispatcher → per-page content fn
        actions.rs        [NEW] Extracted action methods from mod.rs
        subscriptions.rs  [NEW] Extracted subscription setup from mod.rs
        gowall_tab.rs     (unchanged — already isolated)
        histogram.rs      (unchanged)
        stats.rs          (unchanged)
        swatches.rs       (unchanged)
        pages/
          mod.rs          [NEW] re-exports + shared image_placeholder helper
          home.rs         [NEW] Standard/LUT page content
          split_diff.rs   [NEW] before/after slider page content
          gallery.rs      [NEW] album grid page content
          code_render.rs  [NEW] silicon code render page content
          node_pipeline.rs [NEW] pipeline node graph page content
          terminal.rs     [NEW] terminal color sync page content
          telemetry.rs    [NEW] dashboard info page content
          palette_editor.rs [NEW] palette builder page content
          extract_color.rs [NEW] color extraction page content
        sidebars/
          mod.rs          [NEW] re-exports
          home.rs         [NEW] LUT selection + active palette sidebar
          split_diff.rs   [NEW] analytics + histogram sidebar
          gallery.rs      [NEW] search/filter/stats sidebar
          code_render.rs  [NEW] language/font/padding controls sidebar
          node_pipeline.rs [NEW] pipeline node controls sidebar
          terminal.rs     [NEW] terminal exporter controls sidebar
          telemetry.rs    [NEW] WCAG + histogram sidebar
          palette_editor.rs [NEW] RGB sliders + hex input sidebar
          extract_color.rs [NEW] kmeans cluster count sidebar
```

---

## 4. Phased Migration Plan

### Phase 1 — Theme Foundation
**Estimated time:** 1–2 hours  
**Risk:** Zero — additive only, no existing callers break.

**Goal:** Full Catppuccin Mocha + Latte design token system. Zero functional change.

**File to modify:** `crates/ui/src/theme.rs` → **Full rewrite**

**New struct shape:**
```rust
use gpui::Rgba;

pub enum ThemeMode { Dark, Light }

pub struct Theme {
    // ── Backgrounds ────────────────────────────────────────
    pub bg: Rgba,       // Mocha #1e1e2e | Latte #eff1f5
    pub mantle: Rgba,   // Mocha #181825 | Latte #e6e9ef
    pub surface0: Rgba, // Mocha #313244 | Latte #ccd0da
    pub surface1: Rgba, // Mocha #45475a | Latte #bcc0cc

    // ── Text ───────────────────────────────────────────────
    pub text: Rgba,     // Mocha #cdd6f4 | Latte #4c4f69
    pub subtext0: Rgba, // Mocha #a6adc8 | Latte #6c6f85

    // ── Accent / Semantic ──────────────────────────────────
    pub mauve: Rgba,    // Mocha #cba6f7 | Latte #8839ef  ← primary/active
    pub blue: Rgba,     // Mocha #89b4fa | Latte #1e66f5
    pub green: Rgba,    // Mocha #a6e3a1 | Latte #40a02b
    pub red: Rgba,      // Mocha #f38ba8 | Latte #d20f39
    pub yellow: Rgba,   // Mocha #f9e2af | Latte #df8e1d
    pub peach: Rgba,    // Mocha #fab387 | Latte #fe640b
}

impl Theme {
    pub fn dark() -> Self { /* Mocha hex values */ }
    pub fn light() -> Self { /* Latte hex values */ }
    pub fn for_mode(mode: ThemeMode) -> Self {
        match mode {
            ThemeMode::Dark  => Self::dark(),
            ThemeMode::Light => Self::light(),
        }
    }
}
```

**How callers use it:**
- `WallmodView` computes `let theme = Theme::for_mode(...)` at render time.
- `theme` is passed as `&Theme` into every page, sidebar, and component function.
- Components never call `cx.theme()` for wallmod-specific tokens — only for
  gpui-component widget styling (buttons, sliders) which stays unchanged.

**Acceptance criteria:** `cargo check` passes with zero warnings.

---

### Phase 2 — Shared Component Library
**Estimated time:** 2–3 hours  
**Risk:** Zero — new files only, nothing existing is touched.

**Goal:** Build the primitive widget vocabulary used by all pages. These are pure render
functions — no state, no side effects.

**Files to create under `crates/ui/src/components/`:**

| File | Signature | Description |
|:-----|:----------|:------------|
| `badge.rs` | `badge(label: &str, color: Rgba) -> impl IntoElement` | Floating pill with colored bg |
| `card.rs` | `card() -> Div` | Builder for rounded surface0 container + surface1 border |
| `dropzone.rs` | `dropzone(theme: &Theme) -> impl IntoElement` | Dashed-border drag target |
| `swatch.rs` | `swatch_chip(hex: &str, size: f32) -> impl IntoElement` | Squircle chip + hex label |
| `stat_row.rs` | `stat_row(theme: &Theme, label: &str, value: String) -> impl IntoElement` | Metadata row |
| `slider_row.rs` | `slider_row(theme, label, entity) -> impl IntoElement` | Label + Slider combo |
| `toggle_row.rs` | `toggle_row(theme, label, on, on_click) -> impl IntoElement` | Label + Switch combo |

**Shared rule:** These functions take `&Theme` and primitive values only.
No `WallmodView`, no `AppState`, no `Context` mutation. Pure view builders.

**Update `crates/ui/src/components/mod.rs`:**
```rust
pub mod badge;
pub mod card;
pub mod dropzone;
pub mod swatch;
pub mod stat_row;
pub mod slider_row;
pub mod toggle_row;

pub use badge::badge;
pub use card::card;
pub use dropzone::dropzone;
pub use swatch::swatch_chip;
pub use stat_row::stat_row;
pub use slider_row::slider_row;
pub use toggle_row::toggle_row;
```

**Acceptance criteria:** `cargo check` passes. No behavior changes in the running app.

---

### Phase 3 — Header Refactor (Pill Nav)
**Estimated time:** 2–3 hours  
**Risk:** Low — replaces visual tab presentation only; the `WorkspaceView` enum and
setter logic in `app/` are untouched.

**Goal:** Replace current tab row with a floating, pill-shaped segmented nav centered
in the top bar, matching the reference project's aesthetic.

**File:** `crates/wallmod/src/ui/header.rs`

**Target layout:**
```
┌────────────────────────────────────────────────────────────────┐
│  ⬡ wallmod  │  Home · Split Diff · Gallery · Code · Pipeline  │  ☀ — ⬜ ✕  │
└────────────────────────────────────────────────────────────────┘
```

**Implementation steps:**

1. **Extract window chrome** into `fn window_controls(view, cx) -> impl IntoElement`
   at bottom of `header.rs`. Contains: min, max, close buttons with existing click handlers.

2. **Extract theme toggle** into `fn theme_toggle(view, cx) -> impl IntoElement`.
   Contains: existing sun/moon icon button + `gpui_component::Theme::change()` call.

3. **Build nav pill** — a new `fn nav_pill(view, cx) -> impl IntoElement`:
   ```rust
   // Renders a rounded container holding tab segments
   // Active tab:   bg(theme.mauve), text white
   // Inactive tab: bg transparent, text(theme.subtext0), hover bg(theme.surface1)
   // On click: updates view.app.workspace_view and calls cx.notify()
   ```
   Uses the 6 primary `WorkspaceView` variants:
   `Standard → "Home"`, `SplitDiff → "Split Diff"`, `Albums → "Gallery"`,
   `CodeRender → "Code Render"`, `NodePipeline → "Pipeline"`, `Gowall → "Terminal"`

4. **Compose in `render_header`:**
   ```rust
   h_flex()
       .child(logo_section())
       .child(nav_pill(view, cx))   // centered
       .child(
           h_flex()
               .child(loading_status(view))
               .child(theme_toggle(view, cx))
               .child(window_controls(view, cx))
       )
   ```

**What does NOT change:**
- `on_mouse_down → window.start_window_move()` drag handler.
- The loading `Spinner` + `Progress` status indicator.
- The `is_dark_mode` → `gpui_component::Theme::change()` toggle logic.
- The underlying `view.app.workspace_view` field and its type.

**Acceptance criteria:** `cargo run` shows the new pill nav; clicking each segment switches
the workspace view correctly.

---

### Phase 4 — Pages Directory (Workspace Extraction)
**Estimated time:** 3–5 hours  
**Risk:** Low — pure file restructuring, zero logic changes.

**Goal:** Extract each `WorkspaceView` arm out of the 1,330-line `workspace.rs` monolith
into its own file under `src/ui/pages/`.

**Strategy — Extract, Don't Rewrite:**
For each page, the process is **mechanical**:
1. Find the `WorkspaceView::Foo => { ... }` match arm in `workspace.rs`.
2. Cut the entire body into `src/ui/pages/foo.rs`:
   ```rust
   use crate::ui::WallmodView;
   use gpui::*;
   use gpui_component::{h_flex, v_flex, ActiveTheme, StyledExt};

   pub fn render(view: &mut WallmodView, cx: &mut Context<WallmodView>) -> impl IntoElement {
       // pasted body — exactly as it was
   }
   ```
3. Replace the cut arm in `workspace.rs` with:
   `WorkspaceView::Foo => pages::foo::render(view, cx).into_any_element()`
4. Run `cargo check`. Fix any moved `use` statements. Move to next page.

**Order of extraction (simplest first to build confidence):**

| Step | New File | WorkspaceView Arm |
|:----:|:---------|:------------------|
| 4.1 | `pages/telemetry.rs` | `WorkspaceView::Telemetry` |
| 4.2 | `pages/extract_color.rs` | `WorkspaceView::ExtractColor` |
| 4.3 | `pages/palette_editor.rs` | `WorkspaceView::PaletteEditor` |
| 4.4 | `pages/gallery.rs` | `WorkspaceView::Albums` |
| 4.5 | `pages/terminal.rs` | `WorkspaceView::Gowall` |
| 4.6 | `pages/node_pipeline.rs` | `WorkspaceView::NodePipeline` |
| 4.7 | `pages/split_diff.rs` | `WorkspaceView::SplitDiff` |
| 4.8 | `pages/code_render.rs` | `WorkspaceView::CodeRender` |
| 4.9 | `pages/home.rs` | `WorkspaceView::Standard` + `WorkspaceView::FavoriteColors` |

**After all extractions,** `workspace.rs` becomes a ~30-line thin dispatcher:
```rust
pub mod pages;

pub fn render_workspace(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> impl IntoElement {
    match view.app.workspace_view {
        WorkspaceView::Standard     => pages::home::render(view, cx).into_any_element(),
        WorkspaceView::SplitDiff    => pages::split_diff::render(view, cx).into_any_element(),
        WorkspaceView::Albums       => pages::gallery::render(view, cx).into_any_element(),
        WorkspaceView::CodeRender   => pages::code_render::render(view, cx).into_any_element(),
        WorkspaceView::NodePipeline => pages::node_pipeline::render(view, cx).into_any_element(),
        WorkspaceView::Telemetry    => pages::telemetry::render(view, cx).into_any_element(),
        WorkspaceView::ExtractColor => pages::extract_color::render(view, cx).into_any_element(),
        WorkspaceView::PaletteEditor => pages::palette_editor::render(view, cx).into_any_element(),
        WorkspaceView::Gowall       => pages::terminal::render(view, cx).into_any_element(),
        WorkspaceView::FavoriteColors => pages::home::render_favorites(view, cx).into_any_element(),
    }
}
```

**Acceptance criteria after each step:** `cargo check` passes before moving to next arm.

---

### Phase 5 — Sidebars Directory (Sidebar Extraction)
**Estimated time:** 3–4 hours  
**Risk:** Low — identical strategy to Phase 4.

**Goal:** Mirror Phase 4 for `sidebar.rs` (1,157 lines → ~30-line dispatcher).

**Strategy:** Same mechanical extract-and-replace as Phase 4.

| Step | New File | Sidebar Arm |
|:----:|:---------|:------------|
| 5.1 | `sidebars/home.rs` | Primary LUT + palette sidebar |
| 5.2 | `sidebars/split_diff.rs` | Analytics sidebar |
| 5.3 | `sidebars/gallery.rs` | Search/filter sidebar |
| 5.4 | `sidebars/code_render.rs` | Language/font controls |
| 5.5 | `sidebars/node_pipeline.rs` | Pipeline node controls |
| 5.6 | `sidebars/terminal.rs` | Terminal exporter controls |
| 5.7 | `sidebars/telemetry.rs` | WCAG + histogram |
| 5.8 | `sidebars/palette_editor.rs` | RGB sliders + hex input |
| 5.9 | `sidebars/extract_color.rs` | Kmeans cluster count |

**After Phase 5,** `sidebar.rs` = ~30-line dispatcher, same pattern as `workspace.rs`.

---

### Phase 6 — Visual Polish Pass
**Estimated time:** 4–6 hours  
**Risk:** Low-medium — visual changes only, no state/logic mutations.

**Goal:** Apply reference project aesthetic to the most visible pages. This is where the
**WOW factor** gets delivered.

#### 6.1 — Home Page (`pages/home.rs` + `sidebars/home.rs`)

**Sidebar changes:**
- `SOURCE IMAGE` section: Swap existing browse button for the `dropzone` component.
  Style: `surface0` bg, dashed `surface1` border, centered icon + "Drop wallpaper or click to browse".
- `COLOR ENGINE` section: Each palette row shows **5 miniature `swatch_chip` circles**
  (first 5 colors from `ThemeSource::get_shades()`). Active row has `mauve` background pill.
- `ACTIVE PALETTE` section: **6 large squircle `swatch_chip` components** in a 2×3 grid
  with hex codes beneath — sourced from `view.app.theme_source.get_shades()`.
- `APPLY OPTIONS` section: `toggle_row` for "Preserve Luma" and "Set as Wallpaper".
  Add a WCAG contrast `badge` in green ("AA Pass") or red ("Fail").

**Workspace changes:**
- Image canvas: Wrap in `rounded_xl()` + `overflow_hidden()`. Add a subtle shadow.
- Metadata footer: Replace raw text with `stat_row` components:
  Resolution | File Size | Processing Time | Absolute Path.
- Progress overlay: When `AppState::Loading`, render a `badge`-styled pill
  with `absolute` position at `bottom_8()`, `left_50%`, centered. Shows "73% Applying palette..."

#### 6.2 — Split Diff Page (`pages/split_diff.rs` + `sidebars/split_diff.rs`)

**Sidebar changes:**
- `ANALYTICS` section: Embed `render_histogram(...)` inside a `card` component.
  Show processing time as `stat_row`.

**Workspace changes:**
- Floating `badge("BEFORE", theme.blue)` — `absolute`, `top_2()`, `left_2()`.
- Floating `badge("AFTER", theme.green)` — `absolute`, `top_2()`, `right_2()`.
- Slider grip: Small `div()` circle with `surface1` bg, `rounded_full()`, centered on divider.
- Footer split-percent pills: `10%`, `30%`, `50%`, `70%`, `90%` as pill toggle chips.
  Active = `bg(theme.mauve)` + white text. Inactive = `bg(theme.surface0)` + subtext0.

#### 6.3 — Gallery Page (`pages/gallery.rs`)

- Album cards: Use `card()` component. Add folder icon + `badge` showing image count.
- Thumbnail grid: Each thumbnail on hover shows semi-transparent `surface0` overlay
  + "Apply" pill in bottom-right corner.
- Format filter: `PNG` | `JPG` | `WEBP` | `AVIF` pills. Active = `bg(theme.mauve)`. Inactive = `surface1`.

#### 6.4 — Global Aesthetic Tweaks (All Pages)
- All section label headers: `.text_xs().font_weight(600).text_color(theme.subtext0).uppercase()`
- All panel containers: `card()` → `.bg(theme.surface0).border_1().border_color(theme.surface1).rounded_xl()`
- All primary action buttons: `.bg(theme.mauve).text_color(white).rounded_full()`
- Sidebar width: fixed `w(px(260.0))`, bg `theme.mantle`.

---

### Phase 7 — mod.rs Slim-Down
**Estimated time:** 1–2 hours  
**Risk:** Low — pure code movement within the same crate.

**Goal:** Reduce `ui/mod.rs` from 831 lines to under 200 lines.

**Step 7.1 — Extract action methods to `ui/actions.rs`:**

Move these `impl WallmodView` methods:
- `trigger_async_processing`
- `trigger_node_processing`
- `trigger_async_extraction`
- `open_image_from_path`
- `open_image_dialog`
- `copy_palette_to_clipboard`

New file `ui/actions.rs`:
```rust
use super::WallmodView;
use gpui::*;

impl WallmodView {
    pub fn trigger_async_processing(&mut self, cx: &mut Context<Self>, msg: &str) { ... }
    // ... rest of the moved methods
}
```

**Step 7.2 — Extract subscriptions to `ui/subscriptions.rs`:**

Move all `cx.subscribe(...)` calls from `WallmodView::new()` into:
```rust
pub fn setup_subscriptions(
    view: &mut WallmodView,
    cx: &mut Context<WallmodView>,
) -> Vec<Subscription> { ... }
```

`WallmodView::new()` then calls: `subscriptions: setup_subscriptions(&mut this, cx)`

**Step 7.3 — Final `mod.rs` shape:**
```rust
pub mod actions;
pub mod subscriptions;
pub mod gowall_tab;
pub mod header;
pub mod histogram;
pub mod sidebar;
pub mod swatches;
pub mod workspace;

use crate::app::WallmodApp;
use gpui::*;
use gpui_component::{...};

pub struct WallmodView {
    pub app: WallmodApp,
    // ... all Entity<SliderState> fields (UNCHANGED)
    pub subscriptions: Vec<Subscription>,
}

impl WallmodView {
    pub fn new(window: &mut gpui::Window, cx: &mut Context<Self>) -> Self { ... }
}

impl Render for WallmodView {
    fn render(&mut self, _window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .flex()
            .flex_col()
            .size_full()
            .bg(cx.theme().background)
            .child(header::render_header(self, cx))
            .child(
                div()
                    .flex()
                    .flex_row()
                    .flex_1()
                    .min_h(gpui::px(0.))
                    .child(sidebar::render_sidebar(self, cx))
                    .child(workspace::render_workspace(self, cx)),
            )
    }
}
```

**Acceptance criteria:** `ui/mod.rs` is under 200 lines. `cargo check` passes.

---

## 5. Safety Rules

| # | Rule | Why |
|:--|:-----|:----|
| 1 | `cargo check` must pass after every single file change | Prevents cascading breakage |
| 2 | Never move a fn that spawns tokio tasks or writes to disk | Keep async logic in `app/` only |
| 3 | All new page/sidebar fns take `(&mut WallmodView, &mut Context<WallmodView>)` | Matches existing pattern, no new abstractions |
| 4 | The `WallmodView` struct fields are never renamed or reordered | GPUI `Entity` subscriptions are bound by field name |
| 5 | No new `Cargo.toml` dependencies are added | All needed crates are already in the workspace |
| 6 | One phase = one git commit | Clean rollback boundary after each phase |

---

## 6. Verification Checklist

After all phases are complete:

- [ ] `cargo check --workspace` → zero errors, zero warnings
- [ ] `cargo run -p wallmod` → app launches, all 10 workspace views navigate correctly
- [ ] Phase 1: Catppuccin tokens visible on all pages in dark mode
- [ ] Phase 1: Light mode toggle applies Latte tokens correctly
- [ ] Phase 3: Pill nav centered in header; active tab highlighted with `mauve` background
- [ ] Phase 4–5: `workspace.rs` and `sidebar.rs` are each under 50 lines (dispatchers only)
- [ ] Phase 6: Home sidebar shows dropzone + palette rows with color dot previews
- [ ] Phase 6: Split diff shows floating BEFORE/AFTER badges
- [ ] Phase 6: Gallery shows format filter pills and thumbnail hover overlay
- [ ] Phase 7: `ui/mod.rs` is under 200 lines
- [ ] No regressions: image processing, LUT grading, file picker, export, wallpaper setting all work

---

## 7. Execution Order Summary

```
Phase 1  →  crates/ui/src/theme.rs                         [REWRITE, ~2h]
Phase 2  →  crates/ui/src/components/{badge,card,...}.rs    [CREATE 7 files, ~3h]
Phase 3  →  crates/wallmod/src/ui/header.rs                 [REFACTOR, ~3h]
Phase 4  →  crates/wallmod/src/ui/pages/*.rs                [CREATE 9 files, ~5h]
Phase 5  →  crates/wallmod/src/ui/sidebars/*.rs             [CREATE 9 files, ~4h]
Phase 6  →  pages/home, split_diff, gallery + polish        [POLISH, ~6h]
Phase 7  →  ui/{mod,actions,subscriptions}.rs               [SLIM, ~2h]
```

**Total estimated new/modified files:** ~37 files
**Total files left completely untouched:** ~25 files (all backend, all app logic)
**Risk level:** Low — purely additive restructuring, zero logic moves across crate boundaries
**Estimated total time:** 4–6 focused work sessions

---

## 8. Rollback Strategy

Each phase ends with a clean git commit. Rollback is trivial:

```bash
# After each phase, commit:
git add crates/wallmod/src/ui/ crates/ui/src/
git commit -m "feat(ui): Phase N — <description>"

# To rollback one phase:
git revert HEAD

# To rollback multiple phases:
git checkout <phase-N-1-commit-sha> -- crates/wallmod/src/ui/ crates/ui/src/
```

The app stays in a working, runnable state between every phase.
