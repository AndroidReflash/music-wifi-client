pub struct SoundUiState {
    pub output_devices: Vec<String>,
    pub error: Option<String>,
    pub volume_drag: Option<f32>,
    pub eq_bands_hz: Vec<f32>,
    pub eq_max_db: f32,
}

impl SoundUiState {
    pub fn new(
        eq_bands_hz: Vec<f32>,
        eq_max_db: f32,
    ) -> Self {
        Self {
            output_devices: Vec::new(),
            error: None,
            volume_drag: None,
            eq_bands_hz,
            eq_max_db,
        }
    }
}
