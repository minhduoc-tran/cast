use cast_storage::NoteStatus;

use super::*;

fn entry(id: i64, body: &str, notebook_id: Option<i64>, pinned: bool) -> NoteEntry {
    NoteEntry::new(StoredNote {
        id,
        title: String::new(),
        body: body.to_owned(),
        created_at: 0,
        updated_at: 0,
        notebook_id,
        pinned,
        status: NoteStatus::None,
        tag_ids: Vec::new(),
        deleted_at: None,
        revision: 0,
    })
}

/// How many notes `filter` keeps.
fn count(notes: &[NoteEntry], filter: NotesFilter, scope: &HashSet<i64>) -> usize {
    notes.iter().filter(|note| filter.matches(&note.stored, scope)).count()
}

fn scope(ids: &[i64]) -> HashSet<i64> {
    ids.iter().copied().collect()
}

fn ids(notes: &[&NoteEntry]) -> Vec<i64> {
    notes.iter().map(|note| note.stored.id).collect()
}

fn sample() -> Vec<NoteEntry> {
    vec![
        entry(1, "Họp với Đức", Some(10), false),
        entry(2, "Đi chợ", None, false),
        entry(3, "Họp tuần", Some(10), true),
        entry(4, "Ý tưởng", Some(20), false),
    ]
}

#[test]
fn filter_and_search_both_have_to_hold() {
    let notes = sample();
    let none = HashSet::new();
    assert_eq!(ids(&visible(&notes, NotesFilter::All, &none, "")), [3, 1, 2, 4]);
    assert_eq!(ids(&visible(&notes, NotesFilter::Inbox, &none, "")), [2]);
    assert_eq!(ids(&visible(&notes, NotesFilter::Notebook(10), &scope(&[10]), "")), [3, 1]);
    assert_eq!(ids(&visible(&notes, NotesFilter::All, &none, "hop")), [3, 1]);
    assert_eq!(ids(&visible(&notes, NotesFilter::Notebook(20), &scope(&[20]), "hop")), Vec::<i64>::new());
}

#[test]
fn trashed_notes_are_in_no_list_and_the_title_is_searched() {
    let mut notes = sample();
    // The folded text is made when the entry is.
    let mut renamed = notes[1].stored.clone();
    renamed.title = "Chợ Bến Thành".to_owned();
    notes[1] = NoteEntry::new(renamed);
    notes[3].stored.deleted_at = Some(1);
    let none = HashSet::new();
    assert_eq!(ids(&visible(&notes, NotesFilter::All, &none, "")), [3, 1, 2]);
    assert_eq!(ids(&visible(&notes, NotesFilter::All, &none, "ben thanh")), [2]);
    assert_eq!(count(&notes, NotesFilter::Notebook(20), &scope(&[20])), 0);
}

#[test]
fn counts_follow_the_filters() {
    let notes = sample();
    let none = HashSet::new();
    assert_eq!(count(&notes, NotesFilter::All, &none), 4);
    assert_eq!(count(&notes, NotesFilter::Inbox, &none), 1);
    assert_eq!(count(&notes, NotesFilter::Notebook(10), &scope(&[10])), 2);
    assert_eq!(count(&notes, NotesFilter::Notebook(99), &scope(&[99])), 0);
}

#[test]
fn a_notebook_shows_the_notes_of_everything_below_it() {
    let notes = sample();
    // 10 is the parent of 20.
    assert_eq!(ids(&visible(&notes, NotesFilter::Notebook(10), &scope(&[10, 20]), "")), [3, 1, 4]);
    assert_eq!(count(&notes, NotesFilter::Notebook(10), &scope(&[10, 20])), 3);
}

#[test]
fn new_notes_go_to_the_filtered_notebook_or_the_inbox() {
    assert_eq!(NotesFilter::Notebook(7).notebook_for_new_note(), Some(7));
    assert_eq!(NotesFilter::Inbox.notebook_for_new_note(), None);
    assert_eq!(NotesFilter::All.notebook_for_new_note(), None);
}

#[test]
fn the_open_note_stays_while_listed_else_the_first_opens() {
    assert_eq!(selection_after_change(&[3, 1, 2], Some(1)), Some(1));
    assert_eq!(selection_after_change(&[3, 1, 2], Some(9)), Some(3));
    assert_eq!(selection_after_change(&[3, 1, 2], None), Some(3));
    assert_eq!(selection_after_change(&[], Some(1)), None);
}

#[test]
fn leaving_the_list_opens_the_row_below_else_above() {
    assert_eq!(neighbour_after_leaving(&[3, 1, 2], 3), Some(1));
    assert_eq!(neighbour_after_leaving(&[3, 1, 2], 2), Some(1));
    assert_eq!(neighbour_after_leaving(&[3], 3), None);
    assert_eq!(neighbour_after_leaving(&[3, 1], 9), Some(3));
}

#[test]
fn the_search_looks_in_the_title_and_body_folded() {
    let mut note = entry(1, "Họp với Đức lúc 3h", None, false);
    note.stored.title = "Chợ".to_owned();
    let note = NoteEntry::new(note.stored);
    assert!(note.matches(""));
    assert!(note.matches(&cast_matching::fold("duc")));
    assert!(note.matches(&cast_matching::fold("CHO")));
    assert!(note.matches(&cast_matching::fold("hop")));
    assert!(!note.matches("xyz"));
    // The title and body are not one text.
    assert!(!note.matches("choho"));
}

#[test]
fn notebook_names_clash_ignoring_case_except_with_themselves() {
    let notebook = |id, name: &str| StoredNotebook { id, name: name.into(), parent_id: None, icon: None };
    let notebooks = [notebook(1, "Work"), notebook(2, "Home")];
    assert!(notebook_name_taken(&notebooks, "work", None, None));
    assert!(notebook_name_taken(&notebooks, "WORK", None, Some(2)));
    assert!(!notebook_name_taken(&notebooks, "work", None, Some(1)));
    assert!(!notebook_name_taken(&notebooks, "Play", None, None));
    // Another parent's children don't clash.
    assert!(!notebook_name_taken(&notebooks, "work", Some(2), None));
}

#[test]
fn digests_are_cached_with_the_note() {
    let note = entry(1, "Title\n- [x] a\n- [ ] b", None, false);
    assert_eq!(note.digest.preview.as_deref(), Some("Title a b"));
    assert_eq!((note.digest.tasks.done, note.digest.tasks.total), (1, 2));
}

#[test]
fn the_trash_lists_only_trashed_notes_the_last_trashed_first() {
    let mut notes = sample();
    notes[0].stored.deleted_at = Some(5);
    notes[3].stored.deleted_at = Some(9);
    let none = HashSet::new();
    assert_eq!(ids(&visible(&notes, NotesFilter::Trash, &none, "")), [4, 1]);
    assert_eq!(ids(&visible(&notes, NotesFilter::Trash, &none, "hop")), [1]);
    assert_eq!(count(&notes, NotesFilter::Trash, &none), 2);
    // Everywhere else the counts leave them out.
    assert_eq!(count(&notes, NotesFilter::All, &none), 2);
    assert_eq!(count(&notes, NotesFilter::Notebook(10), &scope(&[10])), 1);
    assert_eq!(NotesFilter::Trash.notebook_for_new_note(), None);
}

#[test]
fn a_note_is_found_under_its_notebook_or_the_inbox() {
    let notes = sample();
    assert_eq!(NotesFilter::of_note(&notes[0].stored), NotesFilter::Notebook(10));
    assert_eq!(NotesFilter::of_note(&notes[1].stored), NotesFilter::Inbox);
}

#[test]
fn status_and_tag_filters_keep_their_notes_pinned_first_and_count_without_the_trash() {
    let mut notes = sample();
    notes[0].stored.status = NoteStatus::Active;
    notes[2].stored.status = NoteStatus::Active;
    notes[2].stored.tag_ids = vec![5, 6];
    notes[3].stored.tag_ids = vec![5];
    notes[3].stored.status = NoteStatus::Active;
    let none = HashSet::new();
    let active = NotesFilter::Status(NoteStatus::Active);
    assert_eq!(ids(&visible(&notes, active, &none, "")), [3, 1, 4]);
    assert_eq!(ids(&visible(&notes, NotesFilter::Tag(5), &none, "")), [3, 4]);
    assert_eq!(ids(&visible(&notes, NotesFilter::Tag(6), &none, "hop")), [3]);
    assert_eq!(count(&notes, NotesFilter::Status(NoteStatus::Dropped), &none), 0);
    notes[3].stored.deleted_at = Some(1);
    assert_eq!(count(&notes, active, &none), 2);
    assert_eq!(count(&notes, NotesFilter::Tag(5), &none), 1);
}

#[test]
fn new_notes_inherit_the_filtered_status_or_tag() {
    let active = NotesFilter::Status(NoteStatus::Active);
    assert_eq!(active.metadata_for_new_note(), (NoteStatus::Active, None));
    assert_eq!(NotesFilter::Tag(4).metadata_for_new_note(), (NoteStatus::None, Some(4)));
    assert_eq!(NotesFilter::Notebook(4).metadata_for_new_note(), (NoteStatus::None, None));
    assert_eq!(NotesFilter::All.metadata_for_new_note(), (NoteStatus::None, None));
    assert_eq!(active.notebook_for_new_note(), None);
}
