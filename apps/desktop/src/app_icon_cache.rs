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
//!
//! GPUI samples without mipmaps. Prepare each bitmap at its final device
//! pixel size on the worker so the GPU can draw it one-to-one.

use std::collections::{HashMap, HashSet};
use std::path::PathBuf;
use std::sync::Arc;

use cast_engine::{PluginOffer, SearchHit};
use gpui::RenderImage;

#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub enum IconKey {
    /// An extension that is not installed.
    Offer(PluginOffer),
    App(PathBuf),
    /// Lowercase extension; empty for none.
    FileType(String),
    Folder,
}

/// What `hit`'s icon is cached under.
fn icon_key(hit: &SearchHit) -> Option<IconKey> {
    match hit {
        SearchHit::Plugin(cmd) => Some(IconKey::App(cmd.app.path.clone())),
        SearchHit::App(app) => Some(IconKey::App(app.path.clone())),
        SearchHit::File(file) if file.is_folder => Some(IconKey::Folder),
        SearchHit::File(file) => {
            let extension = file.path.extension().and_then(|ext| ext.to_str()).unwrap_or_default();
            Some(IconKey::FileType(extension.to_lowercase()))
        }
        SearchHit::Update(update) => update.app.clone().map(IconKey::App),
        SearchHit::InstallPlugin(offer) => Some(IconKey::Offer(offer.clone())),
        SearchHit::Command(_)
        | SearchHit::Calculation(_)
        | SearchHit::Scope(_)
        | SearchHit::OpenUrl(_)
        | SearchHit::WebSearch(_)
        | SearchHit::Text(_) => None,
    }
}

/// Row, running-app strip and detail header, sorted by device pixels.
pub type IconSizes = [u32; 3];

pub struct IconImages(Vec<(u32, Arc<RenderImage>)>);

impl IconImages {
    /// The smallest image at least `pixels` wide (else the biggest).
    fn for_pixels(&self, pixels: u32) -> Option<Arc<RenderImage>> {
        let fits = self.0.iter().find(|(size, _)| *size >= pixels);
        fits.or(self.0.last()).map(|(_, image)| image.clone())
    }
}

pub struct AppIconCache {
    /// `None` = loading failed; remembered so we don't retry every frame.
    icons: HashMap<IconKey, Option<IconImages>>,
    /// Being loaded in the background.
    loading: HashSet<IconKey>,
    /// Bumped when the cache is emptied: a load started before is dropped.
    generation: u64,
    /// The window's pixels per point, to pick an icon's size by.
    scale_factor: f32,
    sizes: IconSizes,
}

impl Default for AppIconCache {
    fn default() -> Self {
        Self { icons: HashMap::new(), loading: HashSet::new(), generation: 0, scale_factor: 1., sizes: [0; 3] }
    }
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
    pub fn finish_load(&mut self, generation: u64, key: IconKey, icon: Option<IconImages>) -> bool {
        if generation != self.generation {
            return false;
        }
        self.loading.remove(&key);
        self.icons.insert(key, icon);
        true
    }

    /// Retire old GPU textures and in-flight loads only if the required
    /// bitmaps change (moving between displays or editing Appearance).
    pub fn configure(&mut self, scale_factor: f32, points: [f32; 3]) -> Vec<Arc<RenderImage>> {
        self.scale_factor = scale_factor;
        let mut sizes = points.map(|size| self.device_pixels(size));
        sizes.sort_unstable();
        if sizes == self.sizes {
            return Vec::new();
        }
        self.sizes = sizes;
        self.take_all()
    }

    fn device_pixels(&self, points: f32) -> u32 {
        (points * self.scale_factor).round().max(1.) as u32
    }

    pub fn sizes(&self) -> IconSizes {
        self.sizes
    }

    /// `hit`'s icon for a `size`-point slot.
    pub fn get(&self, hit: &SearchHit, size: f32) -> Option<Arc<RenderImage>> {
        self.icons.get(&icon_key(hit)?)?.as_ref()?.for_pixels(self.device_pixels(size))
    }

    /// Still on its way: the row leaves the icon's place empty for now.
    pub fn is_loading(&self, hit: &SearchHit) -> bool {
        icon_key(hit).is_some_and(|key| self.loading.contains(&key))
    }

    /// The icon of the app bundle at `path` (the "Open With" list), loaded
    /// on first use.
    pub fn app_icon(&mut self, path: &std::path::Path, size: f32) -> Option<Arc<RenderImage>> {
        let key = IconKey::App(path.to_path_buf());
        let pixels = self.device_pixels(size);
        let sizes = self.sizes;
        self.icons.entry(key).or_insert_with_key(|key| load_icon(key, sizes)).as_ref()?.for_pixels(pixels)
    }

    /// Empties the cache, handing back the images so their GPU textures can
    /// be dropped too. Icons reload on demand (a few ms each).
    pub fn take_all(&mut self) -> Vec<Arc<RenderImage>> {
        self.generation += 1;
        self.loading.clear();
        let icons = self.icons.drain().filter_map(|(_, icon)| icon);
        icons.flat_map(|icon| icon.0.into_iter().map(|(_, image)| image)).collect()
    }
}

/// Blocking (AppKit draws it, once per size): run it off the main thread.
#[cfg(target_os = "macos")]
pub fn load_icon(key: &IconKey, sizes: IconSizes) -> Option<IconImages> {
    use crate::macos_app_icon::{load_app_icon_png, load_type_icon_png};
    let load = |pixels| match key {
        IconKey::Offer(offer) => {
            use base64::Engine;
            base64::engine::general_purpose::STANDARD.decode(&offer.icon).ok()
        },
        IconKey::App(path) => load_app_icon_png(path, pixels),
        IconKey::Folder => load_type_icon_png("public.folder", pixels),
        IconKey::FileType(extension) if extension.is_empty() => load_type_icon_png("public.data", pixels),
        IconKey::FileType(extension) => load_type_icon_png(extension, pixels),
    };
    let images: Vec<_> = sizes
        .into_iter()
        .enumerate()
        .filter(|&(i, pixels)| i == 0 || pixels != sizes[i - 1])
        .map(|(_, pixels)| pixels)
        .filter_map(|pixels| Some((pixels, decode_icon(&load(pixels)?, pixels)?)))
        .collect();
    (!images.is_empty()).then_some(IconImages(images))
}

#[cfg(not(target_os = "macos"))]
pub fn load_icon(_key: &IconKey, _sizes: IconSizes) -> Option<IconImages> {
    None
}

/// AppKit supplies the closest representation, sometimes larger than the
/// requested rect. Preserve native pixels when possible and filter in
/// premultiplied alpha otherwise to avoid dark edges on transparent icons.
#[cfg(any(target_os = "macos", test))]
fn decode_icon(png: &[u8], side: u32) -> Option<Arc<RenderImage>> {
    let original = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    if (original.width(), original.height()) == (side, side) {
        return Some(render_image(original.into_rgba8()));
    }
    let mut pixels = original.into_rgba32f();
    for pixel in pixels.pixels_mut() {
        let alpha = pixel[3];
        for channel in &mut pixel.0[..3] {
            *channel *= alpha;
        }
    }
    let mut resized = image::imageops::resize(&pixels, side, side, image::imageops::FilterType::Lanczos3);
    for pixel in resized.pixels_mut() {
        let alpha = pixel[3];
        if alpha > 0. {
            for channel in &mut pixel.0[..3] {
                *channel /= alpha;
            }
        }
    }
    Some(render_image(image::DynamicImage::ImageRgba32F(resized).into_rgba8()))
}

pub(crate) fn decode_png_to_render_image(png: &[u8]) -> Option<Arc<RenderImage>> {
    let pixels = image::load_from_memory_with_format(png, image::ImageFormat::Png).ok()?;
    Some(render_image(pixels.into_rgba8()))
}

/// GPUI draws `RenderImage` frames as BGRA.
fn render_image(mut pixels: image::RgbaImage) -> Arc<RenderImage> {
    for pixel in pixels.pixels_mut() {
        pixel.0.swap(0, 2);
    }
    Arc::new(RenderImage::new(vec![image::Frame::new(pixels)]))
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
    fn the_smallest_icon_at_least_as_big_is_drawn() {
        let image = |side| Arc::new(RenderImage::new(vec![image::Frame::new(image::RgbaImage::new(side, side))]));
        let icon = IconImages([24, 32, 48].map(|side| (side, image(side))).to_vec());
        let side = |pixels| icon.for_pixels(pixels).unwrap().size(0).width.0;
        assert_eq!(side(24), 24);
        assert_eq!(side(28), 32);
        assert_eq!(side(48), 48);
        assert_eq!(side(300), 48);
    }

    #[test]
    fn resampling_keeps_translucent_edges_coloured() {
        let mut png = Vec::new();
        let mut red = image::RgbaImage::new(2, 2);
        red.put_pixel(0, 0, image::Rgba([255, 0, 0, 255]));
        red.write_to(&mut std::io::Cursor::new(&mut png), image::ImageFormat::Png).unwrap();
        let icon = decode_icon(&png, 1).unwrap();
        assert_eq!(icon.as_bytes(0), Some(&[0, 0, 255, 64][..]));
    }

    #[test]
    fn display_changes_retire_old_loads_but_repeated_frames_do_not() {
        let mut cache = AppIconCache::default();
        let slots = [24., 32., 48.];
        cache.configure(1., slots);
        assert_eq!(cache.sizes(), [24, 32, 48]);
        let generation = cache.generation();
        let item = file("note.txt", false);
        let key = cache.start_missing([&item]).pop().unwrap();
        cache.configure(1., slots);
        assert!(cache.is_loading(&item));
        cache.configure(2., slots);
        assert_eq!(cache.sizes(), [48, 64, 96]);
        assert!(!cache.finish_load(generation, key, None));
        assert_eq!(cache.start_missing([&item]).len(), 1);
    }

    #[test]
    fn invalid_bytes_yield_none() {
        assert!(decode_png_to_render_image(b"not a png").is_none());
    }
}
