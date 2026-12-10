// Modified for cast: new file. Read-only caret facts for popups that follow the caret.

use crate::editable_text::EditableTextState;
use gpui::{Bounds, Context, EntityInputHandler, Pixels, Window};
use std::ops::Range;

impl EditableTextState {
    /// The caret's UTF-8 byte offset, or `None` while text is selected.
    pub fn caret_byte_offset(&self) -> Option<usize> {
        let range = self.selected_byte_range();
        (range.start == range.end).then_some(range.start)
    }

    /// The selection as a UTF-8 byte range in logical order (empty: just the caret).
    pub fn selection_byte_range(&self) -> Range<usize> {
        self.selected_byte_range()
    }

    /// Selects the UTF-8 byte `range`, the caret at its end (a caret when it is empty).
    pub fn select_byte_range(&mut self, range: Range<usize>, cx: &mut Context<Self>) {
        self.move_to(range.start, cx);
        if range.end != range.start {
            self.select_to(range.end, cx);
        }
    }

    /// True while an input method (Telex, kana, ...) holds uncommitted text.
    pub fn is_composing(&self) -> bool {
        self.marked_range().is_some()
    }

    /// The box of a caret placed at byte `offset`, in window coordinates, or `None`
    /// when the text changed since the last layout (it is laid out while painting,
    /// so for the frame right after an edit; ask again on the next frame).
    pub fn bounds_at_byte(
        &mut self,
        offset: usize,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Option<Bounds<Pixels>> {
        let utf16 = self.as_str().get(..offset)?.encode_utf16().count();
        let origin = Bounds { origin: self.layout_data.text_origin, size: Default::default() };
        self.bounds_for_range(utf16..utf16, origin, window, cx)
    }
}
