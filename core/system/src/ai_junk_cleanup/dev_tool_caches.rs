//! Package and build caches of developer tools: Homebrew's downloads, Go's build cache, npm, Yarn, pip, Cargo's
//! downloaded crates, Xcode's DerivedData… The tools fetch or build them again when needed. Listed when nothing in
//! them changed for an hour (no build or install running) and the tool isn't busy (a Gradle daemon, Xcode).

use std::path::Path;

use super::running_apps::{CacheOwner, RunningApps};
use super::{AiJunkKind, CacheRule, HOUR, Scan};

struct DevCache {
    /// Under the home folder.
    path: &'static str,
    /// Words in a running process's command line that mean the tool is using it.
    busy: &'static [&'static str],
}

const DEV_CACHES: &[DevCache] = &[
    DevCache { path: "Library/Caches/Homebrew", busy: &["Library/Homebrew/brew.sh", "Library/Homebrew/brew.rb"] },
    DevCache { path: "Library/Caches/go-build", busy: &[] },
    DevCache { path: ".npm/_cacache", busy: &[] },
    DevCache { path: "Library/Caches/Yarn", busy: &[] },
    DevCache { path: "Library/Caches/pnpm", busy: &[] },
    DevCache { path: "Library/Caches/pip", busy: &[] },
    DevCache { path: ".cache/uv", busy: &[] },
    DevCache { path: ".bun/install/cache", busy: &[] },
    DevCache { path: "Library/Caches/deno", busy: &[] },
    DevCache { path: ".cargo/registry/cache", busy: &[] },
    DevCache { path: "Library/Caches/CocoaPods", busy: &[] },
    DevCache { path: ".gradle/caches", busy: &["GradleDaemon", "GradleWrapperMain"] },
    DevCache { path: "Library/Developer/Xcode/DerivedData", busy: &["/Xcode.app/Contents/MacOS/Xcode", "xcodebuild"] },
];

/// The `~/Library/Caches` folders this file and the browsers' list cover (the app caches leave them out).
pub(super) fn library_cache_folders() -> impl Iterator<Item = &'static str> {
    DEV_CACHES.iter().filter_map(|cache| cache.path.strip_prefix("Library/Caches/"))
}

pub(super) fn scan(home: &Path, running: &RunningApps, scan: &mut Scan) {
    for cache in DEV_CACHES {
        let owner = (!cache.busy.is_empty()).then_some(CacheOwner::Busy(cache.busy));
        if owner.as_ref().is_some_and(|owner| running.runs(owner)) {
            continue;
        }
        let rule = CacheRule { min_age: HOUR, owner, open_app: None };
        scan.consider_cache(&home.join(cache.path), AiJunkKind::DevCache, rule);
    }
}
