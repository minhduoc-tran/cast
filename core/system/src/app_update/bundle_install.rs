//! Replacing the running Cast.app with a downloaded release.
//!
//! Everything happens in a hidden folder next to the app (same volume, so
//! the final swap is one atomic exchange): download, unzip, check, swap. The new
//! bundle must pass `codesign --verify` against the running app's own
//! designated requirement (bundle id + the "Cast Code Signing" certificate),
//! so only a Cast signed by the same key is ever installed, and macOS keeps
//! its Accessibility permission. Any failure leaves the old app in place.

use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

use super::AppRelease;
use crate::command::run;

/// The Cast.app this process runs from; `None` for a bare binary (a
/// `cargo run` build), which can't update itself.
pub fn running_app_bundle() -> Option<PathBuf> {
    let exe = std::env::current_exe().ok()?;
    let macos_dir = exe.parent()?;
    let contents = macos_dir.parent()?;
    let bundle = contents.parent()?;
    let is_bundle = macos_dir.file_name()? == "MacOS"
        && contents.file_name()? == "Contents"
        && bundle.extension().is_some_and(|extension| extension == "app");
    is_bundle.then(|| bundle.to_path_buf())
}

/// Downloads `release` and puts it in place of `app`. Blocking (the
/// download is ~15 MB); call off the main thread. Quit and relaunch after.
pub fn install_update(release: &AppRelease, app: &Path) -> Result<(), String> {
    let requirement = designated_requirement(app)?;
    let folder = app.parent().ok_or("the app has no parent folder")?;
    let staging = StagingDir::create(folder.join(".cast-update"))?;

    let zip = staging.path.join("Cast.zip");
    run(
        "/usr/bin/curl",
        &[
            "--silent",
            "--show-error",
            "--fail",
            "--location",
            "--proto",
            "=https",
            "--proto-redir",
            "=https",
            "--max-filesize",
            "200M",
            "--max-time",
            "600",
            "--output",
            path_str(&zip)?,
            &release.zip_url,
        ],
    )
    .map_err(|error| format!("download failed: {error}"))?;
    let unzipped = staging.path.join("new");
    run("/usr/bin/ditto", &["-x", "-k", path_str(&zip)?, path_str(&unzipped)?])
        .map_err(|error| format!("could not unzip the update: {error}"))?;
    let new_app = single_app_in(&unzipped)?;

    verify_signature(&new_app, &requirement)?;
    let version = bundle_version(&new_app)?;
    if version != release.version {
        return Err(format!("the download is version {version}, expected {}", release.version));
    }
    // curl doesn't quarantine, but a copy that is quarantined would be
    // translocated (read-only) on its first launch.
    let _ = run("/usr/bin/xattr", &["-dr", "com.apple.quarantine", path_str(&new_app)?]);

    // The old bundle ends up where the new one was, inside `staging`,
    // which is deleted on drop.
    swap_paths(&new_app, app).map_err(|error| format!("could not put the new app in place: {error}"))
}

/// Exchanges two paths in one step (`renamex_np` with `RENAME_SWAP`): there
/// is never a moment without an app at `app`, and on failure nothing moved.
fn swap_paths(new_app: &Path, app: &Path) -> Result<(), String> {
    use std::ffi::CString;
    use std::os::unix::ffi::OsStrExt;
    let from = CString::new(new_app.as_os_str().as_bytes()).map_err(|error| error.to_string())?;
    let to = CString::new(app.as_os_str().as_bytes()).map_err(|error| error.to_string())?;
    // SAFETY: two valid NUL-terminated paths that outlive the call.
    let status = unsafe { libc::renamex_np(from.as_ptr(), to.as_ptr(), libc::RENAME_SWAP) };
    if status == 0 { Ok(()) } else { Err(std::io::Error::last_os_error().to_string()) }
}

/// Starts `app` once this process has exited (call right before quitting).
pub fn relaunch_when_exited(app: &Path) -> Result<(), String> {
    let pid = std::process::id();
    // The path goes in as `$1`, never into the script text.
    let script = format!("while kill -0 {pid} 2>/dev/null; do sleep 0.2; done; /usr/bin/open \"$1\"");
    Command::new("/bin/sh")
        .args(["-c", &script, "cast-relaunch", path_str(app)?])
        .stdin(Stdio::null())
        .stdout(Stdio::null())
        .stderr(Stdio::null())
        .spawn()
        .map(|_| ())
        .map_err(|error| format!("could not schedule the relaunch: {error}"))
}

/// The requirement macOS checks this app's signature against, as text
/// (`identifier "…" and certificate leaf = H"…"`). An ad-hoc signature has
/// only a hash in it, which no other build can meet: refused up front.
fn designated_requirement(app: &Path) -> Result<String, String> {
    let output = Command::new("/usr/bin/codesign")
        .args(["--display", "--requirements", "-", path_str(app)?])
        .output()
        .map_err(|error| format!("failed to run codesign: {error}"))?;
    // codesign prints the requirement on stdout or stderr depending on version.
    let text = format!("{}{}", String::from_utf8_lossy(&output.stdout), String::from_utf8_lossy(&output.stderr));
    let requirement = text
        .lines()
        .find_map(|line| line.trim().strip_prefix("designated => "))
        .map(str::to_owned)
        .ok_or("this Cast is not signed, so an update can't be checked")?;
    if !requirement.contains("certificate") {
        return Err("this Cast has no signing certificate, so an update can't be checked".into());
    }
    Ok(requirement)
}

fn verify_signature(new_app: &Path, requirement: &str) -> Result<(), String> {
    let requirement = format!("={requirement}");
    run(
        "/usr/bin/codesign",
        &["--verify", "--deep", "--strict", "--test-requirement", &requirement, path_str(new_app)?],
    )
    .map(|_| ())
    .map_err(|error| format!("the update is not signed by Cast's certificate: {error}"))
}

fn bundle_version(app: &Path) -> Result<String, String> {
    let plist = app.join("Contents/Info.plist");
    run("/usr/bin/plutil", &["-extract", "CFBundleShortVersionString", "raw", "-o", "-", path_str(&plist)?])
        .map(|version| version.trim().to_owned())
        .map_err(|error| format!("could not read the update's version: {error}"))
}

/// The one `.app` the zip held.
fn single_app_in(folder: &Path) -> Result<PathBuf, String> {
    let apps: Vec<PathBuf> = std::fs::read_dir(folder)
        .map_err(|error| format!("could not read the unzipped update: {error}"))?
        .filter_map(|entry| entry.ok().map(|entry| entry.path()))
        .filter(|path| path.extension().is_some_and(|extension| extension == "app"))
        .collect();
    match apps.as_slice() {
        [app] => Ok(app.clone()),
        _ => Err(format!("expected one app in the update, found {}", apps.len())),
    }
}

fn path_str(path: &Path) -> Result<&str, String> {
    path.to_str().ok_or_else(|| format!("path is not UTF-8: {}", path.display()))
}

/// A scratch folder, emptied first and removed when dropped.
struct StagingDir {
    path: PathBuf,
}

impl StagingDir {
    fn create(path: PathBuf) -> Result<Self, String> {
        // Left over from an update that crashed half-way.
        let _ = std::fs::remove_dir_all(&path);
        std::fs::create_dir(&path)
            .map_err(|error| format!("can't write next to the app ({}): {error}", path.display()))?;
        Ok(Self { path })
    }
}

impl Drop for StagingDir {
    fn drop(&mut self) {
        let _ = std::fs::remove_dir_all(&self.path);
    }
}
