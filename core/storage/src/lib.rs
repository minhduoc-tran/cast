//! What cast keeps on disk in a database rather than in the settings file.
//! For now, the bookmarks (see `bookmark_store`).

mod bookmark_store;

pub use bookmark_store::{BookmarkKey, BookmarkKind, BookmarkStore, StoredBookmark};
pub use rusqlite::Error as StorageError;
