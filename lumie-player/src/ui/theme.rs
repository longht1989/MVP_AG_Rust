use egui::Color32;

// --- Monokai Pro Color Palette ---
pub const MONOKAI_BG: Color32 = Color32::from_rgb(39, 40, 34);         // #272822 Dark Charcoal
pub const MONOKAI_PANEL: Color32 = Color32::from_rgb(30, 31, 28);      // #1e1f1c Darker Charcoal
pub const MONOKAI_WINDOW: Color32 = Color32::from_rgb(45, 42, 46);     // #2d2a2e Popup Background
pub const MONOKAI_HIGHLIGHT: Color32 = Color32::from_rgb(62, 61, 50);  // #3e3d32 Selection Dark
pub const MONOKAI_BORDER: Color32 = Color32::from_rgb(73, 72, 62);     // #49483e Element Border
pub const MONOKAI_FG: Color32 = Color32::from_rgb(248, 248, 242);       // #f8f8f2 Off-white
pub const MONOKAI_MUTED: Color32 = Color32::from_rgb(117, 113, 94);     // #75715e Olive Gray
pub const MONOKAI_CYAN: Color32 = Color32::from_rgb(102, 217, 239);     // #66d9ef Aqua / Functions
pub const MONOKAI_YELLOW: Color32 = Color32::from_rgb(230, 219, 116);   // #e6db74 Strings / Values
pub const MONOKAI_GREEN: Color32 = Color32::from_rgb(166, 226, 46);     // #a6e22e Success / Playhead
pub const MONOKAI_PINK: Color32 = Color32::from_rgb(249, 38, 114);      // #f92672 Operators / Accent
pub const MONOKAI_ORANGE: Color32 = Color32::from_rgb(253, 151, 31);    // #fd971f Constants / Warnings
pub const MONOKAI_PURPLE: Color32 = Color32::from_rgb(174, 129, 255);   // #ae81ff Numbers / Keys

pub(super) const CONTROL_RADIUS: u8 = 0;
pub(super) const CONTROL_HEIGHT: f32 = 26.0;
pub(super) const ICON_SIZE: f32 = 14.0;
pub(super) const ICON_GAP: f32 = 6.0;
pub(super) const CONTROL_TEXT_SIZE: f32 = 14.0;
pub(super) const BRAND_TEXT_SIZE: f32 = 15.0;
pub(super) const BRAND_ICON_SIZE: f32 = CONTROL_HEIGHT;

pub fn setup_monokai_theme(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = MONOKAI_PANEL;
    visuals.window_fill = MONOKAI_WINDOW;
    visuals.extreme_bg_color = MONOKAI_BG;
    visuals.faint_bg_color = MONOKAI_PANEL;
    visuals.code_bg_color = MONOKAI_BG;

    visuals.window_stroke = egui::Stroke::new(1.0_f32, MONOKAI_HIGHLIGHT);
    visuals.window_corner_radius = egui::CornerRadius::same(6);

    visuals.widgets.inactive.bg_fill = MONOKAI_HIGHLIGHT;
    visuals.widgets.inactive.weak_bg_fill = MONOKAI_HIGHLIGHT;
    visuals.widgets.inactive.fg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_FG);
    visuals.widgets.inactive.bg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_BORDER);
    visuals.widgets.inactive.corner_radius = egui::CornerRadius::same(CONTROL_RADIUS);

    visuals.widgets.hovered.bg_fill = Color32::from_rgb(78, 77, 64);
    visuals.widgets.hovered.weak_bg_fill = Color32::from_rgb(78, 77, 64);
    visuals.widgets.hovered.fg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_FG);
    visuals.widgets.hovered.bg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_GREEN);
    visuals.widgets.hovered.corner_radius = egui::CornerRadius::same(CONTROL_RADIUS);

    let pressed_fill = Color32::from_rgb(51, 62, 33);
    visuals.widgets.active.bg_fill = pressed_fill;
    visuals.widgets.active.weak_bg_fill = pressed_fill;
    visuals.widgets.active.fg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_FG);
    visuals.widgets.active.bg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_GREEN);
    visuals.widgets.active.corner_radius = egui::CornerRadius::same(CONTROL_RADIUS);

    visuals.widgets.noninteractive.bg_fill = MONOKAI_PANEL;
    visuals.widgets.noninteractive.fg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_FG);
    visuals.widgets.noninteractive.bg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_HIGHLIGHT);
    visuals.widgets.noninteractive.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.open.corner_radius = egui::CornerRadius::ZERO;
    visuals.widgets.open.bg_stroke = egui::Stroke::new(1.0_f32, MONOKAI_GREEN);

    visuals.selection.bg_fill = MONOKAI_GREEN.gamma_multiply(0.19);
    visuals.selection.stroke = egui::Stroke::new(1.0_f32, MONOKAI_GREEN);

    visuals.hyperlink_color = MONOKAI_GREEN;

    ctx.set_visuals(visuals.clone());
    ctx.set_visuals_of(egui::Theme::Dark, visuals.clone());
    ctx.set_visuals_of(egui::Theme::Light, visuals.clone());
    ctx.set_theme(egui::Theme::Dark);
}
