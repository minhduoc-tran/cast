//! A horizontal slider for the Appearance settings: a painted track, filled
//! part and thumb. Dragging listens on the *window's* mouse events (as look's
//! slider does), so the thumb keeps following a pointer that leaves the track.

use std::ops::RangeInclusive;
use std::rc::Rc;

use gpui::{
    App, Bounds, CursorStyle, HitboxBehavior, MouseButton, MouseDownEvent, MouseMoveEvent, MouseUpEvent,
    PaintQuad, Pixels, Rgba, Window, canvas, point, prelude::*, px, size,
};

const TRACK_HEIGHT: f32 = 4.;
const THUMB_SIZE: f32 = 14.;
const SLIDER_HEIGHT: f32 = 20.;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum SliderPhase {
    /// Pressed on the track: preview the value.
    Start,
    /// Dragged: preview the value.
    Move,
    /// Released: commit (save) the value.
    End,
}

#[derive(Debug, Clone, Copy)]
pub struct SliderEvent {
    pub value: f32,
    pub phase: SliderPhase,
}

#[derive(Debug, Clone)]
pub struct SliderScale {
    pub range: RangeInclusive<f32>,
    pub step: f32,
}

impl SliderScale {
    /// The value a pointer `offset` points into a track `width` wide, on the step grid.
    pub fn value_at(&self, offset: f32, width: f32) -> f32 {
        let (min, max) = (*self.range.start(), *self.range.end());
        let share = if width > 0. { (offset / width).clamp(0., 1.) } else { 0. };
        let raw = min + share * (max - min);
        let stepped = min + ((raw - min) / self.step).round() * self.step;
        stepped.clamp(min, max)
    }

    /// Where `value` sits along the track, 0.0..=1.0.
    pub fn share_of(&self, value: f32) -> f32 {
        let (min, max) = (*self.range.start(), *self.range.end());
        if max <= min { 0. } else { ((value - min) / (max - min)).clamp(0., 1.) }
    }
}

pub struct SliderColors {
    pub track: Rgba,
    pub filled: Rgba,
    pub thumb: Rgba,
}

/// `is_dragging` is the caller's state: set it on `Start`, clear it on `End`.
pub fn render_slider(
    value: f32,
    scale: SliderScale,
    is_dragging: bool,
    colors: SliderColors,
    on_change: impl Fn(&SliderEvent, &mut Window, &mut App) + 'static,
) -> impl IntoElement {
    let on_change = Rc::new(on_change);
    canvas(
        |bounds, window, _| window.insert_hitbox(bounds, HitboxBehavior::Normal),
        move |bounds: Bounds<Pixels>, hitbox, window, _| {
            let left = bounds.origin.x;
            let width = f32::from(bounds.size.width);
            let middle_y = bounds.origin.y + bounds.size.height / 2.;
            let thumb_x = left + px((width - THUMB_SIZE) * scale.share_of(value));

            let track = Bounds::new(point(left, middle_y - px(TRACK_HEIGHT / 2.)), size(bounds.size.width, px(TRACK_HEIGHT)));
            paint_pill(window, track, colors.track);
            let filled_width = thumb_x - left + px(THUMB_SIZE / 2.);
            paint_pill(window, Bounds::new(track.origin, size(filled_width, px(TRACK_HEIGHT))), colors.filled);
            let thumb = Bounds::new(point(thumb_x, middle_y - px(THUMB_SIZE / 2.)), size(px(THUMB_SIZE), px(THUMB_SIZE)));
            paint_pill(window, thumb, colors.thumb);
            window.set_cursor_style(CursorStyle::PointingHand, &hitbox);

            // The thumb's centre lands under the pointer, so the usable track
            // is one thumb shorter than the bounds.
            let scale = scale.clone();
            let value_at = move |x: Pixels| scale.value_at(f32::from(x - left) - THUMB_SIZE / 2., width - THUMB_SIZE);

            let (pressed, on_press) = (hitbox.clone(), on_change.clone());
            let press_value = value_at.clone();
            window.on_mouse_event(move |event: &MouseDownEvent, phase, window, cx| {
                if phase.bubble() && event.button == MouseButton::Left && pressed.is_hovered(window) {
                    let event = SliderEvent { value: press_value(event.position.x), phase: SliderPhase::Start };
                    on_press(&event, window, cx);
                }
            });
            if is_dragging {
                let (on_move, move_value) = (on_change.clone(), value_at.clone());
                window.on_mouse_event(move |event: &MouseMoveEvent, phase, window, cx| {
                    if phase.bubble() {
                        on_move(&SliderEvent { value: move_value(event.position.x), phase: SliderPhase::Move }, window, cx);
                    }
                });
            }
            // A quick click releases in the same frame as the press, before
            // `is_dragging` is set, so a release over the track also ends it.
            window.on_mouse_event(move |event: &MouseUpEvent, phase, window, cx| {
                if phase.bubble() && event.button == MouseButton::Left && (is_dragging || hitbox.is_hovered(window)) {
                    on_change(&SliderEvent { value: value_at(event.position.x), phase: SliderPhase::End }, window, cx);
                }
            });
        },
    )
    .flex_1()
    .h(px(SLIDER_HEIGHT))
}

fn paint_pill(window: &mut Window, bounds: Bounds<Pixels>, color: Rgba) {
    let radius = bounds.size.height / 2.;
    let mut quad = PaintQuad::new(bounds).background(color);
    quad.corner_radii = gpui::Corners::all(radius);
    window.paint_quad(quad);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scale(range: RangeInclusive<f32>, step: f32) -> SliderScale {
        SliderScale { range, step }
    }

    #[test]
    fn values_snap_to_the_step_grid() {
        let gap = scale(0.0..=24.0, 1.);
        assert_eq!(gap.value_at(50., 100.), 12.);
        assert_eq!(gap.value_at(52., 100.), 12.);
        assert_eq!(gap.value_at(55., 100.), 13.);
    }

    #[test]
    fn pointer_outside_the_track_clamps_to_the_ends() {
        let unit = scale(0.0..=1.0, 0.01);
        assert_eq!(unit.value_at(-30., 100.), 0.);
        assert_eq!(unit.value_at(130., 100.), 1.);
    }

    #[test]
    fn share_is_the_position_along_the_range() {
        let size = scale(11.0..=18.0, 1.);
        assert_eq!(size.share_of(11.), 0.);
        assert_eq!(size.share_of(18.), 1.);
        assert!((size.share_of(14.5) - 0.5).abs() < 1e-6);
    }
}
