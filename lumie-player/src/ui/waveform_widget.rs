use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use crate::ui::theme::*;
use crate::ui::timeline::{
    draw_playhead_cap, resolve_timeline_hit_target, AbDragMode, TimelineHitTarget,
};
use crate::utils::timecode::format_timecode;

pub struct WaveformAction {
    pub rect: Rect,
    pub preview: bool,
    pub seek_to: Option<f64>,
    pub update_loop_range: Option<(Option<f64>, Option<f64>)>,
}

#[derive(Default)]
pub struct WaveformBars {
    target_bars: Option<usize>,
    peaks: Vec<f32>,
}

impl WaveformBars {
    pub fn invalidate(&mut self) {
        self.target_bars = None;
    }

    fn for_width<'a>(&'a mut self, samples: &'a [f32], width: f32) -> &'a [f32] {
        let target_bars = (width as usize).clamp(100, 1200);
        if samples.len() <= target_bars {
            return samples;
        }
        if self.target_bars != Some(target_bars) {
            let chunk_size = samples.len().div_ceil(target_bars);
            self.peaks.clear();
            self.peaks.extend(samples.chunks(chunk_size).map(|chunk| {
                chunk.iter().copied().fold(0.0f32, f32::max)
            }));
            self.target_bars = Some(target_bars);
        }
        &self.peaks
    }
}

#[cfg(test)]
mod tests {
    use super::WaveformBars;

    #[test]
    fn waveform_bars_reuse_width_and_refresh_after_source_change() {
        let mut bars = WaveformBars::default();
        let mut samples = vec![0.0; 400];
        samples[3] = 0.8;
        assert_eq!(bars.for_width(&samples, 100.0)[0], 0.8);
        assert_eq!(bars.for_width(&samples, 100.9).len(), 100);
        assert_eq!(bars.for_width(&samples, 200.0)[1], 0.8);
        assert_eq!(bars.for_width(&samples, 400.0).as_ptr(), samples.as_ptr());
        samples[3] = 0.5;
        bars.invalidate();
        assert_eq!(bars.for_width(&samples, 200.0)[1], 0.5);
    }
}

pub fn render_waveform(
    ui: &mut Ui,
    waveform_data: &[f32],
    bars: &mut WaveformBars,
    current_pos: f64,
    duration: f64,
    loop_start: Option<f64>,
    loop_end: Option<f64>,
    height: f32,
    empty_message: &str,
) -> WaveformAction {
    let mut action = WaveformAction {
        rect: Rect::NOTHING,
        preview: false,
        seek_to: None,
        update_loop_range: None,
    };

    let desired_size = Vec2::new(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
    action.rect = rect;
    let painter = ui.painter_at(rect);

    // Background
    painter.rect_filled(rect, 4.0, MONOKAI_PANEL);

    let drag_id = ui.id().with("waveform_ab_drag_mode");

    let played_x = if duration > 0.0 {
        let progress = (current_pos / duration).clamp(0.0, 1.0) as f32;
        rect.left() + progress * rect.width()
    } else {
        rect.left()
    };

    let (start_x_opt, end_x_opt) = if duration > 0.0 {
        (
            loop_start.map(|s| rect.left() + ((s / duration).clamp(0.0, 1.0) as f32 * rect.width())),
            loop_end.map(|e| rect.left() + ((e / duration).clamp(0.0, 1.0) as f32 * rect.width())),
        )
    } else {
        (None, None)
    };

    // 1. Detect drag start using press_origin (Playhead always takes priority over Loop A-B)
    if response.drag_started() {
        let origin_pos = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
        if let Some(pos) = origin_pos {
            let mode = match resolve_timeline_hit_target(pos, played_x, None, start_x_opt, end_x_opt) {
                TimelineHitTarget::PlayheadCap
                | TimelineHitTarget::CurrentTimeBadge { .. }
                | TimelineHitTarget::TrackEmpty => AbDragMode::Seek { grab_offset_x: 0.0 },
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
                    let cur_t = ratio * duration;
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
                    let cur_t = ratio * duration;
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
                    let delta_t = (delta_x / rect.width()) as f64 * duration;
                    let seg_len = (initial_end - initial_start).max(0.05);
                    let max_start = (duration - seg_len).max(0.0);
                    let new_s = (initial_start + delta_t).clamp(0.0, max_start);
                    let new_e = (new_s + seg_len).min(duration);
                    action.update_loop_range = Some((Some(new_s), Some(new_e)));
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grabbing);
                }
                AbDragMode::Seek { grab_offset_x } => {
                    if duration > 0.0 {
                        let effective_x = pos.x - grab_offset_x;
                        let ratio = ((effective_x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                        action.preview = true;
                        action.seek_to = Some(ratio * duration);
                        ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::ResizeHorizontal);
                    }
                }
                AbDragMode::None => {}
            }
        }
    }

    // 3. Clear drag state on stop
    if response.drag_stopped() {
        action.seek_to = crate::ui::timeline::release_seek(ui, drag_id, rect, duration);
        action.preview = false;
        ui.data_mut(|d| d.remove::<AbDragMode>(drag_id));
    }

    // 4. Handle clicks (Playhead takes priority over A-B edges)
    if response.clicked() && duration > 0.0 {
        let origin_pos = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
        if let Some(pos) = origin_pos {
            match resolve_timeline_hit_target(pos, played_x, None, start_x_opt, end_x_opt) {
                TimelineHitTarget::PlayheadCap | TimelineHitTarget::Segment | TimelineHitTarget::TrackEmpty => {
                    let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0) as f64;
                    action.seek_to = Some(ratio * duration);
                }
                TimelineHitTarget::CurrentTimeBadge { .. } | TimelineHitTarget::EdgeA | TimelineHitTarget::EdgeB => {}
            }
        }
    }

    if waveform_data.is_empty() || duration <= 0.0 {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            empty_message,
            egui::FontId::proportional(12.0),
            MONOKAI_MUTED,
        );
        return action;
    }

    // One mono waveform, mirrored around its center line.
    let played_color = MONOKAI_FG.gamma_multiply(0.85);
    let unplayed_color = MONOKAI_FG.gamma_multiply(0.52);
    let center_y = rect.center().y;
    let max_half_h = (rect.height() / 2.0) - 4.0;

    let rendered_peaks = bars.for_width(waveform_data, rect.width());
    let bar_count = rendered_peaks.len();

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
                painter.line_segment([Pos2::new(start_x, rect.top()), Pos2::new(start_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_GREEN));
                painter.line_segment([Pos2::new(end_x, rect.top()), Pos2::new(end_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_GREEN));

                // Mark In "A" Badge
                let badge_a_rect = Rect::from_min_size(Pos2::new(start_x - 11.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
                painter.rect_filled(badge_a_rect, 0.0, MONOKAI_GREEN);
                painter.text(badge_a_rect.center(), egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(8.5), MONOKAI_BG);

                // Mark Out "B" Badge
                let badge_b_rect = Rect::from_min_size(Pos2::new(end_x + 1.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
                painter.rect_filled(badge_b_rect, 0.0, MONOKAI_GREEN);
                painter.text(badge_b_rect.center(), egui::Align2::CENTER_CENTER, "B", egui::FontId::proportional(8.5), MONOKAI_BG);
            }
        } else if let Some(start) = loop_start {
            let start_x = rect.left() + ((start / duration).clamp(0.0, 1.0) as f32 * rect.width());
            painter.line_segment([Pos2::new(start_x, rect.top()), Pos2::new(start_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_GREEN));
            let badge_a_rect = Rect::from_min_size(Pos2::new(start_x - 11.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
            painter.rect_filled(badge_a_rect, 0.0, MONOKAI_GREEN);
            painter.text(badge_a_rect.center(), egui::Align2::CENTER_CENTER, "A", egui::FontId::proportional(8.5), MONOKAI_BG);
        } else if let Some(end) = loop_end {
            let end_x = rect.left() + ((end / duration).clamp(0.0, 1.0) as f32 * rect.width());
            painter.line_segment([Pos2::new(end_x, rect.top()), Pos2::new(end_x, rect.bottom())], Stroke::new(2.0f32, MONOKAI_GREEN));
            let badge_b_rect = Rect::from_min_size(Pos2::new(end_x + 1.0, rect.top() + 2.0), Vec2::new(10.0, 11.0));
            painter.rect_filled(badge_b_rect, 0.0, MONOKAI_GREEN);
            painter.text(badge_b_rect.center(), egui::Align2::CENTER_CENTER, "B", egui::FontId::proportional(8.5), MONOKAI_BG);
        }
    }

    // Playhead Cap (Monokai Cyan) + Vertical Guide Line
    draw_playhead_cap(&painter, played_x, rect.top(), rect.bottom(), MONOKAI_GREEN);

    // Hover Cursor & Timecode Preview Tooltip (Playhead priority over Loop A-B)
    if response.hovered() && !response.dragged() {
        if let Some(pos) = response.hover_pos() {
            match resolve_timeline_hit_target(pos, played_x, None, start_x_opt, end_x_opt) {
                TimelineHitTarget::PlayheadCap | TimelineHitTarget::CurrentTimeBadge { .. } => {
                    ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::PointingHand);
                    response.clone().on_hover_text_at_pointer(format!("Current Time: {} - Kéo để tua", format_timecode(current_pos)));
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
