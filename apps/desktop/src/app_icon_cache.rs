//! Icons for result rows, loaded lazily (only for rows actually on screen)
//! and cached for the life of the launcher: an app's from its bundle; a
//! file's from its type alone (every `.pdf` shows Finder's PDF icon, so
//! thousands of files cost a few dozen icons, and one file's custom icon or
//! alias arrow doesn't leak onto the others); one for all folders.
//!
//! An icon takes AppKit ~10 ms to draw (the first one ~200 ms), far too
//! long for a keystroke, so missing ones are loaded off the main thread,
//! each on its own (see `LauncherView::load_missing_icons`), and decoded
//! there into GPUI's `RenderImage`. Until it lands a row keeps the icon's
//! place empty, so it fills in rather than swapping from a letter tile.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use cast_engine::SearchHit;
use gpui::RenderImage;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IconKey {
    App(PathBuf),
    /// Lowercase extension; empty for none.
    FileType(String),
    Folder,
}

/// What `hit`'s icon is cached under.
fn icon_key(hit: &SearchHit) -> Option<IconKey> {
    match hit {
        SearchHit::App(app) => Some(IconKey::App(app.path.clone())),
        SearchHit::File(file) if file.is_folder => Some(IconKey::Folder),
        SearchHit::File(file) => {
            let extension = file.path.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
            Some(IconKey::FileType(extension.to_lowercase()))
        }
        SearchHit::Command(_)
        | SearchHit::Calculation(_)
        | SearchHit::Scope(_)
        | SearchHit::WebSearch(_)
        | SearchHit::Text(_) => None,
    }
}

#[derive(Default)]
pub struct AppIconCache {
    /// `None` = loading failed; remembered so we don't retry every frame.
    icons: HashMap<IconKey, Option<Arc<RenderImage>>>,
    /// Being loaded in the background.
    loading: HashSet<IconKey>,
    /// Bumped when the cache is emptied: a load started before is dropped.
    generation: u64,
}

impl AppIconCache {
    /// The icons `hits` need that are neither cached nor loading, marked as
    /// loading now; the caller loads them (`load_icon`) and hands them back.
    pub fn start_missing<'a>(&mut self, hits: impl IntoIterator<Item = &'a SearchHit>) -> Vec<IconKey> {
        let mut missing = Vec::new();
        for key in hits.into_iter().filter_map(icon_key) {
            if !self.icons.contains_key(&key) && self.loading.insert(key.clone()) {
                missing.push(key);
            }
        }
        missing
    }

    pub fn generation(&self) -> u64 {
        self.generation
    }

    /// A background load finished; `false` when it is stale (the cache was
    /// emptied since) and was dropped.
    pub fn finish_load(&mut self, generation: u64, key: IconKey, icon: Option<Arc<RenderImage>>) -> bool {
        if generation != self.generation {
            return false;
        }
        self.loading.remove(&key);
        self.icons.insert(key, icon);
        true
    }

    pub fn get(&self, hit: &SearchHit) -> Option<Arc<RenderImage>> {
        self.icons.get(&icon_key(hit)?).cloned().flatten()
    }

    /// Still on its way: the row leaves the icon's place empty for now.
    pub fn is_loading(&self, hit: &SearchHit) -> bool {
        icon_key(hit).is_some_and(|key| self.loading.contains(&key))
    }

    /// The icon of the app bundle at `path` (the "Open With" list), loaded
    /// on first use.
    pub fn app_icon(&mut self, path: &std::path::Path) -> Option<Arc<RenderImage>> {
        let key = IconKey::App(path.to_path_buf());
        self.icons.entry(key).or_insert_with_key(load_icon).clone()
    }

    /// Empties the cache, handing back the images so their GPU textures can
    /// be dropped too. Icons reload on demand (a few ms each).
    pub fn take_all(&mut self) -> Vec<Arc<RenderImage>> {
        self.generation += 1;
        self.loading.clear();
        self.icons.drain().filter_map(|(_, icon)| icon).collect()
    }
}

/// Blocking (AppKit draws it): run it off the main thread.
#[cfg(target_os = "macos")]
pub fn load_icon(key: &IconKey) -> Option<Arc<RenderImage>> {
    use crate::macos_app_icon::{load_app_icon_png, load_type_icon_png};
    let png = match key {
        IconKey::App(path) => load_app_icon_png(path)?,
        IconKey::Folder => load_type_icon_png("public.folder")?,
        IconKey::FileType(extension) if extension.is_empty() => load_type_icon_png("public.data")?,
        IconKey::FileType(extension) => load_type_icon_png(extension)?,
    };
    decode_png_to_render_image(&png)
}

#[cfg(not(target_os = "macos"))]
pub fn load_icon(_key: &IconKey) -> Option<Arc<RenderImage>> {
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
    use cast_indexing::FileEntry;

    fn file(path: &str, is_folder: bool) -> SearchHit {
        let path = PathBuf::from(path);
        let name = path.file_name().unwrap().to_string_lossy().into_owned();
        SearchHit::File(FileEntry { name, path, is_folder, is_package: false, size: 0, modified: None })
    }

    #[test]
    fn files_share_an_icon_per_type_and_folders_share_one() {
        let key = icon_key;
        assert_eq!(key(&file("/a/x.PDF", false)), key(&file("/b/y.pdf", false)));
        assert_ne!(key(&file("/a/x.pdf", false)), key(&file("/a/x.txt", false)));
        assert_eq!(key(&file("/a/One", true)), key(&file("/b/Two", true)));
    }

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
