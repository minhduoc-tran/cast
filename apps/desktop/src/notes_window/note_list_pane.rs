//! The notes window's left pane: the traffic lights' strip, the title and
//! count, the search field, then the notes, the last edited first. The
//! open note's row is filled with the accent while the list has the keys,
//! grey otherwise, as in Notes.

use cast_storage::StoredNote;
use gpui::{Context, FontWeight, MouseButton, Rgba, SharedString, Window, div, prelude::*, px, rgb, rgb_to_hsla, svg};
use gpui_ce_elements::editable_text::text_input;

use super::note_text_summary::{list_date, note_preview, note_title};
use super::{NotesWindow, render_toolbar_strip, sidebar_color, unix_now};
use crate::search_bar::SEARCH_ICON_SVG;

/// The sidebar's share of the window's width (264 of the 880 it opens
/// at), between these bounds: it grows with the window, as in Notes.
const SIDEBAR_SHARE: f32 = 0.3;
const SIDEBAR_WIDTH: (f32, f32) = (220., 420.);

fn sidebar_width(window: &Window) -> gpui::Pixels {
    let window_width = f32::from(window.viewport_size().width);
    px((window_width * SIDEBAR_SHARE).clamp(SIDEBAR_WIDTH.0, SIDEBAR_WIDTH.1))
}

impl NotesWindow {
    pub(super) fn render_sidebar(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let visible: Vec<&StoredNote> = self.visible_notes().collect();
        let empty_text = if self.notes.is_empty() { strings.no_notes } else { strings.no_results };

        let header = div()
            .flex_none()
            .px(px(20.))
            .pb(px(10.))
            .flex()
            .items_baseline()
            .justify_between()
            .child(div().text_size(theme.text_large()).font_weight(FontWeight::BOLD).child(strings.title))
            .child(div().text_size(theme.text_small()).text_color(theme.text_muted).child(strings.count(self.notes.len())));

        let search_field = div()
            .flex_none()
            .mx(px(12.))
            .mb(px(10.))
            .h(px(30.))
            .px(px(9.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(8.))
            // A long search scrolls inside the field, not past it.
            .overflow_hidden()
            .bg(theme.row_selected_bg)
            .child(svg().data(SEARCH_ICON_SVG).flex_none().size(px(14.)).text_color(theme.text_muted))
            .child(
                text_input("notes-search")
                    .state(self.search_input.downgrade())
                    .placeholder(strings.search_placeholder)
                    .placeholder_color(theme.text_muted)
                    .caret_color(rgb_to_hsla(theme.accent))
                    .flex_1()
                    .min_w_0()
                    .min_h_auto()
                    .max_h_auto()
                    .whitespace_nowrap()
                    .text_size(theme.text_body()),
            );

        let list = if visible.is_empty() {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.text_muted)
                .child(empty_text)
                .into_any_element()
        } else {
            let list_has_keys = self.focus.is_focused(window);
            let selected = self.selected_id();
            let selected_index = visible.iter().position(|note| Some(note.id) == selected);
            let mut rows = Vec::with_capacity(visible.len());
            for (index, note) in visible.iter().enumerate() {
                // No line under the open row, nor over it.
                let has_line = selected_index.is_none_or(|open| index != open && index + 1 != open);
                let row = NoteRow { note, is_open: selected_index == Some(index), list_has_keys, has_line };
                rows.push(self.render_note_row(row, cx));
            }
            div()
                .id("notes-list")
                .flex_1()
                .min_h_0()
                .px(px(10.))
                .pb(px(10.))
                .overflow_y_scroll()
                .track_scroll(&self.list_scroll)
                .children(rows)
                .into_any_element()
        };

        div()
            .flex_none()
            .w(sidebar_width(window))
            .h_full()
            .flex()
            .flex_col()
            .bg(sidebar_color(theme))
            .child(render_toolbar_strip())
            .child(header)
            .child(search_field)
            .child(list)
    }

    fn render_note_row(&self, row: NoteRow<'_>, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let (theme, strings) = (&self.theme, self.strings());
        let NoteRow { note, is_open, list_has_keys, has_line } = row;
        let is_lit = is_open && list_has_keys;
        let title: SharedString = note_title(&note.body).unwrap_or(strings.new_note).to_owned().into();
        let preview: SharedString = note_preview(&note.body).unwrap_or_else(|| strings.no_more_text.to_owned()).into();
        let date: SharedString = list_date(note.updated_at, unix_now(), strings).into();
        let (title_color, date_color, preview_color) = if is_lit {
            (rgb(0xffffff), rgb(0xffffff), Rgba::new(1., 1., 1., 0.75))
        } else {
            (theme.text_primary, theme.text_primary, theme.text_muted)
        };
        let id = note.id;

        div()
            .id(("note", id as u64))
            .px(px(10.))
            .py(px(8.))
            .rounded(px(8.))
            .border_b_1()
            .border_color(if has_line { theme.panel_border } else { Rgba::new(0., 0., 0., 0.) })
            .when(is_open, |row| row.bg(if list_has_keys { theme.accent } else { theme.row_selected_bg }))
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| this.click_note(id, window, cx)))
            .child(div().truncate().font_weight(FontWeight::SEMIBOLD).text_color(title_color).child(title))
            .child(
                div()
                    .flex()
                    .gap(px(6.))
                    .text_size(theme.text_small())
                    .child(div().flex_none().text_color(date_color).child(date))
                    .child(div().flex_1().min_w_0().truncate().text_color(preview_color).child(preview)),
            )
    }
}

struct NoteRow<'a> {
    note: &'a StoredNote,
    is_open: bool,
    list_has_keys: bool,
    has_line: bool,
}
