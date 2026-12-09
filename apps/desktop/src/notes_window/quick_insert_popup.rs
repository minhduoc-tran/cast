//! The "/" menu's card: an icon, the entry's name and its keyword, under the caret.

use gpui::{
    Anchor, Bounds, Context, MouseButton, Pixels, Rgba, SharedString, Window, anchored, deferred, div, point,
    prelude::*, px, svg,
};

use cast_notes::QuickInsert;

use super::NotesWindow;
use super::notes_icons::{
    QI_BULLET, QI_CODE, QI_DATE, QI_DIVIDER, QI_HEADING1, QI_HEADING2, QI_HEADING3, QI_LINK, QI_MERMAID, QI_NUMBERED,
    QI_QUOTE, QI_TABLE, QI_TODO,
};

const POPUP_WIDTH: f32 = 280.;

/// The icon at the left of an entry's row.
fn glyph(entry: QuickInsert) -> &'static [u8] {
    match entry {
        QuickInsert::Heading1 => QI_HEADING1,
        QuickInsert::Heading2 => QI_HEADING2,
        QuickInsert::Heading3 => QI_HEADING3,
        QuickInsert::Bullet => QI_BULLET,
        QuickInsert::Numbered => QI_NUMBERED,
        QuickInsert::Todo => QI_TODO,
        QuickInsert::Code => QI_CODE,
        QuickInsert::Quote => QI_QUOTE,
        QuickInsert::Divider => QI_DIVIDER,
        QuickInsert::Table => QI_TABLE,
        QuickInsert::Mermaid => QI_MERMAID,
        QuickInsert::Link => QI_LINK,
        QuickInsert::Date => QI_DATE,
    }
}

impl NotesWindow {
    /// The menu under the caret (`None` when it is closed, or the caret has not been laid out).
    pub(super) fn render_quick_insert(&self, window: &mut Window, cx: &mut Context<Self>) -> Option<impl IntoElement> {
        if !self.quick_insert_visible(window, cx) {
            return None;
        }
        let (menu, open) = (self.quick_insert.menu.as_ref()?, self.open_note.as_ref()?);
        let caret: Bounds<Pixels> = open.input.update(cx, |input, cx| input.caret_bounds(window, cx))?;
        let (theme, strings) = (&self.theme, self.strings());
        let mut solid: Rgba = theme.panel_bg;
        solid.alpha = 1.;
        let rows: Vec<_> = menu
            .entries
            .iter()
            .enumerate()
            .map(|(index, &entry)| {
                div()
                    .id(("quick-insert", index))
                    .px(px(8.))
                    .py(px(5.))
                    .flex()
                    .items_center()
                    .gap(px(10.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    .when(index == menu.highlight, |row| row.bg(theme.row_selected_bg))
                    .hover(|row| row.bg(theme.row_selected_bg))
                    .on_mouse_down(
                        MouseButton::Left,
                        cx.listener(move |this, _, window, cx| {
                            this.insert_quick_entry(index, window, cx);
                            cx.stop_propagation();
                        }),
                    )
                    .child(
                        div()
                            .w(px(26.))
                            .flex_none()
                            .flex()
                            .justify_center()
                            .child(svg().data(glyph(entry)).flex_none().size(px(16.)).text_color(theme.accent)),
                    )
                    .child(div().flex_1().child(SharedString::from(strings.quick_insert_names[entry as usize])))
                    .child(
                        div()
                            .text_size(theme.text_small())
                            .text_color(theme.text_muted)
                            .child(SharedString::from(format!("/{}", entry.keywords()[0]))),
                    )
            })
            .collect();
        let card = div()
            .w(px(POPUP_WIDTH))
            .p(px(4.))
            .flex()
            .flex_col()
            .rounded_lg()
            .border_1()
            .border_color(theme.panel_border)
            .bg(solid)
            .shadow_lg()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .children(rows);
        let below = point(caret.origin.x, caret.origin.y + caret.size.height + px(4.));
        Some(deferred(anchored().anchor(Anchor::TopLeft).position(below).snap_to_window().child(card)).priority(2))
    }
}
