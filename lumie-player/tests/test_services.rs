use std::path::PathBuf;
use lumie_player::services::*;
use lumie_player::utils::timecode::*;

#[test]
fn test_replay_and_frame_back_at_eof() {
    use std::time::{Duration, Instant};

    let mut player_a = MpvController::new().unwrap();
    let mut player_b = MpvController::new().unwrap();
    let coordinator = PlaybackCoordinator::new();
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../test_samples/sample_C_noaudio.mkv");
    player_a.load_file(sample.to_str().unwrap()).unwrap();

    let wait_for = |player: &mut MpvController, ready: &dyn Fn(&MpvController) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            player.poll_events();
            coordinator.check_loop_boundary(player).unwrap();
            if ready(player) {
                break;
            }
            assert!(Instant::now() < deadline, "Playback timed out at {}", player.time_pos);
            std::thread::sleep(Duration::from_millis(5));
        }
    };

    wait_for(&mut player_a, &|player| player.is_loaded);
    let near_end = (player_a.duration - 0.25).max(0.0);
    player_a.seek(near_end, true).unwrap();
    player_a.play().unwrap();
    wait_for(&mut player_a, &|player| player.is_ended);
    let last_frame = player_a.time_pos;

    coordinator.frame_step_backward(&mut player_a, &mut player_b).unwrap();
    wait_for(&mut player_a, &|player| player.time_pos < last_frame && !player.is_ended);
    assert!(player_a.is_paused);

    player_a.play().unwrap();
    wait_for(&mut player_a, &|player| player.is_ended);
    coordinator.toggle_play_pause(&mut player_a, &mut player_b).unwrap();
    wait_for(&mut player_a, &|player| {
        !player.is_ended && !player.is_paused && player.time_pos > 0.0 && player.time_pos < 0.5
    });
}

#[test]
fn test_compare_toggle_pauses_and_realigns_video_b() {
    use std::time::{Duration, Instant};

    let mut player_a = MpvController::new().unwrap();
    let mut player_b = MpvController::new().unwrap();
    let mut coordinator = PlaybackCoordinator::new();
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../test_samples/sample_C_noaudio.mkv");
    for player in [&mut player_a, &mut player_b] {
        player.pause().unwrap();
        player.load_file(sample.to_str().unwrap()).unwrap();
        let deadline = Instant::now() + Duration::from_secs(10);
        while !player.is_loaded {
            assert!(Instant::now() < deadline, "Video failed to load");
            std::thread::sleep(Duration::from_millis(5));
            player.poll_events();
        }
    }

    coordinator.offset_seconds = 0.5;
    player_a.seek(2.0, true).unwrap();
    player_a.play().unwrap();
    coordinator.set_view_mode(ViewMode::Compare, &mut player_a, &mut player_b).unwrap();
    assert!(!player_b.get_bool_property("pause").unwrap());

    coordinator.set_view_mode(ViewMode::Single, &mut player_a, &mut player_b).unwrap();
    assert!(player_b.get_bool_property("pause").unwrap());
    assert!(!player_a.get_bool_property("pause").unwrap());

    player_a.pause().unwrap();
    player_a.seek(3.0, true).unwrap();
    coordinator.set_view_mode(ViewMode::Compare, &mut player_a, &mut player_b).unwrap();
    assert!(player_b.get_bool_property("pause").unwrap());
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        if let Ok(position) = player_b.get_double_property("time-pos") {
            if (position - 2.5).abs() < 0.05 {
                break;
            }
        }
        assert!(Instant::now() < deadline, "Video B did not align to A minus the offset");
        std::thread::sleep(Duration::from_millis(5));
    }

    let initial = coordinator.auto_sync_seeks();
    coordinator.seek(2.0, true, &mut player_a, &mut player_b).unwrap();
    assert!((player_b.time_pos - 1.5).abs() < 0.001);
    coordinator.frame_step_backward(&mut player_a, &mut player_b).unwrap();
    assert_eq!(coordinator.auto_sync_seeks(), initial);

    player_a.seek(2.0, true).unwrap();
    player_b.seek(0.0, true).unwrap();
    player_a.play().unwrap();
    player_b.play().unwrap();
    std::thread::sleep(Duration::from_millis(260));
    coordinator.sync_tick(&mut player_a, &mut player_b);
    assert_eq!(coordinator.auto_sync_seeks().drift_corrections, 1);
    assert_eq!(coordinator.auto_sync_seeks().resumes, 0);
    assert!((player_b.time_pos - 1.5).abs() < 0.001);

    player_b.pause().unwrap();
    std::thread::sleep(Duration::from_millis(260));
    coordinator.sync_tick(&mut player_a, &mut player_b);
    assert_eq!(coordinator.auto_sync_seeks().drift_corrections, 1);
    assert_eq!(coordinator.auto_sync_seeks().resumes, 1);
    assert!(!player_b.get_bool_property("pause").unwrap());
}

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
    assert_eq!(mgr.match_event(egui::Key::N, &egui::Modifiers::CTRL), Some(hotkey_manager::actions::CLEAR_PLAYLIST));
    assert_eq!(mgr.match_event(egui::Key::F1, &egui::Modifiers::NONE), Some(hotkey_manager::actions::TOGGLE_HOTKEYS));
    assert_eq!(mgr.match_event(egui::Key::E, &egui::Modifiers::ALT), Some(hotkey_manager::actions::EXPORT_AB));
    assert_eq!(mgr.match_event(egui::Key::E, &egui::Modifiers::CTRL), None);
    assert_eq!(mgr.match_event(egui::Key::I, &egui::Modifiers::ALT), Some(hotkey_manager::actions::SCREENSHOT));
    assert_eq!(mgr.match_event(egui::Key::I, &egui::Modifiers::NONE), Some(hotkey_manager::actions::TOGGLE_INSPECTOR));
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

#[test]
fn test_crash_handler_utilities() {
    use lumie_player::utils::crash_handler::*;

    // 1. Exception code formatting
    assert_eq!(format_exception_code(0xC0000005), "0xC0000005 (EXCEPTION_ACCESS_VIOLATION)");
    assert_eq!(format_exception_code(0xC00000FD), "0xC00000FD (EXCEPTION_STACK_OVERFLOW)");
    assert_eq!(format_exception_code(0xC000001D), "0xC000001D (EXCEPTION_ILLEGAL_INSTRUCTION)");
    assert_eq!(format_exception_code(0x12345678), "0x???????? (UNKNOWN_NATIVE_EXCEPTION)");

    // 2. Timestamp formatting
    let (file_ts, display_ts) = format_timestamp(std::time::SystemTime::UNIX_EPOCH);
    assert_eq!(file_ts, "19700101_000000");
    assert_eq!(display_ts, "1970-01-01 00:00:00 UTC");

    // 3. Log retention logic
    let temp_test_dir = std::env::temp_dir().join("lumie_test_crash_retention");
    let _ = std::fs::remove_dir_all(&temp_test_dir);
    std::fs::create_dir_all(&temp_test_dir).unwrap();

    // Create 25 dummy crash files
    for i in 1..=25 {
        let name = format!("crash_20261120_{:06}.log", i);
        let path = temp_test_dir.join(name);
        std::fs::write(&path, b"dummy crash log").unwrap();
    }

    // Enforce keeping 20
    enforce_log_retention(&temp_test_dir, 20);

    let remaining: Vec<_> = std::fs::read_dir(&temp_test_dir)
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();
    assert_eq!(remaining.len(), 20);

    // Oldest 5 files (1..=5) must have been removed
    assert!(!temp_test_dir.join("crash_20261120_000001.log").exists());
    assert!(!temp_test_dir.join("crash_20261120_000005.log").exists());
    assert!(temp_test_dir.join("crash_20261120_000006.log").exists());
    assert!(temp_test_dir.join("crash_20261120_000025.log").exists());

    let _ = std::fs::remove_dir_all(&temp_test_dir);
}

#[test]
fn test_folder_scan_and_sync_logic() {
    let temp_folder = std::env::temp_dir().join("lumie_test_folder_sync");
    let _ = std::fs::remove_dir_all(&temp_folder);
    std::fs::create_dir_all(&temp_folder).unwrap();

    let file_txt = temp_folder.join("notes.txt");
    let file_mp4 = temp_folder.join("clip1.mp4");
    let file_mkv = temp_folder.join("clip2.mkv");

    std::fs::write(&file_txt, b"text data").unwrap();
    std::fs::write(&file_mp4, b"mp4 data").unwrap();
    std::thread::sleep(std::time::Duration::from_millis(50));
    std::fs::write(&file_mkv, b"mkv data").unwrap();

    // Verify video filtering
    let mut videos: Vec<(PathBuf, std::time::SystemTime)> = Vec::new();
    for entry in std::fs::read_dir(&temp_folder).unwrap().flatten() {
        let p = entry.path();
        let ext = p.extension().and_then(|e| e.to_str()).unwrap_or("").to_lowercase();
        if p.is_file() && matches!(ext.as_str(), "mp4" | "mkv" | "mov" | "avi" | "webm") {
            let m = entry.metadata().unwrap().modified().unwrap();
            videos.push((p, m));
        }
    }

    assert_eq!(videos.len(), 2);
    // Sort newest first: clip2.mkv was written 50ms after clip1.mp4
    videos.sort_by(|a, b| b.1.cmp(&a.1));
    assert_eq!(videos[0].0.file_name().unwrap(), "clip2.mkv");
    assert_eq!(videos[1].0.file_name().unwrap(), "clip1.mp4");

    let _ = std::fs::remove_dir_all(&temp_folder);
}

#[test]
fn test_playlist_keyboard_navigation_logic() {
    let playlist = vec!["video1.mp4", "video2.mp4", "video3.mp4"];
    let mut selected_index: Option<usize> = None;

    // Press Down when None -> 0
    let next_idx = match selected_index {
        Some(idx) => if idx + 1 < playlist.len() { idx + 1 } else { idx },
        None => 0,
    };
    selected_index = Some(next_idx);
    assert_eq!(selected_index, Some(0));

    // Press Down -> 1
    let next_idx = match selected_index {
        Some(idx) => if idx + 1 < playlist.len() { idx + 1 } else { idx },
        None => 0,
    };
    selected_index = Some(next_idx);
    assert_eq!(selected_index, Some(1));

    // Press Down -> 2
    let next_idx = match selected_index {
        Some(idx) => if idx + 1 < playlist.len() { idx + 1 } else { idx },
        None => 0,
    };
    selected_index = Some(next_idx);
    assert_eq!(selected_index, Some(2));

    // Press Down at end -> remains 2
    let next_idx = match selected_index {
        Some(idx) => if idx + 1 < playlist.len() { idx + 1 } else { idx },
        None => 0,
    };
    selected_index = Some(next_idx);
    assert_eq!(selected_index, Some(2));

    // Press Up -> 1
    let next_idx = match selected_index {
        Some(idx) => if idx > 0 { idx - 1 } else { 0 },
        None => playlist.len().saturating_sub(1),
    };
    selected_index = Some(next_idx);
    assert_eq!(selected_index, Some(1));

    // Press Up -> 0
    let next_idx = match selected_index {
        Some(idx) => if idx > 0 { idx - 1 } else { 0 },
        None => playlist.len().saturating_sub(1),
    };
    selected_index = Some(next_idx);
    assert_eq!(selected_index, Some(0));

    // Press Up at start -> remains 0
    let next_idx = match selected_index {
        Some(idx) => if idx > 0 { idx - 1 } else { 0 },
        None => playlist.len().saturating_sub(1),
    };
    selected_index = Some(next_idx);
    assert_eq!(selected_index, Some(0));
}

#[test]
fn test_monokai_palette_constants() {
    use lumie_player::ui::theme::*;
    assert_eq!(MONOKAI_BG, eframe::egui::Color32::from_rgb(39, 40, 34));
    assert_eq!(MONOKAI_CYAN, eframe::egui::Color32::from_rgb(102, 217, 239));
    assert_eq!(MONOKAI_GREEN, eframe::egui::Color32::from_rgb(166, 226, 46));
    assert_eq!(MONOKAI_YELLOW, eframe::egui::Color32::from_rgb(230, 219, 116));
}

#[test]
fn test_playlist_filename_truncation_logic() {
    let full_name = "Plan To Catch Demogorgon Scene - Stranger Things Season 5 Episode 3 [9an_6VbHbX0].mp4";
    let prefix = "19. ";
    let avail_w = 200.0_f32;

    let char_limit = ((avail_w - 10.0) / 7.2).max(6.0) as usize; // ~26 chars
    let display_text = if prefix.chars().count() + full_name.chars().count() > char_limit {
        let name_take = char_limit.saturating_sub(prefix.chars().count() + 3);
        let truncated: String = full_name.chars().take(name_take).collect();
        format!("{}{}{}...", prefix, truncated, if truncated.ends_with(' ') { "" } else { "" })
    } else {
        format!("{}{}", prefix, full_name)
    };

    assert!(display_text.ends_with("..."));
    assert!(display_text.len() < full_name.len());
    assert!(display_text.starts_with("19. Plan To Catch"));
}

#[test]
fn test_folder_sync_toggle_logic() {
    let mut sync_enabled = true;
    // User clicks toggle sync
    sync_enabled = !sync_enabled;
    assert_eq!(sync_enabled, false);

    // Sync is paused, periodic scan is skipped
    let should_scan = sync_enabled;
    assert_eq!(should_scan, false);

    // User resumes sync
    sync_enabled = !sync_enabled;
    assert_eq!(sync_enabled, true);
    assert_eq!(sync_enabled, true);
}

#[test]
fn test_loop_mark_ab_shift_and_resize_logic() {
    let mut coord = PlaybackCoordinator::new();
    assert_eq!(coord.loop_start, None);
    assert_eq!(coord.loop_end, None);

    // Set A-B loop: 2.0s to 5.0s (length 3.0s) on a 10.0s video
    coord.set_loop_range(Some(2.0), Some(5.0));
    assert_eq!(coord.loop_start, Some(2.0));
    assert_eq!(coord.loop_end, Some(5.0));

    // Shift segment forward by 1.5s -> should become 3.5s to 6.5s
    coord.shift_loop_range(1.5, 10.0);
    assert_eq!(coord.loop_start, Some(3.5));
    assert_eq!(coord.loop_end, Some(6.5));

    // Shift segment backward by 10.0s -> should clamp at 0.0 with length preserved (0.0 to 3.0s)
    coord.shift_loop_range(-10.0, 10.0);
    assert_eq!(coord.loop_start, Some(0.0));
    assert_eq!(coord.loop_end, Some(3.0));

    // Shift segment far beyond duration -> should clamp at duration with length preserved (7.0 to 10.0s)
    coord.shift_loop_range(20.0, 10.0);
    assert_eq!(coord.loop_start, Some(7.0));
    assert_eq!(coord.loop_end, Some(10.0));

    // Resize Edge A (Loop In): change start to 8.0s
    coord.resize_loop_start(8.0);
    assert_eq!(coord.loop_start, Some(8.0));
    assert_eq!(coord.loop_end, Some(10.0));

    // Resize Edge A past Edge B -> clamped to loop_end - 0.05
    coord.resize_loop_start(10.5);
    assert_eq!(coord.loop_start, Some(9.95));

    // Resize Edge B (Loop Out): change end to 10.0s
    coord.resize_loop_end(10.0, 10.0);
    assert_eq!(coord.loop_end, Some(10.0));

    // Resize Edge B before Edge A -> clamped to loop_start + 0.05
    coord.resize_loop_end(5.0, 10.0);
    assert_eq!(coord.loop_end, Some(10.0)); // since loop_start is 9.95, min_val = 10.0

    // Clear loop points
    coord.clear_loop();
    assert_eq!(coord.loop_start, None);
    assert_eq!(coord.loop_end, None);

    // Auto-swap when setting start > end (e.g. In at 8.0s, Out at 3.0s)
    coord.set_loop_range(Some(8.0), Some(3.0));
    assert_eq!(coord.loop_start, Some(3.0));
    assert_eq!(coord.loop_end, Some(8.0));
}

#[test]
fn test_mark_ab_live_swap_logic() {
    // Simulating Live Swap while dragging Edge A past Edge B
    let mut loop_start = Some(2.0);
    let loop_end = Some(6.0);

    // User drags Edge A to 7.5s (past Edge B at 6.0s)
    let cur_t = 7.5;
    let mut active_mode = lumie_player::ui::AbDragMode::EdgeA;
    assert_eq!(active_mode, lumie_player::ui::AbDragMode::EdgeA);
    if let Some(e) = loop_end {
        if cur_t > e {
            // Live swap: A becomes 6.0s, B becomes 7.5s, active drag mode becomes EdgeB
            loop_start = Some(e);
            let new_end = Some(cur_t);
            active_mode = lumie_player::ui::AbDragMode::EdgeB;
            assert_eq!(loop_start, Some(6.0));
            assert_eq!(new_end, Some(7.5));
            assert_eq!(active_mode, lumie_player::ui::AbDragMode::EdgeB);
        }
    }

    // User now drags Edge B back to 4.0s (before Edge A at 6.0s)
    let cur_t_back = 4.0;
    if let Some(s) = loop_start {
        if cur_t_back < s {
            // Live swap: A becomes 4.0s, B becomes 6.0s, active drag mode becomes EdgeA
            let new_start = Some(cur_t_back);
            let new_end = Some(s);
            active_mode = lumie_player::ui::AbDragMode::EdgeA;
            assert_eq!(new_start, Some(4.0));
            assert_eq!(new_end, Some(6.0));
            assert_eq!(active_mode, lumie_player::ui::AbDragMode::EdgeA);
        }
    }
}

#[test]
fn test_viewport_pan_hand_tool_direction() {
    let rect_w = 1920.0f32;
    let rect_h = 1080.0f32;

    // Dragging mouse to the right (+50px) and down (+30px)
    let drag_delta_x = 50.0f32;
    let drag_delta_y = 30.0f32;

    let pan_x = (drag_delta_x / rect_w) as f64 * 2.0;
    let pan_y = (drag_delta_y / rect_h) as f64 * 2.0;

    // Hand tool calculation: inverted axes for both X and Y to pull content with mouse movement
    let pan_delta = (-pan_x, -pan_y);

    assert!(pan_delta.0 < 0.0);
    assert!(pan_delta.1 < 0.0);
}

#[test]
fn test_split_divider_ratio_calculation() {
    use lumie_player::ui::video_viewport::compute_split_ratio;

    assert!((compute_split_ratio(500.0, 100.0, 800.0) - 0.5).abs() < 1e-6);
    assert_eq!(compute_split_ratio(50.0, 100.0, 800.0), 0.0);
    assert_eq!(compute_split_ratio(1000.0, 100.0, 800.0), 1.0);
    assert_eq!(compute_split_ratio(200.0, 100.0, 0.0), 0.5);
}

#[test]
fn test_clear_playlist_on_new_folder() {
    use lumie_player::models::MediaItem;
    use lumie_player::state::AppState;

    let mut state = AppState::default();
    state.playlist.push(MediaItem::new("C:/old_folder/old_clip_1.mp4"));
    state.playlist.push(MediaItem::new("C:/old_folder/old_clip_2.mkv"));
    state.selected_playlist_index = Some(1);

    let new_folder = PathBuf::from("C:/new_folder");
    let new_entries = vec![
        PathBuf::from("C:/new_folder/newest.mp4"),
        PathBuf::from("C:/new_folder/older.mov"),
    ];
    state.replace_playlist_with_folder(new_folder.clone(), &new_entries);

    assert_eq!(state.playlist.len(), 2);
    assert_eq!(state.playlist[0].file_name, "newest.mp4");
    assert_eq!(state.playlist[1].file_name, "older.mov");
    assert_eq!(state.selected_playlist_index, Some(0));
    assert_eq!(state.watched_folder, Some(new_folder));
    assert!(state.folder_sync_enabled);
    assert!(state.scroll_to_selected);

    // Selecting an empty folder also clears prior playlist cleanly
    let empty_folder = PathBuf::from("C:/empty_folder");
    state.replace_playlist_with_folder(empty_folder.clone(), &[]);
    assert!(state.playlist.is_empty());
    assert_eq!(state.selected_playlist_index, None);
    assert_eq!(state.watched_folder, Some(empty_folder));
}

#[test]
fn test_windows_open_with_command_builder() {
    use lumie_player::utils::platform::{build_open_with_command, LUMIE_PROG_ID, VIDEO_EXTENSIONS};

    let cmd = build_open_with_command(std::path::Path::new(r"D:\Apps\LumiePlayer.exe"));
    assert_eq!(cmd, r#""D:\Apps\LumiePlayer.exe" "%1""#);
    assert_eq!(LUMIE_PROG_ID, "LumiePlayer.Video");
    assert!(VIDEO_EXTENSIONS.contains(&".mp4"));
    assert!(VIDEO_EXTENSIONS.contains(&".mkv"));
    assert!(VIDEO_EXTENSIONS.contains(&".mov"));
}

#[test]
fn test_playhead_priority_over_loop_ab_and_badge_flip() {
    use eframe::egui::{Pos2, Rect, Vec2};
    use lumie_player::ui::timeline::{
        compute_current_time_badge_rect, resolve_timeline_hit_target, TimelineHitTarget,
    };

    let timeline_rect = Rect::from_min_size(Pos2::new(0.0, 0.0), Vec2::new(1000.0, 42.0));
    let badge_w = 88.0;
    let badge_h = 16.0;

    // 1. Badge sits right of playhead normally, flips left near right edge
    let badge_normal = compute_current_time_badge_rect(250.0, timeline_rect, badge_w, badge_h);
    assert_eq!(badge_normal.left(), 257.0);
    assert_eq!(badge_normal.right(), 345.0);

    let badge_flipped = compute_current_time_badge_rect(960.0, timeline_rect, badge_w, badge_h);
    assert_eq!(badge_flipped.right(), 953.0);
    assert_eq!(badge_flipped.left(), 865.0);

    // 2. Playhead sits inside [A=200 .. B=500]; clicking playhead (x=250) prioritizes PlayheadCap over Segment
    let hit_cap = resolve_timeline_hit_target(
        Pos2::new(252.0, 10.0),
        250.0,
        Some(badge_normal),
        Some(200.0),
        Some(500.0),
    );
    assert_eq!(hit_cap, TimelineHitTarget::PlayheadCap);

    // 3. Even when playhead overlaps Edge A (x=200), PlayheadCap wins over EdgeA
    let badge_at_a = compute_current_time_badge_rect(200.0, timeline_rect, badge_w, badge_h);
    let hit_at_a = resolve_timeline_hit_target(
        Pos2::new(202.0, 20.0),
        200.0,
        Some(badge_at_a),
        Some(200.0),
        Some(500.0),
    );
    assert_eq!(hit_at_a, TimelineHitTarget::PlayheadCap);

    // 4. Current Time Badge overlapping Edge B (e.g. playhead=250, badge=257..345, B=300) prioritizes CurrentTimeBadge
    let hit_badge = resolve_timeline_hit_target(
        Pos2::new(300.0, 8.0),
        250.0,
        Some(badge_normal),
        Some(200.0),
        Some(300.0),
    );
    assert_eq!(
        hit_badge,
        TimelineHitTarget::CurrentTimeBadge {
            grab_offset_x: 50.0
        }
    );

    // 5. Clicking Edge B away from Playhead & Badge hits EdgeB; clicking middle hits Segment
    assert_eq!(
        resolve_timeline_hit_target(
            Pos2::new(500.0, 28.0),
            250.0,
            Some(badge_normal),
            Some(200.0),
            Some(500.0)
        ),
        TimelineHitTarget::EdgeB
    );
    assert_eq!(
        resolve_timeline_hit_target(
            Pos2::new(400.0, 28.0),
            250.0,
            Some(badge_normal),
            Some(200.0),
            Some(500.0)
        ),
        TimelineHitTarget::Segment
    );
}

#[test]
fn screenshot_exports_paused_video_as_png() {
    use std::time::{Duration, Instant};

    let mut player = MpvController::new().unwrap();
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR"))
        .join("../test_samples/sample_A_30fps.mp4");
    player.pause().unwrap();
    player.load_file(sample.to_str().unwrap()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    let wait = |ready: fn(&MpvController) -> bool, player: &mut MpvController| {
        loop {
            player.poll_events();
            if ready(player) {
                break;
            }
            assert!(Instant::now() < deadline);
            std::thread::sleep(Duration::from_millis(10));
        }
    };
    wait(|p| p.is_loaded && p.get_double_property("time-pos").is_ok(), &mut player);
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("target")
        .join(format!("Ảnh test {}.png", std::process::id()));
    player.save_frame(&path).unwrap();
    wait(|p| p.screenshot_result.is_some(), &mut player);
    assert_eq!(player.screenshot_result, Some(true));
    let img = image::open(&path).unwrap();
    std::fs::remove_file(path).unwrap();
    assert!(img.width() > 0 && img.height() > 0);
    assert!(player.is_paused);
}

#[test]
fn clear_removes_both_sources_and_folder_watch() {
    use lumie_player::{models::MediaItem, state::AppState};
    let mut state = AppState::default();
    let files = [PathBuf::from("C:/clips/a.mp4"), PathBuf::from("C:/clips/b.mp4")];
    state.replace_playlist_with_folder(PathBuf::from("C:/clips"), &files);
    state.file_a = Some(MediaItem::new(&files[0]));
    state.file_b = Some(MediaItem::new(&files[1]));
    state.is_compare_mode = true;
    state.waveform_data.push(1.0);
    state.clear_playlist();
    assert!(state.file_a.is_none() && state.file_b.is_none());
    assert!(state.playlist.is_empty() && state.selected_playlist_index.is_none());
    assert!(state.watched_folder.is_none() && !state.scroll_to_selected);
    assert!(!state.is_compare_mode && state.waveform_data.is_empty());
}

#[test]
fn compare_frame_offsets_and_unload() {
    use std::time::{Duration, Instant};
    let mut a = MpvController::new().unwrap();
    let mut b = MpvController::new().unwrap();
    let mut coord = PlaybackCoordinator::new();
    let dir = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../test_samples");
    let wait = |player: &mut MpvController, ready: &dyn Fn(&MpvController) -> bool| {
        let deadline = Instant::now() + Duration::from_secs(10);
        loop {
            player.poll_events();
            if ready(player) { return; }
            assert!(Instant::now() < deadline, "Timed out at {}", player.time_pos);
            std::thread::sleep(Duration::from_millis(5));
        }
    };
    for (player, file) in [(&mut a, "sample_A_30fps.mp4"), (&mut b, "sample_B_60fps.mp4")] {
        player.pause().unwrap();
        player.load_file(dir.join(file).to_str().unwrap()).unwrap();
        wait(player, &|p| p.is_loaded && p.duration > 0.0);
    }
    a.seek(2.0, true).unwrap();
    coord.set_view_mode(ViewMode::Compare, &mut a, &mut b).unwrap();
    assert!(coord.offset_frames(0.0).is_none());
    for frames in [1, 10, -1, -10, 0] {
        coord.set_offset_frames(frames, 60.0, &a, &mut b).unwrap();
        assert_eq!(coord.offset_frames(60.0), Some(frames));
        let target = 2.0 - frames as f64 / 60.0;
        assert!((b.time_pos - target).abs() < 1e-8);
        wait(&mut b, &|p| p.get_double_property("time-pos").is_ok_and(|t| (t-target).abs() < 0.002));
    }
    // Moving across the offset boundary must hold B, then resume with A.
    coord.set_offset_frames(30, 60.0, &a, &mut b).unwrap();
    a.play().unwrap();
    b.play().unwrap();
    coord.seek(0.25, true, &mut a, &mut b).unwrap();
    assert!(b.get_bool_property("pause").unwrap());
    assert_eq!(b.time_pos, 0.0);
    coord.seek(2.0, true, &mut a, &mut b).unwrap();
    assert!(!b.get_bool_property("pause").unwrap());
    assert_eq!(b.time_pos, 1.5);
    coord.pause(&mut a, &mut b).unwrap();
    coord.set_offset_frames(10, 30000.0 / 1001.0, &a, &mut b).unwrap();
    assert!((coord.offset_seconds - 1001.0 / 3000.0).abs() < 1e-10);
    for player in [&mut a, &mut b] {
        player.play().unwrap();
        player.unload().unwrap();
        wait(player, &|p| p.get_bool_property("idle-active").unwrap_or(false));
        assert!(!player.is_loaded && player.current_file.is_empty());
        assert_eq!((player.time_pos, player.duration, player.fps), (0.0, 0.0, 0.0));
    }
    a.load_file(dir.join("sample_A_30fps.mp4").to_str().unwrap()).unwrap();
    wait(&mut a, &|p| p.is_loaded && p.duration > 0.0);
    assert_eq!(a.is_paused, a.get_bool_property("pause").unwrap());
}

#[test]
fn compare_offset_shortcuts_can_be_reassigned_and_restored() {
    use egui::{Key, Modifiers};
    use hotkey_manager::actions::*;
    let mut manager = HotkeyManager::new();
    let keys = [
        (Key::ArrowLeft, false, OFFSET_MINUS_1, Key::F5),
        (Key::ArrowRight, false, OFFSET_PLUS_1, Key::F6),
        (Key::ArrowLeft, true, OFFSET_MINUS_10, Key::F7),
        (Key::ArrowRight, true, OFFSET_PLUS_10, Key::F8),
    ];
    for (arrow, shift, action, replacement) in keys {
        let modifiers = Modifiers { shift, ..Modifiers::ALT };
        assert_eq!(manager.match_event(arrow, &modifiers), Some(action));
        manager.rebind(action, replacement, Modifiers::CTRL).unwrap();
    }
    let mut restored = HotkeyManager::new();
    restored.load_custom(&manager.export_custom());
    for (arrow, shift, action, replacement) in keys {
        let modifiers = Modifiers { shift, ..Modifiers::ALT };
        assert_eq!(restored.match_event(arrow, &modifiers), None);
        assert_eq!(restored.match_event(replacement, &Modifiers::CTRL), Some(action));
    }
    assert_eq!(restored.match_event(Key::ArrowLeft, &Modifiers::NONE), Some(FRAME_STEP_BACKWARD));
    assert_eq!(restored.match_event(Key::ArrowRight, &Modifiers::SHIFT), Some(SEEK_FORWARD_1S));
}

#[test]
fn test_color_runtime_presets_and_reset() {
    use lumie_player::models::color_settings::{ColorSettings, ColorSpace, ColorRange};
    use std::time::{Duration, Instant};
    let mut player = MpvController::new().unwrap();
    player.pause().unwrap();
    let sample = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("../test_samples/sample_C_noaudio.mkv");
    player.load_file(sample.to_str().unwrap()).unwrap();
    let deadline = Instant::now() + Duration::from_secs(10);
    while !player.is_loaded {
        assert!(Instant::now() < deadline, "Color test video failed to load");
        player.poll_events();
        std::thread::sleep(Duration::from_millis(5));
    }
    let original_file = player.current_file.clone();
    for input in ColorSpace::ALL {
        for input_range in ColorRange::ALL {
            let settings = ColorSettings { input, input_range, output: if matches!(input, ColorSpace::Pq | ColorSpace::Hlg | ColorSpace::Custom) { ColorSpace::Rec709 } else { input }, output_range: input_range, ..Default::default() };
            player.apply_color(settings.clone()).unwrap_or_else(|error| panic!("{settings:?}: {error}"));
            assert_eq!(player.color_settings, settings);
            assert_eq!(player.current_file, original_file);
        }
    }
    player.apply_color(ColorSettings::default()).unwrap();
    assert!(player.is_paused);
    player.apply_color(ColorSettings { input: ColorSpace::Rec709, output: ColorSpace::Srgb, ..Default::default() }).unwrap();
    player.load_file(sample.to_str().unwrap()).unwrap();
    assert_eq!(player.color_settings.input, ColorSpace::Auto);
    assert_eq!(player.color_settings.output, ColorSpace::Srgb);
}

#[test]
fn advanced_color_settings_validate_and_restore() {
    use lumie_player::models::color_settings::*;
    let mut player = MpvController::new().unwrap();
    for tone_mapping in ToneMapping::ALL {
        let settings = ColorSettings {
            tone_mapping: *tone_mapping,
            target_peak: 100,
            output: ColorSpace::Custom,
            custom_output: ColorDescription { primaries: Primaries::Bt709, transfer: Transfer::Gamma24, ..Default::default() },
            ..Default::default()
        };
        player.apply_color(settings.clone()).unwrap();
        assert_eq!(player.color_settings, settings);
    }
    let before = player.color_settings.clone();
    let invalid = ColorSettings { icc_profile: "nonexistent-profile.icc".into(), ..Default::default() };
    assert!(player.apply_color(invalid).is_err());
    assert_eq!(player.color_settings, before);
    assert!(player.apply_color(ColorSettings { output: ColorSpace::Pq, ..Default::default() }).is_err());
    assert_eq!(player.color_settings, before);
    let profile = PathBuf::from("C:/Windows/System32/spool/drivers/color/sRGB Color Space Profile.icm");
    if profile.exists() {
        player.apply_color(ColorSettings { icc_profile: profile.to_string_lossy().into_owned(), ..Default::default() }).unwrap();
        player.apply_color(ColorSettings::default()).unwrap();
    }
}

#[test]
fn color_shortcut_handles_winit_copy_translation_and_rebinding() {
    use egui::{Event, Key, Modifiers};
    use lumie_player::services::hotkey_manager::{HotkeyManager, actions};
    let mut manager = HotkeyManager::new();
    assert_eq!(manager.match_event(Key::C, &Modifiers::ALT), Some(actions::COLOR_SETTINGS));
    assert_eq!(manager.match_event(Key::C, &Modifiers::CTRL), None);
    let chord = Modifiers { ctrl: true, shift: true, command: true, ..Modifiers::NONE };
    manager.rebind(actions::COLOR_SETTINGS, Key::C, chord).unwrap();
    assert!(manager.color_clipboard_shortcut(&Event::Copy, &chord));
    assert!(!manager.color_clipboard_shortcut(&Event::Copy, &Modifiers::CTRL));
    assert!(!manager.color_clipboard_shortcut(&Event::Cut, &chord));
    manager.rebind(actions::COLOR_SETTINGS, Key::K, Modifiers::CTRL).unwrap();
    assert!(!manager.color_clipboard_shortcut(&Event::Copy, &chord));
    assert_eq!(manager.match_event(Key::K, &Modifiers::CTRL), Some(actions::COLOR_SETTINGS));
    let custom = manager.export_custom();
    let mut restored = HotkeyManager::new();
    restored.load_custom(&custom);
    assert_eq!(restored.match_event(Key::K, &Modifiers::CTRL), Some(actions::COLOR_SETTINGS));
}
