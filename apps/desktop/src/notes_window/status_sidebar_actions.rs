//! What the sidebar's Status section does besides filtering: add a status, rename it in place,
//! recolour a custom one, delete a custom one (two presses; its notes lose it).

use gpui::{Context, Window};

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::notebook_editing::DraftTarget;

impl NotesWindow {
    /// The Status header's "+": a name field at the top of the section.
    pub(super) fn start_new_status(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav_collapsed = false;
        self.status_section_open = true;
        self.begin_draft(DraftTarget::NewStatus, String::new(), window, cx);
    }

    pub(super) fn start_rename_status(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(status) = self.status_by_id(id) else {
            return;
        };
        let name = self.status_name(status).to_string();
        self.begin_draft(DraftTarget::RenameStatus(id), name, window, cx);
    }

    /// Whether another status is already called `name` (no case); `except` is the one being renamed.
    fn status_name_taken(&self, name: &str, except: Option<i64>) -> bool {
        let folded = name.to_lowercase();
        self.statuses
            .iter()
            .any(|status| Some(status.id) != except && self.status_name(status).to_lowercase() == folded)
    }

    /// Enter in a status' name field (a new one or a rename): refused (red border) when empty or taken.
    pub(super) fn commit_status_draft(
        &mut self,
        target: DraftTarget,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let except = if let DraftTarget::RenameStatus(id) = target { Some(id) } else { None };
        let saved = !name.is_empty()
            && !self.status_name_taken(name, except)
            && match target {
                DraftTarget::RenameStatus(id) => self.store.rename_status(id, name).map(|_| ()),
                _ => self.store.create_status(name, self.next_status_color()).map(|_| ()),
            }
            .map_err(|error| eprintln!("cast: could not save the status: {error}"))
            .is_ok();
        if !saved {
            if let Some(draft) = &mut self.notebook_draft {
                draft.invalid = true;
            }
            return cx.notify();
        }
        self.notebook_draft = None;
        self.reload_statuses();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn set_status_colour(&mut self, id: i64, color: u8, cx: &mut Context<Self>) {
        self.close_popovers();
        match self.store.set_status_color(id, color) {
            Ok(_) => self.reload_statuses(),
            Err(error) => eprintln!("cast: could not recolour the status: {error}"),
        }
        cx.notify();
    }

    /// The trash button of a custom status: the first press asks, the second deletes.
    pub(super) fn press_delete_status(&mut self, id: i64, cx: &mut Context<Self>) {
        if self.armed_status_delete != Some(id) {
            self.armed_status_delete = Some(id);
            return cx.notify();
        }
        self.armed_status_delete = None;
        match self.store.delete_status(id) {
            Ok(true) => {}
            Ok(false) => return cx.notify(),
            Err(error) => {
                eprintln!("cast: could not delete the status: {error}");
                return cx.notify();
            }
        }
        self.reload_statuses();
        for note in &mut self.notes {
            if note.stored.status == id {
                note.stored.status = 0;
            }
        }
        if self.filter == NotesFilter::Status(id) {
            self.set_filter(NotesFilter::All, cx);
        } else {
            self.reselect(cx);
        }
    }
}
