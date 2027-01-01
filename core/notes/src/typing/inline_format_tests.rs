use super::super::apply_marked;
use super::InlineFormat::*;
use super::*;

fn toggle(marked: &str, format: InlineFormat) -> Option<String> {
    apply_marked(marked, |text, selection| toggle_format(text, selection, format))
}

#[test]
fn a_selection_goes_bold_and_back() {
    assert_eq!(toggle("một |hai| ba", Bold).unwrap(), "một **|hai|** ba");
    assert_eq!(toggle("một **|hai|** ba", Bold).unwrap(), "một |hai| ba");
    assert_eq!(toggle("một |**hai**| ba", Bold).unwrap(), "một |hai| ba");
    assert_eq!(toggle("một| hai |ba", Bold).unwrap(), "một **|hai|** ba");
}

#[test]
fn bold_and_italic_do_not_mistake_each_other() {
    assert_eq!(toggle("**|a|**", Italic).unwrap(), "***|a|***");
    assert_eq!(toggle("***|a|***", Italic).unwrap(), "**|a|**");
    assert_eq!(toggle("***|a|***", Bold).unwrap(), "*|a|*");
    assert_eq!(toggle("*|a|*", Bold).unwrap(), "***|a|***");
}

#[test]
fn at_the_caret_it_takes_the_word_or_opens_a_pair() {
    assert_eq!(toggle("tiế|ng", Bold).unwrap(), "**tiế|ng**");
    assert_eq!(toggle("**tiế|ng**", Bold).unwrap(), "tiế|ng");
    assert_eq!(toggle("a |", Bold).unwrap(), "a **|**");
    assert_eq!(toggle("a **|**", Bold).unwrap(), "a |");
    assert_eq!(toggle("a **b c|**", Bold).unwrap(), "a **b c**|");
    assert_eq!(toggle("|", Strike).unwrap(), "~~|~~");
    assert_eq!(toggle("x|", Code).unwrap(), "`x|`");
}

#[test]
fn every_line_gets_its_own_marks_after_its_marker() {
    assert_eq!(toggle("|- a\n- [ ] b\n\n> c|", Bold).unwrap(), "|- **a**\n- [ ] **b**\n\n> **c**|");
    assert_eq!(toggle("|- **a**\n- **b**|", Bold).unwrap(), "|- a\n- b|");
}

#[test]
fn code_blocks_and_blanks_are_left_alone() {
    assert_eq!(toggle("```\n|a|\n```", Bold), None);
    assert_eq!(toggle("a|  |b", Bold), None);
}

#[test]
fn a_heading_keeps_its_mark_and_code_in_between_stays() {
    assert_eq!(toggle("|## a|", Bold).unwrap(), "|## **a**|");
    assert_eq!(toggle("|a\n```\nx\n```\nb|", Bold).unwrap(), "|**a**\n```\nx\n```\n**b**|");
}

#[test]
fn in_a_table_every_cell_gets_its_own_marks() {
    let text = "| a | b |\n| --- | --- |\n| c | |";
    let edit = toggle_format(text, 0..text.len(), Bold).unwrap();
    assert_eq!(edit.text, "| **a** | **b** |\n| --- | --- |\n| **c** | |");
    let back = toggle_format(&edit.text, 0..edit.text.len(), Bold).unwrap();
    assert_eq!(back.text, text);
    assert_eq!(toggle_format(text, 2..7, Italic).unwrap().text, "*a* | *b*");
    assert_eq!(wrap_link(text, 2..7), None);
    assert_eq!(wrap_link(text, 2..3).unwrap().text, "[a]()");
}

#[test]
fn links_put_the_caret_where_something_is_missing() {
    let link = |marked: &str| apply_marked(marked, wrap_link);
    assert_eq!(link("xem |đây|").unwrap(), "xem [đây](|)");
    assert_eq!(link("|https://a.vn|").unwrap(), "[|](https://a.vn)");
    assert_eq!(link("a |").unwrap(), "a [|]()");
    assert_eq!(link("|a\nb|"), None);
}

#[test]
fn an_address_pasted_over_words_links_them() {
    let paste = |marked: &str, pasted: &str| {
        apply_marked(marked, |text, selection| paste_link(text, selection, pasted))
    };
    assert_eq!(paste("xem |đây| nha", "https://a.vn/x\n").unwrap(), "xem [đây](https://a.vn/x)| nha");
    assert_eq!(paste("xem |đây|", "không phải link"), None);
    assert_eq!(paste("xem |", "https://a.vn"), None);
    assert_eq!(paste("[a](|https://b.vn|)", "https://a.vn"), None);
    assert_eq!(paste("```\n|a|\n```", "https://a.vn"), None);
}
