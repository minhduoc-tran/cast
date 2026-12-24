//! Result icons loaded off the main thread (see `app_icon_cache`): each on
//! its own background task, so a screenful arrives together within a frame
//! or two instead of holding up typing for ~10 ms an icon.

use gpui::Context;

use super::LauncherView;
use crate::app_icon_cache::{IconKey, load_icon};

impl LauncherView {
    /// `keys` were just marked as loading by `AppIconCache::start_missing`.
    pub(super) fn load_missing_icons(&mut self, keys: Vec<IconKey>, cx: &mut Context<Self>) {
        let generation = self.icon_cache.generation();
        let sizes = self.icon_cache.sizes();
        for key in keys {
            let loading = key.clone();
            let icon = cx.background_executor().spawn(async move { load_icon(&loading, sizes) });
            cx.spawn(async move |this, cx| {
                let icon = icon.await;
                let _ = this.update(cx, |this, cx| {
                    if this.icon_cache.finish_load(generation, key, icon) {
                        cx.notify();
                    }
                });
            })
            .detach();
        }
    }
}
