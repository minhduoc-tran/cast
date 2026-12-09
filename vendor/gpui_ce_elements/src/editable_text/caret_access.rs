// Modified for cast: new file. Read-only caret facts for popups that follow the caret.

use crate::editable_text::EditableTextState;
use gpui::{Bounds, Context, EntityInputHandler, Pixels, Window};

impl EditableTextState {
    /// The caret's UTF-8 byte offset, or `None` while text is selected.
    pub fn caret_byte_offset(&self) -> Option<usize> {
        let range = self.selected_byte_range();
        (range.start == range.end).then_some(range.start)
    }

    /// True while an input method (Telex, kana, ...) holds uncommitted text.
    pub fn is_composing(&self) -> bool {
        self.marked_range().is_some()
    }

    /// The caret's box in window coordinates as of the last paint, or `None`
    /// while text is selected or nothing was laid out yet.
    pub fn caret_bounds(&mut self, window: &mut Window, cx: &mut Context<Self>) -> Option<Bounds<Pixels>> {
        let caret = self.caret_byte_offset()?;
        let utf16 = self.as_str()[..caret].encode_utf16().count();
        let origin = Bounds { origin: self.layout_data.text_origin, size: Default::default() };
        self.bounds_for_range(utf16..utf16, origin, window, cx)
    }
}
