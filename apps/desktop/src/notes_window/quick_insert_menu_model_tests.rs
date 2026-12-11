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

#[test]
fn a_typed_fence_lists_languages_and_writes_a_closed_block() {
    let text = "```";
    let menu = menu_at(text, text.len(), None, no_notes).expect("menu");
    assert_eq!(menu.source, MenuSource::Fence);
    assert_eq!(menu.entries[0], MenuEntry::Fence(FenceChoice::Plain));
    // Frameworks come after the languages, under their own heading.
    assert_eq!(menu.entries.last().map(MenuEntry::heading), Some(Some(5)));
    let text = "```ts";
    let menu = menu_at(text, text.len(), None, no_notes).expect("menu");
    assert_eq!(menu.entries[0], MenuEntry::Fence(FenceChoice::Language(cast_notes::CodeLanguage::TypeScript)));
    let (range, inserted, caret) = insertion(text, &menu.token, &menu.entries[0], "");
    assert_eq!((range, inserted.as_str(), caret), (0..5, "```ts\n\n```", 6));
    assert_eq!(MenuSource::Fence.token_at(text, 5), Some(menu.token));
}

#[test]
fn a_word_in_code_lists_completions_without_a_heading() {
    let text = "```ts\nconst loadUser = 1;\nlo";
    let menu = menu_at(text, text.len(), None, no_notes).expect("menu");
    assert_eq!(menu.source, MenuSource::CodeWord);
    let MenuEntry::Completion(first) = &menu.entries[0] else { panic!("{:?}", menu.entries[0]) };
    assert_eq!(first.word, "loadUser");
    assert_eq!(menu.entries[0].heading(), None);
    assert!(!starts_group(&menu.entries, 0));
    assert_eq!(row_child_index(&menu.entries, 0), 0);
    let (range, inserted, caret) = insertion(text, &menu.token, &menu.entries[0], "");
    assert_eq!((range, inserted.as_str(), caret), (text.len() - 2..text.len(), "loadUser", text.len() + 6));
    // A "/" in code is not the insert menu when it ends a word being completed.
    assert!(menu_at("```ts\nlet a = 1;\n", 17, None, no_notes).is_none());
}

#[test]
fn a_space_after_the_fence_language_offers_title_and_line() {
    let text = "```php ";
    let menu = menu_at(text, text.len(), None, no_notes).expect("menu");
    assert_eq!(menu.source, MenuSource::FenceAttribute);
    assert_eq!(menu.entries, [MenuEntry::FenceAttribute(FenceAttribute::Title), MenuEntry::FenceAttribute(FenceAttribute::Line)]);
    let text = "```php ti";
    let menu = menu_at(text, text.len(), None, no_notes).expect("menu");
    let (range, inserted, caret) = insertion(text, &menu.token, &menu.entries[0], "");
    assert_eq!((range, inserted.as_str()), (7..9, "title=\"\""));
    assert_eq!(caret, "```php title=\"".len(), "the caret lands inside the quotes");
}
