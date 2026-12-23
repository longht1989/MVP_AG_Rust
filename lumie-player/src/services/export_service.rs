use super::{AudioSource, FfmpegService};
use crate::state::split_wipe::divider_start;
use std::{
    fs,
    io::{self, Error},
    path::{Path, PathBuf},
    process::Stdio,
};
use tokio::{
    io::{AsyncBufReadExt, AsyncReadExt, BufReader},
    process::Command,
    sync::oneshot,
};

#[derive(Clone, Debug)]
pub struct Source {
    pub path: PathBuf,
    pub duration: f64,
    pub has_audio: bool,
    pub aspect: f64,
    pub zoom: f64,
    pub pan: [f64; 2],
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Layout {
    Single,
    SideBySide,
    Vertical(f32),
    Horizontal(f32),
}

#[derive(Clone, Debug)]
pub struct ExportRequest {
    pub a: Source,
    pub b: Option<Source>,
    pub layout: Layout,
    pub offset: f64,
    pub range: (f64, f64),
    pub size: [i32; 2],
    pub divider: bool,
    pub audio: AudioSource,
    pub copy: bool,
    pub crf: u8,
    pub output: PathBuf,
}

impl Source {
    // Pan is a fraction of the zoomed image. Crop the visible source region
    // before scaling to avoid allocating a 5x viewport for high zoom levels.
    fn fit(&self, w: i32, h: i32) -> String {
        let image_h = (h as f64).min(w as f64 / self.aspect) * self.zoom;
        let image_w = image_h * self.aspect;
        let axis = |size: f64, limit: i32, pan: f64| {
            let size = size.round().max(1.);
            let start = ((limit as f64 - size) / 2. + size * pan).round() as i32;
            let visible = (start + size.round() as i32).min(limit) - start.max(0);
            (
                start.max(0),
                visible,
                (-start).max(0) as f64 / size,
                (visible as f64 / size).min(1.),
            )
        };
        let (x, vw, sx, sw) = axis(image_w, w, self.pan[0]);
        let (y, vh, sy, sh) = axis(image_h, h, self.pan[1]);
        if vw < 1 || vh < 1 {
            return format!("scale={w}:{h},setsar=1,format=yuv444p,drawbox=color=black:t=fill");
        }
        format!(
            "crop=w='max(1,round(iw*{sw:.10}))':h='max(1,round(ih*{sh:.10}))':x=iw*{sx:.10}:y=ih*{sy:.10}:exact=1,scale={vw}:{vh},setsar=1,format=yuv444p,pad={w}:{h}:{x}:{y}"
        )
    }
}

impl ExportRequest {
    pub fn can_copy(&self) -> bool {
        self.layout == Layout::Single
            && self.a.zoom == 1.
            && self.a.pan == [0., 0.]
            && self
                .a
                .path
                .extension()
                .and_then(|v| v.to_str())
                .is_some_and(|ext| {
                    crate::utils::platform::VIDEO_EXTENSIONS
                        .contains(&format!(".{}", ext.to_ascii_lowercase()).as_str())
                })
    }
    pub fn extension(&self) -> &str {
        if self.copy {
            self.a
                .path
                .extension()
                .and_then(|e| e.to_str())
                .unwrap_or("mkv")
        } else {
            "mp4"
        }
    }
    fn validate(&self) -> io::Result<()> {
        let (start, end) = self.range;
        if !(start >= 0.
            && start < end
            && end <= self.a.duration + 0.001
            && end.is_finite()
            && self.offset.is_finite())
        {
            return Err(Error::other("Invalid loop range"));
        }
        if (self.layout == Layout::Single) != self.b.is_none() || self.copy && !self.can_copy() {
            return Err(Error::other("Incompatible layout or export mode"));
        }
        if !self.copy
            && self
                .size
                .iter()
                .any(|v| !(16..=8192).contains(v) || v % 2 != 0)
        {
            return Err(Error::other("Use even dimensions between 16 and 8192"));
        }
        for input in std::iter::once(&self.a).chain(&self.b) {
            if !input.path.is_file()
                || input.duration <= 0.
                || !(input.aspect > 0. && input.aspect.is_finite())
            {
                return Err(Error::other("Source unavailable"));
            }
        }
        if self.output.try_exists()? {
            return Err(Error::other(
                "Choose a new filename. Existing files are protected.",
            ));
        }
        if !self
            .output
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case(self.extension()))
        {
            return Err(Error::other("Unexpected output extension"));
        }
        Ok(())
    }

    fn command(&self, ffmpeg: &Path) -> Command {
        let mut cmd = Command::new(ffmpeg);
        cmd.creation_flags(0x08000000).kill_on_drop(true).args([
            "-nostdin",
            "-n",
            "-v",
            "error",
            "-xerror",
            "-progress",
            "pipe:1",
            "-nostats",
        ]);
        let (start, end) = self.range;
        let duration = end - start;
        if self.copy {
            cmd.arg("-ss")
                .arg(format!("{start:.6}"))
                .arg("-i")
                .arg(&self.a.path)
                .args(["-map", "0:v:0"]);
            if self.audio == AudioSource::VideoA {
                cmd.args(["-map", "0:a:0?"]);
            }
            cmd.args(["-c", "copy", "-t"]).arg(format!("{duration:.6}"));
            return cmd;
        }

        // Seek to whole seconds with preroll. Trim in microseconds, avoiding
        // rounding A/B to the nearest frame in the original stream timebase.
        let seek = (start - 1.).floor().max(0.);
        cmd.arg("-ss")
            .arg(seek.to_string())
            .arg("-i")
            .arg(&self.a.path);
        let [w, h] = self.size;
        let horizontal = matches!(self.layout, Layout::Horizontal(_));
        let side = self.layout == Layout::SideBySide;
        let pos = match self.layout {
            Layout::Horizontal(p) | Layout::Vertical(p) => p,
            _ => 0.5,
        };
        let extent = if horizontal { h } else { w };
        let edge = if self.divider {
            divider_start(extent, pos)
        } else {
            (extent as f32 * pos) as i32
        }
        .clamp(1, extent - 1);
        let aw = if side { edge } else { w };
        let mut graph = format!(
            "[0:v:0]settb=AVTB,trim=start={:.6}:end={:.6},setpts=PTS-({:.6})/TB,{}",
            start - seek,
            end - seek,
            start - seek,
            self.a.fit(aw, h)
        );
        let mut audio_start = start - seek;
        let mut audio_index = 0;
        let mut silent = false;
        let mut audio = self.audio == AudioSource::VideoA && self.a.has_audio;
        if let Some(b) = &self.b {
            let target = start - self.offset;
            let seek_b = (target.min(b.duration) - 2.).floor().max(0.);
            let rel = target.clamp(-duration, b.duration) - seek_b;
            cmd.arg("-ss")
                .arg(seek_b.to_string())
                .arg("-i")
                .arg(&b.path);
            let right = (edge + if self.divider { 3 } else { 0 }).min(extent - 1);
            if side {
                graph.push_str(&format!(",pad={w}:{h}:0:0"));
            }
            // A drives framesync. Hold B's first frame before its start and
            // repeat its last frame after EOF without extending the output.
            let tail = (rel + seek_b + duration - b.duration).max(0.) + 0.2;
            graph.push_str(&format!("[a];[1:v:0]tpad=stop_mode=clone:stop_duration={tail:.6},settb=AVTB,trim=end={:.6},setpts='if(eq(N,0),min(0,PTS-({rel:.6})/TB),PTS-({rel:.6})/TB)',{}",
                (rel+duration+0.1).max(1.),b.fit(if side{w-right}else{w},h)));
            let (x, y) = if horizontal { (0, right) } else { (right, 0) };
            if !side {
                graph.push_str(&format!(",crop={}:{}:{x}:{y}", w - x, h - y));
            }

            graph.push_str(&format!(
                "[b];[a][b]overlay={x}:{y}:format=yuv444:shortest=1"
            ));
            if self.divider {
                let rect = if horizontal {
                    format!("0:{edge}:iw:3")
                } else {
                    format!("{edge}:0:3:ih")
                };
                graph.push_str(&format!(",drawbox={rect}:color=0xa6e22e:t=fill"));
            }
            if self.audio == AudioSource::VideoB {
                audio = b.has_audio;
                audio_index = 1;
                audio_start = rel;
                silent = target >= b.duration || target + duration <= 0.;
            }
        }
        graph.push_str(&format!(",trim=end={duration:.6},format=yuv420p[v]"));
        if audio && silent {
            graph.push_str(&format!(
                ";anullsrc=r=48000:cl=stereo:d={duration:.6}[audio]"
            ));
        } else if audio {
            graph.push_str(&format!(";[{audio_index}:a:0]asetpts=PTS-({audio_start:.6})/TB,aresample=async=1:first_pts=0,apad=whole_dur={duration:.6},atrim=duration={duration:.6}[audio]"));
        }
        cmd.arg("-filter_complex")
            .arg(graph)
            .args([
                "-map",
                "[v]",
                "-fps_mode",
                "passthrough",
                "-enc_time_base",
                "filter",
                "-c:v",
                "libx264",
                "-preset",
                "medium",
                "-crf",
            ])
            .arg(self.crf.to_string());
        // Preserve presentation order so MP4 can retain the final VFR frame
        // even when overlay drops its duration. End that frame exactly at B.
        cmd.args(["-bf", "0", "-bsf:v"]).arg(format!(
            "setts=duration='if(gt(NEXT_PTS,PTS),NEXT_PTS-PTS,max(1,round({duration:.6}/TB)-PTS))'"
        ));
        if audio {
            cmd.args(["-map", "[audio]", "-c:a", "aac"]);
        }
        cmd.args(["-movflags", "+faststart"]);
        cmd
    }
}

struct Temporary(PathBuf);
impl Drop for Temporary {
    fn drop(&mut self) {
        let _ = fs::remove_file(&self.0);
        if let Some(dir) = self.0.parent() {
            let _ = fs::remove_dir(dir);
        }
    }
}

impl FfmpegService {
    pub async fn export(
        &self,
        job: &ExportRequest,
        mut cancel: oneshot::Receiver<()>,
        progress: impl Fn(f32),
    ) -> io::Result<()> {
        job.validate()?;
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap_or_default()
            .as_nanos();
        // Keep unfinished clips out of the watched playlist directory.
        let dir = job
            .output
            .with_file_name(format!(".lumie-{}-{stamp}", std::process::id()));
        fs::create_dir(&dir)?;
        let temp = Temporary(dir.join(format!("clip.{}", job.extension())));
        let mut child = job
            .command(&self.ffmpeg_path)
            .arg(&temp.0)
            .stdout(Stdio::piped())
            .stderr(Stdio::piped())
            .spawn()?;
        let mut lines = BufReader::new(child.stdout.take().unwrap()).lines();
        let mut stderr = child.stderr.take().unwrap();
        let mut errors = Vec::new();
        let mut frames = 0u64;
        let read_progress = async {
            while let Some(line) = lines.next_line().await? {
                if let Some(value) = line.strip_prefix("frame=") {
                    frames = value.trim().parse().unwrap_or(frames);
                }
                if let Some(value) = line.strip_prefix("out_time_us=")
                    && let Ok(us) = value.parse::<f64>()
                {
                    progress((us / 1e6 / (job.range.1 - job.range.0)).clamp(0., 0.999) as f32);
                }
            }
            Ok::<_, Error>(())
        };
        let status = tokio::select! {
            biased;
            _=&mut cancel=>{
                let _=child.start_kill();
                child.wait().await?;
                return Err(Error::new(io::ErrorKind::Interrupted,"Export cancelled"));
            }
            result=async{tokio::try_join!(child.wait(),read_progress,stderr.read_to_end(&mut errors))}=>result?.0
        };
        if !status.success() || frames == 0 {
            let message = String::from_utf8_lossy(&errors);
            return Err(Error::other(if message.trim().is_empty() {
                "No video frames exported".into()
            } else {
                message.trim().to_owned()
            }));
        }
        // Reserve a new destination exclusively before replacing the empty placeholder.
        fs::File::create_new(&job.output)?;
        if let Err(e) = fs::rename(&temp.0, &job.output) {
            let _ = fs::remove_file(&job.output);
            return Err(e);
        }
        Ok(())
    }
}
