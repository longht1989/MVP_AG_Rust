# LumiePlayer (`MVP_AG_Rust`) — Codex Agent Rules

This repository contains **LumiePlayer**, a native Windows 10/11 x64 desktop application for frame-accurate video inspection, audio waveform visualization, and dual-video comparison built with **Rust (2024 edition)**, `eframe` / `egui` (`glow` OpenGL backend), `libmpv` (Direct3D 11 via Win32 child `HWND`), and `ffmpeg` / `ffprobe` subprocesses.

## 1. License & Security Rules (Non-Negotiable)

- **GPL-3.0-or-later:** Preserve the project license, third-party notices, and corresponding source for distributed runtimes. Keep `publish = false` in `lumie-player/Cargo.toml` unless crates.io publication is requested.
- **OSS Attribution:** Whenever adding or updating crates, embedded fonts, or native binaries, update `THIRD_PARTY_LICENSES.md` and `lumie-player/src/ui/about_dialog.rs` accordingly.
- **Gitignore Discipline:** Never force-add binaries or build artifacts excluded by `.gitignore` (`target/`, `dist/windows/*.exe`, `dist/windows/*.dll`, `dist/*.zip`, `*.log`, `test_shot.png`).

## 2. Environment, Build & Test Commands

Run commands from `d:\LONGHT\AI\MVP_AG_Rust\lumie-player` on Windows PowerShell (`x86_64-pc-windows-msvc`):

```powershell
# Type-check & compile
cargo check

# Run unit & integration tests (requires dist/windows/libmpv-2.dll, ffmpeg.exe, ffprobe.exe)
cargo test

# Run debug app
cargo run

# Build optimized release binary (produces target/release/lumie-player.exe)
cargo build --release
```

- **Release deployment:** Copy `lumie-player/target/release/lumie-player.exe` to `dist/windows/LumiePlayer.exe` (keeping `libmpv-2.dll`, `ffmpeg.exe`, `ffprobe.exe` alongside it).
- **Disk-space hygiene:** `lumie-player/target/` grows quickly (~8 GB). Notice `build.rs` copies the 3 runtime binaries (~338 MB) from `dist/windows/` into `target/<profile>/` only when stale (never into `OUT_DIR`). Run `cargo clean` after verifying release builds if disk space needs reclaiming.
- **Automated UI screenshot:** `LumiePlayer.exe --screenshot <output.png>` captures frame 10 and exits cleanly.

## 3. Architectural & Platform Invariants

Do **not** violate these hard-won constraints without reading `docs/CODEX_HANDOFF.md`:

1. **Win32 Child HWND Video Hosting (`src/utils/platform.rs` & `src/services/mpv_controller.rs`):**
   - `parent_hwnd` MUST keep `WS_CLIPCHILDREN` so `egui`/`glow` OpenGL never paints over child video windows.
   - Video HWNDs (`LumieVideoHostClass`) MUST have `hbrBackground = NULL`, `WM_ERASEBKGND => 1`, and `WM_NCHITTEST => HTTRANSPARENT` (no `WS_EX_TRANSPARENT` paint recursion).
   - `MpvController::attach_wid` MUST keep `vo=gpu`, `gpu-api=d3d11`, `gpu-context=d3d11`, `d3d11-flip=no`, and disable mpv OSD (`osd-bar=no`, `osd-on-seek=no`, `osc=no`, `osd-level=0`).
   - Hidden `hwnd_b` / `hwnd_divider` MUST be hidden AND moved off-screen `(-10000, -10000, 1, 1)` to prevent 1px edge artifacts; viewport coordinates must use `floor`/`ceil` rounding.
   - In `video_viewport.rs`, do **not** call `painter.rect_filled` behind active video HWNDs.

2. **Z-Order & Native Popups:**
   - All dialogs (`hotkey_dialog.rs`, `metadata_dialog.rs`, `about_dialog.rs`, `timecode_dialog.rs`) use `ctx.show_viewport_immediate` (unless `is_embedded` for `--screenshot` mode) so background D3D11 video stays visible and playing. Do not reintroduce `host.hide_all()` on dialog open.
   - Right-click context menus over the video viewport MUST use Win32 `TrackPopupMenu` (`show_viewport_context_menu` in `platform.rs`), not egui popups, because top-level `#32768` menus float above child HWNDs.
   - Compare split divider uses a dedicated Win32 child window `hwnd_divider` (`HWND_TOP`, `HTTRANSPARENT`).

3. **FFmpeg / FFprobe Subprocesses (`src/services/ffmpeg_service.rs`, `waveform_service.rs`):**
   - All Windows subprocesses MUST set `.creation_flags(0x08000000)` (`CREATE_NO_WINDOW`).
   - Waveform extraction MUST keep `Stdio::null()` on `stderr` to avoid pipe-buffer deadlocks on large files, use `aresample=100,aformat=sample_fmts=s16:channel_layouts=mono`, and delete 0-byte `.wf` cache files before re-extracting.

4. **UI Theme, Fonts & Removed Features (`src/ui/`):**
   - Theme is locked to **Monokai Pro Dark** (`src/ui/theme.rs`), ignoring Windows OS Light/Dark preference; Windows titlebar uses DWM immersive dark mode (`enable_window_dark_mode`).
   - Vietnamese text relies on embedded `assets/fonts/Roboto-Regular.ttf` and `Roboto-Medium.ttf` (`include_bytes!`). Avoid obscure Unicode symbols (`＋`, `✕`, `ⓘ`, `⇄`, `□`) that lack glyphs; stick to verified ASCII/UI labels.
   - **Intentionally removed features** (do not re-add unless explicitly requested): `Overlay` compare mode, `Load`/`Save` playlist buttons, and `Stereo VU Meter` in the bottom control bar.

5. **Timeline, Waveform & Viewport Interaction Invariants:**
   - Hit-test priority (`resolve_timeline_hit_target` in `timeline.rs`, shared with `waveform_widget.rs`): **Playhead Cap (`±10px`) -> Current Time Badge -> Loop Edge A/B (`14px` + `press_origin` lock) -> Loop Segment -> Track Empty**.
   - Loop A-B auto-clears on `load_video_a`, auto-swaps live when `A > B`, and `Space` replays from `0` (or Loop A) when at EOF or Loop B boundary.
   - Zoomed viewport pan uses inverted Hand-Tool axes (`action.pan_delta = Some((-pan_x, -pan_y))`) with `CursorIcon::Grab` / `Grabbing`.

6. **Executable Icon & Windows Shell Integration:**
   - `build.rs` MUST keep `println!("cargo:rustc-link-arg-bin=lumie-player={}", res_lib.display())` so MSVC linker does not strip `resource.lib` (and does not break `cargo test`).
   - Windows "Open with" uses per-user `HKCU` ProgID `LumiePlayer.Video` + `OpenWithProgids` (`REG_NONE`) + `RegisteredApplications`.

## 4. Reference Docs & Project Workflows (Skills)

- **Distilled Architecture & Knowledge Base:** Read `docs/CODEX_HANDOFF.md` for full module mapping, past bug root causes, and stale-doc warnings.
- **Project-Specific Skills (`.agents/skills/`):**
  - `$lumie-build-release` — Test, release build, `dist/windows/LumiePlayer.exe` sync, and workspace disk hygiene.
  - `$lumie-ui-verify` — UI conventions & automated `--screenshot` visual verification.
  - `$lumie-win32-mpv-debug` — Win32 HWND, `libmpv` FFI, `ffmpeg` subprocess, crash log, and hit-test debugging.
- **General Engineering Skills (`~/.agents/skills/`):** Prefer `systematic-debugging`, `test-driven-development`, `concise-planning`, `lint-and-validate`, `ui-states`, `ui-review`, and `git-pushing` when applicable.
