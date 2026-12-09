//! The note list's header: what the list shows (its glyph, name and count)
//! and one button: a new note, or in the Trash, Empty Trash.

use gpui::{AnyElement, Context, FontWeight, MouseButton, SharedString, div, prelude::*, px, svg};

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::notes_window_chrome::toolbar_button;
use super::trash_actions::TrashArm;
use crate::command_icons::COMPOSE;
use crate::text_tooltip::TextTooltip;

impl NotesWindow {
    /// `shown` is how many notes the list holds.
    pub(super) fn render_list_header(&self, shown: usize, cx: &mut Context<Self>) -> AnyElement {
        let (theme, strings) = (&self.theme, self.strings());
        let in_trash = self.filter == NotesFilter::Trash;
        let button = if in_trash {
            self.empty_trash_button(cx).into_any_element()
        } else {
            toolbar_button(
                "list-new-note",
                COMPOSE,
                TextTooltip::new(strings.new_note_tooltip, Some("⌘N".into()), theme),
                theme,
                cx.listener(|this, _, window, cx| this.new_note(window, cx)),
            )
            .into_any_element()
        };
        div()
            .flex_none()
            .pl(px(20.))
            .pr(px(14.))
            .pb(px(6.))
            .h(px(36.))
            .flex()
            .items_center()
            .gap(px(8.))
            .child(svg().data(self.filter_glyph()).flex_none().size(px(18.)).text_color(theme.text_muted))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .truncate()
                    .text_size(theme.text_large())
                    .font_weight(FontWeight::BOLD)
                    .child(SharedString::from(self.filter_title())),
            )
            .child(
                div()
                    .flex_none()
                    .text_size(theme.text_small())
                    .text_color(theme.text_muted)
                    .child(SharedString::from(strings.count(shown))),
            )
            .child(button)
            .into_any_element()
    }

    /// Hidden while the Trash is empty; the second press empties it.
    fn empty_trash_button(&self, cx: &mut Context<Self>) -> gpui::Div {
        let (theme, strings) = (&self.theme, self.strings());
        let trashed = self.nav_counts().trash;
        if trashed == 0 {
            return div();
        }
        let armed = self.trash_arm == Some(TrashArm::EmptyTrash);
        let label = if armed {
            strings.confirm_empty_trash.replace("{}", &trashed.to_string())
        } else {
            strings.empty_trash.to_owned()
        };
        div().flex_none().child(
            div()
                .id("empty-trash")
                .px(px(8.))
                .py(px(4.))
                .rounded(px(6.))
                .cursor_pointer()
                .text_size(theme.text_small())
                .text_color(theme.danger)
                .hover(|button| button.bg(theme.row_selected_bg))
                .when(armed, |button| button.bg(theme.row_selected_bg))
                .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                .on_click(cx.listener(|this, _, _, cx| this.press_empty_trash(cx)))
                .child(SharedString::from(label)),
        )
    }
}
