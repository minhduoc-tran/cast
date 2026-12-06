//! The camera window's size: dragged from its edges (macOS does it, keeping
//! 16:9), or ⌘= / ⌘- a step at a time. The width is kept by the launcher for
//! the next time the window opens.

use gpui::{Context, Window, px, size};

use super::CameraWindow;
use crate::launcher_layout::CardRect;

/// 16:9, the shape of most cameras' video.
pub const ASPECT: (f32, f32) = (16., 9.);
/// As wide as the launcher's cards, like Raycast's camera.
pub const DEFAULT_WIDTH: f32 = crate::launcher_layout::LAUNCHER_WIDTH - 2. * crate::launcher_layout::LAUNCHER_PADDING;
pub const MIN_WIDTH: f32 = 360.;
const MAX_WIDTH: f32 = 1920.;
/// Each ⌘= makes it this much wider (⌘- the inverse).
const STEP: f32 = 1.25;

pub fn height_for(width: f32) -> f32 {
    (width * ASPECT.1 / ASPECT.0).round()
}

/// A width the window can have.
pub fn clamp_width(width: f32) -> f32 {
    width.clamp(MIN_WIDTH, MAX_WIDTH)
}

/// The window's whole area (where the video goes), in window points.
pub fn window_rect(window: &Window) -> CardRect {
    let viewport = window.viewport_size();
    CardRect { x: 0., y: 0., width: viewport.width.into(), height: viewport.height.into() }
}

impl CameraWindow {
    /// ⌘= (`grow`) or ⌘-: a step bigger or smaller, still 16:9.
    pub(super) fn step_size(&mut self, grow: bool, window: &mut Window, cx: &mut Context<Self>) {
        let width = f32::from(window.viewport_size().width);
        let width = clamp_width(if grow { width * STEP } else { width / STEP }).round();
        window.resize(size(px(width), px(height_for(width))));
        cx.notify();
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sizes_stay_sixteen_by_nine_within_bounds() {
        assert_eq!(height_for(720.), 405.);
        assert_eq!(height_for(1280.), 720.);
        assert_eq!(clamp_width(100.), MIN_WIDTH);
        assert_eq!(clamp_width(5000.), MAX_WIDTH);
    }
}
