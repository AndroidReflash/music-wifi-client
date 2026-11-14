use std::sync::mpsc;
use std::time::Duration;

use eframe::egui;
use eframe::{NativeOptions, Renderer};

use crate::ui;

use super::{update, App, Message};

pub fn run() -> eframe::Result {
    let (tx, rx) = mpsc::channel();
    let options = NativeOptions {
        viewport: egui::ViewportBuilder::default()
            .with_title("musicwifi")
            .with_inner_size([900.0, 600.0])
            .with_min_inner_size([900.0, 600.0]),
        renderer: Renderer::Glow,
        ..Default::default()
    };

    eframe::run_native(
        "musicwifi",
        options,
        Box::new(move |cc| {
            configure_style(&cc.egui_ctx);
            Ok(Box::new(StudioApp {
                app: App::load(tx, rx),
            }))
        }),
    )
}

fn configure_style(ctx: &egui::Context) {
    let mut visuals = egui::Visuals::dark();
    visuals.panel_fill = egui::Color32::BLACK;
    visuals.window_fill = egui::Color32::from_rgb(11, 11, 11);
    visuals.extreme_bg_color = egui::Color32::from_rgb(18, 18, 18);
    visuals.override_text_color = Some(egui::Color32::WHITE);
    ctx.set_visuals(visuals);
}

struct StudioApp {
    app: App,
}

impl StudioApp {
    fn drain_async(&mut self) {
        while let Ok(message) = self.app.rx.try_recv() {
            update(&mut self.app, message);
        }
        while let Ok(notice) = self.app.network_notices.try_recv() {
            update(&mut self.app, Message::Network(notice));
        }
        while let Ok(notice) = self.app.global_hotkeys_notices.try_recv() {
            update(&mut self.app, Message::GlobalHotkey(notice));
        }
        while let Some(notice) = self.app.playback.try_recv_notice() {
            update(&mut self.app, Message::from(notice));
        }
        if let Some(bands) = self.app.playback.drain_bands() {
            update(&mut self.app, Message::Bands(bands));
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let capture = matches!(
            self.app.dialog,
            Some(super::dialog::Dialog::HotkeysCapture(_))
        );
        let typing = ctx.memory(|memory| memory.focused().is_some());
        if typing && !capture {
            return;
        }

        let events = ctx.input(|input| input.events.clone());
        for event in events {
            match event {
                egui::Event::Key {
                    key,
                    physical_key,
                    pressed,
                    repeat,
                    modifiers,
                    ..
                } => {
                    let key = physical_key.unwrap_or(key);
                    if pressed {
                        update(
                            &mut self.app,
                            Message::KeyPressed {
                                key,
                                modifiers,
                                repeat,
                            },
                        );
                    } else {
                        update(&mut self.app, Message::KeyReleased(key));
                    }
                }
                egui::Event::WindowFocused(false) => {
                    update(&mut self.app, Message::WindowUnfocused);
                }
                _ => {}
            }
        }
    }
}

impl eframe::App for StudioApp {
    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        let ctx = ui.ctx().clone();
        let _ = self.app.tx.send(Message::Tick);

        self.drain_async();
        self.handle_input(&ctx);
        self.drain_async();

        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::BLACK))
            .show(ui, |ui| {
                ui::view(&mut self.app, ui);
            });

        ctx.request_repaint_after(Duration::from_millis(10));
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.playback.stop();
        self.app.network.stop();
        self.app.global_hotkeys.stop();
    }
}
