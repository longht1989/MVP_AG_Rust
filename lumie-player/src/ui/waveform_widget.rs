use egui::{Color32, Pos2, Rect, Sense, Stroke, Ui, Vec2};
use crate::utils::timecode::format_timecode;

pub fn render_waveform(
    ui: &mut Ui,
    waveform_data: &[f32],
    current_pos: f64,
    duration: f64,
    loop_start: Option<f64>,
    loop_end: Option<f64>,
    height: f32,
) -> Option<f64> {
    let desired_size = Vec2::new(ui.available_width(), height);
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    // Background
    painter.rect_filled(rect, 4.0, Color32::from_rgb(20, 20, 23));

    let mut seek_target = None;
    if response.clicked() || response.dragged() {
        if let Some(pos) = response.interact_pointer_pos() {
            let ratio = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            if duration > 0.0 {
                seek_target = Some(ratio as f64 * duration);
            }
        }
    }

    if waveform_data.is_empty() || duration <= 0.0 {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "No audio waveform available",
            egui::FontId::proportional(12.0),
            Color32::from_rgb(100, 100, 110),
        );
        return seek_target;
    }

    let progress = (current_pos / duration).clamp(0.0, 1.0) as f32;
    let played_x = rect.left() + progress * rect.width();

    // Symmetrical Mirrored Waveform
    let played_color = Color32::from_rgb(56, 189, 248);  // Neon Cyan #38BDF8
    let unplayed_color = Color32::from_rgb(63, 63, 70); // Muted Zinc #3F3F46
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

    // A-B Loop highlight
    if let (Some(start), Some(end)) = (loop_start, loop_end) {
        if end > start && duration > 0.0 {
            let start_x = rect.left() + ((start / duration).clamp(0.0, 1.0) as f32 * rect.width());
            let end_x = rect.left() + ((end / duration).clamp(0.0, 1.0) as f32 * rect.width());
            let loop_rect = Rect::from_min_max(
                Pos2::new(start_x, rect.top()),
                Pos2::new(end_x, rect.bottom()),
            );
            painter.rect_filled(loop_rect, 0.0, Color32::from_rgba_unmultiplied(234, 179, 8, 45));
            painter.line_segment([Pos2::new(start_x, rect.top()), Pos2::new(start_x, rect.bottom())], Stroke::new(1.5f32, Color32::from_rgb(234, 179, 8)));
            painter.line_segment([Pos2::new(end_x, rect.top()), Pos2::new(end_x, rect.bottom())], Stroke::new(1.5f32, Color32::from_rgb(234, 179, 8)));
        }
    }

    // Playhead guide line + indicator
    painter.line_segment(
        [Pos2::new(played_x, rect.top()), Pos2::new(played_x, rect.bottom())],
        Stroke::new(2.0f32, Color32::WHITE),
    );
    painter.circle_filled(Pos2::new(played_x, rect.top() + 4.0), 4.0, Color32::WHITE);
    painter.circle_filled(Pos2::new(played_x, rect.bottom() - 4.0), 4.0, Color32::WHITE);

    // Hover tooltip with floating timecode
    if let Some(hover_pos) = response.hover_pos() {
        let hover_ratio = ((hover_pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
        let hover_time = hover_ratio as f64 * duration;

        painter.line_segment(
            [Pos2::new(hover_pos.x, rect.top()), Pos2::new(hover_pos.x, rect.bottom())],
            Stroke::new(1.0f32, Color32::from_rgba_unmultiplied(255, 255, 255, 120)),
        );

        let tc_text = format_timecode(hover_time);
        response.clone().on_hover_text_at_pointer(tc_text);
    }

    seek_target
}
