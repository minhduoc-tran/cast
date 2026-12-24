//! Animate the shared parent of the Metal view, glass and camera layers.
//! Only the presentation changes. AppKit keeps the final window frame,
//! input focus and drawable size throughout the entrance.

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSNumber, NSPoint, NSString, NSValue};
use objc2_quartz_core::{CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, CATransaction};

use crate::macos_native_window::gpui_ns_view;
use crate::motion::Entrance;

fn content_layer(window: &gpui::Window) -> Result<(Retained<CALayer>, bool), String> {
    let view = gpui_ns_view(window)?;
    // SAFETY: the window owns both views and GPUI calls us on the main thread.
    unsafe {
        let container: *mut AnyObject = msg_send![view, superview];
        if container.is_null() {
            return Err("GPUI view has no superview".into());
        }
        let _: () = msg_send![container, setWantsLayer: Bool::YES];
        let flipped: Bool = msg_send![container, isFlipped];
        let layer: Option<Retained<CALayer>> = msg_send![container, layer];
        Ok((layer.ok_or("window content has no layer")?, flipped.as_bool()))
    }
}

// The launcher may consist of only a search bar at the top of a much taller
// transparent window. Keep the centre of the visible cards fixed during zoom.
fn start_position(
    position: NSPoint,
    anchor: NSPoint,
    width: f64,
    height: f64,
    top: Option<f64>,
    flipped: bool,
) -> NSPoint {
    let y = top.unwrap_or(height * 0.5);
    let y = if flipped { y } else { height - y };
    NSPoint::new(
        position.x + (0.5 - anchor.x) * width,
        position.y + y - anchor.y * height,
    )
}

pub fn enter(window: &gpui::Window, reduced: bool, entrance: Entrance) -> Result<(), String> {
    let (layer, flipped) = content_layer(window)?;
    // A titled Notes window has a frame view above its content view. Reveal
    // the traffic lights and title bar with the editor when their frames match.
    let layer = match entrance {
        Entrance::ExpandWidth => layer
            .superlayer()
            .filter(|parent| parent.bounds() == layer.frame() && parent.mask().is_none())
            .unwrap_or(layer),
        Entrance::Zoom { .. } => layer,
    };
    let scale_key = NSString::from_str("cast.enter.scale");
    let position_key = NSString::from_str("cast.enter.position");
    let fade_key = NSString::from_str("cast.enter.opacity");
    // Reusing keys replaces an interrupted entrance on a quick close/reopen.
    if reduced {
        layer.removeAnimationForKey(&scale_key);
        layer.removeAnimationForKey(&position_key);
        layer.removeAnimationForKey(&fade_key);
        return Ok(());
    }

    let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    fade.setDuration(0.13);
    fade.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(
        0.2, 0.55, 0.35, 1.,
    )));
    // SAFETY: opacity takes an NSNumber.
    unsafe { fade.setFromValue(Some(&NSNumber::numberWithDouble(0.))) };
    // GPUI runs next-frame callbacks *before* drawing. Keep the presentation
    // transparent through the first draw (Metal can take a while to warm up).
    // The temporary animation expires by itself if drawing is interrupted.
    let hold = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    hold.setDuration(1.);
    // SAFETY: opacity takes an NSNumber.
    unsafe {
        hold.setFromValue(Some(&NSNumber::numberWithDouble(0.)));
        hold.setToValue(Some(&NSNumber::numberWithDouble(0.)));
    }
    layer.addAnimation_forKey(&hold, Some(&fade_key));
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |_, cx| {
            if cx.reduce_motion() {
                layer.removeAnimationForKey(&fade_key);
                return;
            }
            match entrance {
                Entrance::Zoom { center_from_top } => zoom(&layer, flipped, center_from_top, &scale_key, &position_key),
                Entrance::ExpandWidth => expand_width(&layer),
            }
            layer.addAnimation_forKey(&fade, Some(&fade_key));
        });
    });
    Ok(())
}

fn grow(path: &str) -> Retained<CABasicAnimation> {
    let animation = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(path)));
    animation.setDuration(0.30);
    animation.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(
        0.18, 0.72, 0.22, 1.,
    )));
    animation
}

fn zoom(layer: &CALayer, flipped: bool, center_from_top: Option<f64>, scale_key: &NSString, position_key: &NSString) {
    // Animate the scalar directly: a zero-scale transform matrix is singular.
    // The same timing curve for position compensates for AppKit's anchor point.
    let size = layer.bounds().size;
    let start = start_position(
        layer.position(),
        layer.anchorPoint(),
        size.width,
        size.height,
        center_from_top,
        flipped,
    );
    let zoom = grow("transform.scale");
    let position = grow("position");
    // SAFETY: scale takes a number and position a boxed CGPoint.
    unsafe {
        zoom.setFromValue(Some(&NSNumber::numberWithDouble(0.)));
        position.setFromValue(Some(&NSValue::valueWithPoint(start)));
    }
    layer.addAnimation_forKey(&zoom, Some(scale_key));
    layer.addAnimation_forKey(&position, Some(position_key));
}

// Widen an opaque mask around its default centre anchor. The window stays
// full size, so text and glass never stretch and input geometry stays valid.
fn expand_width(layer: &Retained<CALayer>) {
    if layer.mask().is_some() {
        return;
    }
    let mask = CALayer::layer();
    mask.setFrame(layer.bounds());
    mask.setBackgroundColor(Some(&CGColor::new_generic_gray(1., 1.)));
    let width = grow("bounds.size.width");
    // SAFETY: bounds.size.width is scalar. End at the mask's actual width.
    unsafe { width.setFromValue(Some(&NSNumber::numberWithDouble(0.))) };
    let cleanup = {
        let layer = layer.clone();
        let mask = mask.clone();
        RcBlock::new(move || {
            if layer.mask().is_some_and(|current| std::ptr::eq(&*current, &*mask)) {
                // SAFETY: clear only our temporary mask so future resizes are unclipped.
                unsafe { layer.setMask(None) };
            }
        })
    };
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    // SAFETY: the mask is an independent layer. Core Animation copies the
    // completion block, which retains both layers until the reveal finishes.
    unsafe {
        CATransaction::setCompletionBlock(Some(&cleanup));
        layer.setMask(Some(&mask));
    }
    mask.addAnimation_forKey(&width, Some(&NSString::from_str("cast.enter.width")));
    CATransaction::commit();
}

pub fn reveal_glass(layer: &CALayer, reduced: bool) {
    let key = NSString::from_str("cast.panel.opacity");
    if reduced {
        layer.removeAnimationForKey(&key);
        return;
    }
    let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    fade.setDuration(crate::motion::PANEL_DURATION.as_secs_f64());
    // Match 1 - (1 - t)^3 in motion::reveal.
    fade.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(
        1. / 3.,
        1.,
        2. / 3.,
        1.,
    )));
    // SAFETY: opacity takes an NSNumber.
    unsafe { fade.setFromValue(Some(&NSNumber::numberWithDouble(0.3))) };
    layer.addAnimation_forKey(&fade, Some(&key));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bar_opens_in_place_in_either_coordinate_system() {
        let origin = NSPoint::new(0., 0.);
        let start = |flipped| start_position(origin, origin, 760., 500., Some(31.), flipped);
        assert_eq!(start(true), NSPoint::new(380., 31.));
        assert_eq!(start(false), NSPoint::new(380., 469.));
    }

    #[test]
    fn centered_anchor_needs_no_correction_for_full_windows() {
        let position = NSPoint::new(380., 250.);
        assert_eq!(
            start_position(position, NSPoint::new(0.5, 0.5), 760., 500., None, false),
            position
        );
    }
}
