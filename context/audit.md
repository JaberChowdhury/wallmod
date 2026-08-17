# Wallmod Audit Report

## Findings Table

| #   | Finding                                                                              | Category    | Impact                                                                                                          | Effort | Risk | Evidence                                                     |
| --- | ------------------------------------------------------------------------------------ | ----------- | --------------------------------------------------------------------------------------------------------------- | ------ | ---- | ------------------------------------------------------------ |
| 1   | **[CORRECTNESS-01]** Terminal exporters cause data loss by overwriting entire config | Correctness | Users lose their entire custom terminal configuration (fonts, keybinds, etc.) when exporting a theme.           | M      | MED  | `crates/backend/src/exporter.rs:49`, `84`                    |
| 2   | **[COVERAGE-01]** Add characterization tests for core application state and pipeline | Tests       | Zero test coverage for critical paths like `process_image_sync`, risking silent regressions on refactors.       | M      | LOW  | `crates/wallmod/src/app/mod.rs:60`, `shader_pipeline.rs:184` |
| 3   | **[TECHDEBT-01]** Decouple UI state from core application logic                      | Tech Debt   | Violates explicit separation goals; centralizes UI and business logic in a 160-field God object (`WallmodApp`). | L      | HIGH | `crates/wallmod/src/app/mod.rs:60`, `state.rs:80`            |
| 4   | **[TECHDEBT-02]** Split massive GPUI components into modular widgets                 | Tech Debt   | 147KB and 91KB files make UI presentation layer extremely difficult to read and maintain.                       | M      | MED  | `crates/wallmod/src/ui/workspace.rs`, `sidebar.rs`           |
| 5   | **[DEPENDENCY-01]** Update pinned GPUI git dependencies                              | Deps        | Staying on an old commit blocks upstream performance/bug fixes from the Zed repository.                         | M      | HIGH | `Cargo.toml:11`                                              |
| 6   | **[DEPENDENCY-02]** Update wgpu to current major version                             | Deps        | Falling behind major releases makes future upgrades significantly harder due to API breaking changes.           | M      | MED  | `crates/wallmod/Cargo.toml:26`                               |
| 7   | **[DX-01]** Add `.env.example` for sidecar dependencies                              | DX          | Onboarding friction: API keys are expected for OCR/AI features without documentation of required formats.       | S      | LOW  | `gowall_src/config/env.go:15-29`                             |
| 8   | **[DX-02]** Cache cargo registry and targets in release CI job                       | DX          | Slower release pipelines and wasted CI minutes because it compiles entirely from scratch.                       | S      | LOW  | `.github/workflows/ci.yml:61-112`                            |

_(Note: [DX-03] "Establish baseline test coverage" was deduplicated into [COVERAGE-01].)_

---

## Direction — Where to take this next

**[DIR-01] Implement text chunking for OCR/LLM pipelines**

- **Evidence**: `crates/wallmod/gowall_src/internal/providers/pipeline.go:143` contains a `TODO: make sure to split the text into chunks if they surpass 4096 (MaxTokens)`.
- **Trade-offs**: AI features will silently fail when users pass large or dense images. Fixing this adds complexity to the Go sidecar pipeline but significantly improves reliability for edge cases.

**[DIR-02] Expand terminal exporters to match stated Go sidecar targets**

- **Evidence**: `crates/backend/src/exporter.rs` implements Alacritty and Kitty, but `gowall_src/internal/image/image.go:63` references `wezterm`, `ghostty`, and `konsole`.
- **Trade-offs**: The current implementation has an asymmetric feature surface. Adding these exporters makes the product more universally appealing to Linux ricers using other popular modern terminals, with minimal development effort needed.
