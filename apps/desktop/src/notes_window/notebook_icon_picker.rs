//! The list under a notebook's icon: a grid of the built-in icons, scrolling past `VISIBLE_ROWS`. The notebook being named has one too, so a
//! new notebook gets its icon before Enter.

use gpui::{Context, MouseButton, SharedString, div, prelude::*, px, svg};

use super::NotesWindow;
use super::notebook_icon_set::{DEFAULT_KEY, ICONS};

const COLUMNS: usize = 9;
const CELL: f32 = 28.;
/// Rows shown at once; the rest scroll (half a row peeks out to say so).
const VISIBLE_ROWS: f32 = 7.5;

impl NotesWindow {
    /// The popover for notebook `id` (`None`: the one being named), whose icon is `current` (its key).
    pub(super) fn render_icon_picker(
        &self,
        id: Option<i64>,
        current: Option<&str>,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let theme = &self.theme;
        let current = current.unwrap_or(DEFAULT_KEY);
        let cells = ICONS.iter().map(|(key, glyph)| {
            let key: &'static str = key;
            div()
                .id(SharedString::from(format!("icon-{key}")))
                .flex()
                .items_center()
                .justify_center()
                .size(px(CELL))
                .rounded(px(5.))
                .cursor_pointer()
                .hover(|cell| cell.bg(theme.row_selected_bg))
                .when(key == current, |cell| cell.bg(theme.row_selected_bg).border_1().border_color(theme.accent))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(move |this, _, window, cx| this.pick_icon(id, key, window, cx)))
                .child(svg().data(glyph).size(px(16.)).text_color(theme.text_primary))
        });
        let grid = div()
            .id("icon-grid")
            .flex()
            .flex_wrap()
            .w(px(CELL * COLUMNS as f32))
            .max_h(px(CELL * VISIBLE_ROWS))
            .overflow_y_scroll()
            .children(cells);
        let title = div()
            .px(px(6.))
            .pt(px(2.))
            .pb(px(4.))
            .text_size(theme.text_small())
            .text_color(theme.text_muted)
            .child(self.strings().choose_icon);
        // In a box of its own under the row: anchored on the row itself, it would cover the name being typed.
        div().child(self.render_popover(CELL * COLUMNS as f32 + 8., [div().child(title).child(grid)], cx))
    }
}
