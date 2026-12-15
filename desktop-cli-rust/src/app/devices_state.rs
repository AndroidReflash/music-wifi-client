use std::sync::Arc;
use std::sync::mpsc::Sender;
use std::thread;

use player_core::{output_devices, Player};

use crate::event::LoopEvent;

pub struct DevicesState {
    pub(crate) items: Vec<String>,
    pub(crate) loading: bool,
    pub(crate) selected: usize,
    pub(crate) first: usize,
}

impl DevicesState {
    pub(crate) fn new() -> Self {
        Self {
            items: Vec::new(),
            loading: false,
            selected: 0,
            first: 0,
        }
    }

    pub(crate) fn move_selection(&mut self, delta: isize) {
        let total = self.items.len().saturating_add(1);
        if total == 0 {
            return;
        }
        let current = self.selected as isize;
        let last = (total - 1) as isize;
        let next = (current + delta).clamp(0, last);
        self.selected = next as usize;
    }

    pub(crate) fn refresh(
        &mut self,
        sender: &Sender<LoopEvent>,
    ) -> Option<String> {
        if self.loading {
            return None;
        }
        self.loading = true;
        let sender = sender.clone();
        let spawned = thread::Builder::new()
            .name("musicwifi-cli-devices".to_owned())
            .spawn(move || {
                let result = output_devices()
                    .map_err(|error| error.to_string());
                drop(sender.send(LoopEvent::Devices(result)));
            });
        if let Err(error) = spawned {
            self.loading = false;
            return Some(format!(
                "device list thread failed: {error}"
            ));
        }
        None
    }

    pub(crate) fn loaded(
        &mut self,
        result: Result<Vec<String>, String>,
        current: &str,
    ) -> Option<String> {
        self.loading = false;
        match result {
            Ok(items) => {
                self.items = items;
                self.select_current(current);
                None
            }
            Err(error) => Some(error),
        }
    }

    pub(crate) fn select_current(&mut self, current: &str) {
        if current.trim().is_empty() {
            self.selected = 0;
            return;
        }
        let found = self
            .items
            .iter()
            .position(|item| item == current)
            .map(|index| index + 1);
        self.selected = found.unwrap_or(0);
    }

    pub(crate) fn selected_name(&self) -> String {
        if self.selected == 0 {
            String::new()
        } else {
            self.items
                .get(self.selected - 1)
                .cloned()
                .unwrap_or_default()
        }
    }

    pub(crate) fn apply_selected(
        &self,
        player: Option<&Arc<Player>>,
    ) -> Option<String> {
        let name = self.selected_name();
        let Some(player) = player else {
            return None;
        };
        let device = if name.trim().is_empty() {
            None
        } else {
            Some(name)
        };
        player
            .set_output_device(device)
            .err()
            .map(|error| error.to_string())
    }
}
