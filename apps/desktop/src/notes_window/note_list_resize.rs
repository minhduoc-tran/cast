//! The note list's width: by default a share of the window, or what its right edge was dragged to
//! (double-click the edge to go back to the default). The launcher keeps it for the next opening.

use gpui::{
    Context, CursorStyle, MouseButton, MouseMoveEvent, MouseUpEvent, Pixels, Window, div, prelude::*, px,
};

use super::NotesWindow;
use super::notes_nav_sidebar::NAV_WIDTH;

/// The default: the list's share of the window's width, between these bounds.
const LIST_SHARE: f32 = 0.28;
const AUTO_WIDTH: (f32, f32) = (240., 380.);
/// How narrow or wide a drag can make it; the editor keeps at least `EDITOR_MIN` beside it.
const DRAG_WIDTH: (f32, f32) = (200., 640.);
const EDITOR_MIN: f32 = 320.;
/// The grab area around the 1px edge, mostly on the list's side (the editor paints over the rest).
const GRAB_WIDTH: f32 = 7.;

impl NotesWindow {
    /// The list's width now.
    pub(super) fn list_width(&self, window: &Window) -> Pixels {
        let window_width = f32::from(window.viewport_size().width);
        let width = match self.list_width {
            Some(width) => width,
            None => (window_width * LIST_SHARE).clamp(AUTO_WIDTH.0, AUTO_WIDTH.1),
        };
        px(clamp_dragged(width, window_width - self.list_left()))
    }

    /// Where the list starts: past the navigation column and its divider, unless it is hidden.
    fn list_left(&self) -> f32 {
        if self.nav_collapsed { 0. } else { NAV_WIDTH + 1. }
    }

    /// The 1px line between the list and the editor, which drags the list's width.
    pub(super) fn render_list_resize_edge(&self, cx: &mut Context<Self>) -> impl IntoElement {
        let grab = div()
            .id("list-resize-edge")
            .absolute()
            .top_0()
            .bottom_0()
            .left(px(-5.))
            .w(px(GRAB_WIDTH))
            .cursor(CursorStyle::ResizeLeftRight)
            .on_mouse_down(
                MouseButton::Left,
                cx.listener(|this, event: &gpui::MouseDownEvent, _, cx| {
                    cx.stop_propagation();
                    if event.click_count == 2 {
                        this.list_width = None;
                        this.dragging_list_edge = false;
                    } else {
                        this.dragging_list_edge = true;
                    }
                    cx.notify();
                }),
            );
        div().flex_none().relative().w(px(1.)).h_full().bg(self.theme.panel_border).child(grab)
    }

    /// The pointer moved anywhere in the window: follows it while the edge is held.
    pub(super) fn on_list_edge_drag(&mut self, event: &MouseMoveEvent, window: &mut Window, cx: &mut Context<Self>) {
        if !self.dragging_list_edge {
            return;
        }
        // The button came up outside the window.
        if event.pressed_button != Some(MouseButton::Left) {
            self.dragging_list_edge = false;
            return;
        }
        let window_width = f32::from(window.viewport_size().width);
        let left = self.list_left();
        let width = clamp_dragged(f32::from(event.position.x) - left, window_width - left);
        if self.list_width != Some(width) {
            self.list_width = Some(width);
            cx.notify();
        }
    }

    pub(super) fn on_list_edge_release(&mut self, _: &MouseUpEvent, _: &mut Window, _: &mut Context<Self>) {
        self.dragging_list_edge = false;
    }
}

/// `width` within the drag bounds, leaving the editor `EDITOR_MIN` of `room` (the list plus editor).
fn clamp_dragged(width: f32, room: f32) -> f32 {
    let max = DRAG_WIDTH.1.min(room - EDITOR_MIN).max(DRAG_WIDTH.0);
    width.clamp(DRAG_WIDTH.0, max)
}

#[cfg(test)]
mod tests {
    use super::clamp_dragged;

    #[test]
    fn dragging_stays_within_bounds_and_leaves_the_editor_room() {
        assert_eq!(clamp_dragged(100., 1200.), 200.);
        assert_eq!(clamp_dragged(300., 1200.), 300.);
        assert_eq!(clamp_dragged(900., 1200.), 640.);
        // A narrow window: the editor keeps 320, the list never below 200.
        assert_eq!(clamp_dragged(500., 700.), 380.);
        assert_eq!(clamp_dragged(500., 400.), 200.);
    }
}
