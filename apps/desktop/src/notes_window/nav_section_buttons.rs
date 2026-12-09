//! The small glyph buttons of the sidebar's Status and Tags sections: those in a section's header
//! and those a row shows under the pointer.

use gpui::{AnyElement, ClickEvent, MouseButton, Stateful, Window, div, prelude::*, px, svg};

use super::NotesWindow;
use crate::text_tooltip::TextTooltip;

impl NotesWindow {
    /// A small glyph button of a section header; `lit` marks a toggle that is on.
    pub(super) fn header_button(
        &self,
        id: &'static str,
        glyph: &'static [u8],
        tip: &'static str,
        lit: bool,
        on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
    ) -> AnyElement {
        let theme = &self.theme;
        let tooltip = TextTooltip::new(tip, None, theme);
        div()
            .id(id)
            .flex_none()
            .p(px(4.))
            .rounded(px(5.))
            .cursor_pointer()
            .when(lit, |button| button.bg(theme.row_selected_bg))
            .hover(|button| button.bg(theme.badge_bg))
            .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            // Not the header's fold.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(on_click)
            .child(svg().data(glyph).size(px(14.)).text_color(theme.text_muted))
            .into_any_element()
    }

    /// A button shown on a row under the pointer (pencil, trash, eye).
    pub(super) fn row_hover_button(
        &self,
        key: &'static str,
        id: i64,
        glyph: &'static [u8],
        tip: &'static str,
        danger: bool,
    ) -> Stateful<gpui::Div> {
        let theme = &self.theme;
        let tooltip = TextTooltip::new(tip, None, theme);
        div()
            .id((key, id as u64))
            .flex_none()
            .p(px(3.))
            .rounded(px(4.))
            .cursor_pointer()
            .hover(|button| button.bg(theme.badge_bg))
            .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(svg().data(glyph).size(px(14.)).text_color(if danger { theme.danger } else { theme.text_muted }))
    }
}
