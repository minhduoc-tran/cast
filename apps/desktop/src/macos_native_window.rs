//! Small AppKit helpers for things GPUI does not expose: reaching the native
//! NSView/NSWindow, pinning the light/dark appearance, dropping the window
//! frame, and running as a menu-bar-less "accessory" app.

use objc2::msg_send;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSString;
use raw_window_handle::{HasWindowHandle, RawWindowHandle};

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

/// No Dock icon and no menu bar, like other launchers: the app lives behind
/// its global hotkey. Only call this once that hotkey is registered, or the
/// hidden launcher could not be brought back. (Not gpui's
/// `App::set_activation_policy`: that also marks the app as headless.)
pub fn use_accessory_activation_policy() -> Result<(), String> {
    const NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY: isize = 1;
    let app_class = AnyClass::get(c"NSApplication").ok_or("NSApplication class not found")?;
    // SAFETY: main thread; `sharedApplication` is the live NSApp.
    unsafe {
        let app: *mut AnyObject = msg_send![app_class, sharedApplication];
        let changed: Bool = msg_send![app, setActivationPolicy: NS_APPLICATION_ACTIVATION_POLICY_ACCESSORY];
        if !changed.as_bool() {
            return Err("NSApp refused the accessory activation policy".into());
        }
    }
    Ok(())
}

/// Drops the system window frame (title area, rim highlight), leaving only what
/// GPUI and the glass draw. GPUI's NSWindow subclass still answers YES to
/// `canBecomeKeyWindow`, so the borderless window keeps keyboard focus.
pub fn make_borderless(window: &gpui::Window) -> Result<(), String> {
    const NS_WINDOW_STYLE_MASK_BORDERLESS: usize = 0;
    let gpui_view = gpui_ns_view(window)?;
    let ns_window = gpui_ns_window(window)?;
    // SAFETY: main thread; `ns_window` is GPUI's live NSWindow.
    unsafe {
        let _: () = msg_send![ns_window, setStyleMask: NS_WINDOW_STYLE_MASK_BORDERLESS];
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

