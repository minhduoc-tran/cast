//! The notes database's tables, and the step from each older version.

use rusqlite::{Transaction, params};

use super::note_title_split::split_title;

/// `PRAGMA user_version` of the schema below; bump it with a migration.
pub(super) const SCHEMA_VERSION: i64 = 5;

/// Creates what is missing; older `notes` and `notebooks` tables are
/// reshaped by `migrate` first.
pub(super) const SCHEMA: &str = "
    CREATE TABLE IF NOT EXISTS notebooks (
        id         INTEGER PRIMARY KEY,
        name       TEXT    NOT NULL COLLATE NOCASE,
        created_at INTEGER NOT NULL,
        parent_id  INTEGER REFERENCES notebooks(id) ON DELETE CASCADE,
        icon       TEXT
    );
    CREATE UNIQUE INDEX IF NOT EXISTS notebooks_name_per_parent
        ON notebooks(ifnull(parent_id, 0), name COLLATE NOCASE);
    CREATE TABLE IF NOT EXISTS notes (
        id          INTEGER PRIMARY KEY,
        title       TEXT    NOT NULL DEFAULT '',
        body        TEXT    NOT NULL,
        created_at  INTEGER NOT NULL,
        updated_at  INTEGER NOT NULL,
        notebook_id INTEGER REFERENCES notebooks(id) ON DELETE SET NULL,
        pinned      INTEGER NOT NULL DEFAULT 0,
        status      INTEGER NOT NULL DEFAULT 0,
        deleted_at  INTEGER,
        revision    INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE IF NOT EXISTS tags (
        id    INTEGER PRIMARY KEY,
        name  TEXT    NOT NULL UNIQUE COLLATE NOCASE,
        color INTEGER NOT NULL DEFAULT 0
    );
    CREATE TABLE IF NOT EXISTS note_tags (
        note_id INTEGER NOT NULL REFERENCES notes(id) ON DELETE CASCADE,
        tag_id  INTEGER NOT NULL REFERENCES tags(id)  ON DELETE CASCADE,
        PRIMARY KEY (note_id, tag_id)
    );
    CREATE TABLE IF NOT EXISTS statuses (
        id       INTEGER PRIMARY KEY,
        name     TEXT    NOT NULL DEFAULT '',
        color    INTEGER,
        position INTEGER NOT NULL
    );
    INSERT OR IGNORE INTO statuses (id, position) VALUES (1, 1), (2, 2), (3, 3), (4, 4);
";

/// Brings a database marked `from` (non-zero) up to the current version.
/// Runs with foreign keys off (see `sqlite_setup`).
pub(super) fn migrate(transaction: &Transaction, from: i64) -> rusqlite::Result<()> {
    if from < 2 {
        // v1 notes all land in the Inbox (no notebook), unpinned, no status.
        transaction.execute_batch(
            "ALTER TABLE notes ADD COLUMN notebook_id INTEGER REFERENCES notebooks(id) ON DELETE SET NULL;
             ALTER TABLE notes ADD COLUMN pinned INTEGER NOT NULL DEFAULT 0;
             ALTER TABLE notes ADD COLUMN status INTEGER NOT NULL DEFAULT 0;",
        )?;
    }
    if from < 3 {
        transaction.execute_batch(
            "ALTER TABLE notes ADD COLUMN title TEXT NOT NULL DEFAULT '';
             ALTER TABLE notes ADD COLUMN deleted_at INTEGER;",
        )?;
        move_first_lines_into_titles(transaction)?;
        rebuild_notebooks_with_parent_and_icon(transaction)?;
        drop_dangling_references(transaction)?;
    }
    if from < 4 {
        transaction.execute_batch("ALTER TABLE notes ADD COLUMN revision INTEGER NOT NULL DEFAULT 0;")?;
    }
    // v5 only adds the `statuses` table and its built-in rows, both made by `SCHEMA`.
    Ok(())
}

fn table_exists(transaction: &Transaction, name: &str) -> rusqlite::Result<bool> {
    transaction
        .prepare("SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = ?1")?
        .exists(params![name])
}

/// Files written with foreign keys off (the `sqlite3` CLI, dev builds) may hold links to rows that
/// are gone; they would fail `sqlite_setup`'s foreign key check, so they are dropped first.
fn drop_dangling_references(transaction: &Transaction) -> rusqlite::Result<()> {
    if table_exists(transaction, "notebooks")? {
        transaction.execute_batch(
            "UPDATE notes SET notebook_id = NULL WHERE notebook_id IS NOT NULL
                 AND notebook_id NOT IN (SELECT id FROM notebooks);
             UPDATE notebooks SET parent_id = NULL WHERE parent_id IS NOT NULL
                 AND parent_id NOT IN (SELECT id FROM notebooks);",
        )?;
    } else {
        transaction.execute("UPDATE notes SET notebook_id = NULL WHERE notebook_id IS NOT NULL", [])?;
    }
    if table_exists(transaction, "note_tags")? {
        transaction.execute_batch(
            "DELETE FROM note_tags WHERE note_id NOT IN (SELECT id FROM notes);
             DELETE FROM note_tags WHERE tag_id NOT IN (SELECT id FROM tags);",
        )?;
    }
    Ok(())
}

/// The first line of every body becomes its title; `updated_at` is kept.
fn move_first_lines_into_titles(transaction: &Transaction) -> rusqlite::Result<()> {
    let bodies = transaction
        .prepare("SELECT id, body FROM notes")?
        .query_map([], |row| Ok((row.get::<_, i64>(0)?, row.get::<_, String>(1)?)))?
        .collect::<rusqlite::Result<Vec<_>>>()?;
    let mut update = transaction.prepare("UPDATE notes SET title = ?1, body = ?2 WHERE id = ?3")?;
    for (id, body) in bodies {
        let (title, rest) = split_title(&body);
        if !title.is_empty() {
            update.execute(params![title, rest, id])?;
        }
    }
    Ok(())
}

/// The old per-table `UNIQUE` name can't become per-parent in place, so the
/// table is rebuilt (a v1 file has none yet: `SCHEMA` creates it).
fn rebuild_notebooks_with_parent_and_icon(transaction: &Transaction) -> rusqlite::Result<()> {
    let found = transaction.query_row(
        "SELECT 1 FROM sqlite_master WHERE type = 'table' AND name = 'notebooks'",
        [],
        |_| Ok(()),
    );
    match found {
        Err(rusqlite::Error::QueryReturnedNoRows) => return Ok(()),
        other => other?,
    }
    transaction.execute_batch(
        "CREATE TABLE notebooks_v3 (
             id         INTEGER PRIMARY KEY,
             name       TEXT    NOT NULL COLLATE NOCASE,
             created_at INTEGER NOT NULL,
             parent_id  INTEGER REFERENCES notebooks(id) ON DELETE CASCADE,
             icon       TEXT
         );
         INSERT INTO notebooks_v3 (id, name, created_at) SELECT id, name, created_at FROM notebooks;
         DROP TABLE notebooks;
         ALTER TABLE notebooks_v3 RENAME TO notebooks;",
    )
}
