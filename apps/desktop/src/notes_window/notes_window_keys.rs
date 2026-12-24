//! The notes window's actions and the keys bound to them.

use gpui::{KeyBinding, actions};

pub const NOTES_KEY_CONTEXT: &str = "NotesWindow";
/// The delete question's (see `delete_dialog_view`): inside the window's, so its Return and Esc win.
pub const DELETE_DIALOG_KEY_CONTEXT: &str = "NotesDeleteDialog";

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
    /// ⌘\: hide the note list (and the navigation) so the editor has the window.
    ToggleNoteList,
    /// ⌘E: Edit, Split, Preview.
    CycleEditorMode,
    /// ⌘[ and ⌘]: the note opened before / after this one.
    HistoryBack,
    HistoryForward,
    /// ⌘⇧P, ⌘⇧S, ⌘⇧T: pin the note, pick its status, add tags.
    TogglePin,
    OpenStatusPicker,
    OpenTagPicker,
    /// Shift+Tab in the note's text: the line (or selected lines) one level out.
    Outdent,
    /// Return and Esc in the delete question.
    ConfirmDelete,
    CancelDelete,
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
        KeyBinding::new("cmd-\\", ToggleNoteList, context),
        KeyBinding::new("cmd-shift-p", TogglePin, context),
        KeyBinding::new("cmd-shift-s", OpenStatusPicker, context),
        KeyBinding::new("cmd-shift-t", OpenTagPicker, context),
        KeyBinding::new("cmd-e", CycleEditorMode, context),
        KeyBinding::new("cmd-[", HistoryBack, context),
        KeyBinding::new("cmd-]", HistoryForward, context),
        KeyBinding::new("cmd-f", FocusSearch, context),
        KeyBinding::new("cmd-v", gpui_ce_elements::editable_text::actions::Paste, context),
        // Only the chord: a stray ⌫ in the list must not trash a note.
        KeyBinding::new("cmd-backspace", DeleteNote, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("enter", EditNote, context),
        KeyBinding::new("escape", GoBack, context),
        KeyBinding::new("cmd-w", CloseNotes, context),
        KeyBinding::new("shift-tab", Outdent, context),
        KeyBinding::new("enter", ConfirmDelete, Some(DELETE_DIALOG_KEY_CONTEXT)),
        KeyBinding::new("escape", CancelDelete, Some(DELETE_DIALOG_KEY_CONTEXT)),
    ]
}
