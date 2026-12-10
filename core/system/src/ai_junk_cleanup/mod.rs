//! "Clean Up AI Leftovers": what AI coding tools (Claude Code, Codex, MCP servers, the test builds they make)
//! leave on the Mac once they are done. Three kinds, each only when it is clearly finished with:
//! - scratch files and folders in `/tmp` (see `tmp_leftovers`),
//! - caches the tools download again when needed (see `cache_leftovers`),
//! - MCP and dev servers left running after the program that started them quit (see `orphan_processes`).
//!
//! Never touched: anything another user owns, anything holding a socket, anything a running process names on its
//! command line, and anything changed more recently than its kind's age limit. Symlinks are removed, not followed.

mod cache_leftovers;
mod orphan_processes;
mod tmp_leftovers;

use std::fs;
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime};

/// What a clean-up removed.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct AiCleanupReport {
    pub bytes_freed: u64,
    pub items_removed: usize,
    pub processes_stopped: usize,
}

/// Runs every clean-up. Blocks (it walks folders and calls `ps`): call from a background thread.
pub fn clean_ai_junk() -> Result<AiCleanupReport, String> {
    run_clean_up(false)
}

/// What `clean_ai_junk` would remove now, removing nothing.
pub fn preview_ai_junk() -> Result<AiCleanupReport, String> {
    run_clean_up(true)
}

fn run_clean_up(dry_run: bool) -> Result<AiCleanupReport, String> {
    if !cfg!(target_os = "macos") {
        return Err("unsupported".into());
    }
    let home = std::env::var_os("HOME").map(PathBuf::from).ok_or("HOME is not set")?;
    let processes = orphan_processes::running_processes()?;
    let guard = Guard { in_use: processes.iter().map(|process| process.command.clone()).collect(), dry_run };
    let mut report = AiCleanupReport::default();
    tmp_leftovers::clean(Path::new("/private/tmp"), &guard, &mut report);
    cache_leftovers::clean(&home, &guard, &mut report);
    report.processes_stopped = orphan_processes::stop_orphans(&processes, dry_run);
    Ok(report)
}

/// What must not be removed: the command lines of running processes (a server started from an npx folder names it).
struct Guard {
    in_use: Vec<String>,
    /// Count what would go, remove nothing (and say what, on stderr).
    dry_run: bool,
}

impl Guard {
    fn is_in_use(&self, path: &Path) -> bool {
        let path = path.to_string_lossy();
        let tmp_alias = path.strip_prefix("/private").map(str::to_owned);
        self.in_use.iter().any(|command| {
            command.contains(path.as_ref()) || tmp_alias.as_deref().is_some_and(|alias| command.contains(alias))
        })
    }

    /// Removes `path` if nothing in it changed for `min_age`, it holds no socket and no process names it. Adds what
    /// it freed to `report`.
    fn remove_if_stale(&self, path: &Path, min_age: Duration, report: &mut AiCleanupReport) {
        let Some(stats) = tree_stats(path) else { return };
        let old_enough = SystemTime::now().duration_since(stats.newest).is_ok_and(|age| age >= min_age);
        if !old_enough || stats.has_socket || self.is_in_use(path) {
            return;
        }
        if self.dry_run {
            eprintln!("would remove {} ({} KB)", path.display(), stats.bytes / 1024);
            report.bytes_freed += stats.bytes;
            report.items_removed += 1;
            return;
        }
        let removed = match fs::symlink_metadata(path) {
            Ok(meta) if meta.is_dir() => fs::remove_dir_all(path),
            Ok(_) => fs::remove_file(path),
            Err(error) => Err(error),
        };
        match removed {
            Ok(()) => {
                report.bytes_freed += stats.bytes;
                report.items_removed += 1;
            }
            Err(error) => eprintln!("cast: could not remove {}: {error}", path.display()),
        }
    }
}

/// A file or folder tree, without following symlinks.
struct TreeStats {
    bytes: u64,
    /// The latest change of anything in it.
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
mod tests {
    use super::*;

    /// `cargo test -p cast-system preview -- --ignored --nocapture`: what a clean-up would remove on this Mac.
    #[test]
    #[ignore]
    fn preview_on_this_mac() {
        let report = preview_ai_junk().unwrap();
        eprintln!("{report:?}");
    }

    #[test]
    fn a_fresh_tree_stays_and_an_old_one_goes() {
        let dir = scratch_dir("age");
        fs::write(dir.join("a.txt"), vec![b'x'; 10_000]).unwrap();
        let guard = Guard { in_use: Vec::new(), dry_run: false };
        let mut report = AiCleanupReport::default();
        guard.remove_if_stale(&dir, DAY, &mut report);
        assert!(dir.exists(), "changed just now");
        guard.remove_if_stale(&dir, Duration::ZERO, &mut report);
        assert!(!dir.exists());
        assert_eq!(report.items_removed, 1);
        assert!(report.bytes_freed >= 10_000);
    }

    #[test]
    fn a_path_a_process_names_stays() {
        let dir = scratch_dir("in-use");
        let guard = Guard { in_use: vec![format!("node {}/lib/server.js", dir.display())], dry_run: false };
        let mut report = AiCleanupReport::default();
        guard.remove_if_stale(&dir, Duration::ZERO, &mut report);
        assert!(dir.exists());
        assert_eq!(report, AiCleanupReport::default());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_tree_holding_a_socket_stays() {
        let dir = scratch_dir("socket");
        let _listener = std::os::unix::net::UnixListener::bind(dir.join("s.sock")).unwrap();
        let guard = Guard { in_use: Vec::new(), dry_run: false };
        let mut report = AiCleanupReport::default();
        guard.remove_if_stale(&dir, Duration::ZERO, &mut report);
        assert!(dir.exists());
        fs::remove_dir_all(&dir).unwrap();
    }

    #[test]
    fn a_symlink_goes_but_not_what_it_points_to() {
        let dir = scratch_dir("link");
        let target = scratch_dir("link-target");
        fs::write(target.join("keep.txt"), "keep").unwrap();
        std::os::unix::fs::symlink(&target, dir.join("link")).unwrap();
        let guard = Guard { in_use: Vec::new(), dry_run: false };
        let mut report = AiCleanupReport::default();
        guard.remove_if_stale(&dir, Duration::ZERO, &mut report);
        assert!(!dir.exists());
        assert!(target.join("keep.txt").exists());
        fs::remove_dir_all(&target).unwrap();
    }
}
