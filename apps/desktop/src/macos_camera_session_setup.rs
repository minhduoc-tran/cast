//! Building the capture session behind `Open Camera`: the camera input and
//! the frame output, the preview layer and the view that holds it, and the
//! mirroring of their connections.

use std::ptr;

use objc2::encode::{Encoding, RefEncode};
use objc2::msg_send;
use objc2::rc::Retained;
use objc2::runtime::{AnyClass, AnyObject, Bool};

use crate::launcher_layout::CARD_CORNER_RADIUS;
use crate::macos_camera_devices::{av_constant, rust_string};

/// `CGColorRef`, only passed through (typed so objc2 can check messages).
#[repr(C)]
struct CGColor {
    _private: [u8; 0],
}

// SAFETY: matches `CGColorRef`'s Objective-C encoding.
unsafe impl RefEncode for CGColor {
    const ENCODING_REF: Encoding = Encoding::Pointer(&Encoding::Struct("CGColor", &[]));
}

/// A session reading `device` into `output`.
/// SAFETY: inside an autorelease pool.
pub(crate) unsafe fn configured_session(device: &AnyObject, output: &AnyObject) -> Result<Retained<AnyObject>, String> {
    let session_class = AnyClass::get(c"AVCaptureSession").ok_or("AVFoundation missing")?;
    let input_class = AnyClass::get(c"AVCaptureDeviceInput").ok_or("AVFoundation missing")?;
    unsafe {
        let session: Retained<AnyObject> = msg_send![session_class, new];
        let _: () = msg_send![&*session, beginConfiguration];
        if let Some(preset) = av_constant(c"AVCaptureSessionPresetHigh") {
            let can_set: Bool = msg_send![&*session, canSetSessionPreset: preset];
            if can_set.as_bool() {
                let _: () = msg_send![&*session, setSessionPreset: preset];
            }
        }
        let mut error: *mut AnyObject = ptr::null_mut();
        let input: Option<Retained<AnyObject>> = msg_send![input_class, deviceInputWithDevice: device, error: &mut error];
        let Some(input) = input else {
            let reason = if error.is_null() { String::new() } else { rust_string(msg_send![error, localizedDescription]) };
            return Err(if reason.is_empty() { "the camera can't be opened".into() } else { reason });
        };
        let can_add_input: Bool = msg_send![&*session, canAddInput: &*input];
        let can_add_output: Bool = msg_send![&*session, canAddOutput: output];
        if !can_add_input.as_bool() || !can_add_output.as_bool() {
            return Err("the camera is in use or can't be read".into());
        }
        let _: () = msg_send![&*session, addInput: &*input];
        let _: () = msg_send![&*session, addOutput: output];
        let _: () = msg_send![&*session, commitConfiguration];
        Ok(session)
    }
}

/// SAFETY: inside an autorelease pool.
pub(crate) unsafe fn preview_layer(session: &AnyObject) -> Result<Retained<AnyObject>, String> {
    let layer_class = AnyClass::get(c"AVCaptureVideoPreviewLayer").ok_or("AVFoundation missing")?;
    unsafe {
        let layer: Option<Retained<AnyObject>> = msg_send![layer_class, layerWithSession: session];
        let layer = layer.ok_or("no preview layer")?;
        // Fill the card, cropping the frame's edges rather than letterboxing.
        if let Some(gravity) = av_constant(c"AVLayerVideoGravityResizeAspectFill") {
            let _: () = msg_send![&*layer, setVideoGravity: gravity];
        }
        Ok(layer)
    }
}

/// `NSViewWidthSizable | NSViewHeightSizable`, and the same for a layer
/// (`kCALayerWidthSizable | kCALayerHeightSizable`): follow the window's size.
const FOLLOW_SIZE: u32 = 2 | 16;

/// A layer-backed view with the card's rounded corners, black until the
/// first frame, holding `layer`. Both follow the window as it is resized.
/// SAFETY: main thread, inside an autorelease pool.
pub(crate) unsafe fn preview_view(layer: &AnyObject) -> Result<Retained<AnyObject>, String> {
    let view_class = AnyClass::get(c"NSView").ok_or("AppKit missing")?;
    let color_class = AnyClass::get(c"NSColor").ok_or("AppKit missing")?;
    unsafe {
        let view: Retained<AnyObject> = msg_send![view_class, new];
        let _: () = msg_send![&*view, setWantsLayer: Bool::YES];
        let host: *mut AnyObject = msg_send![&*view, layer];
        if host.is_null() {
            return Err("no backing layer".into());
        }
        let black: *mut AnyObject = msg_send![color_class, blackColor];
        let black: *const CGColor = msg_send![black, CGColor];
        let _: () = msg_send![host, setBackgroundColor: black];
        let _: () = msg_send![host, setCornerRadius: f64::from(CARD_CORNER_RADIUS)];
        let _: () = msg_send![host, setMasksToBounds: Bool::YES];
        let _: () = msg_send![host, addSublayer: layer];
        let _: () = msg_send![&*view, setAutoresizingMask: FOLLOW_SIZE as usize];
        let _: () = msg_send![layer, setAutoresizingMask: FOLLOW_SIZE];
        Ok(view)
    }
}

/// SAFETY: `connection` is nil or a live `AVCaptureConnection`.
pub(crate) unsafe fn set_connection_mirrored(connection: *mut AnyObject, mirrored: bool) {
    if connection.is_null() {
        return;
    }
    unsafe {
        let is_supported: Bool = msg_send![connection, isVideoMirroringSupported];
        if is_supported.as_bool() {
            let _: () = msg_send![connection, setAutomaticallyAdjustsVideoMirroring: Bool::NO];
            let _: () = msg_send![connection, setVideoMirrored: Bool::new(mirrored)];
        }
    }
}
