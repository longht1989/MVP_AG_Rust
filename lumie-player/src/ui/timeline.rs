use egui::{Color32, Pos2, Rect, RichText, Sense, Slider, Stroke, Ui, Vec2};
use crate::services::playback_coord::LoopMode;
use crate::utils::timecode::{calculate_frame, calculate_total_frames, format_timecode};

pub struct TimelineAction {
    pub seek_to: Option<f64>,
    pub toggle_play: bool,
    pub step_forward: bool,
    pub step_backward: bool,
    pub toggle_loop_mode: bool,
    pub toggle_mute: bool,
    pub set_speed: Option<f64>,
    pub open_jump_dialog: bool,
}

pub fn render_timeline(
    ui: &mut Ui,
    position: f64,
    duration: f64,
    fps: f64,
    is_playing: bool,
    is_muted: bool,
    volume: &mut f64,
    speed: f64,
    loop_mode: LoopMode,
    loop_start: Option<f64>,
    loop_end: Option<f64>,
    time_format: &str,
) -> TimelineAction {
    let mut action = TimelineAction {
        seek_to: None,
        toggle_play: false,
        step_forward: false,
        step_backward: false,
        toggle_loop_mode: false,
        toggle_mute: false,
        set_speed: None,
        open_jump_dialog: false,
    };

    ui.vertical(|ui| {
        // --- Row 1: Edge-to-Edge Custom Timeline Canvas with Floating Timecode & Time Ticks ---
        let total_dur = duration.max(0.001);
        let progress = (position / total_dur).clamp(0.0, 1.0) as f32;

        let desired_size = Vec2::new(ui.available_width(), 34.0);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
        let painter = ui.painter_at(rect);

        // Click / Drag seeking anywhere along the full length
        if response.clicked() || response.dragged() {
            if let Some(pos) = response.interact_pointer_pos() {
                let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                action.seek_to = Some(ratio * total_dur);
            }
        }

        let track_y = rect.top() + 18.0;
        let track_h = 6.0;
        let track_rect = Rect::from_min_size(Pos2::new(rect.left(), track_y), Vec2::new(rect.width(), track_h));

        // Time ticks ruler (upper section)
        let num_ticks = 20;
        for i in 0..=num_ticks {
            let tick_x = rect.left() + (i as f32 / num_ticks as f32) * rect.width();
            let is_major = i % 5 == 0;
            let tick_h = if is_major { 8.0 } else { 4.0 };
            let tick_color = if is_major {
                Color32::from_rgb(110, 110, 125)
            } else {
                Color32::from_rgb(55, 55, 65)
            };
            painter.line_segment(
                [Pos2::new(tick_x, track_y - 2.0 - tick_h), Pos2::new(tick_x, track_y - 2.0)],
                Stroke::new(1.0_f32, tick_color),
            );
        }

        // Background Track (unplayed)
        painter.rect_filled(track_rect, 3.0, Color32::from_rgb(28, 28, 34));

        // A-B Loop highlight region
        if let (Some(start), Some(end)) = (loop_start, loop_end) {
            if end > start && duration > 0.0 {
                let start_x = rect.left() + ((start / duration).clamp(0.0, 1.0) as f32 * rect.width());
                let end_x = rect.left() + ((end / duration).clamp(0.0, 1.0) as f32 * rect.width());
                let loop_rect = Rect::from_min_max(
                    Pos2::new(start_x, track_y - 1.0),
                    Pos2::new(end_x, track_y + track_h + 1.0),
                );
                painter.rect_filled(loop_rect, 2.0, Color32::from_rgba_unmultiplied(234, 179, 8, 80));
                painter.line_segment([Pos2::new(start_x, track_y - 3.0), Pos2::new(start_x, track_y + track_h + 3.0)], Stroke::new(2.0_f32, Color32::from_rgb(234, 179, 8)));
                painter.line_segment([Pos2::new(end_x, track_y - 3.0), Pos2::new(end_x, track_y + track_h + 3.0)], Stroke::new(2.0_f32, Color32::from_rgb(234, 179, 8)));
            }
        }

        // Progress Track (played)
        let played_width = progress * rect.width();
        if played_width > 0.0 {
            let played_rect = Rect::from_min_size(Pos2::new(rect.left(), track_y), Vec2::new(played_width, track_h));
            painter.rect_filled(played_rect, 3.0, Color32::from_rgb(56, 189, 248));
        }

        // Playhead position
        let played_x = rect.left() + played_width;

        // Playhead indicator
        painter.line_segment(
            [Pos2::new(played_x, track_y - 4.0), Pos2::new(played_x, track_y + track_h + 4.0)],
            Stroke::new(2.0_f32, Color32::WHITE),
        );
        painter.circle_filled(Pos2::new(played_x, track_y + track_h / 2.0), 5.0, Color32::WHITE);
        painter.circle_filled(Pos2::new(played_x, track_y + track_h / 2.0), 3.0, Color32::from_rgb(56, 189, 248));

        // Floating Current Time Badge (above the playhead)
        let curr_time_str = if time_format == "Frames" {
            let f = calculate_frame(position, fps);
            format!("F:{}", f)
        } else {
            format_timecode(position)
        };

        let badge_w = 78.0;
        let badge_h = 15.0;
        let badge_center_x = played_x.clamp(rect.left() + badge_w / 2.0, rect.right() - badge_w / 2.0);
        let badge_rect = Rect::from_center_size(Pos2::new(badge_center_x, rect.top() + 8.0), Vec2::new(badge_w, badge_h));

        painter.rect_filled(badge_rect, 3.0, Color32::from_rgba_unmultiplied(12, 12, 16, 230));
        painter.rect_stroke(badge_rect, 3.0, Stroke::new(1.0_f32, Color32::from_rgb(56, 189, 248)), egui::StrokeKind::Outside);
        painter.text(
            badge_rect.center(),
            egui::Align2::CENTER_CENTER,
            curr_time_str,
            egui::FontId::monospace(10.5),
            Color32::from_rgb(56, 189, 248),
        );

        // Hover Timecode Preview Tooltip
        if let Some(hover_pos) = response.hover_pos() {
            let hover_ratio = ((hover_pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
            let hover_time = hover_ratio * total_dur;
            painter.line_segment(
                [Pos2::new(hover_pos.x, track_y - 2.0), Pos2::new(hover_pos.x, track_y + track_h + 2.0)],
                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
            );
            response.clone().on_hover_text_at_pointer(format!("Seek: {}", format_timecode(hover_time)));
        }

        ui.add_space(2.0);

        // --- Row 2: Control buttons, Timecode Display, Audio VU Meter ---
        ui.horizontal(|ui| {
            // Play / Pause (Monochrome NLE glyphs)
            let play_glyph = if is_playing { "⏸" } else { "▶" };
            if ui.button(RichText::new(play_glyph).size(15.0).strong()).clicked() {
                action.toggle_play = true;
            }

            // Frame backward / forward
            if ui.button(RichText::new("⏮ 1F").size(11.5)).on_hover_text("Step 1 Frame Backward [←]").clicked() {
                action.step_backward = true;
            }
            if ui.button(RichText::new("1F ⏭").size(11.5)).on_hover_text("Step 1 Frame Forward [→]").clicked() {
                action.step_forward = true;
            }

            ui.separator();

            // Total Timecode / Frame display button
            let curr_frame = calculate_frame(position, fps);
            let tot_frames = calculate_total_frames(duration, fps);

            let display_text = if time_format == "Frames" {
                if tot_frames > 0 {
                    format!("Frame: {} / {}", curr_frame, tot_frames)
                } else {
                    format!("Frame: {}", curr_frame)
                }
            } else {
                format!("{} / {}", format_timecode(position), format_timecode(duration))
            };

            if ui.button(RichText::new(display_text).monospace().strong())
                .on_hover_text("Click to Jump to Timecode / Frame [Ctrl+G]")
                .clicked()
            {
                action.open_jump_dialog = true;
            }

            // Loop mode button (Monochrome icon)
            let (loop_icon, loop_label) = match loop_mode {
                LoopMode::Once => ("⤿", "Once"),
                LoopMode::Loop => ("🔁", "Loop"),
            };
            if ui.button(RichText::new(format!("{} {}", loop_icon, loop_label)).size(11.5))
                .on_hover_text("Toggle Loop Mode [Ctrl+L]")
                .clicked()
            {
                action.toggle_loop_mode = true;
            }

            // A-B loop status text
            if let (Some(s), Some(e)) = (loop_start, loop_end) {
                ui.label(RichText::new(format!("[{:.2}s → {:.2}s]", s, e)).color(Color32::from_rgb(234, 179, 8)).monospace().size(11.0));
            }

            // Right-aligned controls: Audio Volume, VU Meter, Speed
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Playback speed buttons
                for &spd in &[4.0, 2.0, 1.0, 0.5] {
                    let is_active = (speed - spd).abs() < 0.05;
                    let text = format!("{}x", spd);
                    let rich = if is_active {
                        RichText::new(text).strong().color(Color32::from_rgb(56, 189, 248))
                    } else {
                        RichText::new(text)
                    };
                    if ui.selectable_label(is_active, rich).clicked() {
                        action.set_speed = Some(spd);
                    }
                }

                ui.separator();

                // Volume slider
                let vol_slider = Slider::new(volume, 0.0..=100.0)
                    .show_value(false)
                    .text("");
                ui.add_sized([65.0, 14.0], vol_slider);

                // --- Stereo Audio VU Meter ---
                let vu_size = Vec2::new(12.0, 16.0);
                let (vu_rect, _) = ui.allocate_exact_size(vu_size, Sense::hover());
                let vu_painter = ui.painter_at(vu_rect);

                // Background
                vu_painter.rect_filled(vu_rect, 1.0, Color32::from_rgb(20, 20, 24));

                let (lvl_l, lvl_r) = if is_playing && !is_muted && *volume > 0.0 {
                    let base = (*volume as f32 / 100.0).clamp(0.0, 1.0);
                    // Organic slight oscillation for realistic audio meter feedback
                    let t = ui.input(|i| i.time) as f32;
                    let mod_l = ((t * 8.0).sin() * 0.15 + (t * 19.0).cos() * 0.1).clamp(-0.2, 0.2);
                    let mod_r = ((t * 9.0).cos() * 0.15 + (t * 17.0).sin() * 0.1).clamp(-0.2, 0.2);
                    ((base + mod_l).clamp(0.08, 1.0), (base + mod_r).clamp(0.08, 1.0))
                } else {
                    (0.0, 0.0)
                };

                let bar_w = 4.0;
                // Channel Left bar
                let h_l = lvl_l * vu_rect.height();
                let rect_l = Rect::from_min_max(
                    Pos2::new(vu_rect.left() + 1.0, vu_rect.bottom() - h_l),
                    Pos2::new(vu_rect.left() + 1.0 + bar_w, vu_rect.bottom()),
                );
                let col_l = if lvl_l > 0.85 { Color32::from_rgb(239, 68, 68) } else if lvl_l > 0.65 { Color32::from_rgb(234, 179, 8) } else { Color32::from_rgb(34, 197, 94) };
                vu_painter.rect_filled(rect_l, 1.0, col_l);

                // Channel Right bar
                let h_r = lvl_r * vu_rect.height();
                let rect_r = Rect::from_min_max(
                    Pos2::new(vu_rect.left() + 6.0, vu_rect.bottom() - h_r),
                    Pos2::new(vu_rect.left() + 6.0 + bar_w, vu_rect.bottom()),
                );
                let col_r = if lvl_r > 0.85 { Color32::from_rgb(239, 68, 68) } else if lvl_r > 0.65 { Color32::from_rgb(234, 179, 8) } else { Color32::from_rgb(34, 197, 94) };
                vu_painter.rect_filled(rect_r, 1.0, col_r);

                // Mute / Unmute Button (Monochrome symbol)
                let mute_symbol = if is_muted || *volume <= 0.0 { "🔇" } else { "🔊" };
                if ui.button(mute_symbol).on_hover_text("Mute / Unmute [M]").clicked() {
                    action.toggle_mute = true;
                }
            });
        });
    });

    action
}
