use super::super::apply_marked;
use super::*;

fn mv(marked: &str, down: bool) -> Option<String> {
    apply_marked(marked, |text, selection| move_lines(text, selection, down))
}

fn comment(marked: &str) -> Option<String> {
    apply_marked(marked, toggle_comment)
}

fn task(marked: &str) -> Option<String> {
    apply_marked(marked, toggle_tasks)
}

#[test]
fn lines_move_with_their_selection() {
    assert_eq!(mv("một\nh|ai\nba", true).unwrap(), "một\nba\nh|ai");
    assert_eq!(mv("một\nh|ai\nba", false).unwrap(), "h|ai\nmột\nba");
    assert_eq!(mv("a\n|b\nc|\nd", false).unwrap(), "|b\nc|\na\nd");
    assert_eq!(mv("a\n|b\n|c", true).unwrap(), "a\nc\n|b|");
    assert_eq!(mv("a|", true), None);
    assert_eq!(mv("a|\nb", false), None);
    assert_eq!(mv("a|\n", true).unwrap(), "\na|");
}

#[test]
fn lines_are_doubled() {
    assert_eq!(apply_marked("a|b\nc", duplicate_lines).unwrap(), "ab\na|b\nc");
    assert_eq!(apply_marked("|a\nb|", duplicate_lines).unwrap(), "a\nb\n|a\nb|");
}

#[test]
fn comments_go_on_and_off_in_the_languages_way() {
    assert_eq!(comment("```ts\n  a|b\n```").unwrap(), "```ts\n  // a|b\n```");
    assert_eq!(comment("```ts\n  // a|b\n```").unwrap(), "```ts\n  a|b\n```");
    assert_eq!(comment("```py\n|if a:\n\n    b|\n```").unwrap(), "```py\n# |if a:\n\n#     b|\n```");
    assert_eq!(comment("```html\n<p>|\n```").unwrap(), "```html\n<!-- <p>| -->\n```");
    assert_eq!(comment("```html\n<!-- <p>| -->\n```").unwrap(), "```html\n<p>|\n```");
    assert_eq!(comment("```css\na|\n```").unwrap(), "```css\n/* a| */\n```");
    assert_eq!(comment("```json\n|1\n```"), None);
    assert_eq!(comment("chữ|"), None);
}

#[test]
fn todos_are_ticked_together() {
    assert_eq!(task("- [ ] a|").unwrap(), "- [x] a|");
    assert_eq!(task("- [x] a|").unwrap(), "- [ ] a|");
    assert_eq!(task("|- [ ] a\n- [x] b\nc|").unwrap(), "|- [x] a\n- [x] b\nc|");
}

#[test]
fn other_lines_become_todos() {
    assert_eq!(task("việc|").unwrap(), "- [ ] việc|");
    assert_eq!(task("- việc|").unwrap(), "- [ ] việc|");
    assert_eq!(task("> việc|").unwrap(), "> - [ ] việc|");
    assert_eq!(task("|").unwrap(), "- [ ] |");
    assert_eq!(task("```\na|\n```"), None);
}

#[test]
fn a_code_line_opens_below() {
    let below = |marked: &str| apply_marked(marked, |text, selection| open_code_line_below(text, selection.start));
    assert_eq!(below("```ts\n  a|b\n```").unwrap(), "```ts\n  ab\n  |\n```");
    assert_eq!(below("```ts\na|b\n```").unwrap(), "```ts\nab\n|\n```");
    assert_eq!(below("a|b"), None);
}
