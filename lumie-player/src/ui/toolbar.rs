use egui::{Color32, RichText, Ui};
use crate::state::app_state::CompareLayout;
use crate::ui::theme::*;

pub struct ToolbarAction {
    pub open_file_a: bool,
    pub open_file_b: bool,
    pub toggle_compare: bool,
    pub set_compare_layout: Option<CompareLayout>,
    pub toggle_waveform: bool,
    pub toggle_playlist: bool,
    pub open_metadata: bool,
    pub open_hotkey_settings: bool,
    pub open_about: bool,
    pub toggle_fullscreen: bool,
    pub reset_zoom: bool,
}

pub fn render_toolbar(
    ui: &mut Ui,
    is_compare_mode: bool,
    compare_layout: CompareLayout,
    is_waveform_visible: bool,
    is_playlist_visible: bool,
    _has_file_a: bool,
    _has_file_b: bool,
    zoom_factor: f64,
    is_fullscreen: bool,
) -> ToolbarAction {
    let mut action = ToolbarAction {
        open_file_a: false,
        open_file_b: false,
        toggle_compare: false,
        set_compare_layout: None,
        toggle_waveform: false,
        toggle_playlist: false,
        open_metadata: false,
        open_hotkey_settings: false,
        open_about: false,
        toggle_fullscreen: false,
        reset_zoom: false,
    };

    ui.horizontal(|ui| {
        // App Title / Brand
        ui.label(RichText::new("LumiePlayer").strong().size(15.0).color(MONOKAI_CYAN));
        ui.separator();

        // Open Video A
        if ui.button("📁 Open Video A").on_hover_text("Open Main Video A [Ctrl+O]").clicked() {
            action.open_file_a = true;
        }

        // Open Video B
        if ui.button("📁 Open Video B").on_hover_text("Open Compare Video B [Ctrl+Shift+O]").clicked() {
            action.open_file_b = true;
        }

        ui.separator();

        // Compare Mode Toggle
        let compare_text = if is_compare_mode { "Compare: ON" } else { "Compare: OFF" };
        let compare_btn = if is_compare_mode {
            RichText::new(compare_text).strong().color(MONOKAI_YELLOW)
        } else {
            RichText::new(compare_text).color(MONOKAI_FG)
        };
        if ui.button(compare_btn).clicked() {
            action.toggle_compare = true;
        }

        // Compare Layout options
        if is_compare_mode {
            let sbs_active = compare_layout == CompareLayout::SideBySide;
            if ui.selectable_label(sbs_active, "Side by Side").clicked() {
                action.set_compare_layout = Some(CompareLayout::SideBySide);
            }

            let split_active = compare_layout == CompareLayout::SplitWipe;
            if ui.selectable_label(split_active, "Split / Wipe").clicked() {
                action.set_compare_layout = Some(CompareLayout::SplitWipe);
            }
        }

        ui.separator();

        // View toggles
        if ui.selectable_label(is_waveform_visible, "Waveform")
            .on_hover_text("Toggle Audio Waveform [W]")
            .clicked()
        {
            action.toggle_waveform = true;
        }

        if ui.selectable_label(is_playlist_visible, "Playlist")
            .on_hover_text("Toggle Playlist Panel [P]")
            .clicked()
        {
            action.toggle_playlist = true;
        }

        ui.separator();

        // Zoom percentage & reset
        let zoom_pct = (zoom_factor * 100.0).round() as i32;
        let zoom_color = if zoom_pct != 100 {
            MONOKAI_ORANGE
        } else {
            MONOKAI_MUTED
        };
        ui.label(RichText::new(format!("Zoom: {}%", zoom_pct)).strong().color(zoom_color));
        if zoom_pct != 100 {
            if ui.small_button("Reset 100%").on_hover_text("Reset Zoom to 100% (Fit Window)").clicked() {
                action.reset_zoom = true;
            }
        }

        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let fs_text = if is_fullscreen { "🗗 Exit Fullscreen" } else { "⛶ Fullscreen" };
            let fs_color = if is_fullscreen { MONOKAI_GREEN } else { MONOKAI_FG };
            if ui.button(RichText::new(fs_text).color(fs_color)).on_hover_text("Toggle Fullscreen [F11 / F / Esc]").clicked() {
                action.toggle_fullscreen = true;
            }

            if ui.button("About").on_hover_text("About LumiePlayer & Open-Source Licenses").clicked() {
                action.open_about = true;
            }

            if ui.button("Hotkeys").on_hover_text("Configure Keyboard Shortcuts").clicked() {
                action.open_hotkey_settings = true;
            }

            if ui.button("Metadata").on_hover_text("View Video & Audio Metadata [I]").clicked() {
                action.open_metadata = true;
            }
        });
    });

    action
}
