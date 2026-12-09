//! How a status looks and is named. A built-in (ids 1-4) has its glyph, its colour and, until
//! renamed, its localized name; a custom one a dot in a palette colour and the name it was given.

use cast_storage::StoredStatus;
use gpui::{AnyElement, Rgba, SharedString, div, prelude::*, px, svg};

use super::NotesWindow;
use super::notes_icons::{status_color, status_glyph};
use super::tag_chip::{next_palette_color, tag_color, tag_dot};

/// The colour of `status`' mark.
pub fn status_rgba(status: &StoredStatus) -> Rgba {
    if status.builtin { status_color(status.id) } else { tag_color(status.color.unwrap_or(0)) }
}

/// `status`' mark in a `size` px square; `color` replaces its own (white on a lit row).
pub fn status_mark(status: &StoredStatus, size: f32, color: Option<Rgba>) -> AnyElement {
    let color = color.unwrap_or_else(|| status_rgba(status));
    if status.builtin {
        return svg().data(status_glyph(status.id)).flex_none().size(px(size)).text_color(color).into_any_element();
    }
    let square = div().flex_none().size(px(size)).flex().items_center().justify_center();
    square.child(tag_dot(color, size * 0.7)).into_any_element()
}

/// The ring of "no status".
pub fn no_status_mark(size: f32, color: Rgba) -> AnyElement {
    svg().data(status_glyph(0)).flex_none().size(px(size)).text_color(color).into_any_element()
}

impl NotesWindow {
    pub(super) fn status_by_id(&self, id: i64) -> Option<&StoredStatus> {
        self.statuses.iter().find(|status| status.id == id)
    }

    /// The name typed for it, else (a built-in) the localized one.
    pub(super) fn status_name(&self, status: &StoredStatus) -> SharedString {
        match status.name.as_str() {
            "" => self.strings().status_names.get(status.id as usize).copied().unwrap_or("").into(),
            name => name.to_owned().into(),
        }
    }

    /// The ids the note's status list offers: no status, then every status.
    pub(super) fn picker_status_ids(&self) -> Vec<i64> {
        std::iter::once(0).chain(self.statuses.iter().map(|status| status.id)).collect()
    }

    pub(super) fn next_status_color(&self) -> u8 {
        next_palette_color(self.statuses.iter().filter(|status| !status.builtin).filter_map(|status| status.color))
    }

    pub(super) fn reload_statuses(&mut self) {
        self.invalidate_counts();
        match self.store.list_statuses() {
            Ok(statuses) => self.statuses = statuses,
            Err(error) => eprintln!("cast: could not read the statuses: {error}"),
        }
    }
}
