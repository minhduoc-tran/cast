//! Between the system pasteboard and the history: recording each new copy,
//! and putting a clip back for pasting.

use std::time::SystemTime;

use cast_clipboard::ClipId;
use gpui::Context;

use super::LauncherView;

impl LauncherView {
    /// Records a new copy, if the pasteboard changed since the last look.
    /// Images are converted off the main thread and join the list after.
    #[cfg(target_os = "macos")]
    pub(super) fn read_pasteboard(&mut self, cx: &mut Context<Self>) {
        use crate::macos_pasteboard::{PasteboardClip, change_count, frontmost_app, read_clip};

        let Some(count) = change_count() else {
            return;
        };
        if self.last_pasteboard_change == Some(count) {
            return;
        }
        // Whatever was on the pasteboard before cast started came from an
        // app we can't know; later copies come from the app in front.
        let is_first_read = self.last_pasteboard_change.replace(count).is_none();
        let source_app = if is_first_read { None } else { frontmost_app().and_then(|(name, _)| name) };
        // The copy time is now, even for an image that joins the list after
        // its conversion: it then still sorts below anything copied later.
        let copied_at = SystemTime::now();
        match read_clip(cast_clipboard::MAX_TEXT_BYTES) {
            Some(PasteboardClip::Text(text)) => {
                if self.clip_history.push_text(text, source_app, copied_at).is_some() {
                    self.on_clips_changed(cx);
                }
            }
            Some(PasteboardClip::Image(bytes)) => {
                let prepared = cx
                    .background_executor()
                    .spawn(async move { crate::clip_image_processing::prepare_clip_image(&bytes) });
                cx.spawn(async move |this, cx| {
                    let Some(image) = prepared.await else {
                        return;
                    };
                    let _ = this.update(cx, |this, cx| {
                        if this.clip_history.push_image(image, source_app, copied_at).is_some() {
                            this.on_clips_changed(cx);
                        }
                    });
                })
                .detach();
            }
            None => {}
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub(super) fn read_pasteboard(&mut self, _cx: &mut Context<Self>) {}

    /// `false` (and nothing changes) if the pasteboard refused the write.
    #[cfg(target_os = "macos")]
    pub(super) fn put_clip_on_pasteboard(&mut self, id: ClipId) -> bool {
        use crate::macos_pasteboard::{write_image, write_text};
        use cast_clipboard::ClipContent;

        let Some(entry) = self.clip_history.get(id) else {
            return false;
        };
        let written = match &entry.content {
            ClipContent::Text(text) => write_text(text),
            ClipContent::Image(image) => write_image(&image.png),
        };
        match written {
            // Our own write is not a new copy for the history.
            Some(count) => {
                self.last_pasteboard_change = Some(count);
                true
            }
            None => {
                eprintln!("cast: could not write the clip to the pasteboard");
                false
            }
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub(super) fn put_clip_on_pasteboard(&mut self, _id: ClipId) -> bool {
        false
    }

    /// Plain text (a picked emoji) onto the pasteboard. Like a clip put back,
    /// it is not a new copy for the history. `false` if the write failed.
    #[cfg(target_os = "macos")]
    pub(super) fn put_text_on_pasteboard(&mut self, text: &str) -> bool {
        match crate::macos_pasteboard::write_text(text) {
            Some(count) => {
                self.last_pasteboard_change = Some(count);
                true
            }
            None => {
                eprintln!("cast: could not write to the pasteboard");
                false
            }
        }
    }

    #[cfg(not(target_os = "macos"))]
    pub(super) fn put_text_on_pasteboard(&mut self, _text: &str) -> bool {
        false
    }
}
