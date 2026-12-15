use std::sync::Arc;

use player_core::Player;

use crate::constants::EQ_NEUTRAL_DB;

pub struct EqualizerState {
    pub(crate) bands_hz: Vec<f32>,
    pub(crate) max_db: f32,
    pub(crate) gains: Vec<f32>,
    pub(crate) selected: usize,
    pub(crate) first: usize,
}

impl EqualizerState {
    pub(crate) fn new(
        bands_hz: Vec<f32>,
        max_db: f32,
        gains: Vec<f32>,
    ) -> Self {
        Self {
            bands_hz,
            max_db,
            gains,
            selected: 0,
            first: 0,
        }
    }

    pub(crate) fn open(&mut self) {
        self.selected = 0;
        self.first = 0;
    }

    pub(crate) fn move_selection(&mut self, delta: isize) {
        if self.gains.is_empty() {
            return;
        }
        let current = self.selected as isize;
        let last = (self.gains.len() - 1) as isize;
        let next = (current + delta).clamp(0, last);
        self.selected = next as usize;
    }

    pub(crate) fn adjust(
        &mut self,
        delta: f32,
        player: Option<&Arc<Player>>,
    ) -> Option<String> {
        let Some(gain) = self.gains.get_mut(self.selected) else {
            return None;
        };
        *gain = (*gain + delta).clamp(-self.max_db, self.max_db);
        self.apply(player)
    }

    pub(crate) fn reset(
        &mut self,
        player: Option<&Arc<Player>>,
    ) -> Option<String> {
        for gain in &mut self.gains {
            *gain = EQ_NEUTRAL_DB;
        }
        self.apply(player)
    }

    pub(crate) fn apply(
        &self,
        player: Option<&Arc<Player>>,
    ) -> Option<String> {
        let Some(player) = player else {
            return None;
        };
        player
            .set_equalizer(self.gains.clone())
            .err()
            .map(|error| error.to_string())
    }
}
