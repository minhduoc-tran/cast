//! The preview's text selection, driven from the window: a press in the preview starts it (and takes the
//! keys), the window's capture-phase mouse handlers extend and end the drag (it may leave the preview), ⌘C and
//! ⌘A act on it.

use gpui::{ClipboardItem, Context, KeyDownEvent, MouseDownEvent, MouseMoveEvent, Window};

use super::NotesWindow;

impl NotesWindow {
    pub(super) fn on_preview_press(&mut self, event: &MouseDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        // A task checkbox keeps the focus where it is (it prevents the default).
        if window.default_prevented() {
            return;
        }
        window.focus(&self.preview_focus, cx);
        if let Some(open) = &self.open_note {
            open.preview_selection.press(event.position, event.modifiers.shift, event.click_count);
            cx.notify();
        }
    }

    pub(super) fn on_preview_drag(&mut self, event: &MouseMoveEvent, cx: &mut Context<Self>) {
        if let Some(open) = &self.open_note {
            // No button held: it came up outside the window, so the node stays where it was.
            let dragging_node = if event.dragging() {
                open.diagram_drag.drag(event.position)
            } else {
                open.diagram_drag.cancel()
            };
            if dragging_node {
                cx.notify();
                return;
            }
        }
        if event.dragging() && self.open_note.as_ref().is_some_and(|open| open.preview_selection.drag(event.position)) {
            cx.notify();
        }
    }

    pub(super) fn on_preview_release(&mut self, cx: &mut Context<Self>) {
        let Some(open) = &self.open_note else {
            return;
        };
        open.preview_selection.release();
        if let Some(diagram_move) = open.diagram_drag.release() {
            self.move_diagram_node(diagram_move, cx);
            cx.notify();
        }
    }

    /// ⌘C copies the selected text, ⌘A selects the whole preview.
    pub(super) fn on_preview_key(&mut self, event: &KeyDownEvent, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        let Some(open) = self.open_note.as_ref().filter(|_| keystroke.modifiers.platform && !keystroke.modifiers.shift)
        else {
            return;
        };
        match keystroke.key.as_str() {
            "c" => {
                if let Some(text) = open.preview_selection.selected_text() {
                    cx.write_to_clipboard(ClipboardItem::new_string(text));
                }
            }
            "a" => {
                open.preview_selection.select_all();
                cx.notify();
            }
            _ => return,
        }
        cx.stop_propagation();
    }
}
