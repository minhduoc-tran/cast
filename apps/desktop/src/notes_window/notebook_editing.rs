//! Making, renaming and deleting notebooks from the navigation column: a
//! name field in the row (Enter keeps it, Esc drops it, an empty or taken
//! name stays open with a red border) and a delete, once confirmed
//! (its sub-notebooks go with it, and every note in them to the Trash).

use std::collections::HashSet;

use gpui::{AppContext, Context, Entity, Focusable, Subscription, Window};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged};

use super::NotesWindow;
use super::note_filter::{NoteEntry, NotesFilter, notebook_name_taken};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum DraftTarget {
    /// Under this notebook (`None`: at the top).
    New(Option<i64>),
    Rename(i64),
    /// A tag's name, in the Tags section.
    RenameTag(i64),
    /// A new tag, in the Tags section.
    NewTag,
    /// A new status, in the Status section.
    NewStatus,
    RenameStatus(i64),
}

/// The name being typed.
pub struct NotebookDraft {
    pub target: DraftTarget,
    pub input: Entity<EditableTextState>,
    /// The last Enter was refused (empty or taken), until the text changes.
    pub invalid: bool,
    /// A new notebook's icon, picked before Enter (`None`: the default).
    pub icon: Option<&'static str>,
    _changes: Subscription,
}

impl NotesWindow {
    pub(super) fn start_new_notebook(&mut self, parent: Option<i64>, window: &mut Window, cx: &mut Context<Self>) {
        // The field lives in the nav column, under its parent.
        self.nav_collapsed = false;
        self.list_collapsed = false;
        self.expanded.extend(parent);
        self.begin_draft(DraftTarget::New(parent), String::new(), window, cx);
    }

    pub(super) fn start_rename(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.notebooks.iter().find(|notebook| notebook.id == id).map(|notebook| notebook.name.clone())
        else {
            return;
        };
        self.begin_draft(DraftTarget::Rename(id), name, window, cx);
    }

    pub(super) fn begin_draft(
        &mut self,
        target: DraftTarget,
        name: String,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.close_popovers();
        let input = cx.new(|cx| {
            let mut input = EditableTextState::new(StringStorage::from(name.as_str()), cx);
            input.move_to(name.len(), cx);
            input
        });
        let changes = cx.subscribe(&input, |this, _, _: &TextChanged, cx| {
            if let Some(draft) = &mut this.notebook_draft {
                draft.invalid = false;
                cx.notify();
            }
        });
        window.focus(&input.focus_handle(cx), cx);
        self.notebook_draft = Some(NotebookDraft { target, input, invalid: false, icon: None, _changes: changes });
        cx.notify();
    }

    pub(super) fn cancel_notebook_draft(&mut self) {
        self.notebook_draft = None;
    }

    /// Whether the name field has the keys (Enter and Esc are its).
    pub(super) fn draft_is_focused(&self, window: &Window, cx: &Context<Self>) -> bool {
        self.notebook_draft.as_ref().is_some_and(|draft| draft.input.focus_handle(cx).is_focused(window))
    }

    /// Enter in the name field.
    pub(super) fn commit_notebook_draft(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(draft) = &self.notebook_draft else {
            return;
        };
        let name = draft.input.read(cx).as_str().trim().to_owned();
        let target = draft.target;
        match target {
            DraftTarget::RenameTag(id) => return self.commit_tag_draft(Some(id), &name, window, cx),
            DraftTarget::NewTag => return self.commit_tag_draft(None, &name, window, cx),
            DraftTarget::NewStatus | DraftTarget::RenameStatus(_) => {
                return self.commit_status_draft(target, &name, window, cx);
            }
            DraftTarget::New(_) | DraftTarget::Rename(_) => {}
        }
        let (parent, except) = match target {
            DraftTarget::Rename(id) => {
                let parent = self.notebooks.iter().find(|notebook| notebook.id == id).and_then(|n| n.parent_id);
                (parent, Some(id))
            }
            DraftTarget::New(parent) => (parent, None),
            _ => (None, None),
        };
        let refused = name.is_empty() || notebook_name_taken(&self.notebooks, &name, parent, except);
        let saved = if refused {
            None
        } else {
            match target {
                DraftTarget::New(parent) => self.store.create_notebook(&name, parent).map(|notebook| Some(notebook.id)),
                DraftTarget::Rename(id) => self.store.rename_notebook(id, &name).map(|_| None),
                _ => Ok(None),
            }
            .map_err(|error| eprintln!("cast: could not save the notebook: {error}"))
            .ok()
        };
        let Some(created) = saved else {
            if let Some(draft) = &mut self.notebook_draft {
                draft.invalid = true;
            }
            return cx.notify();
        };
        // The icon picked while naming it.
        if let (Some(id), Some(icon)) = (created, self.notebook_draft.as_ref().and_then(|draft| draft.icon))
            && let Err(error) = self.store.set_notebook_icon(id, Some(icon))
        {
            eprintln!("cast: could not set the icon: {error}");
        }
        self.notebook_draft = None;
        self.reload_notebooks();
        window.focus(&self.focus, cx);
        match created {
            Some(id) => self.set_filter(NotesFilter::Notebook(id), cx),
            None => cx.notify(),
        }
    }

    /// After the store moved notes behind the window's back (a notebook's delete).
    fn reload_notes(&mut self) {
        self.invalidate_counts();
        match self.store.list() {
            Ok(notes) => self.notes = notes.into_iter().map(NoteEntry::new).collect(),
            Err(error) => eprintln!("cast: could not read the notes: {error}"),
        }
    }

    pub(super) fn reload_notebooks(&mut self) {
        self.invalidate_counts();
        match self.store.list_notebooks() {
            Ok(notebooks) => self.notebooks = notebooks,
            Err(error) => eprintln!("cast: could not read the notebooks: {error}"),
        }
        let known: HashSet<i64> = self.notebooks.iter().map(|notebook| notebook.id).collect();
        self.expanded.retain(|id| known.contains(id));
        self.refresh_scope();
    }

    /// Deletes notebook `id` and its sub-notebooks; their notes go to the Trash.
    pub(super) fn delete_notebook(&mut self, id: i64, cx: &mut Context<Self>) {
        if let Err(error) = self.store.delete_notebook(id) {
            eprintln!("cast: could not delete the notebook: {error}");
            return cx.notify();
        }
        self.reload_notes();
        self.reload_notebooks();
        // The filter pointed into the deleted subtree (it is no longer in the tree).
        let gone = matches!(self.filter, NotesFilter::Notebook(shown) if !self.notebooks.iter().any(|n| n.id == shown));
        if gone {
            self.set_filter(NotesFilter::All, cx);
        } else {
            self.reselect(cx);
        }
    }
}
