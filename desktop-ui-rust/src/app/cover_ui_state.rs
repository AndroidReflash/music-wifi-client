use desktop_core::player::CoverImage;
use eframe::egui;

pub struct CoverUiState {
    pub image: Option<CoverImage>,
    pub for_index: Option<usize>,
    pub texture: Option<egui::TextureHandle>,
    pub texture_for: Option<usize>,
    pub loading: Option<usize>,
}

impl CoverUiState {
    pub fn new() -> Self {
        Self {
            image: None,
            for_index: None,
            texture: None,
            texture_for: None,
            loading: None,
        }
    }

    pub fn clear(&mut self) {
        self.image = None;
        self.for_index = None;
        self.texture = None;
        self.texture_for = None;
        self.loading = None;
    }
}
