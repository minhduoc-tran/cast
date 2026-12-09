use super::*;
use MarkdownSpanKind::*;

/// The `(kind, text)` of every span, in the order returned.
fn spans(source: &str) -> Vec<(MarkdownSpanKind, &str)> {
    highlight_spans(source).into_iter().map(|s| (s.kind, &source[s.range])).collect()
}

#[test]
fn plain_text_and_empty_have_no_spans() {
    assert!(spans("").is_empty());
    assert!(spans("just words, nothing special\n\nmore words").is_empty());
}

#[test]
fn atx_headings_mark_hashes_and_text() {
    assert_eq!(spans("# One\n"), [(HeadingMarker, "#"), (Heading(1), "One")]);
    assert_eq!(spans("### Three\n"), [(HeadingMarker, "###"), (Heading(3), "Three")]);
    assert_eq!(spans("###### Six"), [(HeadingMarker, "######"), (Heading(6), "Six")]);
}

#[test]
fn heading_with_inline_markup_and_no_trailing_newline() {
    let s = spans("## A **b**");
    assert!(s.contains(&(Heading(2), "A **b**")));
    assert!(s.contains(&(Strong, "**b**")));
}

#[test]
fn setext_headings_are_not_marked() {
    assert!(spans("Title\n=====\n").is_empty());
}

#[test]
fn strong_emphasis_strike_with_delimiters() {
    assert_eq!(
        spans("**bold** and *it* and ~~gone~~"),
        [
            (Strong, "**bold**"),
            (Delimiter, "**"),
            (Delimiter, "**"),
            (Emphasis, "*it*"),
            (Delimiter, "*"),
            (Delimiter, "*"),
            (Strike, "~~gone~~"),
            (Delimiter, "~~"),
            (Delimiter, "~~"),
        ]
    );
}

#[test]
fn underscore_emphasis_uses_one_byte_delimiters() {
    let s = spans("a _b_ c");
    assert!(s.contains(&(Emphasis, "_b_")));
    assert_eq!(s.iter().filter(|(k, t)| *k == Delimiter && *t == "_").count(), 2);
}

#[test]
fn nested_bold_and_italic_inner_comes_after_outer() {
    let s = spans("**bold *it***");
    assert_eq!(s[0], (Strong, "**bold *it***"));
    let strong = s.iter().position(|x| x.0 == Strong).unwrap();
    let emphasis = s.iter().position(|x| x.0 == Emphasis).unwrap();
    assert!(strong < emphasis);
    assert_eq!(s[emphasis].1, "*it*");
}

#[test]
fn inline_code_marks_backticks_and_hides_inner_markup() {
    let s = spans("a `**not bold**` b");
    assert_eq!(s, [(InlineCode, "`**not bold**`"), (Delimiter, "`"), (Delimiter, "`")]);
    let double = spans("``a`b``");
    assert_eq!(double[0], (InlineCode, "``a`b``"));
    assert_eq!(double[1], (Delimiter, "``"));
}

#[test]
fn links_split_text_url_and_brackets() {
    assert_eq!(
        spans("see [the docs](https://x.dev/a) now"),
        [(Delimiter, "["), (LinkText, "the docs"), (Delimiter, "]"), (LinkUrl, "(https://x.dev/a)")]
    );
}

#[test]
fn link_text_may_hold_inline_markup() {
    let s = spans("[**hi**](u)");
    assert!(s.contains(&(LinkText, "**hi**")));
    assert!(s.contains(&(Strong, "**hi**")));
    assert!(s.contains(&(LinkUrl, "(u)")));
}

#[test]
fn autolinks_and_images() {
    assert_eq!(spans("<https://x.dev>"), [(LinkText, "<https://x.dev>")]);
    let s = spans("![alt](pic.png)");
    assert!(s.contains(&(LinkText, "alt")));
    assert!(s.contains(&(LinkUrl, "(pic.png)")));
}
