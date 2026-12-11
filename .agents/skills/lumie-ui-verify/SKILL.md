---
name: lumie-ui-verify
description: Design invariants and automated `--screenshot` visual verification workflow for LumiePlayer's `egui` Monokai Studio UI, floating OS dialogs, timeline/waveform widgets, and Vietnamese Roboto fonts. Use when modifying files under `lumie-player/src/ui/` or `src/app.rs` layout.
---

# LumiePlayer UI Verification Workflow

## 1. Non-Negotiable UI Rules

- **Locked Monokai Dark Theme (`src/ui/theme.rs`):** Keep `Theme::Dark` and `Theme::Light` mapped identically to the Monokai palette; never let Windows Light mode override UI visuals.
- **Fonts & Glyphs:** Vietnamese text relies on embedded `assets/fonts/Roboto-Regular.ttf` and `Roboto-Medium.ttf`. Do not use obscure Unicode symbols (`＋`, `✕`, `ⓘ`, `⇄`, `□`) that render as tofu boxes; use ASCII/standard labels verified in Roboto.
- **Popups Over Video:** Keep dialogs (`about_dialog.rs`, `hotkey_dialog.rs`, `metadata_dialog.rs`, `timecode_dialog.rs`) using `ctx.show_viewport_immediate` (with `is_embedded` fallback) and keep viewport right-click menu on Win32 `TrackPopupMenu` (`platform::show_viewport_context_menu`).
- **Removed Elements:** Do not reintroduce `Overlay` compare mode, `Load`/`Save` playlist buttons, or the bottom-bar `Stereo VU Meter` unless explicitly requested.
- **Timeline / Waveform Priority:** Keep `resolve_timeline_hit_target` prioritizing Playhead Cap and Current Time badge ahead of Loop A-B handles/segments.

## 2. Automated Screenshot Verification

Build or use the latest binary and pass `--screenshot <png_path>` (handled in `src/app.rs` at frame 10, then closes automatically):

```powershell
cd d:\LONGHT\AI\MVP_AG_Rust\lumie-player
cargo build --release
..\dist\windows\LumiePlayer.exe --screenshot ..\test_shot.png
```

Wait for exit, inspect `test_shot.png` visually (Monokai colors, playhead cap + badge placement, left-aligned playlist truncation, toolbar button uniformity, no glyph boxes), and delete `test_shot.png` when done.
