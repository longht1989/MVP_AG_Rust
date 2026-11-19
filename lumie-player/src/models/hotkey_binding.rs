use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HotkeyBinding {
    pub action_id: String,
    pub display_name: String,
    pub category: String,
    pub key: String,
    pub ctrl: bool,
    pub alt: bool,
    pub shift: bool,
    pub win: bool,
    pub default_key: String,
    pub default_ctrl: bool,
    pub default_alt: bool,
    pub default_shift: bool,
}

impl HotkeyBinding {
    pub fn new(
        action_id: &str,
        display_name: &str,
        category: &str,
        key: &str,
        ctrl: bool,
        alt: bool,
        shift: bool,
    ) -> Self {
        Self {
            action_id: action_id.to_string(),
            display_name: display_name.to_string(),
            category: category.to_string(),
            key: key.to_string(),
            ctrl,
            alt,
            shift,
            win: false,
            default_key: key.to_string(),
            default_ctrl: ctrl,
            default_alt: alt,
            default_shift: shift,
        }
    }

    pub fn display_chord(&self) -> String {
        let mut parts = Vec::new();
        if self.ctrl {
            parts.push("Ctrl");
        }
        if self.alt {
            parts.push("Alt");
        }
        if self.shift {
            parts.push("Shift");
        }
        if self.win {
            parts.push("Win");
        }
        parts.push(&self.key);
        parts.join("+")
    }

    pub fn reset_to_default(&mut self) {
        self.key = self.default_key.clone();
        self.ctrl = self.default_ctrl;
        self.alt = self.default_alt;
        self.shift = self.default_shift;
        self.win = false;
    }
}
