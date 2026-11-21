use egui::{Color32, RichText, ScrollArea, Ui};
use crate::models::MediaItem;
use crate::ui::theme::*;

pub struct PlaylistAction {
    pub add_files: bool,
    pub add_folder: bool,
    pub clear_watched_folder: bool,
    pub clear_playlist: bool,
    pub remove_index: Option<usize>,
    pub play_index_as_a: Option<usize>,
    pub play_index_as_b: Option<usize>,
    pub save_playlist: bool,
    pub load_playlist: bool,
}

pub fn render_playlist_panel(
    ui: &mut Ui,
    playlist: &[MediaItem],
    selected_index: &mut Option<usize>,
    watched_folder: Option<&std::path::Path>,
    scroll_to_selected: bool,
) -> PlaylistAction {
    let mut action = PlaylistAction {
        add_files: false,
        add_folder: false,
        clear_watched_folder: false,
        clear_playlist: false,
        remove_index: None,
        play_index_as_a: None,
        play_index_as_b: None,
        save_playlist: false,
        load_playlist: false,
    };

    ui.vertical(|ui| {
        // Header Row 1: Title & Main Add actions
        ui.horizontal(|ui| {
            ui.label(RichText::new(format!("Playlist ({})", playlist.len())).strong().size(13.0).color(MONOKAI_FG));
            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.button(RichText::new("+ Files").color(MONOKAI_CYAN).strong()).on_hover_text("Add individual video files").clicked() {
                    action.add_files = true;
                }
                if ui.button(RichText::new("+ Folder").color(MONOKAI_GREEN).strong()).on_hover_text("Import folder (Auto-sync newest first)").clicked() {
                    action.add_folder = true;
                }
            });
        });

        // Header Row 2: Folder sync status & Utility actions
        ui.horizontal(|ui| {
            if let Some(folder) = watched_folder {
                let folder_name = folder.file_name().and_then(|n| n.to_str()).unwrap_or("Folder");
                ui.label(RichText::new(format!("📁 {}", folder_name)).color(MONOKAI_CYAN).size(11.0));
                ui.label(RichText::new("● Sync").color(MONOKAI_GREEN).size(10.0));
                if ui.small_button("×").on_hover_text("Stop folder auto-sync").clicked() {
                    action.clear_watched_folder = true;
                }
            } else {
                ui.label(RichText::new("Manual").color(MONOKAI_MUTED).size(11.0));
            }

            ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                if ui.small_button("Clear").on_hover_text("Clear all items").clicked() {
                    action.clear_playlist = true;
                }
                if ui.small_button("Save").on_hover_text("Save playlist to JSON").clicked() {
                    action.save_playlist = true;
                }
                if ui.small_button("Load").on_hover_text("Load playlist from JSON").clicked() {
                    action.load_playlist = true;
                }
            });
        });

        ui.separator();

        // Items list
        ScrollArea::vertical().show(ui, |ui| {
            if playlist.is_empty() {
                ui.centered_and_justified(|ui| {
                    ui.label(RichText::new("Playlist is empty\nClick '+ Folder', '+ Files' or drag & drop videos here").color(MONOKAI_MUTED));
                });
                return;
            }

            for (idx, item) in playlist.iter().enumerate() {
                let is_selected = *selected_index == Some(idx);

                ui.horizontal(|ui| {
                    let text = format!("{}. {}", idx + 1, item.file_name);
                    let label = if is_selected {
                        RichText::new(text).strong().color(MONOKAI_CYAN)
                    } else {
                        RichText::new(text).color(MONOKAI_FG)
                    };

                    let res = ui.selectable_label(is_selected, label);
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

                    ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                        if ui.small_button("×").on_hover_text("Remove item").clicked() {
                            action.remove_index = Some(idx);
                        }
                        let dur_text = item.duration_text();
                        if !dur_text.is_empty() {
                            ui.label(RichText::new(dur_text).color(MONOKAI_MUTED).size(11.0));
                        }
                    });
                });
            }
        });
    });

    action
}
