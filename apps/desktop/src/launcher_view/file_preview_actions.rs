//! Loading the preview of the selected file (see `file_preview`): only once
//! the selection has rested on it for `DWELL`, so arrowing through the list
//! reads no file on the way; then off the main thread.

use std::time::Duration;

use gpui::Context;

use super::LauncherView;
use crate::file_preview::load_preview;

/// How long a file stays selected before it is read (look's 120 ms).
const DWELL: Duration = Duration::from_millis(120);

impl LauncherView {
    /// Called on each draw: starts the selected file's preview if needed.
    pub(super) fn request_file_preview(&mut self, cx: &mut Context<Self>) {
        let Some(file) = self.selected_file().cloned() else {
            return;
        };
        if !self.file_previews.begin_load(&file) {
            return;
        }
        cx.spawn(async move |this, cx| {
            cx.background_executor().timer(DWELL).await;
            let still_selected = this
                .update(cx, |this, _| this.selected_file().is_some_and(|selected| selected.path == file.path))
                .unwrap_or(false);
            if !still_selected {
                let _ = this.update(cx, |this, _| this.file_previews.finish_load(&file, None));
                return;
            }
            let reading = file.clone();
            let preview = cx.background_executor().spawn(async move { load_preview(&reading) }).await;
            let _ = this.update(cx, |this, cx| {
                this.file_previews.finish_load(&file, Some(preview));
                cx.notify();
            });
        })
        .detach();
    }
}
