//! The find bar over the note's text (⌘F, see `note_find`): a line with the words and how many there are,
//! and under it, when asked for, what to put in their place. Part of the page: hairlines, no boxes.

use gpui::{AnyElement, Context, Div, Entity, SharedString, Window, div, prelude::*, px, rgb_to_hsla, svg};
use gpui_ce_elements::editable_text::{EditableTextState, text_input};

use super::NotesWindow;
use super::notes_icons::{CHEVRON_DOWN, CHEVRON_UP, CLOSE, REPLACE};
use super::notes_window_keys::FIND_KEY_CONTEXT;
use crate::search_bar::SEARCH_ICON_SVG;
use crate::text_tooltip::TextTooltip;

/// The note's side padding, and what a button's own padding takes of it on the right.
const SIDE: f32 = 32.;
const BUTTON_PADDING: f32 = 5.;

impl NotesWindow {
    pub(super) fn render_find_bar(&self, cx: &mut Context<Self>) -> Option<AnyElement> {
        let find = self.find.as_ref().filter(|_| self.editor_mode.shows_text() && self.open_note.is_some())?;
        let (theme, strings) = (&self.theme, self.strings());
        let searching = !find.query.read(cx).as_str().is_empty();
        let count = match (self.current_match(cx), find.matches.len()) {
            (_, 0) => strings.no_results.to_owned(),
            (Some(index), total) => format!("{}/{total}", index + 1),
            (None, total) => total.to_string(),
        };
        let count = div()
            .flex_none()
            .mr(px(6.))
            .text_size(theme.text_small())
            .text_color(theme.text_muted)
            .children(searching.then(|| SharedString::from(count)));
        let found = !find.matches.is_empty();

        let query = self
            .find_line(SEARCH_ICON_SVG, "find-in-note", &find.query, strings.find_placeholder)
            .child(count)
            .child(self.find_button("find-previous", CHEVRON_UP, strings.find_previous, "⇧↩", false, cx, |this, _, cx| {
                this.step_find(true, cx)
            }))
            .child(self.find_button("find-next", CHEVRON_DOWN, strings.find_next, "↩", false, cx, |this, _, cx| {
                this.step_find(false, cx)
            }))
            .child(self.find_button(
                "toggle-replace",
                REPLACE,
                strings.replace_one,
                "⌥⌘F",
                find.replacing,
                cx,
                |this, window, cx| this.toggle_replace(window, cx),
            ))
            .child(self.find_button("close-find", CLOSE, strings.close_find, "Esc", false, cx, |this, window, cx| {
                this.close_find(window, cx);
            }));
        let replacement = find.replacing.then(|| {
            let line = self
                .find_line(REPLACE, "replace-in-note", &find.replacement, strings.replace_placeholder)
                .child(self.replace_button("replace-one", strings.replace_one, found, cx, Self::replace_match))
                .child(self.replace_button("replace-all", strings.replace_all, found, cx, Self::replace_all_matches));
            div().border_t_1().border_color(theme.panel_border).child(line)
        });
        let bar = div()
            .key_context(FIND_KEY_CONTEXT)
            .flex_none()
            .ml(px(SIDE))
            .mr(px(SIDE))
            .mb(px(12.))
            .flex()
            .flex_col()
            .border_t_1()
            .border_b_1()
            .border_color(theme.panel_border)
            .child(query)
            .children(replacement);
        Some(bar.into_any_element())
    }

    /// A line of the bar: its glyph and its field, the rest is added after.
    fn find_line(
        &self,
        glyph: &'static [u8],
        id: &'static str,
        state: &Entity<EditableTextState>,
        placeholder: &'static str,
    ) -> Div {
        let theme = &self.theme;
        div()
            .h(px(36.))
            .flex()
            .items_center()
            .gap(px(2.))
            // The last button's glyph or word ends where the text does.
            .mr(px(-BUTTON_PADDING))
            .child(svg().data(glyph).flex_none().mr(px(8.)).size(px(14.)).text_color(theme.text_muted))
            .child(
                text_input(id)
                    .state(state.downgrade())
                    .placeholder(placeholder)
                    .placeholder_color(theme.text_muted)
                    .caret_color(rgb_to_hsla(theme.accent))
                    .flex_1()
                    .min_w_0()
                    .min_h_auto()
                    .max_h_auto()
                    .whitespace_nowrap()
                    .text_size(theme.text_body()),
            )
    }

    #[allow(clippy::too_many_arguments)]
    fn find_button(
        &self,
        id: &'static str,
        glyph: &'static [u8],
        label: &'static str,
        keys: &'static str,
        active: bool,
        cx: &mut Context<Self>,
        run: impl Fn(&mut Self, &mut Window, &mut Context<Self>) + 'static,
    ) -> impl IntoElement {
        let theme = &self.theme;
        let tooltip = TextTooltip::new(label, Some(keys.into()), theme);
        div()
            .id(id)
            .flex_none()
            .p(px(BUTTON_PADDING))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|button| button.bg(theme.row_selected_bg))
            .on_click(cx.listener(move |this, _, window, cx| run(this, window, cx)))
            .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            .child(svg().data(glyph).size(px(15.)).text_color(if active { theme.accent } else { theme.text_muted }))
    }

    fn replace_button(
        &self,
        id: &'static str,
        label: &'static str,
        enabled: bool,
        cx: &mut Context<Self>,
        run: fn(&mut Self, &mut Context<Self>),
    ) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .id(id)
            .flex_none()
            .ml(px(6.))
            .px(px(BUTTON_PADDING))
            .py(px(3.))
            .rounded(px(6.))
            .text_size(theme.text_small())
            .text_color(if enabled { theme.accent } else { theme.text_muted })
            .child(label)
            .when(!enabled, |button| button.opacity(0.6))
            .when(enabled, |button| {
                button
                    .cursor_pointer()
                    .hover(|button| button.bg(theme.row_selected_bg))
                    .on_click(cx.listener(move |this, _, _, cx| run(this, cx)))
            })
    }
}
