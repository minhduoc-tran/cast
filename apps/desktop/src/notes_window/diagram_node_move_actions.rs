//! A diagram node dropped in the preview: the move goes into the diagram's layout line
//! (`%% cast-layout …`) in the note's text, as one undo step, and the diagram redraws.

use gpui::Context;

use super::NotesWindow;
use super::markdown_preview::{
    DiagramLookup, DiagramMove, DiagramPalette, mermaid_block_start, node_shifts, with_node_shifts,
};

impl NotesWindow {
    pub(super) fn move_diagram_node(&mut self, diagram_move: DiagramMove, cx: &mut Context<Self>) {
        let Some(open) = &self.open_note else {
            return;
        };
        if self.note(open.id).is_none_or(|note| note.stored.deleted_at.is_some()) {
            return;
        }
        let DiagramMove { source, node, by: (dx, dy) } = diagram_move;
        // Not found (say, a diagram inside a list or quote, whose text is indented): no move.
        let Some(start) = mermaid_block_start(open.input.read(cx).as_str(), &source) else {
            return;
        };
        let mut shifts = node_shifts(&source);
        let shift = shifts.entry(node).or_insert((0., 0.));
        *shift = (shift.0 + dx, shift.1 + dy);
        let moved = with_node_shifts(&source, &shifts);
        DiagramLookup::new(DiagramPalette::for_theme(&self.theme), cx).render_now(&moved, &source, cx);
        // Refused (no change) while an input method holds marked text.
        open.input.update(cx, |input, cx| input.edit_range(start..start + source.len(), &moved, cx));
        open.preview.replace(None);
    }
}
