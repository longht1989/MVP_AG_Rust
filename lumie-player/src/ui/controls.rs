use egui::{
    Button, Color32, FontFamily, FontId, Pos2, Response, Shape, Stroke, Ui, WidgetText, pos2, vec2,
};

use super::theme::{CONTROL_HEIGHT, CONTROL_RADIUS, CONTROL_TEXT_SIZE, ICON_GAP, ICON_SIZE};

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
        let stroke = Stroke::new(1.25_f32, ui.style().interact(&response).text_color());
        paint_folder(ui, origin, stroke);
    }
    response
}

fn paint_folder(ui: &Ui, origin: Pos2, stroke: Stroke) {
    let points = [
        (1.0, 12.0),
        (1.0, 2.0),
        (5.0, 2.0),
        (7.0, 4.0),
        (13.0, 4.0),
        (13.0, 12.0),
    ];
    ui.painter().add(Shape::closed_line(
        points
            .into_iter()
            .map(|(x, y)| origin + vec2(x, y))
            .collect(),
        stroke,
    ));
}
