use egui::{Color32, Pos2, Rect, RichText, Sense, Slider, Stroke, Ui, Vec2};
use crate::services::playback_coord::LoopMode;
use crate::ui::theme::*;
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
    pub update_loop_range: Option<(Option<f64>, Option<f64>)>,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum AbDragMode {
    None,
    EdgeA,
    EdgeB,
    Segment {
        initial_start: f64,
        initial_end: f64,
        start_pointer_x: f32,
    },
    Seek,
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
        update_loop_range: None,
    };

    ui.vertical(|ui| {
        // --- Row 1: Edge-to-Edge Custom Timeline Canvas with Floating Timecode & Time Ticks ---
        let total_dur = duration.max(0.001);
        let progress = (position / total_dur).clamp(0.0, 1.0) as f32;

        let desired_size = Vec2::new(ui.available_width(), 34.0);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
        let painter = ui.painter_at(rect);

        let drag_id = ui.id().with("timeline_ab_drag_mode");

        let (start_x_opt, end_x_opt) = if duration > 0.0 {
            (
                loop_start.map(|s| rect.left() + ((s / duration).clamp(0.0, 1.0) as f32 * rect.width())),
                loop_end.map(|e| rect.left() + ((e / duration).clamp(0.0, 1.0) as f32 * rect.width())),
            )
        } else {
            (None, None)
        };

        let is_near_a = |px: f32, sx: f32| -> bool {
            (px - sx).abs() <= 14.0 || (px >= sx - 13.0 && px <= sx + 8.0)
        };
        let is_near_b = |px: f32, ex: f32| -> bool {
            (px - ex).abs() <= 14.0 || (px >= ex - 8.0 && px <= ex + 13.0)
        };

        // 1. Detect drag start using press_origin (the exact coordinates where mouse was pressed)
        if response.drag_started() {
            let origin_pos = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
            if let Some(pos) = origin_pos {
                let mode = match (start_x_opt, end_x_opt) {
                    (Some(sx), Some(ex)) => {
                        let near_a = is_near_a(pos.x, sx);
                        let near_b = is_near_b(pos.x, ex);
                        if near_a && near_b {
                            if pos.x < (sx + ex) / 2.0 {
                                AbDragMode::EdgeA
                            } else {
                                AbDragMode::EdgeB
                            }
                        } else if near_a {
                            AbDragMode::EdgeA
                        } else if near_b {
                            AbDragMode::EdgeB
                        } else if pos.x > sx && pos.x < ex {
                            AbDragMode::Segment {
                                initial_start: loop_start.unwrap(),
                                initial_end: loop_end.unwrap(),
                                start_pointer_x: pos.x,
                            }
                        } else {
                            AbDragMode::Seek
                        }
                    }
                    (Some(sx), None) => {
                        if is_near_a(pos.x, sx) {
                            AbDragMode::EdgeA
                        } else {
                            AbDragMode::Seek
                        }
                    }
                    (None, Some(ex)) => {
                        if is_near_b(pos.x, ex) {
                            AbDragMode::EdgeB
                        } else {
                            AbDragMode::Seek
                        }
                    }
                    _ => AbDragMode::Seek,
                };
                ui.data_mut(|d| d.insert_temp(drag_id, mode));
            }
        }

        // 2. Handle active dragging with Live Swap
        if response.dragged() {
            let mode = ui.data_mut(|d| d.get_temp::<AbDragMode>(drag_id)).unwrap_or(AbDragMode::Seek);
            if let Some(pos) = response.interact_pointer_pos() {
                match mode {
                    AbDragMode::EdgeA => {
                        let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        let cur_t = ratio * total_dur;
                        if let Some(e) = loop_end {
                            if cur_t > e {
                                // Live Swap: dragged A past B, so swap roles!
                                action.update_loop_range = Some((Some(e), Some(cur_t)));
                                ui.data_mut(|d| d.insert_temp(drag_id, AbDragMode::EdgeB));
                            } else {
                                action.update_loop_range = Some((Some(cur_t), Some(e)));
                            }
                        } else {
                            action.update_loop_range = Some((Some(cur_t), None));
                        }
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                    }
                    AbDragMode::EdgeB => {
                        let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        let cur_t = ratio * total_dur;
                        if let Some(s) = loop_start {
                            if cur_t < s {
                                // Live Swap: dragged B before A, so swap roles!
                                action.update_loop_range = Some((Some(cur_t), Some(s)));
                                ui.data_mut(|d| d.insert_temp(drag_id, AbDragMode::EdgeA));
                            } else {
                                action.update_loop_range = Some((Some(s), Some(cur_t)));
                            }
                        } else {
                            action.update_loop_range = Some((None, Some(cur_t)));
                        }
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                    }
                    AbDragMode::Segment { initial_start, initial_end, start_pointer_x } => {
                        let delta_x = pos.x - start_pointer_x;
                        let delta_t = (delta_x / rect.width()) as f64 * total_dur;
                        let seg_len = (initial_end - initial_start).max(0.05);
                        let max_start = (total_dur - seg_len).max(0.0);
                        let new_s = (initial_start + delta_t).clamp(0.0, max_start);
                        let new_e = (new_s + seg_len).min(total_dur);
                        action.update_loop_range = Some((Some(new_s), Some(new_e)));
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grabbing);
                    }
                    AbDragMode::Seek | AbDragMode::None => {
                        let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        action.seek_to = Some(ratio * total_dur);
                    }
                }
            }
        }

        // 3. Clear drag state on stop
        if response.drag_stopped() {
            ui.data_mut(|d| d.remove::<AbDragMode>(drag_id));
        }

        // 4. Handle clicks
        if response.clicked() {
            let origin_pos = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
            if let Some(pos) = origin_pos {
                let near_a = start_x_opt.map_or(false, |sx| is_near_a(pos.x, sx));
                let near_b = end_x_opt.map_or(false, |ex| is_near_b(pos.x, ex));
                if !near_a && !near_b {
                    let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                    action.seek_to = Some(ratio * total_dur);
                }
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
                MONOKAI_MUTED
            } else {
                MONOKAI_BORDER
            };
            painter.line_segment(
                [Pos2::new(tick_x, track_y - 2.0 - tick_h), Pos2::new(tick_x, track_y - 2.0)],
                Stroke::new(1.0_f32, tick_color),
            );
        }

        // Background Track (unplayed)
        painter.rect_filled(track_rect, 3.0, MONOKAI_HIGHLIGHT);

        // Progress Track (played)
        let played_width = progress * rect.width();
        if played_width > 0.0 {
            let played_rect = Rect::from_min_size(Pos2::new(rect.left(), track_y), Vec2::new(played_width, track_h));
            painter.rect_filled(played_rect, 3.0, MONOKAI_CYAN);
        }

        // --- Prominent Mark A-B Loop Range & Markers (Drawn on top of progress track) ---
        if duration > 0.0 {
            if let (Some(start), Some(end)) = (loop_start, loop_end) {
                if end > start {
                    let start_x = rect.left() + ((start / duration).clamp(0.0, 1.0) as f32 * rect.width());
                    let end_x = rect.left() + ((end / duration).clamp(0.0, 1.0) as f32 * rect.width());

                    // Golden luminous highlight band spanning full track height plus extra thickness
                    let loop_rect = Rect::from_min_max(
                        Pos2::new(start_x, track_y - 2.0),
                        Pos2::new(end_x, track_y + track_h + 2.0),
                    );
                    painter.rect_filled(loop_rect, 2.0, Color32::from_rgba_unmultiplied(230, 219, 116, 110));

                    // Top & bottom bounding lines for the active loop region
                    painter.line_segment([Pos2::new(start_x, track_y - 2.0), Pos2::new(end_x, track_y - 2.0)], Stroke::new(1.5_f32, MONOKAI_YELLOW));
                    painter.line_segment([Pos2::new(start_x, track_y + track_h + 2.0), Pos2::new(end_x, track_y + track_h + 2.0)], Stroke::new(1.5_f32, MONOKAI_YELLOW));

                    // Mark In (A) vertical bracket and flag
                    let mark_a_top = track_y - 8.0;
                    let mark_a_bot = track_y + track_h + 6.0;
                    painter.line_segment([Pos2::new(start_x, mark_a_top), Pos2::new(start_x, mark_a_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                    painter.line_segment([Pos2::new(start_x, mark_a_top), Pos2::new(start_x + 5.0, mark_a_top)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                    painter.line_segment([Pos2::new(start_x, mark_a_bot), Pos2::new(start_x + 5.0, mark_a_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));

                    // Mark In "A" Badge
                    let badge_a_rect = Rect::from_min_size(Pos2::new(start_x - 11.0, mark_a_top - 1.0), Vec2::new(10.0, 11.0));
                    painter.rect_filled(badge_a_rect, 2.0, MONOKAI_YELLOW);
                    painter.text(badge_a_rect.center(), egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(8.5), MONOKAI_BG);

                    // Mark Out (B) vertical bracket and flag
                    let mark_b_top = track_y - 8.0;
                    let mark_b_bot = track_y + track_h + 6.0;
                    painter.line_segment([Pos2::new(end_x, mark_b_top), Pos2::new(end_x, mark_b_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                    painter.line_segment([Pos2::new(end_x, mark_b_top), Pos2::new(end_x - 5.0, mark_b_top)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                    painter.line_segment([Pos2::new(end_x, mark_b_bot), Pos2::new(end_x - 5.0, mark_b_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));

                    // Mark Out "B" Badge
                    let badge_b_rect = Rect::from_min_size(Pos2::new(end_x + 1.0, mark_b_top - 1.0), Vec2::new(10.0, 11.0));
                    painter.rect_filled(badge_b_rect, 2.0, MONOKAI_YELLOW);
                    painter.text(badge_b_rect.center(), egui::Align2::CENTER_CENTER, "B", egui::FontId::proportional(8.5), MONOKAI_BG);
                }
            } else if let Some(start) = loop_start {
                let start_x = rect.left() + ((start / duration).clamp(0.0, 1.0) as f32 * rect.width());
                let mark_a_top = track_y - 8.0;
                let mark_a_bot = track_y + track_h + 6.0;
                painter.line_segment([Pos2::new(start_x, mark_a_top), Pos2::new(start_x, mark_a_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                painter.line_segment([Pos2::new(start_x, mark_a_top), Pos2::new(start_x + 5.0, mark_a_top)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                painter.line_segment([Pos2::new(start_x, mark_a_bot), Pos2::new(start_x + 5.0, mark_a_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));

                let badge_a_rect = Rect::from_min_size(Pos2::new(start_x - 11.0, mark_a_top - 1.0), Vec2::new(10.0, 11.0));
                painter.rect_filled(badge_a_rect, 2.0, MONOKAI_YELLOW);
                painter.text(badge_a_rect.center(), egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(8.5), MONOKAI_BG);
            } else if let Some(end) = loop_end {
                let end_x = rect.left() + ((end / duration).clamp(0.0, 1.0) as f32 * rect.width());
                let mark_b_top = track_y - 8.0;
                let mark_b_bot = track_y + track_h + 6.0;
                painter.line_segment([Pos2::new(end_x, mark_b_top), Pos2::new(end_x, mark_b_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                painter.line_segment([Pos2::new(end_x, mark_b_top), Pos2::new(end_x - 5.0, mark_b_top)], Stroke::new(2.5_f32, MONOKAI_YELLOW));
                painter.line_segment([Pos2::new(end_x, mark_b_bot), Pos2::new(end_x - 5.0, mark_b_bot)], Stroke::new(2.5_f32, MONOKAI_YELLOW));

                let badge_b_rect = Rect::from_min_size(Pos2::new(end_x + 1.0, mark_b_top - 1.0), Vec2::new(10.0, 11.0));
                painter.rect_filled(badge_b_rect, 2.0, MONOKAI_YELLOW);
                painter.text(badge_b_rect.center(), egui::Align2::CENTER_CENTER, "B", egui::FontId::proportional(8.5), MONOKAI_BG);
            }
        }

        // Playhead position
        let played_x = rect.left() + played_width;

        // Playhead indicator
        painter.line_segment(
            [Pos2::new(played_x, track_y - 4.0), Pos2::new(played_x, track_y + track_h + 4.0)],
            Stroke::new(2.0_f32, Color32::WHITE),
        );
        painter.circle_filled(Pos2::new(played_x, track_y + track_h / 2.0), 5.0, Color32::WHITE);
        painter.circle_filled(Pos2::new(played_x, track_y + track_h / 2.0), 3.0, MONOKAI_CYAN);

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

        painter.rect_filled(badge_rect, 3.0, Color32::from_rgba_unmultiplied(39, 40, 34, 240));
        painter.rect_stroke(badge_rect, 3.0, Stroke::new(1.0_f32, MONOKAI_CYAN), egui::StrokeKind::Outside);
        painter.text(
            badge_rect.center(),
            egui::Align2::CENTER_CENTER,
            curr_time_str,
            egui::FontId::monospace(10.5),
            MONOKAI_CYAN,
        );

        // Hover Cursor & Timecode Preview Tooltip
        if response.hovered() && !response.dragged() {
            if let Some(pos) = response.hover_pos() {
                match (start_x_opt, end_x_opt) {
                    (Some(sx), Some(ex)) => {
                        let near_a = is_near_a(pos.x, sx);
                        let near_b = is_near_b(pos.x, ex);
                        if near_a {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                            response.clone().on_hover_text_at_pointer(format!("Loop In (A): {} - Kéo để điều chỉnh mốc A", format_timecode(loop_start.unwrap())));
                        } else if near_b {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                            response.clone().on_hover_text_at_pointer(format!("Loop Out (B): {} - Kéo để điều chỉnh mốc B", format_timecode(loop_end.unwrap())));
                        } else if pos.x > sx && pos.x < ex {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grab);
                            let seg_len = loop_end.unwrap() - loop_start.unwrap();
                            response.clone().on_hover_text_at_pointer(format!("Vùng lặp A-B: {:.2}s - Kéo để di chuyển cả đoạn", seg_len));
                        } else {
                            let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                            let hover_time = hover_ratio * total_dur;
                            painter.line_segment(
                                [Pos2::new(pos.x, track_y - 2.0), Pos2::new(pos.x, track_y + track_h + 2.0)],
                                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                            );
                            response.clone().on_hover_text_at_pointer(format!("Seek: {}", format_timecode(hover_time)));
                        }
                    }
                    (Some(sx), None) => {
                        if is_near_a(pos.x, sx) {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                            response.clone().on_hover_text_at_pointer(format!("Loop In (A): {} - Kéo để điều chỉnh mốc A", format_timecode(loop_start.unwrap())));
                        } else {
                            let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                            let hover_time = hover_ratio * total_dur;
                            painter.line_segment(
                                [Pos2::new(pos.x, track_y - 2.0), Pos2::new(pos.x, track_y + track_h + 2.0)],
                                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                            );
                            response.clone().on_hover_text_at_pointer(format!("Seek: {}", format_timecode(hover_time)));
                        }
                    }
                    (None, Some(ex)) => {
                        if is_near_b(pos.x, ex) {
                            ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                            response.clone().on_hover_text_at_pointer(format!("Loop Out (B): {} - Kéo để điều chỉnh mốc B", format_timecode(loop_end.unwrap())));
                        } else {
                            let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                            let hover_time = hover_ratio * total_dur;
                            painter.line_segment(
                                [Pos2::new(pos.x, track_y - 2.0), Pos2::new(pos.x, track_y + track_h + 2.0)],
                                Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                            );
                            response.clone().on_hover_text_at_pointer(format!("Seek: {}", format_timecode(hover_time)));
                        }
                    }
                    _ => {
                        let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        let hover_time = hover_ratio * total_dur;
                        painter.line_segment(
                            [Pos2::new(pos.x, track_y - 2.0), Pos2::new(pos.x, track_y + track_h + 2.0)],
                            Stroke::new(1.0_f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                        );
                        response.clone().on_hover_text_at_pointer(format!("Seek: {}", format_timecode(hover_time)));
                    }
                }
            }
        }

        ui.add_space(2.0);

        // --- Row 2: Control buttons, Timecode Display, Audio VU Meter ---
        ui.horizontal(|ui| {
            // Play / Pause (Monochrome NLE glyphs)
            let play_glyph = if is_playing { "⏸" } else { "▶" };
            if ui.button(RichText::new(play_glyph).size(14.0).strong().color(MONOKAI_FG)).clicked() {
                action.toggle_play = true;
            }

            // Frame backward / forward
            if ui.button(RichText::new("⏮ 1F").size(11.5).color(MONOKAI_FG)).on_hover_text("Step 1 Frame Backward [←]").clicked() {
                action.step_backward = true;
            }
            if ui.button(RichText::new("1F ⏭").size(11.5).color(MONOKAI_FG)).on_hover_text("Step 1 Frame Forward [→]").clicked() {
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

            if ui.button(RichText::new(display_text).monospace().strong().color(MONOKAI_FG))
                .on_hover_text("Click to Jump to Timecode / Frame [Ctrl+G]")
                .clicked()
            {
                action.open_jump_dialog = true;
            }

            // Loop mode button
            let loop_label = match loop_mode {
                LoopMode::Once => "Once",
                LoopMode::Loop => "Loop",
            };
            let loop_color = match loop_mode {
                LoopMode::Once => MONOKAI_FG,
                LoopMode::Loop => MONOKAI_GREEN,
            };
            if ui.button(RichText::new(loop_label).strong().color(loop_color).size(11.5))
                .on_hover_text("Toggle Loop Mode [Ctrl+L]")
                .clicked()
            {
                action.toggle_loop_mode = true;
            }

            // A-B loop status text
            if let (Some(s), Some(e)) = (loop_start, loop_end) {
                ui.label(RichText::new(format!("[{:.2}s → {:.2}s]", s, e)).color(MONOKAI_YELLOW).monospace().size(11.0));
            }

            // Right-aligned controls: Audio Volume, VU Meter, Speed
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                // Playback speed buttons
                for &spd in &[4.0, 2.0, 1.0, 0.5] {
                    let is_active = (speed - spd).abs() < 0.05;
                    let text = format!("{}x", spd);
                    let rich = if is_active {
                        RichText::new(text).strong().color(MONOKAI_CYAN)
                    } else {
                        RichText::new(text).color(MONOKAI_FG)
                    };
                    if ui.button(rich).clicked() {
                        action.set_speed = Some(spd);
                    }
                }

                ui.separator();

                // Volume slider with vibrant active trailing fill
                ui.scope(|ui| {
                    ui.visuals_mut().selection.bg_fill = MONOKAI_CYAN;
                    let vol_slider = Slider::new(volume, 0.0..=100.0)
                        .show_value(false)
                        .trailing_fill(true)
                        .text("");
                    ui.add_sized([65.0, 14.0], vol_slider);
                });

                // --- Stereo Audio VU Meter ---
                let vu_size = Vec2::new(12.0, 16.0);
                let (vu_rect, _) = ui.allocate_exact_size(vu_size, Sense::hover());
                let vu_painter = ui.painter_at(vu_rect);

                // Background
                vu_painter.rect_filled(vu_rect, 1.0, MONOKAI_PANEL);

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
                let col_l = if lvl_l > 0.85 { MONOKAI_PINK } else if lvl_l > 0.65 { MONOKAI_YELLOW } else { MONOKAI_GREEN };
                vu_painter.rect_filled(rect_l, 1.0, col_l);

                // Channel Right bar
                let h_r = lvl_r * vu_rect.height();
                let rect_r = Rect::from_min_max(
                    Pos2::new(vu_rect.left() + 6.0, vu_rect.bottom() - h_r),
                    Pos2::new(vu_rect.left() + 6.0 + bar_w, vu_rect.bottom()),
                );
                let col_r = if lvl_r > 0.85 { MONOKAI_PINK } else if lvl_r > 0.65 { MONOKAI_YELLOW } else { MONOKAI_GREEN };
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
