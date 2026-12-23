use super::controls::{control_button, dialog_panel};
use crate::services::hotkey_manager::{HotkeyManager, actions};
use crate::ui::theme::*;
use egui::{Context, Grid, Key, RichText, ScrollArea, ViewportBuilder, ViewportId, Window};

pub fn render_hotkey_dialog(
    ctx: &Context,
    is_open: &mut bool,
    hotkey_mgr: &mut HotkeyManager,
    recording_action: &mut Option<String>,
    is_embedded: bool,
) -> bool {
    if !*is_open {
        *recording_action = None;
        return false;
    }

    let mut changed = false;

    let mut draw = |ui: &mut egui::Ui| {
        dialog_contents(ui, is_open, hotkey_mgr, recording_action, &mut changed);
    };
    let mut visible = true;
    if is_embedded {
        Window::new("Keyboard Shortcuts (Hotkeys)")
            .open(&mut visible)
            .default_width(620.0)
            .default_height(520.0)
            .resizable(true)
            .show(ctx, &mut draw);
    } else {
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("hotkey_dialog"),
            ViewportBuilder::default()
                .with_title("Keyboard Shortcuts (Hotkeys)")
                .with_inner_size([620.0, 520.0])
                .with_min_inner_size([480.0, 360.0])
                .with_resizable(true),
            |ctx, _| {
                visible = !ctx.input(|i| i.viewport().close_requested());
                dialog_panel(ctx).show(ctx, &mut draw);
            },
        );
    }
    *is_open &= visible;
    if !*is_open {
        *recording_action = None;
    }
    changed
}

fn dialog_contents(
    ui: &mut egui::Ui,
    is_open: &mut bool,
    hotkey_mgr: &mut HotkeyManager,
    recording_action: &mut Option<String>,
    changed: &mut bool,
) {
    // Key events belong to the focused viewport. The parent cannot see them.
    let warning = ui.id().with("shortcut_warning");
    let key_press = ui.input_mut(|input| {
        let index = input.events.iter().position(|ev| {
            matches!(ev, egui::Event::Key { key, modifiers, pressed: true, repeat: false, .. }
                if recording_action.is_some() || *key == Key::Escape ||
                    hotkey_mgr.match_event(*key, modifiers) == Some(actions::TOGGLE_HOTKEYS))
        })?;
        if let egui::Event::Key { key, modifiers, .. } = input.events.remove(index) {
            Some((key, modifiers))
        } else {
            None
        }
    });
    if let Some((key, modifiers)) = key_press {
        if key == Key::Escape {
            if recording_action.take().is_none() {
                *is_open = false;
            }
        } else if let Some(action) = recording_action.as_deref() {
            match hotkey_mgr.rebind(action, key, modifiers) {
                Ok(()) => {
                    *recording_action = None;
                    *changed = true;
                }
                Err(message) => ui.data_mut(|d| d.insert_temp(warning, message)),
            }
        } else if hotkey_mgr.match_event(key, &modifiers) == Some(actions::TOGGLE_HOTKEYS) {
            *is_open = false;
        }
    }
    let is_recording = recording_action.clone();
    ui.horizontal(|ui| {
        ui.heading("Keyboard Shortcuts");
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            if ui
                .add(control_button("Close"))
                .on_hover_text("Close [Esc]")
                .clicked()
            {
                *is_open = false;
            }
            if ui.button("Reset All to Defaults").clicked() {
                for b in hotkey_mgr.bindings_mut() {
                    b.reset_to_default();
                }
                *changed = true;
                *recording_action = None;
            }
        });
    });
    ui.label(
        RichText::new("Click on any shortcut to rebind. Press Esc to cancel recording.")
            .weak()
            .size(12.0),
    );
    if recording_action.is_some()
        && let Some(msg) = ui.data(|d| d.get_temp::<String>(warning))
    {
        ui.colored_label(MONOKAI_YELLOW, msg);
    }
    ui.separator();

    ScrollArea::vertical().show(ui, |ui| {
        Grid::new("hotkeys_grid")
            .striped(true)
            .num_columns(4)
            .spacing([15.0, 6.0])
            .show(ui, |ui| {
                ui.label(RichText::new("Action").strong().color(MONOKAI_FG));
                ui.label(RichText::new("Category").strong().color(MONOKAI_FG));
                ui.label(RichText::new("Shortcut").strong().color(MONOKAI_GREEN));
                ui.label(RichText::new("Reset").strong().color(MONOKAI_FG));
                ui.end_row();

                for binding in hotkey_mgr.bindings_mut() {
                    ui.label(RichText::new(&binding.display_name).color(MONOKAI_FG));
                    ui.label(
                        RichText::new(&binding.category)
                            .color(MONOKAI_MUTED)
                            .size(11.0),
                    );

                    let is_recording_this = is_recording.as_deref() == Some(&binding.action_id);
                    let btn_text = if is_recording_this {
                        RichText::new("[Press key combination...]")
                            .color(MONOKAI_YELLOW)
                            .strong()
                    } else {
                        RichText::new(binding.display_chord())
                            .monospace()
                            .strong()
                            .color(MONOKAI_GREEN)
                    };

                    let button = ui.button(btn_text);
                    if button.clicked() {
                        button.surrender_focus();
                        ui.data_mut(|d| d.remove::<String>(warning));
                        if is_recording_this {
                            *recording_action = None;
                        } else {
                            *recording_action = Some(binding.action_id.clone());
                        }
                    }

                    if ui
                        .small_button("Reset")
                        .on_hover_text("Reset to default")
                        .clicked()
                    {
                        binding.reset_to_default();
                        *changed = true;
                        *recording_action = None;
                    }

                    ui.end_row();
                }
            });
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use egui::{Event, Modifiers, RawInput};

    #[test]
    fn captures_only_child_viewport_and_restores_binding() {
        let ctx = Context::default();
        ctx.set_embed_viewports(false);
        Context::set_immediate_viewport_renderer(|ctx, mut viewport| {
            let mut input = RawInput {
                viewport_id: viewport.ids.this,
                ..Default::default()
            };
            input
                .viewports
                .insert(viewport.ids.this, Default::default());
            input.events.push(Event::Key {
                key: Key::F8,
                physical_key: None,
                pressed: true,
                repeat: false,
                modifiers: Modifiers::CTRL,
            });
            let _ = ctx.run(input, |ctx| (viewport.viewport_ui_cb)(ctx));
        });
        let mut manager = HotkeyManager::new();
        let mut recording = Some(actions::EXPORT_AB.to_owned());
        let mut open = true;
        let mut changed = false;
        let _ = ctx.run(RawInput::default(), |ctx| {
            changed |= render_hotkey_dialog(ctx, &mut open, &mut manager, &mut recording, false);
        });
        assert!(changed && open && recording.is_none());
        let mut restored = HotkeyManager::new();
        restored.load_custom(&manager.export_custom());
        assert_eq!(
            restored.match_event(Key::F8, &Modifiers::CTRL),
            Some(actions::EXPORT_AB)
        );
        assert_eq!(restored.match_event(Key::E, &Modifiers::ALT), None);
        assert!(
            restored
                .rebind(actions::EXPORT_AB, Key::F1, Modifiers::NONE)
                .is_err()
        );
        assert_eq!(
            restored.match_event(Key::F1, &Modifiers::NONE),
            Some(actions::TOGGLE_HOTKEYS)
        );
    }
}
