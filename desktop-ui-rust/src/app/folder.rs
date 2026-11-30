use std::path::PathBuf;
use std::thread;

use super::{App, Message};



pub fn folder_start(app: &App) -> PathBuf {
    let current = if app.settings.folder_address.trim().is_empty() {
        std::env::var_os("HOME").map(PathBuf::from)
    } else {
        Some(PathBuf::from(&app.settings.folder_address))
    };
    current.unwrap_or_else(|| PathBuf::from("/"))
}


pub fn load_folder(app: &App, path: PathBuf) {
    let tx = app.tx.clone();
    thread::spawn(move || {
        let entries = read_folder_sync(path.clone()).1;
        let _ = tx.send(Message::FolderPickerLoaded { path, entries });
    });
}


pub fn read_folder_sync(path: PathBuf) -> (PathBuf, Result<Vec<PathBuf>, String>) {
    let result = std::fs::read_dir(&path)
        .map(|read| {
            let mut dirs = Vec::new();
            for entry in read.flatten() {
                let p = entry.path();
                if p.is_dir() {
                    if let Some(name) = p.file_name().and_then(|n| n.to_str()) {
                        if !name.starts_with('.') {
                            dirs.push(p);
                        }
                    }
                }
            }
            dirs.sort_by(|a, b| a.file_name().cmp(&b.file_name()));
            dirs
        })
        .map_err(|e| e.to_string());
    (path, result)
}


pub fn restart_watcher(app: &mut App) {
    if !app.settings.is_local {
        return;
    }
    app.playback.set_folder(app.settings.folder_address.clone());
    app.tracks.clear();
    app.selected_track = None;
    app.cover = None;
    app.cover_for_index = None;
    app.cover_texture = None;
    app.cover_texture_for = None;
    app.cover_loading = None;
    app.smoothed_bands.clear();
    if let Some(player) = &app.player {
        let _ = player.set_queue(Vec::new(), None);
    }
}
