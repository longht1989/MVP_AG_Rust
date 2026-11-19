use std::path::PathBuf;
use lumie_player::models::{AudioSource, LoopMode, ViewMode};
use lumie_player::services::*;
use lumie_player::utils::timecode::*;

#[test]
fn test_timecode_calculations() {
    assert_eq!(format_timecode(0.0), "00:00:00.000");
    assert_eq!(format_timecode(3661.5), "01:01:01.500");

    assert_eq!(calculate_frame(1.0, 30.0), 30);
    assert_eq!(calculate_frame(0.0, 60.0), 0);
    assert_eq!(calculate_total_frames(10.0, 24.0), 240);

    assert_eq!(parse_jump_target("#300", 30.0), Some(10.0));
    assert_eq!(parse_jump_target("00:02:00.000", 30.0), Some(120.0));
    assert_eq!(parse_jump_target("45", 30.0), Some(45.0));
}

#[test]
fn test_hotkey_manager_defaults() {
    let mgr = HotkeyManager::new();
    assert!(!mgr.bindings().is_empty());

    // Check Space key matches PlayPause
    let matched = mgr.match_event(egui::Key::Space, &egui::Modifiers::NONE);
    assert_eq!(matched, Some(hotkey_manager::actions::PLAY_PAUSE));

    // Check default loop keys: ',' for SET_LOOP_A, '.' for SET_LOOP_B, '/' for CLEAR_LOOP
    let matched_comma = mgr.match_event(egui::Key::Comma, &egui::Modifiers::NONE);
    assert_eq!(matched_comma, Some(hotkey_manager::actions::SET_LOOP_A));

    let matched_period = mgr.match_event(egui::Key::Period, &egui::Modifiers::NONE);
    assert_eq!(matched_period, Some(hotkey_manager::actions::SET_LOOP_B));

    let matched_slash = mgr.match_event(egui::Key::Slash, &egui::Modifiers::NONE);
    assert_eq!(matched_slash, Some(hotkey_manager::actions::CLEAR_LOOP));

    // Check Ctrl+O matches OpenFileA
    let mut ctrl_mod = egui::Modifiers::NONE;
    ctrl_mod.ctrl = true;
    let matched_o = mgr.match_event(egui::Key::O, &ctrl_mod);
    assert_eq!(matched_o, Some(hotkey_manager::actions::OPEN_FILE_A));
}

#[test]
fn test_coordinator_defaults() {
    let coord = PlaybackCoordinator::new();
    assert_eq!(coord.mode, ViewMode::Single);
    assert_eq!(coord.audio_source, AudioSource::VideoA);
    assert_eq!(coord.loop_mode, LoopMode::Once);
    assert_eq!(coord.offset_seconds, 0.0);
    assert_eq!(coord.master_volume, 100.0);
    assert!(!coord.is_muted);
}

#[tokio::test]
async fn test_ffmpeg_service_probe_sample() {
    let ffmpeg = FfmpegService::new();
    let sample_path = PathBuf::from("d:/LONGHT/AI/MVP_AG_Rust/test_samples/sample_A_30fps.mp4");
    if sample_path.exists() {
        let meta = ffmpeg.get_metadata(&sample_path).await;
        assert!(meta.is_ok(), "Failed to probe sample: {:?}", meta.err());
        let m = meta.unwrap();
        assert!(m.duration_seconds > 0.0);
        assert!(m.width > 0);
        assert!(m.height > 0);
        assert!(m.fps > 0.0);
    }
}
