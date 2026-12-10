//! The strip over a trashed note: it says so, and offers Restore and
//! Delete Permanently (which asks first).

use gpui::{AnyElement, Context, MouseButton, SharedString, div, prelude::*, px, svg};

use super::NotesWindow;
use super::notes_icons::RESTORE;
use super::delete_confirm_dialog::DeleteRequest;
use crate::command_icons::TRASH;

impl NotesWindow {
    pub(super) fn render_trash_banner(&self, id: i64, cx: &mut Context<Self>) -> AnyElement {
        let (theme, strings) = (&self.theme, self.strings());
        let button = |key: &'static str, glyph: &'static [u8], label: &'static str, color| {
            div()
                .id(key)
                .flex_none()
                .px(px(8.))
                .py(px(4.))
                .flex()
                .items_center()
                .gap(px(6.))
                .rounded(px(6.))
                .cursor_pointer()
                .text_size(theme.text_small())
                .text_color(color)
                .hover(|button| button.bg(theme.badge_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .child(svg().data(glyph).flex_none().size(px(14.)).text_color(color))
                .child(SharedString::from(label))
        };
        div()
            .flex_none()
            .mx(px(26.))
            .mb(px(10.))
            .px(px(10.))
            .py(px(6.))
            .flex()
            .flex_wrap()
            .items_center()
            .gap(px(8.))
            .rounded(px(8.))
            .bg(theme.row_selected_bg)
            .child(div().flex_1().text_size(theme.text_small()).text_color(theme.text_muted).child(strings.in_trash))
            .child(
                button("trash-restore", RESTORE, strings.restore, theme.text_primary)
                    .on_click(cx.listener(|this, _, window, cx| this.restore_selected(window, cx))),
            )
            .child(
                button("trash-delete-forever", TRASH, strings.delete_permanently, theme.danger).on_click(cx.listener(
                    move |this, _, window, cx| this.ask_to_delete(DeleteRequest::NotePermanently(id), window, cx),
                )),
            )
            .into_any_element()
    }
}
