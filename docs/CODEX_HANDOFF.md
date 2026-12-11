# LumiePlayer (`MVP_AG_Rust`) — Distilled Knowledge & Codex Handoff

> **Purpose:** Complete technical handoff from Antigravity to OpenAI Codex so development can continue seamlessly without re-discovering architectural decisions, Win32/libmpv/egui pitfalls, or superseded legacy docs.

---

## 1. Project Status & Scope

- **Product:** **LumiePlayer** — native Windows 10/11 x64 (`x86_64-pc-windows-msvc`) desktop application for frame-accurate video preview, audio waveform inspection, and dual-video comparison (Single, Side-by-Side, Split/Wipe).
- **Current Milestone:** All 4 phases of `archive/migration_plan_rust.md` and all 34 items in `archive/update_bug.md` are marked complete; legacy C#/WPF source and `bin/` were removed in commit `c75f27b`, and `build.rs` was optimized to avoid duplicating ~338 MB of runtime binaries into `OUT_DIR`.
- **License:** GPL-3.0-or-later (`LICENSE`, `Cargo.toml` keeps `publish = false`). Third-party OSS components are documented in `THIRD_PARTY_LICENSES.md` and `lumie-player/src/ui/about_dialog.rs`.

---

## 2. Historical Docs vs. Current Truth (Important Warnings)

Older planning/log files remain in docs/archive/ and `lumie-player/` for history, but **some parts are superseded**. Always trust actual source files over older docs:

| Document | Still Valuable For | Superseded / Outdated Parts |
|---|---|---|
| `archive/master_plan.md` | Original product conventions (`Time` vs `Timecode` vs `Frame`, `In-Out` vs `A/B` video) | Mentions Overlay compare and playlist save/open which were later changed/removed |
| `archive/migration_plan_rust.md` | Original C# → Rust design rationale & data model intent | Mentions `CompareLayout::Overlay`, `Tab` flip, `egui_glow` texture rendering (replaced by Win32 child `HWND` + `d3d11`) |
| `archive/ui_update.md` | Native floating dialogs (`ctx.show_viewport_immediate`), edge-to-edge timeline, floating time badge | Mentions `Stereo VU Meter` (later removed) and `Overlay` |
| `lumie-player/README.md` | Quick overview | Lists outdated filenames (`src/render/video_host.rs`, `waveform_view.rs`, `playlist_view.rs`, `jump_dialog.rs`, `coordinator.rs`) |
| `archive/update_bug.md` | Accurate chronological root-cause & fix log (#1–#34) | Very long (50 KB); distilled into Section 4 below |

---

## 3. Verified Codebase Map

### Repository Root (`d:\LONGHT\AI\MVP_AG_Rust\`)
- `AGENTS.md` — Primary Codex rules & invariants (auto-loaded by Codex).
- `lumie-player/` — Main Rust crate (`edition = "2024"`).
- `dist/windows/` — Local Windows x64 runtime folder (gitignored `.exe`/`.dll`):
  - `LumiePlayer.exe`, `libmpv-2.dll`, `ffmpeg.exe`, `ffprobe.exe`
  - `register_open_with.ps1`, `unregister_open_with.ps1` (tracked in git)
- `test_samples/` — Sample media files (`sample_A_30fps.mp4`, `sample_B_60fps.mp4`, `sample_C_noaudio.mkv`, plus gitignored `2026-11-19 16-48-47.mkv`).
- `.agents/skills/` — Repo-local Codex workflow skills (`lumie-build-release`, `lumie-ui-verify`, `lumie-win32-mpv-debug`).

### Rust Crate (`lumie-player/src/`)
- `main.rs` — Calls `crash_handler::setup_crash_handler()`, initializes `tracing_subscriber`, embeds `assets/favicon.png`, launches `eframe::run_native` (`LumieApp`).
- `lib.rs` — Exposes library modules for integration tests (`tests/test_services.rs`, `tests/test_render.rs`).
- `app.rs` — Central `LumieApp` (`eframe::App`): custom Roboto fonts, `setup_monokai_theme`, Tokio runtime + `crossbeam_channel` `AsyncEvent` loop, keyboard/playlist shortcuts, drag-and-drop, watched-folder sync (1s interval), `--screenshot <path>` capture, deferred `pending_initial_files` loading after `attach_wid`.
- `models/`
  - `app_settings.rs` — `AppSettings` persisted to `settings.json`.
  - `compare_session.rs` — Compare session data model.
  - `hotkey_binding.rs` — Key chord definitions & display formatting.
  - `media_item.rs` — Playlist item (`duration_text()` returns empty string when duration <= 0).
  - `media_metadata.rs` — Probe results (`width`, `height`, codec, fps, audio info, `raw_json`).
- `services/`
  - `mpv_controller.rs` — Raw `libmpv-sys` FFI wrapper (`MpvController`): D3D11 child `HWND` (`attach_wid`), observed properties (`time-pos`, `duration`, `pause`, `estimated-vf-fps`, `eof-reached`), zoom (`log2`), pan, `ab-loop-a/b`, frame stepping.
  - `playback_coord.rs` — `PlaybackCoordinator`: `ViewMode` (`Single`, `Compare`), `AudioSource` (`VideoA`, `VideoB`, `Mute`), `LoopMode` (`Once`, `Loop`), offset B, EOF/Loop-B replay in `play()` / `toggle_play_pause()`, `clear_loop`, `shift_loop_range`, `resize_loop_start`, `resize_loop_end`, drift sync.
  - `ffmpeg_service.rs` — Async `tokio::process::Command` calls to `ffprobe.exe` / `ffmpeg.exe` with `CREATE_NO_WINDOW`.
  - `waveform_service.rs` — Memory + disk `.wf` waveform cache (SHA-256 of lowercase path, supporting both lowercase & uppercase hex hashes; auto-deletes 0-byte corrupt cache).
  - `hotkey_manager.rs` — Default bindings (including `,` / `.` / `/` for Loop In / Out / Clear, `F`/`F11` Fullscreen, `Ctrl+O` / `Ctrl+Shift+O`, `W`, `P`, `I`, `M`, `F1`, `Ctrl+G`) + custom overrides.
  - `settings_service.rs` — Reads/writes `%APPDATA%\WindowsVideoPreview\settings.json`.
- `state/`
  - `app_state.rs` — `AppState`, `CompareLayout` (`SideBySide`, `SplitWipe`), `replace_playlist_with_folder`, `folder_sync_enabled`, dialog flags, `--screenshot` frame counter.
  - `split_wipe.rs` — `SplitWipeState`, `SplitOrientation` (`Vertical`, `Horizontal`).
- `ui/`
  - `theme.rs` — Monokai Pro color constants (`MONOKAI_BG`, `MONOKAI_PANEL`, `MONOKAI_CYAN`, `MONOKAI_YELLOW`, `MONOKAI_GREEN`, etc.) and `setup_monokai_theme` (locks both `Theme::Dark` and `Theme::Light` to Dark Monokai).
  - `toolbar.rs` — Top navigation/controls (Video A/B, Compare toggle & layout, Zoom % + Reset, Waveform, Playlist, Metadata, Hotkeys, About, Fullscreen).
  - `video_viewport.rs` — Viewport layout, `compute_split_ratio`, Hand-Tool zoom/pan, Win32 right-click context menu trigger, drag-and-drop zone detection.
  - `timeline.rs` — 42px edge-to-edge canvas, `draw_playhead_cap`, `compute_current_time_badge_rect`, `resolve_timeline_hit_target`, Loop A-B glow + live swap, transport/speed/volume controls (active volume in `MONOKAI_CYAN`).
  - `waveform_widget.rs` — Mirrored waveform canvas sharing `resolve_timeline_hit_target`, `draw_playhead_cap`, and Loop A-B badges/drag logic.
  - `playlist_panel.rs` — Left-aligned truncated filenames + hover tooltip, `+ Folder`, `Sync: ON/OFF`, keyboard navigation (`ArrowUp`/`ArrowDown`/`Enter` with `scroll_to_me`).
  - `about_dialog.rs`, `hotkey_dialog.rs`, `metadata_dialog.rs`, `timecode_dialog.rs` — Native floating OS windows via `ctx.show_viewport_immediate` (with embedded fallback when `is_embedded` is true during `--screenshot`); `about_dialog.rs` also hosts Windows "Open with" register/unregister UI.
- `utils/`
  - `platform.rs` — `VideoHost` (Win32 parent `WS_CLIPCHILDREN`, `LumieVideoHostClass`, `hwnd_a`, `hwnd_b`, `hwnd_divider`, `SetWindowRgn`, DWM dark mode, `WM_SETICON`), `show_viewport_context_menu` (`TrackPopupMenu`), `get_open_with_status` / `register_open_with` / `unregister_open_with` (`LumiePlayer.Video` ProgID).
  - `crash_handler.rs` — Dual-layer Rust panic hook + Win32 SEH `SetUnhandledExceptionFilter`; writes `crash_YYYYMMDD_HHmmss.log` (beside exe or AppData fallback, retaining max 20 logs) and displays Win32 `MessageBoxW`.
  - `timecode.rs` — `format_timecode`, `calculate_frame`, `calculate_total_frames`, `parse_jump_target`.
  - `error.rs` — `LumieError` (`thiserror`).

### Runtime Data & Config Locations (Windows)
- **Settings:** `%APPDATA%\WindowsVideoPreview\settings.json` (note legacy directory name `WindowsVideoPreview` kept intentionally for compatibility).
- **Waveform Cache:** `%LOCALAPPDATA%\WindowsVideoPreview\WaveformCache\<sha256>.wf`.
- **Crash Logs:** `<exe_dir>\crash_YYYYMMDD_HHmmss.log` (or AppData fallback).
- **Registry (Per-User Open With, no Admin):**
  - `HKCU\Software\Classes\LumiePlayer.Video`
  - `HKCU\Software\Classes\Applications\LumiePlayer.exe`
  - `HKCU\Software\LumiePlayer\Capabilities` + `HKCU\Software\RegisteredApplications`
  - `HKCU\Software\Classes\.<ext>\OpenWithProgids` (`REG_NONE` 0-byte value `LumiePlayer.Video`)

---

## 4. Distilled Technical Knowledge & Hard-Won Pitfalls

### 4.1 Win32 Child HWND + `eframe`/`glow` OpenGL Interop
1. **Flicker & Black-Screen Prevention:**
   - Parent `egui` window uses OpenGL (`glow`). Without `WS_CLIPCHILDREN` on `parent_hwnd`, every `WM_MOUSEMOVE` or repaint causes OpenGL to paint black over `hwnd_a`/`hwnd_b`.
   - `LumieVideoHostClass` sets `hbrBackground = NULL` and handles `WM_ERASEBKGND => 1` so GDI never flashes white/black background erases.
   - `WM_NCHITTEST => HTTRANSPARENT` forwards mouse events to `egui` without setting `WS_EX_TRANSPARENT` (which causes recursive background repaints).
   - `MpvController::attach_wid` configures `vo=gpu`, `gpu-api=d3d11`, `gpu-context=d3d11`, `d3d11-flip=no`.
   - `set_geometry_a/b` caches `last_rect_a/b` and only calls `SetWindowPos` on actual coordinate changes; `video_viewport.rs` skips `painter.rect_filled` whenever video A or B is loaded.
2. **Subpixel & Off-Screen 1px Artifacts:**
   - Always `floor`/`ceil` HWND coordinates to integers.
   - When `hwnd_b` or `hwnd_divider` is hidden, **both** hide it AND move it to `(-10000, -10000, 1, 1)` so no 1px border bleeds into the viewport.
3. **Z-Order Over Child HWNDs:**
   - `egui` widgets cannot render *on top of* Win32 child HWNDs (`hwnd_a`, `hwnd_b`).
   - Therefore: viewport right-click menu uses Win32 `TrackPopupMenu` (`#32768` top-level popup); the Compare split line uses Win32 child `hwnd_divider` (`HWND_TOP`, `HTTRANSPARENT`); dialogs use `ctx.show_viewport_immediate` OS windows instead of modal overlays.

### 4.2 FFmpeg / FFprobe & Waveform Pipeline
- `tokio::process::Command` on Windows spawns visible console windows unless `.creation_flags(0x08000000)` (`CREATE_NO_WINDOW`) is applied on every command.
- Piping `stderr` without draining it deadlocks `ffmpeg` on large files or verbose warnings — keep `Stdio::null()` on `stderr` during waveform extraction.
- Audio filter chain `-filter:a "aresample=100,aformat=sample_fmts=s16:channel_layouts=mono"` normalizes diverse audio layouts/codecs, with multi-tier fallback.

### 4.3 Timeline, Waveform & Viewport Interaction Logic
- **Hit-test priority (`resolve_timeline_hit_target`):**
  1. `PlayheadCap` (`|pos.x - played_x| <= 10.0`)
  2. `CurrentTimeBadge` (maintains `grab_offset_x` so dragging the badge doesn't snap)
  3. `EdgeA` / `EdgeB` (`14.0px` hitbox + `press_origin` lock)
  4. `Segment` (translates both Loop A and Loop B preserving duration)
  5. `TrackEmpty` (normal seek)
- **Live Swap:** Dragging Loop A past Loop B (or vice versa), or setting via `,`/`.`, swaps endpoints cleanly so `loop_start <= loop_end`.
- **Zoom & Pan:** Hand Tool convention (`action.pan_delta = Some((-pan_x, -pan_y))`) with `Grab` / `Grabbing` cursors when `zoom_factor > 1.0`.
- **CLI Startup Files:** `pending_initial_files` (e.g., from Explorer "Open with") are queued in `LumieApp::new` and loaded *after* `attach_wid` succeeds in `update()`.

### 4.4 Build, PE Icon & Windows Explorer Integration
- `lumie-player/build.rs` compiles `assets/app.ico` (7-layer binary ICO) via `winres`, producing `resource.lib` in `OUT_DIR`, and emits `cargo:rustc-link-arg-bin=lumie-player=<res_lib>` so the MSVC linker embeds icons into `lumie-player.exe` without breaking `cargo test`.
- `build.rs` copies `libmpv-2.dll`, `ffmpeg.exe`, `ffprobe.exe` from `dist/windows/` directly into `target/<profile>/` only when missing or size-mismatched (`copy_if_stale`).

---

## 5. Antigravity → Codex Migration Map

| Antigravity Concept | Codex Equivalent | Location in Project |
|---|---|---|
| Global / Workspace Rules | `AGENTS.md` | `AGENTS.md` (repo root) |
| Distilled Knowledge / Memory | Reference Handoff Doc | `docs/CODEX_HANDOFF.md` |
| Workflows (`/build`, `/verify`, `/debug`) | Repo-local Codex Skills (`$skill-name`) | `.agents/skills/lumie-*/SKILL.md` |
| Reusable General Skills (`~/.agents/skills/`) | User-level Skills (`$skill-name`) | `C:\Users\long\.agents\skills\` (see below) |

### Recommended General Skills from `C:\Users\long\.agents\skills\`
Only use skills relevant to Rust/Windows/UI engineering (ignore unrelated web/SEO/marketing bundles):
- `$systematic-debugging` — Root-cause triage before editing code
- `$test-driven-development` — Add/update test in `lumie-player/tests/test_services.rs` before fixing logic
- `$concise-planning` — Atomic step checklist for multi-file changes
- `$lint-and-validate` — Run `cargo check` / `cargo test` and report exact results
- `$ui-states` & `$ui-review` — Verify empty, loading, error, long-filename, EOF, and Monokai visual consistency
- `$git-pushing` — Safe staging & pushing to private remote `origin/main`

---

## 6. Verification & Release Checklist

1. **Automated Tests (`lumie-player/`):**
   - `cargo test` runs tests across `tests/test_services.rs` (17 tests), `tests/test_render.rs` (1 test), and `src/utils/timecode.rs` (2 unit tests, executed for lib/bin targets).
   - Note: `test_ffmpeg_service_probe_sample` probes `../test_samples/sample_A_30fps.mp4`, requiring `ffprobe.exe` in `target/debug/` (copied by `build.rs` from `dist/windows/`) or `PATH`.
2. **Visual Verification:**
   - Build release or debug, run with `--screenshot <path>`, and inspect the PNG to confirm Monokai theme, Roboto Vietnamese rendering, timeline playhead cap, and layout alignment.
3. **Release Sync:**
   - `cargo build --release` -> copy `lumie-player/target/release/lumie-player.exe` to `dist/windows/LumiePlayer.exe`.
   - Optionally run `cargo clean` afterward if reclaiming the ~8 GB `target/` directory.
