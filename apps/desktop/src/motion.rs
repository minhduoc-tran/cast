//! Short entrances keyed by the visible panel, so typing and scrolling
//! don't restart them. GPUI skips them when Reduce Motion is enabled.

use std::time::Duration;

use gpui::{Animation, AnimationExt, App, ElementId, IntoElement, Styled, Window};

#[derive(Clone, Copy)]
pub enum Entrance {
    /// Reveal horizontally. A standalone search bar keeps its rounded ends.
    Launcher { bar: Option<(f64, f64)> },
    Utility,
    /// Grows from its centre in all four directions (the Notes window).
    Notes,
}

/// New windows start hidden so the first visible frame already has
/// the entrance applied. The launcher also uses this on every hotkey open.
pub fn present(window: &mut Window, cx: &mut App) {
    present_with(window, cx, Entrance::Utility);
}

pub fn present_with(window: &mut Window, cx: &mut App, entrance: Entrance) {
    #[cfg(not(target_os = "macos"))]
    let _ = entrance;
    #[cfg(target_os = "macos")]
    {
        cx.set_reduce_motion(crate::macos_native_window::reduce_motion());
        if let Err(error) = crate::macos_window_motion::enter(window, cx.reduce_motion(), entrance) {
            eprintln!("cast: could not animate window: {error}");
        }
    }
    cx.activate(true);
    window.activate();
}

pub const PANEL_DURATION: Duration = Duration::from_millis(145);

pub fn reveal(element: impl IntoElement + Styled + 'static, id: impl Into<ElementId>) -> impl IntoElement {
    let animation = Animation::new(PANEL_DURATION).with_easing(|t| 1. - (1. - t).powi(3));
    element.with_animation(id, animation, |element, t| element.opacity(0.3 + 0.7 * t))
}
