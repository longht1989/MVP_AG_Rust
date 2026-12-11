use std::env;
use std::fs;
use std::path::{Path, PathBuf};

fn main() {
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap();
    let libs_dir = Path::new(&manifest_dir).join("libs");

    // Link search directory for mpv.lib
    println!("cargo:rustc-link-search=native={}", libs_dir.display());
    println!("cargo:rustc-link-lib=mpv");
    println!("cargo:rerun-if-changed=libs/mpv.lib");
    println!("cargo:rerun-if-changed=assets/app.ico");

    // Copy runtime DLLs and tools once to the target profile directory (never into OUT_DIR)
    let out_dir = env::var("OUT_DIR").map(PathBuf::from).ok();
    let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
    let target_dir = out_dir
        .as_deref()
        .and_then(|p| p.ancestors().find(|a| a.file_name().is_some_and(|n| n == "build")))
        .and_then(|b| b.parent())
        .map(PathBuf::from)
        .unwrap_or_else(|| Path::new(&manifest_dir).join("target").join(&profile));

    let root_dir = Path::new(&manifest_dir).parent().unwrap();
    let dist_windows_dir = root_dir.join("dist").join("windows");

    let copy_if_stale = |src: &Path, dst_name: &str| {
        if !src.exists() || !target_dir.exists() {
            return;
        }
        let dst = target_dir.join(dst_name);
        let src_len = fs::metadata(src).map(|m| m.len()).ok();
        let dst_len = fs::metadata(&dst).map(|m| m.len()).ok();
        if src_len.is_some() && src_len == dst_len {
            return;
        }
        let _ = fs::copy(src, dst);
    };

    copy_if_stale(&dist_windows_dir.join("libmpv-2.dll"), "libmpv-2.dll");
    copy_if_stale(&dist_windows_dir.join("ffmpeg.exe"), "ffmpeg.exe");
    copy_if_stale(&dist_windows_dir.join("ffprobe.exe"), "ffprobe.exe");

    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        let icon_path = Path::new(&manifest_dir).join("assets").join("app.ico");
        res.set_icon(icon_path.to_str().unwrap());
        res.set("ProductName", "LumiePlayer");
        res.set("FileDescription", "LumiePlayer - Video Inspection & Comparison");
        res.set("LegalCopyright", "Copyright (c) 2026 LumiePlayer contributors. GPL-3.0-or-later.");
        if let Err(e) = res.compile() {
            panic!("FAILED TO COMPILE WINDOWS RESOURCE: {}", e);
        }

        let out_dir = env::var("OUT_DIR").unwrap();
        let res_lib = Path::new(&out_dir).join("resource.lib");
        if res_lib.exists() {
            println!("cargo:rustc-link-arg-bin=lumie-player={}", res_lib.display());
        }
    }
}
