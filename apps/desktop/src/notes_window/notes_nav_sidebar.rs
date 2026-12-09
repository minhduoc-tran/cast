//! The notes window's left column: All Notes, then the Notebooks (the
//! Inbox first, then the tree, see `notebook_tree_rows`), each with how many
//! notes it holds, and the Trash at the bottom.


use gpui::{Context, FontWeight, MouseButton, SharedString, Stateful, div, prelude::*, px, rgb_to_hsla, svg};
use gpui_ce_elements::editable_text::text_input;

use super::NotesWindow;
use super::note_filter::NotesFilter;
use super::notebook_editing::DraftTarget;
use super::notes_icons::{ALL_NOTES, INBOX, PLUS};
use super::notes_window_chrome::{nav_color, render_toolbar_strip, toolbar_button};
use crate::command_icons::TRASH;
use crate::launcher_theme::LauncherTheme;
use crate::text_tooltip::TextTooltip;

pub const NAV_WIDTH: f32 = 200.;
/// A notebook or tag row: the one under the pointer swaps its count for its buttons.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum NavRowKey {
    Notebook(i64),
    Tag(i64),
    Status(i64),
}
/// A sub-notebook's step in, from the row's own padding.
const INDENT: f32 = 14.;

/// The left padding of a row `depth` levels down.
pub(super) fn nav_indent(depth: usize) -> f32 {
    8. + INDENT * depth as f32
}

impl NotesWindow {
    pub(super) fn render_nav_sidebar(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let all = self.nav_row("nav-all", ALL_NOTES, self.filter == NotesFilter::All);
        let all = all
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.set_filter(NotesFilter::All, cx)))
            .child(self.nav_label(SharedString::from(strings.all_notes)))
            .child(self.nav_count(self.nav_counts().all));

        let header = div()
            .flex_none()
            .mt(px(14.))
            .px(px(14.))
            .flex()
            .items_center()
            .justify_between()
            .child(
                div()
                    .text_size(theme.text_small())
                    .font_weight(FontWeight::SEMIBOLD)
                    .text_color(theme.text_muted)
                    .child(strings.notebooks),
            )
            .child(toolbar_button(
                "new-notebook",
                PLUS,
                TextTooltip::new(strings.new_notebook_tooltip, Some("⌘⇧N".into()), theme),
                theme,
                cx.listener(|this, _, window, cx| this.start_new_notebook(None, window, cx)),
            ));

        // Inbox sits beside the top-level notebooks, so it keeps an empty
        // chevron slot and its icon lines up with theirs.
        let inbox_icon = svg().data(INBOX).flex_none().size(px(16.)).m(px(1.)).text_color(self.theme.text_muted);
        let inbox = self
            .nav_frame("nav-inbox", self.filter == NotesFilter::Inbox)
            .pl(px(nav_indent(0)))
            .child(div().flex_none().w(px(14.)))
            .child(inbox_icon)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.set_filter(NotesFilter::Inbox, cx)))
            .child(self.nav_label(SharedString::from(strings.inbox)))
            .child(self.nav_count(self.nav_counts().inbox));

        let mut list = div()
            .id("nav-list")
            .flex_1()
            .min_h_0()
            // A popover would be clipped by the scroll area, so it scrolls only without one.
            .when(self.popover.is_none(), |list| list.overflow_y_scroll())
            .flex()
            .flex_col()
            .gap(px(2.))
            .px(px(8.))
            .child(all)
            .child(header)
            .child(inbox);
        list = list.children(self.render_notebook_tree(cx));
        list = list.children(self.render_status_section(cx)).children(self.render_tags_section(cx));

        // Pinned to the bottom, under the (scrolling) notebooks.
        let trash = self
            .nav_row("nav-trash", TRASH, self.filter == NotesFilter::Trash)
            .on_mouse_down(MouseButton::Left, cx.listener(|this, _, _, cx| this.set_filter(NotesFilter::Trash, cx)))
            .child(self.nav_label(SharedString::from(strings.trash)))
            .child(self.nav_count(self.nav_counts().trash));
        let trash = div().flex_none().px(px(8.)).pb(px(10.)).child(trash);

        div()
            .flex_none()
            .w(px(NAV_WIDTH))
            .h_full()
            .flex()
            .flex_col()
            .bg(nav_color(theme))
            .child(render_toolbar_strip())
            .child(list)
            .child(trash)
    }

    /// The row's frame: glyph first, lit when it is the filter.
    fn nav_row(&self, id: impl Into<gpui::ElementId>, glyph: &'static [u8], selected: bool) -> Stateful<gpui::Div> {
        let theme: &LauncherTheme = &self.theme;
        self.nav_frame(id, selected).child(svg().data(glyph).flex_none().size(px(16.)).text_color(theme.text_muted))
    }

    /// A row with nothing in it yet.
    pub(super) fn nav_frame(&self, id: impl Into<gpui::ElementId>, selected: bool) -> Stateful<gpui::Div> {
        let theme: &LauncherTheme = &self.theme;
        div()
            .id(id)
            .flex_none()
            .h(px(28.))
            .px(px(8.))
            .flex()
            .items_center()
            .gap(px(8.))
            .rounded(px(6.))
            .cursor_pointer()
            .when(selected, |row| row.bg(theme.row_selected_bg))
    }

    /// Whether `key`'s row shows its buttons. Decided here in render, never with a `group_hover` that toggles
    /// `display`: gpui hit-tests again between prepaint and paint, so such a toggle can paint children it never
    /// prepainted, and that panics ("must call prepaint before paint").
    pub(super) fn track_row_hover(
        &self,
        row: Stateful<gpui::Div>,
        key: NavRowKey,
        cx: &mut Context<Self>,
    ) -> (Stateful<gpui::Div>, bool) {
        let row = row.on_hover(cx.listener(move |this, hovered: &bool, _, cx| {
            let next = if *hovered { Some(key) } else { this.hovered_nav_row.filter(|row| *row != key) };
            if this.hovered_nav_row != next {
                this.hovered_nav_row = next;
                cx.notify();
            }
        }));
        (row, self.hovered_nav_row == Some(key))
    }

    pub(super) fn nav_label(&self, label: SharedString) -> gpui::Div {
        div().flex_1().min_w_0().truncate().child(label)
    }

    pub(super) fn nav_count(&self, count: usize) -> gpui::Div {
        div().flex_none().text_size(self.theme.text_small()).text_color(self.theme.text_muted).child(count.to_string())
    }

    /// The name being typed, in a row: red-bordered when Enter was refused.
    pub(super) fn name_field(&self) -> gpui::Div {
        let (theme, strings) = (&self.theme, self.strings());
        let invalid = self.notebook_draft.as_ref().is_some_and(|draft| draft.invalid);
        let field = div().flex_1().min_w_0().h(px(22.)).px(px(6.)).flex().items_center().rounded(px(4.)).border_1();
        let field = field.border_color(if invalid { theme.danger } else { theme.accent }).overflow_hidden();
        let placeholder = match self.notebook_draft.as_ref().map(|draft| draft.target) {
            Some(DraftTarget::RenameTag(_) | DraftTarget::NewTag) => strings.tag_name_placeholder,
            Some(DraftTarget::RenameStatus(_) | DraftTarget::NewStatus) => strings.status_name_placeholder,
            _ => strings.notebook_name_placeholder,
        };
        match &self.notebook_draft {
            Some(draft) => field.child(
                text_input("notebook-name")
                    .state(draft.input.downgrade())
                    .placeholder(placeholder)
                    .placeholder_color(theme.text_muted)
                    .caret_color(rgb_to_hsla(theme.accent))
                    .flex_1()
                    .min_w_0()
                    .min_h_auto()
                    .max_h_auto()
                    .whitespace_nowrap()
                    .text_size(theme.text_body()),
            ),
            None => field,
        }
    }
}
