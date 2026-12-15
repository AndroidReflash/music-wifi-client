use std::sync::mpsc::Sender;
use std::thread;

use desktop_core::player::{decode_cover, CoverImage};
use player_core::TrackData;

use crate::event::LoopEvent;
use crate::ui::RenderedCover;

pub struct CoverState {
    pub(crate) image: Option<CoverImage>,
    pub(crate) for_index: Option<usize>,
    pub(crate) loading: Option<usize>,
    pub(crate) render: Option<RenderedCover>,
    pub(crate) generation: u64,
}

impl CoverState {
    pub(crate) fn new() -> Self {
        Self {
            image: None,
            for_index: None,
            loading: None,
            render: None,
            generation: 0,
        }
    }

    pub(crate) fn reset(&mut self) {
        self.generation = self.generation.wrapping_add(1);
        self.image = None;
        self.for_index = None;
        self.loading = None;
        self.render = None;
    }

    pub(crate) fn loaded(
        &mut self,
        index: usize,
        image: Option<CoverImage>,
        generation: u64,
    ) {
        if self.generation != generation
            || self.loading != Some(index)
        {
            return;
        }
        self.loading = None;
        self.for_index = Some(index);
        self.image = image;
        self.render = None;
    }

    pub(crate) fn maybe_load(
        &mut self,
        enabled: bool,
        current_index: Option<usize>,
        tracks: &[TrackData],
        sender: &Sender<LoopEvent>,
    ) -> Option<String> {
        if !enabled {
            return None;
        }
        let index = current_index?;
        if self.for_index == Some(index)
            || self.loading == Some(index)
        {
            return None;
        }
        let track = tracks.get(index)?;
        if !track.is_local {
            return None;
        }
        let uri = track.track_url.clone();
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        self.loading = Some(index);
        let sender = sender.clone();
        let spawned = thread::Builder::new()
            .name("musicwifi-cli-cover".to_owned())
            .spawn(move || {
                let image = decode_cover(uri);
                drop(sender.send(LoopEvent::CoverLoaded {
                    index,
                    image,
                    generation,
                }));
            });
        if let Err(error) = spawned {
            self.loading = None;
            self.for_index = Some(index);
            return Some(format!("cover thread failed: {error}"));
        }
        None
    }
}
