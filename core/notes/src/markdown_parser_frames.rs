//! The containers and table the Markdown parser keeps open while it walks events.

use pulldown_cmark::Alignment;

use crate::markdown_blocks::{Align, Block, InlineSpan, ListItem, TaskMarker};

pub(crate) enum FrameKind {
    Root,
    Quote,
    List(Option<u64>),
    Item,
}

/// An open container and what it holds so far.
pub(crate) struct Frame {
    pub(crate) kind: FrameKind,
    pub(crate) blocks: Vec<Block>,
    pub(crate) items: Vec<ListItem>,
    pub(crate) task: Option<TaskMarker>,
}

impl Frame {
    pub(crate) fn new(kind: FrameKind) -> Self {
        Self { kind, blocks: Vec::new(), items: Vec::new(), task: None }
    }
}

#[derive(Default)]
pub(crate) struct TableState {
    pub(crate) aligns: Vec<Align>,
    pub(crate) header: Vec<Vec<InlineSpan>>,
    pub(crate) rows: Vec<Vec<Vec<InlineSpan>>>,
    pub(crate) row: Vec<Vec<InlineSpan>>,
}

pub(crate) fn align(alignment: &Alignment) -> Align {
    match alignment {
        Alignment::None => Align::None,
        Alignment::Left => Align::Left,
        Alignment::Center => Align::Center,
        Alignment::Right => Align::Right,
    }
}
