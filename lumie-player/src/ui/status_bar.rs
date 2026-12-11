use crate::models::MediaItem;
use egui::{Align, Layout, RichText, Ui, vec2};

pub fn render_status_bar(
    ui: &mut Ui,
    file: Option<&MediaItem>,
    status: &str,
    time_format: &mut String,
) {
    ui.allocate_ui_with_layout(
        vec2(ui.available_width(), 22.0),
        Layout::right_to_left(Align::Center),
        |ui| {
            if ui
                .small_button(time_format.as_str())
                .on_hover_text("Switch between timecode and frames")
                .clicked()
            {
                *time_format = if time_format == "Timecode" {
                    "Frames"
                } else {
                    "Timecode"
                }
                .to_owned();
            }
            ui.separator();

            let available = ui.available_width();
            ui.with_layout(Layout::left_to_right(Align::Center), |ui| {
                let Some(file) = file else {
                    ui.add(egui::Label::new(RichText::new(status).size(11.0)).truncate());
                    return;
                };

                ui.allocate_ui_with_layout(
                    vec2((available * 0.30).clamp(115.0, 280.0), 20.0),
                    Layout::left_to_right(Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(RichText::new(&file.file_name).size(11.0).strong())
                                .truncate(),
                        )
                        .on_hover_ui(|ui| {
                            ui.label(&file.file_path);
                        });
                    },
                );

                if let Some(metadata) = &file.metadata {
                    for value in [
                        file.resolution.as_str(),
                        file.fps_text.as_str(),
                        file.codec.as_str(),
                    ] {
                        ui.separator();
                        ui.add(egui::Label::new(RichText::new(value).weak().size(11.0)).truncate());
                    }
                    if available >= 570.0 {
                        ui.separator();
                        let audio = if metadata.has_audio {
                            metadata.audio_codec.as_str()
                        } else {
                            "No audio"
                        };
                        ui.label(RichText::new(audio).weak().size(11.0));
                        ui.separator();
                        ui.label(RichText::new(metadata.file_size_text()).weak().size(11.0));
                    }
                }
                ui.separator();
                ui.add(egui::Label::new(RichText::new(status).weak().size(11.0)).truncate())
                    .on_hover_ui(|ui| {
                        ui.label(status);
                    });
            });
        },
    );
}
