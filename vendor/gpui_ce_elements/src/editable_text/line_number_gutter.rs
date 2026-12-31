// Modified for cast: new file. Opt-in panels behind the text's code blocks (`TextPanel`), with their line
// numbers painted in the left padding of the element. Text outside a panel has no numbers.
//
// Numbers are logical lines: a visual row gets a number only when it starts a line of the text, so a
// wrapped line is numbered once, next to its first row. Rows have a uniform height, so the position
// is `row * line_height` below the document origin, and the numbers scroll with the text.

use crate::editable_text::{EditableTextState, TextPanel};
use gpui::{
    App, Bounds, Hsla, PaintQuad, Pixels, Point, ShapedLine, SharedString, TextAlign, TextRun, Window, point, px,
};
use std::ops::Range;

/// Panel settings set with `EditableTextElement::text_panels`.
#[derive(Clone, Copy)]
pub(super) struct PanelStyle {
    pub background: Hsla,
    pub number_color: Hsla,
    pub current_number_color: Hsla,
    /// Between the element's left and right edges and the panel.
    pub inset: Pixels,
    /// Width of the number column; numbers end at `element left + width`.
    pub number_width: Pixels,
}

/// One number ready to paint.
pub(super) struct GutterLabel {
    pub origin: Point<Pixels>,
    pub line: ShapedLine,
}

/// The 1-based logical line number containing byte `offset`.
pub(super) fn line_number_at(text: &str, offset: usize) -> usize {
    let end = offset.min(text.len());
    text.as_bytes()[..end].iter().filter(|&&b| b == b'\n').count() + 1
}

/// The visual rows `panel` covers: those that start in it (the text's last row is empty after a newline).
fn panel_rows(panel: &TextPanel, rows: &[Range<usize>]) -> Range<usize> {
    let first = rows.partition_point(|row| row.start < panel.range.start);
    let end = rows.partition_point(|row| row.start <= panel.range.end);
    first..end.max(first)
}

/// The panels in view and their numbers. `document_origin` is where row 0 of the text starts.
pub(super) fn build_panels(
    style: PanelStyle,
    panels: &[TextPanel],
    state: &EditableTextState,
    document_origin: Point<Pixels>,
    viewport: Bounds<Pixels>,
    bounds: Bounds<Pixels>,
    window: &mut Window,
) -> (Vec<PaintQuad>, Vec<GutterLabel>) {
    let layout = &state.layout_data;
    let (Some(document), Some(key)) = (&layout.document, &layout.layout_key) else {
        return Default::default();
    };
    if panels.is_empty() {
        return Default::default();
    }
    let line_height = layout.line_height;
    let text = state.as_str();
    let mut rows: Vec<Range<usize>> = document.visual_lines().iter().map(|line| line.text_range.clone()).collect();
    if text.ends_with('\n') && rows.last().is_some_and(|row| row.start != text.len()) {
        // The shaper gave no row to the empty line after a trailing newline.
        rows.push(text.len()..text.len());
    }
    let caret = state.visible_caret().index;
    let in_view = |row: usize| {
        let top = document_origin.y + line_height * row as f32;
        top + line_height >= viewport.top() && top <= viewport.bottom()
    };

    let (mut quads, mut labels) = (Vec::new(), Vec::new());
    for panel in panels {
        let covered = panel_rows(panel, &rows);
        let top = document_origin.y + line_height * covered.start as f32;
        let bottom = document_origin.y + line_height * covered.end as f32;
        if covered.is_empty() || bottom < viewport.top() || top > viewport.bottom() {
            continue;
        }
        let corners = (point(bounds.left() + style.inset, top), point(bounds.right() - style.inset, bottom));
        quads.push(
            PaintQuad::new(Bounds::from_corners(corners.0, corners.1)).background(style.background).corner_radii(px(8.)),
        );
        let caret_in = panel.numbered.contains(&caret) || caret == panel.numbered.end && caret == text.len();
        let caret_line = caret_in.then(|| line_number_at(&text[panel.numbered.start..], caret - panel.numbered.start));
        let mut number = 0;
        for row in covered {
            let start = rows[row].start;
            let is_line = start == 0 || text.as_bytes().get(start - 1) == Some(&b'\n');
            let at_open_end = start == panel.numbered.end && start == text.len();
            if !is_line || !(panel.numbered.contains(&start) || at_open_end) {
                continue;
            }
            number += 1;
            if !in_view(row) {
                continue;
            }
            let label = SharedString::from((panel.first_number + number - 1).to_string());
            let run = TextRun {
                len: label.len(),
                font: key.text_style.font(),
                color: if caret_line == Some(number) { style.current_number_color } else { style.number_color },
                background_color: None,
                underline: None,
                strikethrough: None,
                letter_spacing: None,
            };
            labels.push(GutterLabel {
                origin: point(bounds.left(), document_origin.y + line_height * row as f32),
                line: window.text_system().shape_line(label, key.font_size * 0.8, &[run]),
            });
        }
    }
    (quads, labels)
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

    #[test]
    fn a_panel_covers_the_rows_that_start_in_it() {
        // "a\n```\nlong code\n```\nb", the code wrapped over two rows.
        let rows = [0..2, 2..6, 6..11, 11..16, 16..20, 20..21];
        let panel = |range| TextPanel { range, numbered: 6..16, first_number: 1 };
        assert_eq!(panel_rows(&panel(2..19), &rows), 1..5);
        assert_eq!(panel_rows(&panel(20..21), &rows), 5..6);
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
