//! Keys that edit the note's text beyond typing: Enter carries a list on or keeps a code line's indent,
//! Tab and Shift+Tab nest list items or indent lines (never a raw tab character, which the editor's
//! font has no glyph for).

use cast_notes::{continue_code_indent, continue_list, indent_lines};
use gpui::{Context, Entity, Focusable, Window};
use gpui_ce_elements::editable_text::EditableTextState;

use super::NotesWindow;

impl NotesWindow {
    /// The note's text field when it is shown, focused and no input method is composing.
    fn typing_input(&self, window: &Window, cx: &Context<Self>) -> Option<Entity<EditableTextState>> {
        let open = self.open_note.as_ref().filter(|_| self.editor_mode.shows_text())?;
        let input = open.input.clone();
        let ready = input.focus_handle(cx).is_focused(window) && !input.read(cx).is_composing();
        ready.then_some(input)
    }

    /// Enter in the note's text on a list, to-do or quote line: the next line gets the marker, or an
    /// empty item ends the list; in a code block the new line keeps the indent. `false` when Enter
    /// should just break the line.
    pub(super) fn continue_list_on_enter(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(input) = self.typing_input(window, cx) else {
            return false;
        };
        let edit = {
            let state = input.read(cx);
            state.caret_byte_offset().and_then(|caret| {
                let text = state.as_str();
                continue_list(text, caret).or_else(|| continue_code_indent(text, caret))
            })
        };
        let Some(edit) = edit else {
            return false;
        };
        // Refused while an input method holds marked text: Enter then does its usual job.
        input.update(cx, |input, cx| input.edit_range_and_place_caret(edit.range, &edit.text, edit.caret, cx))
    }

    /// Tab (`out`: Shift+Tab) in the note's text. `false` when the text is not being typed in.
    pub(super) fn indent_on_tab(&mut self, out: bool, window: &Window, cx: &mut Context<Self>) -> bool {
        let Some(input) = self.typing_input(window, cx) else {
            return false;
        };
        let edit = {
            let state = input.read(cx);
            indent_lines(state.as_str(), state.selection_byte_range(), out)
        };
        // Nothing to move (Shift+Tab at the margin): the key is still taken, no tab is typed.
        if let Some(edit) = edit {
            input.update(cx, |input, cx| {
                if input.edit_range_and_place_caret(edit.range, &edit.text, edit.selection.start, cx) {
                    input.select_byte_range(edit.selection, cx);
                }
            });
        }
        true
    }
}
