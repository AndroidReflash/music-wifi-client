use std::path::PathBuf;

use crossterm::event::Event;
use desktop_core::player::CoverImage;

pub enum LoopEvent {
    Input(Event),
    Wake,
    Devices(Result<Vec<String>, String>),
    FolderListed {
        path: PathBuf,
        result: Result<Vec<PathBuf>, String>,
    },
    CoverLoaded {
        index: usize,
        image: Option<CoverImage>,
        generation: u64,
    },
    InputFailed(String),
}
