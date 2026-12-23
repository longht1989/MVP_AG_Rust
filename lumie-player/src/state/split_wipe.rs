use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SplitOrientation {
    Vertical,   // Left = Video A, Right = Video B
    Horizontal, // Top = Video A, Bottom = Video B
}

/// Left/top edge of the three-pixel divider in physical viewport pixels.
pub fn divider_start(extent: i32, position: f32) -> i32 {
    ((extent as f32 * position) as i32 - 1).clamp(0, (extent - 3).max(0))
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SplitWipeState {
    pub split_position: f32, // 0.0 .. 1.0 (0.0 = all A, 1.0 = all B)
    pub orientation: SplitOrientation,
    #[serde(skip)]
    pub is_dragging: bool,
}

impl Default for SplitWipeState {
    fn default() -> Self {
        Self {
            split_position: 0.5,
            orientation: SplitOrientation::Vertical,
            is_dragging: false,
        }
    }
}
