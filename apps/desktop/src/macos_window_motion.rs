//! Animate the shared parent of the Metal view, glass and camera layers.
//! Only the presentation changes. AppKit keeps the final window frame,
//! input focus and drawable size throughout the entrance.

use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2_foundation::{NSNumber, NSString, NSValue};
use objc2_quartz_core::{
    CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, CATransform3D, NSValueCATransform3DAdditions,
};

use crate::macos_native_window::gpui_ns_view;

fn content_layer(window: &gpui::Window) -> Result<Retained<CALayer>, String> {
    let view = gpui_ns_view(window)?;
    // SAFETY: the window owns both views and GPUI calls us on the main thread.
    unsafe {
        let container: *mut AnyObject = msg_send![view, superview];
        if container.is_null() {
            return Err("GPUI view has no superview".into());
        }
        let _: () = msg_send![container, setWantsLayer: Bool::YES];
        let layer: Option<Retained<CALayer>> = msg_send![container, layer];
        layer.ok_or_else(|| "window content has no layer".into())
    }
}

pub fn enter(window: &gpui::Window, reduced: bool) -> Result<(), String> {
    let layer = content_layer(window)?;
    let scale_key = NSString::from_str("cast.enter.scale");
    let fade_key = NSString::from_str("cast.enter.opacity");
    // Reusing these two keys replaces an interrupted entrance on a quick
    // close/reopen, without disturbing AppKit's own animations.
    if reduced {
        layer.removeAnimationForKey(&scale_key);
        layer.removeAnimationForKey(&fade_key);
        return Ok(());
    }

    // AppKit's anchor isn't necessarily the centre. Compensate in the
    // starting transform instead of moving the anchor or resizing the view.
    let anchor = layer.anchorPoint();
    let size = layer.bounds().size;
    let scale = 0.93;
    let mut start = CATransform3D::new_scale(scale, scale, 1.);
    start.m41 = (0.5 - anchor.x) * size.width * (1. - scale);
    start.m42 = (0.5 - anchor.y) * size.height * (1. - scale);

    let zoom = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("transform")));
    zoom.setDuration(0.22);
    zoom.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(0.18, 0.85, 0.26, 1.)));
    let fade = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("opacity")));
    fade.setDuration(0.14);
    fade.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(0.2, 0.55, 0.35, 1.)));
    // SAFETY: transform takes a boxed CATransform3D and opacity an NSNumber.
    // With only fromValue specified, both finish at the actual layer values.
    unsafe {
        zoom.setFromValue(Some(&NSValue::valueWithCATransform3D(start)));
        fade.setFromValue(Some(&NSNumber::numberWithDouble(0.)));
    }
    layer.addAnimation_forKey(&zoom, Some(&scale_key));
    layer.addAnimation_forKey(&fade, Some(&fade_key));
    Ok(())
}
