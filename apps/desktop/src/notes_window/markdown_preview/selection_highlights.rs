//! The selection drawn into a text's highlights: gpui wants them sorted and non-overlapping, so the styled runs
//! are cut at the selection's ends and the selected pieces get its background on top of their own style.

use std::ops::Range;

use gpui::HighlightStyle;

/// `runs` (sorted, non-overlapping) with `selected` painted in `selection` over whatever style each piece has.
pub(super) fn with_selection(
    runs: Vec<(Range<usize>, HighlightStyle)>,
    selected: Option<Range<usize>>,
    selection: HighlightStyle,
) -> Vec<(Range<usize>, HighlightStyle)> {
    let Some(selected) = selected.filter(|range| !range.is_empty()) else { return runs };
    let mut cuts = runs.iter().flat_map(|(range, _)| [range.start, range.end]).collect::<Vec<_>>();
    cuts.extend([selected.start, selected.end]);
    cuts.sort_unstable();
    cuts.dedup();
    cuts.windows(2)
        .filter_map(|pair| {
            let piece = pair[0]..pair[1];
            let own = runs.iter().find(|(range, _)| range.start <= piece.start && piece.end <= range.end);
            let picked = selected.start <= piece.start && piece.end <= selected.end;
            let style = match (own.map(|(_, style)| *style), picked) {
                (Some(style), true) => style.highlight(selection),
                (Some(style), false) => style,
                (None, true) => selection,
                (None, false) => return None,
            };
            Some((piece, style))
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{FontWeight, hsla};

    #[test]
    fn the_selection_splits_runs_and_keeps_their_style() {
        let bold = HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() };
        let selection = HighlightStyle { background_color: Some(hsla(0.6, 0.5, 0.5, 0.3)), ..Default::default() };
        let out = with_selection(vec![(2..6, bold)], Some(4..9), selection);
        let ranges = out.iter().map(|(range, _)| range.clone()).collect::<Vec<_>>();
        assert_eq!(ranges, vec![2..4, 4..6, 6..9]);
        assert_eq!(out[0].1, bold);
        assert_eq!(out[1].1, bold.highlight(selection));
        assert_eq!(out[2].1, selection);
    }

    #[test]
    fn no_selection_leaves_the_runs_alone() {
        let bold = HighlightStyle { font_weight: Some(FontWeight::BOLD), ..Default::default() };
        assert_eq!(with_selection(vec![(0..3, bold)], None, bold), vec![(0..3, bold)]);
        assert_eq!(with_selection(vec![(0..3, bold)], Some(2..2), bold), vec![(0..3, bold)]);
    }
}
