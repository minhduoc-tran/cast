//! Animate the shared parent of the Metal view, glass and camera layers.
//! Only the presentation changes. AppKit keeps the final window frame,
//! input focus and drawable size throughout the entrance.

use block2::RcBlock;
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyObject, Bool};
use objc2_core_graphics::CGColor;
use objc2_foundation::{NSNumber, NSPoint, NSRect, NSString, NSValue};
use objc2_quartz_core::{CABasicAnimation, CALayer, CAMediaTiming, CAMediaTimingFunction, CATransaction};

use crate::macos_native_window::{gpui_ns_view, native_window};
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

const BAR_MASK: &str = "cast.enter.bar";
const SHEET_MASK: &str = "cast.enter.sheet";
const EXPAND_MASK: &str = "cast.expand";

/// How long the results take to drop open below the search bar.
const EXPAND_DURATION: f64 = 0.26;

impl Entrance {
    fn duration(self) -> f64 {
        match self {
            Self::Launcher { .. } => 0.30,
            Self::Notes => 0.34,
            Self::Utility => 0.22,
        }
    }

    fn fade_duration(self) -> f64 {
        match self {
            Self::Notes => 0.19,
            Self::Launcher { .. } | Self::Utility => 0.13,
        }
    }
}

fn clear_reveal(layer: &CALayer, only_bar: bool) {
    if let Some(mask) = layer.mask()
        && let Some(name) = mask.name().map(|name| name.to_string())
        && (name == BAR_MASK || (!only_bar && (name == SHEET_MASK || name == EXPAND_MASK)))
    {
        // SAFETY: only detach the mask installed by reveal_width.
        unsafe { layer.setMask(None) };
    }
}

pub fn finish_bar_reveal(window: &gpui::Window) {
    if let Ok((layer, _)) = content_layer(window) {
        clear_reveal(&layer, true);
    }
}

pub fn enter(window: &gpui::Window, reduced: bool, entrance: Entrance) -> Result<(), String> {
    if !matches!(entrance, Entrance::Utility) {
        // Avoid a second, system-provided entrance showing the full window
        // around our animated content. Notes also has a native window frame.
        let native = native_window(window)?;
        const NS_WINDOW_ANIMATION_BEHAVIOR_NONE: isize = 2;
        // SAFETY: this is GPUI's live NSWindow on the main thread.
        unsafe {
            let _: () = msg_send![native, setAnimationBehavior: NS_WINDOW_ANIMATION_BEHAVIOR_NONE];
            if matches!(entrance, Entrance::Notes) {
                let color = objc2::runtime::AnyClass::get(c"NSColor").ok_or("NSColor unavailable")?;
                let clear: *mut AnyObject = msg_send![color, clearColor];
                let _: () = msg_send![native, setOpaque: Bool::NO];
                let _: () = msg_send![native, setBackgroundColor: clear];
            }
        }
    }
    let (layer, flipped) = content_layer(window)?;
    // A titled Notes window has a frame view above its content view. Reveal
    // the traffic lights and title bar with the editor when their frames match.
    let layer = match entrance {
        Entrance::Notes => layer
            .superlayer()
            .filter(|parent| parent.bounds() == layer.frame())
            .unwrap_or(layer),
        Entrance::Launcher { .. } | Entrance::Utility => layer,
    };
    if matches!(entrance, Entrance::Launcher { .. }) {
        clear_reveal(&layer, false);
    }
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
    fade.setDuration(entrance.fade_duration());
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
    // Install the clip while the window is still transparent. Input during
    // the warm-up can then release it before the animation starts.
    let clip = match entrance {
        Entrance::Launcher { bar } => launcher_mask(&layer, bar),
        _ => None,
    };
    window.on_next_frame(move |window, _| {
        window.on_next_frame(move |_, cx| {
            if cx.reduce_motion() {
                layer.removeAnimationForKey(&fade_key);
                clear_reveal(&layer, false);
                return;
            }
            CATransaction::begin();
            CATransaction::setDisableActions(true);
            match entrance {
                Entrance::Launcher { bar } => {
                    if let Some(mask) = clip
                        && layer.mask().is_some_and(|current| std::ptr::eq(&*current, &*mask))
                    {
                        // AppKit has now restored the one-point hidden window.
                        mask.setFrame(reveal_frame(layer.bounds(), flipped, bar.map(|(height, _)| height)));
                        reveal_width(&layer, &mask, entrance);
                    }
                }
                Entrance::Notes | Entrance::Utility => apply_zoom(&layer, entrance, &scale_key, &position_key),
            }
            layer.addAnimation_forKey(&fade, Some(&fade_key));
            CATransaction::commit();
        });
    });
    Ok(())
}

fn grow(path: &str, entrance: Entrance) -> Retained<CABasicAnimation> {
    let animation = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str(path)));
    animation.setDuration(entrance.duration());
    let timing = if !matches!(entrance, Entrance::Utility) {
        // Ease into the first visible frames, then settle without overshoot.
        CAMediaTimingFunction::functionWithControlPoints(0.22, 0.48, 0.24, 1.)
    } else {
        CAMediaTimingFunction::functionWithControlPoints(0.18, 0.72, 0.22, 1.)
    };
    animation.setTimingFunction(Some(&timing));
    animation
}

// The search bar is at the top of an otherwise transparent, full-height
// window. Include its padding so the native shadow is intact at the end.
fn reveal_frame(mut bounds: NSRect, flipped: bool, bar_height: Option<f64>) -> NSRect {
    if let Some(height) = bar_height {
        let height = (height + 2. * f64::from(crate::launcher_layout::LAUNCHER_PADDING)).min(bounds.size.height);
        if !flipped {
            bounds.origin.y += bounds.size.height - height;
        }
        bounds.size.height = height;
    }
    bounds
}

fn launcher_mask(layer: &CALayer, bar: Option<(f64, f64)>) -> Option<Retained<CALayer>> {
    if layer.mask().is_some() {
        return None;
    }
    let mask = CALayer::layer();
    mask.setName(Some(&NSString::from_str(if bar.is_some() { BAR_MASK } else { SHEET_MASK })));
    mask.setFrame(layer.bounds());
    if let Some((_, radius)) = bar {
        mask.setCornerRadius(radius + f64::from(crate::launcher_layout::LAUNCHER_PADDING));
    }
    mask.setBackgroundColor(Some(&CGColor::new_generic_gray(0., 1.)));
    // SAFETY: the independent mask is retained by its parent until cleanup.
    unsafe { layer.setMask(Some(&mask)) };
    Some(mask)
}

// Animate only the mask width about its default centre anchor. The content
// remains at native resolution throughout, including app icons and text.
fn reveal_width(layer: &Retained<CALayer>, mask: &Retained<CALayer>, entrance: Entrance) {
    let width = grow("bounds.size.width", entrance);
    // SAFETY: bounds.size.width is a scalar. The model holds the final width.
    unsafe { width.setFromValue(Some(&NSNumber::numberWithDouble(0.))) };
    let cleanup = {
        let layer = layer.clone();
        let mask = mask.clone();
        RcBlock::new(move || {
            if layer.mask().is_some_and(|current| std::ptr::eq(&*current, &*mask)) {
                // SAFETY: a subsequent open may already own a different mask.
                unsafe { layer.setMask(None) };
            }
        })
    };
    // SAFETY: Core Animation copies the block until this transaction finishes.
    unsafe { CATransaction::setCompletionBlock(Some(&cleanup)) };
    mask.addAnimation_forKey(&width, Some(&NSString::from_str("cast.enter.width")));
}

/// Results (or settings) opening under a bare search bar: clip the window to the bar, then let
/// the clip drop to full height, so the panel slides open from the bar instead of popping in.
/// Like the entrance, only a mask moves; the content stays at native resolution and AppKit's
/// frame, focus and drawable size are untouched.
pub fn reveal_down(window: &gpui::Window, bar_height: f64, radius: f64, reduced: bool) {
    let Ok((layer, flipped)) = content_layer(window) else {
        return;
    };
    // An entrance still running owns the clip; it reveals the panel itself.
    if reduced || layer.mask().is_some() {
        return;
    }
    let bounds = layer.bounds();
    let start = reveal_frame(bounds, flipped, Some(bar_height));
    let mask = CALayer::layer();
    mask.setName(Some(&NSString::from_str(EXPAND_MASK)));
    mask.setBackgroundColor(Some(&CGColor::new_generic_gray(0., 1.)));
    mask.setCornerRadius(radius + f64::from(crate::launcher_layout::LAUNCHER_PADDING));
    // Pin the clip to the window's top edge so it only grows downward.
    mask.setAnchorPoint(NSPoint::new(0.5, if flipped { 0. } else { 1. }));
    CATransaction::begin();
    CATransaction::setDisableActions(true);
    // Held at the bar until the frame that draws the panel: the glass under it is laid out
    // already, and would otherwise show empty for a frame.
    mask.setFrame(start);
    // SAFETY: the independent mask is retained by its parent until cleanup.
    unsafe { layer.setMask(Some(&mask)) };
    CATransaction::commit();
    // GPUI runs next-frame callbacks just before drawing that frame.
    window.on_next_frame(move |_, _| {
        if !layer.mask().is_some_and(|current| std::ptr::eq(&*current, &*mask)) {
            return;
        }
        CATransaction::begin();
        CATransaction::setDisableActions(true);
        mask.setFrame(bounds);
        let height = CABasicAnimation::animationWithKeyPath(Some(&NSString::from_str("bounds.size.height")));
        height.setDuration(EXPAND_DURATION);
        // Quick out of the bar, then a soft settle without overshoot.
        height.setTimingFunction(Some(&CAMediaTimingFunction::functionWithControlPoints(0.2, 0.7, 0.2, 1.)));
        // SAFETY: bounds.size.height is a scalar. The model holds the full height.
        unsafe { height.setFromValue(Some(&NSNumber::numberWithDouble(start.size.height))) };
        let cleanup = {
            let (layer, mask) = (layer.clone(), mask.clone());
            RcBlock::new(move || {
                if layer.mask().is_some_and(|current| std::ptr::eq(&*current, &*mask)) {
                    // SAFETY: a later entrance may already own a different mask.
                    unsafe { layer.setMask(None) };
                }
            })
        };
        // SAFETY: Core Animation copies the block until this transaction finishes.
        unsafe { CATransaction::setCompletionBlock(Some(&cleanup)) };
        mask.addAnimation_forKey(&height, Some(&NSString::from_str("cast.expand.height")));
        CATransaction::commit();
    });
}

fn zoom_origin(position: NSPoint, anchor: NSPoint, bounds: NSRect, from: f64) -> NSPoint {
    NSPoint::new(
        position.x + (1. - from) * (0.5 - anchor.x) * bounds.size.width,
        position.y + (1. - from) * (0.5 - anchor.y) * bounds.size.height,
    )
}

// Notes grows as one complete window on both axes. Position and scale use
// the same curve to keep the centre fixed for any AppKit layer anchor.
fn apply_zoom(layer: &CALayer, entrance: Entrance, scale_key: &NSString, position_key: &NSString) {
    let from = if matches!(entrance, Entrance::Notes) { 0. } else { 0.94 };
    let start = zoom_origin(layer.position(), layer.anchorPoint(), layer.bounds(), from);
    let scale = grow("transform.scale", entrance);
    let position = grow("position", entrance);
    // SAFETY: scale takes a number and position a boxed CGPoint.
    unsafe {
        scale.setFromValue(Some(&NSNumber::numberWithDouble(from)));
        position.setFromValue(Some(&NSValue::valueWithPoint(start)));
    }
    layer.addAnimation_forKey(&scale, Some(scale_key));
    layer.addAnimation_forKey(&position, Some(position_key));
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

    use objc2_foundation::NSSize;

    #[test]
    fn launcher_reveals_at_full_bar_height_in_either_coordinate_system() {
        let bounds = NSRect::new(NSPoint::new(0., 0.), NSSize::new(760., 512.));
        let top = reveal_frame(bounds, true, Some(58.));
        let bottom = reveal_frame(bounds, false, Some(58.));
        assert_eq!(top.size, NSSize::new(760., 74.));
        assert_eq!(bottom.size, top.size);
        assert_eq!(top.origin.y, 0.);
        assert_eq!(bottom.origin.y, 438.);
        assert_eq!(reveal_frame(bounds, false, None), bounds);
    }

    #[test]
    fn notes_grow_about_the_window_centre_for_any_anchor() {
        let origin = NSPoint::new(0., 0.);
        let bounds = NSRect::new(origin, NSSize::new(1120., 680.));
        let centre = NSPoint::new(560., 340.);
        assert_eq!(zoom_origin(origin, origin, bounds, 0.), centre);
        assert_eq!(zoom_origin(centre, NSPoint::new(0.5, 0.5), bounds, 0.), centre);
        assert_eq!(zoom_origin(origin, origin, bounds, 1.), origin);
    }
}
