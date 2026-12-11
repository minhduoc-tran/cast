//! One row of the note list: the title, how long ago it was edited with the
//! checklist's progress ("2 of 5" and a thin bar), then a line of preview.

use gpui::{FontWeight, MouseButton, Rgba, SharedString, div, prelude::*, px, relative, svg};

use super::note_filter::NoteEntry;
use super::note_text_summary::relative_age;
use super::note_filter::NotesFilter;
use super::notes_drag_drop::DraggedNote;
use super::notes_icons::{ALL_NOTES, PIN};
use super::status_display::status_mark;
use super::tag_chip::{tag_chip, tag_color};
use super::notes_window_chrome::unix_now;
use super::NotesWindow;
use gpui::Context;

/// Every row has this height (title, meta and preview on one line each, with room above and below), so the
/// list can build only the rows in view.
pub const ROW_HEIGHT: f32 = 82.;
/// The space above the title and below the preview.
const ROW_PADDING_Y: f32 = 10.;
/// The space between the row's lines.
const LINE_GAP: f32 = 3.;

pub struct NoteRow<'a> {
    pub note: &'a NoteEntry,
    pub is_open: bool,
    pub list_has_keys: bool,
    pub has_line: bool,
}

const BAR_WIDTH: f32 = 36.;
/// The open row's left bar.
const OPEN_BAR_WIDTH: f32 = 3.;
/// Tag chips a row shows before "+N".
/// Two fit beside the checklist bar in the narrowest list.
const ROW_TAG_LIMIT: usize = 2;

impl NotesWindow {
    /// Up to `ROW_TAG_LIMIT` chips, then "+N" for the rest.
    fn row_tag_chips(&self, tag_ids: &[i64]) -> Vec<gpui::AnyElement> {
        let tags: Vec<_> = self.tags.iter().filter(|tag| tag_ids.contains(&tag.id)).collect();
        let mut chips: Vec<_> = tags
            .iter()
            .take(ROW_TAG_LIMIT)
            .map(|tag| tag_chip(&tag.name, tag_color(tag.color), &self.theme).max_w(px(52.)).into_any_element())
            .collect();
        if tags.len() > ROW_TAG_LIMIT {
            let more = format!("+{}", tags.len() - ROW_TAG_LIMIT);
            chips.push(div().flex_none().child(SharedString::from(more)).into_any_element());
        }
        chips
    }

        /// The rows `range` of the list `ids` (the open row tinted with a bar on its left, no line under or over it).
    pub(super) fn render_note_rows(
        &self,
        ids: &[i64],
        range: std::ops::Range<usize>,
        window: &gpui::Window,
        cx: &mut Context<Self>,
    ) -> Vec<gpui::Stateful<gpui::Div>> {
        let list_has_keys = self.focus.is_focused(window);
        let open_at = self.selected_id().and_then(|open| ids.iter().position(|&id| id == open));
        range
            .filter_map(|index| {
                let note = self.note(*ids.get(index)?)?;
                let has_line = open_at.is_none_or(|open| index != open && index + 1 != open);
                let row = NoteRow { note, is_open: open_at == Some(index), list_has_keys, has_line };
                Some(self.render_note_row(row, cx))
            })
            .collect()
    }

    fn render_note_row(&self, row: NoteRow<'_>, cx: &mut Context<Self>) -> gpui::Stateful<gpui::Div> {
        let (theme, strings) = (&self.theme, self.strings());
        let NoteRow { note, is_open, list_has_keys, has_line } = row;
        let title: SharedString = match note.stored.title.trim() {
            "" => strings.untitled.into(),
            title => title.to_owned().into(),
        };
        let preview: SharedString =
            note.digest.preview.clone().unwrap_or_else(|| strings.no_more_text.to_owned()).into();
        let age: SharedString = relative_age(note.stored.updated_at, unix_now(), strings).into();
        let (title_color, meta_color, preview_color, bar_fill) =
            (theme.text_primary, theme.text_muted, theme.text_muted, theme.accent);
        // The open note: a faint wash of the accent (stronger while the list has the keys) and a bar on its left.
        let open_tint = Rgba { alpha: if list_has_keys { 0.18 } else { 0.12 }, ..theme.accent };
        let open_bar = Rgba { alpha: if list_has_keys { 1. } else { 0.7 }, ..theme.accent };
        let bar_track = Rgba::new(meta_color.color.red, meta_color.color.green, meta_color.color.blue, 0.3);
        let tasks = note.digest.tasks;
        let id = note.stored.id;

        let mut meta = div()
            .flex()
            .h(px(18.))
            .items_center()
            .gap(px(8.))
            .text_size(theme.text_small())
            .text_color(meta_color)
            .child(div().flex_none().child(age));
        if tasks.total > 0 {
            let share = tasks.done as f32 / tasks.total as f32;
            meta = meta
                .child(div().flex_none().child(SharedString::from(strings.tasks_progress(tasks.done, tasks.total))))
                .child(
                    div().flex_none().w(px(BAR_WIDTH)).h(px(3.)).rounded(px(2.)).bg(bar_track).child(
                        div().h_full().w(relative(share)).rounded(px(2.)).bg(bar_fill),
                    ),
                );
        }

        meta = meta.overflow_hidden().children(self.row_tag_chips(&note.stored.tag_ids));

        let row = div()
            .id(("note", id as u64))
            .relative()
            .h(px(ROW_HEIGHT))
            .w_full()
            .overflow_hidden()
            .flex()
            .flex_col()
            .gap(px(LINE_GAP))
            .px(px(20.))
            .py(px(ROW_PADDING_Y))
            .border_b_1()
            .border_color(if has_line { theme.panel_border } else { Rgba::new(0., 0., 0., 0.) })
            .when(is_open, |row| {
                row.bg(open_tint)
                    .child(div().absolute().left_0().top_0().bottom_0().w(px(OPEN_BAR_WIDTH)).bg(open_bar))
            })
            .on_mouse_down(MouseButton::Left, cx.listener(move |this, _, window, cx| this.click_note(id, window, cx)));
        // A note in the Trash stays put: it is restored, not moved.
        let row = if self.filter == NotesFilter::Trash {
            row
        } else {
            let dragged = DraggedNote { id, from: note.stored.notebook_id, title: title.clone() };
            self.drag_note_source(row, dragged, ALL_NOTES)
        };
        row
            .child(
                div()
                    .flex()
                    .items_center()
                    .gap(px(5.))
                    .when(note.stored.pinned, |line| {
                        line.child(svg().data(PIN).flex_none().size(px(12.)).text_color(meta_color))
                    })
                    .when_some(self.status_by_id(note.stored.status), |line, status| {
                        line.child(status_mark(status, 12., None))
                    })
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .font_weight(FontWeight::SEMIBOLD)
                            .text_color(title_color)
                            .child(title),
                    ),
            )
            .child(meta)
            .child(div().truncate().text_size(theme.text_small()).text_color(preview_color).child(preview))
    }
}
