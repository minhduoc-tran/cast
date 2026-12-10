//! Scratch in `/tmp`: test configs, benchmark builds, screenshots and logs an AI session made there and left. Only
//! the user's own entries, untouched for a day. Claude Code keeps one folder per user (`claude-<uid>`) with a folder
//! per project and per session inside: the finished sessions go even while a live one keeps the folder busy.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::{AiJunkKind, DAY, Scan, my_uid};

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

/// Lists the stale entries of `tmp`. A folder of sessions that is not stale as a whole is looked into instead, so
/// the finished sessions are listed while a live one keeps the folder busy.
pub(super) fn scan(tmp: &Path, scan: &mut Scan) {
    let uid = my_uid();
    for entry in fs::read_dir(tmp).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.uid() != uid || is_kept(&name) {
            continue;
        }
        let path = entry.path();
        if !scan.consider(&path, DAY, AiJunkKind::TmpScratch)
            && meta.is_dir()
            && NESTED_ROOTS.iter().any(|root| name.starts_with(root))
        {
            scan_inside(&path, NESTED_DEPTH, scan);
        }
    }
}

/// Lists the stale entries `depth` levels down in `dir`, a whole folder rather than what is in it.
fn scan_inside(dir: &Path, depth: usize, scan: &mut Scan) {
    if depth == 0 {
        return;
    }
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let path = entry.path();
        if !scan.consider(&path, DAY, AiJunkKind::TmpScratch) && entry.metadata().is_ok_and(|meta| meta.is_dir()) {
            scan_inside(&path, depth - 1, scan);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{AiJunkTarget, scan_later, scratch_dir};
    use super::*;

    fn listed(scan: &Scan) -> Vec<std::path::PathBuf> {
        scan.items
            .iter()
            .filter_map(|item| match &item.target {
                AiJunkTarget::Path(path) => Some(path.clone()),
                AiJunkTarget::Process { .. } => None,
            })
            .collect()
    }

    #[test]
    fn old_scratch_is_listed_and_kept_names_are_not() {
        let tmp = scratch_dir("tmp");
        for name in ["old-bench", "com.apple.thing"] {
            fs::create_dir(tmp.join(name)).unwrap();
            fs::write(tmp.join(name).join("f"), "x").unwrap();
        }
        let mut found = scan_later(2 * DAY);
        scan(&tmp, &mut found);
        assert_eq!(listed(&found), vec![tmp.join("old-bench")]);
        fs::remove_dir_all(&tmp).unwrap();
    }

    #[test]
    fn a_finished_session_is_listed_while_a_live_one_keeps_its_root() {
        let tmp = scratch_dir("nested");
        let project = tmp.join("claude-501").join("project");
        for session in ["done", "live"] {
            fs::create_dir_all(project.join(session)).unwrap();
            fs::write(project.join(session).join("out"), "x").unwrap();
        }
        // A running process names the live session: it, its project and the root are not listed whole.
        let mut found = scan_later(2 * DAY);
        found.guard.in_use.push(format!("node {}/out", project.join("live").display()));
        scan(&tmp, &mut found);
        assert_eq!(listed(&found), vec![project.join("done")]);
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
