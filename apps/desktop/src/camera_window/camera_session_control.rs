//! The camera behind the window: asking macOS for access the first time,
//! starting the selected camera (again after Tab), and what the card says
//! while there is no video.

use std::time::{Duration, Instant};

use gpui::{Context, SharedString, Window};

use super::CameraWindow;
use super::camera_window_size::window_rect;
use crate::camera_capture::{CameraAccess, CameraEvent, CameraPreview, camera_access, request_camera_access};

/// The shutter stays shut this long after the camera runs (its first
/// frames are often dark), then opens over `SHUTTER_OPEN`.
const SHUTTER_HOLD: Duration = Duration::from_millis(150);
const SHUTTER_OPEN: Duration = Duration::from_millis(380);

#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CameraStatus {
    /// Started; the first frame hasn't come yet.
    Starting,
    /// Since then (the shutter opens from there).
    Live(Instant),
    /// macOS's access dialog is up.
    Asking,
    Denied,
    NoCamera,
    Failed(String),
}

impl CameraWindow {
    /// On opening: the camera, or macOS's question first.
    pub(super) fn start(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        match camera_access() {
            CameraAccess::Granted => self.start_camera(window, cx),
            CameraAccess::NotAsked => self.ask_camera_access(window, cx),
            CameraAccess::Denied => self.status = CameraStatus::Denied,
        }
        cx.notify();
    }

    /// The selected camera, in place of any running one.
    pub(super) fn start_camera(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.preview = None;
        cx.notify();
        let Some(camera) = self.cameras.get(self.index) else {
            self.status = CameraStatus::NoCamera;
            return;
        };
        match CameraPreview::start(window, &camera.id, window_rect(window), self.mirrored, self.events.clone()) {
            Ok(preview) => {
                self.preview = Some(preview);
                self.status = CameraStatus::Starting;
                let (id, mirrored) = (camera.id.clone(), self.mirrored);
                let _ = self.launcher.update(cx, |launcher, _| launcher.remember_camera(id, mirrored));
            }
            Err(error) => {
                eprintln!("cast: camera {}: {error}", camera.name);
                self.status = CameraStatus::Failed(error);
            }
        }
    }

    fn ask_camera_access(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let answer = request_camera_access();
        self.status = CameraStatus::Asking;
        self._access_task = Some(cx.spawn_in(window, async move |this, cx| {
            let is_granted = answer.recv().await.unwrap_or(false);
            let _ = this.update_in(cx, |this, window, cx| {
                if is_granted {
                    // The dialog had focus; give it back for the keys.
                    window.activate();
                    this.start_camera(window, cx);
                } else {
                    this.status = CameraStatus::Denied;
                    cx.notify();
                }
            });
        }));
    }

    /// From the launcher, which receives the camera's events.
    pub fn on_preview_event(&mut self, event: &CameraEvent, cx: &mut Context<Self>) {
        let current = self.preview.as_ref().map(CameraPreview::id);
        match *event {
            CameraEvent::Started { preview } if Some(preview) == current => self.status = CameraStatus::Live(Instant::now()),
            CameraEvent::Failed { preview } if Some(preview) == current => {
                self.preview = None;
                self.status = CameraStatus::Failed("the camera is in use or was unplugged".into());
            }
            _ => return,
        }
        cx.notify();
    }

    /// The shutter over the video: shut while the camera starts, then
    /// opening (0 to 1, eased; asks for the next frame meanwhile), then gone.
    pub(super) fn shutter(&self, window: &mut Window) -> Option<f32> {
        self.preview.as_ref()?;
        let since = match self.status {
            CameraStatus::Starting => return Some(0.),
            CameraStatus::Live(since) => since,
            _ => return None,
        };
        let elapsed = since.elapsed().saturating_sub(SHUTTER_HOLD);
        let progress = elapsed.as_secs_f32() / SHUTTER_OPEN.as_secs_f32();
        if progress >= 1. {
            return None;
        }
        window.request_animation_frame();
        Some(gpui::ease_in_out(progress))
    }

    pub(super) fn is_live(&self) -> bool {
        matches!(self.status, CameraStatus::Live(_))
    }

    pub(super) fn can_switch(&self) -> bool {
        self.cameras.len() > 1 && !matches!(self.status, CameraStatus::Asking | CameraStatus::Denied)
    }

    pub(super) fn is_access_denied(&self) -> bool {
        self.status == CameraStatus::Denied
    }

    pub(super) fn status_message(&self) -> Option<(SharedString, Option<&'static str>)> {
        let strings = self.strings();
        match &self.status {
            CameraStatus::Live(_) => None,
            // The shutter says it.
            CameraStatus::Starting if self.preview.is_some() => None,
            CameraStatus::Starting => Some((strings.starting.into(), None)),
            CameraStatus::Asking => Some((strings.asking.into(), None)),
            CameraStatus::Denied => Some((strings.denied.into(), Some(strings.denied_hint))),
            CameraStatus::NoCamera => Some((strings.no_camera.into(), None)),
            CameraStatus::Failed(error) => Some((format!("{}: {error}", strings.failed).into(), None)),
        }
    }
}
