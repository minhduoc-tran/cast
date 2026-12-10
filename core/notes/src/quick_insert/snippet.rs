//! The text each "/" entry inserts, and where the caret lands in it.

use super::catalog::QuickInsert;

/// Where an insertion lands, so block entries get a line of their own.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ExpansionContext {
    /// Today as the caller formats it (the date entry inserts it as is).
    pub today: String,
    /// Nothing but whitespace sits before the insertion on its line.
    pub at_line_start: bool,
    /// The line above the insertion's line has text.
    pub line_above_has_text: bool,
}

impl ExpansionContext {
    /// The context for inserting right after `before` (the text up to the
    /// start of the "/" token).
    pub fn after(before: &str, today: impl Into<String>) -> Self {
        let (above, line) = before.rsplit_once('\n').map_or((None, before), |(above, line)| (Some(above), line));
        let line_above = above.and_then(|above| above.rsplit('\n').next());
        Self {
            today: today.into(),
            at_line_start: line.trim().is_empty(),
            line_above_has_text: line_above.is_some_and(|line| !line.trim().is_empty()),
        }
    }
}

/// Text to insert and the caret's byte offset inside it.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Expansion {
    pub text: String,
    pub caret: usize,
}

/// The fenced starter flowchart, split at the caret: it lands on the end of the first node's label ("Start").
const MERMAID_BEFORE_CARET: &str = "```mermaid\nflowchart TD\n    A[Start";
const MERMAID_AFTER_CARET: &str = "] --> B{Decision}\n    B -->|Yes| C[Do it]\n    B -->|No| D[Skip]\n```\n";

/// The text for `kind` in `context`. Block entries start on a new line when
/// the insertion is mid-line; a divider also gets a blank line above text,
/// else the text would become a heading (`text\n---`).
pub fn expand(kind: QuickInsert, context: &ExpansionContext) -> Expansion {
    let fence;
    let alert;
    let (before_caret, after_caret): (&str, &str) = match kind {
        QuickInsert::Heading1 => ("# ", ""),
        QuickInsert::Heading2 => ("## ", ""),
        QuickInsert::Heading3 => ("### ", ""),
        QuickInsert::Heading4 => ("#### ", ""),
        QuickInsert::Bullet => ("- ", ""),
        QuickInsert::Numbered => ("1. ", ""),
        QuickInsert::Todo => ("- [ ] ", ""),
        QuickInsert::Code => ("```\n", "\n```\n"),
        QuickInsert::CodeIn(language) => {
            fence = format!("```{}\n", language.tag());
            (fence.as_str(), "\n```\n")
        }
        QuickInsert::CodeFor(framework) => {
            fence = format!("```{}\n", framework.info());
            (fence.as_str(), "\n```\n")
        }
        QuickInsert::Quote => ("> ", ""),
        // The caret on the alert's first body line.
        QuickInsert::Alert(kind) => {
            alert = format!("> [!{}]\n> ", kind.marker());
            (alert.as_str(), "")
        }
        QuickInsert::Divider => ("---\n", ""),
        // The caret goes in the first body cell.
        QuickInsert::Table => ("| Column | Column |\n| --- | --- |\n| ", "| |"),
        // A starter flowchart; the caret ends the first node's label.
        QuickInsert::Mermaid => (MERMAID_BEFORE_CARET, MERMAID_AFTER_CARET),
        QuickInsert::Link => ("[", "](https://)"),
        // Opens the note list (see `find_note_link_token`).
        QuickInsert::NoteLink => ("[[", ""),
        QuickInsert::Image => ("![", "](https://)"),
        QuickInsert::Bold => ("**", "**"),
        QuickInsert::Italic => ("*", "*"),
        QuickInsert::Strike => ("~~", "~~"),
        QuickInsert::InlineCode => ("`", "`"),
        QuickInsert::Date => (context.today.as_str(), ""),
    };
    let lead = match kind {
        _ if kind.is_inline() => "",
        QuickInsert::Divider if !context.at_line_start => "\n\n",
        QuickInsert::Divider if context.line_above_has_text => "\n",
        _ if !context.at_line_start => "\n",
        _ => "",
    };
    Expansion { text: format!("{lead}{before_caret}{after_caret}"), caret: lead.len() + before_caret.len() }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::markdown_blocks::AlertKind;
    use crate::code_syntax::CodeLanguage;

    fn start() -> ExpansionContext {
        ExpansionContext { today: "2026-12-09".into(), at_line_start: true, line_above_has_text: false }
    }

    #[test]
    fn each_kind_puts_the_caret_inside() {
        let cases = [
            (QuickInsert::Heading1, "# ", 2),
            (QuickInsert::Heading2, "## ", 3),
            (QuickInsert::Heading3, "### ", 4),
            (QuickInsert::Heading4, "#### ", 5),
            (QuickInsert::Bullet, "- ", 2),
            (QuickInsert::Numbered, "1. ", 3),
            (QuickInsert::Todo, "- [ ] ", 6),
            (QuickInsert::Code, "```\n\n```\n", 4),
            (QuickInsert::Quote, "> ", 2),
            (QuickInsert::Divider, "---\n", 4),
            (QuickInsert::Link, "[](https://)", 1),
            (QuickInsert::Date, "2026-12-09", 10),
            (QuickInsert::Image, "![](https://)", 2),
            (QuickInsert::Bold, "****", 2),
            (QuickInsert::Italic, "**", 1),
            (QuickInsert::Strike, "~~~~", 2),
            (QuickInsert::InlineCode, "``", 1),
            (QuickInsert::CodeIn(CodeLanguage::Rust), "```rust\n\n```\n", 8),
            (QuickInsert::Alert(AlertKind::Warning), "> [!WARNING]\n> ", 15),
        ];
        for (kind, text, caret) in cases {
            assert_eq!(expand(kind, &start()), Expansion { text: text.into(), caret }, "{kind:?}");
        }
    }

    #[test]
    fn the_mermaid_starter_is_a_fenced_flowchart_with_the_caret_in_the_first_label() {
        let diagram = expand(QuickInsert::Mermaid, &start());
        assert!(diagram.text.starts_with("```mermaid\nflowchart TD\n    A[Start] --> B{Decision}\n"));
        assert!(diagram.text.ends_with("    B -->|No| D[Skip]\n```\n"));
        assert_eq!(&diagram.text[..diagram.caret], "```mermaid\nflowchart TD\n    A[Start");
        let mid = ExpansionContext { at_line_start: false, ..start() };
        assert!(expand(QuickInsert::Mermaid, &mid).text.starts_with("\n```mermaid"));
    }

    #[test]
    fn the_table_caret_is_in_the_first_body_cell() {
        let table = expand(QuickInsert::Table, &start());
        assert_eq!(table.text, "| Column | Column |\n| --- | --- |\n| | |");
        assert_eq!(&table.text[table.caret..], "| |");
        assert_eq!(&table.text[table.caret - 2..table.caret], "| ");
    }

    #[test]
    fn block_kinds_start_a_new_line_mid_line() {
        let mid = ExpansionContext { at_line_start: false, ..start() };
        assert_eq!(expand(QuickInsert::Bullet, &mid), Expansion { text: "\n- ".into(), caret: 3 });
        assert_eq!(expand(QuickInsert::Code, &mid).caret, 5);
        // Inline kinds stay on the line.
        assert_eq!(expand(QuickInsert::Link, &mid).text, "[](https://)");
        assert_eq!(expand(QuickInsert::Date, &mid).text, "2026-12-09");
        assert_eq!(expand(QuickInsert::Bold, &mid).text, "****");
        assert!(expand(QuickInsert::Alert(AlertKind::Note), &mid).text.starts_with("\n> [!NOTE]"));
    }

    #[test]
    fn a_divider_after_text_gets_a_blank_line() {
        let after_text = ExpansionContext { line_above_has_text: true, ..start() };
        assert_eq!(expand(QuickInsert::Divider, &after_text), Expansion { text: "\n---\n".into(), caret: 5 });
        let mid = ExpansionContext { at_line_start: false, ..start() };
        assert_eq!(expand(QuickInsert::Divider, &mid).text, "\n\n---\n");
    }

    #[test]
    fn the_context_is_read_from_the_text_before() {
        assert_eq!(ExpansionContext::after("", "d"), ExpansionContext { today: "d".into(), ..start() });
        assert!(ExpansionContext::after("a\n", "d").line_above_has_text);
        assert!(ExpansionContext::after("a\n  ", "d").at_line_start);
        assert!(!ExpansionContext::after("a\n\n", "d").line_above_has_text);
        assert!(!ExpansionContext::after("one line", "d").at_line_start);
        assert!(!ExpansionContext::after("one line", "d").line_above_has_text);
        assert!(ExpansionContext::after("x\ny z ", "d").line_above_has_text);
    }
}
