//! The notes window's right pane: the toolbar (see `note_editor_toolbar`),
//! then the open note: its title, the line under it (see `note_meta_row`)
//! and its text; a trashed note gets a banner and cannot be edited.

use std::rc::Rc;

use cast_notes::parse_markdown;
use gpui::{Context, FontWeight, Pixels, Window, div, prelude::*, px, relative, rgb_to_hsla};
use gpui_ce_elements::editable_text::{text_area, text_input};

use super::editor_mode::EditorMode;
use super::markdown_preview::{DiagramLookup, DiagramPalette, render_preview};
use super::notes_window_chrome::{column_divider, nav_color};
use super::{NotesWindow, OpenNote};

/// Left and right of the note.
const SIDE: Pixels = px(32.);
/// The code blocks' panels, from the pane's sides; and where their line numbers end, in the left side.
const PANEL_INSET: Pixels = px(6.);
const NUMBERS_END: Pixels = px(26.);

impl NotesWindow {
    pub(super) fn render_editor_pane(&self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let open = self.open_note.as_ref().and_then(|open| Some((open, &self.note(open.id)?.stored)));
        let mut selection = rgb_to_hsla(theme.accent);
        selection.alpha = 0.3;

        let mut gutter = rgb_to_hsla(theme.text_muted);
        gutter.alpha *= 0.55;
        let current_gutter = rgb_to_hsla(theme.text_muted);

        // Grey, not the selection's tint: a block must not look selected.
        let code_panel = rgb_to_hsla(nav_color(theme));

        let toolbar = self.render_editor_toolbar(open.is_some(), cx);

        let body = match open {
            Some((open, note)) => {
                let trashed = note.deleted_at.is_some();
                // A trashed note is read-only: no caret blinking in it.
                let mut caret = rgb_to_hsla(theme.accent);
                if trashed {
                    caret.alpha = 0.;
                }
                let column = div()
                .flex_1()
                .min_h_0()
                .flex()
                .flex_col()
                .when(trashed, |column| column.child(self.render_trash_banner(open.id, cx)))
                .child(
                    div().flex_none().px(px(32.)).pb(px(6.)).overflow_hidden().child(
                        text_input(("note-title", open.id as u64))
                            .state(open.title_input.downgrade())
                            .placeholder(strings.untitled)
                            .placeholder_color(theme.text_muted)
                            .caret_color(caret)
                            .selection_color(selection)
                            .w_full()
                            .min_h_auto()
                            .max_h_auto()
                            .whitespace_nowrap()
                            .accepts_input(!trashed)
                            .font_weight(FontWeight::BOLD)
                            .text_size(theme.text_body() + px(8.)),
                    ),
                )
                .child(self.render_meta_row(note, cx))
                .children(self.render_find_bar(cx))
                .child(
                    div()
                        .flex_1()
                        .min_h_0()
                        .flex()
                        .when(self.editor_mode.shows_text(), |row| {
                            row.child(
                                text_area(("note-text", open.id as u64))
                                    .state(open.input.downgrade())
                                    .placeholder(strings.editor_placeholder)
                                    .placeholder_color(theme.text_muted)
                                    .caret_color(caret)
                                    .selection_color(selection)
                                    .accepts_input(!trashed)
                                    .flex_1()
                                    .min_w_0()
                                    .min_h_0()
                                    .text_panels(code_panel, gutter, current_gutter, PANEL_INSET, NUMBERS_END)
                                    .px(SIDE)
                                    .pb(px(24.))
                                    .whitespace_normal()
                                    .overflow_y_scroll()
                                    .text_size(theme.text_body())
                                    .line_height(relative(1.6)),
                            )
                        })
                        .when(self.editor_mode == EditorMode::Split, |row| row.child(column_divider(theme)))
                        .when(self.editor_mode.shows_preview(), |row| row.child(self.render_note_preview(open, cx))),
                );
                let mode = match self.editor_mode {
                    EditorMode::Edit => "note-edit",
                    EditorMode::Split => "note-split",
                    EditorMode::Preview => "note-read",
                };
                crate::motion::reveal(column, (mode, open.id as u64)).into_any_element()
            }
            None => div()
                .flex_1()
                .flex()
                .items_center()
                .justify_center()
                .text_color(theme.text_muted)
                .child(if self.notes.is_empty() { strings.no_notes } else { strings.no_results })
                .into_any_element(),
        };

        let quick_insert = self.render_quick_insert(window, cx);
        div().flex_1().min_w_0().h_full().flex().flex_col().child(toolbar)
            .when(self.paste_error.is_some(), |pane| {
                pane.child(div().px(px(32.)).text_color(theme.danger).child(strings.paste_image_failed))
            })
            .child(body).children(quick_insert)
    }

    /// The note's Markdown, rendered, in a column of its own; parsed once per
    /// change of the text.
    fn render_note_preview(&self, open: &OpenNote, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        let blocks = open
            .preview
            .borrow_mut()
            .get_or_insert_with(|| Rc::new(parse_markdown(open.input.read(cx).as_str())))
            .clone();
        let view = cx.weak_entity();
        let diagrams = DiagramLookup::new(DiagramPalette::for_theme(theme), cx);
        let content = if blocks.is_empty() {
            div().text_color(theme.text_muted).child(self.strings().preview_empty)
        } else {
            let open_note = view.clone();
            render_preview(
                &blocks,
                &self.library_dir,
                theme,
                self.strings().alert_titles,
                diagrams.clone(),
                open.preview_selection.clone(),
                open.diagram_drag.clone(),
                move |offset, window, cx| {
                    let _ = view.update(cx, |this, cx| this.toggle_task_at(offset, window, cx));
                },
                move |id, _, cx| {
                    let _ = open_note.update(cx, |this, cx| this.open_linked_note(id, cx));
                },
            )
        };
        diagrams.render_missing(cx);
        div()
            .id(("note-preview", open.id as u64))
            .flex_1()
            .min_w_0()
            .min_h_0()
            .overflow_y_scroll()
            .px(px(32.))
            .pb(px(24.))
            .cursor_text()
            .track_focus(&self.preview_focus)
            .on_mouse_down(gpui::MouseButton::Left, cx.listener(Self::on_preview_press))
            .on_key_down(cx.listener(|this, event, _, cx| this.on_preview_key(event, cx)))
            .child(gpui::image_cache(gpui::retain_all(("note-images", open.id as u64))).w_full().child(content))
    }
}
