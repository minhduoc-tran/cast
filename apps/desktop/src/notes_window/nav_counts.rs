//! The navigation column's counts (All Notes, the Inbox, each notebook with
//! everything below it, each status and tag, the Trash), worked out in one
//! pass over the notes and kept until a note, notebook or tag changes.

use std::collections::{HashMap, HashSet};

use cast_storage::StoredNotebook;

use super::NotesWindow;
use super::note_filter::NoteEntry;

#[derive(Debug, Default, PartialEq, Eq)]
pub struct NavCounts {
    pub all: usize,
    pub inbox: usize,
    pub trash: usize,
    /// By notebook id, its descendants' notes included.
    pub notebooks: HashMap<i64, usize>,
    /// By `NoteStatus as usize` (`None`'s slot is unused).
    pub statuses: [usize; 5],
    pub tags: HashMap<i64, usize>,
}

impl NavCounts {
    /// Notes in the Trash count only for `trash`.
    pub fn compute(notebooks: &[StoredNotebook], notes: &[NoteEntry]) -> Self {
        let parents: HashMap<i64, Option<i64>> = notebooks.iter().map(|book| (book.id, book.parent_id)).collect();
        let mut counts = Self::default();
        for note in notes.iter().map(|note| &note.stored) {
            if note.deleted_at.is_some() {
                counts.trash += 1;
                continue;
            }
            counts.all += 1;
            match note.notebook_id {
                None => counts.inbox += 1,
                Some(own) => {
                    // Up the tree, once per notebook (a looped parent chain stops).
                    let mut seen = HashSet::new();
                    let mut at = Some(own);
                    while let Some(id) = at.filter(|id| seen.insert(*id)) {
                        *counts.notebooks.entry(id).or_default() += 1;
                        at = parents.get(&id).copied().flatten();
                    }
                }
            }
            counts.statuses[note.status as usize] += 1;
            for tag in &note.tag_ids {
                *counts.tags.entry(*tag).or_default() += 1;
            }
        }
        counts
    }
}

impl NotesWindow {
    /// The counts as of now: computed on first use after a change.
    pub(super) fn nav_counts(&self) -> std::rc::Rc<NavCounts> {
        let mut cached = self.nav_counts.borrow_mut();
        cached.get_or_insert_with(|| std::rc::Rc::new(NavCounts::compute(&self.notebooks, &self.notes))).clone()
    }

    /// Call after anything that changes which notes are where, or the notebooks or tags.
    pub(super) fn invalidate_counts(&self) {
        self.nav_counts.borrow_mut().take();
    }
}

#[cfg(test)]
mod tests {
    use cast_storage::{NoteStatus, StoredNote};

    use super::*;

    fn note(notebook_id: Option<i64>, status: NoteStatus, tags: &[i64], trashed: bool) -> NoteEntry {
        NoteEntry::new(StoredNote {
            id: 0,
            title: String::new(),
            body: String::new(),
            created_at: 0,
            updated_at: 0,
            notebook_id,
            pinned: false,
            status,
            tag_ids: tags.to_vec(),
            deleted_at: trashed.then_some(1),
            revision: 0,
        })
    }

    fn book(id: i64, parent_id: Option<i64>) -> StoredNotebook {
        StoredNotebook { id, name: id.to_string(), parent_id, icon: None }
    }

    #[test]
    fn counts_cover_every_list_and_leave_the_trash_out_of_the_others() {
        // 1 > 2 > 3, and 4 apart.
        let books = [book(1, None), book(2, Some(1)), book(3, Some(2)), book(4, None)];
        let notes = [
            note(None, NoteStatus::Active, &[7], false),
            note(Some(3), NoteStatus::Active, &[7, 8], false),
            note(Some(2), NoteStatus::None, &[], false),
            note(Some(4), NoteStatus::Dropped, &[], true),
        ];
        let counts = NavCounts::compute(&books, &notes);
        assert_eq!((counts.all, counts.inbox, counts.trash), (3, 1, 1));
        assert_eq!(counts.notebooks.get(&1), Some(&2));
        assert_eq!(counts.notebooks.get(&2), Some(&2));
        assert_eq!(counts.notebooks.get(&3), Some(&1));
        assert_eq!(counts.notebooks.get(&4), None);
        assert_eq!(counts.statuses[NoteStatus::Active as usize], 2);
        assert_eq!(counts.statuses[NoteStatus::Dropped as usize], 0);
        assert_eq!((counts.tags.get(&7), counts.tags.get(&8)), (Some(&2), Some(&1)));
    }

    #[test]
    fn a_looped_notebook_chain_ends() {
        let books = [book(1, Some(2)), book(2, Some(1))];
        let counts = NavCounts::compute(&books, &[note(Some(1), NoteStatus::None, &[], false)]);
        assert_eq!((counts.notebooks.get(&1), counts.notebooks.get(&2)), (Some(&1), Some(&1)));
    }
}
