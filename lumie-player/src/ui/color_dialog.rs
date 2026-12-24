use super::controls::dialog_panel;
use crate::models::color_settings::*;
use crate::services::MpvController;

#[derive(Default)]
pub struct ColorDialog {
    pub open: bool,
    active: bool,
    draft: [ColorSettings; 2],
    original: [ColorSettings; 2],
    files: [String; 2],
    target: usize,
    linked: bool,
    live: bool,
    save_default: bool,
    error: String,
    pub notification: Option<String>,
}
fn space(ui: &mut egui::Ui, label: &str, value: &mut ColorSpace, output: bool) {
    egui::ComboBox::from_label(label)
        .selected_text(value.label())
        .show_ui(ui, |ui| {
            for item in ColorSpace::ALL {
                if output
                    && matches!(
                        item,
                        ColorSpace::Rec601Ntsc | ColorSpace::Rec601Pal | ColorSpace::Hlg
                    )
                {
                    continue;
                }
                ui.selectable_value(value, item, item.label());
            }
        });
}
fn range(ui: &mut egui::Ui, label: &str, value: &mut ColorRange) {
    egui::ComboBox::from_label(label)
        .selected_text(value.value())
        .show_ui(ui, |ui| {
            for item in ColorRange::ALL {
                ui.selectable_value(value, item, item.value());
            }
        });
}
macro_rules! choose {
    ($ui:expr, $label:expr, $value:expr, $kind:ident) => {
        egui::ComboBox::from_label($label)
            .selected_text($value.value())
            .show_ui($ui, |ui| {
                for item in $kind::ALL {
                    ui.selectable_value(&mut $value, *item, item.value());
                }
            });
    };
}
fn description(ui: &mut egui::Ui, value: &mut ColorDescription, input: bool) {
    choose!(ui, "Primaries", value.primaries, Primaries);
    choose!(ui, "Transfer", value.transfer, Transfer);
    if input {
        choose!(ui, "Matrix", value.matrix, Matrix);
    }
}
impl ColorDialog {
    fn report_error(&mut self, message: String) {
        if self.error != message {
            self.notification = Some(format!("Color settings failed: {message}"));
            self.error = message;
        }
    }

    pub fn show(
        &mut self,
        ctx: &egui::Context,
        embedded: bool,
        a: &mut MpvController,
        b: &mut MpvController,
    ) -> Option<ColorSettings> {
        if !self.open && !self.active {
            return None;
        }
        if !self.active {
            self.original = [a.color_settings.clone(), b.color_settings.clone()];
            self.draft = self.original.clone();
            self.files = [a.current_file.clone(), b.current_file.clone()];
            self.live = true;
            self.error.clear();
            self.active = true;
        }
        // A new source invalidates the preview transaction for that player.
        for (i, player) in [(0, &*a), (1, &*b)] {
            if self.original[i].hdr_output() && player.hdr_display_available() != Some(true) {
                self.original[i].output = ColorSpace::Auto;
                self.original[i].custom_output = Default::default();
                self.draft[i].output = ColorSpace::Auto;
                self.draft[i].custom_output = Default::default();
            }
            if self.files[i] != player.current_file {
                self.files[i] = player.current_file.clone();
                self.original[i] = player.color_settings.clone();
                self.draft[i] = player.color_settings.clone();
            }
        }
        let mut accept = false;

        let mut cancel = !self.open;
        let mut close_requested = false;
        let mut draw = |ui: &mut egui::Ui| {
            ui.horizontal(|ui| {
                ui.selectable_value(&mut self.target, 0, "Video A");
                ui.selectable_value(&mut self.target, 1, "Video B");
                ui.checkbox(&mut self.linked, "Link A/B");
            });
            let player = if self.target == 0 { &*a } else { &*b };
            ui.label(format!(
                "Runtime: {}",
                player
                    .property_text("mpv-version")
                    .unwrap_or_else(|| "Unknown".into())
            ));
            ui.separator();
            ui.label("Source metadata (before overrides)");
            for key in ["primaries", "gamma", "colormatrix", "colorlevels"] {
                ui.label(format!(
                    "{}: {}",
                    key,
                    player
                        .property_text(&format!("video-dec-params/{key}"))
                        .unwrap_or_else(|| "Unknown".into())
                ));
            }
            ui.label(format!(
                "Hardware decoder: {}",
                player
                    .property_text("hwdec-current")
                    .unwrap_or_else(|| "Unknown".into())
            ));
            ui.separator();
            ui.label(format!(
                "Windows HDR: {}",
                match player.hdr_display_available() {
                    Some(true) => "Enabled",
                    Some(false) => "Disabled",
                    None => "Unknown",
                }
            ));
            egui::ScrollArea::vertical().auto_shrink([false, false]).max_height((ui.available_height() - 110.0).max(120.0)).show(ui, |ui| {
            ui.push_id(self.target, |ui| {
                let settings = &mut self.draft[self.target];
                space(ui, "Input Color Space", &mut settings.input, false);
                if settings.input == ColorSpace::Custom {
                    ui.push_id("custom_input", |ui| description(ui, &mut settings.custom_input, true));
                }
                range(ui, "Input Range", &mut settings.input_range);
                space(ui, "Output Color Space", &mut settings.output, true);
                if settings.output == ColorSpace::Custom {
                    ui.push_id("custom_output", |ui| description(ui, &mut settings.custom_output, false));
                }
                range(ui, "Output Range", &mut settings.output_range);
                egui::CollapsingHeader::new("HDR / Tone Mapping / ICC").default_open(true).show(ui, |ui| {
                    choose!(ui, "Tone Mapping", settings.tone_mapping, ToneMapping);
                    ui.horizontal(|ui| {
                        ui.label("Target peak (nits, 0 = Auto)");
                        ui.add(egui::DragValue::new(&mut settings.target_peak).range(0..=10000));
                    });
                    ui.label("ICC display profile");
                    ui.horizontal(|ui| {
                        ui.text_edit_singleline(&mut settings.icc_profile);
                        if ui.button("Browse").clicked() {
                            if let Some(path) = rfd::FileDialog::new().add_filter("ICC profile", &["icc", "icm"]).pick_file() {
                                settings.icc_profile = path.to_string_lossy().into_owned();
                            }
                        }
                        if ui.button("Clear").clicked() { settings.icc_profile.clear(); }
                    });
                    if !settings.icc_profile.is_empty() {
                        ui.label("ICC takes priority over Output Primaries and Transfer.");
                    }
                    ui.label("PQ output requires Windows HDR on this display. HLG input can be converted to PQ output.");
                });
            });
            });
            ui.label(
                "Rec.601/709/2020 SDR use BT.1886. Output must match the display.",
            );
            ui.checkbox(&mut self.live, "Live Preview");
            ui.checkbox(&mut self.save_default, "Save output as default");
            ui.horizontal(|ui| {
                if ui.button("Reset").clicked() {
                    self.draft[self.target] = Default::default();
                }
                accept = ui.button("Apply").clicked();
                cancel |= ui.button("Cancel").clicked();
            });
        };
        if embedded {
            let mut opened = self.open;
            egui::Window::new("Color Settings")
                .open(&mut opened)
                .default_width(600.0)
                .default_height(650.0)
                .min_height(580.0)
                .show(ctx, &mut draw);
            cancel |= !opened;
        } else {
            ctx.show_viewport_immediate(
                egui::ViewportId::from_hash_of("color_settings"),
                egui::ViewportBuilder::default()
                    .with_title("Color Settings")
                    .with_inner_size([620.0, 680.0])
                    .with_min_inner_size([500.0, 500.0]),
                |ctx, _| {
                    close_requested |= ctx.input(|i| {
                        i.viewport().close_requested() || i.key_pressed(egui::Key::Escape)
                    });
                    dialog_panel(ctx).show(ctx, &mut draw);
                },
            );
        }
        cancel |= close_requested;
        if self.linked {
            self.draft[1 - self.target] = self.draft[self.target].clone();
        }
        if cancel {
            for (i, player) in [(0, &mut *a), (1, &mut *b)] {
                if let Err(error) = player.apply_color(self.original[i].clone()) {
                    self.report_error(error.to_string());
                    return None;
                }
            }
            self.open = false;
            self.active = false;
            return None;
        }
        if self.live || accept {
            let previous = a.color_settings.clone();
            if let Err(error) = a.apply_color(self.draft[0].clone()) {
                self.report_error(error.to_string());
                return None;
            }
            if let Err(error) = b.apply_color(self.draft[1].clone()) {
                let mut message = error.to_string();
                if let Err(rollback) = a.apply_color(previous) {
                    message.push_str(&format!("; rollback failed: {rollback}"));
                }
                self.report_error(message);
                return None;
            }
            self.error.clear();
        } else {
            for (i, player) in [(0, &mut *a), (1, &mut *b)] {
                if let Err(error) = player.apply_color(self.original[i].clone()) {
                    self.report_error(error.to_string());
                    return None;
                }
            }
        }
        if accept {
            self.notification = Some(format!("Color settings applied ({})", if self.linked { "Video A/B" } else if self.target == 0 { "Video A" } else { "Video B" }));
            self.open = false;
            self.active = false;
            if self.save_default {
                let mut settings = self.draft[self.target].clone();
                settings.reset_input();
                return Some(settings);
            }
        }
        None
    }
}

#[cfg(test)]
mod notification_tests {
    use super::*;
    #[test]
    fn preview_errors_use_shared_status_without_repeating_each_frame() {
        let mut dialog = ColorDialog::default();
        dialog.report_error("Invalid profile".into());
        assert_eq!(dialog.notification.take().as_deref(), Some("Color settings failed: Invalid profile"));
        dialog.report_error("Invalid profile".into());
        assert!(dialog.notification.is_none());
        dialog.report_error("Display unavailable".into());
        assert_eq!(dialog.notification.take().as_deref(), Some("Color settings failed: Display unavailable"));
    }
}
