use super::*;
use cast_notes::AlertKind;

fn no_notes(_: &str) -> Vec<(i64, String)> {
    Vec::new()
}

#[test]
fn opens_after_vietnamese_text_and_highlights_table() {
    let text = "Đi chợ /ta";
    let menu = menu_at(text, text.len(), None, no_notes).expect("menu");
    assert_eq!(menu.entries[0], MenuEntry::Insert(QuickInsert::Table));
    assert_eq!(menu.token.range, "Đi chợ ".len()..text.len());
}

#[test]
fn no_menu_inside_words_or_without_match() {
    assert!(menu_at("a/b", 3, None, no_notes).is_none());
    assert!(menu_at("/zzzz", 5, None, no_notes).is_none());
}

#[test]
fn highlight_is_kept_while_matches_do_not_change() {
    let first = menu_at("/", 1, None, no_notes).unwrap();
    let moved = QuickInsertMenu { highlight: 3, ..first };
    assert_eq!(menu_at("/", 1, Some(&moved), no_notes).unwrap().highlight, 3);
    assert_eq!(menu_at("/h", 2, Some(&moved), no_notes).unwrap().highlight, 0);
}

#[test]
fn insertion_uses_byte_range_after_vietnamese() {
    let text = "Đi chợ /date";
    let token = find_token(text, text.len()).unwrap();
    let (range, inserted, caret) = insertion(text, &token, &MenuEntry::Insert(QuickInsert::Date), "2026-12-09");
    assert_eq!(range, "Đi chợ ".len()..text.len());
    assert_eq!(inserted, "2026-12-09");
    assert_eq!(caret, "Đi chợ ".len() + 10);
}

#[test]
fn double_brackets_list_the_notes_and_insert_a_link() {
    let text = "see [[pla";
    let menu = menu_at(text, text.len(), None, |query| {
        assert_eq!(query, "pla");
        vec![(7, "Plan".into())]
    })
    .expect("menu");
    assert_eq!(menu.entries, [MenuEntry::Note { id: 7, title: "Plan".into() }]);
    let (range, inserted, caret) = insertion(text, &menu.token, &menu.entries[0], "");
    assert_eq!((range, inserted.as_str()), (4..text.len(), "[Plan](cast://note/7)"));
    assert_eq!(caret, 4 + inserted.len());
    // No note with that title: no menu.
    assert!(menu_at(text, text.len(), None, no_notes).is_none());
}

#[test]
fn rows_follow_their_group_headings() {
    let entries = [
        MenuEntry::Insert(QuickInsert::Heading1),
        MenuEntry::Insert(QuickInsert::Code),
        MenuEntry::Insert(QuickInsert::Mermaid),
        MenuEntry::Insert(QuickInsert::Alert(AlertKind::Tip)),
    ];
    let children: Vec<usize> = (0..entries.len()).map(|row| row_child_index(&entries, row)).collect();
    // Heading, H1, heading, Code, Mermaid, heading, Tip.
    assert_eq!(children, [1, 3, 4, 6]);
    assert!(starts_group(&entries, 1) && !starts_group(&entries, 2) && starts_group(&entries, 3));
}
