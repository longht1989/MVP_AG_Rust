use super::{MpvController, PlaybackCoordinator, ViewMode};
use crate::utils::error::Result;
use std::time::{Duration, Instant};

// Pointer positions use f32. Allow for sub-pixel roundoff at exact boundaries.
fn covered_pts(times: &[f64], target: f64) -> f64 {
    let end = times.partition_point(|&pts| pts <= target + 0.000_01);
    times[..end].last().copied().unwrap_or(target)
}

struct Destination {
    seconds: f64,
    restart: u64,
    corrected: bool,
}

impl Destination {
    fn new(player: &MpvController, seconds: f64) -> Self {
        Self {
            seconds: covered_pts(&player.presentation_times, seconds),
            restart: player.restart_count,
            corrected: false,
        }
    }

    fn ready(&mut self, player: &mut MpvController) -> Result<bool> {
        if player.restart_count == self.restart || player.get_bool_property("seeking")? {
            return Ok(false);
        }
        let pts = player.get_double_property("time-pos")?;
        // Exact seeks can land on the first PTS *after* the pointer.
        // Ask mpv for the previous decoded frame instead of subtracting 1/fps.
        if !self.corrected && pts > self.seconds + 0.000_01 && self.seconds > 0.0 {
            self.restart = player.restart_count;
            self.corrected = true;
            player.frame_back_step()?;
            return Ok(false);
        }
        Ok(true)
    }
}

/// Keep both players still until their final decoded frames are ready.
pub(crate) struct ReleaseSeek {
    a: Destination,
    b: Option<Destination>,
    started: Instant,
    pub resume: bool,
    resume_b: bool,
}

impl ReleaseSeek {
    pub fn begin(
        c: &PlaybackCoordinator,
        a: &mut MpvController,
        b: &mut MpvController,
        seconds: f64,
        resume: bool,
    ) -> Result<Self> {
        let dual = c.mode == ViewMode::Compare && b.is_loaded;
        let target_b = seconds - c.offset_seconds;
        let seek = Self {
            a: Destination::new(a, seconds),
            b: dual.then(|| Destination::new(b, target_b.clamp(0.0, b.duration.max(0.0)))),
            resume,
            resume_b: dual && (0.0..b.duration).contains(&target_b),
            started: Instant::now(),
        };
        let mut send = || -> Result<()> {
            c.pause(a, b)?;
            a.seek(seek.a.seconds, true)?;
            if let Some(dest) = &seek.b {
                b.seek(dest.seconds, true)?;
            }
            Ok(())
        };
        if let Err(err) = send() {
            let _ = seek.finish(a, b);
            return Err(err);
        }
        Ok(seek)
    }

    pub fn ready(&mut self, a: &mut MpvController, b: &mut MpvController) -> Result<bool> {
        if self.started.elapsed() > Duration::from_secs(5) {
            return Err(crate::utils::error::LumieError::InvalidOperation(
                "Seek timeout".into(),
            ));
        }
        let ready_a = self.a.ready(a)?;
        let ready_b = if let Some(dest) = &mut self.b {
            dest.ready(b)?
        } else {
            true
        };
        Ok(ready_a && ready_b)
    }

    pub fn finish(self, a: &mut MpvController, b: &mut MpvController) -> Result<()> {
        if self.resume {
            // PlaybackCoordinator::play would seek B a second time.
            if a.is_paused {
                a.play()?;
            }
            if self.resume_b && b.is_paused {
                b.play()?;
            }
        }
        Ok(())
    }
}

#[test]
fn uses_interval_containing_pointer_even_with_irregular_pts() {
    let pts = [0.0, 0.017, 0.05, 0.1];
    assert_eq!(covered_pts(&pts, 0.048), 0.017);
    assert_eq!(covered_pts(&pts, 0.05), 0.05);
    assert_eq!(covered_pts(&pts, 0.13), 0.1);
    assert_eq!(covered_pts(&[], 0.048), 0.048);
}
