use std::sync::Arc;
use std::time::Duration;

use desktop_core::notify::Wakeup;
use eframe::egui;

const REPAINT_INTERVAL: Duration = Duration::from_millis(10);

pub fn egui_wakeup(ctx: egui::Context) -> Wakeup {
    Arc::new(move || ctx.request_repaint_after(REPAINT_INTERVAL))
}
