//! Scratch in `/tmp`: test configs, benchmark builds, screenshots and logs an AI session made there and left. Only
//! the user's own entries, untouched for a day. Claude Code keeps one folder per user (`claude-<uid>`) with a folder
//! per project and per session inside: the finished sessions go even while a live one keeps the folder busy.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::{AiCleanupReport, DAY, Guard, my_uid};

/// Not AI scratch, even when old: system and other tools' state that happens to live in `/tmp`.
const KEEP_PREFIXES: &[&str] = &["com.apple.", "homebrew", "MozillaUpdateLock", "tmux-", "launch-", "ssh-", ".X"];

/// Names that may hold something private someone parked in `/tmp` on purpose (a secret, a token, a key): left alone.
const KEEP_WORDS: &[&str] =
    &["secret", "token", "tok", "key", "credential", "password", "passwd", "vpn", "cert", ".pem", ".env", ".p12"];

/// Whether `name` (one entry of `/tmp`) is left alone whatever its age.
fn is_kept(name: &str) -> bool {
    let lower = name.to_lowercase();
    KEEP_PREFIXES.iter().any(|prefix| name.starts_with(prefix)) || KEEP_WORDS.iter().any(|word| lower.contains(word))
}

/// Folders holding one folder per project or session: cleaned inside, this many levels down, before themselves.
const NESTED_ROOTS: &[&str] = &["claude-", "codex-"];
const NESTED_DEPTH: usize = 2;

pub(super) fn clean(tmp: &Path, guard: &Guard, report: &mut AiCleanupReport) {
    let uid = my_uid();
    for entry in fs::read_dir(tmp).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.uid() != uid || is_kept(&name) {
            continue;
        }
        let path = entry.path();
        if meta.is_dir() && NESTED_ROOTS.iter().any(|root| name.starts_with(root)) {
            clean_inside(&path, NESTED_DEPTH, guard, report);
        }
        guard.remove_if_stale(&path, DAY, report);
    }
}

/// Removes the stale entries `depth` levels down in `dir`, deepest first.
fn clean_inside(dir: &Path, depth: usize, guard: &Guard, report: &mut AiCleanupReport) {
    if depth == 0 {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if entry.metadata().is_ok_and(|meta| meta.is_dir()) {
            clean_inside(&path, depth - 1, guard, report);
        }
        guard.remove_if_stale(&path, DAY, report);
    }
}

#[cfg(test)]
mod tests {
    use super::super::scratch_dir;
    use super::*;
    use std::time::{Duration, SystemTime};

    fn age(path: &Path, by: Duration) {
        let when = SystemTime::now() - by;
        let file = fs::File::options().write(true).open(path).or_else(|_| fs::File::open(path)).unwrap();
        file.set_modified(when).unwrap();
    }

    #[test]
    fn old_scratch_goes_kept_names_and_fresh_ones_stay() {
        let tmp = scratch_dir("tmp");
        for name in ["old-bench", "com.apple.thing", "fresh"] {
            fs::create_dir(tmp.join(name)).unwrap();
            fs::write(tmp.join(name).join("f"), "x").unwrap();
        }
        for name in ["old-bench", "com.apple.thing"] {
            age(&tmp.join(name).join("f"), 2 * DAY);
            age(&tmp.join(name), 2 * DAY);
        }
        let mut report = AiCleanupReport::default();
        clean(&tmp, &Guard { in_use: Vec::new(), dry_run: false }, &mut report);
        assert!(!tmp.join("old-bench").exists());
        assert!(tmp.join("com.apple.thing").exists());
        assert!(tmp.join("fresh").exists());
        assert_eq!(report.items_removed, 1);
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn a_finished_session_goes_while_a_live_one_keeps_its_root() {
        let tmp = scratch_dir("nested");
        let project = tmp.join("claude-501").join("project");
        for session in ["done", "live"] {
            fs::create_dir_all(project.join(session)).unwrap();
            fs::write(project.join(session).join("out"), "x").unwrap();
        }
        age(&project.join("done").join("out"), 2 * DAY);
        age(&project.join("done"), 2 * DAY);
        let mut report = AiCleanupReport::default();
        clean(&tmp, &Guard { in_use: Vec::new(), dry_run: false }, &mut report);
        assert!(!project.join("done").exists());
        assert!(project.join("live").join("out").exists());
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn private_looking_names_are_kept() {
        for name in ["vpn-local-secret.txt", "tok.txt", "api_token", "id_ed25519.key", "prod.env", "com.apple.launchd.x"] {
            assert!(is_kept(name), "{name}");
        }
        for name in ["cast-perf", "demo1.png", "rewrap.py", "claude-501", "look-ref"] {
            assert!(!is_kept(name), "{name}");
        }
    }
}
