use eframe::egui::{self, Align, Color32, Layout, Pos2, Sense, Stroke, Ui, Vec2};

use crate::app::dialog::EqualizerState;
use crate::app::{update, App, Message};

use crate::ui::icons::Icon;
use crate::ui::theme::interface;
use crate::ui::widgets::{action_button, icon_button, muted_text};

pub fn equalizer(app: &mut App, ui: &mut Ui, state: &EqualizerState) {
    let color = interface(app);
    let mut close = false;
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Эквалайзер").color(Color32::WHITE));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            close = icon_button(ui, 18.0, Icon::Close, Color32::WHITE, 0.0).clicked();
        });
    });
    if close {
        update(app, Message::DialogDismiss);
    }
    ui.horizontal(|ui| {
        let bands = app.sound.eq_bands_hz.clone();
        let max = app.sound.eq_max_db;
        for (index, (hz, gain)) in bands.iter().zip(state.gains_db.iter().copied()).enumerate() {
            ui.allocate_ui_with_layout(
                Vec2::new(42.0, 260.0),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.label(egui::RichText::new(db_label(gain)).size(10.0).color(Color32::WHITE));
                    if band_slider(app, ui, index, gain, max, color) {
                        update(app, Message::EqualizerBandReleased);
                    }
                    ui.label(egui::RichText::new(hz_label(*hz)).size(10.0).color(Color32::WHITE));
                },
            );
        }
    });
    ui.add_space(10.0);
    ui.vertical_centered(|ui| {
        if action_button(ui, "Сбросить", Color32::WHITE).clicked() {
            update(app, Message::EqualizerResetPressed);
        }
        muted_text(ui, "применяется к плееру сразу (если плеер готов)");
    });
}

fn band_slider(app: &mut App, ui: &mut Ui, index: usize, gain: f32, max_db: f32, color: Color32) -> bool {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(28.0, 200.0), Sense::click_and_drag());
    let x = rect.center().x;
    let mid = rect.center().y;
    let thumb = rect.top() + rect.height() * (max_db - gain) / (2.0 * max_db);
    ui.painter().line_segment(
        [Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())],
        Stroke::new(2.0, Color32::from_rgba_unmultiplied(150, 150, 150, 128)),
    );
    ui.painter().line_segment(
        [Pos2::new(x - 6.0, mid), Pos2::new(x + 6.0, mid)],
        Stroke::new(2.0, Color32::from_rgb(150, 150, 150)),
    );
    ui.painter().line_segment([Pos2::new(x, mid), Pos2::new(x, thumb)], Stroke::new(2.0, color));
    ui.painter().circle_filled(Pos2::new(x, thumb), 6.0, color);

    let gain_at = |y: f32| {
        let share = ((y - rect.top()) / rect.height()).clamp(0.0, 1.0);
        (max_db - share * 2.0 * max_db).round()
    };
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            update(app, Message::EqualizerBandChanged(index, gain_at(pos.y)));
        }
    }
    response.drag_stopped()
}

fn db_label(gain: f32) -> String {
    let whole = gain.round() as i32;
    match whole {
        g if g > 0 => format!("+{g}"),
        g if g < 0 => format!("-{}", -g),
        _ => "0".to_owned(),
    }
}

fn hz_label(hz: f32) -> String {
    if hz >= 1000.0 {
        format!("{}k", (hz / 1000.0).round() as i32)
    } else {
        format!("{}", hz as i32)
    }
}
