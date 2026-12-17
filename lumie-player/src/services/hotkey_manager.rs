use std::collections::HashMap;
use egui::{Key, Modifiers};
use crate::models::HotkeyBinding;

pub mod actions {
    pub const SCREENSHOT: &str = "Screenshot";
    pub const PLAY_PAUSE: &str = "PlayPause";
    pub const FRAME_STEP_FORWARD: &str = "FrameStepForward";
    pub const FRAME_STEP_BACKWARD: &str = "FrameStepBackward";
    pub const SEEK_FORWARD_1S: &str = "SeekForward1s";
    pub const SEEK_BACKWARD_1S: &str = "SeekBackward1s";
    pub const SEEK_FORWARD_5S: &str = "SeekForward5s";
    pub const SEEK_BACKWARD_5S: &str = "SeekBackward5s";
    pub const SET_LOOP_A: &str = "SetLoopA";
    pub const SET_LOOP_B: &str = "SetLoopB";
    pub const CLEAR_LOOP: &str = "ClearLoop";
    pub const TOGGLE_LOOP_MODE: &str = "ToggleLoopMode";
    pub const TOGGLE_FULLSCREEN: &str = "ToggleFullscreen";
    pub const TOGGLE_WAVEFORM: &str = "ToggleWaveform";
    pub const TOGGLE_PLAYLIST: &str = "TogglePlaylist";
    pub const TOGGLE_INSPECTOR: &str = "ToggleInspector";
    pub const TOGGLE_HOTKEYS: &str = "ToggleHotkeys";
    pub const TOGGLE_MUTE: &str = "ToggleMute";
    pub const OPEN_FILE_A: &str = "OpenFileA";
    pub const OPEN_FILE_B: &str = "OpenFileB";
    pub const JUMP_TO_TIMECODE: &str = "JumpToTimecode";
    pub const JUMP_TO_START_LOOP_IN: &str = "JumpToStartOrLoopIn";
    pub const JUMP_TO_END_LOOP_OUT: &str = "JumpToEndOrLoopOut";
}

pub struct HotkeyManager {
    bindings: Vec<HotkeyBinding>,
}

impl HotkeyManager {
    pub fn new() -> Self {
        let mut mgr = Self {
            bindings: Vec::new(),
        };
        mgr.init_default_bindings();
        mgr
    }

    fn init_default_bindings(&mut self) {
        self.bindings.clear();

        // Playback
        self.add(actions::PLAY_PAUSE, "Play / Pause", "Playback", "Space", false, false, false);
        self.add(actions::TOGGLE_LOOP_MODE, "Toggle Loop Mode (Once / Loop)", "Playback", "L", true, false, false);

        // Navigation
        self.add(actions::FRAME_STEP_BACKWARD, "Step 1 Frame Backward", "Navigation", "ArrowLeft", false, false, false);
        self.add(actions::FRAME_STEP_FORWARD, "Step 1 Frame Forward", "Navigation", "ArrowRight", false, false, false);
        self.add(actions::SEEK_BACKWARD_1S, "Seek Backward 1s", "Navigation", "ArrowLeft", false, false, true);
        self.add(actions::SEEK_FORWARD_1S, "Seek Forward 1s", "Navigation", "ArrowRight", false, false, true);
        self.add(actions::JUMP_TO_START_LOOP_IN, "Jump to Start or Loop In (A)", "Navigation", "ArrowLeft", true, false, false);
        self.add(actions::JUMP_TO_END_LOOP_OUT, "Jump to End or Loop Out (B)", "Navigation", "ArrowRight", true, false, false);
        self.add(actions::JUMP_TO_TIMECODE, "Jump to Timecode / Frame", "Navigation", "G", true, false, false);

        // Loop A-B
        self.add(actions::SET_LOOP_A, "Set Loop In (Start A)", "Loop", ",", false, false, false);
        self.add(actions::SET_LOOP_B, "Set Loop Out (End B)", "Loop", ".", false, false, false);
        self.add(actions::CLEAR_LOOP, "Clear Loop A-B", "Loop", "/", false, false, false);

        // Media & Files
        self.add(actions::OPEN_FILE_A, "Open Video A", "Media", "O", true, false, false);
        self.add(actions::OPEN_FILE_B, "Open Video B (Compare)", "Media", "O", true, false, true);

        self.add(actions::SCREENSHOT, "Save Video Screenshot", "Media", "I", false, true, false);

        // View & Audio
        self.add(actions::TOGGLE_FULLSCREEN, "Toggle Fullscreen", "View", "F", false, false, false);
        self.add(actions::TOGGLE_WAVEFORM, "Toggle Waveform", "View", "W", false, false, false);
        self.add(actions::TOGGLE_PLAYLIST, "Toggle Playlist", "View", "P", false, false, false);
        self.add(actions::TOGGLE_INSPECTOR, "Toggle Inspector", "View", "I", false, false, false);
        self.add(actions::TOGGLE_HOTKEYS, "Toggle Hotkeys Settings", "View", "F1", false, false, false);
        self.add(actions::TOGGLE_MUTE, "Toggle Mute", "Audio", "M", false, false, false);
    }

    fn add(&mut self, id: &str, name: &str, category: &str, key: &str, ctrl: bool, alt: bool, shift: bool) {
        self.bindings.push(HotkeyBinding::new(id, name, category, key, ctrl, alt, shift));
    }

    pub fn bindings(&self) -> &[HotkeyBinding] {
        &self.bindings
    }

    pub fn bindings_mut(&mut self) -> &mut [HotkeyBinding] {
        &mut self.bindings
    }

    pub fn load_custom(&mut self, custom: &HashMap<String, String>) {
        for b in &mut self.bindings {
            if let Some(chord) = custom.get(&b.action_id) {
                if let Some((key, ctrl, alt, shift)) = parse_chord(chord) {
                    b.key = key;
                    b.ctrl = ctrl;
                    b.alt = alt;
                    b.shift = shift;
                }
            }
        }
    }

    pub fn export_custom(&self) -> HashMap<String, String> {
        let mut map = HashMap::new();
        for b in &self.bindings {
            if b.key != b.default_key || b.ctrl != b.default_ctrl || b.alt != b.default_alt || b.shift != b.default_shift {
                map.insert(b.action_id.clone(), b.display_chord());
            }
        }
        map
    }

    pub fn match_event(&self, key: Key, modifiers: &Modifiers) -> Option<&str> {
        let key_str = egui_key_to_str(key);
        for b in &self.bindings {
            if b.key.eq_ignore_ascii_case(key_str)
                && b.ctrl == modifiers.ctrl
                && b.alt == modifiers.alt
                && b.shift == modifiers.shift
            {
                return Some(&b.action_id);
            }
        }
        None
    }
}

pub fn egui_key_to_str(key: Key) -> &'static str {
    match key {
        Key::Space => "Space",
        Key::ArrowLeft => "ArrowLeft",
        Key::ArrowRight => "ArrowRight",
        Key::ArrowUp => "ArrowUp",
        Key::ArrowDown => "ArrowDown",
        Key::Tab => "Tab",
        Key::Escape => "Escape",
        Key::Enter => "Enter",
        Key::OpenBracket => "[",
        Key::CloseBracket => "]",
        Key::Backslash => "\\",
        Key::Comma => ",",
        Key::Period => ".",
        Key::Slash => "/",
        Key::Minus => "-",
        Key::Plus => "+",
        Key::A => "A",
        Key::B => "B",
        Key::C => "C",
        Key::D => "D",
        Key::E => "E",
        Key::F => "F",
        Key::G => "G",
        Key::H => "H",
        Key::I => "I",
        Key::J => "J",
        Key::K => "K",
        Key::L => "L",
        Key::M => "M",
        Key::N => "N",
        Key::O => "O",
        Key::P => "P",
        Key::Q => "Q",
        Key::R => "R",
        Key::S => "S",
        Key::T => "T",
        Key::U => "U",
        Key::V => "V",
        Key::W => "W",
        Key::X => "X",
        Key::Y => "Y",
        Key::Z => "Z",
        _ => "Unknown",
    }
}

pub fn parse_chord(chord: &str) -> Option<(String, bool, bool, bool)> {
    let parts: Vec<&str> = chord.split('+').map(|s| s.trim()).collect();
    if parts.is_empty() {
        return None;
    }
    let key = parts.last()?.to_string();
    let mut ctrl = false;
    let mut alt = false;
    let mut shift = false;

    for &mod_str in &parts[..parts.len() - 1] {
        match mod_str.to_lowercase().as_str() {
            "ctrl" | "control" => ctrl = true,
            "alt" => alt = true,
            "shift" => shift = true,
            _ => {}
        }
    }

    Some((key, ctrl, alt, shift))
}
