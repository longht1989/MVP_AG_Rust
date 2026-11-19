use std::path::Path;
use serde::{Deserialize, Serialize};
use super::media_metadata::MediaMetadata;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaItem {
    pub file_path: String,
    pub file_name: String,
    pub directory: String,
    pub duration_seconds: f64,
    pub resolution: String,
    pub fps_text: String,
    pub codec: String,
    pub file_size_bytes: u64,
    pub metadata: Option<MediaMetadata>,
}

impl MediaItem {
    pub fn new(path: impl AsRef<Path>) -> Self {
        let p = path.as_ref();
        let file_path = p.to_string_lossy().to_string();
        let file_name = p.file_name()
            .map(|n| n.to_string_lossy().to_string())
            .unwrap_or_else(|| file_path.clone());
        let directory = p.parent()
            .map(|d| d.to_string_lossy().to_string())
            .unwrap_or_default();
        let file_size_bytes = std::fs::metadata(p).map(|m| m.len()).unwrap_or(0);

        Self {
            file_path,
            file_name,
            directory,
            duration_seconds: 0.0,
            resolution: "---".to_string(),
            fps_text: "---".to_string(),
            codec: "---".to_string(),
            file_size_bytes,
            metadata: None,
        }
    }

    pub fn duration_text(&self) -> String {
        if self.duration_seconds <= 0.0 {
            return String::new();
        }
        let total_secs = self.duration_seconds.round() as u64;
        let secs = total_secs % 60;
        let mins = (total_secs / 60) % 60;
        let hours = total_secs / 3600;
        if hours > 0 {
            format!("{:02}:{:02}:{:02}", hours, mins, secs)
        } else {
            format!("{:02}:{:02}", mins, secs)
        }
    }
}
