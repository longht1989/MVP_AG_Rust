use super::controls::{control_button, dialog_panel};
use egui::{Color32, Context, Grid, Key, RichText, ScrollArea, ViewportBuilder, ViewportId, Window};
use crate::services::hotkey_manager::{egui_key_to_str, HotkeyManager};
use crate::ui::theme::*;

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

    // Handle key capture while recording inside dialog
    if let Some(target_action) = recording_action.clone() {
        let events = ctx.input(|i| i.events.clone());
        for ev in events {
            if let egui::Event::Key { key, pressed: true, modifiers, .. } = ev {
                if key == Key::Escape {
                    *recording_action = None;
                    break;
                }

                let key_str = egui_key_to_str(key);
                if key_str != "Unknown" {
                    for b in hotkey_mgr.bindings_mut() {
                        if b.action_id == target_action {
                            b.key = key_str.to_string();
                            b.ctrl = modifiers.ctrl;
                            b.alt = modifiers.alt;
                            b.shift = modifiers.shift;
                            changed = true;
                            break;
                        }
                    }
                    *recording_action = None;
                    break;
                }
            }
        }
    }

    let is_recording = recording_action.clone();

    if is_embedded {
        let mut open_flag = true;
        Window::new("Keyboard Shortcuts (Hotkeys)")
            .open(&mut open_flag)
            .default_width(620.0)
            .default_height(520.0)
            .resizable(true)
            .show(ctx, |ui| {
                ui.horizontal(|ui| {
                    ui.heading("Keyboard Shortcuts");
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.add(control_button("Close")).on_hover_text("Close [Esc]").clicked() {
                            *is_open = false;
                        }
                        if ui.button("Reset All to Defaults").clicked() {
                            for b in hotkey_mgr.bindings_mut() {
                                b.reset_to_default();
                            }
                            changed = true;
                        }
                    });
                });
                ui.label(RichText::new("Click on any shortcut to rebind. Press Esc to cancel recording.").weak().size(12.0));
                ui.separator();

                ScrollArea::vertical().show(ui, |ui| {
                    Grid::new("hotkeys_grid_embedded")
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
                                ui.label(RichText::new(&binding.category).color(MONOKAI_MUTED).size(11.0));

                                let is_recording_this = is_recording.as_deref() == Some(&binding.action_id);
                                let btn_text = if is_recording_this {
                                    RichText::new("[Press key combination...]").color(MONOKAI_YELLOW).strong()
                                } else {
                                    RichText::new(binding.display_chord()).monospace().strong().color(MONOKAI_GREEN)
                                };

                                if ui.button(btn_text).clicked() {
                                    if is_recording_this {
                                        *recording_action = None;
                                    } else {
                                        *recording_action = Some(binding.action_id.clone());
                                    }
                                }

                                if ui.small_button("Reset").on_hover_text("Reset to default").clicked() {
                                    binding.reset_to_default();
                                    changed = true;
                                }

                                ui.end_row();
                            }
                        });
                });
            });
        if !open_flag {
            *is_open = false;
        }
    } else {
        ctx.show_viewport_immediate(
            ViewportId::from_hash_of("hotkey_dialog"),
            ViewportBuilder::default()
                .with_title("Keyboard Shortcuts (Hotkeys)")
                .with_inner_size([620.0, 520.0])
                .with_min_inner_size([480.0, 360.0])
                .with_resizable(true),
            |ctx, _class| {
                if ctx.input(|i| i.viewport().close_requested() || (i.key_pressed(Key::Escape) && is_recording.is_none())) {
                    *is_open = false;
                }

                dialog_panel(ctx).show(ctx, |ui| {
                    ui.horizontal(|ui| {
                        ui.heading("Keyboard Shortcuts");
                        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                            if ui.add(control_button("Close")).on_hover_text("Close [Esc]").clicked() {
                                *is_open = false;
                            }
                            if ui.button("Reset All to Defaults").clicked() {
                                for b in hotkey_mgr.bindings_mut() {
                                    b.reset_to_default();
                                }
                                changed = true;
                            }
                        });
                    });
                    ui.label(RichText::new("Click on any shortcut to rebind. Press Esc to cancel recording.").weak().size(12.0));
                    ui.separator();

                    ScrollArea::vertical().show(ui, |ui| {
                        Grid::new("hotkeys_grid_viewport")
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
                                    ui.label(RichText::new(&binding.category).color(MONOKAI_MUTED).size(11.0));

                                    let is_recording_this = is_recording.as_deref() == Some(&binding.action_id);
                                    let btn_text = if is_recording_this {
                                        RichText::new("[Press key combination...]").color(MONOKAI_YELLOW).strong()
                                    } else {
                                        RichText::new(binding.display_chord()).monospace().strong().color(MONOKAI_GREEN)
                                    };

                                    if ui.button(btn_text).clicked() {
                                        if is_recording_this {
                                            *recording_action = None;
                                        } else {
                                            *recording_action = Some(binding.action_id.clone());
                                        }
                                    }

                                    if ui.small_button("Reset").on_hover_text("Reset to default").clicked() {
                                        binding.reset_to_default();
                                        changed = true;
                                    }

                                    ui.end_row();
                                }
                            });
                    });
                });
            },
        );
    }

    changed
}
