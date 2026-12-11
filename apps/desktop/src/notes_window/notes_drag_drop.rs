//! Drag and drop in the notes window: a note row dropped on a notebook (or the Inbox) moves the note there; a
//! notebook row dropped on another notebook goes inside it, dropped on the "Notebooks" header goes to the top.
//! While something is dragged, the rows that would take it light up; the others (its own notebook, a notebook
//! inside the dragged one, a place where a namesake already is) stay as they are and ignore the drop.

use std::rc::Rc;

use cast_storage::StoredNotebook;
use gpui::{
    Context, DropListener, IntoElement, MouseUpEvent, Render, Rgba, SharedString, Stateful, Window, div, prelude::*,
    px, svg,
};

use super::NotesWindow;
use super::note_filter::notebook_name_taken;
use super::notebook_tree::can_move;

/// A note being dragged.
#[derive(Clone)]
pub(super) struct DraggedNote {
    pub id: i64,
    /// Where it is now (`None`: the Inbox).
    pub from: Option<i64>,
    pub title: SharedString,
}

/// A notebook being dragged.
#[derive(Clone)]
pub(super) struct DraggedNotebook {
    pub id: i64,
    pub name: SharedString,
}

/// Where a drag can end.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum DropTarget {
    Notebook(i64),
    /// Notes only.
    Inbox,
    /// The "Notebooks" header: notebooks only, to the top level.
    TopLevel,
}

impl DropTarget {
    /// The notebook a note or notebook dropped here goes into (`None`: the Inbox or the top).
    fn parent(self) -> Option<i64> {
        match self {
            Self::Notebook(id) => Some(id),
            Self::Inbox | Self::TopLevel => None,
        }
    }
}

/// Whether notebook `id` may be dropped on `target`: somewhere it isn't already, not into itself or below it, and not
/// beside a namesake.
pub(super) fn notebook_drop_allowed(notebooks: &[StoredNotebook], id: i64, target: DropTarget) -> bool {
    let parent = target.parent();
    let Some(me) = notebooks.iter().find(|notebook| notebook.id == id) else { return false };
    target != DropTarget::Inbox
        && me.parent_id != parent
        && can_move(notebooks, id, parent)
        && !notebook_name_taken(notebooks, &me.name, parent, Some(id))
}

/// Whether a note now in `from` may be dropped on `target`.
pub(super) fn note_drop_allowed(from: Option<i64>, target: DropTarget) -> bool {
    target != DropTarget::TopLevel && from != target.parent()
}

/// What follows the pointer: the glyph and name of what is dragged.
#[derive(Clone)]
pub(super) struct DragChip {
    glyph: &'static [u8],
    label: SharedString,
    background: Rgba,
    border: Rgba,
    text: Rgba,
    muted: Rgba,
}

impl Render for DragChip {
    fn render(&mut self, _window: &mut Window, _cx: &mut Context<Self>) -> impl IntoElement {
        div()
            .max_w(px(220.))
            .h(px(28.))
            .px(px(10.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(6.))
            .border_1()
            .border_color(self.border)
            .bg(self.background)
            .shadow_md()
            .text_color(self.text)
            .opacity(0.92)
            .child(svg().data(self.glyph).flex_none().size(px(14.)).text_color(self.muted))
            .child(div().min_w_0().truncate().child(self.label.clone()))
    }
}

impl NotesWindow {
    /// A chip for `label` in this window's colours.
    fn drag_chip(&self, glyph: &'static [u8], label: SharedString) -> DragChip {
        let theme = &self.theme;
        DragChip {
            glyph,
            label,
            background: theme.panel_bg,
            border: theme.panel_border,
            text: theme.text_primary,
            muted: theme.text_muted,
        }
    }

    /// `row` can be dragged as `note`.
    pub(super) fn drag_note_source(
        &self,
        row: Stateful<gpui::Div>,
        note: DraggedNote,
        glyph: &'static [u8],
    ) -> Stateful<gpui::Div> {
        let chip = self.drag_chip(glyph, note.title.clone());
        row.on_drag(note, move |_, _, _, cx| cx.new(|_| chip.clone()))
    }

    /// `row` can be dragged as `notebook`.
    pub(super) fn drag_notebook_source(
        &self,
        row: Stateful<gpui::Div>,
        notebook: DraggedNotebook,
        glyph: &'static [u8],
    ) -> Stateful<gpui::Div> {
        let chip = self.drag_chip(glyph, notebook.name.clone());
        row.on_drag(notebook, move |_, _, _, cx| cx.new(|_| chip.clone()))
    }

    /// `element` takes the notes and notebooks `target` allows, lit while one is over it.
    pub(super) fn accept_drops<E: InteractiveElement + Styled>(
        &self,
        element: E,
        target: DropTarget,
        cx: &mut Context<Self>,
    ) -> E {
        let lit = Rgba { alpha: 0.25, ..self.theme.accent };
        let notebooks: Rc<Vec<StoredNotebook>> = Rc::new(self.notebooks.clone());
        let view = cx.entity().downgrade();
        let view_for_notebooks = view.clone();
        element
            .on_drop_alt(
                DropListener::<DraggedNote>::default()
                    .can_drop_within(move |note, _, _| note_drop_allowed(note.from, target))
                    .on_drag_over(move |style, _, _, _| style.bg(lit))
                    .on_drop(move |note: &DraggedNote, _: &MouseUpEvent, _, cx| {
                        let id = note.id;
                        let _ = view.update(cx, |this, cx| this.move_note(id, target.parent(), cx));
                    }),
            )
            .on_drop_alt(
                DropListener::<DraggedNotebook>::default()
                    .can_drop_within(move |notebook, _, _| notebook_drop_allowed(&notebooks, notebook.id, target))
                    .on_drag_over(move |style, _, _, _| style.bg(lit))
                    .on_drop(move |notebook: &DraggedNotebook, _: &MouseUpEvent, _, cx| {
                        let id = notebook.id;
                        let _ = view_for_notebooks.update(cx, |this, cx| this.move_notebook_to(id, target.parent(), cx));
                    }),
            )
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn notebook(id: i64, name: &str, parent_id: Option<i64>) -> StoredNotebook {
        StoredNotebook { id, name: name.into(), parent_id, icon: None }
    }

    /// Work (1) > Projects (2); Home (3); Home > Projects (4).
    fn tree() -> Vec<StoredNotebook> {
        vec![notebook(1, "Work", None), notebook(2, "Projects", Some(1)), notebook(3, "Home", None), notebook(4, "Projects", Some(3))]
    }

    #[test]
    fn a_notebook_goes_where_it_isnt_and_never_below_itself() {
        let notebooks = tree();
        assert!(notebook_drop_allowed(&notebooks, 3, DropTarget::Notebook(1)), "Home into Work");
        assert!(notebook_drop_allowed(&notebooks, 2, DropTarget::TopLevel), "Work/Projects to the top");
        assert!(!notebook_drop_allowed(&notebooks, 1, DropTarget::Notebook(2)), "Work into its own child");
        assert!(!notebook_drop_allowed(&notebooks, 1, DropTarget::Notebook(1)), "onto itself");
        assert!(!notebook_drop_allowed(&notebooks, 2, DropTarget::Notebook(1)), "already there");
        assert!(!notebook_drop_allowed(&notebooks, 1, DropTarget::TopLevel), "already at the top");
        assert!(!notebook_drop_allowed(&notebooks, 2, DropTarget::Notebook(3)), "Home already has a Projects");
        assert!(!notebook_drop_allowed(&notebooks, 3, DropTarget::Inbox), "the Inbox holds notes only");
    }

    #[test]
    fn a_note_goes_anywhere_but_where_it_is_and_the_header() {
        assert!(note_drop_allowed(None, DropTarget::Notebook(1)));
        assert!(note_drop_allowed(Some(1), DropTarget::Inbox));
        assert!(!note_drop_allowed(Some(1), DropTarget::Notebook(1)));
        assert!(!note_drop_allowed(None, DropTarget::Inbox));
        assert!(!note_drop_allowed(Some(1), DropTarget::TopLevel));
    }
}
