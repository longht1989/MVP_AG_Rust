use super::MpvController;
use serde_json::json;
use std::{
    fs::File,
    io::Write,
    time::{Duration, Instant},
};

pub(crate) struct Benchmark {
    file: File,
    mode: String,
    renderer: String,
    capture: Option<std::path::PathBuf>,
    dual: bool,
    start: Instant,
    next: u64,
    failed: bool,
}

fn options(mode: &str) -> Option<(&str, Option<&'static str>)> {
    match mode {
        "auto-safe" | "no" | "d3d11va-copy" => Some((mode, None)),
        "d3d11va" => Some(("d3d11va", Some("no"))),
        "zero" => Some(("d3d11va", Some("yes"))),
        _ => None,
    }
}

impl Benchmark {
    pub fn from_env() -> Option<Self> {
        let path = std::env::var_os("LUMIE_GPU_LOG")?;
        let capture = (std::env::var_os("LUMIE_GPU_CAPTURE").is_some())
            .then(|| std::path::PathBuf::from(&path).with_extension("png"));
        let file = File::create_new(path)
            .map_err(|e| tracing::error!("GPU log: {e}"))
            .ok()?;
        Some(Self {
            file,
            mode: std::env::var("LUMIE_GPU_MODE").unwrap_or_else(|_| "auto-safe".into()),
            renderer: std::env::var("LUMIE_GPU_VO").unwrap_or_else(|_| "gpu".into()),
            capture,
            dual: false,
            start: Instant::now(),
            next: 0,
            failed: false,
        })
    }

    pub fn fail(&mut self, msg: &str) {
        self.failed = true;
        let _ = writeln!(self.file, "{}", json!({"error":msg}));
    }

    pub fn configure(&mut self, a: &MpvController, b: &MpvController, dual: bool) {
        self.dual = dual;
        if !matches!(self.renderer.as_str(), "gpu" | "gpu-next") || (dual && self.capture.is_some())
        {
            return self.fail("Invalid renderer or dual capture");
        }
        let Some((decoder, zero)) = options(&self.mode) else {
            return self.fail("Unknown GPU mode");
        };
        for p in [a, b].into_iter().take(if dual { 2 } else { 1 }) {
            let rc =
                unsafe { libmpv_sys::mpv_request_log_messages(p.raw_handle(), c"debug".as_ptr()) };
            if rc < 0 {
                return self.fail("Unable to enable mpv diagnostics");
            }
            if let Err(e) = p.set_str_property("hwdec", decoder).and_then(|_| {
                p.set_str_property("vo", &self.renderer)?;
                if let Some(z) = zero {
                    p.set_str_property("d3d11va-zero-copy", z)?;
                }
                p.set_str_property("audio", "no")
            }) {
                return self.fail(&e.to_string());
            }
        }
    }

    pub fn tick(&mut self, ctx: &egui::Context, a: &MpvController, b: &MpvController) {
        if self.failed || self.start.elapsed().as_secs() >= 20 {
            if !self.failed {
                self.fail("Playback timeout");
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        ctx.request_repaint_after(Duration::from_millis(100));
        if !a.is_loaded || a.time_pos < 0.2 || (self.dual && (!b.is_loaded || b.time_pos < 0.2)) {
            return;
        }
        if self.next == 0 {
            self.start = Instant::now();
            for p in [a, b].into_iter().take(if self.dual { 2 } else { 1 }) {
                // Avoid verbose logging in the measured interval.
                unsafe {
                    libmpv_sys::mpv_request_log_messages(p.raw_handle(), c"no".as_ptr());
                }
            }
        }
        let elapsed = self.start.elapsed().as_secs_f64();
        if self.next == 9 {
            if let Some(path) = &self.capture {
                if a.get_bool_property("seeking").unwrap_or(true)
                    || (a.time_pos - 4.0).abs() > 0.05
                    || !a.is_paused
                {
                    return;
                }
                let Some(path) = path.to_str().filter(|s| !s.contains('"') && !path.exists())
                else {
                    return self.fail("Invalid capture path");
                };
                let cmd = format!("screenshot-to-file \"{}\" window", path.replace('\\', "/"));
                if let Err(e) = a.command_string(&cmd) {
                    return self.fail(&e.to_string());
                }
                self.next += 1;
            }
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
            return;
        }
        if elapsed < self.next as f64 {
            return;
        }
        for (id, p) in [("A", a), ("B", b)]
            .into_iter()
            .take(if self.dual { 2 } else { 1 })
        {
            let mut row = json!({"id":id,"mode":self.mode,"sample":self.next,"seconds":elapsed,"adapter":p.adapter_log,"renderer":self.renderer});
            for name in [
                "mpv-version",
                "ffmpeg-version",
                "current-vo",
                "gpu-api",
                "gpu-context",
                "d3d11-flip",
                "video-params/primaries",
                "video-params/gamma",
                "video-params/colorlevels",
                "hwdec",
                "hwdec-current",
                "d3d11va-zero-copy",
                "video-codec",
                "video-params/pixelformat",
                "video-params/hw-pixelformat",
                "time-pos",
                "decoder-frame-drop-count",
                "frame-drop-count",
                "display-fps",
                "estimated-display-fps",
                "vsync-jitter",
                "mistimed-frame-count",
                "vo-delayed-frame-count",
                "osd-width",
                "osd-height",
                "width",
                "height",
                "container-fps",
                "pause",
            ] {
                row[name] = json!(p.property_text(name));
            }
            if row["current-vo"] != self.renderer || row["gpu-api"] != "d3d11" {
                return self.fail(&format!("Unexpected renderer: {row}"));
            }
            if writeln!(self.file, "{row}").is_err() {
                self.failed = true;
            }
        }
        self.next += 1;
        if self.next == 9 && self.capture.is_some() {
            if let Err(e) = a
                .set_str_property("pause", "yes")
                .and_then(|_| a.command_string("seek 4 absolute+exact"))
            {
                self.fail(&e.to_string());
            }
        } else if self.next > 8 {
            ctx.send_viewport_cmd(egui::ViewportCommand::Close);
        }
    }
}

#[test]
fn benchmark_modes_are_explicit() {
    assert_eq!(options("auto-safe"), Some(("auto-safe", None)));
    assert_eq!(options("zero"), Some(("d3d11va", Some("yes"))));
    assert_eq!(options("d3d11va"), Some(("d3d11va", Some("no"))));
    assert_eq!(options("unknown"), None);
}
