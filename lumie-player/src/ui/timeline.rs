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
    Seek {
        grab_offset_x: f32,
    },
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TimelineHitTarget {
    PlayheadCap,
    CurrentTimeBadge { grab_offset_x: f32 },
    EdgeA,
    EdgeB,
    Segment,
    TrackEmpty,
}

pub fn is_near_loop_edge_a(px: f32, sx: f32) -> bool {
    (px - sx).abs() <= 14.0 || (px >= sx - 13.0 && px <= sx + 8.0)
}

pub fn is_near_loop_edge_b(px: f32, ex: f32) -> bool {
    (px - ex).abs() <= 14.0 || (px >= ex - 8.0 && px <= ex + 13.0)
}

/// Computes the Current Time badge rectangle placed next to the playhead cap (flips left near right edge).
pub fn compute_current_time_badge_rect(played_x: f32, rect: Rect, badge_w: f32, badge_h: f32) -> Rect {
    let gap = 7.0;
    let x = if played_x + gap + badge_w <= rect.right() {
        played_x + gap
    } else {
        (played_x - gap - badge_w).max(rect.left())
    };
    Rect::from_min_size(Pos2::new(x, rect.top() + 1.0), Vec2::new(badge_w, badge_h))
}

/// Resolves pointer hit priority: Playhead Cap & Current Time Badge always take precedence over Loop A-B.
pub fn resolve_timeline_hit_target(
    pos: Pos2,
    played_x: f32,
    badge_rect: Option<Rect>,
    start_x_opt: Option<f32>,
    end_x_opt: Option<f32>,
) -> TimelineHitTarget {
    if (pos.x - played_x).abs() <= 10.0 {
        return TimelineHitTarget::PlayheadCap;
    }
    if let Some(br) = badge_rect {
        if br.contains(pos) {
            return TimelineHitTarget::CurrentTimeBadge {
                grab_offset_x: pos.x - played_x,
            };
        }
    }
    match (start_x_opt, end_x_opt) {
        (Some(sx), Some(ex)) => {
            let near_a = is_near_loop_edge_a(pos.x, sx);
            let near_b = is_near_loop_edge_b(pos.x, ex);
            if near_a && near_b {
                if pos.x < (sx + ex) / 2.0 {
                    TimelineHitTarget::EdgeA
                } else {
                    TimelineHitTarget::EdgeB
                }
            } else if near_a {
                TimelineHitTarget::EdgeA
            } else if near_b {
                TimelineHitTarget::EdgeB
            } else if pos.x > sx && pos.x < ex {
                TimelineHitTarget::Segment
            } else {
                TimelineHitTarget::TrackEmpty
            }
        }
        (Some(sx), None) if is_near_loop_edge_a(pos.x, sx) => TimelineHitTarget::EdgeA,
        (None, Some(ex)) if is_near_loop_edge_b(pos.x, ex) => TimelineHitTarget::EdgeB,
        _ => TimelineHitTarget::TrackEmpty,
    }
}

/// Draws the tapered NLE Playhead Cap in Monokai Cyan connected to the crisp vertical playhead line.
pub fn draw_playhead_cap(
    painter: &egui::Painter,
    played_x: f32,
    cap_top: f32,
    line_bottom: f32,
    cap_color: Color32,
) {
    let half_w = 5.0;
    let body_h = 10.0;
    let tip_h = 5.0;

    // Vertical white guide line dropping from the cap tip
    painter.line_segment(
        [Pos2::new(played_x, cap_top + body_h + tip_h - 1.0), Pos2::new(played_x, line_bottom)],
        Stroke::new(2.0_f32, Color32::WHITE),
    );

    // Tapered shield / pentagon cap
    let pts = vec![
        Pos2::new(played_x - half_w, cap_top + 1.0),
        Pos2::new(played_x + half_w, cap_top + 1.0),
        Pos2::new(played_x + half_w, cap_top + body_h),
        Pos2::new(played_x, cap_top + body_h + tip_h),
        Pos2::new(played_x - half_w, cap_top + body_h),
    ];
    painter.add(egui::Shape::convex_polygon(
        pts,
        cap_color,
        Stroke::new(1.0_f32, MONOKAI_BG),
    ));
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
        // --- Row 1: Edge-to-Edge Custom Timeline Canvas with Floating Playhead Cap & Timecode ---
        let total_dur = duration.max(0.001);
        let progress = (position / total_dur).clamp(0.0, 1.0) as f32;

        let desired_size = Vec2::new(ui.available_width(), 42.0);
        let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
        let painter = ui.painter_at(rect);

        let drag_id = ui.id().with("timeline_ab_drag_mode");
        let played_width = progress * rect.width();
        let played_x = rect.left() + played_width;

        let curr_time_str = if time_format == "Frames" {
            let f = calculate_frame(position, fps);
            format!("[F:{}]", f)
        } else {
            format!("[{}]", format_timecode(position))
        };
        let badge_w = 88.0;
        let badge_h = 16.0;
        let badge_rect = compute_current_time_badge_rect(played_x, rect, badge_w, badge_h);

        let (start_x_opt, end_x_opt) = if duration > 0.0 {
            (
                loop_start.map(|s| rect.left() + ((s / duration).clamp(0.0, 1.0) as f32 * rect.width())),
                loop_end.map(|e| rect.left() + ((e / duration).clamp(0.0, 1.0) as f32 * rect.width())),
            )
        } else {
            (None, None)
        };

        // 1. Detect drag start using press_origin (Playhead & Current Time badge take highest priority)
        if response.drag_started() {
            let origin_pos = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
            if let Some(pos) = origin_pos {
                let mode = match resolve_timeline_hit_target(pos, played_x, Some(badge_rect), start_x_opt, end_x_opt) {
                    TimelineHitTarget::PlayheadCap | TimelineHitTarget::TrackEmpty => {
                        AbDragMode::Seek { grab_offset_x: 0.0 }
                    }
                    TimelineHitTarget::CurrentTimeBadge { grab_offset_x } => {
                        AbDragMode::Seek { grab_offset_x }
                    }
                    TimelineHitTarget::EdgeA => AbDragMode::EdgeA,
                    TimelineHitTarget::EdgeB => AbDragMode::EdgeB,
                    TimelineHitTarget::Segment => AbDragMode::Segment {
                        initial_start: loop_start.unwrap(),
                        initial_end: loop_end.unwrap(),
                        start_pointer_x: pos.x,
                    },
                };
                ui.data_mut(|d| d.insert_temp(drag_id, mode));
            }
        }

        // 2. Handle active dragging with Live Swap
        if response.dragged() {
            let mode = ui.data_mut(|d| d.get_temp::<AbDragMode>(drag_id))
                .unwrap_or(AbDragMode::Seek { grab_offset_x: 0.0 });
            if let Some(pos) = response.interact_pointer_pos() {
                match mode {
                    AbDragMode::EdgeA => {
                        let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        let cur_t = ratio * total_dur;
                        if let Some(e) = loop_end {
                            if cur_t > e {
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
                    AbDragMode::Seek { grab_offset_x } => {
                        let effective_x = pos.x - grab_offset_x;
                        let ratio = ((effective_x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        action.seek_to = Some(ratio * total_dur);
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                    }
                    AbDragMode::None => {}
                }
            }
        }

        // 3. Clear drag state on stop
        if response.drag_stopped() {
            ui.data_mut(|d| d.remove::<AbDragMode>(drag_id));
        }

        // 4. Handle clicks (Playhead priority over A-B handles/segments)
        if response.clicked() {
            let origin_pos = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
            if let Some(pos) = origin_pos {
                match resolve_timeline_hit_target(pos, played_x, Some(badge_rect), start_x_opt, end_x_opt) {
                    TimelineHitTarget::PlayheadCap | TimelineHitTarget::Segment | TimelineHitTarget::TrackEmpty => {
                        let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        action.seek_to = Some(ratio * total_dur);
                    }
                    TimelineHitTarget::CurrentTimeBadge { .. } | TimelineHitTarget::EdgeA | TimelineHitTarget::EdgeB => {}
                }
            }
        }

        let track_y = rect.top() + 26.0;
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

        // Playhead Cap (Monokai Cyan) + Vertical Guide Line + Adjacent Current Time Badge
        draw_playhead_cap(&painter, played_x, rect.top(), rect.bottom() - 2.0, MONOKAI_CYAN);

        painter.rect_filled(badge_rect, 3.0, Color32::from_rgba_unmultiplied(39, 40, 34, 240));
        painter.rect_stroke(badge_rect, 3.0, Stroke::new(1.0_f32, MONOKAI_CYAN), egui::StrokeKind::Outside);
        painter.text(
            badge_rect.center(),
            egui::Align2::CENTER_CENTER,
            &curr_time_str,
            egui::FontId::monospace(10.5),
            MONOKAI_CYAN,
        );

        // Hover Cursor & Timecode Preview Tooltip (Playhead priority over Loop A-B)
        if response.hovered() && !response.dragged() {
            if let Some(pos) = response.hover_pos() {
                match resolve_timeline_hit_target(pos, played_x, Some(badge_rect), start_x_opt, end_x_opt) {
                    TimelineHitTarget::PlayheadCap | TimelineHitTarget::CurrentTimeBadge { .. } => {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                        response.clone().on_hover_text_at_pointer(format!("Current Time: {} - Kéo để tua", curr_time_str));
                    }
                    TimelineHitTarget::EdgeA => {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                        response.clone().on_hover_text_at_pointer(format!("Loop In (A): {} - Kéo để điều chỉnh mốc A", format_timecode(loop_start.unwrap())));
                    }
                    TimelineHitTarget::EdgeB => {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                        response.clone().on_hover_text_at_pointer(format!("Loop Out (B): {} - Kéo để điều chỉnh mốc B", format_timecode(loop_end.unwrap())));
                    }
                    TimelineHitTarget::Segment => {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grab);
                        let seg_len = loop_end.unwrap() - loop_start.unwrap();
                        response.clone().on_hover_text_at_pointer(format!("Vùng lặp A-B: {:.2}s - Kéo để di chuyển cả đoạn", seg_len));
                    }
                    TimelineHitTarget::TrackEmpty => {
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

                ui.add_space(4.0);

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
