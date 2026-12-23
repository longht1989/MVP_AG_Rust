use lumie_player::services::{AudioSource, FfmpegService, export_service::*};
use std::{fs, path::PathBuf};
use tokio::sync::oneshot;

fn source(name: &str) -> Source {
    Source {
        path: PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../test_samples")
            .join(name),
        duration: 10.,
        aspect: 16. / 9.,
        has_audio: !name.contains("noaudio"),
        zoom: 1.,
        pan: [0., 0.],
    }
}
fn request() -> ExportRequest {
    ExportRequest {
        a: source("sample_A_30fps.mp4"),
        b: None,
        layout: Layout::Single,
        offset: 0.,
        range: (2.1, 2.5),
        size: [320, 180],
        divider: true,
        audio: AudioSource::VideoA,
        copy: false,
        crf: 18,
        output: std::env::temp_dir().join(format!("Lumie đoạn thử-{}.mp4", std::process::id())),
    }
}
#[tokio::test]
async fn export_layouts_and_ranges() {
    let svc = FfmpegService::new();
    let mut req = request();
    for (index, layout) in [
        Layout::Single,
        Layout::SideBySide,
        Layout::Vertical(0.35),
        Layout::Horizontal(0.6),
        Layout::Single,
        Layout::Single,
        Layout::Single,
    ]
    .into_iter()
    .enumerate()
    {
        req.layout = layout;
        req.b = (layout != Layout::Single).then(|| source("sample_B_60fps.mp4"));
        req.audio = if req.b.is_some() {
            AudioSource::VideoB
        } else {
            AudioSource::VideoA
        };
        match index {
            1 => req.offset = 0.25,
            2 => req.offset = 2.3,
            3 => req.offset = -8.,
            4 => {
                req.range = (9.966667, 10.);
                req.audio = AudioSource::Mute;
            }
            5 => {
                req.range = (0., 0.5);
                req.a = source("sample_C_noaudio.mkv");
            }
            6 => {
                req.a = source("sample_A_30fps.mp4");
                req.copy = true;
            }
            _ => {}
        }
        let (_tx, rx) = oneshot::channel();
        svc.export(&req, rx, |p| assert!((0.0..=1.0).contains(&p)))
            .await
            .unwrap();
        let meta = svc.get_metadata(&req.output).await.unwrap();
        fs::remove_file(&req.output).unwrap();
        assert_eq!(meta.has_audio, !matches!(index, 4 | 5), "{index}");
        if !req.copy {
            assert_eq!((meta.width, meta.height), (320, 180));
            assert_eq!(
                meta.total_frames,
                if index == 4 { 1 } else { 12 },
                "case {index}"
            );
        }
    }
}
#[tokio::test]
async fn prevent_overwrite_and_cancel() {
    let mut req = request();
    let svc = FfmpegService::new();
    req.output = req.a.path.clone();
    let (_tx, rx) = oneshot::channel();
    assert!(svc.export(&req, rx, |_| {}).await.is_err());
    req.output = std::env::temp_dir().join(format!("lumie-cancel-{}.mp4", std::process::id()));
    let (tx, rx) = oneshot::channel();
    tx.send(()).unwrap();
    assert_eq!(
        svc.export(&req, rx, |_| {}).await.unwrap_err().kind(),
        std::io::ErrorKind::Interrupted
    );
    assert!(!req.output.exists());
}

// Run the bundled encoder without opening a console window.
fn ffmpeg() -> std::process::Command {
    use std::os::windows::process::CommandExt;
    let mut cmd = std::process::Command::new(
        PathBuf::from(env!("CARGO_MANIFEST_DIR"))
            .join("../dist/windows")
            .join("ffmpeg.exe"),
    );
    cmd.creation_flags(0x08000000)
        .args(["-v", "error", "-nostdin", "-n"]);
    cmd
}

#[tokio::test]
async fn compare_pixels_and_variable_frame_timing() {
    let dir = std::env::temp_dir().join(format!("Lumie-vfr-{}", std::process::id()));
    fs::create_dir(&dir).unwrap();
    let mut job = request();
    job.a.path = dir.join("a.mp4");
    job.a.duration = 1.;
    job.a.has_audio = false;
    job.size = [160, 90];
    job.range = (0.1, 0.8);
    job.output = dir.join("out.mp4");
    let mut b = job.a.clone();
    b.path = dir.join("b.mp4");
    b.zoom = 1.5;
    b.pan = [0.1, -0.1];
    // Unique A frames at 0, .1, .3, .6 and .8. The cut excludes both boundary neighbours.
    assert!(ffmpeg().args(["-f","lavfi","-i","color=red:size=160x90:r=10:d=1","-vf",
        "drawbox=color=green:t=fill:enable='eq(n,6)',drawbox=color=white:t=fill:enable='eq(n,0)+eq(n,8)',select='eq(n,0)+eq(n,1)+eq(n,3)+eq(n,6)+eq(n,8)'","-fps_mode","vfr","-c:v","libx264"])
        .arg(&job.a.path).status().unwrap().success());
    assert!(
        ffmpeg()
            .args([
                "-f",
                "lavfi",
                "-i",
                "color=blue:size=160x90:r=30:d=1",
                "-c:v",
                "libx264"
            ])
            .arg(&b.path)
            .status()
            .unwrap()
            .success()
    );
    job.b = Some(b);
    job.divider = false;
    let service = FfmpegService::new();
    for layout in [
        Layout::Vertical(0.35),
        Layout::Horizontal(0.6),
        Layout::SideBySide,
    ] {
        job.layout = layout;
        let (_tx, rx) = oneshot::channel();
        service.export(&job, rx, |_| {}).await.unwrap();
        let video = service.get_metadata(&job.output).await.unwrap();
        let raw = ffmpeg()
            .arg("-i")
            .arg(&job.output)
            .args([
                "-fps_mode",
                "passthrough",
                "-pix_fmt",
                "rgb24",
                "-f",
                "rawvideo",
                "pipe:1",
            ])
            .output()
            .unwrap();

        assert!(raw.status.success());
        let stride = 160 * 90 * 3;
        assert_eq!(raw.stdout.len(), 3 * stride, "{layout:?}");
        assert_eq!(video.total_frames, 3);
        assert!((video.duration_seconds - 0.7).abs() < 0.001);
        let pixel = |frame: usize, x: usize, y: usize| {
            let i = frame * stride + 3 * (160 * y + x);
            &raw.stdout[i..i + 3]
        };
        assert!(pixel(0, 30, 32)[0] > 200, "{layout:?}");
        assert!(pixel(2, 30, 32)[1] > 100, "{layout:?}");
        assert!(pixel(0, 120, 61)[2] > 200, "{layout:?}");
        if layout == Layout::Vertical(0.35) {
            assert!(pixel(1, 64, 32)[2] > 200);
        }
        if layout == Layout::SideBySide {
            assert!(pixel(1, 32, 5)[0] < 10);
        }
        let mut probe = std::process::Command::new(
            PathBuf::from(env!("CARGO_MANIFEST_DIR"))
                .join("../dist/windows")
                .join("ffprobe.exe"),
        );
        use std::os::windows::process::CommandExt;
        let pts = probe
            .creation_flags(0x08000000)
            .args([
                "-v",
                "error",
                "-show_entries",
                "packet=pts_time",
                "-of",
                "csv=p=0",
            ])
            .arg(&job.output)
            .output()
            .unwrap();
        fs::remove_file(&job.output).unwrap();
        let mut times = String::from_utf8(pts.stdout)
            .unwrap()
            .lines()
            .map(|v| v.parse::<f64>().unwrap())
            .collect::<Vec<_>>();
        times.sort_by(f64::total_cmp);
        assert_eq!(times, [0., 0.2, 0.5]);
    }
    fs::remove_file(&job.a.path).unwrap();
    fs::remove_file(&job.b.unwrap().path).unwrap();
    fs::remove_dir(dir).unwrap();
}
