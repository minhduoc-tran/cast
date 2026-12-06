//! The clip list, newest first, kept in memory only (nothing is written to
//! disk). Copying something already in the list moves it back to the top
//! instead of adding a duplicate; the oldest clips go once a limit is hit.

use std::time::SystemTime;

use cast_matching::fold;

use crate::clip_entry::{ClipContent, ClipEntry, ClipId, ClipImage};

/// Bigger texts are not remembered at all: a cut-down copy would paste
/// something other than what was copied.
pub const MAX_TEXT_BYTES: usize = 256 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct HistoryLimits {
    pub max_texts: usize,
    pub max_images: usize,
    /// Images are the heavy part: their total size is capped too.
    pub max_image_bytes: usize,
}

impl Default for HistoryLimits {
    fn default() -> Self {
        Self { max_texts: 100, max_images: 20, max_image_bytes: 64 * 1024 * 1024 }
    }
}

#[derive(Debug, Default)]
pub struct ClipboardHistory {
    /// Newest first.
    entries: Vec<ClipEntry>,
    next_id: ClipId,
    limits: HistoryLimits,
}

impl ClipboardHistory {
    pub fn new(limits: HistoryLimits) -> Self {
        Self { entries: Vec::new(), next_id: 0, limits }
    }

    pub fn len(&self) -> usize {
        self.entries.len()
    }

    pub fn is_empty(&self) -> bool {
        self.entries.is_empty()
    }

    pub fn get(&self, id: ClipId) -> Option<&ClipEntry> {
        self.entries.iter().find(|entry| entry.id == id)
    }

    /// Remembers a copied text. `None` when it is blank or too big to keep.
    pub fn push_text(&mut self, text: String, source_app: Option<String>, now: SystemTime) -> Option<ClipId> {
        if text.trim().is_empty() || text.len() > MAX_TEXT_BYTES {
            return None;
        }
        Some(self.push(ClipContent::Text(text), source_app, now))
    }

    /// Remembers a copied image. `None` when it alone is over the byte budget.
    pub fn push_image(&mut self, image: ClipImage, source_app: Option<String>, now: SystemTime) -> Option<ClipId> {
        let content = ClipContent::Image(image);
        if content.byte_len() > self.limits.max_image_bytes {
            return None;
        }
        Some(self.push(content, source_app, now))
    }

    /// Moves a clip back to the top (it was just pasted again).
    pub fn promote(&mut self, id: ClipId, now: SystemTime) -> bool {
        let Some(index) = self.position(id) else {
            return false;
        };
        let mut entry = self.entries.remove(index);
        entry.copied_at = now;
        self.entries.insert(0, entry);
        true
    }

    pub fn remove(&mut self, id: ClipId) -> bool {
        let Some(index) = self.position(id) else {
            return false;
        };
        self.entries.remove(index);
        true
    }

    /// Forgets every clip (ids keep counting, so an old one never comes back).
    pub fn clear(&mut self) {
        self.entries.clear();
    }

    /// Clips containing every word of `query` (marks optional), newest
    /// first; all of them for a blank query.
    pub fn search(&self, query: &str) -> Vec<ClipId> {
        let folded = fold(query);
        let words: Vec<String> = folded.split_whitespace().map(str::to_owned).collect();
        self.entries.iter().filter(|entry| entry.matches(&words)).map(|entry| entry.id).collect()
    }

    fn position(&self, id: ClipId) -> Option<usize> {
        self.entries.iter().position(|entry| entry.id == id)
    }

    fn push(&mut self, content: ClipContent, source_app: Option<String>, now: SystemTime) -> ClipId {
        let fingerprint = content.fingerprint();
        // A re-copy keeps its id, so a selected row stays selected.
        let existing = self
            .entries
            .iter()
            .position(|entry| entry.fingerprint == fingerprint && entry.content.same_as(&content));
        let id = match existing {
            Some(index) => self.entries.remove(index).id,
            None => {
                self.next_id += 1;
                self.next_id
            }
        };
        // Usually the top; an image converted in the background may have
        // been overtaken by a later copy and goes below it.
        let index = self.entries.iter().position(|entry| entry.copied_at <= now).unwrap_or(self.entries.len());
        self.entries.insert(index, ClipEntry::new(id, content, source_app, now));
        self.enforce_limits();
        id
    }

    /// Drops the oldest texts / images past their limits. The newest clip
    /// always stays (`push_image` refused anything over budget on its own).
    fn enforce_limits(&mut self) {
        let (mut texts, mut images, mut image_bytes) = (0, 0, 0);
        let limits = self.limits;
        let mut index = 0;
        self.entries.retain(|entry| {
            let is_newest = index == 0;
            index += 1;
            if entry.content.is_image() {
                images += 1;
                image_bytes += entry.content.byte_len();
                is_newest || (images <= limits.max_images && image_bytes <= limits.max_image_bytes)
            } else {
                texts += 1;
                is_newest || texts <= limits.max_texts
            }
        });
    }
}

#[cfg(test)]
mod tests {
    use std::sync::Arc;
    use std::time::Duration;

    use super::*;

    fn at(seconds: u64) -> SystemTime {
        SystemTime::UNIX_EPOCH + Duration::from_secs(seconds)
    }

    fn image(byte: u8, size: usize) -> ClipImage {
        ClipImage { png: Arc::from(vec![byte; size]), preview_png: Arc::from(vec![]), width: 2, height: 1 }
    }

    fn texts(history: &ClipboardHistory) -> Vec<String> {
        history
            .search("")
            .into_iter()
            .filter_map(|id| history.get(id)?.text_title())
            .collect()
    }

    #[test]
    fn clearing_forgets_every_clip() {
        let mut history = ClipboardHistory::default();
        let first = history.push_text("one".into(), None, at(1)).unwrap();
        history.push_text("two".into(), None, at(2));
        history.clear();
        assert!(history.is_empty());
        assert!(history.get(first).is_none());
        assert_ne!(history.push_text("one".into(), None, at(3)), Some(first));
    }

    #[test]
    fn newest_clip_comes_first() {
        let mut history = ClipboardHistory::default();
        history.push_text("one".into(), None, at(1));
        history.push_text("two".into(), None, at(2));
        assert_eq!(texts(&history), ["two", "one"]);
    }

    #[test]
    fn recopying_moves_the_clip_up_and_keeps_its_id() {
        let mut history = ClipboardHistory::default();
        let first = history.push_text("one".into(), None, at(1)).unwrap();
        history.push_text("two".into(), None, at(2));
        let again = history.push_text("one".into(), Some("Notes".into()), at(3)).unwrap();
        assert_eq!(first, again);
        assert_eq!(texts(&history), ["one", "two"]);
        assert_eq!(history.get(first).unwrap().source_app.as_deref(), Some("Notes"));
    }

    #[test]
    fn blank_and_oversized_texts_are_not_kept() {
        let mut history = ClipboardHistory::default();
        assert!(history.push_text("  \n ".into(), None, at(1)).is_none());
        assert!(history.push_text("x".repeat(MAX_TEXT_BYTES + 1), None, at(1)).is_none());
        assert!(history.is_empty());
    }

    #[test]
    fn oldest_texts_go_past_the_limit() {
        let mut history = ClipboardHistory::new(HistoryLimits { max_texts: 2, ..HistoryLimits::default() });
        for (second, text) in ["a", "b", "c"].into_iter().enumerate() {
            history.push_text(text.into(), None, at(second as u64));
        }
        assert_eq!(texts(&history), ["c", "b"]);
    }

    #[test]
    fn images_are_capped_by_count_and_bytes_without_touching_texts() {
        let limits = HistoryLimits { max_texts: 10, max_images: 2, max_image_bytes: 25 };
        let mut history = ClipboardHistory::new(limits);
        history.push_text("keep".into(), None, at(0));
        let old = history.push_image(image(1, 10), None, at(1)).unwrap();
        let middle = history.push_image(image(2, 10), None, at(2)).unwrap();
        let newest = history.push_image(image(3, 10), None, at(3)).unwrap();
        assert!(history.get(old).is_none(), "third image is over the count");
        assert!(history.get(middle).is_some() && history.get(newest).is_some());
        assert_eq!(texts(&history), ["keep"]);

        // 10 + 20 bytes is over the 25-byte budget: the older one goes.
        history.push_image(image(4, 20), None, at(4)).unwrap();
        assert!(history.get(newest).is_none());
        assert!(history.push_image(image(5, 26), None, at(5)).is_none(), "alone over budget");
    }

    #[test]
    fn search_finds_text_and_images() {
        let mut history = ClipboardHistory::default();
        let note = history.push_text("Địa chỉ: 12 Lê Lợi".into(), None, at(1)).unwrap();
        let shot = history.push_image(image(1, 4), Some("Screenshot".into()), at(2)).unwrap();
        assert_eq!(history.search("le loi"), [note]);
        assert_eq!(history.search("ảnh"), [shot]);
        assert_eq!(history.search("screenshot"), [shot]);
        assert!(history.search("zzz").is_empty());
    }

    #[test]
    fn a_late_image_sorts_by_when_it_was_copied() {
        let mut history = ClipboardHistory::default();
        history.push_text("later text".into(), None, at(5));
        let shot = history.push_image(image(1, 4), None, at(3)).unwrap();
        assert_eq!(history.search(""), [history.search("later")[0], shot]);
    }

    #[test]
    fn promote_and_remove() {
        let mut history = ClipboardHistory::default();
        let one = history.push_text("one".into(), None, at(1)).unwrap();
        history.push_text("two".into(), None, at(2));
        assert!(history.promote(one, at(3)));
        assert_eq!(texts(&history), ["one", "two"]);
        assert!(history.remove(one));
        assert!(!history.remove(one));
        assert_eq!(texts(&history), ["two"]);
    }
}
