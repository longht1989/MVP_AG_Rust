use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use crate::models::MediaItem;
use crate::state::app_state::CompareLayout;
use crate::state::split_wipe::SplitOrientation;

pub struct ViewportAction {
    pub file_dropped_a: Option<String>,
    pub file_dropped_b: Option<String>,
    pub zoom_delta: Option<f64>,
    pub pan_delta: Option<(f64, f64)>,
    pub reset_zoom: bool,
}

pub fn render_video_viewport(
    ui: &mut Ui,
    file_a: Option<&MediaItem>,
    file_b: Option<&MediaItem>,
    is_compare_mode: bool,
    compare_layout: CompareLayout,
    split_pos: &mut f32,
    split_orient: SplitOrientation,
    zoom_factor: f64,
    timecode_a: &str,
    timecode_b: &str,
    preview_tex_a: Option<&egui::TextureHandle>,
    preview_tex_b: Option<&egui::TextureHandle>,
) -> ViewportAction {
    let mut action = ViewportAction {
        file_dropped_a: None,
        file_dropped_b: None,
        zoom_delta: None,
        pan_delta: None,
        reset_zoom: false,
    };

    let desired_size = ui.available_size();
    let (rect, response) = ui.allocate_exact_size(desired_size, Sense::click_and_drag());
    let painter = ui.painter_at(rect);

    // Background - only paint opaque placeholder when no video is loaded to prevent redraw fighting with child HWND
    if file_a.is_none() && file_b.is_none() {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(12, 12, 14));
    }

    // Mouse wheel zoom
    let scroll_delta = ui.input(|i| i.raw_scroll_delta.y);
    if response.hovered() && scroll_delta.abs() > 0.01 {
        let factor = if scroll_delta > 0.0 { 1.1 } else { 0.9 };
        action.zoom_delta = Some(factor);
    }

    // Double click reset zoom
    if response.double_clicked() {
        action.reset_zoom = true;
    }

    // Right-click context menu on video viewport
    response.context_menu(|ui| {
        let zoom_pct = (zoom_factor * 100.0).round() as i32;
        ui.label(RichText::new(format!("Video Preview (Zoom: {}%)", zoom_pct)).strong().color(Color32::from_rgb(56, 189, 248)));
        ui.separator();
        if ui.button("↺ Reset Zoom (100%)").clicked() {
            action.reset_zoom = true;
            ui.close_menu();
        }
        if ui.button("⛶ Fit Video to Preview").clicked() {
            action.reset_zoom = true;
            ui.close_menu();
        }
        ui.separator();
        if ui.button("🔍 Zoom In (+15%)").clicked() {
            action.zoom_delta = Some(1.15);
            ui.close_menu();
        }
        if ui.button("🔍 Zoom Out (-15%)").clicked() {
            action.zoom_delta = Some(0.85);
            ui.close_menu();
        }
    });

    // Drag to pan when zoomed
    if response.dragged() && (zoom_factor - 1.0).abs() > 0.05 {
        let drag_delta = response.drag_delta();
        let pan_x = (drag_delta.x / rect.width()) as f64 * 2.0;
        let pan_y = (drag_delta.y / rect.height()) as f64 * 2.0;
        action.pan_delta = Some((pan_x, -pan_y));
    }

    if file_a.is_none() && file_b.is_none() {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "📂 No Video Loaded\nClick 'Open Video A' or Drag & Drop a video file here",
            egui::FontId::proportional(16.0),
            Color32::from_rgb(140, 140, 155),
        );
        return action;
    }

    if !is_compare_mode || file_b.is_none() {
        render_video_box(&painter, rect, file_a, "Video A", timecode_a, Color32::from_rgb(56, 189, 248), zoom_factor, preview_tex_a);
    } else {
        match compare_layout {
            CompareLayout::SideBySide => {
                let half_w = rect.width() / 2.0;
                let rect_a = Rect::from_min_size(rect.min, Vec2::new(half_w - 1.0, rect.height()));
                let rect_b = Rect::from_min_size(Pos2::new(rect.min.x + half_w + 1.0, rect.min.y), Vec2::new(half_w - 1.0, rect.height()));

                render_video_box(&painter, rect_a, file_a, "Video A", timecode_a, Color32::from_rgb(56, 189, 248), zoom_factor, preview_tex_a);
                render_video_box(&painter, rect_b, file_b, "Video B", timecode_b, Color32::from_rgb(234, 179, 8), zoom_factor, preview_tex_b);

                painter.line_segment(
                    [Pos2::new(rect.min.x + half_w, rect.min.y), Pos2::new(rect.min.x + half_w, rect.max.y)],
                    Stroke::new(2.0f32, Color32::from_rgb(50, 50, 60)),
                );
            }
            CompareLayout::SplitWipe => {
                match split_orient {
                    SplitOrientation::Vertical => {
                        let split_x = rect.left() + *split_pos * rect.width();
                        let rect_a = Rect::from_min_max(rect.min, Pos2::new(split_x, rect.max.y));
                        let rect_b = Rect::from_min_max(Pos2::new(split_x, rect.min.y), rect.max);

                        render_video_box(&painter, rect_a, file_a, "Video A (Left)", timecode_a, Color32::from_rgb(56, 189, 248), zoom_factor, preview_tex_a);
                        render_video_box(&painter, rect_b, file_b, "Video B (Right)", timecode_b, Color32::from_rgb(234, 179, 8), zoom_factor, preview_tex_b);

                        painter.line_segment(
                            [Pos2::new(split_x, rect.min.y), Pos2::new(split_x, rect.max.y)],
                            Stroke::new(3.0f32, Color32::from_rgb(56, 189, 248)),
                        );
                    }
                    SplitOrientation::Horizontal => {
                        let split_y = rect.top() + *split_pos * rect.height();
                        let rect_a = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, split_y));
                        let rect_b = Rect::from_min_max(Pos2::new(rect.min.x, split_y), rect.max);

                        render_video_box(&painter, rect_a, file_a, "Video A (Top)", timecode_a, Color32::from_rgb(56, 189, 248), zoom_factor, preview_tex_a);
                        render_video_box(&painter, rect_b, file_b, "Video B (Bottom)", timecode_b, Color32::from_rgb(234, 179, 8), zoom_factor, preview_tex_b);

                        painter.line_segment(
                            [Pos2::new(rect.min.x, split_y), Pos2::new(rect.max.x, split_y)],
                            Stroke::new(3.0f32, Color32::from_rgb(56, 189, 248)),
                        );
                    }
                }
            }
        }
    }

    action
}

fn render_video_box(
    painter: &egui::Painter,
    rect: Rect,
    file: Option<&MediaItem>,
    role: &str,
    timecode: &str,
    color: Color32,
    zoom_factor: f64,
    tex: Option<&egui::TextureHandle>,
) {
    if let Some(t) = tex {
        painter.image(
            t.id(),
            rect,
            Rect::from_min_max(Pos2::ZERO, Pos2::new(1.0, 1.0)),
            Color32::WHITE,
        );
    } else {
        painter.rect_filled(rect, 0.0, Color32::from_rgb(18, 18, 22));
    }

    if let Some(item) = file {
        let badge_rect = Rect::from_min_size(rect.min + Vec2::new(10.0, 10.0), Vec2::new(260.0, 26.0));
        painter.rect_filled(badge_rect, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 180));
        painter.text(
            badge_rect.min + Vec2::new(8.0, 5.0),
            egui::Align2::LEFT_TOP,
            format!("[{}] {}", role, item.file_name),
            egui::FontId::proportional(12.0),
            color,
        );

        let bottom_badge_rect = Rect::from_min_size(Pos2::new(rect.min.x + 10.0, rect.max.y - 36.0), Vec2::new(260.0, 26.0));
        painter.rect_filled(bottom_badge_rect, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 180));
        painter.text(
            bottom_badge_rect.min + Vec2::new(8.0, 5.0),
            egui::Align2::LEFT_TOP,
            format!("{} | {} | {}", item.resolution, item.fps_text, timecode),
            egui::FontId::proportional(12.0),
            Color32::WHITE,
        );

        if (zoom_factor - 1.0).abs() > 0.01 {
            let zoom_badge = Rect::from_min_size(Pos2::new(rect.max.x - 70.0, rect.min.y + 10.0), Vec2::new(60.0, 24.0));
            painter.rect_filled(zoom_badge, 4.0, Color32::from_rgba_unmultiplied(0, 0, 0, 180));
            painter.text(
                zoom_badge.center(),
                egui::Align2::CENTER_CENTER,
                format!("{}%", (zoom_factor * 100.0).round() as i32),
                egui::FontId::proportional(12.0),
                Color32::from_rgb(56, 189, 248),
            );
        }
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("📂 Empty {}\nClick Open or Drag Video here", role),
            egui::FontId::proportional(14.0),
            Color32::from_rgb(100, 100, 110),
        );
    }
}
