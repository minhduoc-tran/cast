//! Browsers' disk caches in `~/Library/Caches`: pages, images and scripts they download again. A browser writes its
//! cache all the time while it is open, so the age rule can't apply: an open browser's cache is listed but can't be
//! ticked ("close Chrome first"), and is checked again just before it goes.

use std::path::Path;
use std::time::Duration;

use super::running_apps::{CacheOwner, RunningApps};
use super::{AiJunkKind, CacheRule, Scan};

pub(super) struct Browser {
    pub name: &'static str,
    pub bundle_id: &'static str,
    /// The app bundle's name, without `.app`.
    pub bundle: &'static str,
    /// Under `~/Library/Caches`.
    pub cache: &'static str,
}

pub(super) const BROWSERS: &[Browser] = &[
    Browser { name: "Chrome", bundle: "Google Chrome", bundle_id: "com.google.Chrome", cache: "Google/Chrome" },
    Browser { name: "Brave", bundle: "Brave Browser", bundle_id: "com.brave.Browser", cache: "BraveSoftware/Brave-Browser" },
    Browser { name: "Edge", bundle: "Microsoft Edge", bundle_id: "com.microsoft.edgemac", cache: "Microsoft Edge" },
    Browser { name: "Arc", bundle: "Arc", bundle_id: "company.thebrowser.Browser", cache: "Arc" },
    Browser { name: "Vivaldi", bundle: "Vivaldi", bundle_id: "com.vivaldi.Vivaldi", cache: "Vivaldi" },
    Browser { name: "Opera", bundle: "Opera", bundle_id: "com.operasoftware.Opera", cache: "com.operasoftware.Opera" },
    Browser { name: "Firefox", bundle: "Firefox", bundle_id: "org.mozilla.firefox", cache: "Firefox" },
    Browser { name: "Zen", bundle: "Zen", bundle_id: "app.zen-browser.zen", cache: "zen" },
    // Readable only with Full Disk Access; skipped otherwise.
    Browser { name: "Safari", bundle: "Safari", bundle_id: "com.apple.Safari", cache: "com.apple.Safari" },
];

pub(super) fn scan(caches: &Path, running: &RunningApps, scan: &mut Scan) {
    for browser in BROWSERS {
        let owner = CacheOwner::App { bundle_id: browser.bundle_id, bundle: browser.bundle };
        let open = running.runs(&owner).then_some(browser.name);
        let rule = CacheRule { min_age: Duration::ZERO, owner: Some(owner), open_app: open };
        scan.consider_cache(&caches.join(browser.cache), AiJunkKind::BrowserCache, rule);
    }
}
