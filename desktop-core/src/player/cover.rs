use image::load_from_memory;
use player_core::track_cover;

#[derive(Clone)]
pub struct CoverImage {
    pub width: usize,
    pub height: usize,
    pub pixels: Vec<u8>,
}

pub fn decode_cover(uri: String) -> Option<CoverImage> {
    let bytes = track_cover(uri).ok().flatten()?;
    let image = load_from_memory(&bytes).ok()?.into_rgba8();
    let (width, height) = image.dimensions();
    Some(CoverImage {
        width: width as usize,
        height: height as usize,
        pixels: image.into_raw(),
    })
}
