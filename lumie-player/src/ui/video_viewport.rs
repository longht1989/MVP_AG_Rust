use egui::{Color32, Pos2, Rect, RichText, Sense, Stroke, Ui, Vec2};
use crate::models::MediaItem;
use crate::state::app_state::CompareLayout;
use crate::state::split_wipe::SplitOrientation;
use crate::ui::theme::*;

pub struct ViewportAction {
    pub file_dropped_a: Option<String>,
    pub file_dropped_b: Option<String>,
    pub zoom_delta: Option<f64>,
    pub pan_delta: Option<(f64, f64)>,
    pub reset_zoom: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ViewportDragMode {
    None,
    SplitDivider,
    Pan,
}

/// Computes normalized split ratio in [0.0, 1.0] from pointer coordinate within a viewport axis.
pub fn compute_split_ratio(pointer_coord: f32, rect_min: f32, rect_span: f32) -> f32 {
    if rect_span <= 0.0 {
        return 0.5;
    }
    ((pointer_coord - rect_min) / rect_span).clamp(0.0, 1.0)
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
        painter.rect_filled(rect, 0.0, MONOKAI_BG);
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

    // Right-click context menu: overlaid natively on top of video HWND via Win32 TrackPopupMenu
    if response.secondary_clicked() {
        let zoom_pct = (zoom_factor * 100.0).round() as i32;
        let cmd = crate::utils::platform::show_viewport_context_menu(zoom_pct);
        match cmd {
            101 | 102 => action.reset_zoom = true,
            103 => action.zoom_delta = Some(1.15),
            104 => action.zoom_delta = Some(0.85),
            _ => {}
        }
    }

    // Direct Split/Wipe divider drag & Zoom pan (Hand tool)
    let can_split = is_compare_mode && file_b.is_some() && compare_layout == CompareLayout::SplitWipe;
    let is_zoomed = (zoom_factor - 1.0).abs() > 0.05;
    let vp_drag_id = ui.id().with("viewport_drag_mode");

    let split_line_coord = match split_orient {
        SplitOrientation::Vertical => rect.left() + *split_pos * rect.width(),
        SplitOrientation::Horizontal => rect.top() + *split_pos * rect.height(),
    };
    let is_near_divider = |pos: Pos2| -> bool {
        if !can_split {
            return false;
        }
        match split_orient {
            SplitOrientation::Vertical => (pos.x - split_line_coord).abs() <= 8.0,
            SplitOrientation::Horizontal => (pos.y - split_line_coord).abs() <= 8.0,
        }
    };
    let divider_cursor = match split_orient {
        SplitOrientation::Vertical => egui::CursorIcon::ResizeHorizontal,
        SplitOrientation::Horizontal => egui::CursorIcon::ResizeVertical,
    };

    if response.drag_started() {
        let origin = ui.input(|i| i.pointer.press_origin()).or_else(|| response.interact_pointer_pos());
        let mode = match origin {
            Some(pos) if is_near_divider(pos) => ViewportDragMode::SplitDivider,
            _ if is_zoomed => ViewportDragMode::Pan,
            _ => ViewportDragMode::None,
        };
        ui.data_mut(|d| d.insert_temp(vp_drag_id, mode));
    }

    if response.dragged() {
        let mode = ui.data_mut(|d| d.get_temp::<ViewportDragMode>(vp_drag_id)).unwrap_or(ViewportDragMode::None);
        match mode {
            ViewportDragMode::SplitDivider if can_split => {
                if let Some(pos) = response.interact_pointer_pos() {
                    *split_pos = match split_orient {
                        SplitOrientation::Vertical => compute_split_ratio(pos.x, rect.left(), rect.width()),
                        SplitOrientation::Horizontal => compute_split_ratio(pos.y, rect.top(), rect.height()),
                    };
                }
                ui.output_mut(|o| o.cursor_icon = divider_cursor);
            }
            ViewportDragMode::Pan if is_zoomed => {
                let drag_delta = response.drag_delta();
                let pan_x = (drag_delta.x / rect.width()) as f64 * 2.0;
                let pan_y = (drag_delta.y / rect.height()) as f64 * 2.0;
                // Inverted axes for both X and Y so dragging mouse in any direction moves the image in that direction (Hand tool)
                action.pan_delta = Some((-pan_x, -pan_y));
                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grabbing);
            }
            _ => {}
        }
    }

    if response.drag_stopped() {
        ui.data_mut(|d| d.remove::<ViewportDragMode>(vp_drag_id));
    }

    if !response.dragged() && response.hovered() {
        if let Some(pos) = response.hover_pos() {
            if is_near_divider(pos) {
                ui.output_mut(|o| o.cursor_icon = divider_cursor);
                response.clone().on_hover_text_at_pointer("Kéo để thay đổi vị trí đường chia A / B");
            } else if is_zoomed {
                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grab);
            }
        }
    }

    if file_a.is_none() && file_b.is_none() {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            "📂 No Video Loaded\nClick 'Open Video A' or Drag & Drop a video file here",
            egui::FontId::proportional(16.0),
            MONOKAI_MUTED,
        );
        return action;
    }

    if !is_compare_mode || file_b.is_none() {
        render_video_box(&painter, rect, file_a, "Video A", timecode_a, MONOKAI_CYAN, zoom_factor, preview_tex_a);
    } else {
        match compare_layout {
            CompareLayout::SideBySide => {
                let half_w = rect.width() / 2.0;
                let rect_a = Rect::from_min_size(rect.min, Vec2::new(half_w - 1.0, rect.height()));
                let rect_b = Rect::from_min_size(Pos2::new(rect.min.x + half_w + 1.0, rect.min.y), Vec2::new(half_w - 1.0, rect.height()));

                render_video_box(&painter, rect_a, file_a, "Video A", timecode_a, MONOKAI_CYAN, zoom_factor, preview_tex_a);
                render_video_box(&painter, rect_b, file_b, "Video B", timecode_b, MONOKAI_YELLOW, zoom_factor, preview_tex_b);

                painter.line_segment(
                    [Pos2::new(rect.min.x + half_w, rect.min.y), Pos2::new(rect.min.x + half_w, rect.max.y)],
                    Stroke::new(3.0f32, MONOKAI_CYAN),
                );
            }
            CompareLayout::SplitWipe => {
                match split_orient {
                    SplitOrientation::Vertical => {
                        let split_x = rect.left() + *split_pos * rect.width();
                        let rect_a = Rect::from_min_max(rect.min, Pos2::new(split_x, rect.max.y));
                        let rect_b = Rect::from_min_max(Pos2::new(split_x, rect.min.y), rect.max);

                        render_video_box(&painter, rect_a, file_a, "Video A (Left)", timecode_a, MONOKAI_CYAN, zoom_factor, preview_tex_a);
                        render_video_box(&painter, rect_b, file_b, "Video B (Right)", timecode_b, MONOKAI_YELLOW, zoom_factor, preview_tex_b);

                        painter.line_segment(
                            [Pos2::new(split_x, rect.min.y), Pos2::new(split_x, rect.max.y)],
                            Stroke::new(3.0f32, MONOKAI_CYAN),
                        );
                    }
                    SplitOrientation::Horizontal => {
                        let split_y = rect.top() + *split_pos * rect.height();
                        let rect_a = Rect::from_min_max(rect.min, Pos2::new(rect.max.x, split_y));
                        let rect_b = Rect::from_min_max(Pos2::new(rect.min.x, split_y), rect.max);

                        render_video_box(&painter, rect_a, file_a, "Video A (Top)", timecode_a, MONOKAI_CYAN, zoom_factor, preview_tex_a);
                        render_video_box(&painter, rect_b, file_b, "Video B (Bottom)", timecode_b, MONOKAI_YELLOW, zoom_factor, preview_tex_b);

                        painter.line_segment(
                            [Pos2::new(rect.min.x, split_y), Pos2::new(rect.max.x, split_y)],
                            Stroke::new(3.0f32, MONOKAI_CYAN),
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
        painter.rect_filled(rect, 0.0, MONOKAI_BG);
    }

    if let Some(item) = file {
        let badge_rect = Rect::from_min_size(rect.min + Vec2::new(10.0, 10.0), Vec2::new(260.0, 26.0));
        painter.rect_filled(badge_rect, 4.0, Color32::from_rgba_unmultiplied(39, 40, 34, 210));
        painter.text(
            badge_rect.min + Vec2::new(8.0, 5.0),
            egui::Align2::LEFT_TOP,
            format!("[{}] {}", role, item.file_name),
            egui::FontId::proportional(12.0),
            color,
        );

        let bottom_badge_rect = Rect::from_min_size(Pos2::new(rect.min.x + 10.0, rect.max.y - 36.0), Vec2::new(260.0, 26.0));
        painter.rect_filled(bottom_badge_rect, 4.0, Color32::from_rgba_unmultiplied(39, 40, 34, 210));
        painter.text(
            bottom_badge_rect.min + Vec2::new(8.0, 5.0),
            egui::Align2::LEFT_TOP,
            format!("{} | {} | {}", item.resolution, item.fps_text, timecode),
            egui::FontId::proportional(12.0),
            MONOKAI_FG,
        );

        if (zoom_factor - 1.0).abs() > 0.01 {
            let zoom_badge = Rect::from_min_size(Pos2::new(rect.max.x - 70.0, rect.min.y + 10.0), Vec2::new(60.0, 24.0));
            painter.rect_filled(zoom_badge, 4.0, Color32::from_rgba_unmultiplied(39, 40, 34, 210));
            painter.text(
                zoom_badge.center(),
                egui::Align2::CENTER_CENTER,
                format!("{}%", (zoom_factor * 100.0).round() as i32),
                egui::FontId::proportional(12.0),
                MONOKAI_ORANGE,
            );
        }
    } else {
        painter.text(
            rect.center(),
            egui::Align2::CENTER_CENTER,
            format!("📂 Empty {}\nClick Open or Drag Video here", role),
            egui::FontId::proportional(14.0),
            MONOKAI_MUTED,
        );
    }
}
