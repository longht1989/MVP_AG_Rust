use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MediaMetadata {
    pub file_path: String,
    pub file_name: String,
    pub duration_seconds: f64,

    // Video Info
    pub width: u32,
    pub height: u32,
    pub video_codec: String,
    pub fps: f64,
    pub total_frames: i64,
    pub aspect_ratio: String,
    pub pixel_format: String,
    pub video_bitrate: i64,

    // Audio Info
    pub has_audio: bool,
    pub audio_codec: String,
    pub sample_rate: u32,
    pub channels: u32,

    pub file_size_bytes: u64,
    pub raw_json: String,
}

impl Default for MediaMetadata {
    fn default() -> Self {
        Self {
            file_path: String::new(),
            file_name: String::new(),
            duration_seconds: 0.0,
            width: 0,
            height: 0,
            video_codec: "Unknown".to_string(),
            fps: 0.0,
            total_frames: 0,
            aspect_ratio: "16:9".to_string(),
            pixel_format: "Unknown".to_string(),
            video_bitrate: 0,
            has_audio: false,
            audio_codec: "N/A".to_string(),
            sample_rate: 0,
            channels: 0,
            file_size_bytes: 0,
            raw_json: String::new(),
        }
    }
}

impl MediaMetadata {
    pub fn resolution(&self) -> String {
        if self.width > 0 && self.height > 0 {
            format!("{}x{}", self.width, self.height)
        } else {
            "---".to_string()
        }
    }

    pub fn fps_text(&self) -> String {
        if self.fps > 0.0 {
            format!("{:.2} fps", self.fps)
        } else {
            "---".to_string()
        }
    }

    pub fn audio_info(&self) -> String {
        if self.has_audio {
            let ch_desc = match self.channels {
                1 => "Mono",
                2 => "Stereo",
                n => return format!("{} | {} Hz | {}ch", self.audio_codec.to_uppercase(), self.sample_rate, n),
            };
            format!("{} | {} Hz | {}", self.audio_codec.to_uppercase(), self.sample_rate, ch_desc)
        } else {
            "No Audio".to_string()
        }
    }

    pub fn file_size_text(&self) -> String {
        let bytes = self.file_size_bytes as f64;
        if bytes < 1024.0 {
            format!("{} B", self.file_size_bytes)
        } else if bytes < 1024.0 * 1024.0 {
            format!("{:.1} KB", bytes / 1024.0)
        } else if bytes < 1024.0 * 1024.0 * 1024.0 {
            format!("{:.1} MB", bytes / (1024.0 * 1024.0))
        } else {
            format!("{:.2} GB", bytes / (1024.0 * 1024.0 * 1024.0))
        }
    }
}
