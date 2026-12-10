//! The editor pane's toolbar: back and forward through the notes opened on
//! the left, the open note's date in the middle, and on the right its pin and
//! trash buttons and a new note.

use gpui::{AnyElement, Context, MouseButton, SharedString, Window, div, prelude::*, px, svg};

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::note_text_summary::full_date;
use super::note_list_pane::LIGHTS_CLEARANCE;
use super::notes_icons::{ARROW_LEFT, ARROW_RIGHT, COLLAPSE, EXPAND, PIN};
use super::notes_window_chrome::{render_toolbar_strip, toolbar_button};
use crate::command_icons::{COMPOSE, TRASH};
use crate::text_tooltip::TextTooltip;

impl NotesWindow {
    /// The toolbar's list button and ⌘\: the editor alone, or the list (and navigation) back. Kept for next time.
    pub(super) fn toggle_list(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close_popovers();
        self.list_collapsed = !self.list_collapsed;
        // The keys were in the list or its search, which are gone: the note takes them.
        if self.list_collapsed && self.selected_id().is_some() {
            self.focus_editor(window, cx);
        }
        cx.notify();
    }

    /// `has_note`: a note is open (so it can be trashed).
    pub(super) fn render_editor_toolbar(&self, has_note: bool, cx: &mut Context<Self>) -> AnyElement {
        let (theme, strings) = (&self.theme, self.strings());
        let in_trash = self.filter == NotesFilter::Trash;
        // Hides the list and the navigation (the editor alone), or brings them back.
        let list_label = if self.list_collapsed { strings.show_list_tooltip } else { strings.hide_list_tooltip };
        let toggle_list = toolbar_button(
            "toggle-note-list",
            if self.list_collapsed { COLLAPSE } else { EXPAND },
            TextTooltip::new(list_label, Some("⌘\\".into()), theme),
            theme,
            cx.listener(|this, _, window, cx| this.toggle_list(window, cx)),
        );
        let history = div()
            .flex()
            .items_center()
            .gap(px(2.))
            .child(toggle_list)
            .child(self.history_button("history-back", ARROW_LEFT, true, cx))
            .child(self.history_button("history-forward", ARROW_RIGHT, false, cx));
        // In the Trash the banner has the buttons (restore, delete for good).
        let actions = div()
            .flex()
            .items_center()
            .gap(px(4.))
            .when(has_note, |actions| actions.child(self.render_mode_control(cx)))
            .when(has_note && !in_trash, |actions| actions.child(self.pin_button(cx)))
            .when(has_note && !in_trash, |actions| {
                actions.child(toolbar_button(
                    "delete-note",
                    TRASH,
                    TextTooltip::new(strings.delete_tooltip, Some("⌘⌫".into()), theme),
                    theme,
                    cx.listener(|this, _, window, cx| this.delete_selected(window, cx)),
                ))
            })
            .when(!in_trash, |actions| {
                actions.child(toolbar_button(
                    "new-note",
                    COMPOSE,
                    TextTooltip::new(strings.new_note_tooltip, Some("⌘N".into()), theme),
                    theme,
                    cx.listener(|this, _, window, cx| this.new_note(window, cx)),
                ))
            });
        let updated_at = self.selected_id().and_then(|id| self.note(id)).map(|note| note.stored.updated_at);
        let date = div()
            .flex_1()
            .min_w_0()
            .px(px(12.))
            .text_center()
            .truncate()
            .text_size(theme.text_small())
            .text_color(theme.text_muted)
            .when_some(updated_at.filter(|_| has_note), |date, at| {
                date.child(SharedString::from(full_date(at, strings)))
            });
        // Alone in the window, the toolbar starts past the traffic lights.
        let left = if self.list_collapsed { LIGHTS_CLEARANCE } else { 14. };
        render_toolbar_strip().pl(px(left)).pr(px(14.)).child(history).child(date).child(actions).into_any_element()
    }

    /// ⌘⇧P: lit with the accent while the open note is pinned.
    fn pin_button(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let pinned = self.selected_id().and_then(|id| self.note(id)).is_some_and(|note| note.stored.pinned);
        let label = if pinned { strings.unpin_tooltip } else { strings.pin_tooltip };
        let tooltip = TextTooltip::new(label, Some("⌘⇧P".into()), theme);
        div()
            .id("pin-note")
            .p(px(6.))
            .rounded(px(6.))
            .cursor_pointer()
            .hover(|button| button.bg(theme.row_selected_bg))
            .when(pinned, |button| button.bg(theme.row_selected_bg))
            // Not the toolbar's window move.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .on_click(cx.listener(|this, _, _, cx| this.toggle_pin(cx)))
            .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            .child(svg().data(PIN).size(px(18.)).text_color(if pinned { theme.accent } else { theme.text_muted }))
    }

    /// ← or →, greyed (and dead) when there is no note that way.
    fn history_button(
        &self,
        id: &'static str,
        glyph: &'static [u8],
        back: bool,
        cx: &mut Context<Self>,
    ) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let enabled = if back { self.history.can_go_back() } else { self.history.can_go_forward() };
        let (label, keys) = if back { (strings.back_tooltip, "⌘[") } else { (strings.forward_tooltip, "⌘]") };
        let tooltip = TextTooltip::new(label, Some(keys.into()), theme);
        div()
            .id(id)
            .p(px(6.))
            .rounded(px(6.))
            // Not the toolbar's window move.
            .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
            .child(svg().data(glyph).size(px(18.)).text_color(theme.text_muted))
            .when(enabled, |button| {
                button
                    .cursor_pointer()
                    .hover(|button| button.bg(theme.row_selected_bg))
                    .on_click(cx.listener(move |this, _, _, cx| this.step_history(back, cx)))
                    .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
            })
            .when(!enabled, |button| button.opacity(0.35))
    }
}
