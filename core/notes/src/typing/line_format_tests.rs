use super::super::apply_marked;
use super::LineFormat::*;
use super::*;

fn toggle(marked: &str, format: LineFormat) -> Option<String> {
    apply_marked(marked, |text, selection| toggle_line_format(text, selection, format))
}

#[test]
fn a_heading_goes_on_changes_level_and_comes_off() {
    assert_eq!(toggle("một |hai|", Heading(2)).unwrap(), "## một |hai|");
    assert_eq!(toggle("## một |hai|", Heading(1)).unwrap(), "# một |hai|");
    assert_eq!(toggle("# một |hai|", Heading(1)).unwrap(), "một |hai|");
    assert_eq!(toggle("> |đá|", Heading(3)).unwrap(), "> ### |đá|");
}

#[test]
fn one_list_takes_the_place_of_another() {
    assert_eq!(toggle("|a\n\nb|", Bullet).unwrap(), "- |a\n\n- b|");
    assert_eq!(toggle("- |a\n- b|", Numbered).unwrap(), "1. |a\n2. b|");
    assert_eq!(toggle("1. |a\n2. b|", Todo).unwrap(), "- [ ] |a\n- [ ] b|");
    assert_eq!(toggle("- [x] |a\n- b|", Todo).unwrap(), "- [x] |a\n- [ ] b|");
    assert_eq!(toggle("- [x] |a|", Todo).unwrap(), "|a|");
    assert_eq!(toggle("# |a|", Bullet).unwrap(), "- |a|");
}

#[test]
fn nested_lines_count_on_their_own() {
    assert_eq!(toggle("|- a\n  - b\n  - c\n- d\n  - e|", Numbered).unwrap(), "1. |a\n   1. b\n   2. c\n2. d\n   1. e|");
}

#[test]
fn a_quote_holds_together_over_blank_lines() {
    assert_eq!(toggle("|a\n\nb|", Quote).unwrap(), "> |a\n>\n> b|");
    assert_eq!(toggle("> |a\n>\n> b|", Quote).unwrap(), "|a\n\nb|");
    assert_eq!(toggle("- |a|", Quote).unwrap(), "> - |a|");
}

#[test]
fn code_and_tables_are_left_alone() {
    assert_eq!(toggle("|a\n```\n# x\n```\nb|", Heading(1)).unwrap(), "# |a\n```\n# x\n```\n# b|");
    assert_eq!(toggle("```\n|a|\n```", Bullet), None);
    let table = "| a |\n| --- |\n| b |";
    assert_eq!(toggle_line_format(table, 18..19, Bullet), None);
    assert_eq!(toggle_line_format(table, 0..table.len(), Quote), None);
}

#[test]
fn says_what_the_lines_are() {
    assert!(has_line_format("- a\n\n- b", 0..8, Bullet) && !has_line_format("- a\nb", 0..5, Bullet));
    assert!(has_line_format("> # a", 4..5, Quote) && has_line_format("> # a", 4..5, Heading(1)));
    assert!(!has_line_format("- [ ] a", 6..7, Bullet));
}
