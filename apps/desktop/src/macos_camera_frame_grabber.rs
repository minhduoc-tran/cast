//! Photos for `Open Camera`, taken from the video itself: an
//! `AVCaptureVideoDataOutput` hands each frame (BGRA) to the grabber on a
//! queue of its own; while a photo is wanted, the next frame is copied out
//! and sent to the launcher.
//!
//! Not `AVCapturePhotoOutput`: adding one to a session makes AVFoundation
//! itself log "class `NSKVONotifying_AVCapturePhotoOutput' not linked into
//! application" on recent macOS (a plain Swift app does too), and its
//! capture call can raise. A frame of the video is also exactly what the
//! preview showed, mirroring included.

use std::ffi::{c_char, c_void};
use std::sync::Arc;
use std::sync::atomic::{AtomicUsize, Ordering};

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyClass, AnyObject, Bool, NSObject, NSObjectProtocol};
use objc2::{AllocAnyThread, DefinedClass, define_class, msg_send};

use crate::camera_capture::{CameraEvent, CameraFrame, PhotoResult};
use crate::macos_camera_devices::av_constant;

/// `kCVPixelFormatType_32BGRA`.
const PIXEL_FORMAT_BGRA: u32 = u32::from_be_bytes(*b"BGRA");
const LOCK_READ_ONLY: u64 = 1;

#[link(name = "CoreMedia", kind = "framework")]
unsafe extern "C" {
    fn CMSampleBufferGetImageBuffer(sample: *mut c_void) -> *mut c_void;
}

#[link(name = "CoreVideo", kind = "framework")]
unsafe extern "C" {
    fn CVPixelBufferLockBaseAddress(buffer: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferUnlockBaseAddress(buffer: *mut c_void, flags: u64) -> i32;
    fn CVPixelBufferGetBaseAddress(buffer: *mut c_void) -> *const u8;
    fn CVPixelBufferGetBytesPerRow(buffer: *mut c_void) -> usize;
    fn CVPixelBufferGetWidth(buffer: *mut c_void) -> usize;
    fn CVPixelBufferGetHeight(buffer: *mut c_void) -> usize;
    fn CVPixelBufferGetPixelFormatType(buffer: *mut c_void) -> u32;
}

unsafe extern "C" {
    /// libdispatch (in libSystem); a dispatch queue is an Objective-C object.
    fn dispatch_queue_create(label: *const c_char, attributes: *const c_void) -> *mut AnyObject;
}

pub(crate) struct GrabberState {
    events: async_channel::Sender<CameraEvent>,
    /// Photos asked for and not yet grabbed.
    wanted: Arc<AtomicUsize>,
}

define_class!(
    // SAFETY: NSObject has no subclassing requirements; no `Drop`.
    #[unsafe(super(NSObject))]
    #[name = "CastCameraFrameGrabber"]
    #[ivars = GrabberState]
    pub(crate) struct FrameGrabber;

    impl FrameGrabber {
        /// `AVCaptureVideoDataOutputSampleBufferDelegate`, for every frame,
        /// on the grabber's queue: nearly free unless a photo is wanted.
        #[unsafe(method(captureOutput:didOutputSampleBuffer:fromConnection:))]
        fn did_output_frame(&self, _output: *mut AnyObject, sample: *mut c_void, _connection: *mut AnyObject) {
            let state = self.ivars();
            let is_wanted = state.wanted.try_update(Ordering::AcqRel, Ordering::Acquire, |n| n.checked_sub(1)).is_ok();
            if is_wanted {
                // SAFETY: AVFoundation's sample buffer, valid during this call.
                let frame = unsafe { copy_frame(sample) };
                let _ = state.events.try_send(CameraEvent::Photo(frame));
            }
        }
    }

    unsafe impl NSObjectProtocol for FrameGrabber {}
);

impl FrameGrabber {
    fn new(events: async_channel::Sender<CameraEvent>, wanted: Arc<AtomicUsize>) -> Retained<Self> {
        let this = Self::alloc().set_ivars(GrabberState { events, wanted });
        // SAFETY: NSObject's designated initializer.
        unsafe { msg_send![super(this), init] }
    }
}

/// A video output sending BGRA frames to a new grabber, on its own queue;
/// `wanted` counts the photos asked for.
/// SAFETY: inside an autorelease pool.
pub(crate) unsafe fn frame_output(
    events: async_channel::Sender<CameraEvent>,
    wanted: Arc<AtomicUsize>,
) -> Result<(Retained<AnyObject>, Retained<FrameGrabber>), String> {
    let output_class = AnyClass::get(c"AVCaptureVideoDataOutput").ok_or("AVFoundation missing")?;
    let number_class = AnyClass::get(c"NSNumber").ok_or("Foundation missing")?;
    let dictionary_class = AnyClass::get(c"NSDictionary").ok_or("Foundation missing")?;
    let format_key = av_constant(c"kCVPixelBufferPixelFormatTypeKey").ok_or("CoreVideo missing")?;
    unsafe {
        let output: Retained<AnyObject> = msg_send![output_class, new];
        let format: *mut AnyObject = msg_send![number_class, numberWithUnsignedInt: PIXEL_FORMAT_BGRA];
        let settings: *mut AnyObject = msg_send![dictionary_class, dictionaryWithObject: format, forKey: format_key];
        let _: () = msg_send![&*output, setVideoSettings: settings];
        let _: () = msg_send![&*output, setAlwaysDiscardsLateVideoFrames: Bool::YES];
        let queue = dispatch_queue_create(c"cast.camera.frames".as_ptr(), std::ptr::null());
        let queue = Retained::from_raw(queue).ok_or("no dispatch queue")?;
        let grabber = FrameGrabber::new(events, wanted);
        let _: () = msg_send![&*output, setSampleBufferDelegate: &*grabber, queue: &*queue];
        Ok((output, grabber))
    }
}

/// The frame in `sample` as RGBA rows.
/// SAFETY: `sample` is a live `CMSampleBuffer`.
unsafe fn copy_frame(sample: *mut c_void) -> PhotoResult {
    autoreleasepool(|_| unsafe {
        let buffer = CMSampleBufferGetImageBuffer(sample);
        if buffer.is_null() || CVPixelBufferGetPixelFormatType(buffer) != PIXEL_FORMAT_BGRA {
            return Err("no BGRA frame".into());
        }
        if CVPixelBufferLockBaseAddress(buffer, LOCK_READ_ONLY) != 0 {
            return Err("the frame can't be read".into());
        }
        let (width, height) = (CVPixelBufferGetWidth(buffer), CVPixelBufferGetHeight(buffer));
        let (base, row_bytes) = (CVPixelBufferGetBaseAddress(buffer), CVPixelBufferGetBytesPerRow(buffer));
        let frame = (!base.is_null() && width > 0 && height > 0 && row_bytes >= width * 4).then(|| {
            let mut rgba = Vec::with_capacity(width * height * 4);
            for row in 0..height {
                let pixels = std::slice::from_raw_parts(base.add(row * row_bytes), width * 4);
                rgba.extend(pixels.as_chunks::<4>().0.iter().flat_map(|&[b, g, r, _]| [r, g, b, 255]));
            }
            CameraFrame { width: width as u32, height: height as u32, rgba }
        });
        CVPixelBufferUnlockBaseAddress(buffer, LOCK_READ_ONLY);
        frame.ok_or_else(|| "empty frame".into())
    })
}
