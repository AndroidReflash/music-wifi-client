use crate::event::LoopEvent;

use super::devices_flow::DevicesFlow;
use super::dispatch::Dispatch;
use super::folder_flow::FolderFlow;
use super::notices_flow::NoticesFlow;
use super::runtime::App;

pub(crate) struct EventsFlow;

impl EventsFlow {
    pub(crate) fn handle_loop(
        app: &mut App,
        event: LoopEvent,
    ) {
        match event {
            LoopEvent::Input(event) => {
                Dispatch::handle_loop_input(app, event);
            }
            LoopEvent::Wake => {
                NoticesFlow::drain(app);
            }
            LoopEvent::Devices(result) => {
                DevicesFlow::loaded(app, result);
            }
            LoopEvent::FolderListed { path, result } => {
                FolderFlow::folder_listed(app, path, result);
            }
            LoopEvent::CoverLoaded {
                index,
                image,
                generation,
            } => {
                app.cover.loaded(index, image, generation);
            }
            LoopEvent::InputFailed(error) => {
                app.error = Some(error);
                app.running = false;
            }
        }
    }
}
