//! The meta row's status button (mark, name, ▾) and the list under it (no status, then the
//! visible statuses and the note's own) to change the open note's.

use gpui::{Context, SharedString, div, prelude::*, px};

use super::NotesWindow;
use super::notes_icons::CHEVRON_DOWN;
use super::notes_popover::NotesPopover;
use super::status_display::{no_status_mark, status_mark, status_rgba};
use crate::text_tooltip::TextTooltip;

const STATUS_POPOVER_WIDTH: f32 = 170.;

impl NotesWindow {
    /// `editable: false` (a trashed note) shows the status without a list.
    pub(super) fn render_status_button(
        &self,
        status_id: i64,
        editable: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let highlight = match self.popover {
            Some(NotesPopover::Status { highlight }) => Some(highlight),
            _ => None,
        };
        let tooltip = TextTooltip::new(strings.status_tooltip, Some("⌘⇧S".into()), theme);
        let current = self.status_by_id(status_id).filter(|_| status_id != 0);
        let name = current.map_or(SharedString::from(strings.status), |status| self.status_name(status));
        let color = current.map_or(theme.text_muted, status_rgba);
        let button = div()
            .id("status-picker")
            .px(px(6.))
            .py(px(3.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(6.))
            .text_size(theme.text_small())
            .text_color(color)
            .when(highlight.is_some(), |button| button.bg(theme.row_selected_bg))
            .when(editable, |button| {
                button
                    .cursor_pointer()
                    .hover(|button| button.bg(theme.row_selected_bg))
                    .on_click(cx.listener(|this, _, window, cx| this.open_status_picker(window, cx)))
                    .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            })
            .child(match current {
                Some(status) => status_mark(status, 14., None),
                None => no_status_mark(14., theme.text_muted),
            })
            .child(name)
            .when(editable, |button| {
                button.child(gpui::svg().data(CHEVRON_DOWN).flex_none().size(px(12.)).text_color(theme.text_muted))
            });

        div().flex().flex_col().child(button).when_some(highlight.filter(|_| editable), |column, highlight| {
            let rows: Vec<_> = self
                .picker_status_ids()
                .into_iter()
                .enumerate()
                .map(|(index, option)| {
                    let status = self.status_by_id(option).filter(|_| option != 0);
                    let (mark, name) = match status {
                        Some(status) => (status_mark(status, 14., None), self.status_name(status)),
                        None => (no_status_mark(14., theme.text_muted), SharedString::from(strings.status_names[0])),
                    };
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
                        .child(mark)
                        .child(div().flex_1().min_w_0().truncate().child(name))
                        .when(option == status_id, |row| row.child(div().text_color(theme.accent).child("✓")))
                })
                .collect();
            column.child(self.render_popover(STATUS_POPOVER_WIDTH, rows, cx))
        })
    }
}
