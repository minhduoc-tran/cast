//! The Mermaid diagrams a ```` ```mermaid ```` fence can start with: each a small one that already draws.

use std::ops::Range;

use super::fenced_code_blocks::{block_at, fence_line};
use crate::quick_insert::Token;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DiagramStarter {
    Flowchart,
    Sequence,
    Class,
    State,
    EntityRelationship,
    Pie,
    Gantt,
    Mindmap,
}

impl DiagramStarter {
    pub const ALL: [Self; 8] = [
        Self::Flowchart,
        Self::Sequence,
        Self::Class,
        Self::State,
        Self::EntityRelationship,
        Self::Pie,
        Self::Gantt,
        Self::Mindmap,
    ];

    /// The word the diagram starts with.
    pub fn keyword(self) -> &'static str {
        match self {
            Self::Flowchart => "flowchart",
            Self::Sequence => "sequenceDiagram",
            Self::Class => "classDiagram",
            Self::State => "stateDiagram-v2",
            Self::EntityRelationship => "erDiagram",
            Self::Pie => "pie",
            Self::Gantt => "gantt",
            Self::Mindmap => "mindmap",
        }
    }

    pub fn lines(self) -> &'static [&'static str] {
        match self {
            Self::Flowchart => &["flowchart TD", "    A[Start] --> B{Decision}", "    B -->|Yes| C[Do it]", "    B -->|No| D[Skip]"],
            Self::Sequence => &["sequenceDiagram", "    Alice->>Bob: Hello", "    Bob-->>Alice: Hi"],
            Self::Class => &["classDiagram", "    Animal <|-- Dog", "    Animal : +String name", "    Dog : +bark()"],
            Self::State => &["stateDiagram-v2", "    [*] --> Idle", "    Idle --> Running", "    Running --> [*]"],
            Self::EntityRelationship => &["erDiagram", "    CUSTOMER ||--o{ ORDER : places", "    ORDER ||--|{ ITEM : contains"],
            Self::Pie => &["pie title Share", "    \"One\" : 60", "    \"Two\" : 40"],
            Self::Gantt => &[
                "gantt",
                "    title Plan",
                "    dateFormat YYYY-MM-DD",
                "    section Work",
                "    Design :a1, 2027-01-04, 5d",
                "    Build :after a1, 7d",
            ],
            Self::Mindmap => &["mindmap", "  root((Idea))", "    One", "    Two"],
        }
    }

    /// Those `query` is the start of: of `mermaid` all, else of their own keyword.
    pub fn matching(query: &str) -> Vec<Self> {
        let query = query.to_ascii_lowercase();
        let all = "mermaid".starts_with(&query) || "diagram".starts_with(&query);
        Self::ALL.into_iter().filter(|one| all || one.keyword().to_ascii_lowercase().starts_with(&query)).collect()
    }
}

/// The first word of a ```` ```mermaid ```` block that has nothing else in it yet.
pub fn find_diagram_token(text: &str, caret: usize) -> Option<Token> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    // On the line after the fence, not at the fence's own end.
    let block = block_at(text, caret).filter(|block| text[..block.body.start].ends_with('\n'))?;
    let fence = fence_line(text[block.start..block.body.start].trim_end())?;
    if !fence.info.split_whitespace().next()?.eq_ignore_ascii_case("mermaid") {
        return None;
    }
    let before = &text[block.body.start..caret];
    let query = before.trim_start_matches([' ', '\t', '>']);
    // Not closed, the block runs to the note's end: only its first line is looked at.
    let after = &text[caret..block.body.end];
    let after = if block.closed { after } else { after.split('\n').next().unwrap_or_default() };
    let is_word = query.bytes().all(|byte| byte.is_ascii_alphanumeric() || byte == b'-');
    let is_alone = after.chars().all(|c| c.is_whitespace() || c == '>');
    // All of it typed: Enter goes on to the next line.
    let is_done = DiagramStarter::ALL.iter().any(|one| one.keyword() == query);
    (is_word && is_alone && !is_done).then(|| Token { range: caret - query.len()..caret, query: query.to_owned() })
}

/// What choosing `starter` for a token of [`find_diagram_token`] writes, and the caret's place in the
/// new text: at its end.
pub fn diagram_insertion(text: &str, token: &Token, starter: DiagramStarter) -> (Range<usize>, String, usize) {
    let line = text[..token.range.start].rfind('\n').map_or(0, |newline| newline + 1);
    let prefix = &text[line..token.range.start];
    let mut written = starter.lines().join(&format!("\n{prefix}"));
    let caret = token.range.start + written.len();
    if let Some(block) = block_at(text, token.range.start).filter(|block| !block.closed) {
        let fence = fence_line(text[block.start..block.body.start].trim_end());
        let (marker, count) = fence.map_or(('`', 3), |fence| (char::from(fence.marker), fence.count));
        written.push_str(&format!("\n{prefix}{}", String::from(marker).repeat(count)));
    }
    (token.range.clone(), written, caret)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn they_are_found_by_mermaid_and_by_their_own_words() {
        assert_eq!(DiagramStarter::matching("merm").len(), 8);
        assert_eq!(DiagramStarter::matching("seq"), [DiagramStarter::Sequence]);
        assert!(DiagramStarter::matching("rust").is_empty());
    }

    #[test]
    fn an_empty_mermaid_block_asks_what_to_draw() {
        let find = |marked: &str| {
            let caret = marked.find('|').unwrap();
            find_diagram_token(&marked.replacen('|', "", 1), caret).map(|token| token.query)
        };
        assert_eq!(find("```mermaid\n|\n```").unwrap(), "");
        assert_eq!(find("```mermaid\nseq|\n```").unwrap(), "seq");
        assert_eq!(find("```mermaid\npi|\nchữ bên dưới").unwrap(), "pi");
        assert_eq!(find("```mermaid\npie|\n```"), None);
        assert_eq!(find("```mermaid\nx|\nA --> B\n```"), None);
        assert_eq!(find("```rust\nse|\n```"), None);
    }

    #[test]
    fn a_starter_keeps_the_quote_and_closes_an_open_block() {
        let text = "> ```mermaid\n> pi\n> ```";
        let token = find_diagram_token(text, 17).unwrap();
        let (range, written, _) = diagram_insertion(text, &token, DiagramStarter::Pie);
        assert_eq!((range, written.as_str()), (15..17, "pie title Share\n>     \"One\" : 60\n>     \"Two\" : 40"));
        let token = find_diagram_token("```mermaid\n", 11).unwrap();
        assert!(diagram_insertion("```mermaid\n", &token, DiagramStarter::Pie).1.ends_with("40\n```"));
    }
}
