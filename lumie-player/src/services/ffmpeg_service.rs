use std::env;
use std::path::{Path, PathBuf};
use std::process::Stdio;
use tokio::io::AsyncReadExt;
use tokio::process::Command;
use crate::models::MediaMetadata;
use crate::utils::error::{LumieError, Result};

#[cfg(windows)]
use std::os::windows::process::CommandExt;

const CREATE_NO_WINDOW: u32 = 0x08000000;

pub struct FfmpegService {
    ffprobe_path: PathBuf,
    pub(super) ffmpeg_path: PathBuf,
}

impl FfmpegService {
    pub fn new() -> Self {
        let exe_dir = env::current_exe()
            .ok()
            .and_then(|p| p.parent().map(|d| d.to_path_buf()))
            .unwrap_or_else(|| PathBuf::from("."));

        let local_ffprobe = exe_dir.join("ffprobe.exe");
        let local_ffmpeg = exe_dir.join("ffmpeg.exe");

        let ffprobe_path = if local_ffprobe.exists() {
            local_ffprobe
        } else {
            PathBuf::from("ffprobe")
        };

        let ffmpeg_path = if local_ffmpeg.exists() {
            local_ffmpeg
        } else {
            PathBuf::from("ffmpeg")
        };

        Self {
            ffprobe_path,
            ffmpeg_path,
        }
    }

    pub async fn get_metadata(&self, file_path: impl AsRef<Path>) -> Result<MediaMetadata> {
        let path = file_path.as_ref();
        if !path.exists() {
            return Err(LumieError::FileNotFound(path.to_path_buf()));
        }

        let mut cmd = Command::new(&self.ffprobe_path);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);

        let output = cmd
            .args(["-v", "error", "-show_format", "-show_streams", "-of", "json"])
            .arg(path)
            .output()
            .await
            .map_err(|e| LumieError::Ffmpeg(format!("Failed to execute ffprobe: {}", e)))?;

        if !output.status.success() {
            let err = String::from_utf8_lossy(&output.stderr);
            return Err(LumieError::Ffmpeg(format!("ffprobe exited with error: {}", err)));
        }

        let json_str = String::from_utf8_lossy(&output.stdout);
        let val: serde_json::Value = serde_json::from_str(&json_str)?;

        let mut meta = MediaMetadata {
            file_path: path.to_string_lossy().to_string(),
            file_name: path.file_name().map(|n| n.to_string_lossy().to_string()).unwrap_or_default(),
            file_size_bytes: std::fs::metadata(path).map(|m| m.len()).unwrap_or(0),
            raw_json: json_str.to_string(),
            ..Default::default()
        };

        // Format
        if let Some(format) = val.get("format") {
            if let Some(dur_str) = format.get("duration").and_then(|d| d.as_str()) {
                if let Ok(dur) = dur_str.parse::<f64>() {
                    meta.duration_seconds = dur;
                }
            }
            if let Some(br_str) = format.get("bit_rate").and_then(|b| b.as_str()) {
                if let Ok(br) = br_str.parse::<i64>() {
                    meta.video_bitrate = br;
                }
            }
        }

        // Streams
        if let Some(streams) = val.get("streams").and_then(|s| s.as_array()) {
            for stream in streams {
                let codec_type = stream.get("codec_type").and_then(|ct| ct.as_str());

                if codec_type == Some("video") && meta.width == 0 {
                    if let Some(w) = stream.get("width").and_then(|v| v.as_u64()) {
                        meta.width = w as u32;
                    }
                    if let Some(h) = stream.get("height").and_then(|v| v.as_u64()) {
                        meta.height = h as u32;
                    }
                    if let Some(codec) = stream.get("codec_name").and_then(|c| c.as_str()) {
                        meta.video_codec = codec.to_string();
                    }
                    if let Some(pix) = stream.get("pix_fmt").and_then(|p| p.as_str()) {
                        meta.pixel_format = pix.to_string();
                    }
                    if let Some(dar) = stream.get("display_aspect_ratio").and_then(|d| d.as_str()) {
                        meta.aspect_ratio = dar.to_string();
                    }

                    // FPS
                    if let Some(rfr) = stream.get("r_frame_rate").and_then(|r| r.as_str()) {
                        meta.fps = parse_frame_rate(rfr);
                    }
                    if meta.fps <= 0.0 {
                        if let Some(afr) = stream.get("avg_frame_rate").and_then(|a| a.as_str()) {
                            meta.fps = parse_frame_rate(afr);
                        }
                    }

                    // Total frames
                    if let Some(nb_frames) = stream.get("nb_frames").and_then(|n| n.as_str()) {
                        if let Ok(f) = nb_frames.parse::<i64>() {
                            meta.total_frames = f;
                        }
                    }
                    if meta.total_frames <= 0 && meta.duration_seconds > 0.0 && meta.fps > 0.0 {
                        meta.total_frames = (meta.duration_seconds * meta.fps).round() as i64;
                    }
                } else if codec_type == Some("audio") && !meta.has_audio {
                    meta.has_audio = true;
                    if let Some(codec) = stream.get("codec_name").and_then(|c| c.as_str()) {
                        meta.audio_codec = codec.to_string();
                    }
                    if let Some(sr) = stream.get("sample_rate").and_then(|s| s.as_str()) {
                        if let Ok(rate) = sr.parse::<u32>() {
                            meta.sample_rate = rate;
                        }
                    }
                    if let Some(ch) = stream.get("channels").and_then(|c| c.as_u64()) {
                        meta.channels = ch as u32;
                    }
                }
            }
        }

        Ok(meta)
    }

    pub async fn extract_audio_peaks(&self, file_path: impl AsRef<Path>, target_rate: u32) -> Result<Vec<f32>> {
        let path = file_path.as_ref();
        if !path.exists() {
            return Err(LumieError::FileNotFound(path.to_path_buf()));
        }

        // Method 1: Robust audio filter (handles multi-channel, various codecs, converts directly to mono 100Hz s16le)
        let filter_arg = format!("aresample={},aformat=sample_fmts=s16:channel_layouts=mono", target_rate);
        let mut peaks = self.run_ffmpeg_extract(path, &[
            "-vn",
            "-filter:a",
            &filter_arg,
            "-f",
            "s16le",
            "pipe:1",
        ]).await;

        // Method 2: If filter failed, fallback to direct resample
        if peaks.is_empty() {
            peaks = self.run_ffmpeg_extract(path, &[
                "-map",
                "0:a:0?",
                "-vn",
                "-ac",
                "1",
                "-ar",
                &target_rate.to_string(),
                "-f",
                "s16le",
                "pipe:1",
            ]).await;
        }

        // Method 3: Fallback without explicit stream index (matches any audio stream)
        if peaks.is_empty() {
            peaks = self.run_ffmpeg_extract(path, &[
                "-map",
                "0:a?",
                "-vn",
                "-ac",
                "1",
                "-ar",
                &target_rate.to_string(),
                "-f",
                "s16le",
                "pipe:1",
            ]).await;
        }

        if peaks.is_empty() {
            return Ok(Vec::new());
        }

        // Normalize dynamic range: boost with square-root curve (matching C#)
        let max_peak = peaks.iter().copied().fold(0.0f32, f32::max);
        if max_peak > 0.00001 {
            let scale = 1.0 / max_peak;
            for p in &mut peaks {
                let scaled = (*p * scale).clamp(0.0, 1.0);
                *p = scaled.sqrt();
            }
        }

        Ok(peaks)
    }

    async fn run_ffmpeg_extract(&self, path: &Path, args: &[&str]) -> Vec<f32> {
        let mut cmd = Command::new(&self.ffmpeg_path);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.args(["-y", "-v", "error", "-nostats", "-i"])
            .arg(path)
            .args(args)
            .stdout(Stdio::piped())
            .stderr(Stdio::null()); // Stdio::null prevents stderr buffer deadlock on large files or warning-heavy videos!

        let mut child = match cmd.spawn() {
            Ok(c) => c,
            Err(_) => return Vec::new(),
        };

        let mut stdout = match child.stdout.take() {
            Some(s) => s,
            None => return Vec::new(),
        };

        let mut peaks = Vec::with_capacity(4096);
        let mut buffer = [0u8; 4096];

        loop {
            match stdout.read(&mut buffer).await {
                Ok(0) => break,
                Ok(bytes_read) => {
                    let mut i = 0;
                    while i + 1 < bytes_read {
                        let sample = i16::from_le_bytes([buffer[i], buffer[i + 1]]);
                        let normalized = (sample.abs() as f32) / 32768.0;
                        peaks.push(normalized);
                        i += 2;
                    }
                }
                Err(_) => break,
            }
        }

        let _ = child.wait().await;
        peaks
    }
}

fn parse_frame_rate(rfr: &str) -> f64 {
    if rfr.contains('/') {
        let parts: Vec<&str> = rfr.split('/').collect();
        if parts.len() == 2 {
            if let (Ok(num), Ok(den)) = (parts[0].parse::<f64>(), parts[1].parse::<f64>()) {
                if den > 0.0 {
                    return num / den;
                }
            }
        }
    }
    rfr.parse::<f64>().unwrap_or(0.0)
}


impl FfmpegService {
    /// Bound extra IO to small local, single-track MP4 videos likely to be VFR.
    /// Other files use mpv's decoded PTS and frame-back-step on overshoot.
    pub(crate) async fn presentation_times(&self, meta: &MediaMetadata) -> Option<Vec<f64>> {
        let path = Path::new(&meta.file_path);
        if meta.file_size_bytes > 128 * 1024 * 1024 || meta.file_path.starts_with(r"\\")
            || !path.extension()?.eq_ignore_ascii_case("mp4")
            || !matches!(meta.video_codec.as_str(), "h264" | "hevc")
        {
            return None;
        }
        let json: serde_json::Value = serde_json::from_str(&meta.raw_json).ok()?;
        let mut videos = json["streams"].as_array()?.iter().filter(|s| s["codec_type"] == "video");
        let video = videos.next()?;
        let count = video["nb_frames"].as_str()?.parse::<usize>().ok()?;
        if videos.next().is_some() || !(2..=100_000).contains(&count)
            || video["start_time"].as_str()?.parse::<f64>().ok()? != 0.0
            || json["format"]["start_time"].as_str()?.parse::<f64>().ok()? != 0.0
            || video["avg_frame_rate"] == video["r_frame_rate"]
        {
            return None;
        }
        let mut cmd = Command::new(&self.ffprobe_path);
        #[cfg(windows)]
        cmd.creation_flags(CREATE_NO_WINDOW);
        cmd.args(["-v","error","-select_streams","v:0","-read_intervals","%+#100001",
            "-show_entries","packet=pts_time,flags","-of","csv=p=0"])
            .arg(path).stdin(Stdio::null()).stderr(Stdio::null()).kill_on_drop(true);
        let output = tokio::time::timeout(std::time::Duration::from_secs(5), cmd.output()).await.ok()?.ok()?;
        if !output.status.success() { return None; }
        packet_times(std::str::from_utf8(&output.stdout).ok()?, count)
    }
}

fn packet_times(csv: &str, count: usize) -> Option<Vec<f64>> {
    let mut times = Vec::with_capacity(count);
    for line in csv.lines() {
        let (pts, flags) = line.split_once(',')?;
        let pts = pts.parse::<f64>().ok()?;
        if !pts.is_finite() || flags.contains('D') || flags.contains('C') {
            return None;
        }
        times.push(pts);
    }
    // Packet order is decode order, which can differ from presentation order.
    times.sort_unstable_by(f64::total_cmp);
    (times.len() == count && times.first() == Some(&0.0)
        && times.windows(2).all(|w| w[0] < w[1])).then_some(times)
}

#[test]
fn packet_index_reorders_b_frames_and_rejects_incomplete_streams() {
    assert_eq!(packet_times("0,K__\n0.08,___\n0.04,___",3),Some(vec![0.,0.04,0.08]));
    for csv in ["0,K__", "0,K__\n0,___","0,K__\n0.1,_D_","0,K__\nN/A,___"] {
        assert!(packet_times(csv,2).is_none());
    }
}
