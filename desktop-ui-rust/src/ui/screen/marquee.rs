use eframe::egui::{Color32, FontId, Pos2, Sense, Ui, Vec2};

use crate::app::{update, App, Message};

pub fn marquee(app: &mut App, ui: &mut Ui) {
    let width = ui.available_width();
    let (rect, response) = ui.allocate_exact_size(Vec2::new(width, 30.0), Sense::click());
    let title = app.current_title();
    if !title.is_empty() {
        let white = ui.painter().layout_no_wrap(
            title.clone(),
            FontId::proportional(18.0),
            Color32::WHITE,
        );
        let black = ui.painter().layout_no_wrap(
            title,
            FontId::proportional(18.0),
            Color32::BLACK,
        );
        let text_w = white.size().x;
        let view_w = rect.width();
        let fits = text_w <= view_w || view_w <= 1.0;
        let offset = if fits {
            0.0
        } else {
            marquee_offset(app.marquee_scroll, text_w - view_w)
        };
        let x = rect.center().x - text_w / 2.0 + offset;
        let pos = Pos2::new(x, rect.center().y - white.size().y / 2.0);
        for (dx, dy) in [(-1.0, 0.0), (1.0, 0.0), (0.0, -1.0), (0.0, 1.0)] {
            ui.painter().galley(pos + Vec2::new(dx, dy), black.clone(), Color32::BLACK);
        }
        ui.painter().galley(pos, white, Color32::WHITE);
    }
    if response.clicked() {
        update(app, Message::TitlePressed);
    }
}

fn marquee_offset(scroll: f32, max_scroll: f32) -> f32 {
    let speed = 25.0;
    let pause = 2.0;
    let dur = (max_scroll / speed).max(0.001);
    let period = pause + dur + pause + dur;
    let t = scroll.rem_euclid(period);
    if t < pause {
        0.0
    } else if t < pause + dur {
        let p = (t - pause) / dur;
        let e = 1.0 - (1.0 - p) * (1.0 - p);
        -e * max_scroll
    } else if t < pause + dur + pause {
        -max_scroll
    } else {
        let p = (t - (pause + dur + pause)) / dur;
        let e = 1.0 - (1.0 - p) * (1.0 - p);
        -max_scroll + e * max_scroll
    }
}
