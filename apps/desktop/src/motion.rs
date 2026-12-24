//! Short entrances keyed by the visible panel, so typing and scrolling
//! don't restart them. GPUI skips them when Reduce Motion is enabled.

use std::time::Duration;

use gpui::{Animation, AnimationExt, App, ElementId, IntoElement, Styled, Window};

/// New windows start hidden so the first visible frame already has
/// the entrance applied. The launcher also uses this on every hotkey open.
pub fn present(window: &mut Window, cx: &mut App) {
    #[cfg(target_os = "macos")]
    {
        cx.set_reduce_motion(crate::macos_native_window::reduce_motion());
        if let Err(error) = crate::macos_window_motion::enter(window, cx.reduce_motion()) {
            eprintln!("cast: could not animate window: {error}");
        }
    }
    cx.activate(true);
    window.activate();
}

pub fn reveal(element: impl IntoElement + Styled + 'static, id: impl Into<ElementId>) -> impl IntoElement {
    let animation = Animation::new(Duration::from_millis(145)).with_easing(|t| 1. - (1. - t).powi(3));
    element.with_animation(id, animation, |element, t| element.opacity(0.3 + 0.7 * t))
}
