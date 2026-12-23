use super::controls::icon_button;
use super::icons::Icon;
use crate::services::playback_coord::AudioSource;
use crate::state::app_state::CompareLayout;
use crate::state::split_wipe::SplitOrientation;
use crate::ui::theme::*;
use egui::{RichText, Slider, Ui};

pub struct CompareAction {
    pub set_audio_source: Option<AudioSource>,
    pub offset_delta: Option<i64>,
}

pub fn render_compare_controls(
    ui: &mut Ui,
    layout: CompareLayout,
    audio_source: AudioSource,
    offset_frames: Option<i64>,
    split_pos: &mut f32,
    split_orient: &mut SplitOrientation,
    linked_zoom: &mut bool,
) -> CompareAction {
    let mut action = CompareAction {
        set_audio_source: None,
        offset_delta: None,
    };

    ui.horizontal(|ui| {
        // Audio Source
        ui.label(RichText::new("Audio:").color(MONOKAI_FG));
        if ui
            .selectable_label(audio_source == AudioSource::VideoA, "Audio A")
            .clicked()
        {
            action.set_audio_source = Some(AudioSource::VideoA);
        }
        if ui
            .selectable_label(audio_source == AudioSource::VideoB, "Audio B")
            .clicked()
        {
            action.set_audio_source = Some(AudioSource::VideoB);
        }
        if icon_button(
            ui,
            Icon::Muted,
            "Mute comparison audio",
            egui::vec2(26.0, 22.0),
            false,
            audio_source == AudioSource::Mute,
        )
        .clicked()
        {
            action.set_audio_source = Some(AudioSource::Mute);
        }

        ui.separator();

        let label = match offset_frames {
            None => "Offset B: --".into(),
            Some(0) => "Offset B: 0F".into(),
            Some(n) => format!("Offset B: {n:+}F"),
        };
        ui.label(RichText::new(label).color(MONOKAI_GREEN).monospace())
            .on_hover_text("One frame uses Video B's nominal FPS. Positive values delay B.");
        for (label, delta) in [("-10F", -10), ("-1F", -1), ("0F", 0), ("+1F", 1), ("+10F", 10)] {
            let button = ui.add_enabled(offset_frames.is_some(), egui::Button::new(label))
                .on_disabled_hover_text("Waiting for Video B frame rate");
            if button.clicked() {
                action.offset_delta = Some(delta);
            }
        }

        ui.separator();

        // Layout specific controls
        match layout {
            CompareLayout::SplitWipe => {
                ui.label(
                    RichText::new(format!("Split: {}%", (*split_pos * 100.0).round() as i32))
                        .color(MONOKAI_GREEN),
                );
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
    });

    action
}
