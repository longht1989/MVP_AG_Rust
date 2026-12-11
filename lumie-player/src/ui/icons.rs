use egui::{Color32, Painter, Rect, Shape, Stroke, vec2};

#[derive(Clone, Copy)]
pub(super) enum Icon {
    Folder,
    Add,
    Remove,
    Save,
    Play,
    Pause,
    PreviousFrame,
    NextFrame,
    Volume,
    Muted,
    Repeat,
    Once,
    Clear,
}

impl Icon {
    pub(super) fn paint(self, painter: &Painter, bounds: Rect, color: Color32) {
        let scale = bounds.width() / 24.0;
        let point = |(x, y)| bounds.min + vec2(x * scale, y * scale);
        let stroke = Stroke::new(1.75 * scale, color);
        let path = |points: &[(f32, f32)]| {
            painter.add(Shape::line(
                points.iter().copied().map(point).collect(),
                stroke,
            ));
        };
        let polygon = |points: &[(f32, f32)]| {
            painter.add(Shape::convex_polygon(
                points.iter().copied().map(point).collect(),
                color,
                Stroke::NONE,
            ));
        };

        match self {
            Self::Folder => path(&[
                (3., 19.),
                (3., 5.),
                (10., 5.),
                (13., 8.),
                (21., 8.),
                (21., 19.),
                (3., 19.),
            ]),
            Self::Add => {
                path(&[(5., 12.), (19., 12.)]);
                path(&[(12., 5.), (12., 19.)]);
            }
            Self::Remove => path(&[(5., 12.), (19., 12.)]),
            Self::Clear => {
                path(&[(6., 6.), (18., 18.)]);
                path(&[(18., 6.), (6., 18.)]);
            }
            Self::Save => {
                path(&[
                    (4., 4.),
                    (17., 4.),
                    (20., 7.),
                    (20., 20.),
                    (4., 20.),
                    (4., 4.),
                ]);
                path(&[(8., 4.), (8., 9.), (16., 9.), (16., 4.)]);
                path(&[(8., 20.), (8., 14.), (16., 14.), (16., 20.)]);
            }
            Self::Play => polygon(&[(8., 4.), (20., 12.), (8., 20.)]),
            Self::Pause => {
                polygon(&[(6., 5.), (10., 5.), (10., 19.), (6., 19.)]);
                polygon(&[(14., 5.), (18., 5.), (18., 19.), (14., 19.)]);
            }
            Self::PreviousFrame => {
                path(&[(5., 5.), (5., 19.)]);
                path(&[(19., 5.), (8., 12.), (19., 19.), (19., 5.)]);
            }
            Self::NextFrame => {
                path(&[(19., 5.), (19., 19.)]);
                path(&[(5., 5.), (16., 12.), (5., 19.), (5., 5.)]);
            }
            Self::Volume | Self::Muted => {
                path(&[
                    (3., 9.),
                    (7., 9.),
                    (12., 5.),
                    (12., 19.),
                    (7., 15.),
                    (3., 15.),
                    (3., 9.),
                ]);
                if matches!(self, Self::Muted) {
                    path(&[(16., 9.), (21., 15.)]);
                    path(&[(21., 9.), (16., 15.)]);
                } else {
                    path(&[(16., 8.), (18., 10.), (18., 14.), (16., 16.)]);
                    path(&[(19., 5.), (22., 9.), (22., 15.), (19., 19.)]);
                }
            }
            Self::Repeat => {
                path(&[(4., 10.), (4., 7.), (7., 5.), (20., 5.)]);
                path(&[(16., 2.), (20., 5.), (16., 8.)]);
                path(&[(20., 14.), (20., 17.), (17., 19.), (4., 19.)]);
                path(&[(8., 16.), (4., 19.), (8., 22.)]);
            }
            Self::Once => {
                path(&[(4., 7.), (20., 7.)]);
                path(&[(16., 3.), (20., 7.), (16., 11.)]);
                path(&[(4., 17.), (13., 17.)]);
                path(&[(18., 14.), (18., 20.)]);
            }
        }
    }
}
