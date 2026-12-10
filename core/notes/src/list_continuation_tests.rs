use super::*;

/// The text after Enter at the end of `text` (the caret is at the `|`), with the caret shown as `|`.
fn enter(text: &str) -> Option<String> {
    let caret = text.find('|').expect("a caret");
    let text = text.replacen('|', "", 1);
    let edit = continue_list(&text, caret)?;
    let mut after = text.clone();
    after.replace_range(edit.range, &edit.text);
    after.insert(edit.caret, '|');
    Some(after)
}

#[test]
fn numbered_items_count_up() {
    assert_eq!(enter("1. milk|").as_deref(), Some("1. milk\n2. |"));
    assert_eq!(enter("9) eggs|").as_deref(), Some("9) eggs\n10) |"));
}

#[test]
fn bullets_keep_their_character_and_indent() {
    assert_eq!(enter("- a|").as_deref(), Some("- a\n- |"));
    assert_eq!(enter("  * nested|").as_deref(), Some("  * nested\n  * |"));
    assert_eq!(enter("+ plus|").as_deref(), Some("+ plus\n+ |"));
}

#[test]
fn a_task_continues_unticked() {
    assert_eq!(enter("- [x] done|").as_deref(), Some("- [x] done\n- [ ] |"));
    assert_eq!(enter("1. [ ] first|").as_deref(), Some("1. [ ] first\n2. [ ] |"));
}

#[test]
fn quotes_and_alerts_continue() {
    assert_eq!(enter("> said|").as_deref(), Some("> said\n> |"));
    assert_eq!(enter("> [!NOTE]|").as_deref(), Some("> [!NOTE]\n> |"));
    assert_eq!(enter("> - in a quote|").as_deref(), Some("> - in a quote\n> - |"));
}

#[test]
fn an_empty_item_ends_the_list() {
    assert_eq!(enter("1. milk\n2. |").as_deref(), Some("1. milk\n|"));
    assert_eq!(enter("- a\n- [ ] |").as_deref(), Some("- a\n|"));
    assert_eq!(enter("> a\n> |").as_deref(), Some("> a\n|"));
    // Inside a quote, only the list ends.
    assert_eq!(enter("> - a\n> - |").as_deref(), Some("> - a\n> |"));
}

#[test]
fn enter_mid_item_splits_it() {
    assert_eq!(enter("1. ab|cd").as_deref(), Some("1. ab\n2. |cd"));
}

#[test]
fn plain_lines_and_markers_without_a_space_are_left_alone() {
    assert_eq!(enter("hello|"), None);
    assert_eq!(enter("-dash|"), None);
    assert_eq!(enter("1.5 kg|"), None);
    assert_eq!(enter("2026. year|").as_deref(), Some("2026. year\n2027. |"));
}

#[test]
fn the_caret_inside_the_marker_is_a_plain_enter() {
    assert_eq!(enter("1|. a"), None);
    assert_eq!(enter("|- a"), None);
}

#[test]
fn code_fences_are_left_alone() {
    assert_eq!(enter("```\n- not a list|"), None);
    assert_eq!(enter("```\ncode\n```\n- a list|").as_deref(), Some("```\ncode\n```\n- a list\n- |"));
}

#[test]
fn vietnamese_text_keeps_byte_offsets_right() {
    assert_eq!(enter("1. Đi chợ|").as_deref(), Some("1. Đi chợ\n2. |"));
    assert_eq!(enter("- mua cá| rô").as_deref(), Some("- mua cá\n- | rô"));
}
