use egui::{
    Button, Color32, FontFamily, FontId, Rect, Response, Stroke, StrokeKind, Ui, WidgetInfo,
    WidgetText, WidgetType, pos2, vec2,
};

use super::icons::Icon;
use super::theme::{CONTROL_HEIGHT, CONTROL_RADIUS, CONTROL_TEXT_SIZE, ICON_GAP, ICON_SIZE};
use super::theme::{MONOKAI_BG, MONOKAI_CYAN, MONOKAI_FG, MONOKAI_GREEN, MONOKAI_HIGHLIGHT};

pub(super) fn control_button<'a>(label: impl Into<WidgetText>) -> Button<'a> {
    Button::new(label)
        .corner_radius(CONTROL_RADIUS)
        .min_size(vec2(0.0, CONTROL_HEIGHT))
}

pub(super) fn dialog_panel(ctx: &egui::Context) -> egui::CentralPanel {
    let frame = egui::Frame::central_panel(&ctx.style()).inner_margin(14);
    egui::CentralPanel::default().frame(frame)
}

pub(super) fn folder_button(ui: &mut Ui, label: &str) -> Response {
    labeled_icon_button(ui, Icon::Folder, label)
}

pub(super) fn labeled_icon_button(ui: &mut Ui, icon: Icon, label: &str) -> Response {
    let mut text = egui::text::LayoutJob::default();
    text.append(
        label,
        ICON_SIZE + ICON_GAP,
        egui::TextFormat::simple(
            FontId::new(CONTROL_TEXT_SIZE, FontFamily::Proportional),
            Color32::PLACEHOLDER,
        ),
    );

    let response = ui.add(control_button(text).wrap_mode(egui::TextWrapMode::Extend));
    if ui.is_rect_visible(response.rect) {
        let origin = pos2(
            response.rect.left() + ui.spacing().button_padding.x,
            response.rect.center().y - ICON_SIZE / 2.0,
        );
        icon.paint(
            &ui.painter_at(response.rect),
            Rect::from_min_size(origin, vec2(ICON_SIZE, ICON_SIZE)),
            ui.style().interact(&response).text_color(),
        );
    }
    response
}

pub(super) fn icon_button(
    ui: &mut Ui,
    icon: Icon,
    label: &str,
    size: egui::Vec2,
    primary: bool,
    active: bool,
) -> Response {
    let response = ui.add_sized(size, Button::new("").frame(false));
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, ui.is_enabled(), label));
    let painter = ui.painter_at(response.rect);
    if primary {
        painter.circle_filled(response.rect.center(), size.y / 2.0, MONOKAI_GREEN);
    }
    if response.has_focus() {
        painter.rect_stroke(
            response.rect,
            5,
            Stroke::new(1.0_f32, MONOKAI_CYAN),
            StrokeKind::Inside,
        );
    }
    let color = if !ui.is_enabled() {
        MONOKAI_FG.gamma_multiply(0.45)
    } else if primary {
        MONOKAI_BG
    } else if active || response.hovered() {
        MONOKAI_GREEN
    } else {
        MONOKAI_FG
    };
    icon.paint(
        &painter,
        Rect::from_center_size(response.rect.center(), vec2(17.0, 17.0)),
        color,
    );
    response.on_hover_text(label)
}

pub(super) fn menu_text(ui: &mut Ui, title: &str) -> Response {
    let font = FontId::proportional(CONTROL_TEXT_SIZE);
    let galley = ui
        .painter()
        .layout_no_wrap(title.to_owned(), font, MONOKAI_FG);
    let size = vec2(galley.size().x + 16.0, CONTROL_HEIGHT);
    let (rect, response) = ui.allocate_exact_size(size, egui::Sense::click());
    response.widget_info(|| WidgetInfo::labeled(WidgetType::Button, true, title));
    if response.hovered() || response.is_pointer_button_down_on() || response.has_focus() {
        ui.painter()
            .rect_filled(rect, CONTROL_RADIUS, MONOKAI_HIGHLIGHT);
    }
    if response.has_focus() {
        ui.painter().rect_stroke(
            rect,
            CONTROL_RADIUS,
            Stroke::new(1.0_f32, MONOKAI_CYAN),
            StrokeKind::Inside,
        );
    }
    let origin = rect.center() - galley.size() * 0.5;
    ui.painter().galley(origin, galley, MONOKAI_FG);
    response
}
