// Modified for cast: new file. Opt-in syntax highlighting for the editable text.
//
// A `Highlighter` maps the text to styled byte ranges. Only weight, style, colour and decorations
// may differ from the base style (never the font size), so line metrics stay uniform. The result is
// cached per storage version and highlighter generation.

use crate::editable_text::EditableTextState;
use gpui::{Context, HighlightStyle, SharedString, TextRun, TextStyle};
use std::{collections::BTreeSet, ops::Range, rc::Rc, sync::Arc};

/// Styled byte ranges of a text. Ranges may overlap; later entries win on conflicting fields.
pub type HighlightSpans = Vec<(Range<usize>, HighlightStyle)>;

/// A run of lines with a panel behind it and line numbers of its own: a code block.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct TextPanel {
    /// The bytes the panel covers, in whole lines.
    pub range: Range<usize>,
    /// The bytes whose lines are numbered.
    pub numbered: Range<usize>,
    /// The number of the first of them.
    pub first_number: usize,
}

/// How a whole text looks.
#[derive(Clone, Default)]
pub struct Highlights {
    pub spans: HighlightSpans,
    /// Sorted, disjoint byte ranges set in `alternate_font` (the same size, so lines stay even).
    pub alternate: Vec<Range<usize>>,
    pub alternate_font: Option<SharedString>,
    /// In text order.
    pub panels: Vec<TextPanel>,
}

/// Computes the look of a whole text.
pub type Highlighter = Rc<dyn Fn(&str) -> Highlights>;

/// `Highlights` ready to become text runs: its spans sorted, apart and on char boundaries.
pub(super) struct FlatHighlights {
    pub spans: Vec<(Range<usize>, HighlightStyle)>,
    alternate: Vec<Range<usize>>,
    alternate_font: Option<SharedString>,
    pub panels: Vec<TextPanel>,
}

pub(super) type FlatSpans = Arc<FlatHighlights>;

#[derive(Default)]
pub(super) struct HighlightCache {
    highlighter: Option<Highlighter>,
    generation: u32,
    /// Storage version last seen and a u64 edit counter that grows each time it changes, so the
    /// cache never confuses a wrapped u16 version with an older text.
    seen_version: u16,
    text_revision: u64,
    cached: Option<CachedSpans>,
}

struct CachedSpans {
    text_revision: u64,
    len: usize,
    generation: u32,
    spans: FlatSpans,
}

impl HighlightCache {
    fn spans_for(&mut self, version: u16, text: &str) -> Option<FlatSpans> {
        if version != self.seen_version {
            self.seen_version = version;
            self.text_revision = self.text_revision.wrapping_add(1);
        }
        let highlighter = self.highlighter.as_ref()?;
        if let Some(c) = &self.cached
            && c.text_revision == self.text_revision
            && c.len == text.len()
            && c.generation == self.generation
        {
            return Some(c.spans.clone());
        }
        let Highlights { spans, alternate, alternate_font, panels } = highlighter(text);
        let spans = Arc::new(FlatHighlights { spans: flatten_spans(text, spans), alternate, alternate_font, panels });
        self.cached = Some(CachedSpans {
            text_revision: self.text_revision,
            len: text.len(),
            generation: self.generation,
            spans: spans.clone(),
        });
        Some(spans)
    }
}

impl EditableTextState {
    /// Sets (or clears, with `None`) the highlighter. Call it again after a theme change so the
    /// text is restyled; every call invalidates the cached spans.
    pub fn set_highlighter(&mut self, highlighter: Option<Highlighter>, cx: &mut Context<Self>) {
        self.highlights.highlighter = highlighter;
        self.highlights.generation = self.highlights.generation.wrapping_add(1);
        self.highlights.cached = None;
        cx.notify();
    }

    /// The spans for the current text (None without a highlighter) and the highlighter generation.
    pub(super) fn highlight_snapshot(&mut self) -> (Option<FlatSpans>, u32) {
        let mut cache = std::mem::take(&mut self.highlights);
        let spans = cache.spans_for(self.version(), self.as_str());
        let generation = cache.generation;
        self.highlights = cache;
        (spans, generation)
    }
}

/// Clamps spans to `text`, drops empty or non-char-boundary ones, and resolves overlaps into
/// sorted disjoint segments (conflicting fields: the later span wins).
pub(super) fn flatten_spans(text: &str, spans: HighlightSpans) -> Vec<(Range<usize>, HighlightStyle)> {
    let mut styles = Vec::new();
    let mut edges = Vec::new();
    for (range, style) in spans {
        let end = range.end.min(text.len());
        if range.start >= end || !text.is_char_boundary(range.start) || !text.is_char_boundary(end) {
            continue;
        }
        edges.push((range.start, styles.len(), true));
        edges.push((end, styles.len(), false));
        styles.push(style);
    }
    edges.sort_unstable_by_key(|&(pos, id, start)| (pos, id, start));

    let mut out: Vec<(Range<usize>, HighlightStyle)> = Vec::new();
    let mut active = BTreeSet::new();
    let mut prev = 0;
    for (pos, id, is_start) in edges {
        if pos > prev && !active.is_empty() {
            let style = active
                .iter()
                .fold(HighlightStyle::default(), |acc, &i| acc.highlight(styles[i]));
            match out.last_mut() {
                Some((last, last_style)) if last.end == prev && *last_style == style => last.end = pos,
                _ => out.push((prev..pos, style)),
            }
        }
        prev = pos;
        if is_start {
            active.insert(id);
        } else {
            active.remove(&id);
        }
    }
    out
}

/// Splits `0..len` into runs: `make(Some(style), n)` for a highlighted segment, `make(None, n)` for a gap.
pub(super) fn segment_runs<T>(
    len: usize,
    segments: &[(Range<usize>, HighlightStyle)],
    mut make: impl FnMut(Option<&HighlightStyle>, usize) -> T,
) -> Vec<T> {
    let mut runs = Vec::with_capacity(segments.len() * 2 + 1);
    let mut pos = 0;
    for (range, style) in segments {
        let (start, end) = (range.start.max(pos), range.end.min(len));
        if start >= end {
            continue;
        }
        if start > pos {
            runs.push(make(None, start - pos));
        }
        runs.push(make(Some(style), end - start));
        pos = end;
    }
    if pos < len {
        runs.push(make(None, len - pos));
    }
    runs
}

/// Text runs for `len` bytes: `base` for unstyled bytes, `base` + highlight elsewhere.
pub(super) fn highlighted_runs(
    base: &TextRun,
    style: &TextStyle,
    len: usize,
    highlights: &FlatHighlights,
) -> Vec<TextRun> {
    let runs = segment_runs(len, &highlights.spans, |highlight, n| match highlight {
        None => TextRun { len: n, ..base.clone() },
        Some(h) => {
            let mut run = style.clone().highlight(*h).to_run(n);
            run.letter_spacing = base.letter_spacing;
            run
        }
    });
    match &highlights.alternate_font {
        Some(family) => with_font(runs, &highlights.alternate, family),
        None => runs,
    }
}

/// `runs` with the bytes in `ranges` (sorted, disjoint) set in `family`, split where a range starts or ends.
fn with_font(runs: Vec<TextRun>, ranges: &[Range<usize>], family: &SharedString) -> Vec<TextRun> {
    let mut out = Vec::with_capacity(runs.len() + ranges.len());
    let mut ranges = ranges.iter().filter(|range| !range.is_empty()).peekable();
    let mut start = 0;
    for run in runs {
        let end = start + run.len;
        while start < end {
            while ranges.next_if(|range| range.end <= start).is_some() {}
            let (next, inside) = match ranges.peek() {
                Some(range) if range.start <= start => (range.end.min(end), true),
                Some(range) => (range.start.min(end), false),
                None => (end, false),
            };
            let mut part = TextRun { len: next - start, ..run.clone() };
            if inside {
                part.font.family = family.clone();
            }
            out.push(part);
            start = next;
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{FontWeight, hsla};

    #[test]
    fn runs_split_where_the_other_font_starts_and_ends() {
        let run = |len| TextRun {
            len,
            font: gpui::font("Text"),
            color: hsla(0., 0., 0., 1.),
            background_color: None,
            underline: None,
            strikethrough: None,
            letter_spacing: None,
        };
        let runs = with_font(vec![run(4), run(6)], &[2..5, 7..7, 8..10], &"Code".into());
        let parts: Vec<_> = runs.iter().map(|run| (run.len, run.font.family.as_ref())).collect();
        assert_eq!(parts, [(2, "Text"), (2, "Code"), (1, "Code"), (3, "Text"), (2, "Code")]);
        assert_eq!(with_font(vec![run(3)], &[], &"Code".into()).len(), 1);
    }

    fn bold() -> HighlightStyle {
        HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() }
    }

    fn red() -> HighlightStyle {
        HighlightStyle { color: Some(hsla(0., 1., 0.5, 1.)), ..Default::default() }
    }

    #[test]
    fn flatten_drops_empty_out_of_range_and_non_boundary() {
        let text = "aé b"; // 'é' is 2 bytes: 1..3
        let spans = vec![(0..0, bold()), (2..3, bold()), (0..99, red()), (4..4, bold())];
        let flat = flatten_spans(text, spans);
        assert_eq!(flat, vec![(0..text.len(), red())]);
    }

    #[test]
    fn flatten_merges_overlaps_and_later_wins() {
        let flat = flatten_spans("abcdef", vec![(0..4, bold()), (2..6, red())]);
        let both = bold().highlight(red());
        assert_eq!(flat, vec![(0..2, bold()), (2..4, both), (4..6, red())]);
    }

    #[test]
    fn flatten_merges_adjacent_equal_styles() {
        let flat = flatten_spans("abcd", vec![(0..2, bold()), (2..4, bold())]);
        assert_eq!(flat, vec![(0..4, bold())]);
    }

    #[test]
    fn runs_cover_text_exactly_without_empty_runs() {
        let text = "xé**bóld**y";
        let flat = flatten_spans(text, vec![(1..text.len() - 1, bold()), (3..5, red())]);
        let lens = segment_runs(text.len(), &flat, |_, n| n);
        assert_eq!(lens.iter().sum::<usize>(), text.len());
        assert!(lens.iter().all(|&n| n > 0));
    }

    #[test]
    fn runs_mark_gaps_as_unstyled() {
        let flat = flatten_spans("abcdef", vec![(2..4, bold())]);
        let runs = segment_runs(6, &flat, |h, n| (h.is_some(), n));
        assert_eq!(runs, vec![(false, 2), (true, 2), (false, 2)]);
    }

    #[test]
    fn no_segments_gives_single_base_run() {
        assert_eq!(segment_runs(5, &[], |h, n| (h.is_some(), n)), vec![(false, 5)]);
        assert!(segment_runs(0, &[], |h, n| (h.is_some(), n)).is_empty());
    }

    #[test]
    fn span_cache_survives_u16_version_wrap() {
        use std::cell::Cell;
        let calls = Rc::new(Cell::new(0));
        let counter = calls.clone();
        let mut cache = HighlightCache {
            highlighter: Some(Rc::new(move |_| {
                counter.set(counter.get() + 1);
                Highlights::default()
            })),
            ..Default::default()
        };
        // Same-length text seen at the same u16 version after 65,536 edits in between.
        cache.spans_for(7, "abc");
        cache.spans_for(7, "abc");
        assert_eq!(calls.get(), 1);
        for v in 8..=u16::MAX {
            cache.spans_for(v, "abc");
        }
        cache.spans_for(0, "abc");
        cache.spans_for(7, "xyz");
        assert_eq!(calls.get(), 2 + (u16::MAX as usize - 7) + 1);
    }
}
