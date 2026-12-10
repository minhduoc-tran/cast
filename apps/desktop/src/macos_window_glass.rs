//! Liquid Glass under a whole window (the notes window), like the launcher's cards (see `macos_glass_backdrop`):
//! one `NSGlassEffectView` under GPUI's view, sized with the window. The window's background must be transparent;
//! GPUI then paints the theme's tint at its see-through on top, so the window follows the transparency slider.
//!
//! (gpui-ce's own `MacosWindowBackground::Blurred` can't be used: its view passes an `NSColor` where Core
//! Animation wants a `CGColor`, which aborts the app in debug builds.)

use objc2::msg_send;
use objc2::runtime::AnyObject;
use objc2_foundation::NSRect;

use crate::macos_glass_backdrop::{glass_effect_view_class, new_glass_view_below, srgb_color};
use crate::macos_native_window::gpui_ns_view;

/// A titled window's rounded corners on macOS 26+ (the glass is clipped to them).
const WINDOW_CORNER_RADIUS: f64 = 16.;
/// `NSViewWidthSizable | NSViewHeightSizable`: the glass follows the window's size.
const FOLLOW_WINDOW_SIZE: u64 = 2 | 16;

pub struct WindowGlass {
    /// Unretained: the window's content view retains it for the window's life.
    view: *mut AnyObject,
}

impl WindowGlass {
    /// `false` before macOS 26 (no Liquid Glass): the window then keeps an opaque background.
    pub fn is_supported() -> bool {
        glass_effect_view_class().is_some()
    }

    /// `tint` is sRGB `(red, green, blue, alpha)` in 0.0..=1.0.
    pub fn install(window: &gpui::Window, tint: (f64, f64, f64, f64)) -> Result<Self, String> {
        let glass_class = glass_effect_view_class().ok_or("NSGlassEffectView needs macOS 26+")?;
        let gpui_view = gpui_ns_view(window)?;
        // SAFETY: main thread; `gpui_view` is GPUI's live NSView, its superview the window's content.
        unsafe {
            let container: *mut AnyObject = msg_send![gpui_view, superview];
            if container.is_null() {
                return Err("GPUI view has no superview".into());
            }
            let view = new_glass_view_below(glass_class, container, gpui_view, tint, WINDOW_CORNER_RADIUS)?;
            let bounds: NSRect = msg_send![container, bounds];
            let _: () = msg_send![view, setFrame: bounds];
            let _: () = msg_send![view, setAutoresizingMask: FOLLOW_WINDOW_SIZE];
            Ok(Self { view })
        }
    }

    /// The theme changed.
    pub fn set_tint(&self, tint: (f64, f64, f64, f64)) {
        let Some(color) = srgb_color(tint) else { return };
        // SAFETY: main thread; the view lives as long as the window, and this with it.
        unsafe {
            let _: () = msg_send![self.view, setTintColor: color];
        }
    }
}
