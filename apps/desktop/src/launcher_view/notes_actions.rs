//! The launcher's side of `Notes`: it opens `notes-library.db` (next to the
//! config file, starting from a copy of an older `notes.db`) and the notes window (see `notes_window`) with it,
//! steps aside like for the camera, and takes over again when the window closes.

use std::path::Path;

use cast_storage::NoteStore;
use gpui::{Context, Window};

use super::LauncherView;
use crate::notes_strings::NotesStrings;
use crate::notes_window::{ClosingState, NotesSetup, NotesWindow};

/// Beside `config.toml` (or `$CAST_CONFIG_PATH`).
const NOTES_FILE_NAME: &str = "notes-library.db";
/// Where cast 0.1.12 and older keep their notes (schema v1; dev builds wrote v2): read once, never written.
const LEGACY_NOTES_FILE_NAME: &str = "notes.db";

impl LauncherView {
    /// The Dock icon belongs to Notes while its window is open.
    pub(super) fn activate_open_notes(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        let Some(handle) = self.notes_window else {
            return false;
        };
        if handle.update(cx, |_, window, _| window.activate()).is_err() {
            self.notes_window = None;
            return false;
        }
        self.put_launcher_away(false, window, cx);
        true
    }

    /// The command: the notes window comes up (or to the front), the
    /// launcher hides without hiding the app (that would take the window).
    pub(crate) fn open_notes_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(launcher_window) = window.window_handle().downcast::<LauncherView>() else {
            return;
        };
        if self.activate_open_notes(window, cx) {
            return;
        }
        let Some(folder) = self.settings_path.as_deref().and_then(Path::parent).map(Path::to_owned) else {
            return self.show_hud(NotesStrings::for_language(self.settings.language).open_failed, cx);
        };
        let store = match NoteStore::open_importing(&folder.join(NOTES_FILE_NAME), &folder.join(LEGACY_NOTES_FILE_NAME)) {
            Ok(store) => store,
            Err(error) => {
                eprintln!("cast: could not open the notes: {error}");
                return self.show_hud(NotesStrings::for_language(self.settings.language).open_failed, cx);
            }
        };
        self.put_launcher_away(false, window, cx);
        let setup = NotesSetup {
            store,
            library_dir: folder,
            bounds: self.notes_window_bounds,
            nav_collapsed: self.notes_nav_collapsed,
            list_collapsed: self.notes_list_collapsed,
            editor_mode: self.notes_editor_mode,
            collapsed_notebooks: self.notes_collapsed_notebooks.clone(),
            list_width: self.notes_list_width,
            launcher_window,
            launcher: cx.entity(),
            theme: self.theme(),
            language: self.settings.language,
        };
        // Opened once this update is over, not in the middle of it.
        cx.spawn(async move |this, cx| {
            let handle = cx.update(|cx| NotesWindow::open(setup, cx));
            let _ = this.update(cx, |this, _| this.notes_window = handle);
        })
        .detach();
    }

    /// The notes window closed as `state` says (it opens the same way next
    /// time); see `return_from_own_window` for `back`.
    pub fn on_notes_window_closed(
        &mut self,
        state: ClosingState,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.notes_window = None;
        // Out of the Dock and ⌘⇥ again (see `setup_native_window`).
        #[cfg(target_os = "macos")]
        if let Err(error) = crate::macos_native_window::show_in_dock(false) {
            eprintln!("cast: notes window closed: {error}");
        }
        self.notes_window_bounds = Some(state.bounds);
        self.notes_nav_collapsed = state.nav_collapsed;
        self.notes_list_collapsed = state.list_collapsed;
        self.notes_editor_mode = state.editor_mode;
        self.notes_collapsed_notebooks = state.collapsed_notebooks;
        self.notes_list_width = state.list_width;
        self.return_from_own_window(back, window, cx);
    }
}
