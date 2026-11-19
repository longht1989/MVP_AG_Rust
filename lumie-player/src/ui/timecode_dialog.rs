use egui::{Context, Key, TextEdit, ViewportBuilder, ViewportId, Window};
use crate::utils::timecode::parse_jump_target;

pub fn render_timecode_dialog(
    ctx: &Context,
    is_open: &mut bool,
    input_text: &mut String,
    fps: f64,
    is_embedded: bool,
) -> Option<f64> {
    if !*is_open {
        return None;
    }

    let mut jump_target = None;

    if is_embedded {
        let mut open_flag = true;
        Window::new("Jump to Timecode / Frame")
            .open(&mut open_flag)
            .default_width(380.0)
            .resizable(false)
            .show(ctx, |ui| {
                ui.heading("Jump to Position");
                ui.label("Enter timecode, frame or seconds:");
                ui.label(egui::RichText::new("Examples: #2500 (frame) | 00:01:30.500 | 45.5").weak().size(11.0));

                ui.add_space(6.0);
                let edit = ui.add(
                    TextEdit::singleline(input_text)
                        .hint_text("e.g. #100 or 00:00:10.000")
                        .desired_width(f32::INFINITY),
                );

                if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                    if let Some(target) = parse_jump_target(input_text, fps) {
                        jump_target = Some(target);
                        *is_open = false;
                    }
                }

                ui.add_space(8.0);
                ui.horizontal(|ui| {
                    if ui.button("Jump [Enter]").clicked() {
                        if let Some(target) = parse_jump_target(input_text, fps) {
                            jump_target = Some(target);
                            *is_open = false;
                        }
                    }
                    if ui.button("Cancel [Esc]").clicked() {
                        *is_open = false;
                    }
                });
            });
        if !open_flag {
            *is_open = false;
        }
    } else {
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("timecode_dialog"),
            ViewportBuilder::default()
                .with_title("Jump to Timecode / Frame")
                .with_inner_size([380.0, 180.0])
                .with_resizable(false),
            |ctx, _class| {
                if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                    *is_open = false;
                }

                egui::CentralPanel::default().show(ctx, |ui| {
                    ui.heading("Jump to Position");
                    ui.label("Enter timecode, frame or seconds:");
                    ui.label(egui::RichText::new("Examples: #2500 (frame) | 00:01:30.500 | 45.5").weak().size(11.0));

                    ui.add_space(6.0);
                    let edit = ui.add(
                        TextEdit::singleline(input_text)
                            .hint_text("e.g. #100 or 00:00:10.000")
                            .desired_width(f32::INFINITY),
                    );

                    if edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter)) {
                        if let Some(target) = parse_jump_target(input_text, fps) {
                            jump_target = Some(target);
                            *is_open = false;
                        }
                    }

                    ui.add_space(8.0);
                    ui.horizontal(|ui| {
                        if ui.button("Jump [Enter]").clicked() {
                            if let Some(target) = parse_jump_target(input_text, fps) {
                                jump_target = Some(target);
                                *is_open = false;
                            }
                        }
                        if ui.button("Cancel [Esc]").clicked() {
                            *is_open = false;
                        }
                    });
                });
            },
        );
    }

    jump_target
}
