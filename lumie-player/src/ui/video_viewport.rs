use egui::{Align2, FontId, Pos2, Rect, Sense, Ui, vec2};

use crate::state::split_wipe::SplitOrientation;

use super::controls::control_button;
use super::theme::{MONOKAI_BG, MONOKAI_FG};

#[derive(Default)]
pub struct ViewportAction {
    pub open_video_a: bool,
    pub color_settings: bool,
    pub copy_current_time: bool,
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
    has_visible_video: bool,
    can_split: bool,
    split_pos: &mut f32,
    split_orient: SplitOrientation,
    zoom_factor: f64,
) -> (Rect, ViewportAction) {
    let mut action = ViewportAction::default();
    let sense = if has_visible_video {
        Sense::click_and_drag()
    } else {
        Sense::hover()
    };
    let (rect, response) = ui.allocate_exact_size(ui.available_size(), sense);
    if !has_visible_video {
        action.open_video_a = render_empty_viewport(ui, rect);
        return (rect, action);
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
            106 => action.copy_current_time = true,
            105 => action.color_settings = true,
            101 | 102 => action.reset_zoom = true,
            103 => action.zoom_delta = Some(1.15),
            104 => action.zoom_delta = Some(0.85),
            _ => {}
        }
    }

    // Direct Split/Wipe divider drag & Zoom pan (Hand tool)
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
        let origin = ui
            .input(|i| i.pointer.press_origin())
            .or_else(|| response.interact_pointer_pos());
        let mode = match origin {
            Some(pos) if is_near_divider(pos) => ViewportDragMode::SplitDivider,
            _ if is_zoomed => ViewportDragMode::Pan,
            _ => ViewportDragMode::None,
        };
        ui.data_mut(|d| d.insert_temp(vp_drag_id, mode));
    }

    if response.dragged() {
        let mode = ui
            .data_mut(|d| d.get_temp::<ViewportDragMode>(vp_drag_id))
            .unwrap_or(ViewportDragMode::None);
        match mode {
            ViewportDragMode::SplitDivider if can_split => {
                if let Some(pos) = response.interact_pointer_pos() {
                    *split_pos = match split_orient {
                        SplitOrientation::Vertical => {
                            compute_split_ratio(pos.x, rect.left(), rect.width())
                        }
                        SplitOrientation::Horizontal => {
                            compute_split_ratio(pos.y, rect.top(), rect.height())
                        }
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
                response
                    .clone()
                    .on_hover_text_at_pointer("Kéo để thay đổi vị trí đường chia A / B");
            } else if is_zoomed {
                ui.output_mut(|o| o.cursor_icon = egui::CursorIcon::Grab);
            }
        }
    }

    (rect, action)
}

fn render_empty_viewport(ui: &mut Ui, rect: Rect) -> bool {
    let painter = ui.painter_at(rect);
    painter.rect_filled(rect, 0.0, MONOKAI_BG);

    let center = rect.center();
    let show_hint = rect.width() >= 220.0 && rect.height() >= 110.0;
    if show_hint {
        painter.text(
            center - vec2(0.0, 26.0),
            Align2::CENTER_CENTER,
            "No video loaded",
            FontId::proportional(20.0),
            MONOKAI_FG,
        );
        painter.text(
            center - vec2(0.0, 2.0),
            Align2::CENTER_CENTER,
            "Drop a video here to open it",
            FontId::proportional(13.0),
            MONOKAI_FG.gamma_multiply(0.75),
        );
    }
    let button_size = vec2(122.0, 32.0);
    if rect.width() < button_size.x || rect.height() < button_size.y {
        return false;
    }
    let button_center = if show_hint {
        center + vec2(0.0, 29.0)
    } else {
        center
    };
    ui.put(
        Rect::from_center_size(button_center, button_size),
        control_button("Open Video A"),
    )
    .clicked()
}
