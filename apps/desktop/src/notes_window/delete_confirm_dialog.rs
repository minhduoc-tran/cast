//! Every delete in the notes window asks first, in a dialog over the window (drawn by `delete_dialog_view`): a
//! notebook, a tag, a custom status, a note to the Trash or for good, the whole Trash. Return deletes, Esc cancels.

use gpui::{Context, FocusHandle, Window};

use super::NotesWindow;

/// What a delete button (or ⌘⌫) asks about.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum DeleteRequest {
    Notebook(i64),
    Tag(i64),
    Status(i64),
    /// The note goes to the Trash.
    NoteToTrash(i64),
    NotePermanently(i64),
    EmptyTrash,
}

/// The open question: what goes, the words shown, and where the keys go back to.
pub(super) struct DeleteDialog {
    pub request: DeleteRequest,
    pub message: String,
    pub detail: String,
    /// The red button's label.
    pub confirm: &'static str,
    previous_focus: Option<FocusHandle>,
}

impl NotesWindow {
    /// Shows the question for `request` (unless one is already up); the delete runs only if it is answered with
    /// the red button.
    pub(super) fn ask_to_delete(&mut self, request: DeleteRequest, window: &mut Window, cx: &mut Context<Self>) {
        if self.delete_dialog.is_some() {
            return;
        }
        let Some((message, detail)) = self.delete_question(request) else {
            return;
        };
        let strings = self.strings();
        let confirm = match request {
            DeleteRequest::NoteToTrash(_) => strings.delete_tooltip,
            DeleteRequest::EmptyTrash => strings.empty_trash,
            _ => strings.delete_button,
        };
        self.close_popovers();
        let previous_focus = window.focused(cx);
        self.delete_dialog = Some(DeleteDialog { request, message, detail, confirm, previous_focus });
        window.focus(&self.delete_dialog_focus, cx);
        cx.notify();
    }

    /// The dialog's answer: the red button (or Return) deletes, Cancel (or Esc) just closes it.
    pub(super) fn answer_delete_dialog(&mut self, confirmed: bool, window: &mut Window, cx: &mut Context<Self>) {
        let Some(dialog) = self.delete_dialog.take() else {
            return;
        };
        let focus = dialog.previous_focus.unwrap_or_else(|| self.focus.clone());
        window.focus(&focus, cx);
        if confirmed {
            self.delete_now(dialog.request, window, cx);
        }
        cx.notify();
    }

    fn delete_now(&mut self, request: DeleteRequest, window: &mut Window, cx: &mut Context<Self>) {
        // The library may have changed while the sheet was up (it is read again when the window comes back).
        let trashed = |id: i64| self.note(id).map(|note| note.stored.deleted_at.is_some());
        let still_valid = match request {
            DeleteRequest::NoteToTrash(id) => trashed(id) == Some(false) && self.selected_id() == Some(id),
            DeleteRequest::NotePermanently(id) => trashed(id) == Some(true),
            _ => true,
        };
        if !still_valid {
            return;
        }
        match request {
            DeleteRequest::Notebook(id) => self.delete_notebook(id, cx),
            DeleteRequest::Tag(id) => self.delete_tag(id, cx),
            DeleteRequest::Status(id) => self.delete_status(id, cx),
            DeleteRequest::NoteToTrash(id) => self.remove_note(id, false, window, cx),
            DeleteRequest::NotePermanently(id) => self.delete_permanently(id, window, cx),
            DeleteRequest::EmptyTrash => self.empty_trash(cx),
        }
    }

    /// The alert's message and detail, with the name of what goes; `None` if it is already gone.
    fn delete_question(&self, request: DeleteRequest) -> Option<(String, String)> {
        let strings = self.strings();
        let quoted = |template: &str, name: &str| template.replace("{}", name);
        let note_title = |id: i64| {
            let title = self.note(id)?.stored.title.trim().to_owned();
            Some(if title.is_empty() { strings.untitled.to_owned() } else { title })
        };
        Some(match request {
            DeleteRequest::Notebook(id) => {
                let notebook = self.notebooks.iter().find(|notebook| notebook.id == id)?;
                (quoted(strings.ask_delete_notebook, &notebook.name), strings.ask_delete_notebook_detail.to_owned())
            }
            DeleteRequest::Tag(id) => {
                let tag = self.tags.iter().find(|tag| tag.id == id)?;
                (quoted(strings.ask_delete_tag, &tag.name), strings.ask_delete_tag_detail.to_owned())
            }
            DeleteRequest::Status(id) => {
                let status = self.statuses.iter().find(|status| status.id == id)?;
                let name = self.status_name(status);
                (quoted(strings.ask_delete_status, &name), strings.ask_delete_status_detail.to_owned())
            }
            DeleteRequest::NoteToTrash(id) => {
                (quoted(strings.ask_move_to_trash, &note_title(id)?), strings.ask_move_to_trash_detail.to_owned())
            }
            DeleteRequest::NotePermanently(id) => {
                (quoted(strings.ask_delete_permanently, &note_title(id)?), strings.cannot_undo.to_owned())
            }
            DeleteRequest::EmptyTrash => {
                let trashed = self.nav_counts().trash.to_string();
                (strings.ask_empty_trash.to_owned(), quoted(strings.ask_empty_trash_detail, &trashed))
            }
        })
    }
}
