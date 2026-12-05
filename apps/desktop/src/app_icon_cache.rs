//! Icons for indexed apps, loaded lazily (only for rows actually on screen)
//! and cached by bundle path for the life of the launcher.
//!
//! Icons are decoded here, synchronously, into GPUI's `RenderImage`. Handing
//! GPUI encoded PNG bytes instead makes it decode in the background, so a new
//! icon is blank for its first frame and visibly pops in while typing.

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::Arc;

use cast_indexing::AppEntry;
use gpui::RenderImage;

#[derive(Default)]
pub struct AppIconCache {
    /// `None` = loading failed; remembered so we don't retry every frame.
    icons: HashMap<PathBuf, Option<Arc<RenderImage>>>,
}

impl AppIconCache {
    /// Loads any missing icons for `apps`. Already-cached paths cost nothing.
    pub fn preload<'a>(&mut self, apps: impl IntoIterator<Item = &'a AppEntry>) {
        for app in apps {
            self.icons
                .entry(app.path.clone())
                .or_insert_with(|| load_icon(&app.path));
        }
    }

    pub fn get(&self, app_path: &Path) -> Option<Arc<RenderImage>> {
        self.icons.get(app_path).cloned().flatten()
    }

    /// Empties the cache, handing back the images so their GPU textures can
    /// be dropped too. Icons reload on demand (a few ms each).
    pub fn take_all(&mut self) -> Vec<Arc<RenderImage>> {
        self.icons.drain().filter_map(|(_, icon)| icon).collect()
    }
}

#[cfg(target_os = "macos")]
fn load_icon(app_path: &Path) -> Option<Arc<RenderImage>> {
    let png = crate::macos_app_icon::load_app_icon_png(app_path)?;
    decode_png_to_render_image(&png)
}

#[cfg(not(target_os = "macos"))]
fn load_icon(_app_path: &Path) -> Option<Arc<RenderImage>> {
    None
}

/// GPUI draws `RenderImage` frames as BGRA, so red and blue are swapped
/// after decoding the (RGBA) PNG.
pub(crate) fn decode_png_to_render_image(png: &[u8]) -> Option<Arc<RenderImage>> {
    let mut pixels = image::load_from_memory_with_format(png, image::ImageFormat::Png)
        .ok()?
        .into_rgba8();
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Some(Arc::new(RenderImage::new(vec![image::Frame::new(pixels)])))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn decoding_swaps_rgba_to_bgra() {
        let mut png = Vec::new();
        let red = image::RgbaImage::from_pixel(1, 1, image::Rgba([255, 0, 0, 255]));
        red.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();

        let decoded = decode_png_to_render_image(&png).expect("valid png decodes");
        assert_eq!(decoded.as_bytes(0), Some(&[0u8, 0, 255, 255][..]));
    }

    #[test]
    fn invalid_bytes_yield_none() {
        assert!(decode_png_to_render_image(b"not a png").is_none());
    }
}
