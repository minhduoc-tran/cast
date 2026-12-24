//! Small AppKit helpers for things GPUI does not expose: reaching the native
//! NSView/NSWindow, pinning the light/dark appearance, dropping the window
//! frame, and running as a menu-bar-less "accessory" app.

use objc2::msg_send;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::{NSPoint, NSRect, NSSize, NSString};
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

/// GPUI respects its reduce-motion flag but doesn't read it from AppKit.
pub fn reduce_motion() -> bool {
    let Some(class) = AnyClass::get(c"NSWorkspace") else { return false };
    // SAFETY: called on the main thread, sharedWorkspace is owned by AppKit.
    unsafe {
        let workspace: *mut AnyObject = msg_send![class, sharedWorkspace];
        let reduced: Bool = msg_send![workspace, accessibilityDisplayShouldReduceMotion];
        reduced.as_bool()
    }
}

/// The NSView GPUI renders into (its Metal-backed view).
pub fn gpui_ns_view(window: &gpui::Window) -> Result<*mut AnyObject, String> {
    // Fully qualified: gpui's inherent `Window::window_handle()` shadows the trait method.
    let handle = HasWindowHandle::window_handle(window).map_err(|error| error.to_string())?;
    let RawWindowHandle::AppKit(appkit) = handle.as_raw() else {
        return Err("not an AppKit window".into());
    };
    Ok(appkit.ns_view.as_ptr().cast::<AnyObject>())
}

fn gpui_ns_window(window: &gpui::Window) -> Result<*mut AnyObject, String> {
    let view = gpui_ns_view(window)?;
    // SAFETY: main thread; `view` is a live NSView owned by GPUI.
    let ns_window: *mut AnyObject = unsafe { msg_send![view, window] };
    if ns_window.is_null() {
        return Err("GPUI view is not in a window".into());
    }
    Ok(ns_window)
}

/// Pins the window to Dark Aqua or Aqua to match the theme. Without it the
/// glass follows the *system* light/dark setting while the theme picks its own
/// text colour, so the wrong desktop mode gives light-on-light text.
pub fn set_window_appearance(window: &gpui::Window, dark: bool) -> Result<(), String> {
    let ns_window = gpui_ns_window(window)?;
    let appearance_class = AnyClass::get(c"NSAppearance").ok_or("NSAppearance class not found")?;
    let name = NSString::from_str(if dark { "NSAppearanceNameDarkAqua" } else { "NSAppearanceNameAqua" });

    // SAFETY: main thread; `appearanceNamed:` returns an autoreleased object.
    unsafe {
        let appearance: *mut AnyObject = msg_send![appearance_class, appearanceNamed: &*name];
        let _: () = msg_send![ns_window, setAppearance: appearance];
    }
    Ok(())
}

/// Shows the launcher on whichever Space is active (and over full-screen
/// apps) instead of switching the user back to the Space it was created on.
pub fn follow_active_space(window: &gpui::Window) -> Result<(), String> {
    const MOVE_TO_ACTIVE_SPACE: usize = 1 << 1;
    const FULL_SCREEN_AUXILIARY: usize = 1 << 8;
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    unsafe {
        let _: () = msg_send![ns_window, setCollectionBehavior: MOVE_TO_ACTIVE_SPACE | FULL_SCREEN_AUXILIARY];
    }
    Ok(())
}

/// GPUI asks for triple buffering (3 drawables). Each drawable of this
/// 760×500 window is ~6 MB at 2×, and a launcher redraws far too rarely to
/// need the third, so cap it at 2 (the minimum Core Animation allows).
pub fn limit_drawable_count(window: &gpui::Window) -> Result<(), String> {
    const MAX_DRAWABLES: usize = 2;
    let view = gpui_ns_view(window)?;
    // SAFETY: main thread; GPUI's view is layer-backed by a CAMetalLayer, and
    // we check the selector before sending it.
    unsafe {
        let layer: *mut AnyObject = msg_send![view, layer];
        if layer.is_null() {
            return Err("GPUI view has no layer".into());
        }
        let responds: Bool = msg_send![layer, respondsToSelector: objc2::sel!(setMaximumDrawableCount:)];
        if !responds.as_bool() {
            return Err("layer is not a CAMetalLayer".into());
        }
        let _: () = msg_send![layer, setMaximumDrawableCount: MAX_DRAWABLES];
    }
    Ok(())
}

/// Shrinks the window to `height` points while keeping its top edge where it
/// is, and returns its full frame (see [`center_on_mouse_screen`]).
pub fn shrink_window_keeping_top(window: &gpui::Window, height: f64) -> Result<NSRect, String> {
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow. AppKit frames
    // are bottom-left based, so keeping the top means raising the origin.
    unsafe {
        let frame: NSRect = msg_send![ns_window, frame];
        let top = frame.origin.y + frame.size.height;
        let shrunk = NSRect::new(NSPoint::new(frame.origin.x, top - height), NSSize::new(frame.size.width, height));
        let _: () = msg_send![ns_window, setFrame: shrunk, display: Bool::NO];
        Ok(frame)
    }
}

/// Puts the window, at `size` (its own if `None`), in the middle of the
/// screen the mouse is on, clear of the menu bar and Dock: the launcher
/// comes up where the user is looking, and fits a screen that changed
/// resolution since it was last shown.
pub fn center_on_mouse_screen(window: &gpui::Window, size: Option<NSSize>) -> Result<(), String> {
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: GPUI's live NSWindow, on the main thread.
    unsafe { center_native_window_on_mouse_screen(ns_window, size) }
}

/// The NSWindow behind `window`, for [`center_native_window_on_mouse_screen`]
/// outside a GPUI update.
pub fn native_window(window: &gpui::Window) -> Result<*mut AnyObject, String> {
    gpui_ns_window(window)
}

/// The window's size in points (its frame: the launcher has no title bar).
pub fn window_size(window: &gpui::Window) -> Result<NSSize, String> {
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    let frame: NSRect = unsafe { msg_send![ns_window, frame] };
    Ok(frame.size)
}

/// [`center_on_mouse_screen`] on a native window. Resizing from inside a
/// GPUI update leaves GPUI at the old size (its resize handler can't get in
/// then), so a resize while the window is up runs outside one.
///
/// # Safety
/// Main thread; `ns_window` is a live NSWindow.
pub unsafe fn center_native_window_on_mouse_screen(
    ns_window: *mut AnyObject,
    size: Option<NSSize>,
) -> Result<(), String> {
    let screen_class = AnyClass::get(c"NSScreen").ok_or("NSScreen class not found")?;
    let event_class = AnyClass::get(c"NSEvent").ok_or("NSEvent class not found")?;
    // SAFETY: the caller's; the screens array and its items are autoreleased
    // objects read in place. All frames are in AppKit's global, bottom-left
    // based coordinates.
    unsafe {
        let frame: NSRect = msg_send![ns_window, frame];
        let size = size.unwrap_or(frame.size);
        let mouse: NSPoint = msg_send![event_class, mouseLocation];
        let screens: *mut AnyObject = msg_send![screen_class, screens];
        let count: usize = if screens.is_null() { 0 } else { msg_send![screens, count] };
        let mut screen: *mut AnyObject = std::ptr::null_mut();
        for index in 0..count {
            let candidate: *mut AnyObject = msg_send![screens, objectAtIndex: index];
            let bounds: NSRect = msg_send![candidate, frame];
            let (left, bottom) = (bounds.origin.x, bounds.origin.y);
            let (right, top) = (left + bounds.size.width, bottom + bounds.size.height);
            if (left..=right).contains(&mouse.x) && (bottom..=top).contains(&mouse.y) {
                screen = candidate;
                break;
            }
        }
        if screen.is_null() {
            screen = msg_send![screen_class, mainScreen];
        }
        if screen.is_null() {
            return Err("no screen to show the window on".into());
        }
        let visible: NSRect = msg_send![screen, visibleFrame];
        let origin = NSPoint::new(
            (visible.origin.x + (visible.size.width - size.width) / 2.).round(),
            (visible.origin.y + (visible.size.height - size.height) / 2.).round(),
        );
        let _: () = msg_send![ns_window, setFrame: NSRect::new(origin, size), display: Bool::NO];
    }
    Ok(())
}

/// cast's icon (`assets/cast-icon.svg`, as a PNG) for the Dock while there
/// is one (no global hotkey), ⌘Tab and system dialogs: a bare binary run with
/// `cargo run` would otherwise show the generic executable icon.
pub fn set_app_icon() -> Result<(), String> {
    static ICON_PNG: &[u8] = include_bytes!("../assets/cast-icon-512.png");
    let app_class = AnyClass::get(c"NSApplication").ok_or("NSApplication class not found")?;
    let data_class = AnyClass::get(c"NSData").ok_or("NSData class not found")?;
    let image_class = AnyClass::get(c"NSImage").ok_or("NSImage class not found")?;
    objc2::rc::autoreleasepool(|_| {
        // SAFETY: main thread; `ICON_PNG` is static, so the NSData may point at it
        // without copying; the image is alloc/init'd and handed to NSApp, which retains it.
        unsafe {
            let bytes = ICON_PNG.as_ptr().cast::<std::ffi::c_void>();
            let data: *mut AnyObject =
                msg_send![data_class, dataWithBytesNoCopy: bytes, length: ICON_PNG.len(), freeWhenDone: Bool::NO];
            let image: *mut AnyObject = msg_send![image_class, alloc];
            let image: *mut AnyObject = msg_send![image, initWithData: data];
            if image.is_null() {
                return Err("the icon PNG could not be read".to_owned());
            }
            let app: *mut AnyObject = msg_send![app_class, sharedApplication];
            let _: () = msg_send![app, setApplicationIconImage: image];
            let _: () = msg_send![image, release];
        }
        Ok(())
    })
}

/// No Dock icon and no menu bar, like other launchers: the app lives behind
/// its global hotkey. Only call this once that hotkey is registered, or the
/// hidden launcher could not be brought back. (Not gpui's
/// `App::set_activation_policy`: that also marks the app as headless.)
pub fn use_accessory_activation_policy() -> Result<(), String> {
    show_in_dock(false)
}

/// In the Dock and in ⌘⇥ like any app (`true`), or not (the accessory policy, `false`). While the notes
/// window is open cast shows there: another app's windows may cover it, and that is the way back to it.
pub fn show_in_dock(shown: bool) -> Result<(), String> {
    const NS_APPLICATION_ACTIVATION_POLICY_REGULAR: isize = 0;
    const NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY: isize = 1;
    let wanted =
        if shown { NS_APPLICATION_ACTIVATION_POLICY_REGULAR } else { NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY };
    let app_class = AnyClass::get(c"NSApplication").ok_or("NSApplication class not found")?;
    // SAFETY: main thread; `sharedApplication` is the live NSApp.
    unsafe {
        let app: *mut AnyObject = msg_send![app_class, sharedApplication];
        // Already so (Cast.app's `LSUIElement` is accessory): setting it again is refused.
        let current: isize = msg_send![app, activationPolicy];
        if current == wanted {
            return Ok(());
        }
        let changed: Bool = msg_send![app, setActivationPolicy: wanted];
        if !changed.as_bool() {
            return Err(format!("NSApp refused activation policy {wanted}"));
        }
    }
    Ok(())
}

/// Drops the system window frame (title area, rim highlight), leaving only what
/// GPUI and the glass draw. GPUI's NSWindow subclass still answers YES to
/// `canBecomeKeyWindow`, so the borderless window keeps keyboard focus.
pub fn make_borderless(window: &gpui::Window) -> Result<(), String> {
    // The one bit kept: the launcher's panel takes the keys without
    // activating cast (see `WindowKind::PopUp`).
    const NS_WINDOW_STYLE_MASK_NONACTIVATING_PANEL: usize = 1 << 7;
    let gpui_view = gpui_ns_view(window)?;
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    unsafe {
        let mask: usize = msg_send![ns_window, styleMask];
        let _: () = msg_send![ns_window, setStyleMask: mask & NS_WINDOW_STYLE_MASK_NONACTIVATING_PANEL];
        // Changing the style mask rebuilds the window frame and resets the first
        // responder to the window itself. GPUI receives typed text through its
        // view (NSTextInputClient), so hand first responder back to it, or
        // keystrokes never reach the search input.
        let _: Bool = msg_send![ns_window, makeFirstResponder: gpui_view];
        // No window shadow: GPUI keeps the transparent background at alpha
        // 0.0001, so AppKit traces the shadow from the whole window rectangle,
        // and through the transparent gaps it shows up as a dark slab behind
        // the cards. The per-card glass already separates them from the desktop.
        let _: () = msg_send![ns_window, setHasShadow: Bool::NO];
    }
    Ok(())
}



/// Keeps the window above other apps' windows (`NSFloatingWindowLevel`)
/// until it is closed: the camera, like a small mirror; the launcher, over
/// a full-screen video too (its panel is on every Space, see
/// `WindowKind::PopUp`). It stays when cast loses focus: cast hides it.
pub fn float_above_other_apps(window: &gpui::Window) -> Result<(), String> {
    set_floating(window, true)?;
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    unsafe {
        let _: () = msg_send![ns_window, setHidesOnDeactivate: Bool::NO];
    }
    Ok(())
}

/// Floating, or back at the normal level, e.g. under the folder picker
/// (a normal-level panel) while it is open.
pub fn set_floating(window: &gpui::Window, floating: bool) -> Result<(), String> {
    const NS_NORMAL_WINDOW_LEVEL: isize = 0;
    const NS_FLOATING_WINDOW_LEVEL: isize = 3;
    let ns_window = gpui_ns_window(window)?;
    let level = if floating { NS_FLOATING_WINDOW_LEVEL } else { NS_NORMAL_WINDOW_LEVEL };
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    unsafe {
        let _: () = msg_send![ns_window, setLevel: level];
    }
    Ok(())
}

/// Clicks go through the window to what is under it: the hidden launcher,
/// a 1-point strip floating over every app, must not catch them.
pub fn set_click_through(window: &gpui::Window, click_through: bool) -> Result<(), String> {
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    unsafe {
        let _: () = msg_send![ns_window, setIgnoresMouseEvents: Bool::new(click_through)];
    }
    Ok(())
}

/// Lets the borderless camera window be resized from its edges, keeping
/// `aspect` (width, height) and at least `min_width` wide.
pub fn make_resizable(window: &gpui::Window, min_width: f64, aspect: (f64, f64)) -> Result<(), String> {
    const NS_WINDOW_STYLE_MASK_RESIZABLE: usize = 1 << 3;
    let gpui_view = gpui_ns_view(window)?;
    let ns_window = gpui_ns_window(window)?;
    let (aspect_width, aspect_height) = aspect;
    let min_size = NSSize::new(min_width, min_width * aspect_height / aspect_width);
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    unsafe {
        let mask: usize = msg_send![ns_window, styleMask];
        let _: () = msg_send![ns_window, setStyleMask: mask | NS_WINDOW_STYLE_MASK_RESIZABLE];
        // As in `make_borderless`: the style change takes first responder away.
        let _: Bool = msg_send![ns_window, makeFirstResponder: gpui_view];
        let _: () = msg_send![ns_window, setContentMinSize: min_size];
        let _: () = msg_send![ns_window, setContentAspectRatio: NSSize::new(aspect_width, aspect_height)];
    }
    Ok(())
}
