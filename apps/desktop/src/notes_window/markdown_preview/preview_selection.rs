//! Selecting text in the preview: a drag across its paragraphs (double click: a word, triple: the paragraph),
//! ⌘C copies, ⌘A selects all. Each render registers its texts in reading order; those gpui went on to prepaint
//! (a text it skipped has no layout, and asking it would panic) answer which character is under the pointer.

use std::cell::{Cell, RefCell};
use std::ops::Range;
use std::rc::Rc;

use gpui::{Pixels, Point, SharedString, TextLayout, px};

/// A spot in the preview's text: the `block`-th selectable text, in reading order, at byte `offset`.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub(in crate::notes_window) struct TextPoint {
    pub block: usize,
    pub offset: usize,
}

/// One selectable text of a render, with the layout that will hold where it was drawn.
struct SelectableText {
    text: SharedString,
    layout: TextLayout,
    /// Set right after the text's prepaint: only then may `layout` be asked anything.
    prepainted: Rc<Cell<bool>>,
}

/// The selection of one open note's preview, shared by its render and its mouse and key handlers.
#[derive(Default)]
pub(in crate::notes_window) struct PreviewSelection {
    anchor: Cell<Option<TextPoint>>,
    head: Cell<Option<TextPoint>>,
    dragging: Cell<bool>,
    /// The texts of the last render, in reading order.
    painted: RefCell<Vec<SelectableText>>,
}

impl PreviewSelection {
    pub fn begin_render(&self) {
        self.painted.borrow_mut().clear();
    }

    /// Registers the next text of the render: the part of it that is selected, if any, and the flag to set once
    /// the text is prepainted.
    pub fn register(&self, text: SharedString, layout: TextLayout) -> (Option<Range<usize>>, Rc<Cell<bool>>) {
        let mut painted = self.painted.borrow_mut();
        let selected = self.range_in(painted.len(), &text);
        let prepainted = Rc::new(Cell::new(false));
        painted.push(SelectableText { text, layout, prepainted: prepainted.clone() });
        (selected, prepainted)
    }

    pub fn clear(&self) {
        self.anchor.set(None);
        self.head.set(None);
        self.dragging.set(false);
    }

    /// A press at `point`: starts a selection (or, with ⇧, extends it); 2 clicks take the word, 3 the paragraph.
    pub fn press(&self, point: Point<Pixels>, extend: bool, clicks: usize) {
        let Some(at) = self.hit(point) else { return self.clear() };
        let painted = self.painted.borrow();
        let text = painted.get(at.block).map_or("", |entry| entry.text.as_str());
        let (start, end) = match clicks {
            2 => word_bounds(text, at.offset),
            3.. => (0, text.len()),
            _ if extend && self.anchor.get().is_some() => return self.drag_to(at),
            _ => (at.offset, at.offset),
        };
        self.anchor.set(Some(TextPoint { block: at.block, offset: start }));
        self.head.set(Some(TextPoint { block: at.block, offset: end }));
        self.dragging.set(true);
    }

    /// The pointer moved with the button held: true when the selection changed.
    pub fn drag(&self, point: Point<Pixels>) -> bool {
        if !self.dragging.get() {
            return false;
        }
        let before = self.head.get();
        if let Some(at) = self.hit(point) {
            self.drag_to(at);
        }
        self.head.get() != before
    }

    fn drag_to(&self, at: TextPoint) {
        self.head.set(Some(at));
        self.dragging.set(true);
    }

    pub fn release(&self) {
        self.dragging.set(false);
    }

    pub fn select_all(&self) {
        let painted = self.painted.borrow();
        let Some(last) = painted.len().checked_sub(1) else { return };
        self.anchor.set(Some(TextPoint { block: 0, offset: 0 }));
        self.head.set(Some(TextPoint { block: last, offset: painted[last].text.len() }));
    }

    /// The selected text, paragraphs on lines of their own; `None` when nothing is selected.
    pub fn selected_text(&self) -> Option<String> {
        let (start, end) = self.ordered()?;
        let painted = self.painted.borrow();
        let parts = (start.block..=end.block.min(painted.len().saturating_sub(1)))
            .filter_map(|block| {
                let text = &painted.get(block)?.text;
                Some(&text[self.range_in(block, text).unwrap_or(0..0)])
            })
            .collect::<Vec<_>>();
        Some(parts.join("\n")).filter(|text| !text.is_empty())
    }

    /// The selection's ends in reading order, when it is not empty.
    fn ordered(&self) -> Option<(TextPoint, TextPoint)> {
        let (anchor, head) = (self.anchor.get()?, self.head.get()?);
        (anchor != head).then(|| if anchor < head { (anchor, head) } else { (head, anchor) })
    }

    /// The part of text `block` (that reads `text`) inside the selection.
    fn range_in(&self, block: usize, text: &str) -> Option<Range<usize>> {
        let (start, end) = self.ordered()?;
        if block < start.block || block > end.block {
            return None;
        }
        let from = if block == start.block { floor_char(text, start.offset) } else { 0 };
        let to = if block == end.block { floor_char(text, end.offset) } else { text.len() };
        (from < to).then_some(from..to)
    }

    /// The text spot nearest `point`: in a text whose lines span its height (the nearest sideways), else the end
    /// of the last text above it, else the start of the first.
    fn hit(&self, point: Point<Pixels>) -> Option<TextPoint> {
        let painted = self.painted.borrow();
        let laid_out = || painted.iter().enumerate().filter(|(_, entry)| entry.prepainted.get());
        let mut best: Option<(usize, Pixels)> = None;
        for (ix, entry) in laid_out() {
            let bounds = entry.layout.bounds();
            if point.y < bounds.top() || point.y >= bounds.bottom() {
                continue;
            }
            let aside = (bounds.left() - point.x).max(point.x - bounds.right()).max(px(0.));
            if best.is_none_or(|(_, nearest)| aside < nearest) {
                best = Some((ix, aside));
            }
        }
        if let Some((block, _)) = best {
            let entry = &painted[block];
            let (Ok(offset) | Err(offset)) = entry.layout.index_for_position(point);
            return Some(TextPoint { block, offset: floor_char(&entry.text, offset) });
        }
        let above = laid_out().rev().find(|(_, entry)| entry.layout.bounds().bottom() <= point.y);
        match above {
            Some((block, entry)) => Some(TextPoint { block, offset: entry.text.len() }),
            None => laid_out().next().map(|(block, _)| TextPoint { block, offset: 0 }),
        }
    }
}

/// `offset` clamped to `text` and moved back to a char boundary.
fn floor_char(text: &str, offset: usize) -> usize {
    let mut offset = offset.min(text.len());
    while !text.is_char_boundary(offset) {
        offset -= 1;
    }
    offset
}

/// The word around `offset` (letters, digits, `_`); a lone other character when it is not in one.
fn word_bounds(text: &str, offset: usize) -> (usize, usize) {
    let offset = floor_char(text, offset);
    let is_word = |c: char| c.is_alphanumeric() || c == '_';
    let start = text[..offset].char_indices().rev().take_while(|(_, c)| is_word(*c)).last().map_or(offset, |(i, _)| i);
    let end = text[offset..].char_indices().find(|(_, c)| !is_word(*c)).map_or(text.len(), |(i, _)| offset + i);
    if start < end {
        return (start, end);
    }
    (offset, text[offset..].chars().next().map_or(offset, |c| offset + c.len_utf8()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_word_is_letters_digits_and_underscores_in_any_script() {
        let text = "xin chào_2 thế-giới";
        assert_eq!(word_bounds(text, 6), (4, 11)); // inside "chào_2"
        assert_eq!(&text[4..11], "chào_2");
        assert_eq!(word_bounds(text, 4), (4, 11)); // at its start
        let dash = text.find('-').unwrap();
        assert_eq!(word_bounds(text, dash), (dash - "thế".len(), dash)); // right after "thế"
        assert_eq!(word_bounds("a - b", 2), (2, 3)); // not in a word: the character itself
        assert_eq!(word_bounds("", 0), (0, 0));
    }

    #[test]
    fn offsets_are_clamped_to_char_boundaries() {
        assert_eq!(floor_char("thế", 3), 2);
        assert_eq!(floor_char("thế", 99), "thế".len());
    }

    #[test]
    fn the_selection_covers_whole_texts_between_its_ends() {
        let selection = PreviewSelection::default();
        selection.anchor.set(Some(TextPoint { block: 2, offset: 3 }));
        selection.head.set(Some(TextPoint { block: 0, offset: 1 }));
        assert_eq!(selection.range_in(0, "hello"), Some(1..5));
        assert_eq!(selection.range_in(1, "world"), Some(0..5));
        assert_eq!(selection.range_in(2, "again"), Some(0..3));
        assert_eq!(selection.range_in(3, "after"), None);
        selection.head.set(selection.anchor.get());
        assert_eq!(selection.range_in(2, "again"), None);
    }
}
