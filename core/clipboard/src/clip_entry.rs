//! One remembered copy: text or an image, where it came from and when.

use std::sync::Arc;
use std::time::SystemTime;

use cast_matching::fold;

pub type ClipId = u64;

/// Only this much of a text goes into its search key: enough to find any
/// realistic clip, without folding megabytes on every keystroke.
const SEARCH_KEY_MAX_BYTES: usize = 16 * 1024;
/// Row titles are one line; anything longer is cut by the row anyway.
const TITLE_MAX_CHARS: usize = 200;
/// Lets "image" / "ảnh" find copied images.
const IMAGE_SEARCH_WORDS: &str = "image anh";

/// A copied image. `png` is what goes back on the pasteboard; the panels
/// draw `preview_png`, a small copy made once when the image was captured.
#[derive(Debug, Clone)]
pub struct ClipImage {
    pub png: Arc<[u8]>,
    pub preview_png: Arc<[u8]>,
    pub width: u32,
    pub height: u32,
}

#[derive(Debug, Clone)]
pub enum ClipContent {
    Text(String),
    Image(ClipImage),
}

impl ClipContent {
    /// Bytes of the full content (what counts against the memory budget).
    pub fn byte_len(&self) -> usize {
        match self {
            Self::Text(text) => text.len(),
            // A small image is its own preview: the bytes are shared.
            Self::Image(image) if Arc::ptr_eq(&image.png, &image.preview_png) => image.png.len(),
            Self::Image(image) => image.png.len() + image.preview_png.len(),
        }
    }

    pub fn is_image(&self) -> bool {
        matches!(self, Self::Image(_))
    }

    /// Same content, compared cheaply by fingerprint first.
    pub(crate) fn same_as(&self, other: &Self) -> bool {
        match (self, other) {
            (Self::Text(a), Self::Text(b)) => a == b,
            (Self::Image(a), Self::Image(b)) => a.png == b.png,
            _ => false,
        }
    }

    pub(crate) fn fingerprint(&self) -> u64 {
        match self {
            Self::Text(text) => fnv1a(text.as_bytes()),
            Self::Image(image) => fnv1a(&image.png),
        }
    }
}

#[derive(Debug, Clone)]
pub struct ClipEntry {
    pub id: ClipId,
    pub content: ClipContent,
    /// The app in front when the copy was seen, e.g. "Safari".
    pub source_app: Option<String>,
    pub copied_at: SystemTime,
    pub(crate) fingerprint: u64,
    /// Folded text (or "image" words) plus the source app.
    pub(crate) search_key: String,
}

impl ClipEntry {
    pub(crate) fn new(id: ClipId, content: ClipContent, source_app: Option<String>, copied_at: SystemTime) -> Self {
        let fingerprint = content.fingerprint();
        let search_key = search_key(&content, source_app.as_deref());
        Self { id, content, source_app, copied_at, fingerprint, search_key }
    }

    /// The first non-blank line of a text clip, trimmed; `None` for images.
    pub fn text_title(&self) -> Option<String> {
        let ClipContent::Text(text) = &self.content else {
            return None;
        };
        let line = text.lines().map(str::trim).find(|line| !line.is_empty()).unwrap_or_default();
        Some(line.chars().take(TITLE_MAX_CHARS).collect())
    }

    /// Every word of the (already folded) query appears somewhere in the clip.
    pub(crate) fn matches(&self, folded_words: &[String]) -> bool {
        folded_words.iter().all(|word| self.search_key.contains(word.as_str()))
    }
}

fn search_key(content: &ClipContent, source_app: Option<&str>) -> String {
    let body = match content {
        ClipContent::Text(text) => fold(prefix_on_char_boundary(text, SEARCH_KEY_MAX_BYTES)),
        ClipContent::Image(image) => format!("{IMAGE_SEARCH_WORDS} {}x{}", image.width, image.height),
    };
    match source_app {
        Some(app) => format!("{body}\n{}", fold(app)),
        None => body,
    }
}

fn prefix_on_char_boundary(text: &str, max_bytes: usize) -> &str {
    if text.len() <= max_bytes {
        return text;
    }
    let mut end = max_bytes;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    &text[..end]
}

/// FNV-1a: stable, dependency-free and plenty for spotting re-copies.
fn fnv1a(bytes: &[u8]) -> u64 {
    bytes.iter().fold(0xcbf2_9ce4_8422_2325, |hash, &byte| (hash ^ byte as u64).wrapping_mul(0x0100_0000_01b3))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text_entry(text: &str) -> ClipEntry {
        ClipEntry::new(1, ClipContent::Text(text.into()), Some("Ghi chú".into()), SystemTime::UNIX_EPOCH)
    }

    #[test]
    fn title_is_the_first_non_blank_line() {
        assert_eq!(text_entry("\n   \n  hello world \nsecond").text_title().as_deref(), Some("hello world"));
    }

    #[test]
    fn search_ignores_vietnamese_marks_and_covers_the_source_app() {
        let entry = text_entry("Hẹn gặp lúc 3 giờ");
        assert!(entry.matches(&["hen".into(), "gio".into()]));
        assert!(entry.matches(&["ghi chu".into()]));
        assert!(!entry.matches(&["mai".into()]));
    }

    #[test]
    fn long_text_is_cut_on_a_char_boundary() {
        let text = "ả".repeat(SEARCH_KEY_MAX_BYTES);
        let cut = prefix_on_char_boundary(&text, SEARCH_KEY_MAX_BYTES + 1);
        assert!(cut.len() <= SEARCH_KEY_MAX_BYTES + 1);
        assert!(text.is_char_boundary(cut.len()));
    }
}
