use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use crate::ui::theme::*;
use crate::ui::timeline::AbDragMode;
use crate::utils::timecode::format_timecode;

pub struct WaveformAction {
    pub seek_to: Option<f64>,
    pub update_loop_range: Option<(Option<f64>, Option<f64>)>,
}

pub fn render_waveform(
    ui: &mut Ui,
    waveform_data: &[f32],
    current_pos: f64,
    duration: f64,
    loop_start: Option<f64>,
    loop_end: Option<f64>,
    height: f32,
) -> WaveformAction {
    let mut action = WaveformAction {
        seek_to: None,
        update_loop_range: None,
    };

    let desired_size = Vec2::new(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    // Background
    painter.rect_filled(rect, 4.0, MONOKAI_PANEL);

    let drag_id = ui.id().with("waveform_ab_drag_mode");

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
                    let cur_t = ratio * duration;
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
                    let cur_t = ratio * duration;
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
                    let delta_t = (delta_x / rect.width()) as f64 * duration;
                    let seg_len = (initial_end - initial_start).max(0.05);
                    let max_start = (duration - seg_len).max(0.0);
                    let new_s = (initial_start + delta_t).clamp(0.0, max_start);
                    let new_e = (new_s + seg_len).min(duration);
                    action.update_loop_range = Some((Some(new_s), Some(new_e)));
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grabbing);
                }
                AbDragMode::Seek | AbDragMode::None => {
                    if duration > 0.0 {
                        let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        action.seek_to = Some(ratio * duration);
                    }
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
            if !near_a && !near_b && duration > 0.0 {
                let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                action.seek_to = Some(ratio * duration);
            }
        }
    }

    if waveform_data.is_empty() || duration <= 0.0 {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "No audio waveform available",
            egui::FontId::proportional(12.0),
            MONOKAI_MUTED,
        );
        return action;
    }

    let progress = (current_pos / duration).clamp(0.0, 1.0) as f32;
    let played_x = rect.left() + progress * rect.width();

    // Symmetrical Mirrored Waveform
    let played_color = MONOKAI_GREEN; // Monokai Green #A6E22E
    let unplayed_color = MONOKAI_MUTED; // Monokai Muted Olive #75715E
    let center_y = rect.center().y;
    let max_half_h = (rect.height() / 2.0) - 4.0;

    let target_bars = (rect.width() as usize).clamp(100, 1200);
    let (rendered_peaks, bar_count): (Vec<f32>, usize) = if waveform_data.len() > target_bars {
        let chunk_size = (waveform_data.len() + target_bars - 1) / target_bars;
        let mut downsampled = Vec::with_capacity(target_bars);
        for chunk in waveform_data.chunks(chunk_size) {
            let max_val = chunk.iter().copied().fold(0.0f32, f32::max);
            downsampled.push(max_val);
        }
        let len = downsampled.len();
        (downsampled, len)
    } else {
        (waveform_data.to_vec(), waveform_data.len())
    };

    let bar_width = (rect.width() / bar_count as f32).max(1.0);

    for (i, &peak) in rendered_peaks.iter().enumerate() {
        let x = rect.left() + (i as f32 / bar_count as f32) * rect.width();
        let color = if x <= played_x { played_color } else { unplayed_color };
        let h = (peak * max_half_h).max(1.0);

        painter.line_segment(
            [Pos2::new(x, center_y - h), Pos2::new(x, center_y + h)],
            Stroke::new(bar_width.min(2.0), color),
        );
    }

    // A-B Loop highlight and Badges
    if duration > 0.0 {
        if let (Some(start), Some(end)) = (loop_start, loop_end) {
            if end > start {
                let start_x = rect.left() + ((start / duration).clamp(0.0, 1.0) as f32 * rect.width());
                let end_x = rect.left() + ((end / duration).clamp(0.0, 1.0) as f32 * rect.width());
                let loop_rect = Rect::from_min_max(
                    Pos2::new(start_x, rect.top()),
                    Pos2::new(end_x, rect.bottom()),
                );
                painter.rect_filled(loop_rect, 0.0, Color32::from_rgba_unmultiplied(230, 219, 116, 45));
                painter.line_segment([Pos2::new(start_x, rect.top()), Pos2::new(start_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_YELLOW));
                painter.line_segment([Pos2::new(end_x, rect.top()), Pos2::new(end_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_YELLOW));

                // Mark In "A" Badge
                let badge_a_rect = Rect::from_min_size(Pos2::new(start_x - 11.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
                painter.rect_filled(badge_a_rect, 2.0, MONOKAI_YELLOW);
                painter.text(badge_a_rect.center(), egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(8.5), MONOKAI_BG);

                // Mark Out "B" Badge
                let badge_b_rect = Rect::from_min_size(Pos2::new(end_x + 1.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
                painter.rect_filled(badge_b_rect, 2.0, MONOKAI_YELLOW);
                painter.text(badge_b_rect.center(), egui::Align2::CENTER_CENTER, "B", egui::FontId::proportional(8.5), MONOKAI_BG);
            }
        } else if let Some(start) = loop_start {
            let start_x = rect.left() + ((start / duration).clamp(0.0, 1.0) as f32 * rect.width());
            painter.line_segment([Pos2::new(start_x, rect.top()), Pos2::new(start_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_YELLOW));
            let badge_a_rect = Rect::from_min_size(Pos2::new(start_x - 11.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
            painter.rect_filled(badge_a_rect, 2.0, MONOKAI_YELLOW);
            painter.text(badge_a_rect.center(), egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(8.5), MONOKAI_BG);
        } else if let Some(end) = loop_end {
            let end_x = rect.left() + ((end / duration).clamp(0.0, 1.0) as f32 * rect.width());
            painter.line_segment([Pos2::new(end_x, rect.top()), Pos2::new(end_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_YELLOW));
            let badge_b_rect = Rect::from_min_size(Pos2::new(end_x + 1.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
            painter.rect_filled(badge_b_rect, 2.0, MONOKAI_YELLOW);
            painter.text(badge_b_rect.center(), egui::Align2::CENTER_CENTER, "B", egui::FontId::proportional(8.5), MONOKAI_BG);
        }
    }

    // Playhead guide line + indicator
    painter.line_segment(
        [Pos2::new(played_x, rect.top()), Pos2::new(played_x, rect.bottom())],
        Stroke::new(2.0f32, Color32::WHITE),
    );
    painter.circle_filled(Pos2::new(played_x, rect.top() + 4.0), 4.0, Color32::WHITE);
    painter.circle_filled(Pos2::new(played_x, rect.bottom() - 4.0), 4.0, Color32::WHITE);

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
                        let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        let hover_time = hover_ratio as f64 * duration;
                        painter.line_segment(
                            [Pos2::new(pos.x, rect.top()), Pos2::new(pos.x, rect.bottom())],
                            Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                        );
                        let tc_text = format!("Seek: {}", format_timecode(hover_time));
                        response.clone().on_hover_text_at_pointer(tc_text);
                    }
                }
                (Some(sx), None) => {
                    if is_near_a(pos.x, sx) {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                        response.clone().on_hover_text_at_pointer(format!("Loop In (A): {} - Kéo để điều chỉnh mốc A", format_timecode(loop_start.unwrap())));
                    } else {
                        let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        let hover_time = hover_ratio as f64 * duration;
                        painter.line_segment(
                            [Pos2::new(pos.x, rect.top()), Pos2::new(pos.x, rect.bottom())],
                            Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                        );
                        let tc_text = format!("Seek: {}", format_timecode(hover_time));
                        response.clone().on_hover_text_at_pointer(tc_text);
                    }
                }
                (None, Some(ex)) => {
                    if is_near_b(pos.x, ex) {
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                        response.clone().on_hover_text_at_pointer(format!("Loop Out (B): {} - Kéo để điều chỉnh mốc B", format_timecode(loop_end.unwrap())));
                    } else {
                        let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                        let hover_time = hover_ratio as f64 * duration;
                        painter.line_segment(
                            [Pos2::new(pos.x, rect.top()), Pos2::new(pos.x, rect.bottom())],
                            Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                        );
                        let tc_text = format!("Seek: {}", format_timecode(hover_time));
                        response.clone().on_hover_text_at_pointer(tc_text);
                    }
                }
                _ => {
                    let hover_ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
                    let hover_time = hover_ratio as f64 * duration;
                    painter.line_segment(
                        [Pos2::new(pos.x, rect.top()), Pos2::new(pos.x, rect.bottom())],
                        Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
                    );
                    let tc_text = format!("Seek: {}", format_timecode(hover_time));
                    response.clone().on_hover_text_at_pointer(tc_text);
                }
            }
        }
    }

    action
}
