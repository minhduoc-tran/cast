//! "Open at login" through ServiceManagement's `SMAppService.mainApp`
//! (macOS 13+): the app registers itself as a login item, listed under
//! System Settings → General → Login Items. Only a bundled `Cast.app` can;
//! a binary run with `cargo run` reports `Unavailable`.

use objc2::msg_send;
use objc2::rc::autoreleasepool;
use objc2::runtime::{AnyClass, AnyObject, Bool};

#[link(name = "ServiceManagement", kind = "framework")]
unsafe extern "C" {}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum LoginItemStatus {
    Off,
    On,
    /// Registered, but switched off in Login Items: the user has to allow it there.
    NeedsApproval,
    /// Not a bundled app (or macOS before 13).
    Unavailable,
}

/// `SMAppServiceStatus` values.
const STATUS_NOT_REGISTERED: isize = 0;
const STATUS_ENABLED: isize = 1;
const STATUS_REQUIRES_APPROVAL: isize = 2;

pub fn login_item_status() -> LoginItemStatus {
    if !is_bundled_app() {
        return LoginItemStatus::Unavailable;
    }
    autoreleasepool(|_| {
        let Some(service) = main_app_service() else {
            return LoginItemStatus::Unavailable;
        };
        // SAFETY: a live SMAppService.
        let status: isize = unsafe { msg_send![service, status] };
        match status {
            STATUS_ENABLED => LoginItemStatus::On,
            STATUS_REQUIRES_APPROVAL => LoginItemStatus::NeedsApproval,
            STATUS_NOT_REGISTERED => LoginItemStatus::Off,
            _ => LoginItemStatus::Unavailable,
        }
    })
}

/// Registers (`on`) or unregisters the app as a login item.
pub fn set_open_at_login(on: bool) -> Result<(), String> {
    if !is_bundled_app() {
        return Err("only an installed Cast.app can open at login".into());
    }
    autoreleasepool(|_| {
        let service = main_app_service().ok_or("SMAppService unavailable (macOS 13+)")?;
        let mut error: *mut AnyObject = std::ptr::null_mut();
        // SAFETY: a live SMAppService; `error` is an autoreleased NSError out-parameter.
        let done: Bool = unsafe {
            if on {
                msg_send![service, registerAndReturnError: &mut error]
            } else {
                msg_send![service, unregisterAndReturnError: &mut error]
            }
        };
        if done.as_bool() {
            return Ok(());
        }
        Err(error_text(error))
    })
}

fn main_app_service() -> Option<*mut AnyObject> {
    let class = AnyClass::get(c"SMAppService")?;
    // SAFETY: class method returning an autoreleased singleton (or nil).
    let service: *mut AnyObject = unsafe { msg_send![class, mainAppService] };
    (!service.is_null()).then_some(service)
}

fn error_text(error: *mut AnyObject) -> String {
    if error.is_null() {
        return "unknown error".into();
    }
    // SAFETY: a live NSError; its description is an autoreleased NSString.
    unsafe {
        let description: *mut AnyObject = msg_send![error, localizedDescription];
        if description.is_null() {
            return "unknown error".into();
        }
        let utf8: *const std::ffi::c_char = msg_send![description, UTF8String];
        if utf8.is_null() {
            return "unknown error".into();
        }
        std::ffi::CStr::from_ptr(utf8).to_string_lossy().into_owned()
    }
}

/// Running from `Something.app/Contents/MacOS/`.
fn is_bundled_app() -> bool {
    std::env::current_exe().is_ok_and(|path| path.to_string_lossy().contains(".app/Contents/MacOS/"))
}
