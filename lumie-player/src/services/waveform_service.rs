use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};
use directories::BaseDirs;
use sha2::{Digest, Sha256};
use crate::services::ffmpeg_service::FfmpegService;
use crate::utils::error::Result;

pub struct WaveformService {
    ffmpeg_service: Arc<FfmpegService>,
    cache_dir: PathBuf,
    memory_cache: Mutex<HashMap<String, Vec<f32>>>,
}

impl WaveformService {
    pub fn new(ffmpeg_service: Arc<FfmpegService>) -> Self {
        let cache_dir = BaseDirs::new()
            .map(|d| d.data_local_dir().join("WindowsVideoPreview").join("WaveformCache"))
            .unwrap_or_else(|| PathBuf::from("./WaveformCache"));

        let _ = fs::create_dir_all(&cache_dir);

        Self {
            ffmpeg_service,
            cache_dir,
            memory_cache: Mutex::new(HashMap::new()),
        }
    }

    fn cache_file_path(&self, file_path: &str) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(file_path.to_lowercase().as_bytes());
        let hash = format!("{:x}", hasher.finalize());
        self.cache_dir.join(format!("{}.wf", hash))
    }

    fn cache_file_path_upper(&self, file_path: &str) -> PathBuf {
        let mut hasher = Sha256::new();
        hasher.update(file_path.to_lowercase().as_bytes());
        let hash = format!("{:X}", hasher.finalize());
        self.cache_dir.join(format!("{}.wf", hash))
    }

    pub async fn get_waveform(&self, file_path: impl AsRef<Path>) -> Result<Vec<f32>> {
        let path = file_path.as_ref();
        let path_str = path.to_string_lossy().to_string();

        // 1. Check memory cache
        if let Ok(guard) = self.memory_cache.lock() {
            if let Some(cached) = guard.get(&path_str) {
                if !cached.is_empty() {
                    return Ok(cached.clone());
                }
            }
        }

        // 2. Check disk cache (both lower and upper hex for C# backwards-compatibility)
        let cache_file_lower = self.cache_file_path(&path_str);
        let cache_file_upper = self.cache_file_path_upper(&path_str);
        let existing_cache = if cache_file_lower.exists() {
            Some(cache_file_lower)
        } else if cache_file_upper.exists() {
            Some(cache_file_upper)
        } else {
            None
        };

        if let Some(cf) = existing_cache {
            if let Ok(bytes) = fs::read(&cf) {
                if !bytes.is_empty() && bytes.len() % 4 == 0 {
                    let mut floats = Vec::with_capacity(bytes.len() / 4);
                    for chunk in bytes.chunks_exact(4) {
                        floats.push(f32::from_le_bytes([chunk[0], chunk[1], chunk[2], chunk[3]]));
                    }
                    if !floats.is_empty() {
                        if let Ok(mut guard) = self.memory_cache.lock() {
                            guard.insert(path_str.clone(), floats.clone());
                        }
                        return Ok(floats);
                    }
                } else if bytes.is_empty() {
                    // Stale 0-byte cache: remove it to allow re-extraction
                    let _ = fs::remove_file(&cf);
                }
            }
        }

        // 3. Extract via ffmpeg
        let peaks = self.ffmpeg_service.extract_audio_peaks(path, 100).await?;

        // 4. Save to disk cache
        if !peaks.is_empty() {
            let mut bytes = Vec::with_capacity(peaks.len() * 4);
            for p in &peaks {
                bytes.extend_from_slice(&p.to_le_bytes());
            }
            let save_target = self.cache_file_path(&path_str);
            let _ = fs::write(&save_target, bytes);

            if let Ok(mut guard) = self.memory_cache.lock() {
                guard.insert(path_str, peaks.clone());
            }
        }

        Ok(peaks)
    }
}
