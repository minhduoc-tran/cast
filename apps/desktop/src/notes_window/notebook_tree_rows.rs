//! The notebook rows of the navigation column: indent, a chevron when there
//! are sub-notebooks, the icon (a click chooses another), the name and the
//! count of notes below it. Under the pointer the count gives way to three
//! buttons: a sub-notebook, move, delete (a double click renames).

use gpui::{
    AnyElement, Context, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px, svg,
};

use super::NotesWindow;
use super::delete_confirm_dialog::DeleteRequest;
use super::note_filter::{NotesFilter, notebook_name_taken};
use super::notebook_editing::DraftTarget;
use super::notebook_icon_set::glyph;
use super::notebook_picker_popover::POPOVER_WIDTH;
use super::notebook_tree::{TreeRow, flatten, flatten_all, subtree};
use super::notes_drag_drop::{DraggedNotebook, DropTarget};
use super::notes_popover::NotesPopover;
use super::notes_icons::{ARROW_RIGHT, ARROW_UP, CHEVRON_DOWN, CHEVRON_RIGHT, PLUS};
use super::notes_nav_sidebar::{NavRowKey, nav_indent};
use crate::command_icons::TRASH;
use crate::text_tooltip::TextTooltip;

impl NotesWindow {
    /// Every visible notebook row (with the name field where one is being typed).
    pub(super) fn render_notebook_tree(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let counts = self.nav_counts();
        let new_under = self.notebook_draft.as_ref().and_then(|draft| match draft.target {
            DraftTarget::New(parent) => Some(parent),
            _ => None,
        });
        let mut elements = Vec::new();
        if new_under == Some(None) {
            elements.push(self.draft_row(0, cx).into_any_element());
        }
        for row in flatten(&self.notebooks, &self.collapsed) {
            let count = counts.notebooks.get(&row.id).copied().unwrap_or(0);
            elements.push(self.render_notebook_row(row, count, cx));
            if new_under == Some(Some(row.id)) {
                elements.push(self.draft_row(row.depth + 1, cx).into_any_element());
            }
        }
        elements
    }

    /// The row holding the name being typed for a new notebook; a click on its icon chooses another, under it.
    fn draft_row(&self, depth: usize, cx: &mut Context<Self>) -> gpui::Div {
        let theme = &self.theme;
        let spacer = div().flex_none().w(px(14.));
        let chosen = self.notebook_draft.as_ref().and_then(|draft| draft.icon);
        let icon = div()
            .id("nav-new-icon")
            .flex_none()
            .p(px(1.))
            .rounded(px(4.))
            .cursor_pointer()
            .hover(|icon| icon.bg(theme.badge_bg))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, window, cx| this.toggle_draft_icons(window, cx)))
            .child(svg().data(glyph(chosen)).size(px(16.)).text_color(theme.text_muted));
        let row = self.nav_frame("nav-new", true).pl(px(nav_indent(depth))).child(spacer).child(icon);
        let mut wrapper = div().flex_none().flex().flex_col().child(row.child(self.name_field()));
        if self.popover == Some(NotesPopover::Icons(None)) {
            wrapper = wrapper.child(self.render_icon_picker(None, chosen, cx));
        }
        wrapper
    }

    fn render_notebook_row(&self, tree: TreeRow, count: usize, cx: &mut Context<Self>) -> AnyElement {
        let (theme, strings) = (&self.theme, self.strings());
        let id = tree.id;
        let Some(notebook) = self.notebooks.iter().find(|notebook| notebook.id == id) else {
            return div().into_any_element();
        };
        let filter = NotesFilter::Notebook(id);
        let renaming = self.notebook_draft.as_ref().is_some_and(|draft| draft.target == DraftTarget::Rename(id));
        let row = self
            .nav_frame(("nav-notebook", id as u64), self.filter == filter || renaming)
            .pl(px(nav_indent(tree.depth)));
        let (row, hovered) = self.track_row_hover(row, NavRowKey::Notebook(id), cx);
        // Notes and notebooks dropped on it go inside; it can be dragged into another one (not while renamed).
        let row = self.accept_drops(row, DropTarget::Notebook(id), cx);
        let row = if renaming {
            row
        } else {
            let dragged = DraggedNotebook { id, name: notebook.name.clone().into() };
            self.drag_notebook_source(row, dragged, glyph(notebook.icon.as_deref()))
        };

        let chevron = div().flex_none().w(px(14.)).h(px(18.)).flex().items_center().justify_center();
        let chevron = if tree.has_children {
            let glyph = if self.collapsed.contains(&id) { CHEVRON_RIGHT } else { CHEVRON_DOWN };
            chevron
                .id(("nav-chevron", id as u64))
                .rounded(px(3.))
                .hover(|chevron| chevron.bg(theme.badge_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_collapsed(id, cx)))
                .child(svg().data(glyph).size(px(12.)).text_color(theme.text_muted))
        } else {
            chevron.id(("nav-chevron", id as u64))
        };
        let icon = div()
            .id(("nav-icon", id as u64))
            .flex_none()
            .p(px(1.))
            .rounded(px(4.))
            .hover(|icon| icon.bg(theme.badge_bg))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_icon_picker(id, cx)))
            .child(svg().data(glyph(notebook.icon.as_deref())).size(px(16.)).text_color(theme.text_muted));
        let row = row.child(chevron).child(icon);
        if renaming {
            return row.child(self.name_field()).into_any_element();
        }

        let hover_button = |key: &'static str, glyph: &'static [u8], tip: &'static str, danger: bool| {
            let tooltip = TextTooltip::new(tip, None, theme);
            div()
                .id((key, id as u64))
                .flex_none()
                .p(px(3.))
                .rounded(px(4.))
                .cursor_pointer()
                .hover(|button| button.bg(theme.badge_bg))
                .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(svg().data(glyph).size(px(14.)).text_color(if danger { theme.danger } else { theme.text_muted }))
        };
        let delete = hover_button("delete-notebook", TRASH, strings.delete_notebook_tooltip, true)
            .on_click(cx.listener(move |this, _, window, cx| {
                this.ask_to_delete(DeleteRequest::Notebook(id), window, cx)
            }));
        let on_press = move |event: &MouseDownEvent, window: &mut Window, this: &mut Self, cx: &mut Context<Self>| {
            if event.click_count == 2 {
                this.start_rename(id, window, cx);
            } else {
                this.set_filter(filter, cx);
            }
        };
        let trailing = if hovered {
            div()
                .flex_none()
                .flex()
                .items_center()
                .child(
                    hover_button("sub-notebook", PLUS, strings.new_sub_notebook_tooltip, false)
                        .on_click(
                            cx.listener(move |this, _, window, cx| this.start_new_notebook(Some(id), window, cx)),
                        ),
                )
                .child(
                    hover_button("move-notebook", ARROW_RIGHT, strings.move_notebook_tooltip, false)
                        .on_click(cx.listener(move |this, _, _, cx| this.toggle_move_notebook(id, cx))),
                )
                .child(delete)
        } else {
            div().flex_none().child(self.nav_count(count))
        };
        let row = row
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event, window, cx| on_press(event, window, this, cx)),
            )
            .child(div().flex_1().min_w_0().truncate().child(SharedString::from(notebook.name.clone())))
            .child(trailing);

        let mut wrapper = div().flex_none().flex().flex_col().child(row);
        if self.popover == Some(NotesPopover::Icons(Some(id))) {
            wrapper = wrapper.child(self.render_icon_picker(Some(id), notebook.icon.as_deref(), cx));
        }
        if self.popover == Some(NotesPopover::MoveNotebook(id)) {
            wrapper = wrapper.child(self.render_move_list(id, cx));
        }
        wrapper.into_any_element()
    }

    /// Where notebook `id` can go: the top, or any notebook outside its own
    /// subtree (greyed where the target already has a namesake).
    fn render_move_list(&self, id: i64, cx: &mut Context<Self>) -> impl IntoElement {
        let strings = self.strings();
        let Some(me) = self.notebooks.iter().find(|notebook| notebook.id == id) else {
            return div().into_any_element();
        };
        let inside = subtree(&self.notebooks, id);
        let free = |parent: Option<i64>| !notebook_name_taken(&self.notebooks, &me.name, parent, Some(id));
        let top = self.picker_row("move-top", ARROW_UP, 0, strings.top_level, me.parent_id.is_none(), free(None));
        let mut rows = vec![if free(None) {
            top.on_click(cx.listener(move |this, _, _, cx| this.move_notebook_to(id, None, cx)))
        } else {
            top
        }];
        for row in flatten_all(&self.notebooks).into_iter().filter(|row| !inside.contains(&row.id)) {
            let Some(target) = self.notebooks.iter().find(|notebook| notebook.id == row.id) else {
                continue;
            };
            let (parent, enabled) = (row.id, free(Some(row.id)));
            let picked = self.picker_row(
                format!("move-{parent}"),
                glyph(target.icon.as_deref()),
                row.depth,
                &target.name,
                me.parent_id == Some(parent),
                enabled,
            );
            rows.push(if enabled {
                picked.on_click(cx.listener(move |this, _, _, cx| this.move_notebook_to(id, Some(parent), cx)))
            } else {
                picked
            });
        }
        self.render_popover(POPOVER_WIDTH, rows, cx).into_any_element()
    }
}
