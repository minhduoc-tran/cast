//! A diagram node being dragged in the preview. The preview starts it (a press on a node's hit
//! area), the note window moves it with the pointer and ends it on release, then writes the
//! move into the diagram's text. While it lasts the preview draws an outline where the node goes.

use std::cell::RefCell;

use gpui::{Bounds, Pixels, Point};

/// Under this many pixels, a press and release is a click, not a move.
const MIN_MOVE: f32 = 3.;

struct Grab {
    /// The text of the diagram, which identifies it.
    source: String,
    node: String,
    /// The node's box as fractions of the image (left, top, width, height).
    frame: [f32; 4],
    /// The image on screen when the drag began.
    image: Bounds<Pixels>,
    /// The diagram's units across and down the image.
    units: (f32, f32),
    start: Point<Pixels>,
    now: Point<Pixels>,
}

impl Grab {
    /// How far the pointer went, as fractions of the image.
    fn moved(&self) -> (f32, f32) {
        let (width, height) = (f32::from(self.image.size.width), f32::from(self.image.size.height));
        if width < 1. || height < 1. {
            return (0., 0.);
        }
        (f32::from(self.now.x - self.start.x) / width, f32::from(self.now.y - self.start.y) / height)
    }
}

/// A finished drag: shift `node` of the diagram in `source` by `by`, in the diagram's units.
pub(in crate::notes_window) struct DiagramMove {
    pub source: String,
    pub node: String,
    pub by: (f32, f32),
}

#[derive(Default)]
pub(in crate::notes_window) struct DiagramDrag(RefCell<Option<Grab>>);

impl DiagramDrag {
    pub(super) fn press(
        &self,
        source: &str,
        node: &str,
        frame: [f32; 4],
        image: Bounds<Pixels>,
        units: (f32, f32),
        at: Point<Pixels>,
    ) {
        let (source, node) = (source.to_string(), node.to_string());
        self.0.replace(Some(Grab { source, node, frame, image, units, start: at, now: at }));
    }

    /// Follows the pointer; false when no node is being dragged.
    pub(in crate::notes_window) fn drag(&self, at: Point<Pixels>) -> bool {
        match self.0.borrow_mut().as_mut() {
            Some(grab) => {
                grab.now = at;
                true
            }
            None => false,
        }
    }

    /// Ends the drag; the move, unless the pointer barely went anywhere.
    pub(in crate::notes_window) fn release(&self) -> Option<DiagramMove> {
        let grab = self.0.take()?;
        let distance = grab.now - grab.start;
        if f32::from(distance.x).abs() < MIN_MOVE && f32::from(distance.y).abs() < MIN_MOVE {
            return None;
        }
        let (x, y) = grab.moved();
        Some(DiagramMove { by: (x * grab.units.0, y * grab.units.1), source: grab.source, node: grab.node })
    }

    /// Drops the drag without a move (the button came up outside the window); whether there was one.
    pub(in crate::notes_window) fn cancel(&self) -> bool {
        self.0.take().is_some()
    }

    /// Where the node being dragged in the diagram `source` would land, as fractions of its
    /// image (left, top, width, height).
    pub(super) fn outline(&self, source: &str) -> Option<[f32; 4]> {
        let grab = self.0.borrow();
        let grab = grab.as_ref().filter(|grab| grab.source == source)?;
        let (x, y) = grab.moved();
        let [left, top, width, height] = grab.frame;
        Some([left + x, top + y, width, height])
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::{point, px, size};

    fn pressed() -> DiagramDrag {
        let drag = DiagramDrag::default();
        let image = Bounds::new(point(px(100.), px(100.)), size(px(200.), px(100.)));
        drag.press("graph TD\nA-->B", "A", [0.1, 0.2, 0.3, 0.4], image, (400., 200.), point(px(150.), px(150.)));
        drag
    }

    #[test]
    fn a_drag_turns_pixels_into_diagram_units() {
        let drag = pressed();
        assert!(drag.drag(point(px(200.), px(120.))));
        let outline = drag.outline("graph TD\nA-->B").expect("outline");
        assert!((outline[0] - 0.35).abs() < 1e-5 && (outline[1] - (-0.1)).abs() < 1e-5);
        assert!(drag.outline("other").is_none());
        let moved = drag.release().expect("a move");
        // 50 px of a 200 px image 400 units wide; -30 px of 100 px, 200 units tall.
        assert_eq!(moved.node, "A");
        assert!((moved.by.0 - 100.).abs() < 1e-3 && (moved.by.1 + 60.).abs() < 1e-3, "{:?}", moved.by);
        assert!(!drag.drag(point(px(0.), px(0.))));
    }

    #[test]
    fn a_click_is_no_move() {
        let drag = pressed();
        drag.drag(point(px(151.), px(152.)));
        assert!(drag.release().is_none());
    }
}
