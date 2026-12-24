//! Animate the shared parent of the Metal view, glass and camera layers.
//! Only the presentation changes. AppKit keeps the final window frame,
//! input focus and drawable size throughout the entrance.

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSNumber, NSPoint, NSSize, NSString, NSValue};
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

/// The zoom starts from this scale, not from nothing: the window is already almost its size and settles into
/// it while it fades in, as Spotlight does.
const ZOOM_FROM_SCALE: f64 = 0.94;
const ZOOM_DURATION: f64 = 0.22;

// The launcher may consist of only a search bar at the top of a much taller
// transparent window. Keep the centre of the visible cards fixed during zoom:
// at scale `from`, the layer sits that much of the way back from where a
// zero-scale layer would have to be.
fn start_position(
    position: NSPoint,
    anchor: NSPoint,
    width: f64,
    height: f64,
    top: Option<f64>,
    flipped: bool,
    from: f64,
) -> NSPoint {
    let y = top.unwrap_or(height * 0.5);
    let y = if flipped { y } else { height - y };
    NSPoint::new(
        position.x + (1. - from) * (0.5 - anchor.x) * width,
        position.y + (1. - from) * (y - anchor.y * height),
    )
}

pub fn enter(window: &gpui::Window, reduced: bool, entrance: Entrance) -> Result<(), String> {
    let (layer, flipped) = content_layer(window)?;
    // A titled Notes window has a frame view above its content view. Reveal
    // the traffic lights and title bar with the editor when their frames match.
    let layer = match entrance {
        Entrance::Expand => layer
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
                Entrance::Expand => expand(&layer),
            }
            layer.addAnimation_forKey(&fade, Some(&fade_key));
        });
    });
    Ok(())
}

fn grow(path: &str, duration: f64) -> Retained<CABasicAnimation> {
    let animation = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(path)));
    animation.setDuration(duration);
    animation.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(
        0.18, 0.72, 0.22, 1.,
    )));
    animation
}

fn zoom(layer: &CALayer, flipped: bool, center_from_top: Option<f64>, scale_key: &NSString, position_key: &NSString) {
    // The same timing curve for position compensates for AppKit's anchor point.
    let size = layer.bounds().size;
    let start = start_position(
        layer.position(),
        layer.anchorPoint(),
        size.width,
        size.height,
        center_from_top,
        flipped,
        ZOOM_FROM_SCALE,
    );
    let zoom = grow("transform.scale", ZOOM_DURATION);
    let position = grow("position", ZOOM_DURATION);
    // SAFETY: scale takes a number and position a boxed CGPoint.
    unsafe {
        zoom.setFromValue(Some(&NSNumber::numberWithDouble(ZOOM_FROM_SCALE)));
        position.setFromValue(Some(&NSValue::valueWithPoint(start)));
    }
    layer.addAnimation_forKey(&zoom, Some(scale_key));
    layer.addAnimation_forKey(&position, Some(position_key));
}

// Grow an opaque mask from nothing around its default centre anchor, in width
// and height at once. The window stays full size, so text and glass never
// stretch and input geometry stays valid.
fn expand(layer: &Retained<CALayer>) {
    if layer.mask().is_some() {
        return;
    }
    let mask = CALayer::layer();
    mask.setFrame(layer.bounds());
    mask.setBackgroundColor(Some(&CGColor::new_generic_gray(1., 1.)));
    let size = grow("bounds.size", 0.30);
    // SAFETY: bounds.size takes a boxed CGSize. It ends at the mask's actual size.
    unsafe { size.setFromValue(Some(&NSValue::valueWithSize(NSSize::new(0., 0.)))) };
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
    mask.addAnimation_forKey(&size, Some(&NSString::from_str("cast.enter.size")));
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
        let start = |flipped, from| start_position(origin, origin, 760., 500., Some(31.), flipped, from);
        // From nothing, the corner anchor must sit on the bar's centre.
        assert_eq!(start(true, 0.), NSPoint::new(380., 31.));
        assert_eq!(start(false, 0.), NSPoint::new(380., 469.));
        // From half size, half of that way; from full size, nowhere.
        assert_eq!(start(true, 0.5), NSPoint::new(190., 15.5));
        assert_eq!(start(false, 1.), origin);
    }

    #[test]
    fn centered_anchor_needs_no_correction_for_full_windows() {
        let position = NSPoint::new(380., 250.);
        assert_eq!(
            start_position(position, NSPoint::new(0.5, 0.5), 760., 500., None, false, ZOOM_FROM_SCALE),
            position
        );
    }
}
