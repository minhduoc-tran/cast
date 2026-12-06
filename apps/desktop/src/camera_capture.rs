//! The camera behind `Open Camera`, whatever the platform: the types the
//! launcher uses, and the macOS implementation (`macos_camera_devices`,
//! `macos_camera_preview`). Elsewhere there is no camera yet.

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Camera {
    /// AVFoundation's `uniqueID`: stable while the camera stays plugged in.
    pub id: String,
    pub name: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CameraAccess {
    Granted,
    /// macOS will ask on the first request.
    NotAsked,
    /// Turned off in Privacy & Security, or not allowed by a profile.
    Denied,
}

/// One frame of the video, as RGBA rows (no padding).
pub struct CameraFrame {
    pub width: u32,
    pub height: u32,
    pub rgba: Vec<u8>,
}

/// A photo (a frame), or why there is none.
pub type PhotoResult = Result<CameraFrame, String>;

/// What the camera reports, from its own threads. `preview` is the
/// [`CameraPreview::id`] it is about (a switched-away camera may still report).
pub enum CameraEvent {
    /// The camera runs (frames are coming).
    Started { preview: u64 },
    /// It didn't start (unplugged, in use by another app…).
    Failed { preview: u64 },
    Photo(PhotoResult),
}

#[cfg(target_os = "macos")]
pub use crate::macos_camera_devices::{camera_access, list_cameras, request_camera_access};
#[cfg(target_os = "macos")]
pub use crate::macos_camera_preview::CameraPreview;

#[cfg(not(target_os = "macos"))]
pub use no_camera::*;

#[cfg(not(target_os = "macos"))]
mod no_camera {
    use super::{Camera, CameraAccess, CameraEvent};
    use crate::launcher_layout::CardRect;

    pub fn camera_access() -> CameraAccess {
        CameraAccess::Granted
    }

    pub fn request_camera_access() -> async_channel::Receiver<bool> {
        async_channel::bounded(1).1
    }

    pub fn list_cameras() -> Vec<Camera> {
        Vec::new()
    }

    pub struct CameraPreview;

    impl CameraPreview {
        pub fn start(
            _window: &gpui::Window,
            _camera_id: &str,
            _rect: CardRect,
            _mirrored: bool,
            _events: async_channel::Sender<CameraEvent>,
        ) -> Result<Self, String> {
            Err("no camera support on this platform".into())
        }

        pub fn set_mirrored(&self, _mirrored: bool) {}

        pub fn take_photo(&self) -> Result<(), String> {
            Err("no camera support on this platform".into())
        }
    }
}
