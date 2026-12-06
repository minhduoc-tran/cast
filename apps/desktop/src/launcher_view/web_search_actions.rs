//! The "search the web" row: which engine it uses (see `[web]` and
//! `browser_search_engine`), and opening it.

use cast_config::SearchTarget;
use gpui::{Context, Window};

use super::LauncherView;
use crate::app_launcher::open_url;
use crate::browser_search_engine::default_browser_search;

impl LauncherView {
    /// The engine the web row names and opens.
    pub(super) fn web_search_target(&self) -> SearchTarget {
        self.settings.web.target(self.browser_search.as_ref())
    }

    /// Reads the default browser's engine again, off the main thread: at
    /// start and each time the launcher shows (a few small files), so a
    /// change in the browser or of browser is picked up.
    pub(super) fn refresh_browser_search(&mut self, cx: &mut Context<Self>) {
        Self::read_browser_search(self.settings.web.follows_browser(), cx);
    }

    /// `refresh_browser_search` before the view exists (at start).
    pub(super) fn read_browser_search(follows_browser: bool, cx: &mut Context<Self>) {
        if !follows_browser {
            return;
        }
        let reading = cx.background_executor().spawn(async move { default_browser_search() });
        cx.spawn(async move |this, cx| {
            let found = reading.await;
            let _ = this.update(cx, |this, cx| {
                if this.browser_search != found {
                    this.browser_search = found;
                    cx.notify();
                }
            });
        })
        .detach();
    }

    /// Enter on the web row: the results page in the default browser.
    pub(super) fn search_web(&mut self, query: &str, window: &mut Window, cx: &mut Context<Self>) {
        let url = self.web_search_target().search_url(query);
        match open_url(&url) {
            Ok(()) => self.hide_launcher(window, cx),
            Err(error) => eprintln!("cast: could not open {url}: {error}"),
        }
    }
}
