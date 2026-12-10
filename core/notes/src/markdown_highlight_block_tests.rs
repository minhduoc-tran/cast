//! `highlight_spans` on blocks: lists, quotes, code, rules, odd input.

use super::*;
use MarkdownSpanKind::*;

/// The `(kind, text)` of every span, in the order returned.
fn spans(source: &str) -> Vec<(MarkdownSpanKind, &str)> {
    highlight_spans(source).into_iter().map(|s| (s.kind, &source[s.range])).collect()
}

#[test]
fn list_markers_bullets_and_numbers() {
    assert_eq!(spans("- a\n- b\n"), [(ListMarker, "-"), (ListMarker, "-")]);
    assert_eq!(spans("1. a\n2. b"), [(ListMarker, "1."), (ListMarker, "2.")]);
    assert_eq!(spans("10) x"), [(ListMarker, "10)")]);
    assert_eq!(spans("* a\n+ b").len(), 1 + 1);
}

#[test]
fn nested_list_marker_skips_indentation() {
    let s = spans("- a\n  - b\n");
    assert_eq!(s, [(ListMarker, "-"), (ListMarker, "-")]);
    let second = highlight_spans("- a\n  - b\n")[1].range.clone();
    assert_eq!(second, 6..7);
}

#[test]
fn task_markers_report_checked_state() {
    assert_eq!(
        spans("- [ ] todo\n- [x] done\n"),
        [
            (ListMarker, "-"),
            (TaskMarker { checked: false }, "[ ]"),
            (ListMarker, "-"),
            (TaskMarker { checked: true }, "[x]"),
        ]
    );
}

#[test]
fn quote_markers_on_every_line_including_nested() {
    assert_eq!(spans("> a\n> b\n"), [(QuoteMarker, ">"), (QuoteMarker, ">")]);
    assert_eq!(spans("> > deep"), [(QuoteMarker, ">"), (QuoteMarker, ">")]);
    let lazy = spans("> a\nlazy\n");
    assert_eq!(lazy, [(QuoteMarker, ">")]);
}

#[test]
fn fenced_code_marks_fences_and_body_and_hides_inner_markup() {
    let s = spans("```rust\nlet **x** = `y`;\n```\n");
    assert_eq!(s, [(CodeFence, "```rust"), (CodeBlock, "let **x** = `y`;"), (Code(CodeTokenKind::Keyword), "let"), (CodeFence, "```")]);
}

#[test]
fn unclosed_and_tilde_fences() {
    assert_eq!(spans("```\nabc"), [(CodeFence, "```"), (CodeBlock, "abc")]);
    assert_eq!(spans("~~~\nabc\n~~~"), [(CodeFence, "~~~"), (CodeBlock, "abc"), (CodeFence, "~~~")]);
    assert_eq!(spans("```\n```"), [(CodeFence, "```"), (CodeFence, "```")]);
}

#[test]
fn indented_code_is_a_code_block() {
    assert_eq!(spans("para\n\n    let x = 1;\n"), [(CodeBlock, "let x = 1;")]);
}

#[test]
fn horizontal_rule() {
    assert_eq!(spans("a\n\n---\n\nb"), [(Rule, "---")]);
}

#[test]
fn vietnamese_text_keeps_offsets_on_char_boundaries() {
    let source = "# Tiếng Việt\n\n**đậm** và *nghiêng* và `mã`\n- [x] xong việc\n> trích dẫn ơ\n";
    let all = highlight_spans(source);
    assert!(!all.is_empty());
    for span in &all {
        assert!(source.is_char_boundary(span.range.start), "{span:?}");
        assert!(source.is_char_boundary(span.range.end), "{span:?}");
        assert!(span.range.start < span.range.end && span.range.end <= source.len(), "{span:?}");
    }
    let s = spans(source);
    assert!(s.contains(&(Heading(1), "Tiếng Việt")));
    assert!(s.contains(&(Strong, "**đậm**")));
    assert!(s.contains(&(Emphasis, "*nghiêng*")));
    assert!(s.contains(&(InlineCode, "`mã`")));
    assert!(s.contains(&(TaskMarker { checked: true }, "[x]")));
}

#[test]
fn spans_are_sorted_by_start_with_outer_first() {
    let all = highlight_spans("# a **b** `c` [d](e)\n- [ ] f\n> g\n");
    for pair in all.windows(2) {
        let (a, b) = (&pair[0].range, &pair[1].range);
        assert!(a.start < b.start || (a.start == b.start && a.end >= b.end), "{pair:?}");
    }
}

#[test]
fn never_panics_on_odd_input() {
    for source in [
        "*", "**", "`", "[", "[]()", "![", "> ", ">>>", "#", "# ", "- [", "```", "~~", "\n\n\n", "1.", "<", "[a](",
        "***a**b*", "- \n- \n", "\u{feff}# x", "a\r\n\r\n- b\r\n", "[é](é)", "> ```\n> x\n> ```", "- ```\n  x\n  ```",
    ] {
        for span in highlight_spans(source) {
            assert!(source.is_char_boundary(span.range.start) && source.is_char_boundary(span.range.end));
            assert!(span.range.start < span.range.end && span.range.end <= source.len());
        }
    }
}

#[test]
fn a_20kb_note_highlights_quickly() {
    let block = "# Heading é\n\nSome **bold** and *italic* text with `code` and [link](https://x.dev).\n\
                 - [ ] task one\n- [x] task two\n> quote line\n\n```\ncode here\n```\n\n";
    let source = block.repeat(20_000 / block.len() + 1);
    let started = std::time::Instant::now();
    let count = highlight_spans(&source).len();
    // Measured well under 2 ms in release; the bound is generous for debug builds and loaded machines.
    assert!(started.elapsed() < std::time::Duration::from_millis(100), "{:?}", started.elapsed());
    assert!(count > 100);
}
