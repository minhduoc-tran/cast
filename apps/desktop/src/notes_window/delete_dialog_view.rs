//! The delete question drawn over the notes window: a dimmed backdrop that swallows the pointer, a card with the
//! question and its detail, then Cancel and the red delete button side by side. Return and Esc answer it (bound in
//! its own key context, so they win over the window's).

use gpui::{AnyElement, Context, FontWeight, MouseButton, SharedString, Window, div, hsla, prelude::*, px, rgb_to_hsla};

use super::NotesWindow;
use super::notes_window_chrome::editor_color;
use super::notes_window_keys::{CancelDelete, ConfirmDelete, DELETE_DIALOG_KEY_CONTEXT};

const CARD_WIDTH: f32 = 360.;

impl NotesWindow {
    pub(super) fn render_delete_dialog(&self, _window: &mut Window, cx: &mut Context<Self>) -> Option<AnyElement> {
        let dialog = self.delete_dialog.as_ref()?;
        let (theme, strings) = (&self.theme, self.strings());
        let button = |id: &'static str, label: &'static str| {
            div()
                .id(id)
                .flex_none()
                .min_w(px(96.))
                .h(px(30.))
                .px(px(14.))
                .flex()
                .items_center()
                .justify_center()
                .rounded(px(7.))
                .cursor_pointer()
                .font_weight(FontWeight::MEDIUM)
                .child(SharedString::from(label))
        };
        let cancel = button("delete-dialog-cancel", strings.cancel_button)
            .bg(theme.badge_bg)
            .hover(|button| button.bg(theme.row_selected_bg))
            .on_click(cx.listener(|this, _, window, cx| this.answer_delete_dialog(false, window, cx)));
        let danger = rgb_to_hsla(theme.danger);
        let mut danger_hover = danger;
        danger_hover.alpha *= 0.85;
        let confirm = button("delete-dialog-confirm", dialog.confirm)
            .bg(danger)
            .text_color(gpui::white())
            .hover(move |button| button.bg(danger_hover))
            .on_click(cx.listener(|this, _, window, cx| this.answer_delete_dialog(true, window, cx)));

        let card = div()
            .id("delete-dialog")
            .key_context(DELETE_DIALOG_KEY_CONTEXT)
            .track_focus(&self.delete_dialog_focus)
            .on_action(cx.listener(|this, _: &ConfirmDelete, window, cx| this.answer_delete_dialog(true, window, cx)))
            .on_action(cx.listener(|this, _: &CancelDelete, window, cx| this.answer_delete_dialog(false, window, cx)))
            .w(px(CARD_WIDTH))
            .p(px(20.))
            .flex()
            .flex_col()
            .gap(px(8.))
            .rounded(px(12.))
            .border_1()
            .border_color(theme.panel_border)
            .bg(editor_color(theme))
            .shadow_lg()
            .child(div().font_weight(FontWeight::SEMIBOLD).child(SharedString::from(dialog.message.clone())))
            .child(
                div()
                    .text_size(theme.text_small())
                    .text_color(theme.text_muted)
                    .child(SharedString::from(dialog.detail.clone())),
            )
            .child(div().mt(px(10.)).flex().justify_end().gap(px(8.)).child(cancel).child(confirm));

        let backdrop = div()
            .id("delete-dialog-backdrop")
            .absolute()
            .inset_0()
            .flex()
            .items_center()
            .justify_center()
            .bg(hsla(0., 0., 0., if theme.is_dark { 0.45 } else { 0.25 }))
            .occlude()
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(card);
        Some(backdrop.into_any_element())
    }
}
