#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![allow(dead_code, unused_imports, non_upper_case_globals)]

mod app;
mod models;
mod services;
mod state;
mod ui;
mod utils;

use app::LumieApp;

fn main() -> eframe::Result<()> {
    utils::crash_handler::setup_crash_handler();
    tracing_subscriber::fmt::init();

    let args: Vec<String> = std::env::args().collect();

    let icon_data = std::sync::Arc::new(load_icon());

    let options = eframe::NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("LumiePlayer")
            .with_inner_size([1280.0, 800.0])
            .with_min_inner_size([800.0, 500.0])
            .with_icon(icon_data.clone()),
        ..Default::default()
    };

    eframe::run_native(
        "LumiePlayer",
        options,
        Box::new(move |cc| Ok(Box::new(LumieApp::new(cc, args, &icon_data)))),
    )
}

fn load_icon() -> egui::IconData {
    // 1. Prioritize built-in embedded favicon.png (guarantees icon availability in all environments)
    const EMBEDDED_FAVICON: &[u8] = include_bytes!("../assets/favicon.png");
    if let Ok(img) = image::load_from_memory(EMBEDDED_FAVICON) {
        let rgba = img.to_rgba8();
        let (width, height) = rgba.dimensions();
        return egui::IconData {
            rgba: rgba.into_raw(),
            width,
            height,
        };
    }

    // 2. Fallback to favicon.png alongside executable if present
    let exe_dir = std::env::current_exe()
        .ok()
        .and_then(|p| p.parent().map(|d| d.to_path_buf()))
        .unwrap_or_else(|| std::path::PathBuf::from("."));

    let favicon_path = exe_dir.join("favicon.png");
    if favicon_path.exists() {
        if let Ok(img) = image::open(&favicon_path) {
            let rgba = img.to_rgba8();
            let (width, height) = rgba.dimensions();
            return egui::IconData {
                rgba: rgba.into_raw(),
                width,
                height,
            };
        }
    }

    egui::IconData {
        rgba: vec![56, 189, 248, 255].repeat(32 * 32),
        width: 32,
        height: 32,
    }
}
