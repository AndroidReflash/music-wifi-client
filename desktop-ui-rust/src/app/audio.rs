use std::thread;

use super::{App, Message};



pub fn eq_gains(app: &App) -> Vec<f32> {
    let len = app.sound.eq_bands_hz.len().max(1);
    let mut gains = app.settings.equalizer.clone();
    gains.resize(len, 0.0);
    gains.truncate(len);
    gains
}


pub fn refresh_output_devices(app: &App) {
    let tx = app.tx.clone();
    thread::spawn(move || {
        let result = player_core::output_devices().map_err(|e| e.to_string());
        let _ = tx.send(Message::OutputDevicesLoaded(result));
    });
}


pub fn set_output_device(app: &App, name: String) {
    let Some(player) = app.playback.player.clone() else {
        let _ = app.tx.send(Message::OutputDeviceApplied(Err("плеер не готов".to_owned())));
        return;
    };
    let tx = app.tx.clone();
    thread::spawn(move || {
        let device = if name.trim().is_empty() { None } else { Some(name) };
        let result = player.set_output_device(device).map_err(|e| e.to_string());
        let _ = tx.send(Message::OutputDeviceApplied(result));
    });
}
