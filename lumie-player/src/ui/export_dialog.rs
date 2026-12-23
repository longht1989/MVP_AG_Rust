use super::{
    controls::{control_button, dialog_panel},
    theme::{MONOKAI_GREEN, MONOKAI_YELLOW},
};
use crate::{
    models::MediaItem,
    services::{
        AudioSource, MpvController, PlaybackCoordinator,
        export_service::{ExportRequest, Layout, Source},
    },
    state::{AppState, app_state::CompareLayout, split_wipe::SplitOrientation},
    utils::timecode::format_timecode,
};
use egui::{Context, RichText, Ui};
use std::path::PathBuf;

pub fn unavailable(
    state: &AppState,
    playback: &PlaybackCoordinator,
    busy: bool,
) -> Option<&'static str> {
    if busy {
        return Some("An export is already running");
    }
    let ready = |file: &Option<MediaItem>| {
        file.as_ref()
            .and_then(|f| f.metadata.as_ref())
            .is_some_and(|m| m.width > 0 && m.duration_seconds > 0.)
    };
    if !ready(&state.file_a) {
        return Some("Load Video A and wait for metadata");
    }
    if state.is_compare_mode && !ready(&state.file_b) {
        return Some("Load Video B to export Compare");
    }
    if playback.loop_bounds().is_none() {
        return Some("Set a loop with A before B");
    }
    None
}

fn source(file: &MediaItem, player: &MpvController) -> Option<Source> {
    let m = file.metadata.as_ref()?;
    let aspect = m
        .aspect_ratio
        .split_once(':')
        .and_then(|(w, h)| Some(w.parse::<f64>().ok()? / h.parse::<f64>().ok()?))
        .filter(|a| a.is_finite() && *a > 0.)
        .unwrap_or(m.width as f64 / m.height as f64);
    let rotation = player
        .get_double_property("video-params/rotate")
        .unwrap_or_default() as i32;
    Some(Source {
        path: file.file_path.clone().into(),
        duration: m.duration_seconds,
        has_audio: m.has_audio,
        aspect: if rotation.rem_euclid(180) == 90 {
            1. / aspect
        } else {
            aspect
        },
        zoom: player.zoom_factor,
        pan: [player.pan_x, player.pan_y],
    })
}

pub fn snapshot(
    state: &AppState,
    playback: &PlaybackCoordinator,
    a: &MpvController,
    b: &MpvController,
    size: [i32; 2],
) -> Option<ExportRequest> {
    let wipe = &state.split_wipe;
    let layout = if !state.is_compare_mode {
        Layout::Single
    } else if state.compare_layout == CompareLayout::SideBySide {
        Layout::SideBySide
    } else if wipe.orientation == SplitOrientation::Vertical {
        Layout::Vertical(wipe.split_position)
    } else {
        Layout::Horizontal(wipe.split_position)
    };
    Some(ExportRequest {
        a: source(state.file_a.as_ref()?, a)?,
        b: if state.is_compare_mode {
            Some(source(state.file_b.as_ref()?, b)?)
        } else {
            None
        },
        layout,
        offset: playback.offset_seconds,
        range: playback.loop_bounds()?,
        size,
        divider: true,
        audio: if playback.is_muted || playback.audio_source == AudioSource::Mute {
            AudioSource::Mute
        } else if !state.is_compare_mode {
            AudioSource::VideoA
        } else {
            playback.audio_source
        },
        copy: false,
        crf: 18,
        output: PathBuf::new(),
    })
}

pub struct ExportDialog {
    pub open: bool,
    copy: bool,
    divider: bool,
    resolution: usize,
    height: i32,
    crf: u8,
    audio: Option<AudioSource>,
    error: String,
}
impl Default for ExportDialog {
    fn default() -> Self {
        Self {
            open: false,
            copy: false,
            divider: true,
            resolution: 0,
            height: 1080,
            crf: 18,
            audio: None,
            error: String::new(),
        }
    }
}

impl ExportDialog {
    pub fn show(
        &mut self,
        ctx: &Context,
        embedded: bool,
        mut job: ExportRequest,
        offset_frames: Option<i64>,
    ) -> Option<ExportRequest> {
        let mut submit = false;
        let mut open = true;
        let mut draw = |ui: &mut Ui| {
            let title = match job.layout {
                Layout::Single => "Single".into(),
                Layout::SideBySide => "Side by Side".into(),
                Layout::Vertical(p) => format!("Split vertical  {:.0}%", p * 100.),
                Layout::Horizontal(p) => format!("Split horizontal  {:.0}%", p * 100.),
            };
            ui.horizontal(|ui| {
                ui.heading(RichText::new(title).color(MONOKAI_GREEN));
                if job.b.is_some() && let Some(frames) = offset_frames {
                    ui.label(format!("Offset B  {frames:+}F"));
                }
            });
            for (label, src) in ["A", "B"]
                .into_iter()
                .zip(std::iter::once(&job.a).chain(&job.b))
            {
                ui.add(
                    egui::Label::new(format!(
                        "{}   {}",
                        label,
                        src.path.file_name().unwrap_or_default().to_string_lossy()
                    ))
                    .truncate(),
                )
                .on_hover_text(src.path.display().to_string());
            }
            let (a, b) = job.range;
            ui.add_space(6.);
            ui.strong(format!(
                "{}   -   {}      Duration   {}",
                format_timecode(a),
                format_timecode(b),
                format_timecode(b - a)
            ));
            ui.separator();
            self.copy &= job.can_copy();
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.copy, false, "Frame Accurate");
                ui.add_enabled_ui(job.can_copy(), |ui| {
                    ui.selectable_value(&mut self.copy, true, "Fast Copy")
                })
                .response
                .on_disabled_hover_text("Requires Single at 100% without pan");
            });
            job.copy = self.copy;
            if self.copy {
                ui.colored_label(
                    MONOKAI_YELLOW,
                    "Keyframe cuts may start earlier than the selected frame.",
                );
                ui.label(format!("Original streams   /   {}", job.extension()));
            } else {
                ui.label("MP4   /   H.264   /   Match Video A timing");
                ui.horizontal(|ui| {
                    ui.label("Resolution");
                    let labels = [
                        "Match Viewport",
                        "720p",
                        "1080p",
                        "1440p",
                        "2160p",
                        "Custom",
                    ];
                    egui::ComboBox::from_id_salt("resolution")
                        .selected_text(labels[self.resolution])
                        .show_ui(ui, |ui| {
                            for (i, label) in labels.iter().enumerate() {
                                ui.selectable_value(&mut self.resolution, i, *label);
                            }
                        });
                    if self.resolution == 5 {
                        ui.add(
                            egui::DragValue::new(&mut self.height)
                                .range(16..=8192)
                                .suffix("p"),
                        );
                    }
                    let [w, h] = job.size;
                    let height = [h, 720, 1080, 1440, 2160, self.height][self.resolution];
                    let even = |v: f64| (v / 2.).round() as i32 * 2;
                    job.size = [
                        even(w as f64 * height as f64 / h as f64),
                        even(height as f64),
                    ];
                    ui.weak(format!("{} x {}", job.size[0], job.size[1]));
                });
                ui.horizontal(|ui| {
                    ui.label("Quality");
                    for (crf, label) in [
                        (16, "Very High"),
                        (18, "High"),
                        (23, "Balanced"),
                        (28, "Small Size"),
                    ] {
                        ui.selectable_value(&mut self.crf, crf, label);
                    }
                });
                job.crf = self.crf;
                if job.b.is_some() {
                    ui.checkbox(&mut self.divider, "Include divider");
                }
                job.divider = self.divider;
            }
            ui.horizontal(|ui| {
                ui.label("Audio");
                let mut selected = self.audio.unwrap_or(job.audio);
                for (value, label, enabled) in [
                    (AudioSource::VideoA, "Video A", job.a.has_audio),
                    (
                        AudioSource::VideoB,
                        "Video B",
                        job.b.as_ref().is_some_and(|b| b.has_audio),
                    ),
                    (AudioSource::Mute, "Mute", true),
                ] {
                    if !enabled && selected == value {
                        selected = AudioSource::Mute;
                    }
                    if enabled && ui.selectable_value(&mut selected, value, label).clicked() {
                        self.audio = Some(value);
                    }
                }
                job.audio = selected;
            });
            ui.separator();
            ui.horizontal(|ui| {
                let valid = job.copy || job.size.iter().all(|n| (16..=8192).contains(n));
                if ui.add_enabled(valid, control_button("Export...")).clicked() {
                    let stem = job.a.path.file_stem().unwrap_or_default().to_string_lossy();
                    let ext = job.extension();
                    let name = format!(
                        "{stem}_{}_{}-{}.{ext}",
                        if job.b.is_some() { "compare" } else { "clip" },
                        (a * 1000.).round() as u64,
                        (b * 1000.).round() as u64
                    );
                    let mut dialog = rfd::FileDialog::new()
                        .set_title("Export to a new file")
                        .set_file_name(name)
                        .add_filter("Video", &[ext]);
                    if let Some(dir) = job.a.path.parent() {
                        dialog = dialog.set_directory(dir);
                    }
                    if let Some(path) = dialog.save_file() {
                        let path = path.with_extension(ext);
                        if path.exists() {
                            self.error = "File exists. Choose a new name.".into();
                        } else {
                            job.output = path;
                            submit = true;
                            open = false;
                        }
                    }
                }
                if ui.add(control_button("Cancel")).clicked() {
                    open = false;
                }
                if !valid {
                    ui.colored_label(MONOKAI_YELLOW, "Choose a smaller resolution.");
                }
            });
            if !self.error.is_empty() {
                ui.colored_label(MONOKAI_YELLOW, &self.error);
            }
        };
        let mut closed = false;
        if embedded {
            let mut visible = true;
            egui::Window::new("Export A-B")
                .default_width(475.)
                .open(&mut visible)
                .show(ctx, &mut draw);
            closed = !visible;
        } else {
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("export_ab"),
                egui::ViewportBuilder::default()
                    .with_title("Export A-B")
                    .with_inner_size([510., 410.])
                    .with_min_inner_size([460., 350.]),
                |ctx, _| {
                    closed = ctx.input(|i| {
                        i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)
                    });
                    dialog_panel(ctx)
                        .show(ctx, |ui| egui::ScrollArea::vertical().show(ui, &mut draw));
                },
            );
        }
        self.open = open && !closed;
        submit.then_some(job)
    }
}
