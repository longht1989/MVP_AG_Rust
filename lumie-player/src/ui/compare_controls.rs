use egui::{RichText, Slider, Ui};
use crate::services::playback_coord::AudioSource;
use crate::state::app_state::CompareLayout;
use crate::state::split_wipe::SplitOrientation;
use crate::ui::theme::*;
use super::controls::{folder_button, icon_button, labeled_icon_button};
use super::icons::Icon;

pub struct CompareAction {
    pub set_audio_source: Option<AudioSource>,
    pub adjust_offset: Option<f64>,
    pub reset_offset: bool,
    pub save_session: bool,
    pub load_session: bool,
}

pub fn render_compare_controls(
    ui: &mut Ui,
    layout: CompareLayout,
    audio_source: AudioSource,
    offset: f64,
    split_pos: &mut f32,
    split_orient: &mut SplitOrientation,
    linked_zoom: &mut bool,
) -> CompareAction {
    let mut action = CompareAction {
        set_audio_source: None,
        adjust_offset: None,
        reset_offset: false,
        save_session: false,
        load_session: false,
    };

    ui.horizontal(|ui| {
        // Audio Source
        ui.label(RichText::new("Audio:").color(MONOKAI_FG));
        if ui.selectable_label(audio_source == AudioSource::VideoA, "Audio A").clicked() {
            action.set_audio_source = Some(AudioSource::VideoA);
        }
        if ui.selectable_label(audio_source == AudioSource::VideoB, "Audio B").clicked() {
            action.set_audio_source = Some(AudioSource::VideoB);
        }
        if icon_button(ui, Icon::Muted, "Mute comparison audio", egui::vec2(26.0, 22.0), false, audio_source == AudioSource::Mute).clicked() {
            action.set_audio_source = Some(AudioSource::Mute);
        }

        ui.separator();

        // Offset Controls
        ui.label(RichText::new(format!("Offset B: {:+.3}s", offset)).color(MONOKAI_YELLOW).monospace());
        if ui.button("-0.1s").clicked() {
            action.adjust_offset = Some(-0.1);
        }
        if ui.button("-0.01s").clicked() {
            action.adjust_offset = Some(-0.01);
        }
        if ui.button("0.0s (Reset)").clicked() {
            action.reset_offset = true;
        }
        if ui.button("+0.01s").clicked() {
            action.adjust_offset = Some(0.01);
        }
        if ui.button("+0.1s").clicked() {
            action.adjust_offset = Some(0.1);
        }

        ui.separator();

        // Layout specific controls
        match layout {
            CompareLayout::SplitWipe => {
                ui.label(RichText::new(format!("Split: {}%", (*split_pos * 100.0).round() as i32)).color(MONOKAI_CYAN));
                let slider = Slider::new(split_pos, 0.0..=1.0).show_value(false);
                ui.add_sized([100.0, 14.0], slider);

                let is_vert = *split_orient == SplitOrientation::Vertical;
                if ui.selectable_label(is_vert, "Vertical").clicked() {
                    *split_orient = SplitOrientation::Vertical;
                }
                if ui.selectable_label(!is_vert, "Horizontal").clicked() {
                    *split_orient = SplitOrientation::Horizontal;
                }
            }
            CompareLayout::SideBySide => {}
        }

        ui.separator();

        // Linked zoom toggle
        ui.checkbox(linked_zoom, "Linked Zoom")
            .on_hover_text("When checked, zooming/panning Video A also zooms/pans Video B");

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if labeled_icon_button(ui, Icon::Save, "Save Session").clicked() {
                action.save_session = true;
            }
            if folder_button(ui, "Load Session").clicked() {
                action.load_session = true;
            }
        });
    });

    action
}
