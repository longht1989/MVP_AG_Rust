use crate::services::mpv_controller::MpvController;
use crate::utils::error::Result;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewMode {
    Single,
    Compare,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AudioSource {
    VideoA,
    VideoB,
    Mute,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoopMode {
    Once,
    Loop,
}

#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AutoSyncSeeks {
    /// Seek commands sent while B was playing to correct drift.
    pub drift_corrections: u64,
    /// Seek commands sent to align B before resuming it.
    pub resumes: u64,
}

pub struct PlaybackCoordinator {
    pub mode: ViewMode,
    pub audio_source: AudioSource,
    pub loop_mode: LoopMode,
    pub offset_seconds: f64,
    pub master_volume: f64,
    pub is_muted: bool,
    pub playback_speed: f64,
    pub loop_start: Option<f64>,
    pub loop_end: Option<f64>,
    last_sync_time: std::time::Instant,
    auto_sync_seeks: AutoSyncSeeks,
}

impl PlaybackCoordinator {
    pub fn new() -> Self {
        Self {
            mode: ViewMode::Single,
            audio_source: AudioSource::VideoA,
            loop_mode: LoopMode::Once,
            offset_seconds: 0.0,
            master_volume: 100.0,
            is_muted: false,
            playback_speed: 1.0,
            loop_start: None,
            loop_end: None,
            last_sync_time: std::time::Instant::now(),
            auto_sync_seeks: AutoSyncSeeks::default(),
        }
    }

    pub fn auto_sync_seeks(&self) -> AutoSyncSeeks {
        self.auto_sync_seeks
    }

    pub fn set_view_mode(&mut self, mode: ViewMode, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        self.mode = mode;
        if mode == ViewMode::Single {
            player_b.pause()?;
        }
        self.apply_audio_routing(player_a, player_b)?;
        self.align_video_b(player_a, player_b)
    }

    pub fn align_video_b(&self, player_a: &MpvController, player_b: &mut MpvController) -> Result<()> {
        if self.mode != ViewMode::Compare || !player_a.is_loaded || !player_b.is_loaded {
            return Ok(());
        }

        let target_b = player_a.time_pos - self.offset_seconds;
        let in_range = (0.0..player_b.duration).contains(&target_b);
        player_b.pause()?;
        player_b.seek(target_b.clamp(0.0, player_b.duration.max(0.0)), true)?;
        if in_range && !player_a.is_paused && !player_a.is_ended {
            player_b.play()?;
        }
        Ok(())
    }

    pub fn play(&self, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        if let Some(lower) = self.replay_start(player_a) {
            player_a.seek(lower, true)?;
            if self.mode == ViewMode::Compare && player_b.is_loaded {
                let target_b = (lower - self.offset_seconds).max(0.0);
                player_b.time_pos = target_b;
                player_b.is_ended = false;
                player_b.seek(target_b, true)?;
            }
        }

        self.apply_audio_routing(player_a, player_b)?;
        player_a.play()?;

        if self.mode == ViewMode::Compare && player_b.is_loaded {
            let target_b = player_a.time_pos - self.offset_seconds;
            if target_b >= 0.0 && target_b <= player_b.duration {
                player_b.seek(target_b, false)?;
                player_b.play()?;
            } else {
                player_b.pause()?;
            }
        }
        Ok(())
    }

    pub fn pause(&self, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        player_a.pause()?;
        if self.mode == ViewMode::Compare && player_b.is_loaded {
            player_b.pause()?;
        }
        Ok(())
    }

    pub fn toggle_play_pause(&self, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        if player_a.is_paused || self.replay_start(player_a).is_some() {
            self.play(player_a, player_b)
        } else {
            self.pause(player_a, player_b)
        }
    }

    pub fn seek(&self, seconds: f64, exact: bool, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        player_a.seek(seconds, exact)?;
        if self.mode == ViewMode::Compare && player_b.is_loaded {
            let target_b = seconds - self.offset_seconds;
            let valid = (0.0..player_b.duration).contains(&target_b);
            if !valid && !player_b.is_paused {
                player_b.pause()?;
            }
            player_b.seek(target_b.clamp(0.0, player_b.duration.max(0.0)), exact)?;
            if valid && player_b.is_paused && !player_a.is_paused {
                player_b.play()?;
            }
        }
        Ok(())
    }

    pub fn seek_relative(&self, delta: f64, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        let new_pos = (player_a.time_pos + delta).max(0.0);
        self.seek(new_pos, true, player_a, player_b)
    }

    pub fn frame_step_forward(&self, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        self.pause(player_a, player_b)?;
        player_a.frame_step()?;
        if self.mode == ViewMode::Compare && player_b.is_loaded {
            let target_b = (player_a.time_pos - self.offset_seconds).max(0.0);
            player_b.seek(target_b, true)?;
        }
        Ok(())
    }

    pub fn frame_step_backward(&self, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        self.pause(player_a, player_b)?;
        player_a.frame_back_step()?;
        if self.mode == ViewMode::Compare && player_b.is_loaded {
            let target_b = (player_a.time_pos - self.offset_seconds).max(0.0);
            player_b.seek(target_b, true)?;
        }
        Ok(())
    }

    pub fn set_speed(&mut self, speed: f64, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        self.playback_speed = speed;
        player_a.set_speed(speed)?;
        if player_b.is_loaded {
            player_b.set_speed(speed)?;
        }
        Ok(())
    }

    pub fn set_volume(&mut self, volume: f64, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        self.master_volume = volume;
        self.apply_audio_routing(player_a, player_b)
    }

    pub fn set_mute(&mut self, mute: bool, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        self.is_muted = mute;
        self.apply_audio_routing(player_a, player_b)
    }

    pub fn set_audio_source(&mut self, source: AudioSource, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        self.audio_source = source;
        self.apply_audio_routing(player_a, player_b)
    }

    pub fn apply_audio_routing(&self, player_a: &mut MpvController, player_b: &mut MpvController) -> Result<()> {
        if self.is_muted || self.audio_source == AudioSource::Mute {
            player_a.set_mute(true)?;
            player_b.set_mute(true)?;
            return Ok(());
        }

        if self.mode == ViewMode::Single {
            player_a.set_mute(false)?;
            player_a.set_volume(self.master_volume)?;
            player_b.set_mute(true)?;
            return Ok(());
        }

        // Compare mode
        match self.audio_source {
            AudioSource::VideoA => {
                player_a.set_mute(false)?;
                player_a.set_volume(self.master_volume)?;
                player_b.set_mute(true)?;
            }
            AudioSource::VideoB => {
                player_a.set_mute(true)?;
                player_b.set_mute(false)?;
                player_b.set_volume(self.master_volume)?;
            }
            AudioSource::Mute => {
                player_a.set_mute(true)?;
                player_b.set_mute(true)?;
            }
        }
        Ok(())
    }

    pub fn offset_frames(&self, fps_b: f64) -> Option<i64> {
        (fps_b.is_finite() && fps_b > 0.0)
            .then(|| (self.offset_seconds * fps_b).round() as i64)
    }

    pub fn set_offset_frames(&mut self, frames: i64, fps_b: f64, player_a: &MpvController, player_b: &mut MpvController) -> Result<()> {
        if !fps_b.is_finite() || fps_b <= 0.0 {
            return Err(crate::utils::error::LumieError::InvalidOperation("Video B FPS unavailable".into()));
        }
        // Convert the absolute frame count once. Rounding each step to ms drifts at 59.94/60 fps.
        self.update_offset(frames as f64 / fps_b, player_a, player_b)
    }

    pub fn update_offset(&mut self, new_offset: f64, player_a: &MpvController, player_b: &mut MpvController) -> Result<()> {
        self.offset_seconds = new_offset;
        self.align_video_b(player_a, player_b)
    }

    /// Periodic drift sync tick (called from update loop, throttled to 250ms)
    pub fn sync_tick(&mut self, player_a: &mut MpvController, player_b: &mut MpvController) {
        if self.mode != ViewMode::Compare || !player_a.is_loaded || !player_b.is_loaded {
            return;
        }

        if self.last_sync_time.elapsed() < std::time::Duration::from_millis(250) {
            return;
        }
        self.last_sync_time = std::time::Instant::now();

        if player_a.is_paused {
            if !player_b.is_paused {
                let _ = player_b.pause();
            }
            return;
        }

        let target_b = player_a.time_pos - self.offset_seconds;
        if !(0.0..player_b.duration).contains(&target_b) {
            if !player_b.is_paused {
                let _ = player_b.pause();
            }
            return;
        }

        // A seek can take several ticks on long GOPs. Do not restart B mid-decode.
        if player_a.get_bool_property("seeking").unwrap_or(false)
            || player_b.get_bool_property("seeking").unwrap_or(false)
        {
            return;
        }
        if player_b.is_paused && !player_a.is_paused {
            self.auto_sync_seeks.resumes += 1;
            let _ = player_b.seek(target_b, false);
            let _ = player_b.play();
            return;
        }

        // If drift exceeds 60ms (0.06s), resync Player B
        let drift = (player_b.time_pos - target_b).abs();
        if drift > 0.06 {
            self.auto_sync_seeks.drift_corrections += 1;
            let _ = player_b.seek(target_b, false);
        }
    }

    pub fn loop_bounds(&self) -> Option<(f64, f64)> {
        self.loop_start.zip(self.loop_end).filter(|(start, end)| start < end)
    }

    fn replay_start(&self, player: &MpvController) -> Option<f64> {
        if let Some((start, end)) = self.loop_bounds() {
            (player.is_ended || player.time_pos >= end - 0.05).then_some(start)
        } else {
            player.is_ended.then_some(0.0)
        }
    }

    /// Let mpv hold the last decoded frame at EOF. Only seek for an explicit A-B boundary or replay.
    pub fn check_loop_boundary(&self, player_a: &mut MpvController) -> Result<()> {
        if !player_a.is_loaded {
            return Ok(());
        }

        if player_a.is_ended {
            if self.loop_mode == LoopMode::Loop {
                let start = self.loop_bounds().map_or(0.0, |(start, _)| start);
                player_a.seek(start, true)?;
                player_a.play()?;
            }
        } else if let Some((start, end)) = self.loop_bounds() {
            if !player_a.is_paused && player_a.time_pos >= end - 0.05 {
                match self.loop_mode {
                    LoopMode::Loop => player_a.seek(start, true)?,
                    LoopMode::Once => {
                        player_a.pause()?;
                        player_a.seek(end, true)?;
                    }
                }
            }
        }
        Ok(())
    }


    pub fn clear_loop(&mut self) {
        self.loop_start = None;
        self.loop_end = None;
    }

    pub fn set_loop_range(&mut self, start: Option<f64>, end: Option<f64>) {
        if let (Some(s), Some(e)) = (start, end) {
            if s > e {
                self.loop_start = Some(e);
                self.loop_end = Some(s);
                return;
            }
        }
        self.loop_start = start;
        self.loop_end = end;
    }

    pub fn shift_loop_range(&mut self, delta_seconds: f64, max_duration: f64) {
        if let (Some(start), Some(end)) = (self.loop_start, self.loop_end) {
            let len = (end - start).max(0.05);
            let dur = max_duration.max(len);
            let max_start = (dur - len).max(0.0);
            let new_start = (start + delta_seconds).clamp(0.0, max_start);
            let new_end = (new_start + len).min(dur);
            self.loop_start = Some(new_start);
            self.loop_end = Some(new_end);
        }
    }

    pub fn resize_loop_start(&mut self, new_start: f64) {
        let max_val = match self.loop_end {
            Some(end) => (end - 0.05).max(0.0),
            None => f64::MAX,
        };
        self.loop_start = Some(new_start.clamp(0.0, max_val));
    }

    pub fn resize_loop_end(&mut self, new_end: f64, max_duration: f64) {
        let min_val = match self.loop_start {
            Some(start) => start + 0.05,
            None => 0.0,
        };
        let dur = max_duration.max(min_val);
        self.loop_end = Some(new_end.clamp(min_val, dur));
    }
}
