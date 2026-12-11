//! A fenced code block in the preview: a header naming the file the code comes from and its language (and
//! framework), then its lines, numbered from the block's first line (```` ```php start=12 ````), coloured for the
//! language. Each line is a selectable text of its own, so a selection across them copies as lines.

use std::ops::Range;

use cast_notes::{CodeBlockInfo, code_block_info};
use gpui::{AnyElement, FontWeight, HighlightStyle, IntoElement, ParentElement, Styled, div, prelude::*, px, rgb_to_hsla, svg};

use super::PreviewCx;
use crate::notes_window::code_syntax_colors::code_highlights;
use crate::notes_window::markdown_editor_style::EDITOR_MONO_FONT;
use crate::notes_window::notes_icons::FILE;

/// A code line's height, relative to the code's text size.
const LINE_HEIGHT: f32 = 1.55;
/// A digit's width in the monospace font, relative to its size.
const DIGIT_WIDTH: f32 = 0.62;

/// `text` on a tinted panel, with a header when `info` names a language or a file.
pub(super) fn code_block(info: Option<&str>, text: &str, cx: &PreviewCx) -> AnyElement {
    let theme = &cx.theme;
    let read = info.map(code_block_info).unwrap_or_default();
    let text = text.trim_end_matches('\n');
    let highlights = code_highlights(info, text, theme.is_dark);
    let mut bg = rgb_to_hsla(theme.badge_bg);
    bg.alpha = bg.alpha.max(0.6);
    let size = theme.text_small();
    let line_height = size * LINE_HEIGHT;

    let lines = line_ranges(text);
    let first = read.start_line.unwrap_or(1);
    // A one-line snippet reads better bare, unless its number was asked for.
    let numbered = lines.len() > 1 || read.start_line.is_some();
    let digits = (first + lines.len().saturating_sub(1)).to_string().len();
    let gutter = px(f32::from(size) * DIGIT_WIDTH * digits as f32);
    let rows = lines.iter().zip(split_highlights(&highlights, &lines)).enumerate().map(|(index, (range, own))| {
        let code = cx.selectable_text(text[range.clone()].to_string(), own, IntoElement::into_any_element);
        div()
            .flex()
            .min_h(line_height)
            .when(numbered, |row| {
                let number = (first + index).to_string();
                row.child(div().flex_none().w(gutter).mr(px(14.)).text_right().text_color(theme.text_muted).child(number))
            })
            .child(div().flex_1().min_w_0().child(code))
    });

    div()
        .w_full()
        .flex()
        .flex_col()
        .rounded(px(6.))
        .overflow_hidden()
        .bg(bg)
        .children(header(&read, cx))
        .child(
            div()
                .p(px(10.))
                .font_family(EDITOR_MONO_FONT)
                .text_size(size)
                .line_height(line_height)
                .children(rows),
        )
        .into_any_element()
}

/// The file on the left, the language on the right; `None` when the info names neither.
fn header(read: &CodeBlockInfo, cx: &PreviewCx) -> Option<AnyElement> {
    let theme = &cx.theme;
    let language = match (read.framework, read.language) {
        (Some(framework), Some(language)) => Some(format!("{} · {}", framework.label(), language.label())),
        (Some(framework), None) => Some(framework.label().to_owned()),
        (None, Some(language)) => Some(language.label().to_owned()),
        (None, None) => read.unknown_language.clone(),
    };
    if language.is_none() && read.title.is_none() {
        return None;
    }
    let file = read.title.clone().map(|file| {
        div()
            .flex_1()
            .min_w_0()
            .flex()
            .items_center()
            .gap(px(6.))
            .text_color(theme.text_primary)
            .child(svg().data(FILE).flex_none().size(px(12.)).text_color(theme.text_muted))
            .child(div().min_w_0().truncate().font_family(EDITOR_MONO_FONT).child(file))
    });
    let language = language.map(|language| div().flex_none().font_weight(FontWeight::MEDIUM).child(language));
    Some(
        div()
            .flex()
            .items_center()
            .justify_between()
            .gap(px(12.))
            .px(px(10.))
            .py(px(5.))
            // A shade darker than the code under it.
            .bg(gpui::hsla(0., 0., 0., if theme.is_dark { 0.18 } else { 0.04 }))
            .border_b_1()
            .border_color(rgb_to_hsla(theme.panel_border))
            .text_size(theme.text_tiny())
            .text_color(theme.text_muted)
            .children(file)
            .when(read.title.is_none(), |header| header.child(div().flex_1()))
            .children(language)
            .into_any_element(),
    )
}

/// Each line's byte range in `text`, without its line break.
fn line_ranges(text: &str) -> Vec<Range<usize>> {
    let mut ranges = Vec::new();
    let mut start = 0;
    for (at, _) in text.match_indices('\n') {
        ranges.push(start..at);
        start = at + 1;
    }
    ranges.push(start..text.len());
    ranges
}

/// `highlights` (sorted, over the whole text) cut to each of `lines`, as offsets within the line.
fn split_highlights(
    highlights: &[(Range<usize>, HighlightStyle)],
    lines: &[Range<usize>],
) -> Vec<Vec<(Range<usize>, HighlightStyle)>> {
    let mut next = 0;
    lines
        .iter()
        .map(|line| {
            // Highlights that ended before this line are done with; one may run on (a block comment).
            while highlights.get(next).is_some_and(|(range, _)| range.end <= line.start) {
                next += 1;
            }
            highlights[next..]
                .iter()
                .take_while(|(range, _)| range.start < line.end.max(line.start + 1))
                .filter_map(|(range, style)| {
                    let (start, end) = (range.start.max(line.start), range.end.min(line.end));
                    (start < end).then(|| (start - line.start..end - line.start, *style))
                })
                .collect()
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lines_split_without_their_breaks() {
        assert_eq!(line_ranges("a\n\nbc"), vec![0..1, 2..2, 3..5]);
        assert_eq!(line_ranges(""), vec![0..0]);
    }

    #[test]
    fn highlights_are_cut_per_line() {
        let style = HighlightStyle::default();
        // "ab\ncd": one highlight over "b\nc" (a comment running on), one over "d".
        let highlights = vec![(1..4, style), (4..5, style)];
        let lines = line_ranges("ab\ncd");
        let split = split_highlights(&highlights, &lines);
        let ranges: Vec<Vec<Range<usize>>> =
            split.iter().map(|line| line.iter().map(|(range, _)| range.clone()).collect()).collect();
        assert_eq!(ranges, vec![vec![1..2], vec![0..1, 1..2]]);
    }
}
