use crate::services::{LoopMode, PlaybackCoordinator, hotkey_manager::actions};
use crate::utils::timecode::{calculate_frame, calculate_total_frames, format_timecode};
use egui::{Align, ComboBox, Layout, RichText, Slider, Ui, vec2};

use super::controls::{control_button, icon_button};
use super::icons::Icon;
use super::theme::*;

const CONTROL_ROW_HEIGHT: f32 = 32.0;

pub enum PlaybackCommand {
    Shortcut(&'static str),
    Speed(f64),
    Volume(f64),
}

pub fn render_playback_controls(
    ui: &mut Ui,
    position: f64,
    duration: f64,
    fps: f64,
    playing: bool,
    playback: &PlaybackCoordinator,
    time_format: &str,
    export_unavailable: Option<&str>,
) -> Option<PlaybackCommand> {
    let mut command = None;
    ui.horizontal(|ui| {
        let time = if time_format == "Frames" {
            format!(
                "{} / {} frames",
                calculate_frame(position, fps),
                calculate_total_frames(duration, fps)
            )
        } else {
            format!(
                "{} / {}",
                format_timecode(position),
                format_timecode(duration)
            )
        };
        let time_button = ui
            .allocate_ui_with_layout(
                vec2(208.0, CONTROL_ROW_HEIGHT),
                Layout::left_to_right(Align::Center),
                |ui| {
                    ui.add_sized(
                        vec2(208.0, CONTROL_ROW_HEIGHT),
                        control_button(RichText::new(time).monospace()).truncate(),
                    )
                },
            )
            .inner;
        let time_button = time_button.on_hover_text(
            "Left click: Copy Current Time
Right click: Jump to timecode or frame",
        );
        if time_button.clicked() {
            command = Some(PlaybackCommand::Shortcut(actions::COPY_CURRENT_TIME));
        } else if time_button.secondary_clicked() {
            command = Some(PlaybackCommand::Shortcut(actions::JUMP_TO_TIMECODE));
        }

        ui.separator();
        for (label, timestamp, tooltip, action) in [
            ("A", playback.loop_start, "Set loop A", actions::SET_LOOP_A),
            ("B", playback.loop_end, "Set loop B", actions::SET_LOOP_B),
        ] {
            let color = if timestamp.is_some() {
                MONOKAI_GREEN
            } else {
                MONOKAI_FG
            };
            if ui
                .add_sized(
                    vec2(32.0, CONTROL_ROW_HEIGHT),
                    control_button(RichText::new(label).monospace().color(color))
                        .selected(timestamp.is_some()),
                )
                .on_hover_ui(|ui| {
                    ui.label(tooltip);
                    if let Some(seconds) = timestamp {
                        ui.monospace(if time_format == "Frames" {
                            format!("Frame {}", calculate_frame(seconds, fps))
                        } else {
                            format_timecode(seconds)
                        });
                    }
                })
                .clicked()
            {
                command = Some(PlaybackCommand::Shortcut(action));
            }
        }
        let clear = ui
            .add_enabled_ui(
                playback.loop_start.is_some() || playback.loop_end.is_some(),
                |ui| {
                    icon_button(
                        ui,
                        Icon::Clear,
                        "Clear loop A-B",
                        vec2(32.0, CONTROL_ROW_HEIGHT),
                        false,
                        false,
                    )
                },
            )
            .inner;
        if clear.clicked() {
            command = Some(PlaybackCommand::Shortcut(actions::CLEAR_LOOP));
        }
        let export = ui.add_enabled_ui(export_unavailable.is_none(), |ui| {
            icon_button(
                ui,
                Icon::Export,
                "Export A-B",
                vec2(32.0, CONTROL_ROW_HEIGHT),
                false,
                false,
            )
        }).inner;
        if export.on_disabled_hover_text(export_unavailable.unwrap_or_default()).clicked() {
            command = Some(PlaybackCommand::Shortcut(actions::EXPORT_AB));
        }
        ui.separator();
        let transport_start = ui.max_rect().center().x - 56.0;
        ui.add_space((transport_start - ui.cursor().min.x).max(0.0));
        for (icon, label, action) in [
            (
                Icon::PreviousFrame,
                "Previous frame",
                actions::FRAME_STEP_BACKWARD,
            ),
            (
                if playing { Icon::Pause } else { Icon::Play },
                if playing { "Pause" } else { "Play" },
                actions::PLAY_PAUSE,
            ),
            (Icon::NextFrame, "Next frame", actions::FRAME_STEP_FORWARD),
        ] {
            if icon_button(
                ui,
                icon,
                label,
                vec2(32.0, CONTROL_ROW_HEIGHT),
                matches!(icon, Icon::Play | Icon::Pause),
                false,
            )
            .clicked()
            {
                command = Some(PlaybackCommand::Shortcut(action));
            }
        }

        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            let speed = playback.playback_speed;
            ComboBox::from_id_salt("playback_speed")
                .width(52.0)
                .selected_text(format!("{speed}x"))
                .show_ui(ui, |ui| {
                    for rate in [0.5, 1.0, 2.0, 4.0] {
                        if ui
                            .selectable_label(rate == speed, format!("{rate}x"))
                            .clicked()
                        {
                            command = Some(PlaybackCommand::Speed(rate));
                        }
                    }
                })
                .response
                .on_hover_text("Playback speed");

            let repeat = playback.loop_mode == LoopMode::Loop;
            let (icon, label) = if repeat {
                (Icon::Repeat, "Repeat playback on. Click to play once.")
            } else {
                (Icon::Once, "Play once. Click to repeat.")
            };
            if icon_button(
                ui,
                icon,
                label,
                vec2(32.0, CONTROL_ROW_HEIGHT),
                false,
                repeat,
            )
            .clicked()
            {
                command = Some(PlaybackCommand::Shortcut(actions::TOGGLE_LOOP_MODE));
            }

            let (icon, label) = if playback.is_muted {
                (Icon::Muted, "Unmute")
            } else {
                (Icon::Volume, "Mute")
            };
            if icon_button(
                ui,
                icon,
                label,
                vec2(32.0, CONTROL_ROW_HEIGHT),
                false,
                playback.is_muted,
            )
            .clicked()
            {
                command = Some(PlaybackCommand::Shortcut(actions::TOGGLE_MUTE));
            }
            ui.scope(|ui| {
                ui.spacing_mut().slider_width = 80.0;
                ui.visuals_mut().selection.bg_fill = MONOKAI_GREEN.gamma_multiply(0.65);
                let mut volume = playback.master_volume;
                if ui
                    .add(
                        Slider::new(&mut volume, 0.0..=100.0)
                            .show_value(false)
                            .trailing_fill(true),
                    )
                    .on_hover_text("Volume")
                    .changed()
                {
                    command = Some(PlaybackCommand::Volume(volume));
                }
            });
        });
    });
    command
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Context, Id, Pos2, RawInput, Rect, Shape, UiBuilder};

    #[test]
    fn play_button_stays_put_across_display_modes_and_loop_markers() {
        let ctx = Context::default();
        let bounds = Rect::from_min_size(Pos2::ZERO, vec2(800.0, 64.0));
        let mut prior_center = None;
        for (format, position, marks) in [
            ("Frames", 0.0, (None, None)),
            ("Frames", 42_000.0, (Some(5.0), Some(50_000.0))),
            ("Timecode", 50_000.0, (Some(5.0), None)),
        ] {
            let mut playback = PlaybackCoordinator::new();
            (playback.loop_start, playback.loop_end) = marks;
            let output = ctx.run(
                RawInput {
                    screen_rect: Some(bounds),
                    ..Default::default()
                },
                |ctx| {
                    let mut ui = Ui::new(
                        ctx.clone(),
                        Id::new("playback"),
                        UiBuilder::new().max_rect(bounds),
                    );
                    render_playback_controls(
                        &mut ui, position, 95_000.0, 60.0, false, &playback, format, None,
                    );
                },
            );
            let center = output
                .shapes
                .iter()
                .find_map(|shape| match &shape.shape {
                    Shape::Rect(button)
                        if button.fill == MONOKAI_GREEN
                            && button.rect.size() == vec2(32.0, CONTROL_ROW_HEIGHT) =>
                    {
                        assert_eq!(button.corner_radius, egui::CornerRadius::ZERO);
                        Some(button.rect.center())
                    }
                    _ => None,
                })
                .expect("visible Play button");
            if let Some(prior) = prior_center {
                assert_eq!(center, prior);
            }
            prior_center = Some(center);
        }
    }
}
