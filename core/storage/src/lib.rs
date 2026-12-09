//! What cast keeps on disk in a database rather than in the settings file:
//! the bookmarks (see `bookmark_store`) and the notes (see `note_store`).

mod bookmark_store;
mod note_store;
mod sqlite_setup;

pub use bookmark_store::{BookmarkKey, BookmarkKind, BookmarkStore, StoredBookmark};
pub use note_store::{
    BUILTIN_STATUS_COUNT, EMPTY_NOTE_GRACE_SECS, NoteStore, SaveOutcome, StoredNote, StoredNotebook, StoredStatus,
    StoredTag, is_note_gone,
};
pub use rusqlite::Error as StorageError;
