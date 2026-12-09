// Modified for cast: new file. Opt-in syntax highlighting for the editable text.
//
// A `Highlighter` maps the text to styled byte ranges. Only weight, style, colour and decorations
// may differ from the base style (never the font size), so line metrics stay uniform. The result is
// cached per storage version and highlighter generation.

use crate::editable_text::EditableTextState;
use gpui::{Context, HighlightStyle, TextRun, TextStyle};
use std::{collections::BTreeSet, ops::Range, rc::Rc, sync::Arc};

/// Styled byte ranges of a text. Ranges may overlap; later entries win on conflicting fields.
pub type HighlightSpans = Vec<(Range<usize>, HighlightStyle)>;

/// Computes the highlight spans for a whole text.
pub type Highlighter = Rc<dyn Fn(&str) -> HighlightSpans>;

/// Sorted, non-overlapping, char-boundary-valid spans ready to become text runs.
pub(super) type FlatSpans = Arc<[(Range<usize>, HighlightStyle)]>;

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
        let spans: FlatSpans = flatten_spans(text, highlighter(text)).into();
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
    segments: &[(Range<usize>, HighlightStyle)],
) -> Vec<TextRun> {
    segment_runs(len, segments, |highlight, n| match highlight {
        None => TextRun { len: n, ..base.clone() },
        Some(h) => {
            let mut run = style.clone().highlight(*h).to_run(n);
            run.letter_spacing = base.letter_spacing;
            run
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{FontWeight, hsla};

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
                Vec::new()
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
