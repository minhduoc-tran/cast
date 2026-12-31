use super::super::apply_marked;
use super::*;

fn typed(marked: &str, c: char) -> Option<String> {
    apply_marked(marked, |text, selection| typed_edit(text, selection, c))
}

fn back(marked: &str) -> Option<String> {
    apply_marked(marked, |text, selection| backspace_edit(text, selection.start))
}

fn code(language: &str, body: &str) -> String {
    format!("```{language}\n{body}\n```")
}

#[test]
fn openers_bring_their_closer_and_closers_step_over() {
    assert_eq!(typed(&code("ts", "foo|"), '(').unwrap(), code("ts", "foo(|)"));
    assert_eq!(typed(&code("ts", "foo(|)"), ')').unwrap(), code("ts", "foo()|"));
    assert_eq!(typed(&code("ts", "foo((a|)"), ')'), None);
    assert_eq!(typed(&code("ts", "|foo"), '('), None);
    assert_eq!(typed("xem |", '(').unwrap(), "xem (|)");
}

#[test]
fn todos_note_links_and_fences_are_left_alone() {
    assert_eq!(typed("- |", '['), None);
    assert_eq!(typed("|", '*'), None);
    assert_eq!(typed("|", '`').unwrap(), "`|`");
    assert_eq!(typed("`|`", '`').unwrap(), "``|");
    assert_eq!(typed("``|", '`'), None);
}

#[test]
fn quotes_open_strings_only() {
    assert_eq!(typed(&code("ts", "a = |"), '\'').unwrap(), code("ts", "a = '|'"));
    assert_eq!(typed(&code("ts", "a = '|'"), '\'').unwrap(), code("ts", "a = ''|"));
    assert_eq!(typed(&code("ts", "don|"), '\''), None);
    assert_eq!(typed(&code("ts", "// it |"), '"'), None);
    assert_eq!(typed(&code("ts", "a = \"x |"), '\''), None);
    assert_eq!(typed(&code("rust", "&|"), '\''), None);
    assert_eq!(typed("it |", '\''), None);
}

#[test]
fn a_selection_is_wrapped_and_stays_selected() {
    assert_eq!(typed("một |hai| ba", '*').unwrap(), "một *|hai|* ba");
    assert_eq!(typed("một *|hai|* ba", '*').unwrap(), "một **|hai|** ba");
    assert_eq!(typed(&code("ts", "|a + b|"), '(').unwrap(), code("ts", "(|a + b|)"));
    assert_eq!(typed(&code("ts", "|a|"), '*'), None);
    assert_eq!(typed("|a\nb|", '*'), None);
    assert_eq!(typed("|a|", '-'), None);
}

#[test]
fn a_closer_lines_up_with_its_opener() {
    assert_eq!(typed(&code("ts", "  if (a) {\n    b\n    |"), '}').unwrap(), code("ts", "  if (a) {\n    b\n  }|"));
    assert_eq!(typed(&code("ts", "if (a) {\n  { b }\n  |"), '}').unwrap(), code("ts", "if (a) {\n  { b }\n}|"));
    assert_eq!(typed(&code("ts", "a\n  |"), '}'), None);
}

#[test]
fn tags_close_in_markup() {
    assert_eq!(typed(&code("html", "<div|"), '>').unwrap(), code("html", "<div>|</div>"));
    assert_eq!(typed("a <b|", '>'), None);
}

#[test]
fn backspace_takes_empty_pairs_and_whole_indents() {
    assert_eq!(back("a (|)").unwrap(), "a |");
    assert_eq!(back(&code("ts", "'|'")).unwrap(), code("ts", "|"));
    assert_eq!(back("``|`"), None);
    assert_eq!(back("(a|)"), None);
    assert_eq!(back(&code("py", "        |x")).unwrap(), code("py", "    |x"));
    assert_eq!(back(&code("ts", "   |x")).unwrap(), code("ts", "  |x"));
    assert_eq!(back("        |x"), None);
    assert_eq!(back("|"), None);
}

#[test]
fn odd_offsets_do_not_panic() {
    assert_eq!(typed_edit("đ", 1..1, '('), None);
    assert_eq!(typed_edit("a", 5..9, '('), None);
    assert_eq!(backspace_edit("đ", 1), None);
}
