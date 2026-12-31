//! A note's Markdown as runs of one style each, for the editor: overlapping spans are merged (the
//! later colour wins, bold and the like add up), so Swift only compares and applies runs.

use std::ops::Range;

use cast_notes::{CodeTokenKind, MarkdownSpanKind, code_panels, highlight_spans, mono_ranges};

use crate::offsets::Offsets;

/// The low byte of a style: which colour (0 is the text's own; see `TextStyle` in the Swift app).
const COLOR: u16 = 0xff;
const ACCENT: u16 = 1;
const STRONG: u16 = 3;
const MUTED: u16 = 4;
const CODE_TEXT: u16 = 5;
/// Markup that steps back until the caret is on its line.
const MARK: u16 = 6;
/// A task's `[ ]`, which can be clicked, and its `[x]`.
const TASK: u16 = 7;
const DONE: u16 = 8;
/// Code tokens: this plus [`token_index`].
const TOKEN: u16 = 16;

const BOLD: u16 = 1 << 8;
const ITALIC: u16 = 1 << 9;
const STRIKE: u16 = 1 << 10;
const UNDERLINE: u16 = 1 << 11;
const CODE_BACKGROUND: u16 = 1 << 12;
const MONO: u16 = 1 << 13;
/// The two top bits: a heading of level 1 to 3, set larger.
const LEVEL: u32 = 14;

/// A token kind's place in the Swift app's colour table.
pub fn token_index(kind: CodeTokenKind) -> u16 {
    use CodeTokenKind::*;
    match kind {
        Keyword => 0,
        Type => 1,
        Function => 2,
        String => 3,
        Number => 4,
        Comment => 5,
        Constant => 6,
        Property => 7,
        Tag => 8,
        Inserted => 9,
        Deleted => 10,
    }
}

/// Levels past the third are as large as the text.
fn size(level: usize) -> u16 {
    if level <= 3 { (level as u16) << LEVEL } else { 0 }
}

fn style(kind: MarkdownSpanKind) -> u16 {
    use MarkdownSpanKind::*;
    match kind {
        Heading(level) => BOLD | size(level.into()),
        TaskMarker { checked } => if checked { DONE } else { TASK },
        Strong => STRONG | BOLD,
        Emphasis => ITALIC,
        Strike => MUTED | STRIKE,
        InlineCode => ACCENT | CODE_BACKGROUND,
        HeadingMarker | Delimiter | LinkUrl | ListMarker | QuoteMarker => MARK,
        CodeFence | Rule => MUTED,
        LinkText => ACCENT | UNDERLINE,
        CodeBlock => CODE_TEXT,
        Code(token) => TOKEN + token_index(token) | if token == CodeTokenKind::Comment { ITALIC } else { 0 },
    }
}

/// `[run count, (location, length, style)…, panel count, (location, length,
/// code location, code length, first line number)…]`. Plain text has no run.
pub fn pack(text: &str) -> Vec<i32> {
    let (spans, panels) = (highlight_spans(text), code_panels(text));
    let mut styles = vec![0u16; text.len()];
    let mut paint = |range: &Range<usize>, style: u16| {
        for byte in &mut styles[range.clone()] {
            let color = if style & COLOR == 0 { *byte & COLOR } else { style & COLOR };
            *byte = (*byte | style) & !COLOR | color;
        }
    };
    for range in mono_ranges(text, &spans, &panels) {
        paint(&range, MONO);
    }
    for span in &spans {
        paint(&span.range, style(span.kind));
        if span.kind == MarkdownSpanKind::HeadingMarker {
            paint(&span.range, size(span.range.len()));
        }
    }

    let offsets = Offsets::new(text);
    let mut numbers = vec![0];
    let mut start = 0;
    for run in styles.chunk_by(|a, b| a == b) {
        let range = start..start + run.len();
        start = range.end;
        if run[0] != 0 {
            let [location, length] = offsets.span(&range);
            numbers.extend([location as i32, length as i32, i32::from(run[0])]);
        }
    }
    numbers[0] = (numbers.len() / 3) as i32;
    numbers.push(panels.len() as i32);
    for panel in panels {
        let [location, length] = offsets.span(&panel.range);
        let [code, code_length] = offsets.span(&panel.code);
        numbers.extend([location, length, code, code_length, panel.first_line].map(|number| number as i32));
    }
    numbers
}

#[cfg(test)]
mod tests {
    use super::*;

    fn runs(text: &str) -> Vec<(String, i32)> {
        let numbers = pack(text);
        let units: Vec<u16> = text.encode_utf16().collect();
        numbers[1..1 + numbers[0] as usize * 3]
            .chunks(3)
            .map(|run| (String::from_utf16_lossy(&units[run[0] as usize..(run[0] + run[1]) as usize]), run[2]))
            .collect()
    }

    #[test]
    fn overlapping_spans_become_one_style_each() {
        let bold = i32::from(STRONG | BOLD);
        assert_eq!(runs("👋 **é**"), [
            ("**".into(), i32::from(MARK | BOLD)),
            ("é".into(), bold),
            ("**".into(), i32::from(MARK | BOLD)),
        ]);
        assert_eq!(runs("plain"), []);
    }

    #[test]
    fn headings_have_a_size_to_their_ends() {
        for (text, level) in [("# a **b**", 1), ("## a **b**", 2), ("### a **b**", 3), ("#### a **b**", 0)] {
            let found = runs(text);
            assert!(found.iter().all(|(_, style)| style >> LEVEL == level), "{found:?}");
            assert_eq!(found[0].1 & 0xff, i32::from(MARK));
        }
        assert_eq!(runs("- [ ] a\n- [x] b").iter().filter(|(_, style)| [7, 8].contains(&(style & 0xff))).count(), 2);
    }

    #[test]
    fn code_blocks_are_mono_and_have_a_panel() {
        let text = "é\n```rust line=7\nfn a() {}\n```\n";
        let found = runs(text);
        assert!(found.iter().all(|(_, style)| style & i32::from(MONO) != 0), "{found:?}");
        assert!(found.iter().any(|(text, style)| text == "fn" && style & 0xff == i32::from(TOKEN)));
        let numbers = pack(text);
        let panels = &numbers[1 + numbers[0] as usize * 3..];
        assert_eq!((panels[0], panels[1], panels[3], panels[5]), (1, 2, 17, 7), "{panels:?}");
    }
}
