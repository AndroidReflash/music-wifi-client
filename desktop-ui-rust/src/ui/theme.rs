use eframe::egui::Color32;

use crate::app::App;

pub fn interface(app: &App) -> Color32 {
    let (r, g, b, a) = app.settings.theme_color.rgba();
    Color32::from_rgba_unmultiplied(r, g, b, a)
}

pub fn alpha(color: Color32, alpha: u8) -> Color32 {
    Color32::from_rgba_unmultiplied(color.r(), color.g(), color.b(), alpha)
}
