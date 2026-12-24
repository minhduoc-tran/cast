//! Inline text of the preview: spans become one styled run of text, with
//! clickable links.

use std::ops::Range;

use cast_notes::{InlineSpan, SpanStyle, note_link_target};
use gpui::{
    AnyElement, FontStyle, FontWeight, HighlightStyle, InteractiveText, IntoElement, ObjectFit, ParentElement,
    StrikethroughStyle, Styled, StyledImage, UnderlineStyle, div, img, px, rgb_to_hsla,
};

use super::PreviewCx;
use crate::launcher_theme::LauncherTheme;

/// The spans joined into one string, with where each styled run and link sits.
#[derive(Debug, Default, PartialEq, Eq)]
pub(super) struct InlineLayout {
    pub text: String,
    /// Byte ranges of runs that are not plain text, in order, never overlapping.
    pub runs: Vec<(Range<usize>, SpanStyle, bool)>,
    pub links: Vec<(Range<usize>, String)>,
}

/// Joins `spans`; empty spans are dropped, every range is on a char boundary.
pub(super) fn layout_inline(spans: &[InlineSpan]) -> InlineLayout {
    let mut layout = InlineLayout::default();
    for span in spans.iter().filter(|span| !span.text.is_empty()) {
        let start = layout.text.len();
        layout.text.push_str(&span.text);
        let range = start..layout.text.len();
        let linked = span.link.is_some();
        if span.style != SpanStyle::default() || linked {
            layout.runs.push((range.clone(), span.style.clone(), linked));
        }
        if let Some(url) = &span.link {
            layout.links.push((range, url.clone()));
        }
    }
    layout
}

/// Only web and mail links open; anything else (file:, javascript:, app schemes) is ignored.
pub(super) fn is_openable_link(url: &str) -> bool {
    let url = url.trim().to_ascii_lowercase();
    ["http://", "https://", "mailto:"].iter().any(|scheme| url.starts_with(scheme))
}

fn highlight_of(style: &SpanStyle, linked: bool, theme: &LauncherTheme) -> HighlightStyle {
    let accent = rgb_to_hsla(theme.accent);
    let muted = rgb_to_hsla(theme.text_muted);
    let mut out = HighlightStyle::default();
    if style.bold {
        out.font_weight = Some(FontWeight::BOLD);
        out.color = Some(rgb_to_hsla(theme.danger)); // Inkdrop shows bold in red
    }
    if style.italic {
        out.font_style = Some(FontStyle::Italic);
    }
    if style.strike {
        out.strikethrough = Some(StrikethroughStyle { thickness: px(1.), color: Some(muted) });
        out.color = Some(muted);
    }
    if style.code {
        let mut bg = rgb_to_hsla(theme.badge_bg);
        bg.alpha = bg.alpha.max(0.6);
        out.background_color = Some(bg);
        out.color = Some(accent);
    }
    if linked {
        out.color = Some(accent);
        out.underline = Some(UnderlineStyle { thickness: px(1.), color: Some(accent), wavy: false });
    }
    out
}

/// `spans` as a block of wrapping text; a click on a link opens it (a note link, in this window).
pub(super) fn inline_text(spans: &[InlineSpan], cx: &PreviewCx) -> AnyElement {
    let mut start = 0;
    let mut column = div().flex().flex_col().gap(px(6.)).w_full();
    for (index, span) in spans.iter().enumerate() {
        if !span.style.image {
            continue;
        }
        let Some(path) =
            span.link.as_deref().and_then(|url| super::super::note_paste::attachment_path(&cx.library_dir, url))
        else {
            continue;
        };
        if start < index {
            column = column.child(text_run(&spans[start..index], cx));
        }
        let alt = span.text.clone();
        column = column.child(
            img(path)
                .max_w_full()
                .max_h(px(480.))
                .object_fit(ObjectFit::Contain)
                .with_fallback(move || div().child(alt.clone()).into_any_element()),
        );
        start = index + 1;
    }
    if start == 0 {
        return text_run(spans, cx);
    }
    if start < spans.len() {
        column = column.child(text_run(&spans[start..], cx));
    }
    column.into_any_element()
}

fn text_run(spans: &[InlineSpan], cx: &PreviewCx) -> AnyElement {
    let layout = layout_inline(spans);
    let highlights = layout
        .runs
        .iter()
        .map(|(range, style, linked)| (range.clone(), highlight_of(style, *linked, &cx.theme)))
        .collect::<Vec<_>>();
    let (ranges, urls): (Vec<_>, Vec<_>) = layout.links.into_iter().unzip();
    let id = (!ranges.is_empty()).then(|| cx.fresh_id());
    let open_note = cx.open_note();
    cx.selectable_text(layout.text, highlights, move |text| match id {
        None => text.into_any_element(),
        Some(id) => InteractiveText::new(id, text)
            .on_click(ranges, move |index, window, app| {
                let Some(url) = urls.get(index) else { return };
                if let Some(note) = note_link_target(url) {
                    open_note(note, window, app);
                } else if is_openable_link(url) {
                    app.open_url(url.trim());
                }
            })
            .into_any_element(),
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn span(text: &str, bold: bool, link: Option<&str>) -> InlineSpan {
        InlineSpan { text: text.into(), style: SpanStyle { bold, ..Default::default() }, link: link.map(Into::into) }
    }

    #[test]
    fn runs_cover_styled_and_linked_text_on_char_boundaries() {
        let layout = layout_inline(&[
            span("café ", false, None),
            span("ñandú", true, None),
            span("", true, None),
            span(" ✓", false, Some("https://a.b")),
        ]);
        assert_eq!(layout.text, "café ñandú ✓");
        assert_eq!(layout.runs.len(), 2);
        assert_eq!(layout.links, vec![(layout.text.len() - 4..layout.text.len(), "https://a.b".to_string())]);
        for (range, ..) in &layout.runs {
            assert!(layout.text.is_char_boundary(range.start) && layout.text.is_char_boundary(range.end));
        }
        assert_eq!(&layout.text[layout.runs[0].0.clone()], "ñandú");
    }

    #[test]
    fn plain_text_has_no_runs() {
        let layout = layout_inline(&[span("a", false, None), span("b", false, None)]);
        assert_eq!((layout.text.as_str(), layout.runs.len(), layout.links.len()), ("ab", 0, 0));
    }

    #[test]
    fn only_web_and_mail_links_open() {
        for url in ["http://a.b", "https://a.b/x", " HTTPS://A.B", "mailto:me@a.b"] {
            assert!(is_openable_link(url), "{url}");
        }
        let urls = ["file:///etc/passwd", "javascript:alert(1)", "x-apple.systempreferences:", "/tmp/a", "", "ftp://a"];
        for url in urls {
            assert!(!is_openable_link(url), "{url}");
        }
    }
}
