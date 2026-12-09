//! The meta row's status button (glyph, name, ▾) and the list under it
//! (None, Active, On Hold, Completed, Dropped) to change the open note's.

use cast_storage::NoteStatus;
use gpui::{Context, SharedString, div, prelude::*, px, svg};

use super::NotesWindow;
use super::notes_icons::{CHEVRON_DOWN, status_color, status_glyph};
use super::notes_popover::NotesPopover;
use crate::text_tooltip::TextTooltip;

const STATUS_POPOVER_WIDTH: f32 = 170.;

impl NotesWindow {
    /// `editable: false` (a trashed note) shows the status without a list.
    pub(super) fn render_status_button(
        &self,
        status: NoteStatus,
        editable: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let highlight = match self.popover {
            Some(NotesPopover::Status { highlight }) => Some(highlight),
            _ => None,
        };
        let tooltip = TextTooltip::new(strings.status_tooltip, Some("⌘⇧S".into()), theme);
        let name = if status == NoteStatus::None { strings.status } else { strings.status_names[status as usize] };
        let button = div()
            .id("status-picker")
            .px(px(6.))
            .py(px(3.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(6.))
            .text_size(theme.text_small())
            .text_color(if status == NoteStatus::None { theme.text_muted } else { status_color(status) })
            .when(highlight.is_some(), |button| button.bg(theme.row_selected_bg))
            .when(editable, |button| {
                button
                    .cursor_pointer()
                    .hover(|button| button.bg(theme.row_selected_bg))
                    .on_click(cx.listener(|this, _, window, cx| this.open_status_picker(window, cx)))
                    .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            })
            .child(svg().data(status_glyph(status)).flex_none().size(px(14.)).text_color(status_color(status)))
            .child(SharedString::from(name))
            .when(editable, |button| {
                button.child(svg().data(CHEVRON_DOWN).flex_none().size(px(12.)).text_color(theme.text_muted))
            });

        div().flex().flex_col().child(button).when_some(highlight.filter(|_| editable), |column, highlight| {
            let rows: Vec<_> = NoteStatus::ALL
                .iter()
                .enumerate()
                .map(|(index, &option)| {
                    div()
                        .id(("status-option", option as u64))
                        .px(px(8.))
                        .py(px(5.))
                        .flex()
                        .items_center()
                        .gap(px(8.))
                        .rounded(px(5.))
                        .cursor_pointer()
                        .when(index == highlight, |row| row.bg(theme.row_selected_bg))
                        .hover(|row| row.bg(theme.row_selected_bg))
                        .on_click(cx.listener(move |this, _, _, cx| this.set_open_note_status(option, cx)))
                        .child(
                            svg().data(status_glyph(option)).flex_none().size(px(14.)).text_color(status_color(option)),
                        )
                        .child(div().flex_1().child(SharedString::from(strings.status_names[option as usize])))
                        .when(option == status, |row| row.child(div().text_color(theme.accent).child("✓")))
                })
                .collect();
            column.child(self.render_popover(STATUS_POPOVER_WIDTH, rows, cx))
        })
    }
}
