//! What the sidebar's tag rows do besides filtering: rename in place,
//! recolour from the palette, delete (two presses; the tag leaves every note).

use gpui::{Context, MouseButton, SharedString, Window, div, prelude::*, px};

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::notebook_editing::DraftTarget;
use super::tag_chip::{TAG_COLORS, next_tag_color, tag_color, tag_dot};

const COLUMNS: usize = 4;
const CELL: f32 = 30.;

impl NotesWindow {
    pub(super) fn start_rename_tag(&mut self, id: i64, window: &mut Window, cx: &mut Context<Self>) {
        let Some(name) = self.tags.iter().find(|tag| tag.id == id).map(|tag| tag.name.clone()) else {
            return;
        };
        self.armed_tag_delete = None;
        self.begin_draft(DraftTarget::RenameTag(id), name, window, cx);
    }

    /// The Tags header's "+": a name field at the top of the section.
    pub(super) fn start_new_tag(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.nav_collapsed = false;
        self.tags_section_open = true;
        self.armed_tag_delete = None;
        self.begin_draft(DraftTarget::NewTag, String::new(), window, cx);
    }

    /// Enter in a tag's name field (`Some(id)`: a rename, `None`: a new tag in the next palette
    /// colour): refused (red border) when empty or another tag has it.
    pub(super) fn commit_tag_draft(
        &mut self,
        renaming: Option<i64>,
        name: &str,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let lowered = name.to_lowercase();
        let taken = self.tags.iter().any(|tag| Some(tag.id) != renaming && tag.name.to_lowercase() == lowered);
        let saved = !name.is_empty()
            && !taken
            && match renaming {
                Some(id) => self.store.rename_tag(id, name).map(|_| ()),
                None => self.store.create_tag(name, next_tag_color(&self.tags)).map(|_| ()),
            }
            .map_err(|error| eprintln!("cast: could not save the tag: {error}"))
            .is_ok();
        if !saved {
            if let Some(draft) = &mut self.notebook_draft {
                draft.invalid = true;
            }
            return cx.notify();
        }
        self.notebook_draft = None;
        self.reload_tags();
        window.focus(&self.focus, cx);
        cx.notify();
    }

    pub(super) fn reload_tags(&mut self) {
        self.invalidate_counts();
        match self.store.list_tags() {
            Ok(tags) => self.tags = tags,
            Err(error) => eprintln!("cast: could not read the tags: {error}"),
        }
    }

    pub(super) fn set_tag_colour(&mut self, id: i64, color: u8, cx: &mut Context<Self>) {
        self.close_popovers();
        match self.store.set_tag_color(id, color) {
            Ok(_) => {
                if let Some(tag) = self.tags.iter_mut().find(|tag| tag.id == id) {
                    tag.color = color;
                }
            }
            Err(error) => eprintln!("cast: could not recolour the tag: {error}"),
        }
        cx.notify();
    }

    /// The trash button: the first press asks, the second deletes.
    pub(super) fn press_delete_tag(&mut self, id: i64, cx: &mut Context<Self>) {
        if self.armed_tag_delete != Some(id) {
            self.armed_tag_delete = Some(id);
            return cx.notify();
        }
        self.armed_tag_delete = None;
        if let Err(error) = self.store.delete_tag(id) {
            eprintln!("cast: could not delete the tag: {error}");
            return cx.notify();
        }
        self.tags.retain(|tag| tag.id != id);
        self.invalidate_counts();
        for note in &mut self.notes {
            note.stored.tag_ids.retain(|&other| other != id);
        }
        if self.filter == NotesFilter::Tag(id) {
            self.set_filter(NotesFilter::All, cx);
        } else {
            self.reselect(cx);
        }
    }

    /// The palette under a tag's dot.
    pub(super) fn render_tag_colour_popover(&self, id: i64, current: u8, cx: &mut Context<Self>) -> impl IntoElement {
        self.render_colour_popover(current, move |this, color, cx| this.set_tag_colour(id, color, cx), cx)
    }

    /// The palette popover; `pick` gets the chosen colour's index.
    pub(super) fn render_colour_popover(
        &self,
        current: u8,
        pick: impl Fn(&mut Self, u8, &mut Context<Self>) + Clone + 'static,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = &self.theme;
        let cells = (0..TAG_COLORS.len()).map(|index| {
            let color = index as u8;
            let pick = pick.clone();
            div()
                .id(SharedString::from(format!("tag-colour-{index}")))
                .flex()
                .items_center()
                .justify_center()
                .size(px(CELL))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|cell| cell.bg(theme.row_selected_bg))
                .when(color == current, |cell| cell.bg(theme.row_selected_bg).border_1().border_color(theme.accent))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, _, cx| pick(this, color, cx)))
                .child(tag_dot(tag_color(color), 16.))
        });
        let title = div()
            .px(px(6.))
            .pt(px(2.))
            .pb(px(4.))
            .text_size(theme.text_small())
            .text_color(theme.text_muted)
            .child(self.strings().tag_colour);
        let grid = div().flex().flex_wrap().w(px(CELL * COLUMNS as f32)).children(cells);
        self.render_popover(CELL * COLUMNS as f32 + 8., [div().child(title).child(grid)], cx)
    }
}
