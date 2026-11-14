use std::f32::consts::PI;

use eframe::egui::{Color32, Painter, Pos2, Rect, Shape, Stroke, Vec2};

#[derive(Clone, Copy)]
pub enum Icon {
    Search,
    Menu,
    Equalizer,
    Close,
    Shuffle,
    Previous,
    Play,
    Pause,
    Next,
    Repeat,
    Folder,
    Refresh,
    Bars,
    Disc,
    Picture,
    Rays,
    DiscSize,
    Note,
    SkipBackTime,
    SkipForwardTime,
    VolumeDown,
    VolumeUp,
}

pub fn paint(painter: &Painter, rect: Rect, icon: Icon, color: Color32, aux: f32) {
    let c = rect.center();
    let s = rect.width().min(rect.height());
    let stroke = Stroke::new((s * 0.07).max(1.0), color);
    match icon {
        Icon::Search => {
            painter.circle_stroke(c + Vec2::new(-s * 0.05, -s * 0.05), s * 0.26, stroke);
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.13, s * 0.13),
                    c + Vec2::new(s * 0.34, s * 0.34),
                ],
                stroke,
            );
        }
        Icon::Menu => {
            for dy in [-0.22, 0.0, 0.22] {
                painter.line_segment(
                    [
                        c + Vec2::new(-s * 0.32, s * dy),
                        c + Vec2::new(s * 0.32, s * dy),
                    ],
                    stroke,
                );
            }
        }
        Icon::Equalizer => {
            for (dx, h) in [(-0.22, 0.45), (0.0, 0.7), (0.22, 0.55)] {
                painter.line_segment(
                    [
                        c + Vec2::new(s * dx, -s * h / 2.0),
                        c + Vec2::new(s * dx, s * h / 2.0),
                    ],
                    stroke,
                );
            }
        }
        Icon::Close => {
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.25, -s * 0.25),
                    c + Vec2::new(s * 0.25, s * 0.25),
                ],
                stroke,
            );
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.25, -s * 0.25),
                    c + Vec2::new(-s * 0.25, s * 0.25),
                ],
                stroke,
            );
        }
        Icon::Shuffle => {
            // two crossing arrows pointing to the right (shuffle symbol)
            painter.line_segment(
                [c + Vec2::new(-s * 0.30, -s * 0.16), c + Vec2::new(-s * 0.08, -s * 0.16)],
                stroke,
            );
            painter.line_segment(
                [c + Vec2::new(-s * 0.08, -s * 0.16), c + Vec2::new(s * 0.08, s * 0.16)],
                stroke,
            );
            painter.line_segment(
                [c + Vec2::new(s * 0.08, s * 0.16), c + Vec2::new(s * 0.30, s * 0.16)],
                stroke,
            );
            painter.line_segment(
                [c + Vec2::new(-s * 0.30, s * 0.16), c + Vec2::new(-s * 0.08, s * 0.16)],
                stroke,
            );
            painter.line_segment(
                [c + Vec2::new(-s * 0.08, s * 0.16), c + Vec2::new(s * 0.08, -s * 0.16)],
                stroke,
            );
            painter.line_segment(
                [c + Vec2::new(s * 0.08, -s * 0.16), c + Vec2::new(s * 0.30, -s * 0.16)],
                stroke,
            );
            arrow(painter, c + Vec2::new(s * 0.30, s * 0.16), 0.0, s * 0.14, stroke);
            arrow(painter, c + Vec2::new(s * 0.30, -s * 0.16), 0.0, s * 0.14, stroke);
        }
        Icon::Previous => {
            triangle(painter, c + Vec2::new(-s * 0.06, 0.0), s * 0.24, PI, color);
            painter.line_segment(
                [
                    c + Vec2::new(-s * 0.28, -s * 0.22),
                    c + Vec2::new(-s * 0.28, s * 0.22),
                ],
                stroke,
            );
        }
        Icon::Next => {
            triangle(painter, c + Vec2::new(s * 0.06, 0.0), s * 0.24, 0.0, color);
            painter.line_segment(
                [
                    c + Vec2::new(s * 0.28, -s * 0.22),
                    c + Vec2::new(s * 0.28, s * 0.22),
                ],
                stroke,
            );
        }
        Icon::Play => triangle(painter, c + Vec2::new(s * 0.03, 0.0), s * 0.34, 0.0, color),
        Icon::Pause => {
            for dx in [-0.11, 0.11] {
                painter.rect_filled(
                    Rect::from_center_size(
                        c + Vec2::new(s * dx, 0.0),
                        Vec2::new(s * 0.09, s * 0.42),
                    ),
                    0.0,
                    color,
                );
            }
        }
        Icon::Repeat => {
            let r = s * 0.28;
            // top arc (left -> right)
            arc(painter, c, r, 200.0, 140.0, stroke);
            // bottom arc (right -> left)
            arc(painter, c, r, 20.0, 140.0, stroke);
            // arrowheads forming a cycle
            arrow(painter, c + Vec2::new(r * 0.94, -r * 0.34), 0.55, s * 0.13, stroke);
            arrow(painter, c + Vec2::new(-r * 0.94, r * 0.34), PI + 0.55, s * 0.13, stroke);
        }
        Icon::Folder => {
            let r = Rect::from_center_size(c + Vec2::new(0.0, s * 0.04), Vec2::splat(s * 0.55));
            painter.rect_stroke(r, 2.0, stroke, eframe::egui::StrokeKind::Middle);
            painter.line_segment(
                [
                    r.left_top() + Vec2::new(0.0, -s * 0.10),
                    r.left_top() + Vec2::new(s * 0.22, -s * 0.10),
                ],
                stroke,
            );
        }
        Icon::Refresh => {
            arc(painter, c, s * 0.30, 35.0, 300.0, stroke);
            arrow(painter, c + Vec2::new(s * 0.28, -s * 0.06), 0.35, s * 0.13, stroke);
        }
        Icon::SkipBackTime => {
            painter.circle_stroke(c, s * 0.34, stroke);
            painter.line_segment([c, c + Vec2::new(0.0, -s * 0.18)], stroke);
            painter.line_segment([c, c + Vec2::new(-s * 0.14, s * 0.08)], stroke);
            arrow(painter, c + Vec2::new(-s * 0.30, -s * 0.10), PI * 0.95, s * 0.10, stroke);
        }
        Icon::SkipForwardTime => {
            painter.circle_stroke(c, s * 0.34, stroke);
            painter.line_segment([c, c + Vec2::new(0.0, -s * 0.18)], stroke);
            painter.line_segment([c, c + Vec2::new(s * 0.14, s * 0.08)], stroke);
            arrow(painter, c + Vec2::new(s * 0.30, -s * 0.10), 0.05, s * 0.10, stroke);
        }
        Icon::VolumeDown => {
            speaker(painter, c, s, stroke, color);
            painter.line_segment(
                [c + Vec2::new(s * 0.22, 0.0), c + Vec2::new(s * 0.38, 0.0)],
                stroke,
            );
        }
        Icon::VolumeUp => {
            speaker(painter, c, s, stroke, color);
            painter.line_segment(
                [c + Vec2::new(s * 0.20, 0.0), c + Vec2::new(s * 0.40, 0.0)],
                stroke,
            );
            painter.line_segment(
                [c + Vec2::new(s * 0.30, -s * 0.10), c + Vec2::new(s * 0.30, s * 0.10)],
                stroke,
            );
        }
        Icon::Bars => {
            for i in 0..7 {
                let x = -0.33 + i as f32 * 0.11;
                let h = if i % 3 == 0 { 0.6 } else if i % 2 == 0 { 0.36 } else { 0.5 };
                painter.rect_filled(
                    Rect::from_center_size(
                        c + Vec2::new(s * x, 0.0),
                        Vec2::new(s * 0.055, s * h),
                    ),
                    0.0,
                    color,
                );
            }
        }
        Icon::Disc => {
            painter.circle_stroke(c, s * 0.42, stroke);
            painter.circle_stroke(c, s * 0.13, stroke);
            for r in [0.25, 0.31, 0.36] {
                arc(painter, c, s * r, 202.0, 45.0, stroke);
                arc(painter, c, s * r, 22.0, 45.0, stroke);
            }
        }
        Icon::Picture => {
            let r = Rect::from_center_size(c, Vec2::splat(s * 0.58));
            painter.rect_stroke(r, 1.0, stroke, eframe::egui::StrokeKind::Middle);
            painter.circle_filled(r.left_top() + Vec2::new(s * 0.15, s * 0.15), s * 0.045, color);
            let peak = |x: f32, y: f32| r.left_top() + Vec2::new(x, y);
            painter.add(Shape::line(
                vec![
                    peak(s * 0.08, s * 0.48),
                    peak(s * 0.24, s * 0.26),
                    peak(s * 0.36, s * 0.42),
                    peak(s * 0.44, s * 0.34),
                    peak(s * 0.54, s * 0.48),
                ],
                stroke,
            ));
        }
        Icon::Rays => {
            let rays = 12;
            for i in 0..rays {
                let a = i as f32 * (360.0 / rays as f32) * PI / 180.0;
                let dir = Vec2::new(a.cos(), a.sin());
                let outer = if i % 2 == 0 { 0.46 } else { 0.34 };
                painter.line_segment(
                    [c + dir * s * 0.18, c + dir * s * outer],
                    Stroke::new(s * 0.07, color),
                );
            }
        }
        Icon::DiscSize => {
            painter.circle_stroke(c, s * if aux > 0.5 { 0.18 } else { 0.34 }, stroke);
            painter.circle_stroke(c, s * 0.05, stroke);
        }
        Icon::Note => {
            // double note in a circle (default cover placeholder)
            painter.circle_stroke(c, s * 0.42, stroke);
            let note_stroke = Stroke::new((s * 0.055).max(1.0), color);
            let r = s * 0.07;
            let left = c + Vec2::new(-s * 0.14, s * 0.10);
            let right = c + Vec2::new(s * 0.08, s * 0.02);
            painter.circle_filled(left, r, color);
            painter.circle_filled(right, r, color);
            painter.line_segment([left + Vec2::new(r, 0.0), left + Vec2::new(r, -s * 0.30)], note_stroke);
            painter.line_segment([right + Vec2::new(r, 0.0), right + Vec2::new(r, -s * 0.30)], note_stroke);
            painter.line_segment(
                [left + Vec2::new(r, -s * 0.30), right + Vec2::new(r, -s * 0.30)],
                note_stroke,
            );
            painter.line_segment(
                [left + Vec2::new(r, -s * 0.23), right + Vec2::new(r, -s * 0.23)],
                note_stroke,
            );
        }
    }
}

fn triangle(painter: &Painter, center: Pos2, size: f32, rotation: f32, color: Color32) {
    let points = [0.0_f32, 2.0 * PI / 3.0, 4.0 * PI / 3.0].map(|a| {
        let a = a + rotation;
        center + Vec2::new(a.cos(), a.sin()) * size
    });
    painter.add(Shape::convex_polygon(points.to_vec(), color, Stroke::NONE));
}

fn arrow(painter: &Painter, tip: Pos2, angle: f32, size: f32, stroke: Stroke) {
    for side in [-1.0_f32, 1.0] {
        let a = angle + PI + side * 0.55;
        painter.line_segment([tip, tip + Vec2::new(a.cos(), a.sin()) * size], stroke);
    }
}

fn arc(painter: &Painter, center: Pos2, radius: f32, start_deg: f32, sweep_deg: f32, stroke: Stroke) {
    let steps = 28;
    let points = (0..=steps)
        .map(|i| {
            let a = (start_deg + sweep_deg * i as f32 / steps as f32) * PI / 180.0;
            center + Vec2::new(a.cos(), a.sin()) * radius
        })
        .collect();
    painter.add(Shape::line(points, stroke));
}

fn speaker(painter: &Painter, c: Pos2, s: f32, stroke: Stroke, color: Color32) {
    let body = vec![
        c + Vec2::new(-s * 0.34, -s * 0.10),
        c + Vec2::new(-s * 0.16, -s * 0.10),
        c + Vec2::new(-s * 0.02, -s * 0.22),
        c + Vec2::new(-s * 0.02, s * 0.22),
        c + Vec2::new(-s * 0.16, s * 0.10),
        c + Vec2::new(-s * 0.34, s * 0.10),
    ];
    painter.add(Shape::convex_polygon(body, color, Stroke::NONE));
    painter.line_segment(
        [c + Vec2::new(s * 0.04, -s * 0.12), c + Vec2::new(s * 0.14, -s * 0.20)],
        stroke,
    );
    painter.line_segment(
        [c + Vec2::new(s * 0.04, s * 0.12), c + Vec2::new(s * 0.14, s * 0.20)],
        stroke,
    );
}
