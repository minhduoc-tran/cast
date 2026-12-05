//! Decoded previews of image clips, for the rows on screen and the detail
//! panel. Like `AppIconCache`: decoded up front (no blank first frame) and
//! emptied while the launcher is hidden.

use std::collections::HashMap;
use std::sync::Arc;

use cast_clipboard::{ClipContent, ClipId, ClipboardHistory};
use gpui::RenderImage;

use crate::app_icon_cache::decode_png_to_render_image;

#[derive(Default)]
pub struct ClipThumbnailCache {
    /// `None` = decoding failed; remembered so it isn't retried every frame.
    previews: HashMap<ClipId, Option<Arc<RenderImage>>>,
}

impl ClipThumbnailCache {
    /// Decodes any missing previews among `ids` (text clips are skipped).
    pub fn preload(&mut self, ids: impl IntoIterator<Item = ClipId>, history: &ClipboardHistory) {
        for id in ids {
            if self.previews.contains_key(&id) {
                continue;
            }
            if let Some(ClipContent::Image(image)) = history.get(id).map(|entry| &entry.content) {
                self.previews.insert(id, decode_png_to_render_image(&image.preview_png));
            }
        }
    }

    pub fn get(&self, id: ClipId) -> Option<Arc<RenderImage>> {
        self.previews.get(&id).cloned().flatten()
    }

    /// Empties the cache, handing back the images so their GPU textures can
    /// be dropped too.
    pub fn take_all(&mut self) -> Vec<Arc<RenderImage>> {
        self.previews.drain().filter_map(|(_, preview)| preview).collect()
    }
}
