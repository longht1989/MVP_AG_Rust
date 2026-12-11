use egui::{Align, Layout, RichText, ScrollArea, Ui, vec2};

use crate::models::MediaItem;

use super::controls::{control_button, folder_button};
use super::theme::*;

const ROW_HEIGHT: f32 = 30.0;
const DURATION_WIDTH: f32 = 62.0;
const REMOVE_WIDTH: f32 = 26.0;

#[derive(Default)]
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
    active_path: Option<&str>,
) -> PlaylistAction {
    let mut action = PlaylistAction::default();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Playlist ({})", playlist.len()))
                .size(14.0)
                .strong(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            action.add_files = ui
                .add(control_button("+ Files"))
                .on_hover_text("Add individual video files")
                .clicked();
            action.add_folder = folder_button(ui, "Load Folder")
                .on_hover_text("Import and watch a folder, newest files first")
                .clicked();
        });
    });

    ui.horizontal(|ui| {
        action.clear_playlist = ui
            .add_enabled(!playlist.is_empty(), egui::Button::new("Clear").small())
            .on_hover_text("Clear all items")
            .clicked();
        if let Some(folder) = watched_folder {
            let sync_label = if sync_enabled {
                "Sync: ON"
            } else {
                "Sync: OFF"
            };
            action.toggle_sync = ui
                .add(egui::Button::new(sync_label).small().selected(sync_enabled))
                .on_hover_text("Pause or resume folder sync")
                .clicked();
            action.clear_watched_folder = ui
                .small_button("Stop")
                .on_hover_text("Stop watching this folder")
                .clicked();
            let folder_name = folder
                .file_name()
                .unwrap_or(folder.as_os_str())
                .to_string_lossy();
            ui.add(egui::Label::new(RichText::new(folder_name).weak()).truncate())
                .on_hover_ui(|ui| {
                    ui.label(folder.display().to_string());
                });
        }
    });
    ui.separator();

    if playlist.is_empty() {
        ui.add_space(12.0);
        ui.vertical_centered(|ui| {
            ui.label(RichText::new("Playlist is empty").strong());
            ui.label(RichText::new("Load a folder or drop videos here").weak());
        });
        return action;
    }

    let mut scroll = ScrollArea::vertical().auto_shrink([false, false]);
    if let Some(idx) = selected_index.filter(|&idx| scroll_to_selected && idx < playlist.len()) {
        let center = idx as f32 * (ROW_HEIGHT + ui.spacing().item_spacing.y);
        scroll = scroll
            .vertical_scroll_offset((center - (ui.available_height() - ROW_HEIGHT) * 0.5).max(0.0));
    }
    scroll.show_rows(ui, ROW_HEIGHT, playlist.len(), |ui, rows| {
        for idx in rows {
            let item = &playlist[idx];
            let is_active =
                active_path.is_some_and(|path| path.eq_ignore_ascii_case(&item.file_path));
            let selected = *selected_index == Some(idx);
            ui.horizontal(|ui| {
                let name_width = (ui.available_width()
                    - DURATION_WIDTH
                    - REMOVE_WIDTH
                    - 2.0 * ui.spacing().item_spacing.x)
                    .max(0.0);
                let color = if is_active { MONOKAI_GREEN } else { MONOKAI_FG };
                let name =
                    RichText::new(format!("{:02}  {}", idx + 1, item.file_name)).color(color);
                let row = ui
                    .allocate_ui_with_layout(
                        vec2(name_width, ROW_HEIGHT),
                        Layout::left_to_right(Align::Center).with_main_align(Align::Min),
                        |ui| {
                            ui.add(
                                egui::Button::new(name)
                                    .truncate()
                                    .selected(selected)
                                    .min_size(vec2(name_width, ROW_HEIGHT)),
                            )
                        },
                    )
                    .inner
                    .on_hover_ui(|ui| {
                        ui.label(&item.file_name);
                        ui.label(RichText::new(&item.file_path).weak());
                        if is_active {
                            ui.label("Loaded as Video A");
                        }
                    });
                if is_active {
                    let edge = row.rect.shrink2(vec2(0.0, 5.0));
                    ui.painter().rect_filled(
                        egui::Rect::from_min_size(edge.min, vec2(2.0, edge.height())),
                        1.0,
                        MONOKAI_GREEN,
                    );
                }
                if row.clicked() {
                    *selected_index = Some(idx);
                }
                if row.double_clicked() {
                    action.play_index_as_a = Some(idx);
                }
                row.context_menu(|ui| {
                    for (label, result) in [
                        ("Play as Video A", &mut action.play_index_as_a),
                        ("Compare as Video B", &mut action.play_index_as_b),
                        ("Remove from playlist", &mut action.remove_index),
                    ] {
                        if ui.button(label).clicked() {
                            *result = Some(idx);
                            ui.close_menu();
                        }
                    }
                });
                ui.allocate_ui_with_layout(
                    vec2(DURATION_WIDTH, ROW_HEIGHT),
                    Layout::right_to_left(Align::Center),
                    |ui| {
                        ui.add(
                            egui::Label::new(
                                RichText::new(item.duration_text()).monospace().weak(),
                            )
                            .truncate(),
                        );
                    },
                );
                if ui
                    .add_sized(
                        vec2(REMOVE_WIDTH, ROW_HEIGHT),
                        egui::Button::new("−").frame(false),
                    )
                    .on_hover_text("Remove item")
                    .clicked()
                {
                    action.remove_index = Some(idx);
                }
            });
        }
    });
    action
}
