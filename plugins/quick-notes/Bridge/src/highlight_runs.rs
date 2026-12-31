//! A note's Markdown as runs of one style each, for the editor: overlapping spans are merged (the
//! later colour wins, bold and the like add up), so Swift only compares and applies runs.

use std::ops::Range;

use cast_notes::{CodeTokenKind, MarkdownSpanKind, code_panels, highlight_spans, mono_ranges};

use crate::offsets::Offsets;

/// The low byte of a style: which colour (0 is the text's own; see `TextStyle` in the Swift app).
const COLOR: u16 = 0xff;
const ACCENT: u16 = 1;
const FAINT_ACCENT: u16 = 2;
const STRONG: u16 = 3;
const MUTED: u16 = 4;
const CODE_TEXT: u16 = 5;
/// Code tokens: this plus [`token_index`].
const TOKEN: u16 = 16;

const BOLD: u16 = 1 << 8;
const ITALIC: u16 = 1 << 9;
const STRIKE: u16 = 1 << 10;
const UNDERLINE: u16 = 1 << 11;
const CODE_BACKGROUND: u16 = 1 << 12;
const MONO: u16 = 1 << 13;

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

fn style(kind: MarkdownSpanKind) -> u16 {
    use MarkdownSpanKind::*;
    match kind {
        Heading(_) | ListMarker | TaskMarker { .. } => ACCENT | BOLD,
        HeadingMarker => FAINT_ACCENT,
        Strong => STRONG | BOLD,
        Emphasis => ITALIC,
        Strike => MUTED | STRIKE,
        InlineCode => ACCENT | CODE_BACKGROUND,
        Delimiter | LinkUrl | QuoteMarker | CodeFence | Rule => MUTED,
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
            ("**".into(), i32::from(MUTED | BOLD)),
            ("é".into(), bold),
            ("**".into(), i32::from(MUTED | BOLD)),
        ]);
        assert_eq!(runs("plain"), []);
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
