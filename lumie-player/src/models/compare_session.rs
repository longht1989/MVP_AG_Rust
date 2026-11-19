use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct CompareSession {
    pub video_a_path: String,
    pub video_b_path: String,
    pub offset_seconds: f64,
    pub last_position_seconds: f64,
    pub audio_source: String, // "VideoA", "VideoB", "Mute"
    pub loop_start: Option<f64>,
    pub loop_end: Option<f64>,
    pub saved_at: String,
}

impl Default for CompareSession {
    fn default() -> Self {
        Self {
            video_a_path: String::new(),
            video_b_path: String::new(),
            offset_seconds: 0.0,
            last_position_seconds: 0.0,
            audio_source: "VideoA".to_string(),
            loop_start: None,
            loop_end: None,
            saved_at: String::new(),
        }
    }
}
