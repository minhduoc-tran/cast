//! The line under the note's title: its notebook (a button for the notebook
//! list), its status, its tags and "Add Tags". Its date is in the toolbar
//! (see `note_editor_toolbar`), so many tags never push it onto a line of its own.

use gpui::{AnyElement, Context, div, prelude::*, px};

use super::NotesWindow;
use cast_storage::StoredNote;

impl NotesWindow {
    pub(super) fn render_meta_row(&self, note: &StoredNote, cx: &mut Context<Self>) -> AnyElement {
        let editable = note.deleted_at.is_none();
        div()
            .flex_none()
            .px(px(26.))
            .pb(px(10.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap_x(px(6.))
            .gap_y(px(2.))
            .child(self.render_notebook_picker(note.notebook_id, cx))
            .child(self.render_status_button(note.status, editable, cx))
            .children(self.render_tag_chips(note, editable, cx))
            .into_any_element()
    }
}
