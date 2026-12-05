//! Typing ⌘V into the app in front, for "paste the clip". Synthesized key
//! events need the Accessibility permission, and macOS drops them silently
//! while a password field has Secure Input on, so both are checked first.

use std::ffi::c_void;

use objc2::msg_send;
use objc2::runtime::{AnyClass, AnyObject, Bool};
use objc2_foundation::NSString;

/// `kCGEventSourceStateCombinedSessionState`.
const COMBINED_SESSION_STATE: i32 = 0;
/// `kCGHIDEventTap`: as if typed on the keyboard.
const HID_EVENT_TAP: u32 = 0;
/// `kVK_ANSI_V`. A physical key: on Dvorak/Colemak it types another letter.
const KEY_V: u16 = 9;
const FLAG_SHIFT: u64 = 1 << 17;
const FLAG_CONTROL: u64 = 1 << 18;
const FLAG_ALTERNATE: u64 = 1 << 19;
const FLAG_COMMAND: u64 = 1 << 20;

#[link(name = "ApplicationServices", kind = "framework")]
unsafe extern "C" {
    fn AXIsProcessTrusted() -> u8;
    fn AXIsProcessTrustedWithOptions(options: *const c_void) -> u8;
    fn CGEventSourceCreate(state: i32) -> *mut c_void;
    fn CGEventCreateKeyboardEvent(source: *mut c_void, key: u16, key_down: bool) -> *mut c_void;
    fn CGEventSetFlags(event: *mut c_void, flags: u64);
    fn CGEventPost(tap: u32, event: *mut c_void);
    fn CGEventSourceFlagsState(state: i32) -> u64;
}

#[link(name = "Carbon", kind = "framework")]
unsafe extern "C" {
    fn IsSecureEventInputEnabled() -> u8;
}

#[link(name = "CoreFoundation", kind = "framework")]
unsafe extern "C" {
    fn CFRelease(object: *const c_void);
}

pub fn has_accessibility_permission() -> bool {
    // SAFETY: no arguments; reads this process's trust state.
    unsafe { AXIsProcessTrusted() != 0 }
}

/// Shows the system "allow cast to control this computer" prompt (macOS
/// shows it at most once per launch, so asking on every refused paste is fine).
pub fn request_accessibility_permission() {
    let Some(dictionary_class) = AnyClass::get(c"NSDictionary") else {
        return;
    };
    let Some(number_class) = AnyClass::get(c"NSNumber") else {
        return;
    };
    // `kAXTrustedCheckOptionPrompt`, spelled out (it is a C global).
    let key = NSString::from_str("AXTrustedCheckOptionPrompt");
    // SAFETY: autoreleased NSNumber / NSDictionary (toll-free bridged to
    // CFDictionary), used within this call.
    unsafe {
        let yes: *mut AnyObject = msg_send![number_class, numberWithBool: Bool::YES];
        let options: *mut AnyObject = msg_send![dictionary_class, dictionaryWithObject: yes, forKey: &*key];
        AXIsProcessTrustedWithOptions(options.cast());
    }
}

/// A password field (or `sudo` in a terminal) has the keyboard to itself.
pub fn is_secure_input_on() -> bool {
    // SAFETY: no arguments.
    unsafe { IsSecureEventInputEnabled() != 0 }
}

/// ⌘ ⌥ ⌃ ⇧ physically held right now.
pub fn modifiers_held() -> bool {
    // SAFETY: no arguments.
    let flags = unsafe { CGEventSourceFlagsState(COMBINED_SESSION_STATE) };
    flags & (FLAG_SHIFT | FLAG_CONTROL | FLAG_ALTERNATE | FLAG_COMMAND) != 0
}

/// Presses and releases ⌘V.
pub fn post_command_v() -> Result<(), String> {
    // SAFETY: every created CF object is checked, then released once.
    unsafe {
        let source = CGEventSourceCreate(COMBINED_SESSION_STATE);
        if source.is_null() {
            return Err("no event source".into());
        }
        let result = (|| {
            for key_down in [true, false] {
                let event = CGEventCreateKeyboardEvent(source, KEY_V, key_down);
                if event.is_null() {
                    return Err("could not create the key event".to_owned());
                }
                CGEventSetFlags(event, FLAG_COMMAND);
                CGEventPost(HID_EVENT_TAP, event);
                CFRelease(event);
            }
            Ok(())
        })();
        CFRelease(source);
        result
    }
}
