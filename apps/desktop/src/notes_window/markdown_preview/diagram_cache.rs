//! A small LRU of rendered diagrams, keyed by (source hash, theme), so typing elsewhere in a
//! note never re-renders a diagram. Pure data: the rendering and the threads live elsewhere.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

/// Most diagrams kept; the least recently shown one goes first.
const CAPACITY: usize = 32;

/// The window's colours a diagram is drawn in: the dark or light palette, and the line colour
/// (the theme's accent, `0xRRGGBB`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(in crate::notes_window) struct DiagramPalette {
    pub dark: bool,
    pub line: u32,
}

impl DiagramPalette {
    pub fn for_theme(theme: &crate::launcher_theme::LauncherTheme) -> Self {
        let channel = |value: f32| (value.clamp(0., 1.) * 255.).round() as u32;
        let accent = theme.accent;
        Self { dark: theme.is_dark, line: channel(accent.red) << 16 | channel(accent.green) << 8 | channel(accent.blue) }
    }
}

/// What identifies one rendering: the diagram text and the palette used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct DiagramKey {
    source_hash: u64,
    palette: DiagramPalette,
}

impl DiagramKey {
    pub fn new(source: &str, palette: DiagramPalette) -> Self {
        let mut hasher = DefaultHasher::new();
        source.trim().hash(&mut hasher);
        Self { source_hash: hasher.finish(), palette }
    }
}

/// A finished rendering: the SVG as a gpui image and its natural size in logical pixels.
#[derive(Clone)]
pub(super) struct Diagram {
    pub image: Arc<gpui::Image>,
    pub width: f32,
    pub height: f32,
    /// The nodes that can be dragged, by id, each box as fractions (left, top, width, height)
    /// of the image.
    pub nodes: Arc<[(String, [f32; 4])]>,
    /// The diagram's own units across and down the image, to turn a drag into a node shift.
    pub units: (f32, f32),
    /// After a drop, `image` already decoded, so the new drawing shows on the very next frame
    /// instead of the old one lingering while gpui decodes it.
    pub decoded: Option<Arc<gpui::RenderImage>>,
}

/// Where a diagram stands.
#[derive(Clone)]
pub(super) enum DiagramState {
    /// A background render is under way.
    Pending,
    Ready(Diagram),
    /// The parse or render error, one line.
    Failed(Arc<str>),
}

#[derive(Default)]
pub(super) struct DiagramCache {
    entries: HashMap<DiagramKey, (DiagramState, u64)>,
    /// Bumped on every touch; the entry with the smallest stamp is the least recently used.
    clock: u64,
}

impl DiagramCache {
    /// The state of `key`, marking it as just used.
    pub fn get(&mut self, key: DiagramKey) -> Option<DiagramState> {
        self.clock += 1;
        let clock = self.clock;
        let (state, stamp) = self.entries.get_mut(&key)?;
        *stamp = clock;
        Some(state.clone())
    }

    /// Records `state` for `key`, dropping the least recently used entry when full. Returns a
    /// dropped rendering, so the caller can free what gpui decoded from it.
    pub fn put(&mut self, key: DiagramKey, state: DiagramState) -> Option<Diagram> {
        self.clock += 1;
        let mut dropped = None;
        if !self.entries.contains_key(&key) && self.entries.len() >= CAPACITY {
            let oldest = self.entries.iter().min_by_key(|(_, (_, stamp))| *stamp).map(|(key, _)| *key);
            if let Some((DiagramState::Ready(diagram), _)) = oldest.and_then(|oldest| self.entries.remove(&oldest)) {
                dropped = Some(diagram);
            }
        }
        self.entries.insert(key, (state, self.clock));
        dropped
    }

    #[cfg(test)]
    fn len(&self) -> usize {
        self.entries.len()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const PALETTE: DiagramPalette = DiagramPalette { dark: false, line: 0 };

    fn failed(text: &str) -> DiagramState {
        DiagramState::Failed(text.into())
    }

    #[test]
    fn the_key_depends_on_the_source_and_the_theme_but_not_surrounding_blank_lines() {
        let palette = |dark, line| DiagramPalette { dark, line };
        let light = DiagramKey::new("flowchart TD\n A-->B", palette(false, 1));
        assert_eq!(light, DiagramKey::new("\nflowchart TD\n A-->B\n\n", palette(false, 1)));
        assert_ne!(light, DiagramKey::new("flowchart TD\n A-->C", palette(false, 1)));
        assert_ne!(light, DiagramKey::new("flowchart TD\n A-->B", palette(true, 1)));
        assert_ne!(light, DiagramKey::new("flowchart TD\n A-->B", palette(false, 2)));
    }

    #[test]
    fn a_stored_state_is_found_again() {
        let mut cache = DiagramCache::default();
        let key = DiagramKey::new("a", PALETTE);
        assert!(cache.get(key).is_none());
        cache.put(key, DiagramState::Pending);
        assert!(matches!(cache.get(key), Some(DiagramState::Pending)));
        cache.put(key, failed("boom"));
        assert!(matches!(cache.get(key), Some(DiagramState::Failed(message)) if &*message == "boom"));
    }

    #[test]
    fn the_least_recently_used_entry_goes_when_full() {
        let mut cache = DiagramCache::default();
        let key = |n: usize| DiagramKey::new(&n.to_string(), PALETTE);
        for n in 0..CAPACITY {
            cache.put(key(n), failed("x"));
        }
        // Touch the oldest so the second oldest is the one to go.
        assert!(cache.get(key(0)).is_some());
        cache.put(key(CAPACITY), failed("x"));
        assert_eq!(cache.len(), CAPACITY);
        assert!(cache.get(key(0)).is_some());
        assert!(cache.get(key(1)).is_none());
        assert!(cache.get(key(CAPACITY)).is_some());
    }
}
