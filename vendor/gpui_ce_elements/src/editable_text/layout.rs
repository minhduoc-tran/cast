// Modified for cast: hooks for the opt-in highlighter and line-number gutter (see NOTICE.md).
use crate::editable_text::EditableTextState;
use gpui::{Bounds, Context, Pixels, Point, ShapedText, SharedString, Size, TextStyle};
use std::sync::Arc;

/// Data used across successive layout requests to gauge whether layout must be recomputed.
#[derive(Default, Clone, Copy)]
pub(super) struct EditableTextLayoutState {
    /// The last known size of the text, as generated during layout.
    pub size: Option<Size<Pixels>>,
    /// The last seen version of `storage` (for tracking when lines need to be reprocessed during layout)
    pub last_seen_storage_version: u16,
    /// Direction and alignment inputs used for this layout.
    pub options: gpui::TextLayoutOptions,
    /// The text soft-wraps at the width it is laid out in (cast).
    pub wraps: bool,
    /// Prepaint found the document shaped at a width other than the final one: reshape on the next layout (cast).
    pub stale: bool,
    /// Consecutive reshapes forced by `stale`; caps the retries (cast).
    pub relayouts: u8,
}

/// The inputs, besides storage version and layout options, that shaped the cached document.
/// Any change to them must reshape the text rather than reuse the cached size.
#[derive(Clone, PartialEq)]
pub(super) struct EditableTextLayoutKey {
    /// The text style with the effective (placeholder or content) color applied.
    pub text_style: TextStyle,
    pub source: SharedString,
    pub font_size: Pixels,
    pub line_height: Pixels,
    pub supports_multiline: bool,
    pub accepts_input: bool,
    /// Generation of the highlighter that styled the text (cast).
    pub highlight_generation: u32,
    pub glyph_fade: Option<super::typing_motion::GlyphFade>,
}

/// Internal state/result after the element has recomputed layout.
#[derive(Default)]
pub(super) struct EditableTextLayoutResult {
    /// Whether the element supports multiple lines of text
    pub supports_multiline: bool,
    /// Whether the element is currently accepting inputs
    pub accepts_input: bool,
    /// The last seen scroll position and size of the element
    pub scroll_bounds: Bounds<Pixels>,
    /// Window-coordinate origin of the text area used by platform input point queries.
    pub text_origin: Point<Pixels>,
    pub state: EditableTextLayoutState,
    /// The document layout produced by the painter's `prepaint`.
    /// Cached so IME `bounds_for_range` / `character_index_for_point` can evaluate without re-shaping.
    pub document: Option<Arc<ShapedText>>,
    pub line_height: Pixels,
    /// Translation that keeps aligned overflow in the scrollable coordinate space.
    pub document_offset: Point<Pixels>,
    /// The next position the scroll view should move to.
    /// Set by the state in response to user actions.
    pub next_scroll_offset: Option<Point<Pixels>>,
    /// The inputs that produced `document`.
    pub layout_key: Option<EditableTextLayoutKey>,
    /// The documents most recently shaped, newest last (cast): see [`ShapedDocument`].
    pub shaped: Vec<ShapedDocument>,
}

/// A document shaped for one set of layout options (cast). A layout pass measures the text more than once
/// (min/max-content probes, then the definite width), so a re-render with nothing changed would reshape the probe
/// and then find the final width only in a stale cache, painting the probe's (unwrapped) document for a frame. Each
/// pass keeps each, and the final width picks its own before prepaint reads the size.
#[derive(Clone)]
pub(super) struct ShapedDocument {
    pub options: gpui::TextLayoutOptions,
    pub storage_version: u16,
    pub key: EditableTextLayoutKey,
    pub size: Size<Pixels>,
    pub document: Option<Arc<ShapedText>>,
    pub document_offset: Point<Pixels>,
}

/// Taffy measures with max-content, min-content, then the final width: one entry for each.
const SHAPED_KEPT: usize = 3;

impl EditableTextLayoutResult {
    /// Makes the document shaped for exactly these inputs the current one; its size, if there is one.
    pub(super) fn adopt_shaped(
        &mut self,
        options: &gpui::TextLayoutOptions,
        storage_version: u16,
        key: &EditableTextLayoutKey,
    ) -> Option<Size<Pixels>> {
        let ix = self.shaped.iter().rposition(|entry| {
            entry.storage_version == storage_version && entry.options == *options && entry.key == *key
        })?;
        Some(self.make_current(ix))
    }

    /// At prepaint, with the width the text node ended up with: if the last measure run was a probe, switch back to
    /// the document shaped at this width (same text and style). True when the current document is at this width.
    pub(super) fn adopt_shaped_width(&mut self, node_width: Pixels) -> bool {
        let at_width = |options: &gpui::TextLayoutOptions| {
            options.wrap_width.is_some_and(|width| (width - node_width).abs() < gpui::px(0.5))
        };
        if at_width(&self.state.options) {
            return true;
        }
        let (version, key) = (self.state.last_seen_storage_version, self.layout_key.as_ref());
        let found = self.shaped.iter().rposition(|entry| {
            entry.storage_version == version && Some(&entry.key) == key && at_width(&entry.options)
        });
        found.map(|ix| self.make_current(ix)).is_some()
    }

    /// Remembers the document just shaped, dropping what another text or style shaped.
    pub(super) fn remember_shaped(&mut self, mut previous: Vec<ShapedDocument>) {
        let Some(key) = self.layout_key.clone() else { return };
        let version = self.state.last_seen_storage_version;
        let options = self.state.options;
        previous.retain(|entry| entry.storage_version == version && entry.key == key && entry.options != options);
        if previous.len() >= SHAPED_KEPT {
            previous.drain(..=previous.len() - SHAPED_KEPT);
        }
        previous.push(ShapedDocument {
            options: self.state.options,
            storage_version: version,
            key,
            size: self.state.size.unwrap_or_default(),
            document: self.document.clone(),
            document_offset: self.document_offset,
        });
        self.shaped = previous;
    }

    fn make_current(&mut self, ix: usize) -> Size<Pixels> {
        let entry = &self.shaped[ix];
        self.state.options = entry.options;
        self.state.size = Some(entry.size);
        self.state.stale = false;
        self.document = entry.document.clone();
        self.document_offset = entry.document_offset;
        entry.size
    }
}

/// Max forced reshapes in a row; stops a redraw loop if the node width never matches.
const MAX_STALE_RELAYOUTS: u8 = 2;

impl EditableTextState {
    /// Called from prepaint with the final width of the text node (inside the padding). The measure callback can
    /// run several times per layout pass (min/max-content probes, then the definite width) and the last run is not
    /// always the one for the final width, so the cached document may have been shaped unwrapped or at another
    /// width. When that happens, mark the layout stale and redraw once so the next layout reshapes at the right width.
    pub(super) fn flag_stale_wrap(&mut self, node_width: Pixels, cx: &mut Context<Self>) {
        let state = &mut self.layout_data.state;
        if !state.wraps || state.stale || state.size.is_none() {
            return;
        }
        let shaped_at = state.options.wrap_width;
        if shaped_at.is_some_and(|width| (width - node_width).abs() < gpui::px(0.5)) {
            // Right width: the retries are spent per stale episode, not per text version, so a later
            // re-layout whose last measure run was a probe (a re-render, a window activation) can still be fixed.
            state.relayouts = 0;
            return;
        }
        if state.relayouts >= MAX_STALE_RELAYOUTS {
            return;
        }
        state.stale = true;
        state.relayouts += 1;
        let entity = cx.entity();
        cx.defer(move |cx| entity.update(cx, |_state, cx| cx.notify()));
    }
}
