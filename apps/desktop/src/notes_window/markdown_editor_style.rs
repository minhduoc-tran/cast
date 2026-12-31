//! How the note editor colours its Markdown source: each kind of span from
//! `cast_notes::highlight_spans` becomes a text style that fits the theme.

use std::rc::Rc;

use cast_notes::{MarkdownSpanKind, code_panels, highlight_spans, mono_ranges};
use gpui::{FontStyle, FontWeight, HighlightStyle, Hsla, Rgba, StrikethroughStyle, UnderlineStyle, px, rgb_to_hsla};
use gpui_ce_elements::editable_text::{Highlighter, Highlights, TextPanel};

use super::code_syntax_colors::code_token_style;
use super::note_find_matches::find_matches;
use super::notes_window_chrome::nav_color;
use crate::launcher_theme::LauncherTheme;

/// The face of code, in the note's text and in the preview.
pub(super) const EDITOR_MONO_FONT: &str = "Menlo";

/// The theme colours the styles are made of.
#[derive(Clone, Copy)]
struct Palette {
    accent: Hsla,
    muted: Hsla,
    code_bg: Hsla,
    code_text: Hsla,
    /// Bold text, red as in Inkdrop (the preview uses the same).
    strong: Hsla,
    is_dark: bool,
}

impl Palette {
    fn of(theme: &LauncherTheme) -> Self {
        // The grey of the code blocks, a little stronger for so small a patch.
        let mut code_bg = rgb_to_hsla(nav_color(theme));
        code_bg.alpha *= 1.75;
        Self {
            accent: rgb_to_hsla(theme.accent),
            strong: rgb_to_hsla(theme.danger),
            muted: rgb_to_hsla(theme.text_muted),
            code_bg,
            code_text: with_alpha(theme.text_primary, 0.85),
            is_dark: theme.is_dark,
        }
    }
}

fn with_alpha(color: Rgba, alpha: f32) -> Hsla {
    with_alpha_hsla(rgb_to_hsla(color), alpha)
}

fn with_alpha_hsla(mut color: Hsla, alpha: f32) -> Hsla {
    color.alpha *= alpha;
    color
}

fn colored(color: Hsla) -> HighlightStyle {
    HighlightStyle { color: Some(color), ..HighlightStyle::default() }
}

fn bold(color: Hsla) -> HighlightStyle {
    HighlightStyle { font_weight: Some(FontWeight::BOLD), ..colored(color) }
}

/// The look of one kind of span (never a size, so every run keeps the same advance).
fn style_of(kind: MarkdownSpanKind, palette: Palette) -> HighlightStyle {
    let Palette { accent, muted, code_bg, code_text, strong, is_dark } = palette;
    match kind {
        MarkdownSpanKind::Heading(_) => bold(accent),
        MarkdownSpanKind::HeadingMarker => colored(with_alpha_hsla(accent, 0.6)),
        MarkdownSpanKind::Strong => bold(strong),
        MarkdownSpanKind::Emphasis => {
            HighlightStyle { font_style: Some(FontStyle::Italic), ..HighlightStyle::default() }
        }
        MarkdownSpanKind::Strike => HighlightStyle {
            strikethrough: Some(StrikethroughStyle { thickness: px(1.), color: Some(muted) }),
            ..colored(muted)
        },
        MarkdownSpanKind::InlineCode => HighlightStyle { background_color: Some(code_bg), ..colored(accent) },
        MarkdownSpanKind::Delimiter
        | MarkdownSpanKind::LinkUrl
        | MarkdownSpanKind::QuoteMarker
        | MarkdownSpanKind::CodeFence
        | MarkdownSpanKind::Rule => colored(muted),
        MarkdownSpanKind::LinkText => HighlightStyle {
            underline: Some(UnderlineStyle { thickness: px(1.), color: Some(accent), wavy: false }),
            ..colored(accent)
        },
        MarkdownSpanKind::ListMarker | MarkdownSpanKind::TaskMarker { .. } => bold(accent),
        MarkdownSpanKind::CodeBlock => colored(code_text),
        MarkdownSpanKind::Code(kind) => code_token_style(kind, is_dark),
    }
}

/// The editor's highlighter for `theme`: colours, the code font and the code blocks' panels, and the
/// words `find` marked.
pub(super) fn markdown_highlighter(theme: &LauncherTheme, find: String) -> Highlighter {
    let palette = Palette::of(theme);
    let found = HighlightStyle { background_color: Some(with_alpha(theme.accent, 0.28)), ..HighlightStyle::default() };
    Rc::new(move |text| {
        let (marks, panels) = (highlight_spans(text), code_panels(text));
        let alternate = mono_ranges(text, &marks, &panels);
        let mut spans: Vec<_> = marks.into_iter().map(|span| (span.range, style_of(span.kind, palette))).collect();
        spans.extend(find_matches(text, &find).into_iter().map(|range| (range, found)));
        let panels = panels
            .into_iter()
            .map(|panel| TextPanel { range: panel.range, numbered: panel.code, first_number: panel.first_line })
            .collect();
        Highlights { spans, alternate, alternate_font: Some(EDITOR_MONO_FONT.into()), panels }
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spans_of_a_note_are_all_styled_and_in_bounds() {
        let text = "# Title\n**b** *i* ~~s~~ `c` [l](u)\n- [x] t\n> q\n```\ncode\n```\n---\n";
        let highlight = markdown_highlighter(&LauncherTheme::resolve(&Default::default()), "t".into());
        let spans = highlight(text).spans;
        assert!(spans.len() >= 10);
        for (range, style) in spans {
            assert!(range.end <= text.len() && text.is_char_boundary(range.start) && text.is_char_boundary(range.end));
            assert!(style != HighlightStyle::default());
        }
    }
}
