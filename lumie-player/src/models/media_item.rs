use std::path::Path;
use serde::{Deserialize, Serialize};
use super::media_metadata::MediaMetadata;

pub(crate) fn same_media_path(left: &str, right: &str) -> bool {
    fn windows_path_chars(path: &str) -> impl Iterator<Item = char> + '_ {
        path.chars()
            .map(|ch| if ch == '/' { '\\' } else { ch })
            .flat_map(char::to_lowercase)
    }

    left.eq_ignore_ascii_case(right) || windows_path_chars(left).eq(windows_path_chars(right))
}

#[cfg(test)]
mod tests {
    use super::same_media_path;

    #[test]
    fn playlist_path_matches_windows_separator_and_case_variations() {
        assert!(same_media_path("D:/Phim/Đoạn A.mp4", r"d:\phim\đoạn a.mp4"));
        assert!(!same_media_path("D:/Phim/A.mp4", r"D:\Khác\A.mp4"));
    }
}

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
