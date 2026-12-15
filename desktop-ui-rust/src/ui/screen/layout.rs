use eframe::egui::{self, Align, Color32, Layout, Sense, Ui, Vec2};

use crate::app::App;

use super::{controls, cover, marquee, seek_slider, song_list, top_bar};
use crate::ui::theme::interface;

pub fn layout(app: &mut App, ui: &mut Ui) {
    let interface = interface(app);
    let width = ui.available_width();
    let height = ui.available_height();

    ui.allocate_ui_with_layout(
        Vec2::new(width, 60.0),
        Layout::left_to_right(Align::Center),
        |ui| top_bar::top_bar(app, ui, interface),
    );

    let body_height = (height - 60.0).max(0.0);
    let left_width = width * 0.5;
    let right_width = width - left_width;

    ui.allocate_ui_with_layout(
        Vec2::new(width, body_height),
        Layout::left_to_right(Align::Min),
        |ui| {
            ui.allocate_ui_with_layout(
                Vec2::new(left_width, body_height),
                Layout::top_down(Align::Min),
                |ui| song_list::song_list(app, ui, interface),
            );
            let (rect, _) = ui.allocate_exact_size(Vec2::new(1.0, body_height), Sense::hover());
            ui.painter().rect_filled(rect, 0.0, interface);
            let content_w = right_width - 25.0;
            ui.allocate_ui_with_layout(
                Vec2::new(content_w, body_height),
                Layout::top_down(Align::Min),
                |ui| right_column(app, ui, interface, content_w, body_height),
            );
        },
    );
}

fn right_column(app: &mut App, ui: &mut Ui, interface: Color32, width: f32, height: f32) {

    ui.set_min_width(width);
    ui.set_max_width(width);

    let cover_h = (height - 150.0).max(120.0);
    let (rect, _) = ui.allocate_exact_size(Vec2::new(width, cover_h), Sense::hover());
    cover::draw(ui, app, rect, interface);

    marquee::marquee(app, ui);
    controls::controls(app, ui, interface);
    seek_slider::seek_slider(app, ui, interface);

    if let Some(error) = app
        .playback
        .player_error
        .as_deref()
        .or(app.playback.playlist_error.as_deref())
        .or(app.network.error.as_deref())
        .or(app.sound.error.as_deref())
    {
        ui.label(
            egui::RichText::new(error)
                .size(12.0)
                .color(egui::Color32::from_rgb(255, 115, 115)),
        );
    }
}
