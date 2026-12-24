//! How the open note shows: its text, the text beside its rendered
//! Markdown, or the rendered Markdown alone; the control that picks, ⌘E, and
//! what a task checkbox click in the preview does to the text.

use std::ops::Range;

use cast_notes::toggle_task;
use gpui::{AnimationExt, Context, MouseButton, SpringAnimation, Window, div, prelude::*, px, spring, svg};

use super::NotesWindow;
use super::notes_icons::{EYE, PENCIL, SPLIT_VIEW};
use crate::text_tooltip::TextTooltip;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum EditorMode {
    #[default]
    Edit,
    Split,
    Preview,
}

impl EditorMode {
    const ALL: [EditorMode; 3] = [EditorMode::Edit, EditorMode::Split, EditorMode::Preview];

    /// ⌘E: Edit, Split, Preview, and round again.
    pub fn next(self) -> Self {
        match self {
            EditorMode::Edit => EditorMode::Split,
            EditorMode::Split => EditorMode::Preview,
            EditorMode::Preview => EditorMode::Edit,
        }
    }

    pub fn shows_text(self) -> bool {
        self != EditorMode::Preview
    }

    pub fn shows_preview(self) -> bool {
        self != EditorMode::Edit
    }

    fn glyph(self) -> &'static [u8] {
        match self {
            EditorMode::Edit => PENCIL,
            EditorMode::Split => SPLIT_VIEW,
            EditorMode::Preview => EYE,
        }
    }
}

/// The text edit for a click on the task marker at byte `offset`: the byte
/// range and the new marker.
pub(super) fn task_edit(body: &str, offset: usize) -> Option<(Range<usize>, &'static str)> {
    toggle_task(body, offset)
}

impl NotesWindow {
    /// The three-button control on the toolbar's right.
    pub(super) fn render_mode_control(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let (theme, strings) = (&self.theme, self.strings());
        let labels = [strings.mode_edit, strings.mode_split, strings.mode_preview];
        let button_width = 30.;
        let gap = 2.;
        let target = gap + (button_width + gap) * self.editor_mode as u8 as f32;
        let indicator = div()
            .absolute()
            .top(px(gap))
            .w(px(button_width))
            .h(px(24.))
            .rounded(px(5.))
            .bg(theme.solid(theme.panel_bg))
            .with_spring("editor-mode-indicator", SpringAnimation::new(spring(820., 56., 1.)).to(target), |pill, x| {
                pill.left(px(x))
            });
        div()
            .relative()
            .flex()
            .items_center()
            .p(px(gap))
            .gap(px(gap))
            .rounded(px(7.))
            .bg(theme.row_selected_bg)
            .child(indicator)
            .children(EditorMode::ALL.into_iter().zip(labels).map(|(mode, label)| {
                let active = self.editor_mode == mode;
                let tooltip = TextTooltip::new(label, Some("⌘E".into()), theme);
                div()
                    .id(label)
                    .flex()
                    .items_center()
                    .justify_center()
                    .w(px(button_width))
                    .h(px(24.))
                    .rounded(px(5.))
                    .cursor_pointer()
                    // Not the toolbar's window move.
                    .on_mouse_down(MouseButton::Left, |_, _, cx| cx.stop_propagation())
                    .on_click(cx.listener(move |this, _, window, cx| this.set_editor_mode(mode, window, cx)))
                    .tooltip(move |_, cx| cx.new(|_| tooltip.clone()).into())
                    .child(svg().data(mode.glyph()).size(px(16.)).text_color(if active {
                        theme.accent
                    } else {
                        theme.text_muted
                    }))
            }))
    }

    /// Changes how the note shows; the keys go where they still have a field.
    pub(super) fn set_editor_mode(&mut self, mode: EditorMode, window: &mut Window, cx: &mut Context<Self>) {
        self.editor_mode = mode;
        self.reset_quick_insert();
        if mode.shows_text() {
            self.focus_editor(window, cx);
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    /// A click on a task's checkbox in the preview: flips it in the text, as
    /// an edit (⌘Z undoes it, it is saved like any other).
    pub(super) fn toggle_task_at(&mut self, offset: usize, _window: &mut Window, cx: &mut Context<Self>) {
        let Some(open) = &self.open_note else {
            return;
        };
        if self.note(open.id).is_none_or(|note| note.stored.deleted_at.is_some()) {
            return;
        }
        let Some((range, marker)) = task_edit(open.input.read(cx).as_str(), offset) else {
            return;
        };
        // Refused (no change) while an input method holds marked text.
        open.input.update(cx, |input, cx| input.edit_range(range, marker, cx));
        // The click shows at once, not once typing pauses.
        open.preview.replace(None);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn mode_cycles_through_all_three() {
        let mut mode = EditorMode::Edit;
        let mut seen = Vec::new();
        for _ in 0..4 {
            seen.push(mode);
            mode = mode.next();
        }
        assert_eq!(seen, [EditorMode::Edit, EditorMode::Split, EditorMode::Preview, EditorMode::Edit]);
    }

    #[test]
    fn which_panes_each_mode_shows() {
        assert!(EditorMode::Edit.shows_text() && !EditorMode::Edit.shows_preview());
        assert!(EditorMode::Split.shows_text() && EditorMode::Split.shows_preview());
        assert!(!EditorMode::Preview.shows_text() && EditorMode::Preview.shows_preview());
    }

    #[test]
    fn task_edit_gives_byte_range_after_vietnamese_text() {
        let body = "Tiếng Việt\n- [ ] việc";
        let offset = body.find("[ ]").unwrap();
        let (range, marker) = task_edit(body, offset).unwrap();
        assert_eq!(marker, "[x]");
        assert_eq!(&body[range], "[ ]");
    }

    #[test]
    fn task_edit_refuses_a_stale_offset() {
        assert_eq!(task_edit("- [ ] a", 0), None);
    }
}
