//! The launcher's side of `Notes`: it opens `notes.db` (next to the config
//! file) and the notes window (see `notes_window`) with it, steps aside like
//! for the camera, and takes over again when the window closes.

use std::path::Path;

use cast_storage::NoteStore;
use gpui::{Bounds, Context, Pixels, Window};

use super::LauncherView;
use crate::notes_strings::NotesStrings;
use crate::notes_window::{NotesSetup, NotesWindow};

/// Beside `config.toml` (or `$CAST_CONFIG_PATH`).
const NOTES_FILE_NAME: &str = "notes.db";

impl LauncherView {
    /// The command: the notes window comes up (or to the front), the
    /// launcher hides without hiding the app (that would take the window).
    pub(super) fn open_notes_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let Some(launcher_window) = window.window_handle().downcast::<LauncherView>() else {
            return;
        };
        if let Some(handle) = self.notes_window {
            if handle.update(cx, |_, window, _| window.activate()).is_ok() {
                return self.put_launcher_away(false, window, cx);
            }
            self.notes_window = None;
        }
        let path = self.settings_path.as_deref().and_then(Path::parent).map(|folder| folder.join(NOTES_FILE_NAME));
        let store = match path.as_deref().map(NoteStore::open) {
            Some(Ok(store)) => store,
            failed => {
                if let Some(Err(error)) = failed {
                    eprintln!("cast: could not open the notes: {error}");
                }
                return self.show_hud(NotesStrings::for_language(self.settings.language).open_failed, cx);
            }
        };
        self.put_launcher_away(false, window, cx);
        let setup = NotesSetup {
            store,
            bounds: self.notes_window_bounds,
            launcher_window,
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

    /// The notes window closed at `bounds` (it opens there next time); see
    /// `return_from_own_window` for `back`.
    pub fn on_notes_window_closed(
        &mut self,
        bounds: Bounds<Pixels>,
        back: bool,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.notes_window = None;
        self.notes_window_bounds = Some(bounds);
        self.return_from_own_window(back, window, cx);
    }
}
