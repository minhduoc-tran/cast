//! The apps running right now (the ones with a Dock icon): a dot under
//! their icon in the result rows, like Raycast, and the strip at the right
//! end of the search bar, like look's, switched to with ⌘1…⌘9. Read again
//! each time the launcher shows (see `LauncherView::show_launcher`).

use cast_engine::SearchHit;
use cast_indexing::AppEntry;

/// One per digit key.
pub const MAX_STRIP_APPS: usize = 9;

#[derive(Default)]
pub struct RunningApps {
    read_at: Option<std::time::Instant>,
    apps: Vec<AppEntry>,
    /// The first `MAX_STRIP_APPS` as rows' hits, so their icons load and
    /// draw like a row's.
    strip: Vec<SearchHit>,
}

impl RunningApps {
    /// Alphabetical, so an app keeps its place (and its digit) while
    /// others open and quit; an app running twice is listed once.
    pub fn new(mut apps: Vec<AppEntry>) -> Self {
        apps.sort_by_cached_key(|app| (app.name.to_lowercase(), app.path.clone()));
        apps.dedup_by(|a, b| a.path == b.path);
        let strip = apps.iter().take(MAX_STRIP_APPS).cloned().map(SearchHit::App).collect();
        Self { apps, strip, read_at: Some(std::time::Instant::now()) }
    }

    /// Read from macOS (nothing elsewhere).
    pub fn read() -> Self {
        #[cfg(target_os = "macos")]
        return Self::new(crate::macos_running_apps::running_apps());
        #[cfg(not(target_os = "macos"))]
        Self::default()
    }

    /// AppKit enumerates and sorts the Dock apps on the UI thread. Share a
    /// snapshot across a burst of keys, but always refresh on launcher open.
    pub fn refresh_if_stale(&mut self) {
        if self.read_at.is_none_or(|last| last.elapsed() >= std::time::Duration::from_secs(1)) {
            *self = Self::read();
        }
    }

    /// By bundle id, or by path (an app without one, or the same app found
    /// at another path, like Safari's).
    pub fn contains(&self, app: &AppEntry) -> bool {
        self.apps.iter().any(|running| {
            running.path == app.path || (running.bundle_id.is_some() && running.bundle_id == app.bundle_id)
        })
    }

    pub fn strip(&self) -> &[SearchHit] {
        &self.strip
    }

    /// The strip's app on digit `index + 1`.
    pub fn strip_app(&self, index: usize) -> Option<&AppEntry> {
        match self.strip.get(index)? {
            SearchHit::App(app) => Some(app),
            _ => None,
        }
    }
}

#[cfg(test)]
mod tests {
    use std::path::PathBuf;

    use super::*;

    fn app(name: &str, bundle_id: Option<&str>) -> AppEntry {
        let path = PathBuf::from(format!("/Applications/{name}.app"));
        let bundle_id = bundle_id.map(str::to_owned);
        AppEntry { id: path.display().to_string(), name: name.to_owned(), path, version: None, bundle_id }
    }

    #[test]
    fn listed_alphabetically_once_each_and_nine_at_most_in_the_strip() {
        let names = ["zed", "Arc", "Mail", "arc", "B", "C", "D", "E", "F", "G", "H"];
        let mut apps: Vec<AppEntry> = names.iter().map(|name| app(name, None)).collect();
        apps.push(app("Mail", None));
        let running = RunningApps::new(apps);
        let strip: Vec<_> = (0..MAX_STRIP_APPS).map(|index| running.strip_app(index).unwrap().name.as_str()).collect();
        assert_eq!(strip, ["Arc", "arc", "B", "C", "D", "E", "F", "G", "H"]);
        assert!(running.strip_app(MAX_STRIP_APPS).is_none());
        assert!(running.contains(&app("zed", None)), "past the strip, still running");
    }

    #[test]
    fn found_by_path_or_bundle_id() {
        let mut safari = app("Safari", Some("com.apple.Safari"));
        safari.path = PathBuf::from("/System/Cryptexes/App/System/Applications/Safari.app");
        let running = RunningApps::new(vec![safari, app("Notes", None)]);
        assert!(running.contains(&app("Safari", Some("com.apple.Safari"))));
        assert!(running.contains(&app("Notes", Some("com.apple.Notes"))));
        assert!(!running.contains(&app("Mail", Some("com.apple.mail"))));
        assert!(!running.contains(&app("Maps", None)), "no bundle id is no match");
    }
}
