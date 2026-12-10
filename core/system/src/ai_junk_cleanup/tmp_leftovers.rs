//! Scratch AI sessions leave in temporary folders: test configs, benchmark builds, screenshots and logs.
//! - `/tmp`: any of the user's own entries untouched for an hour (the user reviews the list before anything goes).
//! - The user's own temporary folder (`$TMPDIR`, `/var/folders/…/T`): there macOS services keep their state too, so
//!   only entries named like an AI tool's or a test run's (Playwright profiles, Codex and Claude sessions, test dirs).
//!
//! Claude Code keeps one folder per user (`claude-<uid>`) with a folder per project and per session inside: the
//! finished sessions are listed even while a live one keeps the folder busy.

use std::fs;
use std::os::unix::fs::MetadataExt;
use std::path::Path;

use super::{AiJunkKind, HOUR, Scan, my_uid};

/// Untouched this long, scratch counts as left behind.
const MIN_AGE: std::time::Duration = HOUR;

/// In `$TMPDIR`, the names AI tools and the test runs they start give their scratch.
const USER_TEMP_PREFIXES: &[&str] = &[
    "playwright",
    "puppeteer",
    "com.openai.codex.",
    "codex-",
    "claude-",
    "ck-session-",
    "mcp-",
    "cast-",
    "rust-test",
    "pytest-",
    "jest_",
    "vitest-",
];

/// Not AI scratch, even when old: system and other apps' state that happens to live in `/tmp` (`com.<vendor>.…` is
/// an app's own folder, like `com.apple.launchd.…` or `com.openai.sky.CUAService`).
const KEEP_PREFIXES: &[&str] = &["com.", "homebrew", "MozillaUpdateLock", "tmux-", "launch-", "ssh-", ".X"];

/// Names that may hold something private someone parked in `/tmp` on purpose (a secret, a token, a key): left alone.
const KEEP_WORDS: &[&str] =
    &["secret", "token", "tok", "key", "credential", "password", "passwd", "vpn", "cert", ".pem", ".env", ".p12"];

/// Whether `name` (one entry of `/tmp`) is left alone whatever its age.
fn is_kept(name: &str) -> bool {
    KEEP_PREFIXES.iter().any(|prefix| name.starts_with(prefix)) || looks_private(name)
}

fn looks_private(name: &str) -> bool {
    let lower = name.to_lowercase();
    KEEP_WORDS.iter().any(|word| lower.contains(word))
}

/// Folders holding one folder per project or session: cleaned inside, this many levels down, before themselves.
const NESTED_ROOTS: &[&str] = &["claude-", "codex-"];
const NESTED_DEPTH: usize = 2;

/// Lists the stale entries of `tmp`. A folder of sessions that is not stale as a whole is looked into instead, so
/// the finished sessions are listed while a live one keeps the folder busy.
pub(super) fn scan(tmp: &Path, scan: &mut Scan) {
    scan_temp_folder(tmp, |name| !is_kept(name), scan);
}

/// Lists the AI scratch in the user's own temporary folder (see `USER_TEMP_PREFIXES`).
pub(super) fn scan_user_temp(user_temp: &Path, scan: &mut Scan) {
    let is_ai_scratch =
        |name: &str| USER_TEMP_PREFIXES.iter().any(|prefix| name.starts_with(prefix)) && !looks_private(name);
    scan_temp_folder(user_temp, is_ai_scratch, scan);
}

/// The user's own temporary folder, resolved (`/private/var/folders/…/T`), like the paths processes name.
pub(super) fn user_temp_dir() -> Option<std::path::PathBuf> {
    let mut buffer = vec![0u8; 1024];
    // SAFETY: confstr writes at most `buffer.len()` bytes, NUL included, and returns the length it needed.
    let needed = unsafe { libc::confstr(libc::_CS_DARWIN_USER_TEMP_DIR, buffer.as_mut_ptr().cast(), buffer.len()) };
    if needed == 0 || needed > buffer.len() {
        return None;
    }
    buffer.truncate(needed - 1);
    let path = std::path::PathBuf::from(String::from_utf8(buffer).ok()?);
    fs::canonicalize(path).ok()
}

/// Lists the stale entries of `dir` that the user owns and `wanted` accepts.
fn scan_temp_folder(dir: &Path, wanted: impl Fn(&str) -> bool, scan: &mut Scan) {
    let uid = my_uid();
    for entry in fs::read_dir(dir).into_iter().flatten().flatten() {
        let name = entry.file_name().to_string_lossy().into_owned();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.uid() != uid || !wanted(&name) {
            continue;
        }
        let path = entry.path();
        if !scan.consider(&path, MIN_AGE, AiJunkKind::TmpScratch)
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
        if !scan.consider(&path, MIN_AGE, AiJunkKind::TmpScratch) && entry.metadata().is_ok_and(|meta| meta.is_dir()) {
            scan_inside(&path, depth - 1, scan);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::super::{AiJunkTarget, DAY, scan_later, scratch_dir};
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
    fn in_the_user_temp_folder_only_ai_scratch_is_listed() {
        let temp = scratch_dir("user-temp");
        for name in ["playwright_chromiumdev_profile-x", "com.openai.codex.ab", "com.apple.weatherd", "heard"] {
            fs::create_dir(temp.join(name)).unwrap();
        }
        let mut found = scan_later(2 * DAY);
        scan_user_temp(&temp, &mut found);
        let mut listed = listed(&found);
        listed.sort();
        assert_eq!(listed, vec![temp.join("com.openai.codex.ab"), temp.join("playwright_chromiumdev_profile-x")]);
        fs::remove_dir_all(&temp).unwrap();
    }

    #[test]
    fn the_user_temp_folder_is_found_and_resolved() {
        let dir = user_temp_dir().unwrap();
        assert!(dir.starts_with("/private/var/folders"), "{}", dir.display());
    }

    #[test]
    fn private_looking_names_are_kept() {
        for name in ["vpn-local-secret.txt", "tok.txt", "api_token", "id_ed25519.key", "prod.env", "com.apple.launchd.x", "com.openai.sky.CUAService"] {
            assert!(is_kept(name), "{name}");
        }
        for name in ["cast-perf", "demo1.png", "rewrap.py", "claude-501", "look-ref"] {
            assert!(!is_kept(name), "{name}");
        }
    }
}
