use super::*;
use crate::markdown_blocks::{AlertKind, Align, InlineSpan, SpanStyle};

fn plain(text: &str) -> InlineSpan {
    InlineSpan { text: text.into(), style: SpanStyle::default(), link: None }
}

fn styled(text: &str, style: SpanStyle) -> InlineSpan {
    InlineSpan { text: text.into(), style, link: None }
}

fn first_spans(source: &str) -> Vec<InlineSpan> {
    match parse_markdown(source).remove(0) {
        Block::Paragraph(spans) | Block::Heading { spans, .. } => spans,
        other => panic!("not text: {other:?}"),
    }
}

#[test]
fn headings_and_paragraphs() {
    let blocks = parse_markdown("# One\n\n### Three\n\nText here\n");
    assert_eq!(
        blocks,
        [
            Block::Heading { level: 1, spans: vec![plain("One")] },
            Block::Heading { level: 3, spans: vec![plain("Three")] },
            Block::Paragraph(vec![plain("Text here")]),
        ]
    );
    assert!(parse_markdown("").is_empty());
}

#[test]
fn inline_styles() {
    let spans = first_spans("a **b** *c* ~~d~~ `e` ***f***");
    let bold = SpanStyle { bold: true, ..SpanStyle::default() };
    let italic = SpanStyle { italic: true, ..SpanStyle::default() };
    let strike = SpanStyle { strike: true, ..SpanStyle::default() };
    let code = SpanStyle { code: true, ..SpanStyle::default() };
    let both = SpanStyle { bold: true, italic: true, ..SpanStyle::default() };
    assert_eq!(
        spans,
        [
            plain("a "),
            styled("b", bold),
            plain(" "),
            styled("c", italic),
            plain(" "),
            styled("d", strike),
            plain(" "),
            styled("e", code),
            plain(" "),
            styled("f", both),
        ]
    );
}

#[test]
fn links_and_images_carry_their_url() {
    let spans = first_spans("see [the **site**](https://a.b) and ![alt text](img.png)");
    assert_eq!(spans[1].text, "the ");
    assert_eq!(spans[1].link.as_deref(), Some("https://a.b"));
    assert!(spans[2].style.bold && spans[2].link.as_deref() == Some("https://a.b"));
    assert_eq!(spans[4].text, "alt text");
    assert_eq!(spans[4].link.as_deref(), Some("img.png"));
}

#[test]
fn breaks_become_space_and_newline() {
    assert_eq!(first_spans("a\nb"), [plain("a b")]);
    assert_eq!(first_spans("a  \nb"), [plain("a\nb")]);
}

#[test]
fn html_is_literal_text() {
    assert_eq!(first_spans("x <b>y</b>"), [plain("x <b>y</b>")]);
    let blocks = parse_markdown("<div>hi</div>\n");
    assert_eq!(blocks, [Block::Paragraph(vec![plain("<div>hi</div>\n")])]);
}

#[test]
fn bullet_and_numbered_lists_with_nesting() {
    let blocks = parse_markdown("- a\n  - b\n- c\n\n3. x\n4. y\n");
    let Block::List { ordered: None, items } = &blocks[0] else { panic!("{blocks:?}") };
    assert_eq!(items.len(), 2);
    assert_eq!(items[0].blocks[0], Block::Paragraph(vec![plain("a")]));
    let Block::List { items: inner, .. } = &items[0].blocks[1] else { panic!() };
    assert_eq!(inner[0].blocks, [Block::Paragraph(vec![plain("b")])]);
    let Block::List { ordered, items } = &blocks[1] else { panic!() };
    assert_eq!((*ordered, items.len()), (Some(3), 2));
}

#[test]
fn loose_list_items_keep_their_paragraphs() {
    let blocks = parse_markdown("- a\n\n  more\n- b\n");
    let Block::List { items, .. } = &blocks[0] else { panic!() };
    assert_eq!(items[0].blocks.len(), 2);
}

#[test]
fn task_items_know_state_and_offset_in_bytes() {
    let source = "Đi chợ\n\n- [ ] sữa\n- [x] trứng\n";
    let blocks = parse_markdown(source);
    let Block::List { items, .. } = &blocks[1] else { panic!("{blocks:?}") };
    let first = items[0].task.unwrap();
    let second = items[1].task.unwrap();
    assert!(!first.checked && second.checked);
    assert_eq!(&source[first.offset..first.offset + 3], "[ ]");
    assert_eq!(&source[second.offset..second.offset + 3], "[x]");
    assert_eq!(items[0].blocks, [Block::Paragraph(vec![plain("sữa")])]);
}

#[test]
fn nested_tasks_and_plain_items_mix() {
    let source = "- [x] a\n  - [ ] b\n- plain\n";
    let Block::List { items, .. } = &parse_markdown(source)[0] else { panic!() };
    assert!(items[0].task.unwrap().checked);
    assert!(items[1].task.is_none());
    let Block::List { items: inner, .. } = &items[0].blocks[1] else { panic!() };
    let task = inner[0].task.unwrap();
    assert_eq!(&source[task.offset..task.offset + 3], "[ ]");
}

#[test]
fn code_blocks_keep_task_syntax_as_text() {
    let blocks = parse_markdown("```rust extra\n- [ ] x\nlet a = 1;\n```\n\n    indented\n");
    assert_eq!(blocks[0], Block::CodeBlock { info: Some("rust extra".into()), text: "- [ ] x\nlet a = 1;".into() });
    assert_eq!(blocks[1], Block::CodeBlock { info: None, text: "indented".into() });
    assert_eq!(parse_markdown("```\n```\n"), [Block::CodeBlock { info: None, text: String::new() }]);
}

#[test]
fn block_quotes_hold_blocks_including_lists() {
    let blocks = parse_markdown("> quoted\n>\n> - one\n> - two\n");
    let Block::Quote(inner) = &blocks[0] else { panic!("{blocks:?}") };
    assert_eq!(inner[0], Block::Paragraph(vec![plain("quoted")]));
    assert!(matches!(&inner[1], Block::List { items, .. } if items.len() == 2));
}

#[test]
fn github_alerts_become_alert_blocks_without_their_marker_line() {
    let source = "> [!WARNING]\n> Back up first.\n\n> [!tip]\n> Lowercase works too.\n\n> [!NOPE]\n> a quote\n";
    let blocks = parse_markdown(source);
    let body = vec![Block::Paragraph(vec![plain("Back up first.")])];
    assert_eq!(blocks[0], Block::Alert { kind: AlertKind::Warning, blocks: body });
    assert!(matches!(&blocks[1], Block::Alert { kind: AlertKind::Tip, .. }));
    // An unknown kind stays a quote, its marker as text.
    let Block::Quote(inner) = &blocks[2] else { panic!("{blocks:?}") };
    assert!(matches!(&inner[0], Block::Paragraph(spans) if spans.iter().any(|span| span.text.contains("NOPE"))));
}

#[test]
fn tables_have_alignments_header_and_rows() {
    let blocks = parse_markdown("| A | **B** | C |\n|:--|:-:|--:|\n| 1 | 2 | 3 |\n| x | y | z |\n");
    let Block::Table { aligns, header, rows } = &blocks[0] else { panic!("{blocks:?}") };
    assert_eq!(aligns, &[Align::Left, Align::Center, Align::Right]);
    assert_eq!(header.len(), 3);
    assert_eq!(header[0], [plain("A")]);
    assert!(header[1][0].style.bold);
    assert_eq!(rows.len(), 2);
    assert_eq!(rows[1][2], [plain("z")]);
}

#[test]
fn rules_split_blocks() {
    let blocks = parse_markdown("a\n\n---\n\nb\n");
    assert_eq!(blocks[1], Block::Rule);
    assert_eq!(blocks.len(), 3);
}

#[test]
fn vietnamese_text_is_kept() {
    assert_eq!(first_spans("# Đi chợ **sữa**")[0], plain("Đi chợ "));
}

#[test]
fn mermaid_fences_expose_their_source() {
    let blocks = parse_markdown("```mermaid\nflowchart TD\n    A --> B\n```\n\n```Mermaid title\ngraph LR\n```\n");
    assert_eq!(blocks[0].mermaid_source(), Some("flowchart TD\n    A --> B"));
    assert_eq!(blocks[1].mermaid_source(), Some("graph LR"));
}

#[test]
fn other_code_is_not_mermaid() {
    let blocks = parse_markdown("```rust\nfn main() {}\n```\n\n```\nmermaid\n```\n\n    indented\n\ntext\n");
    assert!(blocks.iter().all(|block| block.mermaid_source().is_none()), "{blocks:?}");
}
