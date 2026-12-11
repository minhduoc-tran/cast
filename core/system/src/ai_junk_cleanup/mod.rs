//! "Clean Up": what AI coding tools (Claude Code, Codex, MCP servers, the test builds they make) leave on the Mac
//! once they are done, and the caches apps and tools fill. Each only when it is clearly finished with:
//! - scratch files and folders in `/tmp` and the user's `$TMPDIR` (see `tmp_leftovers`),
//! - caches AI tools download again when needed (see `cache_leftovers`),
//! - browsers' caches, while the browser is closed (see `browser_caches`),
//! - developer tools' package and build caches: Homebrew, Go, npm, Xcode… (see `dev_tool_caches`),
//! - other apps' caches in `~/Library/Caches`, while the app isn't running (see `app_caches`),
//! - MCP and dev servers left running after the program that started them quit (see `orphan_processes`).
//!
//! Two steps: `scan_ai_junk` lists what it found (removing nothing) for the user to review, then
//! `clean_ai_junk_items` removes the items they kept ticked, checking each again first.
//!
//! Never touched: anything another user owns, anything holding a socket, anything a running process names on its
//! command line, and anything changed more recently than its kind's age limit. Symlinks are removed, not followed.

mod app_caches;
mod browser_caches;
mod cache_leftovers;
mod dev_tool_caches;
mod orphan_processes;
mod running_apps;
mod tmp_leftovers;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

use orphan_processes::RunningProcess;
use running_apps::{CacheOwner, RunningApps};

/// What a clean-up removed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AiCleanupReport {
    pub bytes_freed: u64,
    pub items_removed: usize,
    pub processes_stopped: usize,
    /// Ticked but left: changed, in use or gone since the scan.
    pub items_skipped: usize,
}

/// Which kind of leftover an item is (the review list groups by it).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub enum AiJunkKind {
    /// A file or folder in `/tmp`.
    TmpScratch,
    /// A cache folder an AI tool fetches again when needed.
    Cache,
    /// A browser's disk cache.
    BrowserCache,
    /// A developer tool's package or build cache (Homebrew, Go, npm…).
    DevCache,
    /// Another app's folder in `~/Library/Caches`.
    AppCache,
    /// A server left running with no one using it.
    Process,
}

/// What an item is on disk or in the process table.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AiJunkTarget {
    Path(PathBuf),
    Process { pid: i32, command: String },
}

/// One leftover the scan found.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AiJunkItem {
    pub kind: AiJunkKind,
    pub target: AiJunkTarget,
    /// Space on disk (0 for a process).
    pub bytes: u64,
    /// Since anything in it last changed; for a process, how long it has been running.
    pub idle_for: Duration,
    /// The app that must quit before it can go (a browser using its cache), when it was open at the scan.
    pub open_app: Option<&'static str>,
    /// Its kind's age limit, checked again before removing.
    min_age: Duration,
    /// Whose cache it is: it stays if that app runs when it would go.
    owner: Option<CacheOwner>,
}

/// When a cache folder may be listed: unchanged for `min_age`, and `owner` (if known) not running unless the item is
/// listed as blocked by `open_app`.
struct CacheRule {
    min_age: Duration,
    owner: Option<CacheOwner>,
    open_app: Option<&'static str>,
}

/// App caches smaller than this aren't worth a row.
const MIN_CACHE_BYTES: u64 = 1024 * 1024;

/// Lists every leftover, removing nothing. Blocks (it walks folders and calls `ps`): call from a background thread.
pub fn scan_ai_junk() -> Result<Vec<AiJunkItem>, String> {
    if !cfg!(target_os = "macos") {
        return Err("unsupported".into());
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).ok_or("HOME is not set")?;
    let processes = orphan_processes::running_processes()?;
    let running = RunningApps::now(&processes);
    let mut scan = Scan { guard: Guard::new(&processes), items: Vec::new() };
    tmp_leftovers::scan(Path::new("/private/tmp"), &mut scan);
    if let Some(user_temp) = tmp_leftovers::user_temp_dir() {
        tmp_leftovers::scan_user_temp(&user_temp, &mut scan);
    }
    cache_leftovers::scan(&home, &mut scan);
    let caches = home.join("Library/Caches");
    browser_caches::scan(&caches, &running, &mut scan);
    dev_tool_caches::scan(&home, &running, &mut scan);
    app_caches::scan(&caches, &running, &mut scan);
    scan.items.extend(orphan_processes::orphans(&processes).map(|process| AiJunkItem {
        kind: AiJunkKind::Process,
        target: AiJunkTarget::Process { pid: process.pid, command: process.command.clone() },
        bytes: 0,
        idle_for: process.running_for,
        open_app: None,
        min_age: Duration::ZERO,
        owner: None,
    }));
    Ok(scan.items)
}

/// Removes `items` (from `scan_ai_junk`), each only if it is still safe to: a folder changed since, now in use, now
/// holding a socket or whose app now runs stays; a process stops only if it is the same one and still orphaned.
/// Blocks.
pub fn clean_ai_junk_items(items: &[AiJunkItem]) -> Result<AiCleanupReport, String> {
    let home = std::env::var_os("HOME").map(PathBuf::from).ok_or("HOME is not set")?;
    let processes = orphan_processes::running_processes()?;
    let guard = Guard::new(&processes);
    let running = RunningApps::now(&processes);
    let mut report = AiCleanupReport::default();
    for item in items {
        match &item.target {
            AiJunkTarget::Path(path) => {
                let app_runs = item.owner.as_ref().is_some_and(|owner| running.runs(owner));
                let stats = guard.stale_stats(path, item.min_age).filter(|_| !app_runs);
                let Some(stats) = stats.filter(|_| !cache_leftovers::is_installed_plugin(&home, path)) else {
                    report.items_skipped += 1;
                    continue;
                };
                match remove_path(path) {
                    Ok(()) => {
                        report.bytes_freed += stats.bytes;
                        report.items_removed += 1;
                    }
                    Err(error) => {
                        eprintln!("cast: could not remove {}: {error}", path.display());
                        report.items_skipped += 1;
                    }
                }
            }
            AiJunkTarget::Process { pid, command } => {
                if orphan_processes::is_still_orphaned(&processes, *pid, command) && orphan_processes::stop(*pid) {
                    report.processes_stopped += 1;
                } else {
                    report.items_skipped += 1;
                }
            }
        }
    }
    Ok(report)
}

/// The items a scan has found so far, and what may not be listed.
struct Scan {
    guard: Guard,
    items: Vec<AiJunkItem>,
}

impl Scan {
    /// Lists `path` if it is stale and safe to remove; whether it did.
    fn consider(&mut self, path: &Path, min_age: Duration, kind: AiJunkKind) -> bool {
        let Some(stats) = self.guard.stale_stats(path, min_age) else { return false };
        let idle_for = self.guard.now.duration_since(stats.newest).unwrap_or_default();
        let target = AiJunkTarget::Path(path.to_path_buf());
        self.items.push(AiJunkItem { kind, target, bytes: stats.bytes, idle_for, open_app: None, min_age, owner: None });
        true
    }

    /// Lists the cache folder `path` under `rule`, if it can be read and holds at least `MIN_CACHE_BYTES`.
    fn consider_cache(&mut self, path: &Path, kind: AiJunkKind, rule: CacheRule) -> bool {
        // Unreadable (another app's protected data): its size would read as nothing.
        if fs::read_dir(path).is_err() {
            return false;
        }
        let Some(stats) = self.guard.stale_stats(path, rule.min_age) else { return false };
        if stats.bytes < MIN_CACHE_BYTES {
            return false;
        }
        let idle_for = self.guard.now.duration_since(stats.newest).unwrap_or_default();
        let target = AiJunkTarget::Path(path.to_path_buf());
        let CacheRule { min_age, owner, open_app } = rule;
        self.items.push(AiJunkItem { kind, target, bytes: stats.bytes, idle_for, open_app, min_age, owner });
        true
    }
}

/// What must not be removed: what running processes name on their command line (a server started from an npx folder
/// names it) and the folders they run in.
struct Guard {
    in_use: Vec<String>,
    /// When ages are measured from (tests move it forward rather than backdating files).
    now: SystemTime,
}

impl Guard {
    fn new(processes: &[RunningProcess]) -> Self {
        let mut in_use: Vec<String> = processes.iter().map(|process| process.command.clone()).collect();
        in_use.extend(orphan_processes::working_directories());
        Self { in_use, now: SystemTime::now() }
    }

    fn is_in_use(&self, path: &Path) -> bool {
        let path = path.to_string_lossy();
        let tmp_alias = path.strip_prefix("/private").map(str::to_owned);
        self.in_use.iter().any(|command| {
            command.contains(path.as_ref()) || tmp_alias.as_deref().is_some_and(|alias| command.contains(alias))
        })
    }

    /// `path`'s stats if nothing in it changed for `min_age`, it holds no socket and no process names it.
    fn stale_stats(&self, path: &Path, min_age: Duration) -> Option<TreeStats> {
        let stats = tree_stats(path)?;
        let old_enough = self.now.duration_since(stats.newest).is_ok_and(|age| age >= min_age);
        (old_enough && !stats.has_socket && !self.is_in_use(path)).then_some(stats)
    }
}

/// Removes a file, a symlink (not what it points to) or a whole folder.
fn remove_path(path: &Path) -> std::io::Result<()> {
    match fs::symlink_metadata(path) {
        Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
        Ok(_) => fs::remove_file(path),
        Err(error) => Err(error),
    }
}

/// A file or folder tree, without following symlinks.
struct TreeStats {
    bytes: u64,
    /// The latest change of anything in it: content (mtime) or inode (ctime). Unlike mtime, ctime can't be set back
    /// (`tar -x`, `cp -p` and `curl -R` restore old mtimes, so a tree unpacked a minute ago looks years old).
    newest: SystemTime,
    has_socket: bool,
}

/// Walks `path` (depth-first, symlinks not followed). `None` if it can't be read at all.
fn tree_stats(path: &Path) -> Option<TreeStats> {
    use std::os::unix::fs::{FileTypeExt, MetadataExt};
    let meta = fs::symlink_metadata(path).ok()?;
    let mut stats = TreeStats { bytes: 0, newest: meta.modified().ok()?, has_socket: false };
    let mut pending = vec![(path.to_path_buf(), meta)];
    while let Some((path, meta)) = pending.pop() {
        stats.bytes += meta.blocks() * 512;
        stats.has_socket |= meta.file_type().is_socket();
        if let Ok(modified) = meta.modified() {
            stats.newest = stats.newest.max(modified);
        }
        let changed = Duration::new(meta.ctime().max(0) as u64, meta.ctime_nsec().clamp(0, 999_999_999) as u32);
        stats.newest = stats.newest.max(SystemTime::UNIX_EPOCH + changed);
        if meta.is_dir() {
            for entry in fs::read_dir(&path).into_iter().flatten().flatten() {
                // DirEntry::metadata does not follow symlinks.
                if let Ok(meta) = entry.metadata() {
                    pending.push((entry.path(), meta));
                }
            }
        }
    }
    Some(stats)
}

/// The current user's id.
fn my_uid() -> u32 {
    // SAFETY: getuid has no preconditions and cannot fail.
    unsafe { libc::getuid() }
}

const HOUR: Duration = Duration::from_secs(3600);
const DAY: Duration = Duration::from_secs(24 * 3600);

#[cfg(test)]
pub(super) fn scratch_dir(name: &str) -> PathBuf {
    let dir = std::env::temp_dir().join(format!("cast-ai-cleanup-test-{name}-{}", std::process::id()));
    let _ = fs::remove_dir_all(&dir);
    fs::create_dir_all(&dir).unwrap();
    dir
}

#[cfg(test)]
fn empty_scan() -> Scan {
    Scan { guard: Guard { in_use: Vec::new(), now: SystemTime::now() }, items: Vec::new() }
}

/// A scan as it would run `by` from now: what was made just now looks `by` old.
#[cfg(test)]
fn scan_later(by: Duration) -> Scan {
    let mut scan = empty_scan();
    scan.guard.now += by;
    scan
}

#[cfg(test)]
mod tests {
    use super::*;

    /// `cargo test -p cast-system scan_on_this_mac -- --ignored --nocapture`: what a clean-up would list here.
    #[test]
    #[ignore]
    fn scan_on_this_mac() {
        let items = scan_ai_junk().unwrap();
        for item in &items {
            eprintln!("{:?} {:?} {} KB {:?} {:?}", item.kind, item.target, item.bytes / 1024, item.idle_for, item.open_app);
        }
        eprintln!("{} items, {} KB", items.len(), items.iter().map(|item| item.bytes).sum::<u64>() / 1024);
    }

    fn path_item(path: &Path, min_age: Duration) -> AiJunkItem {
        let target = AiJunkTarget::Path(path.to_path_buf());
        let idle_for = Duration::ZERO;
        AiJunkItem { kind: AiJunkKind::TmpScratch, target, bytes: 0, idle_for, open_app: None, min_age, owner: None }
    }

    #[test]
    fn a_fresh_tree_is_not_listed_and_an_old_one_is() {
        let dir = scratch_dir("age");
        fs::write(dir.join("a.txt"), vec![b'x'; 10_000]).unwrap();
        let mut scan = empty_scan();
        assert!(!scan.consider(&dir, DAY, AiJunkKind::TmpScratch), "changed just now");
        let mut scan = scan_later(2 * DAY);
        assert!(scan.consider(&dir, DAY, AiJunkKind::TmpScratch));
        assert!(scan.items[0].bytes >= 10_000);
        assert!(dir.exists(), "a scan removes nothing");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn cleaning_removes_only_what_is_still_stale() {
        let old = scratch_dir("clean-old");
        let fresh = scratch_dir("clean-fresh");
        let report = clean_ai_junk_items(&[path_item(&old, Duration::ZERO), path_item(&fresh, DAY)]).unwrap();
        assert!(!old.exists());
        assert!(fresh.exists(), "changed since the scan");
        assert_eq!((report.items_removed, report.items_skipped), (1, 1));
        fs::remove_dir_all(&fresh).unwrap();
    }

    #[test]
    fn a_folder_a_process_names_or_runs_in_is_not_listed() {
        let dir = scratch_dir("in-use");
        let guard = Guard { in_use: vec![format!("node {}/lib/server.js", dir.display())], now: SystemTime::now() };
        assert!(guard.stale_stats(&dir, Duration::ZERO).is_none());
        let cwd = dir.join("project");
        fs::create_dir(&cwd).unwrap();
        let guard = Guard { in_use: vec![cwd.display().to_string()], now: SystemTime::now() };
        assert!(guard.stale_stats(&dir, Duration::ZERO).is_none(), "a server runs inside it");
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_backdated_tree_still_counts_as_fresh() {
        let dir = scratch_dir("backdated");
        let file = dir.join("unpacked.txt");
        fs::write(&file, "x").unwrap();
        fs::File::options().write(true).open(&file).unwrap().set_modified(SystemTime::UNIX_EPOCH).unwrap();
        assert!(empty_scan().guard.stale_stats(&dir, DAY).is_none(), "its ctime is now");
        assert!(scan_later(2 * DAY).guard.stale_stats(&dir, DAY).is_some());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_tree_holding_a_socket_is_not_listed() {
        let dir = scratch_dir("socket");
        let _listener = std::os::unix::net::UnixListener::bind(dir.join("s.sock")).unwrap();
        assert!(empty_scan().guard.stale_stats(&dir, Duration::ZERO).is_none());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_symlink_goes_but_not_what_it_points_to() {
        let dir = scratch_dir("link");
        let target = scratch_dir("link-target");
        fs::write(target.join("keep.txt"), "keep").unwrap();
        std::os::unix::fs::symlink(&target, dir.join("link")).unwrap();
        remove_path(&dir).unwrap();
        assert!(!dir.exists());
        assert!(target.join("keep.txt").exists());
        fs::remove_dir_all(&target).unwrap();
    }
}
