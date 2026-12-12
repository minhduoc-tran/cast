//! The editor header's notebook button (glyph, name, ▾) and the list under
//! it to move the open note to another notebook or the Inbox; the floating
//! card and row the sidebar's lists (icons, move a notebook) share.

use gpui::{Anchor, Context, MouseButton, Rgba, SharedString, Stateful, anchored, deferred, div, prelude::*, px, svg};

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::notebook_icon_set::glyph;
use super::notebook_tree::flatten_all;
use super::notes_popover::NotesPopover;
use super::notes_icons::{CHEVRON_DOWN, INBOX, NOTEBOOK};
use crate::text_tooltip::TextTooltip;

pub(super) const POPOVER_WIDTH: f32 = 200.;
/// A step of indent for a sub-notebook in a list.
const INDENT: f32 = 14.;

impl NotesWindow {
    /// `current` is the open note's notebook.
    pub(super) fn render_notebook_picker(&self, current: Option<i64>, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let current_name = current
            .and_then(|id| self.notebooks.iter().find(|notebook| notebook.id == id))
            .map_or(strings.inbox, |notebook| notebook.name.as_str());
        let tooltip = TextTooltip::new(strings.move_to_notebook_tooltip, Some("⌘⇧M".into()), theme);
        // A note in the Trash stays where it was.
        let enabled = self.filter != NotesFilter::Trash;
        let open = self.popover == Some(NotesPopover::NotebookPicker);

        let button = div()
            .id("notebook-picker")
            .max_w(px(POPOVER_WIDTH))
            .px(px(6.))
            .py(px(3.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(6.))
            .text_size(theme.text_small())
            .text_color(theme.text_muted)
            .when(open, |button| button.bg(theme.row_selected_bg))
            .when(enabled, |button| {
                button
                    .cursor_pointer()
                    .hover(|button| button.bg(theme.row_selected_bg))
                    .on_click(cx.listener(|this, _, _, cx| this.toggle_picker(cx)))
                    .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            })
            .child(
                svg()
                    .data(current.map_or(INBOX, |id| self.notebook_glyph(id)))
                    .flex_none()
                    .size(px(14.))
                    .text_color(theme.text_muted),
            )
            .child(div().min_w_0().truncate().child(SharedString::from(current_name.to_owned())))
            .child(svg().data(CHEVRON_DOWN).flex_none().size(px(12.)).text_color(theme.text_muted));

        // The popover opens below the button (the anchor is where it would
        // have been laid out: after the button, in the column).
        div().flex().flex_col().child(button).when(open, |column| {
            let inbox = self.picker_row("pick-inbox", INBOX, 0, strings.inbox, current.is_none(), true);
            let mut rows = vec![inbox.on_click(cx.listener(|this, _, _, cx| this.move_open_note(None, cx)))];
            for row in flatten_all(&self.notebooks) {
                let Some(notebook) = self.notebooks.iter().find(|notebook| notebook.id == row.id) else {
                    continue;
                };
                let id = notebook.id;
                let picked = self.picker_row(
                    format!("pick-{id}"),
                    glyph(notebook.icon.as_deref()),
                    row.depth,
                    &notebook.name,
                    current == Some(id),
                    true,
                );
                rows.push(picked.on_click(cx.listener(move |this, _, _, cx| this.move_open_note(Some(id), cx))));
            }
            column.child(self.render_popover(POPOVER_WIDTH, rows, cx))
        })
    }

    /// The glyph of notebook `id`.
    pub(super) fn notebook_glyph(&self, id: i64) -> &'static [u8] {
        self.notebooks.iter().find(|notebook| notebook.id == id).map_or(NOTEBOOK, |n| glyph(n.icon.as_deref()))
    }

    /// An opaque card floating below where it is placed; a press outside closes it.
    pub(super) fn render_popover(
        &self,
        width: f32,
        content: impl IntoIterator<Item = impl IntoElement>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = &self.theme;
        let mut solid: Rgba = theme.panel_bg;
        solid.alpha = 1.;
        let popover = div()
            .id("notes-popover")
            .w(px(width))
            .max_h(px(280.))
            // A long list scrolls instead of being cut off at the bottom.
            .overflow_y_scroll()
            // The wheel over it scrolls only it, not the text or list behind.
            .occlude()
            .p(px(4.))
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(theme.panel_border)
            // Opaque: it floats over the text.
            .bg(solid)
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_mouse_down_out(cx.listener(|this, _, window, cx| this.dismiss_popovers(window, cx)))
            .children(content);
        deferred(anchored().anchor(Anchor::TopLeft).snap_to_window().child(popover)).priority(1)
    }

    /// A row of a notebook list, `depth` steps in; `enabled: false` greys it (the caller adds the click).
    pub(super) fn picker_row(
        &self,
        id: impl Into<SharedString>,
        glyph: &'static [u8],
        depth: usize,
        name: &str,
        is_current: bool,
        enabled: bool,
    ) -> Stateful<gpui::Div> {
        let theme = &self.theme;
        div()
            .id(id.into())
            .pl(px(8. + INDENT * depth as f32))
            .pr(px(8.))
            .py(px(5.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(5.))
            .when(enabled, |row| row.cursor_pointer().hover(|row| row.bg(theme.row_selected_bg)))
            .when(!enabled, |row| row.opacity(0.4))
            .child(svg().data(glyph).flex_none().size(px(14.)).text_color(theme.text_muted))
            .child(div().flex_1().min_w_0().truncate().child(SharedString::from(name.to_owned())))
            .when(is_current, |row| row.child(div().flex_none().text_color(theme.accent).child("✓")))
    }
}
