---
name: lumie-build-release
description: Build, test, and package LumiePlayer on Windows x64 (`cargo test`, `cargo build --release`, sync `dist/windows/LumiePlayer.exe`, verify runtime binaries and PE icon, and reclaim `target/` disk space). Use when preparing a release, verifying after edits, or troubleshooting `build.rs`.
---

# LumiePlayer Build & Release Workflow

Run all Cargo commands from `lumie-player/` in Windows PowerShell (`x86_64-pc-windows-msvc`).

## 1. Preconditions

Confirm `dist/windows/` contains `libmpv-2.dll`, `ffmpeg.exe`, and `ffprobe.exe`. `lumie-player/build.rs` copies those 3 runtime binaries into `target/<profile>/` only when missing or size-mismatched (never into `OUT_DIR`).

## 2. Test & Release Build

```powershell
cd d:\LONGHT\AI\MVP_AG_Rust\lumie-player
cargo test
cargo build --release
```

Expected: all tests in `tests/test_services.rs`, `tests/test_render.rs`, and `src/utils/timecode.rs` pass, and `target/release/lumie-player.exe` is produced with `resource.lib` embedded via `rustc-link-arg-bin=lumie-player`.

## 3. Sync Release Binary

```powershell
Copy-Item "d:\LONGHT\AI\MVP_AG_Rust\lumie-player\target\release\lumie-player.exe" `
          "d:\LONGHT\AI\MVP_AG_Rust\dist\windows\LumiePlayer.exe" -Force
```

Do **not** commit `dist/windows/*.exe` or `dist/windows/*.dll` (both are gitignored).

## 4. Post-Build Checks

- If `assets/app.ico` or `build.rs` changed, verify `LumiePlayer.exe` still exposes its icon (e.g., `[System.Drawing.Icon]::ExtractAssociatedIcon(...)` in PowerShell).
- If `Cargo.toml` dependencies or embedded assets changed, update `THIRD_PARTY_LICENSES.md` and `lumie-player/src/ui/about_dialog.rs`.
- If reclaiming disk space after finishing verification (~8 GB `target/`), run `cargo clean` inside `lumie-player/` (`dist/windows/LumiePlayer.exe` remains intact).
