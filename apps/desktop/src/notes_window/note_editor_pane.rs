//! The notes window's right pane: a toolbar with delete and new-note
//! buttons, then the open note, its date centred above its text.

use gpui::{ClickEvent, Context, MouseButton, SharedString, Window, div, prelude::*, px, relative, rgb_to_hsla, svg};
use gpui_ce_elements::editable_text::text_area;

use super::note_text_summary::full_date;
use super::{NotesWindow, render_toolbar_strip};
use crate::command_icons::{COMPOSE, TRASH};
use crate::launcher_theme::LauncherTheme;
use crate::text_tooltip::TextTooltip;

impl NotesWindow {
    pub(super) fn render_editor_pane(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let open = self.open_note.as_ref().and_then(|open| Some((open, self.note(open.id)?)));
        let mut selection = rgb_to_hsla(theme.accent);
        selection.alpha = 0.3;

        let toolbar = render_toolbar_strip()
            .justify_end()
            .gap(px(4.))
            .px(px(14.))
            .when(open.is_some(), |toolbar| {
                toolbar.child(toolbar_button(
                    "delete-note",
                    TRASH,
                    TextTooltip::new(strings.delete_tooltip, None, theme),
                    theme,
                    cx.listener(|this, _, window, cx| this.delete_selected(window, cx)),
                ))
            })
            .child(toolbar_button(
                "new-note",
                COMPOSE,
                TextTooltip::new(strings.new_note_tooltip, Some("⌘N".into()), theme),
                theme,
                cx.listener(|this, _, window, cx| this.new_note(window, cx)),
            ));

        let body = match open {
            Some((open, note)) => div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .child(
                    div()
                        .flex_none()
                        .pb(px(12.))
                        .text_center()
                        .text_size(theme.text_small())
                        .text_color(theme.text_muted)
                        .child(SharedString::from(full_date(note.updated_at, strings))),
                )
                .child(
                    text_area(("note-text", open.id as u64))
                        .state(open.input.downgrade())
                        .placeholder(strings.editor_placeholder)
                        .placeholder_color(theme.text_muted)
                        .caret_color(rgb_to_hsla(theme.accent))
                        .selection_color(selection)
                        .flex_1()
                        .min_h_0()
                        .px(px(32.))
                        .pb(px(24.))
                        .whitespace_normal()
                        .overflow_y_scroll()
                        .text_size(theme.text_body() + px(1.))
                        .line_height(relative(1.5)),
                )
                .into_any_element(),
            None => div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.text_muted)
                .child(if self.notes.is_empty() { strings.no_notes } else { strings.no_results })
                .into_any_element(),
        };

        div().flex_1().min_w_0().h_full().flex().flex_col().child(toolbar).child(body)
    }
}

fn toolbar_button(
    id: &'static str,
    glyph: &'static [u8],
    tooltip: TextTooltip,
    theme: &LauncherTheme,
    on_click: impl Fn(&ClickEvent, &mut Window, &mut gpui::App) + 'static,
) -> impl IntoElement {
    div()
        .id(id)
        .p(px(6.))
        .rounded(px(6.))
        .cursor_pointer()
        .hover(|button| button.bg(theme.row_selected_bg))
        // Not the toolbar's window move.
        .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
        .on_click(on_click)
        .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
        .child(svg().data(glyph).size(px(18.)).text_color(theme.text_muted))
}
