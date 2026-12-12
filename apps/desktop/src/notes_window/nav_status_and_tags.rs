//! The navigation column's Tags section and the headers of it and the Status section (see
//! `nav_status_rows`): a folding title with its "+" button, then a row per tag (colour dot,
//! name, count; under the pointer a pencil and a trash button). Rows filter the list. Each section's rows
//! scroll on their own under its header (`nav_section`).

use gpui::{
    AnyElement, Context, FontWeight, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px, svg,
};

use super::NotesWindow;
use super::delete_confirm_dialog::DeleteRequest;
use super::note_filter::NotesFilter;
use super::notebook_editing::DraftTarget;
use super::notes_icons::{CHEVRON_DOWN, CHEVRON_RIGHT, PENCIL, PLUS, TAG};
use super::notes_nav_sidebar::NavRowKey;

/// Rows a section keeps in view however short the column is.
const SECTION_MIN_ROWS: usize = 3;
/// A row's height and the gap after it.
const NAV_ROW_PITCH: f32 = 30.;
use super::notes_popover::NotesPopover;
use super::tag_chip::{tag_color, tag_dot};
use crate::command_icons::TRASH;

impl NotesWindow {
    /// A section's title with a chevron (a press folds it) and its buttons on the right.
    pub(super) fn section_header(
        &self,
        id: &'static str,
        label: &'static str,
        open: bool,
        buttons: Vec<AnyElement>,
        cx: &mut Context<Self>,
    ) -> AnyElement {
        let theme = &self.theme;
        let chevron = if open { CHEVRON_DOWN } else { CHEVRON_RIGHT };
        let title = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .child(svg().data(chevron).flex_none().size(px(12.)).text_color(theme.text_muted))
            .child(
                div()
                    .text_size(theme.text_small())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(label),
            );
        div()
            .id(id)
            .flex_none()
            .mt(px(10.))
            .px(px(14.))
            .h(px(24.))
            .flex()
            .items_center()
            .justify_between()
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                match id {
                    "nav-status-header" => this.status_section_open = !this.status_section_open,
                    _ => this.tags_section_open = !this.tags_section_open,
                }
                cx.notify();
            }))
            .child(title)
            .child(div().flex_none().flex().items_center().children(buttons))
            .into_any_element()
    }

    /// The Tags section: its header, and a row per tag.
    pub(super) fn render_tags_section(&self, cx: &mut Context<Self>) -> (AnyElement, Vec<AnyElement>) {
        let strings = self.strings();
        let add = self.header_button(
            "new-tag",
            PLUS,
            strings.new_tag_tooltip,
            false,
            cx.listener(|this, _, window, cx| this.start_new_tag(window, cx)),
        );
        let header = self.section_header("nav-tags-header", strings.tags, self.tags_section_open, vec![add], cx);
        let mut elements = Vec::new();
        if !self.tags_section_open {
            return (header, elements);
        }
        if self.notebook_draft.as_ref().is_some_and(|draft| draft.target == DraftTarget::NewTag) {
            let icon = svg().data(TAG).flex_none().size(px(16.)).text_color(self.theme.text_muted);
            elements.push(self.nav_frame("nav-new-tag", true).child(icon).child(self.name_field()).into_any_element());
        }
        elements.extend(self.tags.iter().map(|tag| self.render_tag_row(tag.id, cx)));
        (header, elements)
    }

    /// A section of the column, as its two children: `header`, which stays put, and `rows`, which scroll under it.
    /// The rows take the room they need; when the column is too short for every section, each list gives some up
    /// (keeping a few rows) and scrolls. Header and list are siblings, not a box, so only the lists shrink.
    /// `hosts_popover`: a popover anchored in these rows is open; the list stops scrolling meanwhile, as a scroll
    /// area would clip it (the other sections keep scrolling).
    pub(super) fn nav_section(
        &self,
        id: &'static str,
        header: AnyElement,
        rows: Vec<AnyElement>,
        hosts_popover: bool,
    ) -> [AnyElement; 2] {
        let keep = rows.len().min(SECTION_MIN_ROWS) as f32 * NAV_ROW_PITCH;
        let body = div()
            .id(id)
            .flex_initial()
            .min_h(px(keep))
            .when(!hosts_popover, |body| body.overflow_y_scroll())
            .flex()
            .flex_col()
            .gap(px(2.))
            .children(rows);
        [header, body.into_any_element()]
    }

    fn render_tag_row(&self, id: i64, cx: &mut Context<Self>) -> AnyElement {
        let (theme, strings) = (&self.theme, self.strings());
        let Some(tag) = self.tags.iter().find(|tag| tag.id == id) else {
            return div().into_any_element();
        };
        let filter = NotesFilter::Tag(id);
        let renaming = self.notebook_draft.as_ref().is_some_and(|draft| draft.target == DraftTarget::RenameTag(id));
        let dot = div()
            .id(("tag-dot", id as u64))
            .flex_none()
            .p(px(3.))
            .rounded(px(4.))
            .hover(|dot| dot.bg(theme.badge_bg))
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(move |this, _, _, cx| this.toggle_popover(NotesPopover::TagColor(id), cx)))
            .child(tag_dot(tag_color(tag.color), 10.));
        let row = self.nav_frame(("nav-tag", id as u64), self.filter == filter || renaming).child(dot);
        let (row, hovered) = self.track_row_hover(row, NavRowKey::Tag(id), cx);
        if renaming {
            return row.child(self.name_field()).into_any_element();
        }

        let delete = self
            .row_hover_button("delete-tag", id, TRASH, strings.delete_tag_tooltip, true)
            .on_click(cx.listener(move |this, _, window, cx| this.ask_to_delete(DeleteRequest::Tag(id), window, cx)));
        let trailing = if hovered {
            div()
                .flex_none()
                .flex()
                .items_center()
                .child(
                    self.row_hover_button("rename-tag", id, PENCIL, strings.rename_tag_tooltip, false)
                        .on_click(cx.listener(move |this, _, window, cx| this.start_rename_tag(id, window, cx))),
                )
                .child(delete)
        } else {
            let count = self.nav_counts().tags.get(&id).copied().unwrap_or(0);
            div().flex_none().child(self.nav_count(count))
        };
        let on_press = move |event: &MouseDownEvent, window: &mut Window, this: &mut Self, cx: &mut Context<Self>| {
            if event.click_count == 2 {
                this.start_rename_tag(id, window, cx);
            } else {
                this.set_filter(filter, cx);
            }
        };
        let row = row
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(move |this, event, window, cx| on_press(event, window, this, cx)),
            )
            .child(self.nav_label(SharedString::from(tag.name.clone())))
            .child(trailing);
        let mut wrapper = div().flex_none().flex().flex_col().child(row);
        if self.popover == Some(NotesPopover::TagColor(id)) {
            wrapper = wrapper.child(self.render_tag_colour_popover(id, tag.color, cx));
        }
        wrapper.into_any_element()
    }
}
