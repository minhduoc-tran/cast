//! The open note's two text fields (title, body): how they are made. A change schedules the save
//! (see `note_flush_saving`).

use gpui::{AppContext, Context, Entity, Subscription};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged};

use super::NotesWindow;
use super::markdown_editor_style::markdown_highlighter;
use super::note_text_keys::note_typing_rule;

/// Which of the open note's fields changed.
#[derive(Clone, Copy)]
pub(super) enum NoteField {
    Title,
    Body,
}

impl NotesWindow {
    /// A text state for `field` of the note being opened, the caret after `text`, scheduling a
    /// save at every change (of whichever note is open then: a recovered note changes its id).
    pub(super) fn new_field(
        &self,
        field: NoteField,
        text: &str,
        cx: &mut Context<Self>,
    ) -> (Entity<EditableTextState>, Subscription) {
        let highlighter = matches!(field, NoteField::Body).then(|| markdown_highlighter(&self.theme, String::new()));
        let input = cx.new(|cx| {
            let mut input = EditableTextState::new(StringStorage::from(text), cx);
            input.move_to(text.len(), cx);
            // The body's edits from the preview (a dropped diagram node, a ticked task) come in
            // while the editor may never have been drawn; they keep their line breaks.
            input.set_multiline(matches!(field, NoteField::Body));
            input.set_highlighter(highlighter, cx);
            input.set_typing_rule(matches!(field, NoteField::Body).then(note_typing_rule));
            input
        });
        let changes = cx.subscribe(&input, move |this, input, _: &TextChanged, cx| {
            // Only the open note's own fields count (not a field still being set up).
            if this.open_note.as_ref().is_some_and(|open| open.input == input || open.title_input == input) {
                this.on_open_note_edited(cx);
                if matches!(field, NoteField::Body) {
                    this.refresh_find(cx);
                }
            }
        });
        // The body's caret moving (not only its text) opens or closes the "/" menu.
        if matches!(field, NoteField::Body) {
            let caret = cx.observe(&input, |this, _, cx| this.refresh_quick_insert(cx));
            return (input, Subscription::join(changes, caret));
        }
        (input, changes)
    }
}
