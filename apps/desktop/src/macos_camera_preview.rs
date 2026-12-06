//! A live camera preview for the `Open Camera` command, and photos from it.
//!
//! AVFoundation's preview layer draws the frames itself, in a native view
//! under GPUI's Metal view (like the glass, see `macos_glass_backdrop`):
//! frames never go through GPUI, which only draws the card's border and
//! footer over the transparent middle. Mirroring is set on the capture
//! connections, so a photo (a frame of the video, see
//! `macos_camera_frame_grabber`) is what the preview showed.
//!
//! Starting and stopping a capture session blocks for a while, so each
//! session has a worker thread that does both, in order.

use std::sync::Arc;
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::mpsc;

use objc2::rc::{Retained, autoreleasepool};
use objc2::runtime::{AnyObject, Bool};
use objc2::msg_send;
use objc2_foundation::NSRect;

use crate::camera_capture::CameraEvent;
use crate::launcher_layout::CardRect;
use crate::macos_camera_devices::{camera_device, media_type_video};
use crate::macos_camera_frame_grabber::{FrameGrabber, frame_output};
use crate::macos_camera_session_setup::{configured_session, preview_layer, preview_view, set_connection_mirrored};
use crate::macos_glass_backdrop::{NS_WINDOW_BELOW, place};
use crate::macos_native_window::gpui_ns_view;


/// The capture session, moved to its worker thread (sessions are thread-safe),
/// with the frame grabber, kept until the session has stopped calling it.
struct SessionHandle(Retained<AnyObject>, #[allow(dead_code)] Retained<FrameGrabber>);
// SAFETY: `AVCaptureSession` may be started and stopped from any thread.
unsafe impl Send for SessionHandle {}

/// Numbers each preview, for [`CameraEvent`].
static NEXT_PREVIEW_ID: AtomicU64 = AtomicU64::new(1);

/// One camera, running while this lives. Main thread only.
pub struct CameraPreview {
    id: u64,
    /// Also the worker's; read here only to ask whether it runs.
    session: Retained<AnyObject>,
    view: Retained<AnyObject>,
    preview_layer: Retained<AnyObject>,
    frame_output: Retained<AnyObject>,
    /// Photos asked for, that the grabber takes from the next frames.
    wanted_photos: Arc<AtomicUsize>,
    /// `false` (or dropping it) stops the session; its thread then ends.
    worker: mpsc::Sender<bool>,
}

impl CameraPreview {
    /// Starts camera `camera_id` in a view at `rect` under GPUI's content;
    /// `events` hears when it runs and gets the photos.
    pub fn start(
        window: &gpui::Window,
        camera_id: &str,
        rect: CardRect,
        mirrored: bool,
        events: async_channel::Sender<CameraEvent>,
    ) -> Result<Self, String> {
        autoreleasepool(|_| {
            // SAFETY: inside the pool; the device lives while the session uses it.
            let device = unsafe { camera_device(camera_id) }.ok_or("camera not found")?;
            let wanted_photos = Arc::new(AtomicUsize::new(0));
            let (frame_output, grabber) = unsafe { frame_output(events.clone(), wanted_photos.clone()) }?;
            let session = unsafe { configured_session(&device, &frame_output) }?;
            let outputs = Outputs { frame_output, grabber, wanted_photos };
            Self::install(window, session, outputs, rect, mirrored, events)
        })
    }

    /// Shows `session`'s video under GPUI's view, then starts it.
    fn install(
        window: &gpui::Window,
        session: Retained<AnyObject>,
        outputs: Outputs,
        rect: CardRect,
        mirrored: bool,
        events: async_channel::Sender<CameraEvent>,
    ) -> Result<Self, String> {
        let gpui_view = gpui_ns_view(window)?;
        // SAFETY: main thread, inside the caller's autorelease pool.
        unsafe {
            let preview_layer = preview_layer(&session)?;
            let view = preview_view(&preview_layer)?;
            let container: *mut AnyObject = msg_send![gpui_view, superview];
            if container.is_null() {
                return Err("GPUI view has no superview".to_owned());
            }
            let _: () = msg_send![container, addSubview: &*view, positioned: NS_WINDOW_BELOW, relativeTo: gpui_view];
            let id = NEXT_PREVIEW_ID.fetch_add(1, Ordering::Relaxed);
            let preview = Self {
                id,
                session: session.clone(),
                view,
                preview_layer,
                frame_output: outputs.frame_output,
                wanted_photos: outputs.wanted_photos,
                worker: session_worker(id, SessionHandle(session, outputs.grabber), events),
            };
            preview.place(rect);
            preview.set_mirrored(mirrored);
            let _ = preview.worker.send(true);
            Ok(preview)
        }
    }

    fn place(&self, rect: CardRect) {
        // SAFETY: main thread; the view is in GPUI's window.
        unsafe {
            let container: *mut AnyObject = msg_send![&*self.view, superview];
            if container.is_null() {
                return;
            }
            let bounds: NSRect = msg_send![container, bounds];
            let is_flipped: Bool = msg_send![container, isFlipped];
            place(Retained::as_ptr(&self.view).cast_mut(), Some(rect), bounds.size.height, is_flipped.as_bool());
            let view_bounds: NSRect = msg_send![&*self.view, bounds];
            let _: () = msg_send![&*self.preview_layer, setFrame: view_bounds];
        }
    }

    pub fn id(&self) -> u64 {
        self.id
    }

    /// Like a mirror (the usual for a camera facing you), or as others see you.
    pub fn set_mirrored(&self, mirrored: bool) {
        // SAFETY: main thread; nil connections are skipped.
        unsafe {
            set_connection_mirrored(msg_send![&*self.preview_layer, connection], mirrored);
            set_connection_mirrored(msg_send![&*self.frame_output, connectionWithMediaType: media_type_video()], mirrored);
        }
    }

    /// The next frame, sent to the channel given to `start` as a photo.
    /// `Err` until the camera runs.
    pub fn take_photo(&self) -> Result<(), String> {
        // SAFETY: a live session; `isRunning` may be asked from any thread.
        let is_running: Bool = unsafe { msg_send![&*self.session, isRunning] };
        if !is_running.as_bool() {
            return Err("camera not started yet".into());
        }
        self.wanted_photos.fetch_add(1, Ordering::AcqRel);
        Ok(())
    }
}

/// The frame output, its grabber and the grabber's photo count.
struct Outputs {
    frame_output: Retained<AnyObject>,
    grabber: Retained<FrameGrabber>,
    wanted_photos: Arc<AtomicUsize>,
}

impl Drop for CameraPreview {
    fn drop(&mut self) {
        let _ = self.worker.send(false);
        // SAFETY: main thread.
        unsafe {
            let _: () = msg_send![&*self.view, removeFromSuperview];
        }
    }
}

/// Starts the session on `true`, then says whether it runs (unless a stop
/// is already waiting); stops it on `false` or once the sender is gone, then
/// ends (dropping the session).
fn session_worker(
    preview: u64,
    session: SessionHandle,
    events: async_channel::Sender<CameraEvent>,
) -> mpsc::Sender<bool> {
    let (sender, receiver) = mpsc::channel();
    std::thread::spawn(move || {
        let session = session;
        let mut next = receiver.recv();
        while let Ok(true) = next {
            // SAFETY: a live session; blocks until the camera runs (or fails, silently).
            let is_running = autoreleasepool(|_| unsafe {
                let _: () = msg_send![&*session.0, startRunning];
                let is_running: Bool = msg_send![&*session.0, isRunning];
                is_running.as_bool()
            });
            next = receiver.try_recv().map_err(|_| mpsc::RecvError);
            if next.is_err() {
                let event = if is_running { CameraEvent::Started { preview } } else { CameraEvent::Failed { preview } };
                let _ = events.try_send(event);
                next = receiver.recv();
            }
        }
        // SAFETY: as above; stopping a session that never ran is fine.
        autoreleasepool(|_| -> () { unsafe { msg_send![&*session.0, stopRunning] } });
    });
    sender
}
