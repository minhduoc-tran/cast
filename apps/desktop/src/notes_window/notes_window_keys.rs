//! The notes window's actions and the keys bound to them.

use gpui::{KeyBinding, actions};

pub const NOTES_KEY_CONTEXT: &str = "NotesWindow";

actions!(notes, [
    NewNote,
    DeleteNote,
    FocusSearch,
    SelectPrevious,
    SelectNext,
    /// Enter in the list: into the selected note's text.
    EditNote,
    /// Esc in the list: back to the launcher.
    GoBack,
    /// ⌘W: just close.
    CloseNotes,
    NewNotebook,
    MoveToNotebook,
    ToggleSidebar,
    /// ⌘E: Edit, Split, Preview.
    CycleEditorMode,
    /// ⌘[ and ⌘]: the note opened before / after this one.
    HistoryBack,
    HistoryForward,
    /// ⌘⇧P, ⌘⇧S, ⌘⇧T: pin the note, pick its status, add tags.
    TogglePin,
    OpenStatusPicker,
    OpenTagPicker,
]);

pub fn notes_key_bindings() -> Vec<KeyBinding> {
    // Typing in the text or the search, its own bindings come first (⌫
    // deletes a letter there, not the note).
    let context = Some(NOTES_KEY_CONTEXT);
    vec![
        KeyBinding::new("cmd-n", NewNote, context),
        KeyBinding::new("cmd-shift-n", NewNotebook, context),
        KeyBinding::new("cmd-shift-m", MoveToNotebook, context),
        KeyBinding::new("cmd-shift-l", ToggleSidebar, context),
        KeyBinding::new("cmd-shift-p", TogglePin, context),
        KeyBinding::new("cmd-shift-s", OpenStatusPicker, context),
        KeyBinding::new("cmd-shift-t", OpenTagPicker, context),
        KeyBinding::new("cmd-e", CycleEditorMode, context),
        KeyBinding::new("cmd-[", HistoryBack, context),
        KeyBinding::new("cmd-]", HistoryForward, context),
        KeyBinding::new("cmd-f", FocusSearch, context),
        // Only the chord: a stray ⌫ in the list must not trash a note.
        KeyBinding::new("cmd-backspace", DeleteNote, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("enter", EditNote, context),
        KeyBinding::new("escape", GoBack, context),
        KeyBinding::new("cmd-w", CloseNotes, context),
    ]
}
