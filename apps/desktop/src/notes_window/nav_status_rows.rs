//! The navigation column's Status section: a row per status (mark, name, count; under the
//! pointer rename and, for a custom one, delete). A custom status' dot opens the colour palette.

use gpui::{AnyElement, Context, MouseButton, MouseDownEvent, Window, div, prelude::*, px};

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::notebook_editing::DraftTarget;
use super::notes_icons::{PENCIL, PLUS};
use super::notes_nav_sidebar::NavRowKey;
use super::notes_popover::NotesPopover;
use super::status_display::{no_status_mark, status_mark};
use crate::command_icons::TRASH;

impl NotesWindow {
    /// The Status section: header, then the status rows (and the name field of a new one).
    pub(super) fn render_status_section(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let strings = self.strings();
        let buttons = vec![self.header_button(
            "new-status",
            PLUS,
            strings.new_status_tooltip,
            false,
            cx.listener(|this, _, window, cx| this.start_new_status(window, cx)),
        )];
        let header = self.section_header("nav-status-header", strings.status, self.status_section_open, buttons, cx);
        let mut elements = vec![header];
        if !self.status_section_open {
            return elements;
        }
        if self.notebook_draft.as_ref().is_some_and(|draft| draft.target == DraftTarget::NewStatus) {
            let mark = no_status_mark(16., self.theme.text_muted);
            let row = self.nav_frame("nav-new-status", true).child(mark).child(self.name_field());
            elements.push(row.into_any_element());
        }
        let ids: Vec<i64> = self.statuses.iter().map(|status| status.id).collect();
        elements.extend(ids.into_iter().map(|id| self.render_status_row(id, cx)));
        elements
    }

    fn render_status_row(&self, id: i64, cx: &mut Context<Self>) -> AnyElement {
        let (theme, strings) = (&self.theme, self.strings());
        let Some(status) = self.status_by_id(id) else {
            return div().into_any_element();
        };
        let filter = NotesFilter::Status(id);
        let renaming = self.notebook_draft.as_ref().is_some_and(|draft| draft.target == DraftTarget::RenameStatus(id));
        let mark = if status.builtin {
            status_mark(status, 16., None)
        } else {
            // A custom status' dot is its colour button.
            div()
                .id(("status-dot", id as u64))
                .flex_none()
                .rounded(px(4.))
                .hover(|dot| dot.bg(theme.badge_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| this.toggle_popover(NotesPopover::StatusColor(id), cx)))
                .child(status_mark(status, 16., None))
                .into_any_element()
        };
        let row = self
            .nav_frame(("nav-status", id as u64), self.filter == filter || renaming)
            .child(mark);
        let (row, hovered) = self.track_row_hover(row, NavRowKey::Status(id), cx);
        if renaming {
            return row.child(self.name_field()).into_any_element();
        }

        let armed = self.armed_status_delete == Some(id);
        let delete = self
            .row_hover_button("delete-status", id, TRASH, strings.delete_status_tooltip, true)
            .on_click(cx.listener(move |this, _, _, cx| this.press_delete_status(id, cx)));
        let trailing = if armed {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(
                    div().text_size(theme.text_small()).text_color(theme.danger).child(strings.confirm_delete_status),
                )
                .child(delete)
        } else if hovered {
            let rename = self
                .row_hover_button("rename-status", id, PENCIL, strings.rename_status_tooltip, false)
                .on_click(cx.listener(move |this, _, window, cx| this.start_rename_status(id, window, cx)));
            let buttons = div().flex_none().flex().items_center().child(rename);
            buttons.when(!status.builtin, |buttons| buttons.child(delete))
        } else {
            let count = self.nav_counts().statuses.get(&id).copied().unwrap_or(0);
            div().flex_none().child(self.nav_count(count))
        };
        let on_press = move |event: &MouseDownEvent, window: &mut Window, this: &mut Self, cx: &mut Context<Self>| {
            if event.click_count == 2 {
                this.start_rename_status(id, window, cx);
            } else {
                this.set_filter(filter, cx);
            }
        };
        let row = row
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event, window, cx| on_press(event, window, this, cx)),
            )
            .child(self.nav_label(self.status_name(status)))
            .child(trailing);
        let mut wrapper = div().flex_none().flex().flex_col().child(row);
        if self.popover == Some(NotesPopover::StatusColor(id)) && !status.builtin {
            let current = status.color.unwrap_or(0);
            wrapper = wrapper.child(self.render_colour_popover(
                current,
                move |this, color, cx| this.set_status_colour(id, color, cx),
                cx,
            ));
        }
        wrapper.into_any_element()
    }
}
