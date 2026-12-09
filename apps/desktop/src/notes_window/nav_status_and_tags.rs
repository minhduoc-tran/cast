//! The navigation column's Status and Tags sections: a folding header, then
//! a row per status (glyph, name, count) or tag (colour dot, name, count; under
//! the pointer a pencil and a trash button). Rows filter the list.

use gpui::{
    AnyElement, Context, FontWeight, MouseButton, MouseDownEvent, SharedString, Window, div, prelude::*, px, svg,
};

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::notebook_editing::DraftTarget;
use super::notes_icons::{CHEVRON_DOWN, CHEVRON_RIGHT, PENCIL, status_color, status_glyph};
use super::notes_nav_sidebar::NavRowKey;
use super::notes_popover::NotesPopover;
use super::tag_chip::{tag_color, tag_dot};
use crate::command_icons::TRASH;
use crate::text_tooltip::TextTooltip;
use cast_storage::NoteStatus;

const STATUSES: [NoteStatus; 4] = [NoteStatus::Active, NoteStatus::OnHold, NoteStatus::Completed, NoteStatus::Dropped];

impl NotesWindow {
    /// A section's title with a chevron; a press folds it.
    fn section_header(&self, id: &'static str, label: &'static str, open: bool, cx: &mut Context<Self>) -> AnyElement {
        let theme = &self.theme;
        let chevron = if open { CHEVRON_DOWN } else { CHEVRON_RIGHT };
        div()
            .id(id)
            .flex_none()
            .mt(px(14.))
            .px(px(6.))
            .flex()
            .items_center()
            .gap(px(4.))
            .cursor_pointer()
            .on_click(cx.listener(move |this, _, _, cx| {
                match id {
                    "nav-status-header" => this.status_section_open = !this.status_section_open,
                    _ => this.tags_section_open = !this.tags_section_open,
                }
                cx.notify();
            }))
            .child(svg().data(chevron).flex_none().size(px(12.)).text_color(theme.text_muted))
            .child(
                div()
                    .text_size(theme.text_small())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(label),
            )
            .into_any_element()
    }

    /// The Status section (empty when there is nothing to show).
    pub(super) fn render_status_section(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let strings = self.strings();
        let mut elements = vec![self.section_header("nav-status-header", strings.status, self.status_section_open, cx)];
        if !self.status_section_open {
            return elements;
        }
        for status in STATUSES {
            let filter = NotesFilter::Status(status);
            let row = self
                .nav_frame(("nav-status", status as u64), self.filter == filter)
                .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, _, cx| this.set_filter(filter, cx)))
                .child(svg().data(status_glyph(status)).flex_none().size(px(16.)).text_color(status_color(status)))
                .child(self.nav_label(SharedString::from(strings.status_names[status as usize])))
                .child(self.nav_count(self.nav_counts().statuses[status as usize]));
            elements.push(row.into_any_element());
        }
        elements
    }

    /// The Tags section.
    pub(super) fn render_tags_section(&self, cx: &mut Context<Self>) -> Vec<AnyElement> {
        let strings = self.strings();
        let mut elements = vec![self.section_header("nav-tags-header", strings.tags, self.tags_section_open, cx)];
        if self.tags_section_open {
            elements.extend(self.tags.iter().map(|tag| self.render_tag_row(tag.id, cx)));
        }
        elements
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

        let armed = self.armed_tag_delete == Some(id);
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
        let delete = hover_button("delete-tag", TRASH, strings.delete_tag_tooltip, true)
            .on_click(cx.listener(move |this, _, _, cx| this.press_delete_tag(id, cx)));
        let trailing = if armed {
            div()
                .flex_none()
                .flex()
                .items_center()
                .gap(px(2.))
                .child(div().text_size(theme.text_small()).text_color(theme.danger).child(strings.confirm_delete_tag))
                .child(delete)
        } else if hovered {
            div()
                .flex_none()
                .flex()
                .items_center()
                .child(
                    hover_button("rename-tag", PENCIL, strings.rename_tag_tooltip, false)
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
