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

    // Copy runtime DLLs and tools to the target output directory
    let profile = env::var("PROFILE").unwrap_or_else(|_| "debug".to_string());
    let target_dir = Path::new(&manifest_dir)
        .parent()
        .unwrap()
        .join("target")
        .join(&profile);

    // If target directory exists or will exist, ensure dependencies are copied
    let root_dir = Path::new(&manifest_dir).parent().unwrap();
    let mpv_dll = root_dir.join("bin/publish/runtimes/win-x64/native/libmpv-2.dll");
    let ffmpeg_exe = root_dir.join("bin/publish/ffmpeg.exe");
    let ffprobe_exe = root_dir.join("bin/publish/ffprobe.exe");

    let copy_file = |src: &Path, dst_name: &str| {
        if src.exists() {
            let out_dir = env::var("OUT_DIR").map(PathBuf::from).unwrap_or_default();
            // Copy to OUT_DIR
            let _ = fs::copy(src, out_dir.join(dst_name));
            // Also copy to target directory if it exists
            if target_dir.exists() {
                let _ = fs::copy(src, target_dir.join(dst_name));
            }
        }
    };

    copy_file(&mpv_dll, "libmpv-2.dll");
    copy_file(&ffmpeg_exe, "ffmpeg.exe");
    copy_file(&ffprobe_exe, "ffprobe.exe");

    #[cfg(windows)]
    {
        let mut res = winres::WindowsResource::new();
        let icon_path = Path::new(&manifest_dir).join("assets").join("app.ico");
        res.set_icon(icon_path.to_str().unwrap());
        res.set("ProductName", "LumiePlayer");
        res.set("FileDescription", "LumiePlayer - Video Inspection & Comparison");
        res.set("LegalCopyright", "Copyright (c) 2026 LumiePlayer (Internal Use Only)");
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
