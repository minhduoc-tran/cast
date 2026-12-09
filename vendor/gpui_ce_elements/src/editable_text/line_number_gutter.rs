// Modified for cast: new file. Opt-in line-number gutter painted in the left padding of the element.
//
// Numbers are logical lines: a visual row gets a number only when it starts a line of the text, so a
// wrapped line is numbered once, next to its first row. Rows have a uniform height, so the position
// is `row * line_height` below the document origin, and the numbers scroll with the text.

use crate::editable_text::EditableTextState;
use gpui::{
    App, Bounds, Hsla, Pixels, Point, ShapedLine, SharedString, TextAlign, TextRun, Window, point,
};
use std::ops::Range;

/// Gutter settings set with `EditableTextElement::line_numbers`.
#[derive(Clone, Copy)]
pub(super) struct LineNumbers {
    pub color: Hsla,
    pub current_color: Hsla,
    /// Width of the gutter; numbers end at `element left + width`.
    pub width: Pixels,
}

/// One number ready to paint.
pub(super) struct GutterLabel {
    pub origin: Point<Pixels>,
    pub line: ShapedLine,
}

/// `(row, line number)` for every visual row that starts a logical line. `rows` are the byte ranges
/// of the visual rows in order. Empty text still has line 1 on row 0.
pub(super) fn logical_row_numbers(text: &str, rows: impl IntoIterator<Item = Range<usize>>) -> Vec<(usize, usize)> {
    let bytes = text.as_bytes();
    let mut out = Vec::new();
    let mut number = 0;
    let mut row_count = 0;
    let (mut last_start, mut last_end) = (0, 0);
    for (row, range) in rows.into_iter().enumerate() {
        row_count = row + 1;
        (last_start, last_end) = (range.start, range.end);
        if range.start == 0 || bytes.get(range.start - 1) == Some(&b'\n') {
            number += 1;
            out.push((row, number));
        }
    }
    if row_count == 0 {
        out.push((0, 1));
    } else if bytes.last() == Some(&b'\n') && last_end == text.len() && last_start != text.len() {
        // The shaper gave no row to the empty line after a trailing newline.
        out.push((row_count, number + 1));
    }
    out
}

/// The 1-based logical line number containing byte `offset`.
pub(super) fn line_number_at(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end].iter().filter(|&&b| b == b'\n').count() + 1
}

/// Shapes the visible numbers. `document_origin` is where row 0 of the text starts.
pub(super) fn build_gutter(
    config: LineNumbers,
    state: &EditableTextState,
    document_origin: Point<Pixels>,
    viewport: Bounds<Pixels>,
    left: Pixels,
    window: &mut Window,
) -> Vec<GutterLabel> {
    let layout = &state.layout_data;
    let (Some(document), Some(key)) = (&layout.document, &layout.layout_key) else {
        return Vec::new();
    };
    let line_height = layout.line_height;
    let empty = state.as_str().is_empty();
    let rows: Vec<Range<usize>> = if empty {
        Vec::new()
    } else {
        document.visual_lines().iter().map(|l| l.text_range.clone()).collect()
    };
    let current = line_number_at(state.as_str(), state.visible_caret().index);
    let font = key.text_style.font();
    let font_size = key.font_size;

    let mut labels = Vec::new();
    for (row, number) in logical_row_numbers(state.as_str(), rows) {
        let top = document_origin.y + line_height * row as f32;
        if top + line_height < viewport.top() || top > viewport.bottom() {
            continue;
        }
        let text = SharedString::from(number.to_string());
        let color = if number == current { config.current_color } else { config.color };
        let run = TextRun {
            len: text.len(),
            font: font.clone(),
            color,
            background_color: None,
            underline: None,
            strikethrough: None,
            letter_spacing: None,
        };
        labels.push(GutterLabel {
            origin: point(left, top),
            line: window.text_system().shape_line(text, font_size, &[run]),
        });
    }
    labels
}

/// Paints labels right-aligned in a column `width` wide.
pub(super) fn paint_gutter(
    labels: Vec<GutterLabel>,
    width: Pixels,
    line_height: Pixels,
    window: &mut Window,
    cx: &mut App,
) {
    for label in labels {
        // A paint failure only loses one label; keep going.
        let _ = label.line.paint(label.origin, line_height, TextAlign::Right, Some(width), window, cx);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Rows as a plain (non-wrapping) shaper would give them: one per `\n`-terminated line.
    fn hard_rows(text: &str) -> Vec<Range<usize>> {
        let mut rows = Vec::new();
        let mut start = 0;
        for (i, b) in text.bytes().enumerate() {
            if b == b'\n' {
                rows.push(start..i + 1);
                start = i + 1;
            }
        }
        rows.push(start..text.len());
        rows
    }

    #[test]
    fn empty_text_is_line_one() {
        assert_eq!(logical_row_numbers("", []), vec![(0, 1)]);
        assert_eq!(logical_row_numbers("", hard_rows("")), vec![(0, 1)]);
    }

    #[test]
    fn numbers_each_hard_line() {
        let text = "a\nbb\n\nccc";
        assert_eq!(logical_row_numbers(text, hard_rows(text)), vec![(0, 1), (1, 2), (2, 3), (3, 4)]);
    }

    #[test]
    fn wrapped_rows_do_not_get_numbers() {
        // "abcdef\nxy" with the first line split over two rows.
        let rows = vec![0..3, 3..7, 7..9];
        assert_eq!(logical_row_numbers("abcdef\nxy", rows), vec![(0, 1), (2, 2)]);
    }

    #[test]
    fn trailing_newline_gets_a_number_even_without_its_own_row() {
        assert_eq!(logical_row_numbers("a\n", vec![0..2]), vec![(0, 1), (1, 2)]);
        assert_eq!(logical_row_numbers("a\n", vec![0..2, 2..2]), vec![(0, 1), (1, 2)]);
    }

    #[test]
    fn multibyte_text_is_counted_by_lines() {
        let text = "Xin chào\nthế giới\n";
        assert_eq!(logical_row_numbers(text, hard_rows(text)).len(), 3);
    }

    #[test]
    fn caret_line_counts_newlines_before_offset() {
        let text = "a\nbé\nc";
        assert_eq!(line_number_at(text, 0), 1);
        assert_eq!(line_number_at(text, 2), 2);
        assert_eq!(line_number_at(text, text.len()), 3);
        assert_eq!(line_number_at(text, 999), 3);
    }
}
