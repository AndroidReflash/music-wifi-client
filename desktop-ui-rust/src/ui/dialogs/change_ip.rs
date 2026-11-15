use eframe::egui::{self, Align, Color32, FontId, Layout, Pos2, ScrollArea, Sense, TextEdit, Ui, Vec2};

use crate::app::dialog::ChangeIpState;
use crate::app::{update, App, Message};
use crate::platform::hotkeys::x11::GlobalHotkeysState;
use crate::settings::HotkeyAction;

use crate::ui::icons::{self, Icon};
use crate::ui::screen::seek_slider::slider_bar;
use crate::ui::theme::interface;
use crate::ui::widgets::{action_button, error_text, icon_button, muted_text, switch_row};

use super::hotkeys::hotkey_label;

pub fn change_ip(app: &mut App, ui: &mut Ui, state: &ChangeIpState) {
    let color = interface(app);
    header(app, ui, Message::DialogDismiss);
    ScrollArea::vertical().max_height(470.0).show(ui, |ui| {
        egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: 0,
                right: 10,
                top: 0,
                bottom: 0,
            })
            .show(ui, |ui| {
                hotkeys_section(app, ui, color);
                ui.add_space(6.0);
                ui.vertical_centered(|ui| {
                    if action_button(ui, "Выбрать цветовую гамму", color).clicked() {
                        update(app, Message::ColorPickerOpen);
                    }
                });
                ui.add_space(6.0);
                if switch_row(
                    ui,
                    if app.settings.is_local { "Локально" } else { "По сети" },
                    app.settings.is_local,
                    color,
                ) {
                    update(app, Message::SwitchLocalToggled);
                }
                if switch_row(ui, "Автоплей", app.settings.autoplay, color) {
                    update(app, Message::AutoplayToggled(!app.settings.autoplay));
                }
                ui.add_space(4.0);
                glyphs_row(app, ui, color);
                ui.add_space(6.0);
                sound_section(app, ui, color);

                ui.add_space(8.0);
                if !app.settings.is_local {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(format!("Текущий айпи: {}", app.settings.server_address))
                                .color(Color32::WHITE),
                        );
                        ui.label(egui::RichText::new("Введите айпи сервера").color(Color32::WHITE));
                        ui.label(egui::RichText::new("(пример: 192.168.100.9:9090)").color(Color32::WHITE));
                        let mut input = state.ip_input.clone();
                        let width = (ui.available_width() * 0.9).max(120.0);
                        if ui
                            .add_sized(
                                [width, 32.0],
                                TextEdit::singleline(&mut input)
                                    .font(egui::FontId::proportional(16.0))
                                    .horizontal_align(egui::Align::Center)
                                    .vertical_align(egui::Align::Center),
                            )
                            .changed()
                        {
                            update(app, Message::IpInputChanged(input));
                        }
                        ui.add_space(4.0);
                        if action_button(ui, "Применить", color).clicked() {
                            update(app, Message::ApplyServerPressed);
                        }
                    });
                } else {
                    ui.vertical_centered(|ui| {
                        ui.label(
                            egui::RichText::new(format!("Текущая папка:\n {}", app.settings.folder_address))
                                .color(Color32::WHITE),
                        );
                    });
                    ui.add_space(4.0);
                    ui.vertical_centered(|ui| {
                        if action_button(ui, "Выбрать папку с треками", color).clicked() {
                            update(app, Message::FolderPickerOpen);
                        }
                    });
                }
            });
    });
}

fn header(app: &mut App, ui: &mut Ui, close_message: Message) {
    ui.horizontal(|ui| {
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, 18.0, Icon::Close, Color32::WHITE, 0.0).clicked() {
                update(app, close_message);
            }
        });
    });
}

fn hotkey_text_button(ui: &mut Ui, label: &str, color: Color32) -> egui::Response {
    let size = Vec2::new(38.0, 36.0);
    let (rect, response) = ui.allocate_exact_size(size, Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 5.0, Color32::from_rgba_unmultiplied(255, 255, 255, 18));
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(12.0),
        color,
    );
    response
}

fn hotkeys_section(app: &mut App, ui: &mut Ui, color: Color32) {
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new("Горячие клавиши").color(Color32::WHITE));
    });
    let total_w: f32 = 9.0 * 36.0 + 8.0 * 4.0;
    ui.horizontal(|ui| {
        let pad = ((ui.available_width() - total_w) / 2.0).max(0.0);
        ui.add_space(pad);
        ui.spacing_mut().item_spacing = Vec2::new(4.0, 4.0);
        for action in HotkeyAction::ALL {
            let assigned = app.settings.hotkeys.contains_key(&action);
            let c = if assigned { color } else { Color32::from_rgb(128, 128, 128) };
            let clicked = match action {
                HotkeyAction::Shuffle => icon_button(ui, 22.0, Icon::Shuffle, c, 0.0).clicked(),
                HotkeyAction::Previous => icon_button(ui, 22.0, Icon::Previous, c, 0.0).clicked(),
                HotkeyAction::PlayPause => icon_button(ui, 22.0, Icon::Play, c, 0.0).clicked(),
                HotkeyAction::Next => icon_button(ui, 22.0, Icon::Next, c, 0.0).clicked(),
                HotkeyAction::Repeat => icon_button(ui, 22.0, Icon::Repeat, c, 0.0).clicked(),
                HotkeyAction::Rewind => hotkey_text_button(ui, "-5s", c).clicked(),
                HotkeyAction::Forward => hotkey_text_button(ui, "+5s", c).clicked(),
                HotkeyAction::VolumeDown => hotkey_text_button(ui, "vol-", c).clicked(),
                HotkeyAction::VolumeUp => hotkey_text_button(ui, "vol+", c).clicked(),
            };
            if clicked {
                update(app, Message::HotkeyCaptureOpen(action));
            }
        }
    });
    if switch_row(ui, "Вне окна (глобальные X11)", app.settings.hotkeys_global, color) {
        update(app, Message::HotkeyGlobalToggled(!app.settings.hotkeys_global));
    }
    muted_text(ui, &global_hotkeys_status(app));
}

fn glyphs_row(app: &mut App, ui: &mut Ui, color: Color32) {
    let off = Color32::from_rgb(128, 128, 128);
    let total_w: f32 = 5.0 * 46.0 + 4.0 * 8.0;
    ui.horizontal(|ui| {
        let pad = ((ui.available_width() - total_w) / 2.0).max(0.0);
        ui.add_space(pad);
        ui.spacing_mut().item_spacing = Vec2::new(8.0, 0.0);
        if icon_button(ui, 32.0, Icon::Bars, if app.settings.show_visualizer { color } else { off }, 0.0)
            .clicked()
        {
            update(app, Message::ShowVisualizerToggled(!app.settings.show_visualizer));
        }
        if icon_button(ui, 32.0, Icon::Disc, if app.settings.show_cover { color } else { off }, 0.0).clicked() {
            update(app, Message::ShowCoverToggled(!app.settings.show_cover));
        }
        if icon_button(
            ui,
            32.0,
            Icon::Picture,
            if app.settings.show_cover_image { color } else { off },
            0.0,
        )
        .clicked()
        {
            update(app, Message::ShowCoverImageToggled(!app.settings.show_cover_image));
        }
        if icon_button(ui, 32.0, Icon::Rays, if app.settings.visualizer_ring { color } else { off }, 0.0)
            .clicked()
        {
            update(app, Message::VisualizerRingToggled(!app.settings.visualizer_ring));
        }
        if icon_button(ui, 32.0, Icon::DiscSize, color, if app.settings.cover_small { 1.0 } else { 0.0 })
            .clicked()
        {
            update(app, Message::CoverSmallToggled(!app.settings.cover_small));
        }
    });
}

fn sound_section(app: &mut App, ui: &mut Ui, color: Color32) {
    let row_w = 120.0;
    ui.allocate_ui_with_layout(
        Vec2::new(ui.available_width(), 20.0),
        Layout::left_to_right(Align::Center),
        |ui| {
            let pad = ((ui.available_width() - row_w) / 2.0).max(0.0);
            ui.add_space(pad);
            ui.label(egui::RichText::new("Вывод звука").color(Color32::WHITE));
            ui.add_space(6.0);
            let (rect, response) = ui.allocate_exact_size(Vec2::splat(18.0), Sense::click());
            icons::paint(ui.painter(), rect, Icon::Refresh, Color32::WHITE, 0.0);
            if response.clicked() {
                update(app, Message::SoundRefreshRequested);
            }
        },
    );
    ScrollArea::vertical().max_height(100.0).show(ui, |ui| {
        let selected = app.settings.output_device.clone();
        if device_row(ui, "Системное", selected.is_empty(), color).clicked() {
            update(app, Message::OutputDevicePicked(String::new()));
        }
        let devices = app.output_devices.clone();
        for device in devices {
            if device_row(ui, &device, device == selected, color).clicked() {
                update(app, Message::OutputDevicePicked(device));
            }
        }
    });
    if let Some(error) = &app.sound_error {
        error_text(ui, error);
    }
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new("Громкость").color(Color32::WHITE));
    });
    let volume = app.effective_volume();
    let width = ui.available_width().max(120.0);
    let (changed, released) = slider_bar(ui, Vec2::new(width, 24.0), volume, color);
    if let Some(value) = changed {
        update(app, Message::VolumeChanged(value));
    }
    if released && app.volume_drag.is_some() {
        update(app, Message::VolumeReleased);
    }
}

fn device_row(ui: &mut Ui, label: &str, selected: bool, color: Color32) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 24.0), Sense::click());
    if response.hovered() {
        ui.painter()
            .rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14));
    }
    if selected {
        ui.painter()
            .rect_stroke(rect, 0.0, egui::Stroke::new(1.0, color), egui::StrokeKind::Inside);
    }
    ui.painter().text(
        rect.center(),
        egui::Align2::CENTER_CENTER,
        label,
        FontId::proportional(13.0),
        if selected { color } else { Color32::WHITE },
    );
    response
}

fn global_hotkeys_status(app: &App) -> String {
    match &app.global_hotkeys_state {
        GlobalHotkeysState::Off => "глобальные: выключено".to_owned(),
        GlobalHotkeysState::Unavailable(reason) => format!("глобальные: недоступно — {reason}"),
        GlobalHotkeysState::Active { rejected } if rejected.is_empty() => "глобальные: активно".to_owned(),
        GlobalHotkeysState::Active { rejected } => {
            let names = rejected
                .iter()
                .map(|a| hotkey_label(*a))
                .collect::<Vec<_>>()
                .join(", ");
            format!("глобальные: активно; не захвачены: {names}")
        }
    }
}
