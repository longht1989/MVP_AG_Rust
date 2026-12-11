use egui::{Context, Key, RichText, TextEdit, Ui, ViewportBuilder, ViewportId, Window};

use crate::utils::timecode::parse_jump_target;

use super::controls::{control_button, dialog_panel};
use super::theme::MONOKAI_YELLOW;

const TITLE: &str = "Jump to Timecode / Frame";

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
    let mut draw = |ui: &mut Ui, is_open: &mut bool| {
        ui.heading("Jump to position");
        ui.label(RichText::new("Timecode, #frame or seconds").weak());
        ui.add_space(6.0);
        let edit = ui.add(
            TextEdit::singleline(input_text)
                .hint_text("00:01:30.500, #2500 or 45.5")
                .desired_width(f32::INFINITY),
        );
        let target = parse_jump_target(input_text, fps);
        if target.is_none() && !input_text.trim().is_empty() {
            ui.label(
                RichText::new("Enter a valid timecode, frame or time in seconds.")
                    .color(MONOKAI_YELLOW),
            );
        }
        let enter = edit.lost_focus() && ui.input(|i| i.key_pressed(Key::Enter));
        ui.add_space(6.0);
        ui.horizontal(|ui| {
            let submit = ui
                .add_enabled(target.is_some(), control_button("Jump"))
                .clicked()
                || enter;
            if submit && let Some(target) = target {
                jump_target = Some(target);
                *is_open = false;
            }
            if ui.add(control_button("Cancel")).clicked() {
                *is_open = false;
            }
        });
    };

    if is_embedded {
        let mut open_flag = true;
        Window::new(TITLE)
            .open(&mut open_flag)
            .default_width(380.0)
            .resizable(false)
            .show(ctx, |ui| draw(ui, is_open));
        if !open_flag {
            *is_open = false;
        }
    } else {
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("timecode_dialog"),
            ViewportBuilder::default()
                .with_title(TITLE)
                .with_inner_size([390.0, 178.0])
                .with_resizable(false),
            |ctx, _class| {
                if ctx.input(|i| i.viewport().close_requested() || i.key_pressed(Key::Escape)) {
                    *is_open = false;
                }
                dialog_panel(ctx).show(ctx, |ui| draw(ui, is_open));
            },
        );
    }
    jump_target
}
