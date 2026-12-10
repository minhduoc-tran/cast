use super::*;

/// Applies Tab (`out`: Shift+Tab) to `marked`, whose `[` and `]` mark the selection (`|` a caret), and
/// returns the result marked the same way.
fn tab(marked: &str, out: bool) -> String {
    let (text, selection) = if let Some(caret) = marked.find('|') {
        (marked.replacen('|', "", 1), caret..caret)
    } else {
        let start = marked.find('[').unwrap();
        let end = marked.find(']').unwrap() - 1;
        (marked.replacen('[', "", 1).replacen(']', "", 1), start..end)
    };
    let Some(edit) = indent_lines(&text, selection, out) else {
        return marked.to_owned();
    };
    let mut new = text.clone();
    new.replace_range(edit.range, &edit.text);
    if edit.selection.is_empty() {
        new.insert(edit.selection.start, '|');
    } else {
        new.insert(edit.selection.end, ']');
        new.insert(edit.selection.start, '[');
    }
    new
}

#[test]
fn tab_nests_a_list_item_under_the_one_above() {
    assert_eq!(tab("- a\n- b|", false), "- a\n  - b|");
    assert_eq!(tab("1. a\n2. b|", false), "1. a\n   2. b|");
    assert_eq!(tab("- a\n  - b\n- c|", false), "- a\n  - b\n  - c|");
    assert_eq!(tab("- [ ] a\n- [ ] |b", false), "- [ ] a\n  - [ ] |b");
}

#[test]
fn shift_tab_moves_an_item_to_its_parents_level() {
    assert_eq!(tab("- a\n  - b|", true), "- a\n- b|");
    assert_eq!(tab("1. a\n   - b|", true), "1. a\n- b|");
    assert_eq!(tab("- a|", true), "- a|");
}

#[test]
fn a_first_item_cannot_nest_and_fences_in_items_are_seen() {
    assert_eq!(tab("Para\n- a|", false), "Para\n- a|");
    assert_eq!(tab("- step\n- ```js\n  x\n  ```\n- a\n- b|", false), "- step\n- ```js\n  x\n  ```\n- a\n  - b|");
}

#[test]
fn tab_off_a_list_inserts_spaces_to_the_next_stop() {
    assert_eq!(tab("ab|", false), "ab  |");
    assert_eq!(tab("|x", false), "    |x");
    assert_eq!(tab("    |x", true), "|x");
    assert_eq!(tab("  x|", true), "x|");
}

#[test]
fn a_selection_indents_every_line_it_touches() {
    assert_eq!(tab("[a\nb\n]c", false), "    [a\n    b\n]c");
    assert_eq!(tab("    [a\n\n    b]", true), "[a\n\nb]");
    assert_eq!(tab("- a\n[- b\n  - c]", false), "- a\n  [- b\n    - c]");
}

#[test]
fn code_blocks_use_their_language_indent_and_no_list_nesting() {
    assert_eq!(tab("```ts\nx|\n```", false), "```ts\nx |\n```");
    assert_eq!(tab("```yaml\n- a\n- b|\n```", false), "```yaml\n- a\n- b |\n```");
    assert_eq!(tab("```py\n[a\nb]\n```", false), "```py\n    [a\n    b]\n```");
}
