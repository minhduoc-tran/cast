//! The cameras AVFoundation sees and whether cast may use them, for the
//! `Open Camera` command (the preview itself is `macos_camera_preview`).
//!
//! AVFoundation's string constants are looked up at run time (`dlsym`):
//! some only exist on newer macOS (external and Continuity cameras, 14+),
//! and a missing one is skipped instead of failing to launch.

use std::ffi::{CStr, c_char};

use objc2::msg_send;
use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Bool};

use crate::camera_capture::{Camera, CameraAccess};

#[link(name = "AVFoundation", kind = "framework")]
unsafe extern "C" {
    /// `AVMediaTypeVideo` (macOS 10.7+). Also what links the framework.
    static AVMediaTypeVideo: *mut AnyObject;
}

/// Built-in, USB / display and iPhone (Continuity) cameras. The Desk View
/// camera is left out: it is a crop of the iPhone's, not a camera to face.
const CAMERA_TYPES: [&CStr; 3] = [
    c"AVCaptureDeviceTypeBuiltInWideAngleCamera",
    c"AVCaptureDeviceTypeExternal",
    c"AVCaptureDeviceTypeContinuityCamera",
];

pub(crate) fn media_type_video() -> *mut AnyObject {
    // SAFETY: an immutable NSString constant AVFoundation exports.
    unsafe { AVMediaTypeVideo }
}

/// An AVFoundation `NSString *` constant by name, if this macOS has it.
pub(crate) fn av_constant(name: &CStr) -> Option<*mut AnyObject> {
    // SAFETY: `dlsym` only looks the name up; a found symbol is the address
    // of an `NSString *const` that AVFoundation set when it loaded.
    unsafe {
        let symbol = libc::dlsym(libc::RTLD_DEFAULT, name.as_ptr());
        let value = (!symbol.is_null()).then(|| *symbol.cast::<*mut AnyObject>())?;
        (!value.is_null()).then_some(value)
    }
}

/// An `NSString` (or nil) as Rust text.
/// SAFETY: `string` is nil or a live NSString, inside an autorelease pool.
pub(crate) unsafe fn rust_string(string: *mut AnyObject) -> String {
    if string.is_null() {
        return String::new();
    }
    let text: *const c_char = unsafe { msg_send![string, UTF8String] };
    if text.is_null() { String::new() } else { unsafe { CStr::from_ptr(text) }.to_string_lossy().into_owned() }
}

pub fn camera_access() -> CameraAccess {
    let Some(device_class) = AnyClass::get(c"AVCaptureDevice") else {
        return CameraAccess::Denied;
    };
    // SAFETY: class method taking a media type, returning an NSInteger.
    let status: isize = unsafe { msg_send![device_class, authorizationStatusForMediaType: media_type_video()] };
    match status {
        0 => CameraAccess::NotAsked,
        3 => CameraAccess::Granted,
        _ => CameraAccess::Denied,
    }
}

/// Asks macOS (it shows its dialog once); the answer comes on the channel.
pub fn request_camera_access() -> async_channel::Receiver<bool> {
    let (sender, receiver) = async_channel::bounded(1);
    let Some(device_class) = AnyClass::get(c"AVCaptureDevice") else {
        let _ = sender.try_send(false);
        return receiver;
    };
    // Called once, on a queue of AVFoundation's choosing.
    let answered = block2::RcBlock::new(move |granted: Bool| {
        let _ = sender.try_send(granted.as_bool());
    });
    // SAFETY: the method copies the block, which lives as long as it needs.
    unsafe {
        let _: () =
            msg_send![device_class, requestAccessForMediaType: media_type_video(), completionHandler: &*answered];
    }
    receiver
}

/// Every camera, the system's default first.
pub fn list_cameras() -> Vec<Camera> {
    autoreleasepool(|_| {
        // SAFETY: main or any thread; all objects stay alive in the pool.
        let mut cameras = unsafe { discovered_cameras() }.unwrap_or_default();
        if let Some(default) = unsafe { default_camera_id() }
            && let Some(index) = cameras.iter().position(|camera| camera.id == default)
        {
            let camera = cameras.remove(index);
            cameras.insert(0, camera);
        }
        cameras
    })
}

/// SAFETY: inside an autorelease pool.
unsafe fn discovered_cameras() -> Option<Vec<Camera>> {
    let discovery_class = AnyClass::get(c"AVCaptureDeviceDiscoverySession")?;
    let array_class = AnyClass::get(c"NSArray")?;
    let types: Vec<*mut AnyObject> = CAMERA_TYPES.iter().filter_map(|name| av_constant(name)).collect();
    unsafe {
        let types: *mut AnyObject = msg_send![array_class, arrayWithObjects: types.as_ptr(), count: types.len()];
        // Position 0: front, back or unspecified alike.
        let discovery: *mut AnyObject = msg_send![
            discovery_class,
            discoverySessionWithDeviceTypes: types,
            mediaType: media_type_video(),
            position: 0isize
        ];
        if discovery.is_null() {
            return None;
        }
        let devices: *mut AnyObject = msg_send![discovery, devices];
        let count: usize = if devices.is_null() { 0 } else { msg_send![devices, count] };
        let cameras = (0..count).map(|index| {
            let device: *mut AnyObject = msg_send![devices, objectAtIndex: index];
            let id: *mut AnyObject = msg_send![device, uniqueID];
            let name: *mut AnyObject = msg_send![device, localizedName];
            Camera { id: rust_string(id), name: rust_string(name) }
        });
        Some(cameras.collect())
    }
}

/// SAFETY: inside an autorelease pool.
unsafe fn default_camera_id() -> Option<String> {
    let device_class = AnyClass::get(c"AVCaptureDevice")?;
    let device: *mut AnyObject = unsafe { msg_send![device_class, defaultDeviceWithMediaType: media_type_video()] };
    (!device.is_null()).then(|| unsafe { rust_string(msg_send![device, uniqueID]) })
}

/// The device with `id`, if it is still connected.
/// SAFETY: inside an autorelease pool.
pub(crate) unsafe fn camera_device(id: &str) -> Option<Retained<AnyObject>> {
    let device_class = AnyClass::get(c"AVCaptureDevice")?;
    let id = objc2_foundation::NSString::from_str(id);
    unsafe { msg_send![device_class, deviceWithUniqueID: &*id] }
}
