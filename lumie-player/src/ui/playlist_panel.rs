use egui::{Align, Layout, Rect, RichText, ScrollArea, Stroke, StrokeKind, Ui, vec2};

use crate::models::MediaItem;

use super::controls::{folder_button, icon_button, labeled_icon_button};
use super::icons::Icon;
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

#[derive(Default)]
pub struct PlaylistActive<'a> {
    pub video_a: Option<&'a str>,
    pub video_b: Option<&'a str>,
}

impl PlaylistActive<'_> {
    fn role(&self, path: &str) -> Option<(&'static str, egui::Color32)> {
        let matches = |candidate: Option<&str>| {
            candidate.is_some_and(|active| active.eq_ignore_ascii_case(path))
        };
        match (matches(self.video_a), matches(self.video_b)) {
            (true, true) => Some(("A+B", MONOKAI_GREEN)),
            (true, false) => Some(("A", MONOKAI_GREEN)),
            (false, true) => Some(("B", MONOKAI_YELLOW)),
            (false, false) => None,
        }
    }
}

pub fn render_playlist_panel(
    ui: &mut Ui,
    playlist: &[MediaItem],
    selected_index: &mut Option<usize>,
    watched_folder: Option<&std::path::Path>,
    sync_enabled: bool,
    scroll_to_selected: bool,
    active: PlaylistActive<'_>,
) -> PlaylistAction {
    let mut action = PlaylistAction::default();
    ui.horizontal(|ui| {
        ui.label(
            RichText::new(format!("Playlist ({})", playlist.len()))
                .size(14.0)
                .strong(),
        );
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            action.add_files = labeled_icon_button(ui, Icon::Add, "Files")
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
            let role = active.role(&item.file_path);
            let selected = *selected_index == Some(idx);
            ui.horizontal(|ui| {
                let row_bounds = Rect::from_min_size(
                    ui.available_rect_before_wrap().min,
                    vec2(ui.available_width(), ROW_HEIGHT),
                );
                if let Some((_, color)) = role {
                    ui.painter().rect_filled(
                        row_bounds,
                        CONTROL_RADIUS,
                        color.gamma_multiply(0.12),
                    );
                    let edge = row_bounds.shrink2(vec2(0.0, 4.0));
                    ui.painter().rect_filled(
                        Rect::from_min_size(edge.min, vec2(2.0, edge.height())),
                        1,
                        color,
                    );
                }
                if selected {
                    ui.painter().rect_stroke(
                        row_bounds,
                        CONTROL_RADIUS,
                        Stroke::new(1.0_f32, MONOKAI_BORDER),
                        StrokeKind::Inside,
                    );
                }
                // Leave room for the active row marker without shifting the duration column.
                ui.add_space(7.0);
                let name_width = (ui.available_width()
                    - DURATION_WIDTH
                    - REMOVE_WIDTH
                    - 2.0 * ui.spacing().item_spacing.x)
                    .max(0.0);
                let name = if let Some((role, color)) = role {
                    RichText::new(format!("{:02}  {role}  {}", idx + 1, item.file_name))
                        .color(color)
                } else {
                    RichText::new(format!("{:02}  {}", idx + 1, item.file_name)).color(MONOKAI_FG)
                };
                let row = ui
                    .allocate_ui_with_layout(
                        vec2(name_width, ROW_HEIGHT),
                        Layout::left_to_right(Align::Center).with_main_align(Align::Min),
                        |ui| {
                            ui.add(
                                egui::Button::new(name)
                                    .truncate()
                                    .frame(false)
                                    .min_size(vec2(name_width, ROW_HEIGHT)),
                            )
                        },
                    )
                    .inner
                    .on_hover_ui(|ui| {
                        ui.label(&item.file_name);
                        ui.label(RichText::new(&item.file_path).weak());
                        if let Some((role, _)) = role {
                            ui.label(format!("Video {role}"));
                        }
                    });
                row.clone().on_hover_cursor(egui::CursorIcon::PointingHand);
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
                                RichText::new(item.duration_text()).monospace().color(
                                    role.map_or(MONOKAI_FG.gamma_multiply(0.65), |(_, color)| {
                                        color
                                    }),
                                ),
                            )
                            .truncate(),
                        );
                    },
                );
                if icon_button(
                    ui,
                    Icon::Remove,
                    "Remove item",
                    vec2(REMOVE_WIDTH, ROW_HEIGHT),
                    false,
                    false,
                )
                .clicked()
                {
                    action.remove_index = Some(idx);
                }
            });
        }
    });
    action
}
