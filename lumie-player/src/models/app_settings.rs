use super::compare_session::CompareSession;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(default)]
pub struct AppSettings {
    pub show_waveform: bool,
    pub show_playlist: bool,
    pub default_volume: f64,
    pub playback_speed: f64,
    #[serde(rename = "timeline_display_format")]
    pub time_display_format: String, // "Timecode" or "Frames"
    pub loop_mode: String, // "NoLoop" or "Loop"
    pub recent_files: Vec<String>,
    pub last_compare_session: Option<CompareSession>,
    pub custom_hotkeys: HashMap<String, String>,
}

impl Default for AppSettings {
    fn default() -> Self {
        Self {
            show_waveform: true,
            show_playlist: true,
            default_volume: 100.0,
            playback_speed: 1.0,
            time_display_format: "Frames".to_string(),
            loop_mode: "NoLoop".to_string(),
            recent_files: Vec::new(),
            last_compare_session: None,
            custom_hotkeys: HashMap::new(),
        }
    }
}
