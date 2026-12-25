use std::{collections::HashSet, sync::Arc};
use crossbeam_channel::{unbounded, Receiver, Sender};
use eframe::egui;
use tokio::runtime::Runtime;

use crate::models::{MediaItem, MediaMetadata};
use crate::models::media_item::same_media_path;
use crate::services::{
    hotkey_manager::actions,
    AudioSource, FfmpegService, HotkeyManager, LoopMode, MpvController, PlaybackCoordinator,
    SettingsService, ViewMode, WaveformService,
};
use crate::services::release_seek::ReleaseSeek;
use crate::state::{AppState, split_wipe::divider_start};
use crate::ui::*;
use crate::utils::platform::VideoHost;

#[derive(Default)]
struct Scrub {
    target: Option<f64>,
    dispatched: Option<(f64, std::time::Instant)>,
    changed: Option<std::time::Instant>,
    started: Option<std::time::Instant>,
}

impl Scrub {
    fn preview_due(&mut self, target: f64, dual: bool, now: std::time::Instant) -> bool {
        use std::time::Duration;
        let start = *self.started.get_or_insert(now);
        if self.target != Some(target) {
            self.changed = Some(now);
        }
        self.target = Some(target);
        let last = self.dispatched.map_or(start, |(_, sent)| sent);
        if self.dispatched.is_some_and(|(prev, sent)| {
            prev == target || now.duration_since(sent) < Duration::from_millis(50)
        }) {
            return false;
        }
        // Delay expensive paired exact seeks until a short dwell, but update
        // during long continuous drags even if the pointer never stops.
        !dual || now.duration_since(last) >= Duration::from_millis(200)
            || self.changed.is_some_and(|t| now.duration_since(t) >= Duration::from_millis(50))
    }
}

struct ActiveExport {
    cancel: Option<tokio::sync::oneshot::Sender<()>>,
    handle: tokio::task::JoinHandle<()>,
    progress: f32,
}

pub enum AsyncEvent {
    ExportProgress(f32),
    ExportFinished(std::io::Result<std::path::PathBuf>),
    PresentationTimes { path: String, times: Vec<f64>, is_b: bool },
    MetadataLoadedA(MediaMetadata),
    MetadataLoadedB(MediaMetadata),
    WaveformLoaded { path: String, peaks: Vec<f32> },
    PlaylistItemMetadataLoaded { path: String, metadata: MediaMetadata },
    WatchedFolderSync { folder: std::path::PathBuf, added: Vec<std::path::PathBuf>, removed: Vec<std::path::PathBuf> },
}

fn is_supported_video(path: &std::path::Path) -> bool {
    let Some(ext) = path.extension().and_then(|e| e.to_str()) else {
        return false;
    };
    let dot_ext = format!(".{}", ext.to_ascii_lowercase());
    crate::utils::platform::VIDEO_EXTENSIONS.contains(&dot_ext.as_str())
}

fn setup_custom_fonts(ctx: &egui::Context) {
    let mut fonts = egui::FontDefinitions::default();

    fonts.font_data.insert(
        "roboto_regular".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Roboto-Regular.ttf"
        ))),
    );

    fonts.font_data.insert(
        "roboto_medium".to_owned(),
        std::sync::Arc::new(egui::FontData::from_static(include_bytes!(
            "../assets/fonts/Roboto-Medium.ttf"
        ))),
    );

    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(0, "roboto_medium".to_owned());
    fonts
        .families
        .entry(egui::FontFamily::Proportional)
        .or_default()
        .insert(1, "roboto_regular".to_owned());

    fonts
        .families
        .entry(egui::FontFamily::Monospace)
        .or_default()
        .push("roboto_regular".to_owned());

    ctx.set_fonts(fonts);
}

pub struct LumieApp {
    brand_icon: egui::TextureHandle,
    ui_ctx: egui::Context,
    playlist_rect: Option<egui::Rect>,
    state: AppState,
    player_a: MpvController,
    player_b: MpvController,
    coordinator: PlaybackCoordinator,
    ffmpeg_svc: Arc<FfmpegService>,
    waveform_svc: Arc<WaveformService>,
    waveform_path: Option<String>,
    waveform_pending: HashSet<String>,
    waveform_bars: waveform_widget::WaveformBars,
    settings_svc: SettingsService,
    hotkey_mgr: HotkeyManager,
    preview_export: Option<std::time::Instant>,
    color_dialog: crate::ui::color_dialog::ColorDialog,
    export_dialog: export_dialog::ExportDialog,
    exporting: Option<ActiveExport>,
    exported: Option<(std::path::PathBuf, String)>,
    tokio_rt: Runtime,
    async_tx: Sender<AsyncEvent>,
    async_rx: Receiver<AsyncEvent>,
    video_host: Option<VideoHost>,
    capture: Option<Vec<(bool, std::path::PathBuf)>>,
    last_color_display_check: std::time::Instant,
    last_folder_sync_check: std::time::Instant,
    pending_initial_files: Vec<String>,
    scrub: Scrub,
    release: Option<ReleaseSeek>,
    seek_bench: Option<crate::services::seek_bench::SeekBench>,
    gpu_bench: Option<crate::services::gpu_bench::Benchmark>,
}

impl LumieApp {
    pub fn new(
        cc: &eframe::CreationContext<'_>,
        initial_args: Vec<String>,
        icon: &egui::IconData,
    ) -> Self {
        setup_custom_fonts(&cc.egui_ctx);
        crate::ui::theme::setup_monokai_theme(&cc.egui_ctx);
        let brand_icon = cc.egui_ctx.load_texture(
            "lumieplayer-logo",
            egui::ColorImage::from_rgba_unmultiplied(
                [icon.width as usize, icon.height as usize],
                &icon.rgba,
            ),
            egui::TextureOptions::LINEAR,
        );

        let tokio_rt = Runtime::new().expect("Failed to initialize tokio runtime");
        let (async_tx, async_rx) = unbounded();

        let ffmpeg_svc = Arc::new(FfmpegService::new());
        let waveform_svc = Arc::new(WaveformService::new(ffmpeg_svc.clone()));
        let settings_svc = SettingsService::new();
        let mut hotkey_mgr = HotkeyManager::new();

        let player_a = MpvController::new().expect("Failed to initialize MpvController A");
        let player_b = MpvController::new().expect("Failed to initialize MpvController B");
        let mut coordinator = PlaybackCoordinator::new();

        let settings = settings_svc.current().clone();
        coordinator.master_volume = settings.default_volume;
        coordinator.playback_speed = settings.playback_speed;
        coordinator.loop_mode = if settings.loop_mode == "Loop" { LoopMode::Loop } else { LoopMode::Once };
        hotkey_mgr.load_custom(&settings.custom_hotkeys);

        let state = AppState {
            is_waveform_visible: settings.show_waveform,
            is_playlist_visible: settings.show_playlist,
            time_display_format: settings.time_display_format.clone(),
            ..Default::default()
        };

        let mut app = Self {
            brand_icon,
            ui_ctx: cc.egui_ctx.clone(),
            playlist_rect: None,
            state,
            player_a,
            player_b,
            coordinator,
            ffmpeg_svc,
            waveform_svc,
            waveform_path: None,
            waveform_pending: HashSet::new(),
            waveform_bars: waveform_widget::WaveformBars::default(),
            settings_svc,
            hotkey_mgr,
            preview_export: None,
            color_dialog: Default::default(),
            export_dialog: Default::default(),
            exporting: None,
            exported: None,
            tokio_rt,
            async_tx,
            async_rx,
            video_host: None,
            capture: None,
            last_color_display_check: std::time::Instant::now(),
            last_folder_sync_check: std::time::Instant::now(),
            pending_initial_files: Vec::new(),
            scrub: Scrub::default(),
            release: None,
            seek_bench: crate::services::seek_bench::SeekBench::new(initial_args.len() == 3),
            gpu_bench: crate::services::gpu_bench::Benchmark::from_env(),
        };

        let mut screenshot_path = None;
        let mut preview_export = false;
        let mut file_args = Vec::new();
        let mut iter = initial_args.into_iter().skip(1);
        while let Some(arg) = iter.next() {
            match arg.as_str() {
                "--export-dialog" => preview_export = true,
                "--hotkeys" => app.state.show_hotkey_dialog = true,
                "--color-settings" => app.color_dialog.open = true,
                "--metadata" => app.state.show_metadata_dialog = true,
                "--jump" => app.state.show_jump_dialog = true,
                "--about" => app.state.show_about_dialog = true,
                "--test-loop" => {
                    app.coordinator.loop_start = Some(2.0);
                    app.coordinator.loop_end = Some(6.5);
                }
                "--screenshot" => {
                    if let Some(path) = iter.next() {
                        screenshot_path = Some(path);
                    }
                }
                _ => file_args.push(arg),
            }
        }
        app.state.screenshot_path = screenshot_path;
        app.preview_export = (preview_export && app.state.screenshot_path.is_some()).then(std::time::Instant::now);
        // Defer loading CLI / Explorer "Open with" file args until VideoHost attaches its child HWNDs in update()
        app.pending_initial_files = file_args;

        app
    }

    pub fn probe_playlist_item(&self, path: &str) {
        let ffmpeg = self.ffmpeg_svc.clone();
        let tx = self.async_tx.clone();
        let path_buf = std::path::PathBuf::from(path);
        let path_str = path.to_string();
        let ctx = self.ui_ctx.clone();
        self.tokio_rt.spawn(async move {
            if let Ok(meta) = ffmpeg.get_metadata(path_buf).await {
                let _ = tx.send(AsyncEvent::PlaylistItemMetadataLoaded { path: path_str, metadata: meta });
                ctx.request_repaint();
            }
        });
    }

    pub fn import_folder(&mut self, folder: &std::path::Path) {
        if !folder.is_dir() {
            return;
        }

        let mut entries: Vec<(std::path::PathBuf, std::time::SystemTime)> = Vec::new();
        if let Ok(read_dir) = std::fs::read_dir(folder) {
            for entry in read_dir.flatten() {
                let path = entry.path();
                if path.is_file() && is_supported_video(&path) {
                    let mod_time = entry
                        .metadata()
                        .and_then(|m| m.modified())
                        .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                    entries.push((path, mod_time));
                }
            }
        }

        // Mặc định sắp xếp theo thời gian sửa đổi mới nhất (newest first)
        entries.sort_by(|a, b| b.1.cmp(&a.1));

        let folder_name = folder
            .file_name()
            .and_then(|n| n.to_str())
            .unwrap_or("Folder")
            .to_string();
        let total_count = entries.len();

        // Clear existing playlist when selecting a new folder
        let ordered_paths: Vec<std::path::PathBuf> = entries.iter().map(|(p, _)| p.clone()).collect();
        self.state.replace_playlist_with_folder(folder.to_path_buf(), &ordered_paths);

        let item_paths: Vec<String> = self.state.playlist.iter().map(|m| m.file_path.clone()).collect();
        for path_str in &item_paths {
            self.probe_playlist_item(path_str);
        }


        // Automatically switch Video A to the newest video in the new folder
        if let Some(first_path) = item_paths.first() {
            self.load_video_a(first_path);
        }

        self.state.status_message = format!(
            "Đã nhập thư mục: {} ({} video, tự động đồng bộ)",
            folder_name, total_count
        );
    }

    fn finish_release(&mut self) {
        if let Some(seek) = self.release.take()
            && let Err(err) = seek.finish(&mut self.player_a, &mut self.player_b)
        {
            self.state.status_message = format!("Resume failed: {err}");
        }
    }

    fn scrub_to(&mut self, target: f64, preview: bool) {
        if !preview && self.scrub.target.is_some() {
            self.scrub = Scrub::default();
            let resume = self.release.take().map_or(!self.player_a.is_paused, |s| s.resume);
            match ReleaseSeek::begin(&self.coordinator, &mut self.player_a, &mut self.player_b, target, resume) {
                Ok(seek) => self.release = Some(seek),
                Err(err) => self.state.status_message = format!("Seek failed: {err}"),
            }
            return;
        }
        self.finish_release();
        let dual = self.coordinator.mode == ViewMode::Compare && self.player_b.is_loaded;
        if preview {
            let now = std::time::Instant::now();
            if !self.scrub.preview_due(target, dual, now) {
                return;
            }
            if self.scrub.dispatched.is_some() && (self.player_a.get_bool_property("seeking").unwrap_or(false)
                || (dual && self.player_b.get_bool_property("seeking").unwrap_or(false))) {
                return;
            }
            self.scrub.dispatched = Some((target, now));
        } else {
            self.scrub = Scrub::default();
        }

        // Independent keyframes need not coincide across two different GOPs.
        let result = if preview && !dual {
            self.player_a.preview_keyframe(target)
        } else {
            self.coordinator.seek(target, true, &mut self.player_a, &mut self.player_b)
        };
        if let Err(err) = result {
            self.state.status_message = format!("Seek failed: {err}");
        }
    }

    fn probe_active_video(&self, path: &str, is_b: bool) {
        let ffmpeg = self.ffmpeg_svc.clone();
        let tx = self.async_tx.clone();
        let path = path.to_owned();
        let ctx = self.ui_ctx.clone();
        self.tokio_rt.spawn(async move {
            if let Ok(meta) = ffmpeg.get_metadata(&path).await {
                let event = if is_b {
                    AsyncEvent::MetadataLoadedB(meta.clone())
                } else {
                    AsyncEvent::MetadataLoadedA(meta.clone())
                };
                let _ = tx.send(event);
                ctx.request_repaint();
                if let Some(times) = ffmpeg.presentation_times(&meta).await {
                    let _ = tx.send(AsyncEvent::PresentationTimes { path, times, is_b });
                    ctx.request_repaint();
                }
            }
        });
    }

    pub fn load_video_a(&mut self, path: &str) {
        self.finish_release();
        self.scrub = Scrub::default();
        if !std::path::Path::new(path).is_file() {
            self.state.status_message = format!("Video A file not found: {path}");
            return;
        }
        if let Err(err) = self.player_a.load_file(path) {
            self.state.status_message = format!("Could not open Video A: {err}");
            return;
        }

        // Clear Mark A-B (loop in/out) whenever switching to a new video
        self.coordinator.clear_loop();

        let item = MediaItem::new(path);
        self.state.file_a = Some(item.clone());
        self.state.status_message = format!("Loaded Video A: {}", item.file_name);

        if !self.state.playlist.iter().any(|p| same_media_path(&p.file_path, path)) {
            self.state.playlist.push(item);
            self.probe_playlist_item(path);
        }

        self.probe_active_video(path, false);

    }

    pub fn load_video_b(&mut self, path: &str) {
        self.finish_release();
        self.scrub = Scrub::default();
        if !std::path::Path::new(path).is_file() {
            self.state.status_message = format!("Video B file not found: {path}");
            return;
        }
        let _ = self.player_b.pause();
        if let Err(err) = self.player_b.load_file(path) {
            self.state.status_message = format!("Could not open Video B: {err}");
            return;
        }

        // A new B can have a different frame rate and sync point.
        self.coordinator.offset_seconds = 0.0;
        let item = MediaItem::new(path);
        self.state.file_b = Some(item.clone());
        self.state.is_compare_mode = true;
        let _ = self.coordinator.set_view_mode(ViewMode::Compare, &mut self.player_a, &mut self.player_b);
        self.state.status_message = format!("Compare mode active: Video B is {}", item.file_name);

        if !self.state.playlist.iter().any(|p| same_media_path(&p.file_path, path)) {
            self.state.playlist.push(item);
            self.probe_playlist_item(path);
        }

        self.probe_active_video(path, true);

    }

    fn update_active_waveform(&mut self, ctx: &egui::Context) {
        let target_file = if self.coordinator.audio_source == AudioSource::VideoB
            && self.state.is_compare_mode
        {
            self.state.file_b.as_ref()
        } else {
            self.state.file_a.as_ref()
        };
        let target_path = target_file.map(|file| file.file_path.as_str());
        if self.waveform_path.as_deref() == target_path {
            return;
        }

        self.waveform_path = target_path.map(str::to_owned);
        self.state.waveform_data.clear();
        self.waveform_bars.invalidate();
        let Some(path) = self.waveform_path.clone() else {
            return;
        };
        if !self.waveform_pending.insert(path.clone()) {
            return;
        }
        let wf_svc = self.waveform_svc.clone();
        let tx = self.async_tx.clone();
        let ctx = ctx.clone();
        self.tokio_rt.spawn(async move {
            let peaks = wf_svc.get_waveform(&path).await.unwrap_or_default();
            if tx.send(AsyncEvent::WaveformLoaded { path, peaks }).is_ok() {
                ctx.request_repaint();
            }
        });
    }

    pub fn toggle_fullscreen(&mut self, ctx: &egui::Context) {
        self.state.is_fullscreen = !self.state.is_fullscreen;
        ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(self.state.is_fullscreen));
        self.state.status_message = if self.state.is_fullscreen {
            "Chế độ toàn màn hình (Fullscreen: ON) - Nhấn F11 hoặc Esc để thoát".to_string()
        } else {
            "Thoát toàn màn hình (Fullscreen: OFF)".to_string()
        };
    }

    pub fn exit_fullscreen(&mut self, ctx: &egui::Context) {
        if self.state.is_fullscreen {
            self.state.is_fullscreen = false;
            ctx.send_viewport_cmd(egui::ViewportCommand::Fullscreen(false));
            self.state.status_message = "Thoát toàn màn hình".to_string();
        }
    }

    fn handle_keyboard_shortcuts(&mut self, ctx: &egui::Context) {
        if self.color_dialog.open { return; }
        if ctx.input(|i| i.key_pressed(egui::Key::Escape)) {
            if self.state.recording_hotkey_action.is_some() {
                self.state.recording_hotkey_action = None;
                return;
            }
            if self.state.show_hotkey_dialog {
                self.state.show_hotkey_dialog = false;
                return;
            }
            if self.state.show_metadata_dialog {
                self.state.show_metadata_dialog = false;
                return;
            }
            if self.state.show_about_dialog {
                self.state.show_about_dialog = false;
                return;
            }
            if self.state.show_jump_dialog {
                self.state.show_jump_dialog = false;
                return;
            }
            if self.state.is_fullscreen {
                self.exit_fullscreen(ctx);
                return;
            }
        }

        if ctx.input(|i| i.modifiers.is_none() && i.key_pressed(egui::Key::F11)) {
            self.toggle_fullscreen(ctx);
            return;
        }

        if self.state.recording_hotkey_action.is_some() || self.state.show_jump_dialog {
            return;
        }

        // Playlist keyboard navigation: Up / Down arrows to select, Enter to play
        if !self.state.playlist.is_empty() && ctx.input(|i| i.modifiers.is_none()) {
            if ctx.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
                let current = self.state.selected_playlist_index;
                let new_idx = match current {
                    Some(idx) => if idx > 0 { idx - 1 } else { 0 },
                    None => self.state.playlist.len().saturating_sub(1),
                };
                self.state.selected_playlist_index = Some(new_idx);
                self.state.scroll_to_selected = true;
                if let Some(item) = self.state.playlist.get(new_idx) {
                    self.state.status_message = format!("Chọn video [{} / {}]: {}", new_idx + 1, self.state.playlist.len(), item.file_name);
                }
                return;
            }

            if ctx.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
                let current = self.state.selected_playlist_index;
                let new_idx = match current {
                    Some(idx) => if idx + 1 < self.state.playlist.len() { idx + 1 } else { idx },
                    None => 0,
                };
                self.state.selected_playlist_index = Some(new_idx);
                self.state.scroll_to_selected = true;
                if let Some(item) = self.state.playlist.get(new_idx) {
                    self.state.status_message = format!("Chọn video [{} / {}]: {}", new_idx + 1, self.state.playlist.len(), item.file_name);
                }
                return;
            }

            if ctx.input(|i| i.key_pressed(egui::Key::Enter)) {
                if let Some(idx) = self.state.selected_playlist_index {
                    let maybe_item = self.state.playlist.get(idx).map(|item| (item.file_path.clone(), item.file_name.clone(), self.state.playlist.len()));
                    if let Some((path, name, total)) = maybe_item {
                        self.load_video_a(&path);
                        self.state.status_message = format!("Phát từ Playlist [{} / {}]: {}", idx + 1, total, name);
                        return;
                    }
                }
            }
        }

        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            if !ctx.wants_keyboard_input()
                && self.hotkey_mgr.color_clipboard_shortcut(&ev, &ctx.input(|i| i.modifiers))
            {
                self.execute_action(ctx, actions::COLOR_SETTINGS);
                continue;
            }
            if let egui::Event::Key { key, pressed: true, modifiers, repeat, .. } = ev {
                let matched_action = self.hotkey_mgr.match_event(key, &modifiers).map(|s| s.to_string());
                if let Some(action_id) = matched_action {
                    if repeat && matches!(action_id.as_str(), actions::CLEAR_PLAYLIST | actions::SCREENSHOT | actions::TOGGLE_HOTKEYS | actions::EXPORT_AB | actions::COLOR_SETTINGS) {
                        continue;
                    }
                    self.execute_action(ctx, &action_id);
                }
            }
        }
    }

    fn capture_frames(&mut self) {
        if self.capture.is_some() {
            return;
        }
        let a = self.state.file_a.is_some();
        let b = self.state.is_compare_mode && self.state.file_b.is_some();
        if !(a || b) || (a && !self.player_a.is_loaded) || (b && !self.player_b.is_loaded) {
            self.state.status_message = "Screenshot unavailable: wait for video to load".into();
            return;
        }
        let Some(dir) = directories::UserDirs::new()
            .and_then(|dirs| dirs.picture_dir().map(|p| p.join("LumiePlayer")))
        else {
            self.state.status_message = "Pictures folder unavailable".into();
            return;
        };
        if let Err(err) = std::fs::create_dir_all(&dir) {
            self.state.status_message = format!("Cannot create {}: {err}", dir.display());
            return;
        }
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_micros();
        let mut files = Vec::new();
        for (active, secondary, role, player) in [
            (a, false, "A", &mut self.player_a),
            (b, true, "B", &mut self.player_b),
        ] {
            if active {
                let path = dir.join(format!("Lumie-{stamp}-{role}.png"));
                if path.exists() || player.save_frame(&path).is_err() {
                    player.screenshot_result = Some(false);
                }
                files.push((secondary, path));
            }
        }
        self.capture = Some(files);
        self.state.status_message = "Saving screenshot...".into();
    }

    fn check_capture(&mut self, ctx: &egui::Context) {
        let Some(files) = &self.capture else { return };
        let mut messages = Vec::new();
        for (secondary, path) in files {
            let player = if *secondary { &self.player_b } else { &self.player_a };
            let Some(saved) = player.screenshot_result else {
                ctx.request_repaint_after(std::time::Duration::from_millis(50));
                return;
            };
            let label = if saved { "Saved" } else { "Failed" };
            messages.push(format!("{label}: {}", path.display()));
        }
        self.state.status_message = messages.join(" | ");
        self.capture = None;
    }

    fn fps_b(&self) -> f64 {
        self.state.file_b.as_ref().and_then(|file| file.metadata.as_ref())
            .map_or(0.0, |meta| meta.fps)
    }

    fn clear_playlist(&mut self) {
        self.release = None;
        self.scrub = Scrub::default();
        let a = self.player_a.unload();
        let b = self.player_b.unload();
        self.coordinator.clear_loop();
        self.coordinator.offset_seconds = 0.0;
        self.coordinator.audio_source = AudioSource::VideoA;
        let mode = self.coordinator.set_view_mode(ViewMode::Single, &mut self.player_a, &mut self.player_b);
        self.state.clear_playlist();
        self.pending_initial_files.clear();
        self.waveform_path = None;
        self.waveform_bars.invalidate();
        self.export_dialog.open = false;
        self.state.status_message = match a.and(b).and(mode) {
            Ok(()) => "Playlist cleared".into(),
            Err(err) => format!("Could not close playback cleanly: {err}"),
        };
        self.ui_ctx.request_repaint();
    }

    fn adjust_compare_offset(&mut self, delta: i64) {
        if !self.state.is_compare_mode {
            return;
        }
        self.finish_release();
        let fps_b = self.fps_b();
        let Some(current) = self.coordinator.offset_frames(fps_b) else { return };
        let frames = if delta == 0 { 0 } else { current.saturating_add(delta) };
        if let Err(err) = self.coordinator.set_offset_frames(frames, fps_b, &self.player_a, &mut self.player_b) {
            self.state.status_message = format!("Could not align Video B: {err}");
        }
    }

    fn execute_action(&mut self, ctx: &egui::Context, action_id: &str) {
        if let Some(seek) = &mut self.release {
            match action_id {
                actions::PLAY_PAUSE => {
                    seek.resume = !seek.resume;
                    return;
                }
                actions::FRAME_STEP_FORWARD | actions::FRAME_STEP_BACKWARD => self.release = None,
                actions::SEEK_FORWARD_1S | actions::SEEK_BACKWARD_1S
                | actions::JUMP_TO_START_LOOP_IN | actions::JUMP_TO_END_LOOP_OUT => self.finish_release(),
                _ => {}
            }
        }
        match action_id {
            actions::OFFSET_MINUS_1 => self.adjust_compare_offset(-1),
            actions::OFFSET_PLUS_1 => self.adjust_compare_offset(1),
            actions::OFFSET_MINUS_10 => self.adjust_compare_offset(-10),
            actions::OFFSET_PLUS_10 => self.adjust_compare_offset(10),
            actions::CLEAR_PLAYLIST => self.clear_playlist(),
            actions::EXPORT_AB => {
                if let Some(reason) = export_dialog::unavailable(&self.state, &self.coordinator, self.exporting.is_some()) {
                    self.state.status_message = reason.into();
                } else if !self.export_dialog.open {
                    self.export_dialog = Default::default();
                    self.export_dialog.open = true;
                }
            }
            actions::COPY_CURRENT_TIME => {
                // Use the same primary timeline and frame numbering as the controls.
                let player = if self.state.file_a.is_some() {
                    &self.player_a
                } else if self.state.is_compare_mode && self.state.file_b.is_some() {
                    &self.player_b
                } else {
                    return;
                };
                if !player.is_loaded { return; }
                let value = if self.state.time_display_format == "Frames" {
                    crate::utils::timecode::calculate_frame(player.time_pos, player.fps).to_string()
                } else {
                    crate::utils::timecode::format_timecode(player.time_pos)
                };
                ctx.copy_text(value.clone());
                self.state.status_message = format!("Copied: {value}");
            }
            actions::SCREENSHOT => self.capture_frames(),
            actions::PLAY_PAUSE => {
                let _ = self.coordinator.toggle_play_pause(&mut self.player_a, &mut self.player_b);
            }
            actions::FRAME_STEP_FORWARD => {
                let _ = self.coordinator.frame_step_forward(&mut self.player_a, &mut self.player_b);
            }
            actions::FRAME_STEP_BACKWARD => {
                let _ = self.coordinator.frame_step_backward(&mut self.player_a, &mut self.player_b);
            }
            actions::SEEK_FORWARD_1S => {
                let _ = self.coordinator.seek_relative(1.0, &mut self.player_a, &mut self.player_b);
            }
            actions::SEEK_BACKWARD_1S => {
                let _ = self.coordinator.seek_relative(-1.0, &mut self.player_a, &mut self.player_b);
            }
            actions::JUMP_TO_START_LOOP_IN => {
                let target = self.coordinator.loop_start.unwrap_or(0.0);
                let _ = self.coordinator.seek(target, true, &mut self.player_a, &mut self.player_b);
                self.state.status_message = format!("Jumped to start / loop in ({:.3}s)", target);
            }
            actions::JUMP_TO_END_LOOP_OUT => {
                let target = self.coordinator.loop_end.unwrap_or(self.player_a.duration);
                let _ = self.coordinator.seek(target, true, &mut self.player_a, &mut self.player_b);
                self.state.status_message = format!("Jumped to end / loop out ({:.3}s)", target);
            }
            actions::TOGGLE_LOOP_MODE => {
                self.coordinator.loop_mode = match self.coordinator.loop_mode {
                    LoopMode::Once => LoopMode::Loop,
                    LoopMode::Loop => LoopMode::Once,
                };
            }
            actions::SET_LOOP_A => {
                let pos = self.player_a.time_pos;
                if let Some(end) = self.coordinator.loop_end {
                    if pos > end {
                        self.coordinator.loop_start = Some(end);
                        self.coordinator.loop_end = Some(pos);
                        self.state.status_message = format!("Loop A-B: {:.3}s ➔ {:.3}s (Đã tự động đảo vị trí A ➔ B)", end, pos);
                    } else {
                        self.coordinator.loop_start = Some(pos);
                        self.state.status_message = format!("Loop In (A) set at {:.3}s", pos);
                    }
                } else {
                    self.coordinator.loop_start = Some(pos);
                    self.state.status_message = format!("Loop In (A) set at {:.3}s", pos);
                }
            }
            actions::SET_LOOP_B => {
                let pos = self.player_a.time_pos;
                if let Some(start) = self.coordinator.loop_start {
                    if pos < start {
                        self.coordinator.loop_start = Some(pos);
                        self.coordinator.loop_end = Some(start);
                        self.state.status_message = format!("Loop A-B: {:.3}s ➔ {:.3}s (Đã tự động đảo vị trí A ➔ B)", pos, start);
                    } else {
                        self.coordinator.loop_end = Some(pos);
                        self.state.status_message = format!("Loop Out (B) set at {:.3}s", pos);
                    }
                } else {
                    self.coordinator.loop_end = Some(pos);
                    self.state.status_message = format!("Loop Out (B) set at {:.3}s", pos);
                }
            }
            actions::CLEAR_LOOP => {
                self.coordinator.loop_start = None;
                self.coordinator.loop_end = None;
                self.state.status_message = "Loop points cleared".to_string();
            }
            actions::TOGGLE_FULLSCREEN => {
                self.toggle_fullscreen(ctx);
            }
            actions::TOGGLE_WAVEFORM => {
                self.state.is_waveform_visible = !self.state.is_waveform_visible;
            }
            actions::TOGGLE_PLAYLIST => {
                self.state.is_playlist_visible = !self.state.is_playlist_visible;
            }
            actions::COLOR_SETTINGS => { self.color_dialog.open = true; }
            actions::TOGGLE_INSPECTOR => {
                self.state.show_metadata_dialog = !self.state.show_metadata_dialog;
            }
            actions::TOGGLE_HOTKEYS => {
                self.state.show_hotkey_dialog = !self.state.show_hotkey_dialog;
            }
            actions::TOGGLE_MUTE => {
                let muted = !self.coordinator.is_muted;
                let _ = self.coordinator.set_mute(muted, &mut self.player_a, &mut self.player_b);
            }
            actions::OPEN_FILE_A => {
                self.browse_file_a();
            }
            actions::OPEN_FILE_B => {
                self.browse_file_b();
            }
            actions::JUMP_TO_TIMECODE => {
                self.state.show_jump_dialog = true;
            }
            _ => {}
        }
    }

    fn start_export(&mut self, job: crate::services::export_service::ExportRequest) {
        let (cancel, rx) = tokio::sync::oneshot::channel();
        let ffmpeg = self.ffmpeg_svc.clone();
        let tx = self.async_tx.clone();
        let ctx = self.ui_ctx.clone();
        let handle = self.tokio_rt.spawn(async move {
            let result = ffmpeg.export(&job, rx, |value| {
                let _ = tx.send(AsyncEvent::ExportProgress(value));
                ctx.request_repaint();
            }).await;
            let _ = tx.send(AsyncEvent::ExportFinished(result.map(|_| job.output)));
            ctx.request_repaint();
        });
        self.exported = None;
        self.exporting = Some(ActiveExport { cancel: Some(cancel), handle, progress: 0. });
    }

    fn export_status(&mut self, ui: &mut egui::Ui) {
        if let Some(active) = &mut self.exporting {
            ui.horizontal(|ui| {
                ui.label("Export A-B");
                ui.add(egui::ProgressBar::new(active.progress).desired_width(200.).show_percentage());
                if active.cancel.is_none() {
                    ui.label("Cancelling...");
                } else if ui.small_button("Cancel").clicked() && let Some(cancel) = active.cancel.take() {
                    let _ = cancel.send(());
                }
            });
        }
    }

    fn execute_toolbar_command(&mut self, ctx: &egui::Context, command: ToolbarCommand) {
        match command {
            ToolbarCommand::Shortcut(action) => self.execute_action(ctx, action),
            ToolbarCommand::LoadFolder => self.browse_folder(),
            ToolbarCommand::AddFiles => self.browse_playlist_files(),
            ToolbarCommand::Exit => ctx.send_viewport_cmd(egui::ViewportCommand::Close),
            ToolbarCommand::ResetZoom => {
                let _ = self.player_a.reset_zoom();
                if self.state.linked_zoom && self.player_b.is_loaded {
                    let _ = self.player_b.reset_zoom();
                }
                self.state.status_message = "Zoom reset to 100% (Fit Window)".to_string();
            }
            ToolbarCommand::Single => self.set_compare_mode(false),
            ToolbarCommand::Compare(layout) => {
                self.state.compare_layout = layout;
                self.set_compare_mode(true);
            }
            ToolbarCommand::About => self.state.show_about_dialog = true,
            ToolbarCommand::PlaybackSpeed(speed) => {
                let _ = self.coordinator.set_speed(speed, &mut self.player_a, &mut self.player_b);
            }
        }
    }

    fn set_compare_mode(&mut self, enabled: bool) {
        if self.state.is_compare_mode == enabled {
            return;
        }
        self.finish_release();
        self.state.is_compare_mode = enabled;
        let mode = if enabled { ViewMode::Compare } else { ViewMode::Single };
        let _ = self.coordinator.set_view_mode(mode, &mut self.player_a, &mut self.player_b);
    }

    fn browse_folder(&mut self) {
        if let Some(folder) = rfd::FileDialog::new()
            .set_title("Chọn thư mục video (Tự động đồng bộ)")
            .pick_folder()
        {
            self.import_folder(&folder);
        }
    }

    fn browse_playlist_files(&mut self) {
        if let Some(paths) = rfd::FileDialog::new()
            .set_title("Add Videos to Playlist")
            .add_filter("Video Files", &["mp4", "mov", "mkv", "avi", "webm", "flv", "wmv", "ts"])
            .pick_files()
        {
            for path in paths {
                let path = path.to_string_lossy();
                if !self.state.playlist.iter().any(|item| same_media_path(&item.file_path, &path)) {
                    self.state.playlist.push(MediaItem::new(path.as_ref()));
                    self.probe_playlist_item(&path);
                }
            }
        }
    }

    fn handle_drag_and_drop(&mut self, ctx: &egui::Context) {
        let dropped = ctx.input(|i| i.raw.dropped_files.clone());
        if dropped.is_empty() {
            return;
        }

        // If a folder is dropped, import it into the playlist with auto-sync
        for f in &dropped {
            if let Some(p) = &f.path {
                if p.is_dir() {
                    self.import_folder(p);
                    return;
                }
            }
        }

        let mut video_paths = Vec::new();
        for f in dropped {
            if let Some(p) = f.path {
                if is_supported_video(&p) {
                    video_paths.push(p.to_string_lossy().to_string());
                }
            }
        }

        if video_paths.is_empty() {
            return;
        }

        let hover_pos = ctx.input(|i| i.pointer.hover_pos());
        let screen_rect = ctx.screen_rect();

        let is_over_playlist = self.state.is_playlist_visible
            && hover_pos.zip(self.playlist_rect).is_some_and(|(pos, panel)| panel.contains(pos));

        if is_over_playlist {
            for path in video_paths {
                if !self.state.playlist.iter().any(|item| same_media_path(&item.file_path, &path)) {
                    self.state.playlist.push(MediaItem::new(&path));
                    self.probe_playlist_item(&path);
                }
            }
            self.state.status_message = "Added dropped files to playlist".to_string();
        } else if self.state.is_compare_mode {
            let is_right_half = hover_pos.map_or(false, |pos| pos.x >= screen_rect.center().x);
            if is_right_half {
                self.load_video_b(&video_paths[0]);
            } else {
                self.load_video_a(&video_paths[0]);
            }
            if video_paths.len() > 1 {
                for path in &video_paths[1..] {
                    if !self.state.playlist.iter().any(|item| same_media_path(&item.file_path, path)) {
                        self.state.playlist.push(MediaItem::new(path));
                        self.probe_playlist_item(path);
                    }
                }
            }
        } else {
            self.load_video_a(&video_paths[0]);
            if video_paths.len() > 1 {
                for path in &video_paths[1..] {
                    if !self.state.playlist.iter().any(|item| same_media_path(&item.file_path, path)) {
                        self.state.playlist.push(MediaItem::new(path));
                        self.probe_playlist_item(path);
                    }
                }
            }
        }
    }

    fn browse_file_a(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Open Video A")
            .add_filter("Video Files", &["mp4", "mov", "mkv", "avi", "webm", "flv", "wmv", "ts"])
            .pick_file()
        {
            let path_str = path.to_string_lossy().to_string();
            self.load_video_a(&path_str);
        }
    }

    fn browse_file_b(&mut self) {
        if let Some(path) = rfd::FileDialog::new()
            .set_title("Open Video B (Compare)")
            .add_filter("Video Files", &["mp4", "mov", "mkv", "avi", "webm", "flv", "wmv", "ts"])
            .pick_file()
        {
            let path_str = path.to_string_lossy().to_string();
            self.load_video_b(&path_str);
        }
    }
}

impl eframe::App for LumieApp {
    fn raw_input_hook(&mut self, _: &egui::Context, input: &mut egui::RawInput) {
        if let Some(bench) = &mut self.seek_bench {
            bench.input(input);
        }
    }

    fn on_exit(&mut self, _: Option<&egui_glow::glow::Context>) {
        if let Some(mut active) = self.exporting.take() {
            drop(active.cancel.take());
            let _ = self.tokio_rt.block_on(active.handle);
        }
    }

    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        if self.last_color_display_check.elapsed() >= std::time::Duration::from_secs(1) {
            self.last_color_display_check = std::time::Instant::now();
            for player in [&mut self.player_a, &mut self.player_b] {
                if player.color_settings.hdr_output() && player.hdr_display_available() != Some(true) {
                    let mut settings = player.color_settings.clone();
                    settings.output = crate::models::color_settings::ColorSpace::Auto;
                    settings.custom_output = Default::default();
                    self.state.status_message = match player.apply_color(settings) {
                        Ok(()) => "HDR display unavailable. Color output reset to Auto".into(),
                        Err(error) => format!("HDR display changed: {error}"),
                    };
                }
            }
        }
        let compare_ready = self.player_a.is_loaded && self.player_b.is_loaded;
        self.player_a.poll_events();
        self.player_b.poll_events();
        let mut settled = self.release.is_none();
        if let Some(seek) = &mut self.release {
            match seek.ready(&mut self.player_a, &mut self.player_b) {
                Ok(done) => settled = done,
                Err(err) => {
                    self.state.status_message = format!("Seek failed: {err}");
                    self.finish_release();
                }
            }
        }
        if settled {
            if let Some(bench) = &mut self.seek_bench {
                bench.tick(ctx, &mut self.coordinator, &mut self.player_a, &mut self.player_b);
            }
            self.finish_release();
        }
        if let Some(bench) = &mut self.gpu_bench {
            bench.tick(ctx, &self.player_a, &self.player_b);
        }

        if let Some(error) = self.player_a.playback_error.take()
            && let Some(file) = self.state.file_a.take()
        {
            self.state.status_message = format!("Could not play {} (mpv error {error})", file.file_name);
        }
        if let Some(error) = self.player_b.playback_error.take()
            && let Some(file) = self.state.file_b.take()
        {
            self.state.status_message = format!("Could not play {} (mpv error {error})", file.file_name);
            self.set_compare_mode(false);
        }

        if !compare_ready && self.player_a.is_loaded && self.player_b.is_loaded {
            let _ = self.coordinator.align_video_b(&self.player_a, &mut self.player_b);
        } else if self.scrub.target.is_none() && self.release.is_none() {
            self.coordinator.sync_tick(&mut self.player_a, &mut self.player_b);
        }
        if self.scrub.target.is_none() && self.release.is_none() {
            let _ = self.coordinator.check_loop_boundary(&mut self.player_a);
        }

        while let Ok(ev) = self.async_rx.try_recv() {
            match ev {
                AsyncEvent::ExportProgress(value) => {
                    if let Some(active) = &mut self.exporting {
                        active.progress = value;
                    }
                }
                AsyncEvent::ExportFinished(result) => {
                    self.exporting = None;
                    self.state.status_message = match result {
                        Ok(path) => {
                            let message = format!("Saved: {}", path.display());
                            self.exported = Some((path, message.clone()));
                            message
                        }
                        Err(err) if err.kind() == std::io::ErrorKind::Interrupted => err.to_string(),
                        Err(err) => format!("Export failed: {err}"),
                    };
                }
                AsyncEvent::PresentationTimes {path, times, is_b} => {
                    let player = if is_b { &mut self.player_b } else { &mut self.player_a };
                    if player.current_file == path {
                        player.presentation_times = times;
                    }
                }
                AsyncEvent::MetadataLoadedA(meta) => {
                    if let Some(f) = self.state.file_a.as_mut().filter(|file| file.file_path == meta.file_path) {
                        f.resolution = meta.resolution();
                        f.fps_text = meta.fps_text();
                        f.codec = meta.video_codec.clone();
                        f.duration_seconds = meta.duration_seconds;
                        f.metadata = Some(meta);
                    }
                }
                AsyncEvent::MetadataLoadedB(meta) => {
                    if let Some(f) = self.state.file_b.as_mut().filter(|file| file.file_path == meta.file_path) {
                        f.resolution = meta.resolution();
                        f.fps_text = meta.fps_text();
                        f.codec = meta.video_codec.clone();
                        f.duration_seconds = meta.duration_seconds;
                        f.metadata = Some(meta);
                    }
                }
                AsyncEvent::WaveformLoaded { path, peaks } => {
                    self.waveform_pending.remove(&path);
                    if self.waveform_path.as_deref() == Some(path.as_str()) {
                        self.state.waveform_data = peaks;
                        self.waveform_bars.invalidate();
                    }
                }
                AsyncEvent::PlaylistItemMetadataLoaded { path, metadata } => {
                    if let Some(item) = self.state.playlist.iter_mut().find(|i| i.file_path == path) {
                        item.duration_seconds = metadata.duration_seconds;
                        item.resolution = metadata.resolution();
                        item.fps_text = metadata.fps_text();
                        item.codec = metadata.video_codec.clone();
                        item.metadata = Some(metadata);
                    }
                }
                AsyncEvent::WatchedFolderSync { folder, added, removed } => {
                    if !self.state.folder_sync_enabled || self.state.watched_folder.as_ref() != Some(&folder) {
                        continue;
                    }
                    let mut changed = false;
                    let selection_path = self.state.selected_playlist_index
                        .and_then(|index| self.state.playlist.get(index))
                        .map(|item| item.file_path.clone());

                    // Remove deleted files from playlist
                    for r_path in &removed {
                        let r_str = r_path.to_string_lossy().to_string();
                        let before_len = self.state.playlist.len();
                        self.state.playlist.retain(|item| !same_media_path(&item.file_path, &r_str));
                        if self.state.playlist.len() != before_len {
                            changed = true;
                        }

                        // When currently playing file is removed from disk: keep mpv buffer, remove from playlist, and inform status
                        let playing_a = self.state.file_a.as_ref().map_or(false, |f| same_media_path(&f.file_path, &r_str));
                        let playing_b = self.state.file_b.as_ref().map_or(false, |f| same_media_path(&f.file_path, &r_str));
                        if playing_a || playing_b {
                            let fname = r_path.file_name().and_then(|n| n.to_str()).unwrap_or("file");
                            self.state.status_message = format!(
                                "File '{}' đã bị xóa khỏi đĩa (vẫn giữ buffer phát tiếp)",
                                fname
                            );
                        }
                    }

                    // Insert newly added files at the top (newest first)
                    for a_path in added.iter().rev() {
                        let a_str = a_path.to_string_lossy().to_string();
                        if !self.state.playlist.iter().any(|item| same_media_path(&item.file_path, &a_str)) {
                            self.state.playlist.insert(0, MediaItem::new(&a_str));
                            self.probe_playlist_item(&a_str);
                            changed = true;
                        }
                    }

                    if changed {
                        self.state.selected_playlist_index = selection_path.as_ref()
                            .and_then(|path| self.state.playlist.iter().position(|item| same_media_path(&item.file_path, path)));
                        self.state.scroll_to_selected = self.state.selected_playlist_index.is_some();
                        if !added.is_empty() {
                            self.state.status_message = format!(
                                "Thư mục cập nhật: +{} file mới{}",
                                added.len(),
                                if !removed.is_empty() { format!(", -{} đã xóa", removed.len()) } else { "".to_string() }
                            );
                        } else if !removed.is_empty() {
                            self.state.status_message = format!("Thư mục cập nhật: -{} file đã xóa khỏi đĩa", removed.len());
                        }
                    }
                }
            }
        }

        // Periodic check for watched folder changes (every 1 second)
        if self.state.folder_sync_enabled && self.last_folder_sync_check.elapsed() >= std::time::Duration::from_millis(1000) {
            self.last_folder_sync_check = std::time::Instant::now();
            if let Some(watched_dir) = self.state.watched_folder.clone() {
                let current_playlist_paths: Vec<std::path::PathBuf> = self
                    .state
                    .playlist
                    .iter()
                    .map(|p| std::path::PathBuf::from(&p.file_path))
                    .collect();
                let tx = self.async_tx.clone();
                let ctx = ctx.clone();

                self.tokio_rt.spawn(async move {
                    if !watched_dir.is_dir() {
                        return;
                    }

                    // 1. Scan level-1 video files in watched folder
                    let mut dir_files: Vec<(std::path::PathBuf, std::time::SystemTime)> = Vec::new();
                    if let Ok(read_dir) = std::fs::read_dir(&watched_dir) {
                        for entry in read_dir.flatten() {
                            let path = entry.path();
                            if path.is_file() && is_supported_video(&path) {
                                let mod_time = entry
                                    .metadata()
                                    .and_then(|m| m.modified())
                                    .unwrap_or(std::time::SystemTime::UNIX_EPOCH);
                                dir_files.push((path, mod_time));
                            }
                        }
                    }

                    // Sort newest first
                    dir_files.sort_by(|a, b| b.1.cmp(&a.1));

                    // 2. Identify new files
                    let mut added = Vec::new();
                    for (path, _) in &dir_files {
                        if !current_playlist_paths.iter().any(|p| p == path) {
                            added.push(path.clone());
                        }
                    }

                    // 3. Identify removed files that belong to watched_dir
                    let mut removed = Vec::new();
                    for p in &current_playlist_paths {
                        if p.parent() == Some(watched_dir.as_path()) && !p.exists() {
                            removed.push(p.clone());
                        }
                    }

                    if !added.is_empty() || !removed.is_empty() {
                        let _ = tx.send(AsyncEvent::WatchedFolderSync { folder: watched_dir, added, removed });
                        ctx.request_repaint();
                    }
                });
            }
        }

        self.handle_drag_and_drop(ctx);
        self.handle_keyboard_shortcuts(ctx);
        self.check_capture(ctx);

        // Initialize Win32 child window host if not already done
        if self.video_host.is_none() {
            if let Some(host) = VideoHost::try_init() {
                for (id, player, hwnd) in [
                    ("A", &mut self.player_a, host.hwnd_a),
                    ("B", &mut self.player_b, host.hwnd_b),
                ] {
                    if let Err(err) = player.attach_wid(hwnd as isize) {
                        self.state.status_message = format!("Video {id} initialization failed: {err}");
                        tracing::error!("{}", self.state.status_message);
                        if let Some(bench) = &mut self.gpu_bench {
                            bench.fail(&self.state.status_message);
                        }
                    }
                }
                for player in [&mut self.player_a, &mut self.player_b] {
                    let mut defaults = self.settings_svc.current().color_output.clone();
                    defaults.reset_input();
                    if let Err(error) = player.apply_color(defaults) { self.state.status_message = format!("Color defaults: {error}"); }
                }
                if let Some(bench) = &mut self.gpu_bench {
                    bench.configure(&self.player_a, &self.player_b, self.pending_initial_files.len() > 1);
                    if std::env::var("LUMIE_GPU_LAYOUT").as_deref() == Ok("split") {
                        self.state.compare_layout = crate::state::CompareLayout::SplitWipe;
                    }
                }
                self.video_host = Some(host);
            }
        }

        if !self.pending_initial_files.is_empty() {
            let pending = std::mem::take(&mut self.pending_initial_files);
            if let Some(f_a) = pending.get(0) {
                let p = std::path::Path::new(f_a);
                if p.is_dir() {
                    self.import_folder(p);
                } else {
                    self.load_video_a(f_a);
                }
            }
            if let Some(f_b) = pending.get(1) {
                let p = std::path::Path::new(f_b);
                if !p.is_dir() {
                    self.load_video_b(f_b);
                }
            }
        }

        // Top Panel: Toolbar + Compare Controls
        egui::TopBottomPanel::top("top_toolbar").show(ctx, |ui| {
            let parent = self.video_host.as_ref().map_or(std::ptr::null_mut(), |host| host.parent_hwnd);
            if let Some(command) = render_toolbar(
                ui,
                parent,
                &self.brand_icon,
                &self.state,
                &self.hotkey_mgr,
                self.player_a.zoom_factor,
                &self.coordinator,
            ) {
                self.execute_toolbar_command(ctx, command);
            }

            if self.state.is_compare_mode {
                ui.separator();
                let fps_b = self.fps_b();
                let compare_action = render_compare_controls(
                    ui,
                    self.state.compare_layout,
                    self.coordinator.audio_source,
                    self.coordinator.offset_frames(fps_b),
                    &mut self.state.split_wipe.split_position,
                    &mut self.state.split_wipe.orientation,
                    &mut self.state.linked_zoom,
                );

                if let Some(src) = compare_action.set_audio_source {
                    let _ = self.coordinator.set_audio_source(src, &mut self.player_a, &mut self.player_b);
                }
                if let Some(delta) = compare_action.offset_delta {
                    self.adjust_compare_offset(delta);
                }
            }
        });

        // Bottom Panel: Waveform + Timeline + Status Bar
        egui::TopBottomPanel::bottom("bottom_controls").show(ctx, |ui| {
            if self.state.is_waveform_visible {
                self.update_active_waveform(ctx);
            }
            if self.state.is_waveform_visible && let Some(path) = &self.waveform_path {
                let empty_message = if self.waveform_pending.contains(path) {
                    "Preparing waveform..."
                } else {
                    "No audio waveform available"
                };
                let wf_action = render_waveform(
                    ui,
                    &self.state.waveform_data,
                    &mut self.waveform_bars,
                    self.scrub.target.unwrap_or(self.player_a.time_pos),
                    self.player_a.duration,
                    self.coordinator.loop_start,
                    self.coordinator.loop_end,
                    46.0,
                    empty_message,
                );
                if let Some(bench) = &mut self.seek_bench { bench.rects[1] = wf_action.rect; }
                if let Some(seek_to) = wf_action.seek_to {
                    self.scrub_to(seek_to, wf_action.preview);
                }
                if let Some((new_start, new_end)) = wf_action.update_loop_range {
                    self.coordinator.loop_start = new_start;
                    self.coordinator.loop_end = new_end;
                    if let (Some(s), Some(e)) = (new_start, new_end) {
                        self.state.status_message = format!("Loop A-B: {:.3}s ➔ {:.3}s ({:.3}s)", s, e, e - s);
                    } else if let Some(s) = new_start {
                        self.state.status_message = format!("Loop In (A): {:.3}s", s);
                    } else if let Some(e) = new_end {
                        self.state.status_message = format!("Loop Out (B): {:.3}s", e);
                    }
                }
                ui.separator();
            }

            let timeline_action = render_timeline(
                ui,
                self.scrub.target.unwrap_or(self.player_a.time_pos),
                self.player_a.duration,
                self.player_a.fps,
                self.coordinator.loop_start,
                self.coordinator.loop_end,
                &self.state.time_display_format,
            );

            if let Some(bench) = &mut self.seek_bench { bench.rects[0] = timeline_action.rect; }
            if let Some(seek_to) = timeline_action.seek_to {
                self.scrub_to(seek_to, timeline_action.preview);
            }
            if let Some((new_start, new_end)) = timeline_action.update_loop_range {
                self.coordinator.loop_start = new_start;
                self.coordinator.loop_end = new_end;
                if let (Some(s), Some(e)) = (new_start, new_end) {
                    self.state.status_message = format!("Loop A-B: {:.3}s ➔ {:.3}s ({:.3}s)", s, e, e - s);
                } else if let Some(s) = new_start {
                    self.state.status_message = format!("Loop In (A): {:.3}s", s);
                } else if let Some(e) = new_end {
                    self.state.status_message = format!("Loop Out (B): {:.3}s", e);
                }
            }
            if let Some(command) = render_playback_controls(
                ui,
                self.player_a.time_pos,
                self.player_a.duration,
                self.player_a.fps,
                self.player_a.is_loaded && self.release.as_ref().map_or(!self.player_a.is_paused, |s| s.resume),
                &self.coordinator,
                &self.state.time_display_format,
                export_dialog::unavailable(&self.state, &self.coordinator, self.exporting.is_some()),
            ) {
                match command {
                    PlaybackCommand::Shortcut(action) => self.execute_action(ctx, action),
                    PlaybackCommand::Speed(speed) => {
                        let _ = self.coordinator.set_speed(speed, &mut self.player_a, &mut self.player_b);
                    }
                    PlaybackCommand::Volume(volume) => {
                        let _ = self.coordinator.set_volume(volume, &mut self.player_a, &mut self.player_b);
                    }
                }
            }
            ui.separator();
            self.export_status(ui);
            if self.exported.as_ref().is_some_and(|(_, message)| message != &self.state.status_message) {
                self.exported = None;
            }
            if render_status_bar(
                ui,
                self.state.file_a.as_ref().or(self.state.file_b.as_ref().filter(|_| self.state.is_compare_mode)),
                &self.state.status_message,
                &self.state.time_display_format,
                self.exported.as_ref().map(|(path, _)| path.as_path()),
            ) {
                let format = if self.state.time_display_format == "Frames" { "Timecode" } else { "Frames" };
                self.state.time_display_format = format.to_owned();
                self.settings_svc.current_mut().time_display_format = format.to_owned();
                if let Err(error) = self.settings_svc.save() {
                    self.state.status_message = format!("Could not save timeline format: {error}");
                }
            }
        });

        // Right Panel: Playlist
        self.playlist_rect = if self.state.is_playlist_visible {
            let panel = egui::SidePanel::right("playlist_panel")
                .min_width(260.0)
                .default_width(304.0)
                .show(ctx, |ui| {
                    let playlist_action = render_playlist_panel(
                        ui,
                        &self.state.playlist,
                        &mut self.state.selected_playlist_index,
                        self.state.watched_folder.as_deref(),
                        self.state.folder_sync_enabled,
                        self.state.scroll_to_selected,
                        PlaylistActive {
                            video_a: self.state.file_a.as_ref().map(|file| file.file_path.as_str()),
                            video_b: self.state.file_b.as_ref()
                                .filter(|_| self.state.is_compare_mode).map(|file| file.file_path.as_str()),
                        },
                    );
                    self.state.scroll_to_selected = false;

                    if playlist_action.toggle_sync {
                        self.state.folder_sync_enabled = !self.state.folder_sync_enabled;
                        let status = if self.state.folder_sync_enabled {
                            "Đã bật tự động đồng bộ thư mục".to_string()
                        } else {
                            "Đã tạm dừng tự động đồng bộ thư mục".to_string()
                        };
                        self.state.status_message = status;
                    }
                    if playlist_action.add_folder {
                        self.browse_folder();
                    }
                    if playlist_action.clear_watched_folder {
                        self.state.watched_folder = None;
                        self.state.status_message = "Đã dừng tự động đồng bộ thư mục".to_string();
                    }
                    if playlist_action.add_files {
                        self.browse_playlist_files();
                    }
                    if playlist_action.clear_playlist {
                        self.clear_playlist();
                    }
                    if let Some(idx) = playlist_action.remove_index {
                        if idx < self.state.playlist.len() {
                            self.state.playlist.remove(idx);
                            self.state.selected_playlist_index = self.state.selected_playlist_index.and_then(|selected| {
                                if selected == idx {
                                    None
                                } else {
                                    Some(selected - usize::from(selected > idx))
                                }
                            });
                        }
                    }
                    if let Some(idx) = playlist_action.play_index_as_a {
                        if let Some(item) = self.state.playlist.get(idx) {
                            let path = item.file_path.clone();
                            self.load_video_a(&path);
                        }
                    }
                    if let Some(idx) = playlist_action.play_index_as_b {
                        if let Some(item) = self.state.playlist.get(idx) {
                            let path = item.file_path.clone();
                            self.load_video_b(&path);
                        }
                    }
                });
            Some(panel.response.rect)
        } else {
            None
        };

        let showing_video_b = self.state.is_compare_mode && self.state.file_b.is_some();
        let has_visible_video = self.state.file_a.is_some() || showing_video_b;
        let can_split = showing_video_b
            && self.state.compare_layout == crate::state::app_state::CompareLayout::SplitWipe;
        let viewport_margin = if self.state.is_fullscreen { 0 } else { 4 };
        let viewport_frame = egui::Frame::central_panel(&ctx.style()).inner_margin(viewport_margin);
        let (viewport_rect, vp_action) = egui::CentralPanel::default()
            .frame(viewport_frame)
            .show(ctx, |ui| {
                render_video_viewport(
                    ui,
                    has_visible_video,
                    can_split,
                    &mut self.state.split_wipe.split_position,
                    self.state.split_wipe.orientation,
                    self.player_a.zoom_factor,
                )
            })
            .inner;

        if vp_action.copy_current_time {
            self.execute_action(ctx, actions::COPY_CURRENT_TIME);
        }
        if vp_action.color_settings { self.color_dialog.open = true; }
        if vp_action.open_video_a {
            self.browse_file_a();
        }
        if let Some(step) = vp_action.zoom_delta {
            let _ = self.player_a.adjust_zoom(step);
            if self.state.linked_zoom && self.player_b.is_loaded {
                let _ = self.player_b.adjust_zoom(step);
            }
            let zoom_pct = (self.player_a.zoom_factor * 100.0).round() as i32;
            self.state.status_message = format!("Zoom: {}%", zoom_pct);
        }
        if let Some((dx, dy)) = vp_action.pan_delta {
            let _ = self.player_a.set_pan(self.player_a.pan_x + dx, self.player_a.pan_y + dy);
            if self.state.linked_zoom && self.player_b.is_loaded {
                let _ = self.player_b.set_pan(self.player_b.pan_x + dx, self.player_b.pan_y + dy);
            }
        }
        if vp_action.reset_zoom {
            let _ = self.player_a.reset_zoom();
            if self.state.linked_zoom && self.player_b.is_loaded {
                let _ = self.player_b.reset_zoom();
            }
        }

        // Sync VideoHost child HWND layout
        if let Some(host) = &mut self.video_host {
            if !has_visible_video || viewport_rect.width() <= 1.0 || viewport_rect.height() <= 1.0 {
                host.hide_all();
            } else {
                let scale = ctx.pixels_per_point();
                let px_x = (viewport_rect.min.x * scale).floor() as i32;
                let px_y = (viewport_rect.min.y * scale).floor() as i32;
                let px_w = ((viewport_rect.max.x * scale).ceil() - px_x as f32).max(1.0) as i32;
                let px_h = ((viewport_rect.max.y * scale).ceil() - px_y as f32).max(1.0) as i32;

                if !showing_video_b {
                    host.clear_clip_a();
                    host.clear_clip_b();
                    host.set_geometry_a(px_x, px_y, px_w, px_h, self.state.file_a.is_some());
                    host.set_geometry_b(0, 0, 0, 0, false);
                    host.set_divider_geometry(0, 0, 0, 0, false);
                } else {
                    match self.state.compare_layout {
                        crate::state::app_state::CompareLayout::SideBySide => {
                            let div_x = px_x + divider_start(px_w, 0.5);
                            let left_w = (div_x - px_x).max(0);
                            let right_x = div_x + 3;
                            let right_w = ((px_x + px_w) - right_x).max(0);
                            host.clear_clip_a();
                            host.clear_clip_b();
                            host.set_geometry_a(px_x, px_y, left_w.max(1), px_h, left_w > 0);
                            host.set_geometry_b(right_x, px_y, right_w.max(1), px_h, right_w > 0);
                            host.set_divider_geometry(div_x, px_y, 3, px_h, true);
                        }
                        crate::state::app_state::CompareLayout::SplitWipe => {
                            match self.state.split_wipe.orientation {
                                crate::state::split_wipe::SplitOrientation::Vertical => {
                                    let div_x = px_x + divider_start(px_w, self.state.split_wipe.split_position);
                                    let div_rel_x = div_x - px_x;
                                    host.set_clip_region_a(0, 0, div_rel_x, px_h);
                                    host.set_clip_region_b(div_rel_x + 3, 0, px_w, px_h);
                                    host.set_geometry_a(px_x, px_y, px_w, px_h, true);
                                    host.set_geometry_b(px_x, px_y, px_w, px_h, true);
                                    host.set_divider_geometry(div_x, px_y, 3, px_h, true);
                                }
                                crate::state::split_wipe::SplitOrientation::Horizontal => {
                                    let div_y = px_y + divider_start(px_h, self.state.split_wipe.split_position);
                                    let div_rel_y = div_y - px_y;
                                    host.set_clip_region_a(0, 0, px_w, div_rel_y);
                                    host.set_clip_region_b(0, div_rel_y + 3, px_w, px_h);
                                    host.set_geometry_a(px_x, px_y, px_w, px_h, true);
                                    host.set_geometry_b(px_x, px_y, px_w, px_h, true);
                                    host.set_divider_geometry(px_x, div_y, px_w, 3, true);
                                }
                            }
                        }
                    }
                }
            }
        }

        // Dialogs
        let is_embedded = self.state.screenshot_path.is_some();
        if self.preview_export.is_some() {
            self.coordinator.loop_start = Some(2.0);
            self.coordinator.loop_end = Some(6.5);
            self.export_dialog.open = true;
        }
        if self.export_dialog.open {
            let scale = ctx.pixels_per_point();
            let size = ((viewport_rect.max * scale).ceil() - (viewport_rect.min * scale).floor()).max(egui::vec2(1., 1.));
            if let Some(job) = export_dialog::snapshot(&self.state, &self.coordinator, &self.player_a, &self.player_b, [size.x as i32, size.y as i32]) {
                let frames = self.coordinator.offset_frames(self.fps_b());
                if let Some(job) = self.export_dialog.show(ctx, is_embedded, job, frames) {
                    self.start_export(job);
                }
            } else {
                self.export_dialog.open = false;
            }
        }

        let color_defaults = self.color_dialog.show(ctx, is_embedded, &mut self.player_a, &mut self.player_b);
        if let Some(message) = self.color_dialog.notification.take() {
            self.state.status_message = message;
            ctx.request_repaint();
        }
        if let Some(output) = color_defaults {
            self.settings_svc.current_mut().color_output = output;
            match self.settings_svc.save() {
                Ok(()) => self.state.status_message.push_str(" | Output defaults saved"),
                Err(error) => self.state.status_message = format!("Color settings applied. Could not save defaults: {error}"),
            }
        }
        render_metadata_dialog(
            ctx,
            &mut self.state.show_metadata_dialog,
            self.state.file_a.as_ref().and_then(|f| f.metadata.as_ref()),
            self.state.file_b.as_ref().and_then(|f| f.metadata.as_ref()),
            is_embedded,
        );

        render_about_dialog(
            ctx,
            &mut self.state.show_about_dialog,
            is_embedded,
        );

        let hotkeys_changed = render_hotkey_dialog(
            ctx,
            &mut self.state.show_hotkey_dialog,
            &mut self.hotkey_mgr,
            &mut self.state.recording_hotkey_action,
            is_embedded,
        );
        if hotkeys_changed {
            self.settings_svc.current_mut().custom_hotkeys = self.hotkey_mgr.export_custom();
            self.state.status_message = match self.settings_svc.save() {
                Ok(()) => "Hotkeys updated and saved".into(),
                Err(error) => format!("Could not save hotkeys: {error}"),
            };
        }

        if let Some(jump_sec) = render_timecode_dialog(
            ctx,
            &mut self.state.show_jump_dialog,
            &mut self.state.jump_input_text,
            self.player_a.fps,
            is_embedded,
        ) {
            self.finish_release();
            let _ = self.coordinator.seek(jump_sec, true, &mut self.player_a, &mut self.player_b);
        }

        // Automated screenshot capture support
        if self.preview_export.is_some_and(|t| t.elapsed().as_secs() < 8)
            && export_dialog::unavailable(&self.state, &self.coordinator, false).is_some()
        {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        } else if self.state.screenshot_path.is_some() {
            self.state.screenshot_frame_counter += 1;
            ctx.request_repaint();
            if self.state.screenshot_frame_counter == 10 {
                ctx.send_viewport_cmd(egui::ViewportCommand::Screenshot(Default::default()));
            }
        }

        for event in ctx.input(|i| i.raw.events.clone()) {
            if let egui::Event::Screenshot { image, .. } = event {
                if let Some(target) = self.state.screenshot_path.take() {
                    let w = image.size[0] as u32;
                    let h = image.size[1] as u32;
                    let _ = image::save_buffer(
                        &target,
                        image.as_raw(),
                        w,
                        h,
                        image::ExtendedColorType::Rgba8,
                    );
                    ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                }
            }
        }

        if self.release.is_some() {
            ctx.request_repaint_after(std::time::Duration::from_millis(5));
        }
        if let Some(target) = self.scrub.target {
            if ctx.input(|i| i.pointer.any_down() && i.focused) {
                ctx.request_repaint_after(std::time::Duration::from_millis(16));
            } else {
                // A cancelled drag may lose the release coordinate.
                self.scrub_to(target, false);
            }
        }
        let active_players = [
            (self.state.file_a.is_some(), &self.player_a),
            (self.state.is_compare_mode && self.state.file_b.is_some(), &self.player_b),
        ];
        if active_players.iter().any(|(visible, player)| *visible && !player.is_paused && !player.is_ended) {
            // mpv presents video independently. The UI only needs to sample the playhead at ~60 Hz.
            ctx.request_repaint_after(std::time::Duration::from_millis(16));
        } else if active_players.iter().any(|(visible, player)| *visible && !player.is_loaded && !player.is_ended) {
            ctx.request_repaint_after(std::time::Duration::from_millis(50));
        }
        if self.state.folder_sync_enabled && self.state.watched_folder.is_some() {
            let remaining = std::time::Duration::from_secs(1).saturating_sub(self.last_folder_sync_check.elapsed());
            ctx.request_repaint_after(remaining);
        }
    }
}

#[cfg(test)]
mod scrub_tests {
    use super::Scrub;
    use std::time::{Duration, Instant};

    #[test]
    fn latest_target_survives_throttling_and_no_duplicate_preview() {
        let now = Instant::now();
        let mut s = Scrub::default();
        assert!(s.preview_due(1.0, false, now));
        s.dispatched = Some((1.0, now));
        assert!(!s.preview_due(2.0, false, now + Duration::from_millis(10)));
        assert_eq!(s.target, Some(2.0));
        assert!(s.preview_due(3.0, false, now + Duration::from_millis(50)));
        s.dispatched = Some((3.0, now + Duration::from_millis(50)));
        assert!(!s.preview_due(3.0, false, now + Duration::from_secs(1)));
    }

    #[test]
    fn dual_preview_waits_for_dwell_or_continuous_drag_limit() {
        let now = Instant::now();
        let mut s = Scrub::default();
        assert!(!s.preview_due(1.0, true, now));
        assert!(!s.preview_due(2.0, true, now + Duration::from_millis(40)));
        assert!(s.preview_due(2.0, true, now + Duration::from_millis(90)));
        s.dispatched = Some((2.0, now + Duration::from_millis(90)));
        assert!(!s.preview_due(3.0, true, now + Duration::from_millis(270)));
        assert!(s.preview_due(4.0, true, now + Duration::from_millis(290)));
    }
}
