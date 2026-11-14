use eframe::egui::{self, Align, Color32, FontId, Layout, Pos2, Rect, ScrollArea, Sense, Stroke, TextEdit, Ui, Vec2};

use crate::app::dialog::{ChangeIpState, ColorPickerState, EqualizerState, FolderPickerState, HotkeysCaptureState};
use crate::app::{update, App, Message};
use crate::platform::hotkeys::x11::GlobalHotkeysState;
use crate::settings::palette::hsv_to_rgb;
use crate::settings::{HotkeyAction, HotkeyBinding};

use crate::ui::icons::{self, Icon};
use crate::ui::screen::seek_slider::slider_bar;
use crate::ui::theme::interface;
use crate::ui::widgets::{action_button, error_text, icon_button, muted_text, plain_button, switch_row};

pub fn change_ip(app: &mut App, ui: &mut Ui, state: &ChangeIpState) {
    let color = interface(app);
    header(app, ui, Message::DialogDismiss);
    ScrollArea::vertical().max_height(470.0).show(ui, |ui| {
        egui::Frame::NONE
            .inner_margin(egui::Margin {
                left: 0,
                right: 15,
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
        if switch_row(ui, if app.settings.is_local { "Локально" } else { "По сети" }, app.settings.is_local, color) {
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
                ui.label(egui::RichText::new(format!("Текущий айпи: {}", app.settings.server_address)).color(Color32::WHITE));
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
                ui.label(egui::RichText::new(format!("Текущая папка:\n {}", app.settings.folder_address)).color(Color32::WHITE));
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
        if icon_button(ui, 32.0, Icon::Bars, if app.settings.show_visualizer { color } else { off }, 0.0).clicked() {
            update(app, Message::ShowVisualizerToggled(!app.settings.show_visualizer));
        }
        if icon_button(ui, 32.0, Icon::Disc, if app.settings.show_cover { color } else { off }, 0.0).clicked() {
            update(app, Message::ShowCoverToggled(!app.settings.show_cover));
        }
        if icon_button(ui, 32.0, Icon::Picture, if app.settings.show_cover_image { color } else { off }, 0.0).clicked() {
            update(app, Message::ShowCoverImageToggled(!app.settings.show_cover_image));
        }
        if icon_button(ui, 32.0, Icon::Rays, if app.settings.visualizer_ring { color } else { off }, 0.0).clicked() {
            update(app, Message::VisualizerRingToggled(!app.settings.visualizer_ring));
        }
        if icon_button(ui, 32.0, Icon::DiscSize, color, if app.settings.cover_small { 1.0 } else { 0.0 }).clicked() {
            update(app, Message::CoverSmallToggled(!app.settings.cover_small));
        }
    });
}

fn sound_section(app: &mut App, ui: &mut Ui, color: Color32) {
    let row_w: f32 = 150.0;
    ui.horizontal(|ui| {
        let pad = ((ui.available_width() - row_w) / 2.0).max(0.0);
        ui.add_space(pad);
        ui.label(egui::RichText::new("Вывод звука").color(Color32::WHITE));
        ui.add_space(6.0);
        if icon_button(ui, 18.0, Icon::Refresh, Color32::WHITE, 0.0).clicked() {
            update(app, Message::SoundRefreshRequested);
        }
    });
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
    ui.label(egui::RichText::new("Громкость").color(Color32::WHITE));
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
        ui.painter().rect_filled(rect, 0.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14));
    }
    if selected {
        ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, color), egui::StrokeKind::Inside);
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
            let names = rejected.iter().map(|a| hotkey_label(*a)).collect::<Vec<_>>().join(", ");
            format!("глобальные: активно; не захвачены: {names}")
        }
    }
}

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
        let bands = app.eq_bands_hz.clone();
        let max = app.eq_max_db;
        for (index, (hz, gain)) in bands.iter().zip(state.gains_db.iter().copied()).enumerate() {
            ui.allocate_ui_with_layout(
                Vec2::new(42.0, 260.0),
                Layout::top_down(Align::Center),
                |ui| {
                    ui.label(egui::RichText::new(db_label(gain)).size(10.0).color(Color32::WHITE));
                    if band_slider(app, ui, index, gain, max, color) {
                        update(app, Message::EqualizerBandReleased(index));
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
    ui.painter().line_segment([Pos2::new(x, rect.top()), Pos2::new(x, rect.bottom())], Stroke::new(2.0, Color32::from_rgba_unmultiplied(150, 150, 150, 128)));
    ui.painter().line_segment([Pos2::new(x - 6.0, mid), Pos2::new(x + 6.0, mid)], Stroke::new(2.0, Color32::from_rgb(150, 150, 150)));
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

pub fn folder_picker(app: &mut App, ui: &mut Ui, state: &FolderPickerState) {
    let color = interface(app);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Выбери папку с музыкой").color(Color32::WHITE));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, 18.0, Icon::Close, Color32::WHITE, 0.0).clicked() {
                update(app, Message::DialogDismiss);
            }
        });
    });
    ui.label(egui::RichText::new(format!("Текущий путь: {}", state.current.display())).size(12.0).color(Color32::WHITE));
    ui.add_space(4.0);
    ScrollArea::vertical().max_height(300.0).show(ui, |ui| {
        ui.set_width(440.0);
        if state.current.parent().is_some() {
            if folder_row(ui, ".. (Назад)", false).clicked() {
                update(app, Message::FolderPickerUp);
            }
        }
        if state.loading {
            ui.label(egui::RichText::new("загрузка...").color(Color32::WHITE));
        }
        if let Some(error) = &state.error {
            error_text(ui, error);
        }
        for path in &state.entries {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("?");
            if folder_row(ui, name, true).clicked() {
                update(app, Message::FolderPickerEnter(path.clone()));
            }
        }
    });
    ui.add_space(6.0);
    ui.horizontal(|ui| {
        if action_button(ui, "Применить", color).clicked() {
            update(app, Message::FolderPickerApply);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if plain_button(ui, "Отмена").clicked() {
                update(app, Message::DialogDismiss);
            }
        });
    });
}

fn folder_row(ui: &mut Ui, label: &str, folder: bool) -> egui::Response {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(ui.available_width(), 34.0), Sense::click());
    if response.hovered() {
        ui.painter().rect_filled(rect, 2.0, Color32::from_rgba_unmultiplied(255, 255, 255, 14));
    }
    let mut x = rect.left() + 8.0;
    if folder {
        icons::paint(ui.painter(), Rect::from_center_size(Pos2::new(x + 9.0, rect.center().y), Vec2::splat(18.0)), Icon::Folder, Color32::WHITE, 0.0);
        x += 26.0;
    }
    ui.painter().text(
        Pos2::new(x, rect.center().y),
        egui::Align2::LEFT_CENTER,
        label,
        FontId::proportional(14.0),
        Color32::WHITE,
    );
    response
}

pub fn color_picker(app: &mut App, ui: &mut Ui, state: &ColorPickerState) {
    let color = interface(app);
    ui.horizontal(|ui| {
        ui.label(egui::RichText::new("Цветовая гамма").color(Color32::WHITE));
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if icon_button(ui, 18.0, Icon::Close, Color32::WHITE, 0.0).clicked() {
                update(app, Message::DialogDismiss);
            }
        });
    });
    ui.horizontal(|ui| {
        sv_area(app, ui, state);
        ui.add_space(8.0);
        hue_area(app, ui, state);
    });
    let preview = state.hsv.to_theme();
    let (r, g, b, _) = preview.rgba();
    ui.horizontal(|ui| {
        let (rect, _) = ui.allocate_exact_size(Vec2::splat(36.0), Sense::hover());
        ui.painter().rect_filled(rect, 0.0, Color32::from_rgb(r, g, b));
        ui.painter().rect_stroke(rect, 0.0, Stroke::new(1.0, Color32::WHITE), egui::StrokeKind::Inside);
        ui.add_space(10.0);
        ui.label(egui::RichText::new(preview.to_hex()).color(Color32::WHITE));
    });
    ui.add_space(8.0);
    ui.horizontal(|ui| {
        if action_button(ui, "Применить", color).clicked() {
            update(app, Message::ColorPickerApply);
        }
        if plain_button(ui, "Отмена").clicked() {
            update(app, Message::ColorPickerCancel);
        }
        ui.with_layout(Layout::right_to_left(Align::Center), |ui| {
            if plain_button(ui, "Назад").clicked() {
                update(app, Message::ColorPickerCancel);
            }
        });
    });
}

fn sv_area(app: &mut App, ui: &mut Ui, state: &ColorPickerState) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(260.0, 180.0), Sense::click_and_drag());
    let cols = 60usize;
    let rows = 40usize;
    for y in 0..rows {
        let v = 1.0 - y as f32 / (rows - 1) as f32;
        for x in 0..cols {
            let s = x as f32 / (cols - 1) as f32;
            let (r, g, b) = hsv_to_rgb(state.hsv.h, s, v);
            let cell = Rect::from_min_size(
                Pos2::new(rect.left() + rect.width() * x as f32 / cols as f32, rect.top() + rect.height() * y as f32 / rows as f32),
                Vec2::new(rect.width() / cols as f32 + 1.0, rect.height() / rows as f32 + 1.0),
            );
            ui.painter().rect_filled(cell, 0.0, Color32::from_rgb(r, g, b));
        }
    }
    let marker = Pos2::new(
        rect.left() + state.hsv.s * rect.width(),
        rect.top() + (1.0 - state.hsv.v) * rect.height(),
    );
    ui.painter().circle_stroke(marker, 6.0, Stroke::new(2.0, Color32::WHITE));
    ui.painter().circle_stroke(marker, 7.0, Stroke::new(1.0, Color32::BLACK));
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let s = ((pos.x - rect.left()) / rect.width()).clamp(0.0, 1.0);
            let v = 1.0 - ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0);
            update(app, Message::ColorPickerSvChanged(s, v));
        }
    }
    if response.drag_stopped() {
        update(app, Message::ColorPickerDragEnd);
    }
}

fn hue_area(app: &mut App, ui: &mut Ui, state: &ColorPickerState) {
    let (rect, response) = ui.allocate_exact_size(Vec2::new(22.0, 180.0), Sense::click_and_drag());
    let strips = 120usize;
    for i in 0..strips {
        let y0 = rect.top() + rect.height() * i as f32 / strips as f32;
        let y1 = rect.top() + rect.height() * (i + 1) as f32 / strips as f32;
        let hue = 360.0 * i as f32 / strips as f32;
        let (r, g, b) = hsv_to_rgb(hue, 1.0, 1.0);
        ui.painter().rect_filled(
            Rect::from_min_max(Pos2::new(rect.left(), y0), Pos2::new(rect.right(), y1)),
            0.0,
            Color32::from_rgb(r, g, b),
        );
    }
    let y = rect.top() + (state.hsv.h.rem_euclid(360.0) / 360.0) * rect.height();
    ui.painter().line_segment([Pos2::new(rect.left(), y), Pos2::new(rect.right(), y)], Stroke::new(2.0, Color32::WHITE));
    if response.dragged() || response.clicked() {
        if let Some(pos) = response.interact_pointer_pos() {
            let h = ((pos.y - rect.top()) / rect.height()).clamp(0.0, 1.0) * 360.0;
            update(app, Message::ColorPickerHueChanged(h));
        }
    }
    if response.drag_stopped() {
        update(app, Message::ColorPickerDragEnd);
    }
}

pub fn hotkeys(app: &mut App, ui: &mut Ui, state: &HotkeysCaptureState) {
    let color = interface(app);
    let current = app
        .settings
        .hotkeys
        .get(&state.action)
        .map(HotkeyBinding::to_string)
        .unwrap_or_else(|| "не назначена".to_owned());
    ui.vertical_centered(|ui| {
        ui.label(egui::RichText::new("Нажмите любую клавишу/сочетание клавиш").color(Color32::WHITE));
        ui.label(egui::RichText::new(format!("Действие: {}", hotkey_label(state.action))).color(Color32::WHITE));
        ui.label(egui::RichText::new(format!("Сейчас: {current}")).color(color));
        muted_text(ui, "Esc — отмена, любая другая — назначить");
        ui.add_space(8.0);
        if action_button(ui, "Убрать", color).clicked() {
            update(app, Message::HotkeyCaptured(None));
        }
        if plain_button(ui, "Отмена").clicked() {
            update(app, Message::DialogDismiss);
        }
    });
}

fn hotkey_label(action: HotkeyAction) -> &'static str {
    match action {
        HotkeyAction::Shuffle => "Перемешать",
        HotkeyAction::Previous => "Предыдущий",
        HotkeyAction::PlayPause => "Воспроизведение",
        HotkeyAction::Next => "Следующий",
        HotkeyAction::Repeat => "Повторить",
        HotkeyAction::Rewind => "Назад на 5 секунд",
        HotkeyAction::Forward => "Вперёд на 5 секунд",
        HotkeyAction::VolumeDown => "Тише",
        HotkeyAction::VolumeUp => "Громче",
    }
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
