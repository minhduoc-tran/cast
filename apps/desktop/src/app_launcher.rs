//! Opens the chosen application.

use std::io;
use std::path::Path;
use std::process::Command;

/// Launches (or focuses, if already running) the app bundle at `path` using
/// macOS's `open`, the same as double-clicking it in Finder.
#[cfg(target_os = "macos")]
pub fn open_application(path: &Path) -> io::Result<()> {
    // `spawn` (not `status`) so the launcher never waits on the app starting.
    let mut child = Command::new("/usr/bin/open").arg(path).spawn()?;
    // Reap `open` when it exits; a dropped Child is never waited on and stays
    // a zombie for as long as the (long-running) launcher lives.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn open_application(path: &Path) -> io::Result<()> {
    let _ = (path, Command::new("true"));
    Err(io::Error::new(io::ErrorKind::Unsupported, "opening apps is macOS-only for now"))
}
