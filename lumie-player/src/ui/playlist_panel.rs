use egui::{Color32, RichText, ScrollArea, Ui};
use crate::models::MediaItem;
use crate::ui::theme::*;
use super::controls::{control_button, folder_button};

pub struct PlaylistAction {
    pub add_files: bool,
    pub add_folder: bool,
    pub toggle_sync: bool,
    pub clear_watched_folder: bool,
    pub clear_playlist: bool,
    pub remove_index: Option<usize>,
    pub play_index_as_a: Option<usize>,
    pub play_index_as_b: Option<usize>,
}

pub fn render_playlist_panel(
    ui: &mut Ui,
    playlist: &[MediaItem],
    selected_index: &mut Option<usize>,
    watched_folder: Option<&std::path::Path>,
    sync_enabled: bool,
    scroll_to_selected: bool,
) -> PlaylistAction {
    let mut action = PlaylistAction {
        add_files: false,
        add_folder: false,
        toggle_sync: false,
        clear_watched_folder: false,
        clear_playlist: false,
        remove_index: None,
        play_index_as_a: None,
        play_index_as_b: None,
    };

    ui.vertical(|ui| {
        // Header Row 1: Title & Main Add actions
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Playlist ({})", playlist.len())).strong().size(13.0).color(MONOKAI_FG));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.add(control_button(RichText::new("+ Files").color(MONOKAI_CYAN).strong())).on_hover_text("Add individual video files").clicked() {
                    action.add_files = true;
                }
                if folder_button(ui, "Load Folder").on_hover_text("Import folder (Auto-sync newest first)").clicked() {
                    action.add_folder = true;
                }
            });
        });

        // Header Row 2: Folder sync status & Utility actions
        ui.horizontal(|ui| {
            if let Some(folder) = watched_folder {
                let folder_name = folder.file_name().and_then(|n| n.to_str()).unwrap_or("Folder");
                ui.label(RichText::new(format!("📁 {}", folder_name)).color(MONOKAI_CYAN).size(11.0));

                let (sync_label, sync_color) = if sync_enabled {
                    ("Sync: ON", MONOKAI_GREEN)
                } else {
                    ("Sync: OFF", MONOKAI_YELLOW)
                };
                let sync_tooltip = if sync_enabled {
                    "Auto-sync is ON. Click to pause syncing"
                } else {
                    "Auto-sync is OFF (Paused). Click to resume syncing"
                };

                if ui.small_button(RichText::new(sync_label).color(sync_color).strong()).on_hover_text(sync_tooltip).clicked() {
                    action.toggle_sync = true;
                }

                if ui.small_button("×").on_hover_text("Stop and remove folder watcher").clicked() {
                    action.clear_watched_folder = true;
                }
            } else {
                ui.label(RichText::new("Manual").color(MONOKAI_MUTED).size(11.0));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Clear").on_hover_text("Clear all items").clicked() {
                    action.clear_playlist = true;
                }
            });
        });

        ui.separator();

        // Items list
        ScrollArea::vertical().show(ui, |ui| {
            if playlist.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new("Playlist is empty\nClick 'Load Folder', '+ Files' or drag & drop videos here").color(MONOKAI_MUTED));
                });
                return;
            }

            for (idx, item) in playlist.iter().enumerate() {
                let is_selected = *selected_index == Some(idx);
                let dur_text = item.duration_text();

                ui.horizontal(|ui| {
                    let trailing_w = if dur_text.is_empty() { 26.0 } else { 72.0 };
                    let avail_w = (ui.available_width() - trailing_w).max(40.0);

                    // Truncate long filename flexibly to never overlap trailing duration & remove button
                    let prefix = format!("{}. ", idx + 1);
                    let full_name = &item.file_name;
                    let char_limit = ((avail_w - 10.0) / 7.2).max(6.0) as usize;
                    let display_text = if prefix.chars().count() + full_name.chars().count() > char_limit {
                        let name_take = char_limit.saturating_sub(prefix.chars().count() + 3);
                        let truncated: String = full_name.chars().take(name_take).collect();
                        format!("{}{}{}...", prefix, truncated, if truncated.ends_with(' ') { "" } else { "" })
                    } else {
                        format!("{}{}", prefix, full_name)
                    };

                    let label = if is_selected {
                        RichText::new(&display_text).strong().color(MONOKAI_CYAN)
                    } else {
                        RichText::new(&display_text).color(MONOKAI_FG)
                    };

                    let res = ui.allocate_ui_with_layout(
                        egui::vec2(avail_w, 20.0),
                        egui::Layout::left_to_right(egui::Align::Center),
                        |ui| ui.selectable_label(is_selected, label),
                    ).inner
                    .on_hover_text(format!("{}\n{}", full_name, item.file_path));

                    if is_selected && scroll_to_selected {
                        res.scroll_to_me(Some(egui::Align::Center));
                    }

                    if res.clicked() {
                        *selected_index = Some(idx);
                    }
                    if res.double_clicked() {
                        action.play_index_as_a = Some(idx);
                    }

                    // Context menu / Right click
                    res.context_menu(|ui| {
                        if ui.button("Play as Video A").clicked() {
                            action.play_index_as_a = Some(idx);
                            ui.close_menu();
                        }
                        if ui.button("Compare as Video B").clicked() {
                            action.play_index_as_b = Some(idx);
                            ui.close_menu();
                        }
                        ui.separator();
                        if ui.button("Remove from playlist").clicked() {
                            action.remove_index = Some(idx);
                            ui.close_menu();
                        }
                    });

                    // Right trailing elements (duration and remove button)
                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").on_hover_text("Remove item").clicked() {
                            action.remove_index = Some(idx);
                        }
                        if !dur_text.is_empty() {
                            ui.label(RichText::new(&dur_text).color(MONOKAI_MUTED).size(11.0));
                        }
                    });
                });
            }
        });
    });

    action
}
