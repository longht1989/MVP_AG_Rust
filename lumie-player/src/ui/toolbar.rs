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
        if ui.button(RichText::new("Open Video A").color(MONOKAI_FG)).on_hover_text("Open Main Video A [Ctrl+O]").clicked() {
            action.open_file_a = true;
        }

        // Open Video B
        if ui.button(RichText::new("Open Video B").color(MONOKAI_FG)).on_hover_text("Open Compare Video B [Ctrl+Shift+O]").clicked() {
            action.open_file_b = true;
        }

        ui.separator();

        // Compare Mode Toggle
        let (compare_text, compare_color) = if is_compare_mode {
            ("Compare: ON", MONOKAI_YELLOW)
        } else {
            ("Compare: OFF", MONOKAI_FG)
        };
        if ui.button(RichText::new(compare_text).strong().color(compare_color)).clicked() {
            action.toggle_compare = true;
        }

        // Compare Layout options
        if is_compare_mode {
            let sbs_active = compare_layout == CompareLayout::SideBySide;
            let sbs_color = if sbs_active { MONOKAI_CYAN } else { MONOKAI_MUTED };
            if ui.button(RichText::new("Side by Side").strong().color(sbs_color)).clicked() {
                action.set_compare_layout = Some(CompareLayout::SideBySide);
            }

            let split_active = compare_layout == CompareLayout::SplitWipe;
            let split_color = if split_active { MONOKAI_CYAN } else { MONOKAI_MUTED };
            if ui.button(RichText::new("Split / Wipe").strong().color(split_color)).clicked() {
                action.set_compare_layout = Some(CompareLayout::SplitWipe);
            }
        }

        ui.separator();

        // View toggles: Waveform & Playlist
        let (wave_text, wave_color) = if is_waveform_visible {
            ("Waveform: ON", MONOKAI_CYAN)
        } else {
            ("Waveform: OFF", MONOKAI_MUTED)
        };
        if ui.button(RichText::new(wave_text).strong().color(wave_color))
            .on_hover_text("Toggle Audio Waveform [W]")
            .clicked()
        {
            action.toggle_waveform = true;
        }

        let (pl_text, pl_color) = if is_playlist_visible {
            ("Playlist: ON", MONOKAI_CYAN)
        } else {
            ("Playlist: OFF", MONOKAI_MUTED)
        };
        if ui.button(RichText::new(pl_text).strong().color(pl_color))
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
            if ui.button(RichText::new("Reset 100%").color(MONOKAI_CYAN))
                .on_hover_text("Reset Zoom to 100% (Fit Window)")
                .clicked()
            {
                action.reset_zoom = true;
            }
        }

        // Right side tools: Fullscreen, About, Hotkeys, Metadata
        ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
            let (fs_text, fs_color) = if is_fullscreen {
                ("Exit Fullscreen", MONOKAI_GREEN)
            } else {
                ("Fullscreen", MONOKAI_FG)
            };
            if ui.button(RichText::new(fs_text).color(fs_color).strong())
                .on_hover_text("Toggle Fullscreen [F11 / F / Esc]")
                .clicked()
            {
                action.toggle_fullscreen = true;
            }

            if ui.button(RichText::new("About").color(MONOKAI_FG))
                .on_hover_text("About LumiePlayer & Open-Source Licenses")
                .clicked()
            {
                action.open_about = true;
            }

            if ui.button(RichText::new("Hotkeys").color(MONOKAI_FG))
                .on_hover_text("Configure Keyboard Shortcuts")
                .clicked()
            {
                action.open_hotkey_settings = true;
            }

            if ui.button(RichText::new("Metadata").color(MONOKAI_FG))
                .on_hover_text("View Video & Audio Metadata [I]")
                .clicked()
            {
                action.open_metadata = true;
            }
        });
    });

    action
}
