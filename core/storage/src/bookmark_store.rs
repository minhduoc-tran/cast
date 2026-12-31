//! Bookmarks: apps, commands, files, folders and copied text kept at hand
//! under `@bookmark`, each with an optional name to find it by. Stored in
//! SQLite (`bookmarks.db` next to the settings file), one row per thing: an
//! app, file or folder by its path, a command by its id, a text as itself. What a row points at is
//! looked up again by the search engine; one that is gone (uninstalled,
//! deleted, on an unplugged drive) stays here and shows again once it is back.

use std::path::Path;

use rusqlite::{Connection, OptionalExtension, params};

use crate::sqlite_setup::{self, now};

/// `PRAGMA user_version` of the schema below; bump it with a migration.
const SCHEMA_VERSION: i64 = 1;

const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS bookmarks (
        id         INTEGER PRIMARY KEY,
        kind       TEXT    NOT NULL,
        target     TEXT    NOT NULL,
        name       TEXT,
        created_at INTEGER NOT NULL,
        UNIQUE (kind, target)
    );
";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum BookmarkKind {
    App,
    /// A file or a folder.
    File,
    Command,
    /// A piece of text (from the clipboard history), kept whole.
    Text,
}

impl BookmarkKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::App => "app",
            Self::File => "file",
            Self::Command => "command",
            Self::Text => "text",
        }
    }

    fn parse(text: &str) -> Option<Self> {
        match text {
            "app" => Some(Self::App),
            "file" => Some(Self::File),
            "command" => Some(Self::Command),
            "text" => Some(Self::Text),
            _ => None,
        }
    }
}

/// What a bookmark points at: a path, a command's id, or the text itself.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct BookmarkKey {
    pub kind: BookmarkKind,
    pub target: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StoredBookmark {
    pub key: BookmarkKey,
    /// Given by the user; `None` shows the thing's own name.
    pub name: Option<String>,
    /// Unix seconds.
    pub created_at: i64,
}

pub struct BookmarkStore {
    connection: Connection,
}

impl BookmarkStore {
    /// Opens (or creates, with its folder) the database at `path`.
    pub fn open(path: &Path) -> rusqlite::Result<Self> {
        Self::set_up(sqlite_setup::open_file(path)?)
    }

    pub fn open_in_memory() -> rusqlite::Result<Self> {
        Self::set_up(Connection::open_in_memory()?)
    }

    fn set_up(connection: Connection) -> rusqlite::Result<Self> {
        Ok(Self { connection: sqlite_setup::set_up(connection, SCHEMA, SCHEMA_VERSION)? })
    }

    /// Every bookmark, newest first.
    pub fn list(&self) -> rusqlite::Result<Vec<StoredBookmark>> {
        let mut statement = self
            .connection
            .prepare("SELECT kind, target, name, created_at FROM bookmarks ORDER BY created_at DESC, id DESC")?;
        let rows = statement.query_map([], |row| {
            let kind: String = row.get(0)?;
            Ok((kind, row.get(1)?, row.get(2)?, row.get(3)?))
        })?;
        let mut bookmarks = Vec::new();
        for row in rows {
            let (kind, target, name, created_at) = row?;
            // A kind from a newer cast: left alone.
            if let Some(kind) = BookmarkKind::parse(&kind) {
                bookmarks.push(StoredBookmark { key: BookmarkKey { kind, target }, name, created_at });
            }
        }
        Ok(bookmarks)
    }

    pub fn contains(&self, key: &BookmarkKey) -> rusqlite::Result<bool> {
        let found = self
            .connection
            .query_row(
                "SELECT 1 FROM bookmarks WHERE kind = ?1 AND target = ?2",
                params![key.kind.as_str(), key.target],
                |_| Ok(()),
            )
            .optional()?;
        Ok(found.is_some())
    }

    /// Bookmarks `key` (unnamed); `false` if it already was.
    pub fn add(&self, key: &BookmarkKey) -> rusqlite::Result<bool> {
        let added = self.connection.execute(
            "INSERT OR IGNORE INTO bookmarks (kind, target, name, created_at) VALUES (?1, ?2, NULL, ?3)",
            params![key.kind.as_str(), key.target, now()],
        )?;
        Ok(added > 0)
    }

    /// `false` if it wasn't bookmarked.
    pub fn remove(&self, key: &BookmarkKey) -> rusqlite::Result<bool> {
        let removed = self
            .connection
            .execute("DELETE FROM bookmarks WHERE kind = ?1 AND target = ?2", params![key.kind.as_str(), key.target])?;
        Ok(removed > 0)
    }

    /// The bookmark of `old`, with its name, becomes one of `new`: what it stood for moved.
    pub fn retarget(&self, old: &BookmarkKey, new: &BookmarkKey) -> rusqlite::Result<()> {
        self.connection.execute(
            "UPDATE OR IGNORE bookmarks SET kind = ?3, target = ?4 WHERE kind = ?1 AND target = ?2",
            params![old.kind.as_str(), old.target, new.kind.as_str(), new.target],
        )?;
        Ok(())
    }

    /// Names `key`'s bookmark, making it first if there is none. A blank
    /// name clears it (the thing's own name shows again).
    pub fn rename(&self, key: &BookmarkKey, name: &str) -> rusqlite::Result<()> {
        let name = Some(name.trim()).filter(|name| !name.is_empty());
        self.connection.execute(
            "INSERT INTO bookmarks (kind, target, name, created_at) VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT (kind, target) DO UPDATE SET name = excluded.name",
            params![key.kind.as_str(), key.target, name, now()],
        )?;
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_retargeted_bookmark_keeps_its_name() {
        let store = BookmarkStore::open_in_memory().unwrap();
        let (old, new) = (key(BookmarkKind::Command, "OpenNotes"), key(BookmarkKind::App, "/Quick Notes.app"));
        store.retarget(&old, &new).unwrap();
        assert!(store.list().unwrap().is_empty());
        store.rename(&old, "ideas").unwrap();
        store.retarget(&old, &new).unwrap();
        let saved = store.list().unwrap();
        assert_eq!((saved.len(), &saved[0].key, saved[0].name.as_deref()), (1, &new, Some("ideas")));
    }

    fn key(kind: BookmarkKind, target: &str) -> BookmarkKey {
        BookmarkKey { kind, target: target.to_owned() }
    }

    #[test]
    fn add_list_and_remove() {
        let store = BookmarkStore::open_in_memory().unwrap();
        let safari = key(BookmarkKind::App, "/Applications/Safari.app");
        let lock = key(BookmarkKind::Command, "LockScreen");
        assert!(store.add(&safari).unwrap());
        assert!(!store.add(&safari).unwrap(), "once only");
        assert!(store.add(&lock).unwrap());
        let keys: Vec<_> = store.list().unwrap().into_iter().map(|bookmark| bookmark.key).collect();
        // Same second: the later one first.
        assert_eq!(keys, [lock.clone(), safari.clone()]);
        assert!(store.contains(&safari).unwrap());
        assert!(store.remove(&safari).unwrap());
        assert!(!store.remove(&safari).unwrap());
        assert!(!store.contains(&safari).unwrap());
    }

    #[test]
    fn rename_names_clears_and_adds_when_missing() {
        let store = BookmarkStore::open_in_memory().unwrap();
        let report = key(BookmarkKind::File, "/Users/me/Báo cáo Q4.xlsx");
        store.rename(&report, "  báo cáo  ").unwrap();
        assert_eq!(store.list().unwrap()[0].name.as_deref(), Some("báo cáo"));
        store.rename(&report, " ").unwrap();
        let bookmarks = store.list().unwrap();
        assert_eq!(bookmarks.len(), 1);
        assert_eq!(bookmarks[0].name, None);
    }

    #[test]
    fn a_file_keeps_its_bookmarks_across_opens() {
        let folder = std::env::temp_dir().join(format!("cast-bookmarks-{}", std::process::id()));
        let path = folder.join("nested").join("bookmarks.db");
        let notes = key(BookmarkKind::App, "/Applications/Notes.app");
        BookmarkStore::open(&path).unwrap().rename(&notes, "ghi chú").unwrap();
        let reopened = BookmarkStore::open(&path).unwrap();
        assert_eq!(reopened.list().unwrap()[0].name.as_deref(), Some("ghi chú"));
        let _ = std::fs::remove_dir_all(folder);
    }
}
