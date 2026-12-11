---
name: lumie-win32-mpv-debug
description: Diagnostic workflow and technical invariants for debugging Win32 child HWND video hosting, `libmpv` D3D11 playback/sync, `ffmpeg`/`ffprobe` subprocesses, crash logs, and Open With registry integration in LumiePlayer.
---

# LumiePlayer Win32, libmpv & FFmpeg Debugging

## 1. Triage Crash Logs First

`src/utils/crash_handler.rs` captures both Rust panics and Win32 SEH exceptions (`SetUnhandledExceptionFilter`), writing `crash_YYYYMMDD_HHmmss.log` beside the executable (or in AppData fallback, max 20 logs). Inspect the latest `crash_*.log` before changing FFI or Win32 code.

## 2. Check Platform & Media Invariants by Symptom

- **Video flicker / black boxes / swallowed mouse events (`src/utils/platform.rs`, `src/services/mpv_controller.rs`):**
  - Confirm `parent_hwnd` has `WS_CLIPCHILDREN`.
  - Confirm `LumieVideoHostClass` uses `hbrBackground = NULL`, `WM_ERASEBKGND => 1`, and `WM_NCHITTEST => HTTRANSPARENT` (never `WS_EX_TRANSPARENT`).
  - Confirm `attach_wid` sets `vo=gpu`, `gpu-api=d3d11`, `gpu-context=d3d11`, `d3d11-flip=no`, and disables mpv OSD (`osd-bar=no`, `osd-on-seek=no`, `osc=no`, `osd-level=0`).
  - Confirm `video_viewport.rs` does not paint `rect_filled` behind active video.
- **1px color stripe or ghost divider (`src/utils/platform.rs`):**
  - Confirm HWND coordinates use integer `floor`/`ceil` rounding and hidden `hwnd_b` / `hwnd_divider` are moved off-screen to `(-10000, -10000, 1, 1)`.
- **Console window flash or waveform hang (`src/services/ffmpeg_service.rs`, `waveform_service.rs`):**
  - Confirm `.creation_flags(0x08000000)` (`CREATE_NO_WINDOW`) on every `ffmpeg`/`ffprobe` command.
  - Confirm `stderr(Stdio::null())` on waveform extraction (unread piped stderr deadlocks on large files) and deletion of 0-byte `.wf` cache files.
- **Windows "Open with >" missing `LumiePlayer` (`src/utils/platform.rs`):**
  - Verify `LumiePlayer.Video` ProgID, `REG_NONE` 0-byte values under `HKCU\Software\Classes\.<ext>\OpenWithProgids`, `HKCU\Software\LumiePlayer\Capabilities\FileAssociations`, and `HKCU\Software\RegisteredApplications`.

## 3. Regression Verification

After fixing, add or update a unit test in `lumie-player/tests/test_services.rs` (or `test_render.rs`) and run `cargo test` from `lumie-player/`.
