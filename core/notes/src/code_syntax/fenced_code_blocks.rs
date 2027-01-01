//! Finding a note's fenced code blocks line by line, for what the caret is in: a block's code (to
//! complete words there), or an opening fence being typed (to pick its language).

use std::ops::Range;

use super::{CodeFramework, DiagramStarter, CodeLanguage, code_block_info};
use crate::list_continuation::list_marker;
use crate::quick_insert::Token;

/// The longest language name typed after a fence that still opens the language menu.
const MAX_FENCE_QUERY: usize = 20;

/// A ```` ``` ```` or `~~~` fence line, as read by [`fence_line`].
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct Fence {
    /// Bytes of indent and `>` quote markers before the fence.
    pub prefix_len: usize,
    /// `` ` `` or `~`.
    pub marker: u8,
    /// How many markers.
    pub count: usize,
    /// The info string after the fence, trimmed.
    pub info: String,
}

/// The fence `line` holds, if it is one: before the markers only spaces, tabs, `>`s and a list marker
/// (`- ```js` opens a block in a list item).
pub(crate) fn fence_line(line: &str) -> Option<Fence> {
    let bytes = line.as_bytes();
    let mut prefix_len = bytes.iter().take_while(|byte| matches!(byte, b' ' | b'\t' | b'>')).count();
    if let Some(marker) = list_marker(&line[prefix_len..]) {
        prefix_len += marker + 1;
        prefix_len += bytes[prefix_len..].iter().take_while(|byte| **byte == b' ').count();
    }
    let marker = *bytes.get(prefix_len).filter(|byte| matches!(byte, b'`' | b'~'))?;
    let count = bytes[prefix_len..].iter().take_while(|byte| **byte == marker).count();
    let info = line[prefix_len + count..].trim();
    // A backtick fence's info has no backtick (else it is inline code: ```a```).
    (count >= 3 && !(marker == b'`' && info.contains('`')))
        .then(|| Fence { prefix_len, marker, count, info: info.to_owned() })
}

/// A fenced code block of a note.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct FencedBlock {
    pub language: Option<CodeLanguage>,
    pub framework: Option<CodeFramework>,
    /// Where the opening fence's line starts.
    pub start: usize,
    /// `line=N` on the fence: the number of the first line of code.
    pub first_line: usize,
    /// From the start of the line after the opening fence to the start of the closing fence's line
    /// (or the text's end when it is not closed).
    pub body: Range<usize>,
    pub closed: bool,
}

impl FencedBlock {
    fn new(opening: &Fence, start: usize, body: Range<usize>, closed: bool) -> Self {
        let (language, framework) = block_info(&opening.info);
        let first_line = code_block_info(&opening.info).start_line.unwrap_or(1);
        Self { language, framework, start, first_line, body, closed }
    }

    /// Whether byte `at` sits in the block's code (not on a fence line).
    pub(crate) fn holds(&self, at: usize) -> bool {
        self.body.start <= at && (at < self.body.end || (!self.closed && at == self.body.end))
    }
}

/// The fenced code blocks of `text`, in order.
pub(crate) fn fenced_blocks(text: &str) -> Vec<FencedBlock> {
    let mut blocks = Vec::new();
    let mut open: Option<(Fence, usize, usize)> = None;
    let mut start = 0;
    for line in text.split_inclusive('\n') {
        let next = start + line.len();
        if let Some(fence) = fence_line(line.trim_end_matches(['\n', '\r'])) {
            match &open {
                None => open = Some((fence, start, next)),
                Some((opening, opened_at, body_start))
                    if fence.marker == opening.marker && fence.count >= opening.count && fence.info.is_empty() =>
                {
                    blocks.push(FencedBlock::new(opening, *opened_at, *body_start..start, true));
                    open = None;
                }
                Some(_) => {}
            }
        }
        start = next;
    }
    if let Some((opening, opened_at, body_start)) = open {
        blocks.push(FencedBlock::new(&opening, opened_at, body_start.min(text.len())..text.len(), false));
    }
    blocks
}

fn block_info(info: &str) -> (Option<CodeLanguage>, Option<CodeFramework>) {
    (CodeLanguage::from_info(info), CodeFramework::from_info(info))
}

/// The block whose code holds byte `at`.
pub(crate) fn block_at(text: &str, at: usize) -> Option<FencedBlock> {
    fenced_blocks(text).into_iter().find(|block| block.holds(at))
}

/// The opening fence the caret ends, a language being picked: ```` ``` ```` or `~~~` (after indent or
/// `>`s) then maybe the start of a language name, nothing after the caret on the line, and not inside
/// a block already (there it would close it). The token runs from the fence; its query is the name.
pub fn find_fence_token(text: &str, caret: usize) -> Option<Token> {
    if !text.is_char_boundary(caret) {
        return None;
    }
    let line_start = text[..caret].rfind('\n').map_or(0, |newline| newline + 1);
    let line_end = text[caret..].find('\n').map_or(text.len(), |newline| caret + newline);
    if !text[caret..line_end].trim().is_empty() {
        return None;
    }
    let fence = fence_line(&text[line_start..caret])?;
    let name = fence.info.bytes().all(|byte| byte.is_ascii_alphanumeric() || b"+#-.".contains(&byte));
    let typed_to_caret = text[..caret].ends_with(&fence.info) && !text[..caret].ends_with(char::is_whitespace);
    if !name || !typed_to_caret || fence.info.len() > MAX_FENCE_QUERY {
        return None;
    }
    if fenced_blocks(&text[..line_start]).last().is_some_and(|block| !block.closed) {
        return None;
    }
    Some(Token { range: line_start + fence.prefix_len..caret, query: fence.info })
}

/// A row of the menu a typed fence opens.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum FenceChoice {
    /// A block with no language.
    Plain,
    Language(CodeLanguage),
    Framework(CodeFramework),
    /// A Mermaid block with a diagram to go on from.
    Diagram(DiagramStarter),
}

/// The choices for a fence with `query` typed after it: plain text first when nothing is typed yet
/// (Enter then just opens a block), then languages and frameworks; frameworks first when the query
/// names one exactly and no language.
pub fn fence_choices(query: &str) -> Vec<FenceChoice> {
    let languages = CodeLanguage::matching(query).into_iter().map(FenceChoice::Language);
    let frameworks = CodeFramework::matching(query).into_iter().map(FenceChoice::Framework);
    let diagrams = DiagramStarter::matching(query).into_iter().map(FenceChoice::Diagram);
    let lower = query.to_ascii_lowercase();
    let exact_framework = CodeFramework::ALL.iter().any(|framework| framework.aliases().contains(&lower.as_str()));
    let exact_language = CodeLanguage::ALL.iter().any(|language| language.aliases().contains(&lower.as_str()));
    let plain = query.is_empty().then_some(FenceChoice::Plain);
    if exact_framework && !exact_language {
        plain.into_iter().chain(frameworks).chain(languages).chain(diagrams).collect()
    } else {
        plain.into_iter().chain(languages).chain(frameworks).chain(diagrams).collect()
    }
}

/// What choosing `choice` for fence token `token` writes: the fence and the info string, then a line
/// for the code and a closing fence, unless a fence further down already closes it. The byte range to
/// replace, the text, and the caret's offset in the new text.
pub fn fence_insertion(text: &str, token: &Token, choice: FenceChoice) -> (Range<usize>, String, usize) {
    let line_start = text[..token.range.start].rfind('\n').map_or(0, |newline| newline + 1);
    // The next lines keep the quote markers and indent; a list marker becomes spaces.
    let prefix: String = text[line_start..token.range.start]
        .chars()
        .map(|c| if matches!(c, '>' | ' ' | '\t') { c } else { ' ' })
        .collect();
    let fence_len = text[token.range.clone()].bytes().take_while(|byte| matches!(byte, b'`' | b'~')).count();
    let fence = &text[token.range.start..token.range.start + fence_len];
    // A name the user wrote in full stays as written (```typescript is not cut to ```ts).
    let typed = token.query.to_ascii_lowercase();
    let tag = match choice {
        FenceChoice::Language(language) if language.aliases().contains(&typed.as_str()) => token.query.clone(),
        FenceChoice::Language(language) => language.tag().to_owned(),
        FenceChoice::Framework(framework) => framework.info(),
        FenceChoice::Diagram(_) => "mermaid".to_owned(),
        FenceChoice::Plain => String::new(),
    };
    let rest = text[token.range.end..].split_once('\n').map_or("", |(_, rest)| rest);
    // A fence below is left unpaired: it closes this one (the block's language is being changed).
    let closed = fenced_blocks(rest).last().is_some_and(|below| !below.closed);
    let opening = format!("{fence}{tag}\n{prefix}");
    let caret = token.range.start + opening.len();
    if let FenceChoice::Diagram(starter) = choice
        && !closed
    {
        let body = starter.lines().join(&format!("\n{prefix}"));
        let caret = caret + body.len();
        return (token.range.clone(), format!("{opening}{body}\n{prefix}{fence}"), caret);
    }
    let text = if closed { opening } else { format!("{opening}\n{prefix}{fence}") };
    (token.range.clone(), text, caret)
}

#[cfg(test)]
#[path = "fenced_code_blocks_tests.rs"]
mod tests;
