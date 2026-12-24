use egui::{RichText, TextureHandle, Ui, vec2};
use windows_sys::Win32::Foundation::HWND;

use crate::services::hotkey_manager::{HotkeyManager, actions};
use crate::services::{LoopMode, PlaybackCoordinator};
use crate::state::{AppState, app_state::CompareLayout};
use crate::utils::platform::show_toolbar_popup;

use super::controls::{control_button, menu_text};
use super::theme::{BRAND_ICON_SIZE, BRAND_TEXT_SIZE, MONOKAI_FG, MONOKAI_GREEN};

#[derive(Clone, Copy)]
pub enum ToolbarCommand {
    Shortcut(&'static str),
    LoadFolder,
    AddFiles,
    Exit,
    ResetZoom,
    PlaybackSpeed(f64),
    Single,
    Compare(CompareLayout),
    About,
}

struct MenuItem {
    label: &'static str,
    command: ToolbarCommand,
    checked: bool,
}

impl MenuItem {
    fn new(label: &'static str, command: ToolbarCommand) -> Self {
        Self {
            label,
            command,
            checked: false,
        }
    }

    fn shortcut(label: &'static str, action: &'static str) -> Self {
        Self::new(label, ToolbarCommand::Shortcut(action))
    }

    fn checked(mut self, checked: bool) -> Self {
        self.checked = checked;
        self
    }
}

fn command_menu(
    ui: &mut Ui,
    parent: HWND,
    hotkeys: &HotkeyManager,
    title: &str,
    items: &[MenuItem],
) -> Option<ToolbarCommand> {
    if parent.is_null() {
        return ui
            .menu_button(title, |ui| {
                for item in items {
                    if ui
                        .add(control_button(item.label).selected(item.checked))
                        .clicked()
                    {
                        ui.close_menu();
                        return Some(item.command);
                    }
                }
                None
            })
            .inner
            .flatten();
    }
    let response = menu_text(ui, title);
    if !response.clicked() {
        return None;
    }

    let labels: Vec<_> = items
        .iter()
        .map(|item| {
            let mut label = item.label.to_owned();
            if let ToolbarCommand::Shortcut(action) = item.command
                && let Some(binding) = hotkeys
                    .bindings()
                    .iter()
                    .find(|binding| binding.action_id == action && !binding.key.is_empty())
            {
                label.push('\t');
                label.push_str(&binding.display_chord());
            }
            (label, item.checked)
        })
        .collect();

    // Native menus sit above the D3D11 video child windows.
    let anchor = response.rect.left_bottom() * ui.ctx().pixels_per_point();
    show_toolbar_popup(
        parent,
        [anchor.x.round() as i32, anchor.y.round() as i32],
        &labels,
    )
    .map(|index| items[index].command)
}

pub fn render_toolbar(
    ui: &mut Ui,
    parent: HWND,
    brand_icon: &TextureHandle,
    state: &AppState,
    hotkeys: &HotkeyManager,
    zoom_factor: f64,
    playback: &PlaybackCoordinator,
) -> Option<ToolbarCommand> {
    use ToolbarCommand as Command;
    ui.horizontal(|ui| {
        ui.image((brand_icon.id(), vec2(BRAND_ICON_SIZE, BRAND_ICON_SIZE)));
        ui.label(
            RichText::new("LumiePlayer")
                .strong()
                .size(BRAND_TEXT_SIZE)
                .color(MONOKAI_FG),
        );
        ui.separator();

        let mut command = command_menu(
            ui,
            parent,
            hotkeys,
            "File",
            &[
                MenuItem::shortcut("Open Video A", actions::OPEN_FILE_A),
                MenuItem::shortcut("Open Video B", actions::OPEN_FILE_B),
                MenuItem::new("Add Folder", Command::LoadFolder),
                MenuItem::new("Add Files to Playlist", Command::AddFiles),
                MenuItem::new("Exit", Command::Exit),
            ],
        );
        command = command_menu(
            ui,
            parent,
            hotkeys,
            "View",
            &[
                MenuItem::shortcut("Waveform", actions::TOGGLE_WAVEFORM)
                    .checked(state.is_waveform_visible),
                MenuItem::shortcut("Playlist", actions::TOGGLE_PLAYLIST)
                    .checked(state.is_playlist_visible),
                MenuItem::new("Reset Zoom to 100%", Command::ResetZoom),
                MenuItem::shortcut("Fullscreen", actions::TOGGLE_FULLSCREEN)
                    .checked(state.is_fullscreen),
            ],
        )
        .or(command);
        command = command_menu(
            ui,
            parent,
            hotkeys,
            "Playback",
            &[
                MenuItem::shortcut("Play / Pause", actions::PLAY_PAUSE),
                MenuItem::shortcut("Previous Frame", actions::FRAME_STEP_BACKWARD),
                MenuItem::shortcut("Next Frame", actions::FRAME_STEP_FORWARD),
                MenuItem::shortcut("Go to Timecode / Frame", actions::JUMP_TO_TIMECODE),
                MenuItem::shortcut("Repeat Playback", actions::TOGGLE_LOOP_MODE)
                    .checked(playback.loop_mode == LoopMode::Loop),
                MenuItem::shortcut("Set Loop A", actions::SET_LOOP_A),
                MenuItem::shortcut("Set Loop B", actions::SET_LOOP_B),
                MenuItem::shortcut("Clear Loop A-B", actions::CLEAR_LOOP),
                MenuItem::new("Speed 0.5x", Command::PlaybackSpeed(0.5))
                    .checked(playback.playback_speed == 0.5),
                MenuItem::new("Speed 1x", Command::PlaybackSpeed(1.0))
                    .checked(playback.playback_speed == 1.0),
                MenuItem::new("Speed 2x", Command::PlaybackSpeed(2.0))
                    .checked(playback.playback_speed == 2.0),
                MenuItem::new("Speed 4x", Command::PlaybackSpeed(4.0))
                    .checked(playback.playback_speed == 4.0),
            ],
        )
        .or(command);
        command = command_menu(
            ui,
            parent,
            hotkeys,
            "Compare",
            &[
                MenuItem::new("Single", Command::Single).checked(!state.is_compare_mode),
                MenuItem::new("Side by Side", Command::Compare(CompareLayout::SideBySide)).checked(
                    state.is_compare_mode && state.compare_layout == CompareLayout::SideBySide,
                ),
                MenuItem::new("Split / Wipe", Command::Compare(CompareLayout::SplitWipe)).checked(
                    state.is_compare_mode && state.compare_layout == CompareLayout::SplitWipe,
                ),
            ],
        )
        .or(command);
        command = command_menu(
            ui,
            parent,
            hotkeys,
            "Tools",
            &[MenuItem::shortcut("Metadata", actions::TOGGLE_INSPECTOR), MenuItem::shortcut("Color Settings", actions::COLOR_SETTINGS)],
        )
        .or(command);
        command = command_menu(
            ui,
            parent,
            hotkeys,
            "Help",
            &[
                MenuItem::shortcut("Keyboard Shortcuts", actions::TOGGLE_HOTKEYS),
                MenuItem::new("About LumiePlayer", Command::About),
            ],
        )
        .or(command);

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let zoom_pct = (zoom_factor * 100.0).round() as i32;
            ui.label(RichText::new(format!("Zoom {zoom_pct}%")).color(MONOKAI_FG));
            if state.is_compare_mode {
                let layout = match state.compare_layout {
                    CompareLayout::SideBySide => "Side by Side",
                    CompareLayout::SplitWipe => "Split / Wipe",
                };
                ui.label(RichText::new(layout).color(MONOKAI_GREEN));
            }
        });
        command
    })
    .inner
}
