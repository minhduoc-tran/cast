//! Which notes the list shows: the nav sidebar's pick (all, the Inbox, a
//! notebook) and the search both have to hold, pinned notes first. Pure
//! over the in-memory notes, so the counts and the list never disagree.

use std::collections::HashSet;

use cast_matching::fold;
use cast_notes::{NoteDigest, digest};
use cast_storage::{StoredNote, StoredNotebook};

/// A note and what the list shows of it, worked out when it changes.
pub struct NoteEntry {
    pub stored: StoredNote,
    pub digest: NoteDigest,
    /// Title and body folded (see `cast_matching::fold`), a NUL between: what the search looks in.
    folded: String,
}

impl NoteEntry {
    pub fn new(stored: StoredNote) -> Self {
        let digest = digest(&stored.body);
        let folded = format!("{}\0{}", fold(&stored.title), fold(&stored.body));
        Self { stored, digest, folded }
    }

    /// Whether the title or the body holds `folded_query` (no case, no Vietnamese marks). An empty
    /// query matches every note.
    pub fn matches(&self, folded_query: &str) -> bool {
        folded_query.is_empty() || self.folded.contains(folded_query)
    }

    /// Whether the title alone holds `folded_query` (an empty query matches every note).
    pub fn title_matches(&self, folded_query: &str) -> bool {
        self.folded.split('\0').next().is_some_and(|title| title.contains(folded_query))
    }
}

/// The nav sidebar's pick.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum NotesFilter {
    All,
    /// Notes in no notebook.
    Inbox,
    Notebook(i64),
    /// Notes with this status id (never 0: no status has no row).
    Status(i64),
    /// Notes carrying this tag.
    Tag(i64),
    /// The notes moved to the Trash: in no other list.
    Trash,
}

impl NotesFilter {
    /// Notes in the Trash are in no list but the Trash's. `scope` is the
    /// filtered notebook and everything below it (see `notebook_tree::subtree`).
    pub fn matches(self, note: &StoredNote, scope: &HashSet<i64>) -> bool {
        let trashed = note.deleted_at.is_some();
        match self {
            Self::Trash => trashed,
            _ if trashed => false,
            Self::All => true,
            Self::Inbox => note.notebook_id.is_none(),
            Self::Notebook(_) => note.notebook_id.is_some_and(|id| scope.contains(&id)),
            Self::Status(status) => note.status == status,
            Self::Tag(id) => note.tag_ids.contains(&id),
        }
    }

    /// The notebook `note` is shown under: the filter that lists it.
    pub fn of_note(note: &StoredNote) -> Self {
        note.notebook_id.map_or(Self::Inbox, Self::Notebook)
    }

    /// The notebook a new note goes into under this filter.
    pub fn notebook_for_new_note(self) -> Option<i64> {
        match self {
            Self::Notebook(id) => Some(id),
            Self::All | Self::Inbox | Self::Status(_) | Self::Tag(_) | Self::Trash => None,
        }
    }

    /// The status and tag a new note starts with: the filtered ones.
    pub fn metadata_for_new_note(self) -> (i64, Option<i64>) {
        match self {
            Self::Status(status) => (status, None),
            Self::Tag(id) => (0, Some(id)),
            Self::All | Self::Inbox | Self::Notebook(_) | Self::Trash => (0, None),
        }
    }
}

/// The notes `filter` and the folded `query` both keep: pinned first, the
/// rest as given (the last edited first); the Trash's by when they were
/// trashed, the last first.
pub fn visible<'a>(
    notes: &'a [NoteEntry],
    filter: NotesFilter,
    scope: &HashSet<i64>,
    query: &str,
) -> Vec<&'a NoteEntry> {
    let mut kept: Vec<&NoteEntry> =
        notes.iter().filter(|note| filter.matches(&note.stored, scope) && note.matches(query)).collect();
    // Stable: each group keeps its order.
    if filter == NotesFilter::Trash {
        kept.sort_by_key(|note| std::cmp::Reverse(note.stored.deleted_at));
    } else {
        kept.sort_by_key(|note| !note.stored.pinned);
    }
    kept
}

/// The note to have open once the list changed: the open one while it is
/// still in the list, else the first row, else none.
pub fn selection_after_change(listed: &[i64], open: Option<i64>) -> Option<i64> {
    open.filter(|id| listed.contains(id)).or_else(|| listed.first().copied())
}

/// Where to go once `id` left `listed` (the list as it was): the row below it, else the one above,
/// else (it was not listed) the first.
pub fn neighbour_after_leaving(listed: &[i64], id: i64) -> Option<i64> {
    match listed.iter().position(|&other| other == id) {
        Some(at) => listed.get(at + 1).or_else(|| at.checked_sub(1).and_then(|above| listed.get(above))).copied(),
        None => listed.first().copied(),
    }
}

/// Whether another notebook under `parent` (not `except`, the one being
/// renamed or moved) already has `name`, ignoring case, as the store does.
pub fn notebook_name_taken(notebooks: &[StoredNotebook], name: &str, parent: Option<i64>, except: Option<i64>) -> bool {
    let name = name.to_lowercase();
    let siblings = notebooks.iter().filter(|notebook| notebook.parent_id == parent);
    siblings.into_iter().any(|notebook| Some(notebook.id) != except && notebook.name.to_lowercase() == name)
}

#[cfg(test)]
mod tests;
