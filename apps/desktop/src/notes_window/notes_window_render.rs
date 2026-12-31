//! The notes window's root: the key actions, then the navigation column
//! (unless hidden), the note list and the editor side by side.

use cast_notes::{InlineFormat, duplicate_lines, move_lines, toggle_comment, wrap_link};
use gpui::{Context, DispatchPhase, Window, div, prelude::*};
use gpui_ce_elements::editable_text::actions::{DeleteLeft, Enter, Escape, NavDown, NavUp, Tab};

use super::notes_window_chrome::column_divider;
use super::notes_window_keys::*;
use super::NotesWindow;

impl Render for NotesWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .relative()
            .key_context(NOTES_KEY_CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .bg(self.window_fill())
            .text_color(theme.text_primary)
            .text_size(theme.text_body())
            .when_some(theme.font_family.clone(), |root, family| root.font_family(family))
            .capture_action(cx.listener(|this, _: &gpui_ce_elements::editable_text::actions::Paste, window, cx| {
                if this.paste_into_note(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                // The "/" menu closes first.
                if this.quick_insert_visible(window, cx) {
                    this.dismiss_quick_insert(cx);
                } else {
                    this.on_escape(window, cx);
                }
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &NavUp, window, cx| {
                if this.quick_insert_visible(window, cx) {
                    this.step_quick_insert(-1, cx);
                    cx.stop_propagation();
                } else {
                    this.on_search_arrow(-1, window, cx);
                }
            }))
            .capture_action(cx.listener(|this, _: &NavDown, window, cx| {
                if this.quick_insert_visible(window, cx) {
                    this.step_quick_insert(1, cx);
                    cx.stop_propagation();
                } else {
                    this.on_search_arrow(1, window, cx);
                }
            }))
            // The "/" menu, or a status or tag list, open takes Enter before the field under it; on a list
            // line in the note, Enter carries the list on.
            .capture_action(cx.listener(|this, _: &Enter, window, cx| {
                if this.quick_insert_visible(window, cx) {
                    // An aborted insert lets Enter through (a new line).
                    if this.commit_quick_insert(window, cx) {
                        cx.stop_propagation();
                    }
                } else if this.commit_popover(cx)
                    || this.find_on_enter(false, window, cx)
                    || this.continue_list_on_enter(window, cx)
                {
                    cx.stop_propagation();
                }
            }))
            // Tab takes the "/" menu's entry, else nests or indents (the field itself would type a tab).
            .capture_action(cx.listener(|this, _: &Tab, window, cx| {
                let committed = this.quick_insert_visible(window, cx) && this.commit_quick_insert(window, cx);
                if committed || this.find_on_tab(window, cx) || this.indent_on_tab(false, window, cx) {
                    cx.stop_propagation();
                }
            }))
            .capture_action(cx.listener(|this, _: &DeleteLeft, window, cx| {
                if this.backspace_pair(window, cx) {
                    cx.stop_propagation();
                }
            }))
            .on_action(cx.listener(|this, _: &ToggleBold, window, cx| this.toggle_format(InlineFormat::Bold, window, cx)))
            .on_action(cx.listener(|this, _: &ToggleItalic, window, cx| {
                this.toggle_format(InlineFormat::Italic, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleStrike, window, cx| {
                this.toggle_format(InlineFormat::Strike, window, cx)
            }))
            .on_action(cx.listener(|this, _: &ToggleInlineCode, window, cx| {
                this.toggle_format(InlineFormat::Code, window, cx)
            }))
            .on_action(cx.listener(|this, _: &InsertLink, window, cx| {
                this.edit_text(window, cx, wrap_link);
            }))
            .on_action(cx.listener(|this, _: &MoveLinesUp, window, cx| {
                this.edit_text(window, cx, |text, selection| move_lines(text, selection, false));
            }))
            .on_action(cx.listener(|this, _: &MoveLinesDown, window, cx| {
                this.edit_text(window, cx, |text, selection| move_lines(text, selection, true));
            }))
            .on_action(cx.listener(|this, _: &DuplicateLines, window, cx| {
                this.edit_text(window, cx, duplicate_lines);
            }))
            .on_action(cx.listener(|this, _: &ToggleComment, window, cx| {
                this.edit_text(window, cx, toggle_comment);
            }))
            .on_action(cx.listener(|this, _: &ToggleTask, window, cx| this.tick_or_open_line(window, cx)))
            .on_action(cx.listener(|this, _: &Find, window, cx| this.find(window, cx)))
            .on_action(cx.listener(|this, _: &FindAndReplace, window, cx| this.toggle_replace(window, cx)))
            .on_action(cx.listener(|this, _: &FindNext, _, cx| this.step_find(false, cx)))
            .on_action(cx.listener(|this, _: &FindPrevious, _, cx| this.step_find(true, cx)))
            .on_action(cx.listener(|this, _: &Outdent, window, cx| {
                if !this.find_on_tab(window, cx) {
                    this.indent_on_tab(true, window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &Enter, window, cx| this.on_enter(window, cx)))
            .on_action(cx.listener(|this, _: &EditNote, window, cx| {
                if !this.commit_popover(cx) {
                    this.focus_editor(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &TogglePin, _, cx| this.toggle_pin(cx)))
            .on_action(cx.listener(|this, _: &OpenStatusPicker, window, cx| this.open_status_picker(window, cx)))
            .on_action(cx.listener(|this, _: &OpenTagPicker, window, cx| this.open_tag_picker(window, cx)))
            .on_action(cx.listener(|this, _: &NewNote, window, cx| this.new_note(window, cx)))
            .on_action(cx.listener(|this, _: &NewNotebook, window, cx| {
                // Under the notebook being viewed, else at the top.
                let parent = this.filter.notebook_for_new_note();
                this.start_new_notebook(parent, window, cx);
            }))
            .on_action(cx.listener(|this, _: &MoveToNotebook, _, cx| this.toggle_picker(cx)))
            .on_action(cx.listener(|this, _: &ToggleSidebar, _, cx| this.toggle_nav(cx)))
            .on_action(cx.listener(|this, _: &ToggleNoteList, window, cx| this.toggle_list(window, cx)))
            .on_action(cx.listener(|this, _: &CycleEditorMode, window, cx| {
                this.set_editor_mode(this.editor_mode.next(), window, cx)
            }))
            .on_action(cx.listener(|this, _: &HistoryBack, _, cx| this.step_history(true, cx)))
            .on_action(cx.listener(|this, _: &HistoryForward, _, cx| this.step_history(false, cx)))
            // Capture phase: the editor or list under the pointer can't swallow a drag of the list's edge.
            .on_mouse_move_all({
                let this = cx.entity().downgrade();
                move |event, phase, _, window, cx| {
                    if phase == DispatchPhase::Capture {
                        let _ = this.update(cx, |this, cx| {
                            this.on_list_edge_drag(event, window, cx);
                            this.on_preview_drag(event, cx);
                        });
                    }
                }
            })
            .capture_any_mouse_up(cx.listener(|this, event, window, cx| {
                this.on_preview_release(cx);
                this.on_list_edge_release(event, window, cx);
            }))
            .on_key_up(cx.listener(|this, _, _, _| this.awaits_key_release = false))
            .on_action(cx.listener(|this, _: &DeleteNote, window, cx| {
                if !std::mem::replace(&mut this.awaits_key_release, true) {
                    this.delete_selected(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| this.focus_search(window, cx)))
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.on_list_arrow(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.on_list_arrow(1, cx)))
            .on_action(cx.listener(|this, _: &GoBack, window, cx| this.close(true, window, cx)))
            .on_action(cx.listener(|this, _: &CloseNotes, window, cx| this.close(false, window, cx)))
            .when(!self.nav_collapsed && !self.list_collapsed, |root| {
                root.child(self.render_nav_sidebar(cx)).child(column_divider(&self.theme))
            })
            .when(!self.list_collapsed, |root| {
                root.child(self.render_list_pane(window, cx)).child(self.render_list_resize_edge(cx))
            })
            .child(self.render_editor_pane(window, cx))
            .children(self.render_delete_dialog(window, cx))
    }
}
