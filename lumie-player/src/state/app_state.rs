use serde::{Deserialize, Serialize};
use crate::models::MediaItem;
use crate::state::split_wipe::SplitWipeState;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum CompareLayout {
    SideBySide,
    SplitWipe,
}

pub struct AppState {
    pub file_a: Option<MediaItem>,
    pub file_b: Option<MediaItem>,

    pub is_compare_mode: bool,
    pub compare_layout: CompareLayout,
    pub split_wipe: SplitWipeState,
    pub linked_zoom: bool, // new feature: linked zoom/pan between A and B

    pub is_waveform_visible: bool,
    pub is_playlist_visible: bool,
    pub is_fullscreen: bool,

    pub playlist: Vec<MediaItem>,
    pub selected_playlist_index: Option<usize>,
    pub watched_folder: Option<std::path::PathBuf>,
    pub folder_sync_enabled: bool,
    pub scroll_to_selected: bool,

    pub waveform_data: Vec<f32>,
    pub status_message: String,
    pub time_display_format: String, // "Timecode" or "Frames"

    // Dialog flags
    pub show_hotkey_dialog: bool,
    pub show_metadata_dialog: bool,
    pub show_about_dialog: bool,
    pub show_jump_dialog: bool,
    pub jump_input_text: String,
    pub recording_hotkey_action: Option<String>,

    // Screenshot capture automation
    pub screenshot_path: Option<String>,
    pub screenshot_frame_counter: u32,
}

impl Default for AppState {
    fn default() -> Self {
        Self {
            file_a: None,
            file_b: None,
            is_compare_mode: false,
            compare_layout: CompareLayout::SideBySide,
            split_wipe: SplitWipeState::default(),
            linked_zoom: true,
            is_waveform_visible: true,
            is_playlist_visible: true,
            is_fullscreen: false,
            playlist: Vec::new(),
            selected_playlist_index: None,
            watched_folder: None,
            folder_sync_enabled: true,
            scroll_to_selected: false,
            waveform_data: Vec::new(),
            status_message: "Ready".to_string(),
            time_display_format: "Frames".to_string(),
            show_hotkey_dialog: false,
            show_metadata_dialog: false,
            show_about_dialog: false,
            show_jump_dialog: false,
            jump_input_text: String::new(),
            recording_hotkey_action: None,
            screenshot_path: None,
            screenshot_frame_counter: 0,
        }
    }
}

impl AppState {
    pub fn clear_playlist(&mut self) {
        self.playlist.clear();
        self.selected_playlist_index = None;
        self.scroll_to_selected = false;
        self.watched_folder = None;
        self.file_a = None;
        self.file_b = None;
        self.is_compare_mode = false;
        self.waveform_data.clear();
        self.show_metadata_dialog = false;
        self.show_jump_dialog = false;
        self.jump_input_text.clear();
    }

    /// Clears any prior playlist items and replaces them with entries from a newly chosen watched folder.
    pub fn replace_playlist_with_folder(&mut self, folder: std::path::PathBuf, entries: &[std::path::PathBuf]) {
        self.playlist.clear();
        self.selected_playlist_index = None;
        self.watched_folder = Some(folder);
        self.folder_sync_enabled = true;

        for path in entries {
            let path_str = path.to_string_lossy().to_string();
            self.playlist.push(MediaItem::new(&path_str));
        }

        if !self.playlist.is_empty() {
            self.selected_playlist_index = Some(0);
            self.scroll_to_selected = true;
        }
    }
}
