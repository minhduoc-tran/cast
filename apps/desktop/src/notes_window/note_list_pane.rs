//! The notes window's middle column: a strip with the sidebar toggle, the
//! list's header (see `note_list_header`), the search field, then the notes. The open
//! note's row is filled with the accent while the list has the keys, grey
//! otherwise.

use std::rc::Rc;

use gpui::{Context, Pixels, Window, div, prelude::*, px, rgb_to_hsla, svg, uniform_list};
use gpui_ce_elements::editable_text::text_input;

use super::notes_icons::SIDEBAR;
use super::notes_window_chrome::{editor_color, render_toolbar_strip, toolbar_button};
use super::NotesWindow;
use crate::search_bar::SEARCH_ICON_SVG;
use crate::text_tooltip::TextTooltip;

/// The list's share of the window's width, between these bounds.
const LIST_SHARE: f32 = 0.28;
const LIST_WIDTH: (f32, f32) = (240., 380.);
/// The strip's left padding: past the traffic lights when the nav column
/// (which holds them) is hidden.
const LIGHTS_CLEARANCE: f32 = 92.;

fn list_width(window: &Window) -> Pixels {
    px((f32::from(window.viewport_size().width) * LIST_SHARE).clamp(LIST_WIDTH.0, LIST_WIDTH.1))
}

impl NotesWindow {
    pub(super) fn render_list_pane(&self, window: &Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let visible = self.visible_notes();
        let empty_text = if self.notes.is_empty() { strings.no_notes } else { strings.no_results };

        let toolbar = render_toolbar_strip().pl(px(if self.nav_collapsed { LIGHTS_CLEARANCE } else { 14. })).child(
            toolbar_button(
                "toggle-sidebar",
                SIDEBAR,
                TextTooltip::new(strings.toggle_sidebar_tooltip, Some("⌘⇧L".into()), theme),
                theme,
                cx.listener(|this, _, _, cx| this.toggle_nav(cx)),
            ),
        );

        let header = self.render_list_header(visible.len(), cx);

        let search_field = div()
            .flex_none()
            .mx(px(12.))
            .mb(px(10.))
            .h(px(30.))
            .px(px(9.))
            .flex()
            .items_center()
            .gap(px(6.))
            .rounded(px(8.))
            // A long search scrolls inside the field, not past it.
            .overflow_hidden()
            .bg(theme.row_selected_bg)
            .child(svg().data(SEARCH_ICON_SVG).flex_none().size(px(14.)).text_color(theme.text_muted))
            .child(
                text_input("notes-search")
                    .state(self.search_input.downgrade())
                    .placeholder(strings.search_placeholder)
                    .placeholder_color(theme.text_muted)
                    .caret_color(rgb_to_hsla(theme.accent))
                    .flex_1()
                    .min_w_0()
                    .min_h_auto()
                    .max_h_auto()
                    .whitespace_nowrap()
                    .text_size(theme.text_body()),
            );

        let list = if visible.is_empty() {
            div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.text_muted)
                .child(empty_text)
                .into_any_element()
        } else {
            // Only the rows in view are built (see `render_note_rows`).
            let ids: Rc<Vec<i64>> = Rc::new(visible.iter().map(|note| note.stored.id).collect());
            let count = ids.len();
            let rows = uniform_list(
                "notes-list",
                count,
                cx.processor(move |this, range, window: &mut Window, cx| {
                    this.render_note_rows(&ids, range, window, cx)
                }),
            )
            .track_scroll(&self.list_scroll)
            .size_full();
            div().flex_1().min_h_0().px(px(10.)).pb(px(10.)).child(rows).into_any_element()
        };

        div()
            .flex_none()
            .w(list_width(window))
            .h_full()
            .flex()
            .flex_col()
            .bg(editor_color(theme))
            .child(toolbar)
            .child(header)
            .child(search_field)
            .child(list)
    }
}
