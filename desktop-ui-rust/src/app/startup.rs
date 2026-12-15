use std::any::Any;
use std::cell::Cell;
use std::panic::AssertUnwindSafe;
use std::panic::catch_unwind;
use std::sync::Arc;
use std::sync::mpsc;
use std::time::Duration;

use desktop_core::settings::PhysicalKeyId;
use eframe::egui;
use eframe::egui_wgpu::{WgpuSetup, WgpuSetupCreateNew};
use eframe::wgpu::{Adapter, DeviceType, Surface};
use eframe::{AppCreator, NativeOptions, Renderer, WgpuConfiguration};

use crate::ui;

use super::{update, App, Message};

pub fn run() -> eframe::Result {
    run_with_fallback()
}

fn run_with_fallback() -> eframe::Result {
    let app_created = Cell::new(false);

    let glow_error = match run_attempt(Renderer::Glow, &app_created) {
        Ok(()) => return Ok(()),
        Err(error) => error,
    };

    if app_created.get() {
        return Err(glow_error);
    }

    eprintln!(
        "egui-glow не запустился: {glow_error}; переключение на egui-wgpu с CPU-рендерингом"
    );

    run_attempt(Renderer::Wgpu, &app_created)
}

fn run_attempt(renderer: Renderer, app_created: &Cell<bool>) -> eframe::Result {
    let outcome = catch_unwind(AssertUnwindSafe(|| {
        eframe::run_native(
            "musicwifi",
            native_options(renderer),
            app_creator(app_created),
        )
    }));

    match outcome {
        Ok(result) => result,
        Err(panic) => Err(eframe::Error::AppCreation(panic_message(panic).into())),
    }
}

fn app_creator<'app>(app_created: &'app Cell<bool>) -> AppCreator<'app> {
    Box::new(move |cc| {
        let (tx, rx) = mpsc::channel();
        configure_style(&cc.egui_ctx);
        app_created.set(true);
        Ok(Box::new(StudioApp {
            app: App::load(tx, rx, cc.egui_ctx.clone()),
        }) as Box<dyn eframe::App>)
    })
}

fn app_icon() -> egui::IconData {
    let image = image::load_from_memory(include_bytes!(
        "../../../composeApp/src/jvmMain/resources/image.png"
    ))
    .expect("встроенная иконка image.png не декодируется")
    .to_rgba8();
    let (width, height) = image.dimensions();
    egui::IconData { rgba: image.into_raw(), width, height }
}

fn native_options(renderer: Renderer) -> NativeOptions {
    let viewport = egui::ViewportBuilder::default()
        .with_title("musicwifi")
        .with_inner_size([900.0, 600.0])
        .with_min_inner_size([900.0, 600.0])
        .with_icon(app_icon());

    let mut options = NativeOptions {
        viewport,
        renderer,
        ..Default::default()
    };

    if renderer == Renderer::Wgpu {
        options.wgpu_options = cpu_wgpu_configuration();
    }

    options
}

fn cpu_wgpu_configuration() -> WgpuConfiguration {
    let mut create_new = WgpuSetupCreateNew::without_display_handle();
    create_new.instance_descriptor.backends = eframe::wgpu::Backends::VULKAN;
    create_new.native_adapter_selector = Some(Arc::new(select_cpu_adapter));

    WgpuConfiguration {
        wgpu_setup: WgpuSetup::CreateNew(create_new),
        ..Default::default()
    }
}

fn select_cpu_adapter(
    adapters: &[Adapter],
    surface: Option<&Surface<'_>>,
) -> Result<Adapter, String> {
    adapters
        .iter()
        .find(|adapter| is_cpu_adapter(adapter, surface))
        .cloned()
        .ok_or_else(|| "нет CPU wgpu-адаптера".to_string())
}

fn is_cpu_adapter(adapter: &Adapter, surface: Option<&Surface<'_>>) -> bool {
    adapter.get_info().device_type == DeviceType::Cpu
        && surface.map_or(true, |s| adapter.is_surface_supported(s))
}

fn panic_message(panic: Box<dyn Any + Send>) -> String {
    if let Some(message) = panic.downcast_ref::<&str>() {
        (*message).to_string()
    } else if let Some(message) = panic.downcast_ref::<String>() {
        message.clone()
    } else {
        "рендер завершился паникой".to_string()
    }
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
        while let Ok(notice) = self.app.network.notices.try_recv() {
            update(&mut self.app, Message::Network(notice));
        }
        while let Ok(notice) = self.app.hotkeys.notices.try_recv() {
            update(&mut self.app, Message::GlobalHotkey(notice));
        }
        while let Some(notice) = self.app.playback.handle.try_recv_notice() {
            update(&mut self.app, Message::from(notice));
        }
        if let Some(bands) = self.app.playback.handle.drain_bands() {
            update(&mut self.app, Message::Bands(bands));
        }
    }

    fn handle_input(&mut self, ctx: &egui::Context) {
        let capture = matches!(
            self.app.dialog,
            Some(super::dialog::Dialog::HotkeysCapture(_))
        );
        let typing = ctx.memory(|memory| memory.focused().is_some());
        let events = ctx.input(|input| input.events.clone());
        for event in events {
            match event {
                egui::Event::Key {
                    key,
                    physical_key,
                    pressed,
                    repeat,
                    ..
                } => {
                    let key = physical_key.unwrap_or(key);
                    // Неизвестные/непривязываемые клавиши (`Copy`, `Cut`, `Paste`, `Fn`, неизвестные
                    // системе) не отслеживаются и не участвуют в сочетаниях.
                    let Some(key) =
                        crate::platform::egui_key::code_from_egui(key)
                    else {
                        continue;
                    };
                    let key = PhysicalKeyId::Code(key);
                    if pressed {
                        // При наборе текста нажатия принадлежат полю ввода; отпускания отслеживаем всегда.
                        if typing && !capture {
                            continue;
                        }
                        update(&mut self.app, Message::KeyPressed { key, repeat });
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
    /// Сообщения и клавиши обрабатываются здесь, а не в `ui`: eframe вызывает `logic` даже когда
    /// окно скрыто/свёрнуто (а `ui` — нет), иначе глобальные клавиши и очередь сообщений
    /// простаивали бы, пока окно не вернут. `RequestPaintWhileHidden` держит цикл без перерисовки.
    fn logic(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        let _ = self.app.tx.send_silent(Message::Tick);

        self.drain_async();
        self.handle_input(ctx);
        self.drain_async();

        if self.app.is_animating() {
            ctx.request_repaint_after(Duration::from_millis(10));
        }
        ctx.send_viewport_cmd(egui::ViewportCommand::RequestPaintWhileHidden);
    }

    fn ui(&mut self, ui: &mut egui::Ui, _frame: &mut eframe::Frame) {
        egui::CentralPanel::default()
            .frame(egui::Frame::NONE.fill(egui::Color32::BLACK))
            .show(ui, |ui| {
                ui::view(&mut self.app, ui);
            });
    }

    fn clear_color(&self, _visuals: &egui::Visuals) -> [f32; 4] {
        [0.0, 0.0, 0.0, 1.0]
    }

    fn on_exit(&mut self, _gl: Option<&eframe::glow::Context>) {
        self.app.playback.handle.stop();
        self.app.network.handle.stop();
        self.app.hotkeys.global.stop();
    }
}
