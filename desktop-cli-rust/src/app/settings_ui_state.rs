use std::fs::read_dir;
use std::path::{Path, PathBuf};
use std::sync::mpsc::Sender;
use std::thread;

use crate::event::LoopEvent;

pub struct SettingsUiState {
    pub(crate) selected: usize,
    pub(crate) first: usize,
    pub(crate) folder_path: PathBuf,
    pub(crate) folder_entries: Vec<PathBuf>,
    pub(crate) folder_loading: bool,
    pub(crate) folder_selected: usize,
    pub(crate) folder_first: usize,
    pub(crate) server_input: String,
}

impl SettingsUiState {
    pub(crate) fn new() -> Self {
        Self {
            selected: 0,
            first: 0,
            folder_path: PathBuf::new(),
            folder_entries: Vec::new(),
            folder_loading: false,
            folder_selected: 0,
            folder_first: 0,
            server_input: String::new(),
        }
    }

    pub(crate) fn open_server_input(&mut self, current: &str) {
        self.server_input = current.trim().to_owned();
    }

    pub(crate) fn open_folder_picker(
        &mut self,
        current_folder: &str,
    ) {
        let current = if current_folder.trim().is_empty() {
            std::env::var_os("HOME")
                .map(PathBuf::from)
                .unwrap_or_else(|| PathBuf::from("/"))
        } else {
            PathBuf::from(current_folder.trim())
        };
        self.folder_path = current;
        self.folder_entries.clear();
        self.folder_selected = 0;
        self.folder_first = 0;
        self.folder_loading = false;
    }

    pub(crate) fn folder_total_rows(&self) -> usize {
        let parent =
            usize::from(self.folder_path.parent().is_some());
        self.folder_entries.len() + parent
    }

    pub(crate) fn request_folder_list(
        &mut self,
        sender: &Sender<LoopEvent>,
    ) -> Option<String> {
        if self.folder_loading {
            return None;
        }
        self.folder_loading = true;
        let path = self.folder_path.clone();
        let sender = sender.clone();
        let spawned = thread::Builder::new()
            .name("musicwifi-cli-folder".to_owned())
            .spawn(move || {
                let result = list_folders(&path);
                drop(sender.send(LoopEvent::FolderListed {
                    path,
                    result,
                }));
            });
        if let Err(error) = spawned {
            self.folder_loading = false;
            return Some(format!("folder thread failed: {error}"));
        }
        None
    }

    pub(crate) fn folder_listed(
        &mut self,
        path: PathBuf,
        result: Result<Vec<PathBuf>, String>,
    ) -> Option<String> {
        if path != self.folder_path {
            return None;
        }
        self.folder_loading = false;
        match result {
            Ok(entries) => {
                self.folder_entries = entries;
                self.folder_selected = 0;
                self.folder_first = 0;
                None
            }
            Err(error) => {
                self.folder_entries.clear();
                Some(error)
            }
        }
    }

    pub(crate) fn selected_folder_entry(&self) -> Option<PathBuf> {
        let total = self.folder_total_rows();
        if total == 0 || self.folder_selected >= total {
            return None;
        }
        let parent_exists = self.folder_path.parent().is_some();
        if parent_exists && self.folder_selected == 0 {
            return self.folder_path.parent().map(Path::to_path_buf);
        }
        let offset = usize::from(parent_exists);
        let index = self.folder_selected.saturating_sub(offset);
        self.folder_entries.get(index).cloned()
    }
}

fn list_folders(path: &Path) -> Result<Vec<PathBuf>, String> {
    let mut dirs = Vec::new();
    let entries = read_dir(path).map_err(|error| error.to_string())?;
    for entry in entries {
        let entry = entry.map_err(|error| error.to_string())?;
        let entry_path = entry.path();
        if !entry_path.is_dir() {
            continue;
        }
        let name = entry_path
            .file_name()
            .and_then(|name| name.to_str())
            .unwrap_or("");
        if !name.starts_with('.') {
            dirs.push(entry_path);
        }
    }
    dirs.sort();
    Ok(dirs)
}
