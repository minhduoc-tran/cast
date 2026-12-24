//! Short entrances keyed by the visible panel, so typing and scrolling
//! don't restart them. GPUI skips them when Reduce Motion is enabled.

use std::time::Duration;

use gpui::{Animation, AnimationExt, ElementId, IntoElement, Styled};

pub fn reveal(element: impl IntoElement + Styled + 'static, id: impl Into<ElementId>) -> impl IntoElement {
    let animation = Animation::new(Duration::from_millis(145)).with_easing(|t| 1. - (1. - t).powi(3));
    element.with_animation(id, animation, |element, t| element.opacity(0.3 + 0.7 * t))
}
