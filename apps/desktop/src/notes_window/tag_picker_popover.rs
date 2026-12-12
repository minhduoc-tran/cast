//! The meta row's tags: a chip per tag (× removes it), "Add Tags", and the
//! list under it: a filter field, the matching tags (✓ on the note's) and
//! "Create “x”".

use gpui::{Context, SharedString, div, prelude::*, px, rgb_to_hsla, svg};
use gpui_ce_elements::editable_text::text_input;

use super::NotesWindow;
use super::notes_icons::{CLOSE, PLUS, TAG};
use super::notes_popover::NotesPopover;
use super::tag_chip::{TagPick, tag_chip, tag_color, tag_dot};
use crate::text_tooltip::TextTooltip;
use cast_storage::StoredNote;

const TAG_POPOVER_WIDTH: f32 = 220.;

impl NotesWindow {
    /// The note's tag chips, then "Add Tags" (not on a trashed note).
    pub(super) fn render_tag_chips(
        &self,
        note: &StoredNote,
        editable: bool,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::AnyElement> {
        let (theme, strings) = (&self.theme, self.strings());
        let mut elements = Vec::new();
        for tag in self.tags.iter().filter(|tag| note.tag_ids.contains(&tag.id)) {
            let id = tag.id;
            let remove = div()
                .id(("untag", id as u64))
                .flex_none()
                .rounded_full()
                .when(editable, |button| {
                    let tooltip = TextTooltip::new(strings.remove_tag_tooltip, None, theme);
                    button
                        .cursor_pointer()
                        .hover(|button| button.bg(gpui::Rgba::new(0., 0., 0., 0.25)))
                        .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
                        .on_click(cx.listener(move |this, _, _, cx| this.remove_open_note_tag(id, cx)))
                })
                .when(!editable, |button| button.hidden())
                .child(svg().data(CLOSE).size(px(11.)).text_color(gpui::rgb(0xffffff)));
            elements.push(tag_chip(&tag.name, tag_color(tag.color), theme).child(remove).into_any_element());
        }
        if editable {
            elements.push(self.render_add_tags(note, cx).into_any_element());
        }
        elements
    }

    fn render_add_tags(&self, note: &StoredNote, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let highlight = match self.popover {
            Some(NotesPopover::Tags { highlight }) => Some(highlight),
            _ => None,
        };
        let tooltip = TextTooltip::new(strings.add_tags_tooltip, Some("⌘⇧T".into()), theme);
        let button = div()
            .id("add-tags")
            .px(px(6.))
            .py(px(3.))
            .flex()
            .items_center()
            .gap(px(5.))
            .rounded(px(6.))
            .cursor_pointer()
            .text_size(theme.text_small())
            .text_color(theme.text_muted)
            .when(highlight.is_some(), |button| button.bg(theme.row_selected_bg))
            .hover(|button| button.bg(theme.row_selected_bg))
            .on_click(cx.listener(|this, _, window, cx| this.open_tag_picker(window, cx)))
            .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            .child(svg().data(TAG).flex_none().size(px(13.)).text_color(theme.text_muted))
            .child(strings.add_tags);
        div().flex().flex_col().child(button).when_some(highlight, |column, highlight| {
            // Pinned above the list: never squeezed or scrolled away by many tags.
            let field = div()
                .flex_none()
                .mx(px(2.))
                .mb(px(4.))
                .h(px(26.))
                .px(px(6.))
                .flex()
                .items_center()
                .rounded(px(5.))
                .border_1()
                .border_color(theme.accent)
                .overflow_hidden()
                .child(
                    text_input("tag-filter")
                        .state(self.tag_input.downgrade())
                        .placeholder(strings.tag_filter_placeholder)
                        .placeholder_color(theme.text_muted)
                        .caret_color(rgb_to_hsla(theme.accent))
                        .flex_1()
                        .min_w_0()
                        .min_h_auto()
                        .max_h_auto()
                        .whitespace_nowrap()
                        .text_size(theme.text_body()),
                );
            let mut rows = Vec::new();
            for (index, pick) in self.current_tag_picks(cx).into_iter().enumerate() {
                let row = div()
                    .id(("tag-pick", index as u64))
                    .px(px(8.))
                    .py(px(5.))
                    .flex()
                    .items_center()
                    .gap(px(8.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(index == highlight, |row| row.bg(theme.row_selected_bg))
                    .hover(|row| row.bg(theme.row_selected_bg));
                rows.push(match pick {
                    TagPick::Existing(id) => {
                        let Some(tag) = self.tags.iter().find(|tag| tag.id == id) else {
                            continue;
                        };
                        row.on_click(cx.listener(move |this, _, _, cx| this.toggle_open_note_tag(id, cx)))
                            .child(tag_dot(tag_color(tag.color), 10.))
                            .child(div().flex_1().min_w_0().truncate().child(SharedString::from(tag.name.clone())))
                            .when(note.tag_ids.contains(&id), |row| {
                                row.child(div().text_color(theme.accent).child("✓"))
                            })
                            .into_any_element()
                    }
                    TagPick::Create(name) => {
                        let label = SharedString::from(strings.create_tag(&name));
                        row.on_click(cx.listener(move |this, _, _, cx| this.create_tag_for_open_note(&name, cx)))
                            .child(svg().data(PLUS).flex_none().size(px(12.)).text_color(theme.text_muted))
                            .child(div().flex_1().min_w_0().truncate().child(label))
                            .into_any_element()
                    }
                });
            }
            let list = div()
                .id("tag-picks")
                .flex_1()
                .min_h_0()
                .overflow_y_scroll()
                .track_scroll(&self.tag_list_scroll)
                .flex()
                .flex_col()
                .children(rows);
            column.child(self.render_popover(TAG_POPOVER_WIDTH, [field.into_any_element(), list.into_any_element()], cx))
        })
    }
}
