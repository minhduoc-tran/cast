//! The block model a note body parses into. The UI only maps these to
//! elements; it never looks at Markdown syntax itself.

/// How a table column is aligned.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Align {
    None,
    Left,
    Center,
    Right,
}

/// Which inline styles apply to a run of text.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SpanStyle {
    pub bold: bool,
    pub italic: bool,
    pub strike: bool,
    pub code: bool,
    /// The span is the alt text of an image, with its source in `link`.
    pub image: bool,
}

/// A run of text with one style and maybe a link. A soft line break is a
/// space in the text, a hard one is `\n`. An image is a link with its alt text.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct InlineSpan {
    pub text: String,
    pub style: SpanStyle,
    pub link: Option<String>,
}

/// The `[ ]` / `[x]` of a task item: `offset` is its byte position in the body.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TaskMarker {
    pub checked: bool,
    pub offset: usize,
}

/// One list item: its task marker if it has one, and its content.
#[derive(Debug, Clone, PartialEq)]
pub struct ListItem {
    pub task: Option<TaskMarker>,
    pub blocks: Vec<Block>,
}

/// The kind of a GitHub-style alert (a quote opening with `[!NOTE]` and the like), in GitHub's order.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AlertKind {
    Note,
    Tip,
    Important,
    Warning,
    Caution,
}

impl AlertKind {
    pub const ALL: [AlertKind; 5] = [Self::Note, Self::Tip, Self::Important, Self::Warning, Self::Caution];

    /// The word between `[!` and `]` on the alert's first line.
    pub fn marker(self) -> &'static str {
        match self {
            Self::Note => "NOTE",
            Self::Tip => "TIP",
            Self::Important => "IMPORTANT",
            Self::Warning => "WARNING",
            Self::Caution => "CAUTION",
        }
    }
}

/// A block of a note.
#[derive(Debug, Clone, PartialEq)]
pub enum Block {
    Heading { level: u8, spans: Vec<InlineSpan> },
    Paragraph(Vec<InlineSpan>),
    /// `ordered` holds the start number of a numbered list.
    List { ordered: Option<u64>, items: Vec<ListItem> },
    /// `lang` is the first word after the opening fence.
    /// `info`: the text after the opening fence (language, file name…), when there is any.
    CodeBlock { info: Option<String>, text: String },
    Quote(Vec<Block>),
    /// A quote that opens with `[!NOTE]`, `[!TIP]`...: its body, without that line.
    Alert { kind: AlertKind, blocks: Vec<Block> },
    Table { aligns: Vec<Align>, header: Vec<Vec<InlineSpan>>, rows: Vec<Vec<Vec<InlineSpan>>> },
    Rule,
}

impl Block {
    /// The diagram source when this is a fenced ```` ```mermaid ```` code block
    /// (the info string's first word, case-insensitive), else `None`.
    pub fn mermaid_source(&self) -> Option<&str> {
        match self {
            Block::CodeBlock { info: Some(info), text }
                if info.split_whitespace().next().is_some_and(|lang| lang.eq_ignore_ascii_case("mermaid")) =>
            {
                Some(text)
            }
            _ => None,
        }
    }
}
