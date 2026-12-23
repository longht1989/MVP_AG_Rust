use super::{MpvController, PlaybackCoordinator};
use egui::{Event, PointerButton, RawInput, Rect};
use std::{fs::File, io::Write, time::Instant};

// Inject input into the real widgets without moving the system cursor.
// Input positions use a 600-tick grid over 10 seconds. VFR content is checked by PTS.
pub(crate) struct SeekBench {
    log: File,
    pub rects: [Rect; 2],
    dual: bool,
    start: Instant,
    trial: usize,
    step: usize,
    released: Option<Instant>,
    first: Option<f64>,
    counts: [u64; 2],
    ready: bool,
    restarts: [u64; 2],
    skip_tick: bool,
    capture: Option<std::path::PathBuf>,
    reference: bool,
    probe: Option<PlaybackProbe>,
}

const FRAMES: [u32; 12] = [213, 381, 107, 475, 167, 347, 448, 132, 301, 192, 408, 79];

impl SeekBench {
    pub fn new(dual: bool) -> Option<Self> {
        let log = File::create_new(std::env::var_os("LUMIE_SEEK_LOG")?).ok()?;
        Some(Self {
            log,
            rects: [Rect::NOTHING; 2],
            dual,
            start: Instant::now(),
            trial: 0,
            step: 0,
            released: None,
            first: None,
            counts: [0; 2],
            ready: false,
            restarts: [0; 2],
            skip_tick: false,
            capture: std::env::var_os("LUMIE_SEEK_SHOTS").map(Into::into),
            probe: std::env::var_os("LUMIE_SEEK_PROBE").map(|mode| PlaybackProbe {
                playing: mode == "playing",
                ..Default::default()
            }),
            reference: std::env::var_os("LUMIE_SEEK_REFERENCE").is_some(),
        })
    }

    pub fn input(&mut self, input: &mut RawInput) {
        if !self.ready || self.released.is_some() || self.trial >= FRAMES.len() {
            return;
        }
        // Keep synthetic drags independent of OS focus changes during automation.
        input.focused = true;
        let rect = self.rects[if self.probe.is_some() {
            0
        } else {
            self.trial % 2
        }];
        if !rect.is_positive() {
            return;
        }
        let target = FRAMES[self.trial] as f32;
        let start = if target > 275.0 { 60.0 } else { 540.0 };
        let release = self.step == 25;
        let end = if self.trial % 3 == 2 && !release {
            target + 12.0
        } else {
            target
        };
        let frame = start + (end - start) * (self.step.min(20) as f32 / 20.0);
        let pos = egui::pos2(rect.left() + rect.width() * frame / 600.0, rect.center().y);
        input.events.push(Event::PointerMoved(pos));
        if self.step == 0 || release {
            input.events.push(Event::PointerButton {
                pos,
                button: PointerButton::Primary,
                pressed: !release,
                modifiers: Default::default(),
            });
            if release {
                self.released = Some(Instant::now());
                self.skip_tick = true;
            }
        }
        if self.step == 1 {
            self.start = Instant::now();
        }
        self.step += 1;
    }

    pub fn tick(
        &mut self,
        ctx: &egui::Context,
        c: &mut PlaybackCoordinator,
        a: &mut MpvController,
        b: &mut MpvController,
    ) {
        ctx.request_repaint();
        if self.trial == FRAMES.len() || self.start.elapsed().as_secs() > 10 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if !self.ready {
            if !a.is_loaded || (self.dual && !b.is_loaded) || self.start.elapsed().as_millis() < 800
            {
                return;
            }
            c.pause(a, b).unwrap();
            if self.dual {
                c.offset_seconds = 0.5;
            }
            if self.probe.as_ref().is_some_and(|p| p.playing) {
                c.seek(0.75, true, a, b).unwrap();
                c.play(a, b).unwrap();
            }
            self.ready = true;
            self.counts = [a.seek_count, b.seek_count];
            return;
        }
        if self.step == 2 {
            self.restarts = [a.restart_count, b.restart_count];
        }
        if self.step < 3 {
            return;
        }
        let pts = |p: &MpvController| {
            p.get_double_property("time-pos")
                .ok()
                .map(|v| (v * 60.).round() as i64)
        };
        let target = FRAMES[self.trial] as i64;
        let settled = |p: &MpvController| !p.get_bool_property("seeking").unwrap_or(true);
        if self.released.is_none() {
            if self.first.is_none()
                && a.seek_count > self.counts[0]
                && a.restart_count > self.restarts[0]
                && settled(a)
                && (!self.dual || (b.restart_count > self.restarts[1] && settled(b)))
            {
                self.first = Some(self.start.elapsed().as_secs_f64() * 1000.);
            }
            return;
        }
        // The release event reaches widgets after tick in the same UI update.
        if self.skip_tick {
            self.restarts = [a.restart_count, b.restart_count];
            self.skip_tick = false;
            return;
        }
        if let Some(probe) = &mut self.probe {
            let elapsed = self.released.unwrap().elapsed().as_secs_f64() * 1000.;
            let players = [&*a, &*b];
            let active = &players[..if self.dual { 2 } else { 1 }];
            if probe.first.is_none() {
                let ready = active
                    .iter()
                    .enumerate()
                    .all(|(i, p)| p.restart_count > self.restarts[i] && settled(p));
                if !ready && elapsed < 1800. {
                    return;
                }
                probe.ready = ready;
                probe.first = Some(elapsed);
                probe.positions = active
                    .iter()
                    .map(|p| p.get_double_property("time-pos").ok())
                    .collect();
                if let Some(dir) = &self.capture {
                    for (i, p) in active.iter().enumerate() {
                        let path = dir.join(format!("{}-{i}.png", self.trial));
                        if !path.exists() {
                            p.command_string(&format!(
                                "screenshot-to-file \"{}\" window",
                                path.display().to_string().replace('\\', "/")
                            ))
                            .unwrap();
                        }
                    }
                }
                probe.since = Some(Instant::now());
                return;
            }
            if probe.playing {
                if probe.since.unwrap().elapsed().as_millis()
                    < (probe.samples.len() + 1) as u128 * 100
                {
                    return;
                }
                probe.samples.push(
                    active
                        .iter()
                        .map(|p| p.get_double_property("time-pos").ok())
                        .collect(),
                );
                if probe.samples.len() < 5 {
                    return;
                }
            }
            let row = serde_json::json!({
                "index_frames":a.presentation_times.len(),"trial":self.trial,"target_tick":target,"dual":self.dual,"playing":probe.playing,
                "settled":probe.ready,"latency_ms":probe.first,"positions":probe.positions,
                "samples":probe.samples,"paused":active.iter().map(|p|p.get_bool_property("pause").ok()).collect::<Vec<_>>(),
                "hwdec":a.property_text("hwdec-current"),"seeks":[a.seek_count-self.counts[0],b.seek_count-self.counts[1]]
            });
            writeln!(self.log, "{row}").unwrap();
            *probe = PlaybackProbe {
                playing: probe.playing,
                ..Default::default()
            };
            self.counts = [a.seek_count, b.seek_count];
            self.trial += 1;
            self.step = 0;
            self.first = None;
            self.released = None;
            return;
        }
        if self.reference && self.step == 26 {
            c.seek(target as f64 / 60., true, a, b).unwrap();
            self.step += 1;
            return;
        }
        let since = self.released.unwrap().elapsed();
        if self.capture.is_some() && since.as_millis() < 350 {
            return;
        }
        let fa = pts(a);
        let fb = if self.dual { pts(b) } else { None };
        let correct = fa == Some(target)
            && settled(a)
            && (!self.dual || (fb == Some(target - 30) && settled(b)));
        if !correct && since.as_millis() < 1200 {
            return;
        }
        if let Some(dir) = &self.capture {
            for (name, player) in
                [("a", &*a), ("b", &*b)]
                    .into_iter()
                    .take(if self.dual { 2 } else { 1 })
            {
                let path = dir.join(format!("{}-{name}.png", self.trial));
                if !path.exists() {
                    player
                        .command_string(&format!(
                            "screenshot-to-file \"{}\" window",
                            path.display().to_string().replace('\\', "/")
                        ))
                        .unwrap();
                }
            }
        }
        let row = serde_json::json!({"trial":self.trial,"widget":if self.trial%2==0{"timeline"}else{"waveform"},"target":target,"a":fa,"b":fb,"dual":self.dual,"moved_on_release":self.trial%3==2,"correct":correct,"release_ms":correct.then(||since.as_secs_f64()*1000.),"preview_ms":self.first,"seeks_a":a.seek_count-self.counts[0],"seeks_b":b.seek_count-self.counts[1],"hwdec":a.property_text("hwdec-current")});
        writeln!(self.log, "{row}").unwrap();
        self.counts = [a.seek_count, b.seek_count];
        self.trial += 1;
        self.step = 0;
        self.first = None;
        self.released = None;
    }
}

#[derive(Default)]
struct PlaybackProbe {
    playing: bool,
    ready: bool,
    first: Option<f64>,
    since: Option<Instant>,
    positions: Vec<Option<f64>>,
    samples: Vec<Vec<Option<f64>>>,
}
