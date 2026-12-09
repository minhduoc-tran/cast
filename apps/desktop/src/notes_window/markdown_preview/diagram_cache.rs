//! A small LRU of rendered diagrams, keyed by (source hash, theme), so typing elsewhere in a
//! note never re-renders a diagram. Pure data: the rendering and the threads live elsewhere.

use std::collections::HashMap;
use std::hash::{DefaultHasher, Hash, Hasher};
use std::sync::Arc;

/// Most diagrams kept; the least recently shown one goes first.
const CAPACITY: usize = 32;

/// What identifies one rendering: the diagram text and whether the dark palette was used.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub(super) struct DiagramKey {
    source_hash: u64,
    dark: bool,
}

impl DiagramKey {
    pub fn new(source: &str, dark: bool) -> Self {
        let mut hasher = DefaultHasher::new();
        source.trim().hash(&mut hasher);
        Self { source_hash: hasher.finish(), dark }
    }
}

/// A finished rendering: the SVG as a gpui image and its natural size in logical pixels.
#[derive(Clone)]
pub(super) struct Diagram {
    pub image: Arc<gpui::Image>,
    pub width: f32,
    pub height: f32,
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

    /// Records `state` for `key`, dropping the least recently used entry when full. Returns the
    /// image of a dropped rendering, so the caller can free what gpui decoded from it.
    pub fn put(&mut self, key: DiagramKey, state: DiagramState) -> Option<Arc<gpui::Image>> {
        self.clock += 1;
        let mut dropped = None;
        if !self.entries.contains_key(&key) && self.entries.len() >= CAPACITY {
            let oldest = self.entries.iter().min_by_key(|(_, (_, stamp))| *stamp).map(|(key, _)| *key);
            if let Some((DiagramState::Ready(diagram), _)) = oldest.and_then(|oldest| self.entries.remove(&oldest)) {
                dropped = Some(diagram.image);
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

    fn failed(text: &str) -> DiagramState {
        DiagramState::Failed(text.into())
    }

    #[test]
    fn the_key_depends_on_the_source_and_the_theme_but_not_surrounding_blank_lines() {
        let light = DiagramKey::new("flowchart TD\n A-->B", false);
        assert_eq!(light, DiagramKey::new("\nflowchart TD\n A-->B\n\n", false));
        assert_ne!(light, DiagramKey::new("flowchart TD\n A-->C", false));
        assert_ne!(light, DiagramKey::new("flowchart TD\n A-->B", true));
    }

    #[test]
    fn a_stored_state_is_found_again() {
        let mut cache = DiagramCache::default();
        let key = DiagramKey::new("a", false);
        assert!(cache.get(key).is_none());
        cache.put(key, DiagramState::Pending);
        assert!(matches!(cache.get(key), Some(DiagramState::Pending)));
        cache.put(key, failed("boom"));
        assert!(matches!(cache.get(key), Some(DiagramState::Failed(message)) if &*message == "boom"));
    }

    #[test]
    fn the_least_recently_used_entry_goes_when_full() {
        let mut cache = DiagramCache::default();
        let key = |n: usize| DiagramKey::new(&n.to_string(), false);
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
