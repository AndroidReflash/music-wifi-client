use eframe::egui::{pos2, Color32, Rect, Sense, Ui, Vec2};

use crate::app::{update, App, Message};

use crate::ui::icons::{self, Icon};

pub fn controls(app: &mut App, ui: &mut Ui, interface: Color32) {
    let shuffle = app.settings.shuffle;
    let repeat = app.settings.repeat;
    let playing = app.is_playing();
    let shuffle_color = if shuffle { interface } else { Color32::WHITE };
    let repeat_color = if repeat { interface } else { Color32::WHITE };

    let width = ui.available_width();
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, 60.0), Sense::hover());
    let cell_w = rect.width() / 5.0;

    let items = [
        (Icon::Shuffle, Message::ShufflePressed, shuffle_color, 24.0_f32),
        (Icon::Previous, Message::PreviousPressed, Color32::WHITE, 25.0),
        (
            if playing { Icon::Pause } else { Icon::Play },
            Message::PlayPausePressed,
            Color32::WHITE,
            40.0,
        ),
        (Icon::Next, Message::NextPressed, Color32::WHITE, 25.0),
        (Icon::Repeat, Message::RepeatPressed, repeat_color, 24.0),
    ];

    for (i, (icon, message, color, size)) in items.into_iter().enumerate() {
        let cell = Rect::from_min_size(
            pos2(rect.left() + i as f32 * cell_w, rect.top()),
            Vec2::new(cell_w, rect.height()),
        );
        let icon_rect = Rect::from_center_size(cell.center(), Vec2::splat(size));
        let response = ui.interact(icon_rect, ui.make_persistent_id(("control", i)), Sense::click());
        if response.hovered() {
            ui.painter().circle_filled(icon_rect.center(), size * 0.7, Color32::from_rgba_unmultiplied(255, 255, 255, 12));
        }
        icons::paint(ui.painter(), icon_rect, icon, color, 0.0);
        if response.clicked() {
            update(app, message);
        }
    }
}
