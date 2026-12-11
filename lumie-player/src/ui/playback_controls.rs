use crate::services::{LoopMode, PlaybackCoordinator, hotkey_manager::actions};
use crate::utils::timecode::{calculate_frame, calculate_total_frames, format_timecode};
use egui::{
    Align, ComboBox, Layout, RichText, Shape, Slider, Stroke, Ui, WidgetInfo, WidgetType, vec2,
};

use super::controls::control_button;
use super::theme::*;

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
        if ui
            .add(control_button(RichText::new(time).monospace()).min_size(vec2(188.0, 32.0)))
            .on_hover_text("Jump to timecode or frame")
            .clicked()
        {
            command = Some(PlaybackCommand::Shortcut(actions::JUMP_TO_TIMECODE));
        }

        ui.separator();
        for (label, active, action) in [
            (
                if playback.loop_mode == LoopMode::Loop {
                    "Loop"
                } else {
                    "Once"
                },
                playback.loop_mode == LoopMode::Loop,
                actions::TOGGLE_LOOP_MODE,
            ),
            ("A", playback.loop_start.is_some(), actions::SET_LOOP_A),
            ("B", playback.loop_end.is_some(), actions::SET_LOOP_B),
        ] {
            let tooltip = match action {
                actions::SET_LOOP_A => "Set loop start at the playhead",
                actions::SET_LOOP_B => "Set loop end at the playhead",
                _ => "Toggle repeat playback",
            };
            if ui
                .add(control_button(label).selected(active))
                .on_hover_text(tooltip)
                .clicked()
            {
                command = Some(PlaybackCommand::Shortcut(action));
            }
        }
        if ui
            .add_enabled(
                playback.loop_start.is_some() || playback.loop_end.is_some(),
                control_button("Clear"),
            )
            .on_hover_text("Clear loop A-B")
            .clicked()
        {
            command = Some(PlaybackCommand::Shortcut(actions::CLEAR_LOOP));
        }

        ui.separator();
        let transport_start = ui.max_rect().center().x - 56.0;
        ui.add_space((transport_start - ui.cursor().min.x).max(0.0));
        for (icon, label, action) in [
            (
                TransportIcon::Previous,
                "Previous frame",
                actions::FRAME_STEP_BACKWARD,
            ),
            (
                if playing {
                    TransportIcon::Pause
                } else {
                    TransportIcon::Play
                },
                if playing { "Pause" } else { "Play" },
                actions::PLAY_PAUSE,
            ),
            (
                TransportIcon::Next,
                "Next frame",
                actions::FRAME_STEP_FORWARD,
            ),
        ] {
            if transport_button(ui, icon, label) {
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

            ui.separator();
            ui.scope(|ui| {
                ui.spacing_mut().slider_width = 80.0;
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
            let mute_label = if playback.is_muted { "Unmute" } else { "Mute" };
            if ui
                .add(control_button(mute_label))
                .on_hover_text("Toggle audio mute")
                .clicked()
            {
                command = Some(PlaybackCommand::Shortcut(actions::TOGGLE_MUTE));
            }
        });
    });
    command
}

#[derive(Clone, Copy)]
enum TransportIcon {
    Previous,
    Play,
    Pause,
    Next,
}

fn transport_button(ui: &mut Ui, icon: TransportIcon, label: &str) -> bool {
    let primary = matches!(icon, TransportIcon::Play | TransportIcon::Pause);
    let mut button = control_button("").min_size(vec2(32.0, 32.0));
    if primary {
        button = button.corner_radius(16).fill(MONOKAI_GREEN);
    }
    let response = ui.add(button);
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    let center = response.rect.center();
    let color = if primary {
        MONOKAI_BG
    } else {
        ui.style().interact(&response).text_color()
    };
    let point = |x, y| center + vec2(x, y);
    let painter = ui.painter_at(response.rect);
    let triangle = |x: f32, sign: f32| {
        Shape::convex_polygon(
            vec![
                point(x - 4.0 * sign, -6.0),
                point(x + 5.0 * sign, 0.0),
                point(x - 4.0 * sign, 6.0),
            ],
            color,
            Stroke::NONE,
        )
    };
    match icon {
        TransportIcon::Play => {
            painter.add(triangle(1.0, 1.0));
        }
        TransportIcon::Pause => {
            for x in [-3.0, 3.0] {
                painter.line_segment([point(x, -5.0), point(x, 5.0)], Stroke::new(2.5_f32, color));
            }
        }
        TransportIcon::Previous | TransportIcon::Next => {
            let sign = if matches!(icon, TransportIcon::Previous) {
                -1.0
            } else {
                1.0
            };
            painter.add(triangle(-2.0 * sign, sign));
            let x = 6.0 * sign;
            painter.line_segment([point(x, -5.0), point(x, 5.0)], Stroke::new(1.5_f32, color));
        }
    }
    response.on_hover_text(label).clicked()
}
