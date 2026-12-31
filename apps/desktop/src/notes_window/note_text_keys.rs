//! Keys that edit the note's text beyond typing: Enter carries a list on or keeps a code line's indent,
//! Tab and Shift+Tab nest list items or indent lines (never a raw tab character, which the editor's
//! font has no glyph for).

use std::ops::Range;
use std::rc::Rc;

use cast_notes::{
    InlineFormat, TextEdit, backspace_edit, continue_code_indent, continue_list, indent_lines, open_code_line_below,
    toggle_format, toggle_tasks, typed_edit,
};
use gpui::{Context, Entity, Focusable, Window};
use gpui_ce_elements::editable_text::{EditableTextState, TypedEdit, TypingRule};

use super::NotesWindow;

/// What a typed letter goes through: brackets and quotes close themselves.
pub(super) fn note_typing_rule() -> TypingRule {
    Rc::new(|text, selection, typed| {
        let mut letters = typed.chars();
        let letter = letters.next().filter(|_| letters.next().is_none())?;
        let TextEdit { range, text, selection } = typed_edit(text, selection, letter)?;
        Some(TypedEdit { range, text, selection })
    })
}

/// Makes `edit` (one undo step). `false` if an input method held it off.
pub(super) fn apply_edit(input: &Entity<EditableTextState>, edit: TextEdit, cx: &mut Context<NotesWindow>) -> bool {
    input.update(cx, |input, cx| {
        let moves_only = edit.range.is_empty() && edit.text.is_empty();
        let done = moves_only || input.edit_range_and_place_caret(edit.range, &edit.text, edit.selection.start, cx);
        if done {
            input.select_byte_range(edit.selection, cx);
        }
        done
    })
}

impl NotesWindow {
    /// The note's text field when it is shown, focused, not in the Trash and no input method is composing.
    fn typing_input(&self, window: &Window, cx: &Context<Self>) -> Option<Entity<EditableTextState>> {
        let open = self.open_note.as_ref().filter(|_| self.editor_mode.shows_text())?;
        self.note(open.id).filter(|note| note.stored.deleted_at.is_none())?;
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
            apply_edit(&input, edit, cx);
        }
        true
    }

    /// A key that rewrites the text around the selection (bold, a line moved…), while it is typed in.
    pub(super) fn edit_text(
        &mut self,
        window: &Window,
        cx: &mut Context<Self>,
        edit: impl FnOnce(&str, Range<usize>) -> Option<TextEdit>,
    ) -> bool {
        let Some(input) = self.typing_input(window, cx) else {
            return false;
        };
        let state = input.read(cx);
        let edit = edit(state.as_str(), state.selection_byte_range());
        edit.is_some_and(|edit| apply_edit(&input, edit, cx))
    }

    pub(super) fn toggle_format(&mut self, format: InlineFormat, window: &Window, cx: &mut Context<Self>) {
        self.edit_text(window, cx, |text, selection| toggle_format(text, selection, format));
    }

    /// ⌘Enter: to-dos tick; a code line opens another below it.
    pub(super) fn tick_or_open_line(&mut self, window: &Window, cx: &mut Context<Self>) {
        self.edit_text(window, cx, |text, selection| {
            open_code_line_below(text, selection.end).or_else(|| toggle_tasks(text, selection))
        });
    }

    /// ⌫ between a pair, or in a code line's indent. `false` when it should just delete.
    pub(super) fn backspace_pair(&mut self, window: &Window, cx: &mut Context<Self>) -> bool {
        self.edit_text(window, cx, |text, selection| {
            selection.is_empty().then(|| backspace_edit(text, selection.start)).flatten()
        })
    }
}
