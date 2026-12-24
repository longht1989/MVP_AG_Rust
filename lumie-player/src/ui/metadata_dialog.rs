use super::controls::{control_button, dialog_panel};
use egui::{Color32, Context, Grid, Key, RichText, ScrollArea, ViewportBuilder, ViewportId, Window};
use crate::models::MediaMetadata;
use crate::ui::theme::*;

pub fn render_metadata_dialog(
    ctx: &Context,
    is_open: &mut bool,
    meta_a: Option<&MediaMetadata>,
    meta_b: Option<&MediaMetadata>,
    is_embedded: bool,
) {
    if !*is_open {
        return;
    }

    let draw_content = |ui: &mut egui::Ui, is_open: &mut bool| {
        ui.horizontal(|ui| {
            ui.heading("Media Inspector");
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(control_button("Close")).on_hover_text("Close [Esc]").clicked() {
                    *is_open = false;
                }
            });
        });
        ui.separator();

        if meta_a.is_none() && meta_b.is_none() {
            ui.add_space(8.0);
            ui.label(RichText::new("No media information available yet.").weak());
            return;
        }

        ScrollArea::vertical().show(ui, |ui| {
            Grid::new("metadata_grid")
                .striped(true)
                .num_columns(3)
                .spacing([20.0, 6.0])
                .show(ui, |ui| {
                    // Header
                    ui.label(RichText::new("Property").strong().color(MONOKAI_FG));
                    ui.label(RichText::new("Video A").strong().color(MONOKAI_GREEN));
                    ui.label(RichText::new("Video B").strong().color(MONOKAI_GREEN));
                    ui.end_row();

                    // File name
                    ui.label("File Name");
                    ui.label(meta_a.map(|m| m.file_name.as_str()).unwrap_or("---"));
                    ui.label(meta_b.map(|m| m.file_name.as_str()).unwrap_or("---"));
                    ui.end_row();

                    // Resolution
                    ui.label("Resolution");
                    ui.label(meta_a.map(|m| m.resolution()).unwrap_or_else(|| "---".to_string()));
                    ui.label(meta_b.map(|m| m.resolution()).unwrap_or_else(|| "---".to_string()));
                    ui.end_row();

                    // FPS
                    ui.label("Frame Rate (FPS)");
                    ui.label(meta_a.map(|m| m.fps_text()).unwrap_or_else(|| "---".to_string()));
                    ui.label(meta_b.map(|m| m.fps_text()).unwrap_or_else(|| "---".to_string()));
                    ui.end_row();

                    // Duration
                    ui.label("Duration");
                    ui.label(meta_a.map(|m| format!("{:.3}s", m.duration_seconds)).unwrap_or_else(|| "---".to_string()));
                    ui.label(meta_b.map(|m| format!("{:.3}s", m.duration_seconds)).unwrap_or_else(|| "---".to_string()));
                    ui.end_row();

                    // Video Codec
                    ui.label("Video Codec");
                    ui.label(meta_a.map(|m| m.video_codec.as_str()).unwrap_or("---"));
                    ui.label(meta_b.map(|m| m.video_codec.as_str()).unwrap_or("---"));
                    ui.end_row();

                    // Pixel Format
                    ui.label("Pixel Format");
                    ui.label(meta_a.map(|m| m.pixel_format.as_str()).unwrap_or("---"));
                    ui.label(meta_b.map(|m| m.pixel_format.as_str()).unwrap_or("---"));
                    ui.end_row();

                    for (label, key) in [("Color Primaries", "color_primaries"), ("Color Transfer", "color_transfer"), ("Color Matrix", "color_space"), ("Color Range", "color_range")] {
                        ui.label(label);
                        for meta in [meta_a, meta_b] {
                            let value = meta.and_then(|meta| serde_json::from_str::<serde_json::Value>(&meta.raw_json).ok())
                                .and_then(|json| json["streams"].as_array()?.iter().find(|stream| stream["codec_type"] == "video")?[key].as_str().map(str::to_owned))
                                .unwrap_or_else(|| "Unknown".into());
                            ui.label(value);
                        }
                        ui.end_row();
                    }

                    // Total Frames
                    ui.label("Total Frames");
                    ui.label(meta_a.map(|m| m.total_frames.to_string()).unwrap_or_else(|| "---".to_string()));
                    ui.label(meta_b.map(|m| m.total_frames.to_string()).unwrap_or_else(|| "---".to_string()));
                    ui.end_row();

                    // Audio Codec
                    ui.label("Audio Info");
                    ui.label(meta_a.map(|m| m.audio_info()).unwrap_or_else(|| "---".to_string()));
                    ui.label(meta_b.map(|m| m.audio_info()).unwrap_or_else(|| "---".to_string()));
                    ui.end_row();

                    // File Size
                    ui.label("File Size");
                    ui.label(meta_a.map(|m| m.file_size_text()).unwrap_or_else(|| "---".to_string()));
                    ui.label(meta_b.map(|m| m.file_size_text()).unwrap_or_else(|| "---".to_string()));
                    ui.end_row();
                });
        });

        ui.add_space(8.0);
        ui.separator();
        ui.horizontal(|ui| {
            ui.label(RichText::new("LumiePlayer v0.1.0").size(11.0).color(Color32::from_rgb(161, 161, 170)));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                ui.label(RichText::new("GPL-3.0-or-later").size(11.0).color(Color32::from_rgb(234, 179, 8)));
            });
        });
    };

    if is_embedded {
        let mut open_flag = true;
        Window::new("Media Inspector (Metadata)")
            .open(&mut open_flag)
            .default_width(620.0)
            .default_height(480.0)
            .resizable(true)
            .show(ctx, |ui| {
                draw_content(ui, is_open);
            });
        if !open_flag {
            *is_open = false;
        }
    } else {
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("metadata_dialog"),
            ViewportBuilder::default()
                .with_title("Media Inspector (Metadata)")
                .with_inner_size([620.0, 480.0])
                .with_min_inner_size([400.0, 300.0])
                .with_resizable(true),
            |ctx, _class| {
                if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                    *is_open = false;
                }

                dialog_panel(ctx).show(ctx, |ui| {
                    draw_content(ui, is_open);
                });
            },
        );
    }
}
