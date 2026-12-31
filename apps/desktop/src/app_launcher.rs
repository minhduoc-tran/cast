//! Opens the chosen app, file or folder (in its default app or a chosen
//! one), or a web page, or shows a file in Finder.

use std::io;
use std::path::Path;
use std::process::Command;

/// Opens `path` with macOS's `open`, the same as double-clicking it in
/// Finder: launches (or focuses) an app, opens a file in its default app,
/// a folder in Finder.
#[cfg(target_os = "macos")]
pub fn open_path(path: &Path) -> io::Result<()> {
    spawn_open(open_command(path).arg(path))
}

/// Opens a file or plugin command URL in a specific application bundle.
#[cfg(target_os = "macos")]
pub fn open_with(target: impl AsRef<std::ffi::OsStr>, app: &Path) -> io::Result<()> {
    spawn_open(open_command(app).arg("-a").arg(app).arg(target))
}

/// `open`; an extension also gets where this Cast's settings are, as Quick Notes keeps its library there.
#[cfg(target_os = "macos")]
fn open_command(app: &Path) -> Command {
    let mut command = Command::new("/usr/bin/open");
    if let Some(config) = std::env::var_os("CAST_CONFIG_PATH")
        && cast_indexing::plugin_directory().is_some_and(|folder| app.parent() == Some(folder.as_path()))
    {
        let mut pair = std::ffi::OsString::from("CAST_CONFIG_PATH=");
        pair.push(config);
        command.arg("--env").arg(pair);
    }
    command
}

/// Opens `url` in the default browser.
#[cfg(target_os = "macos")]
pub fn open_url(url: &str) -> io::Result<()> {
    spawn_open(Command::new("/usr/bin/open").arg(url))
}

/// Opens a Finder window on the folder holding `path`, with it selected.
#[cfg(target_os = "macos")]
pub fn reveal_in_finder(path: &Path) -> io::Result<()> {
    spawn_open(Command::new("/usr/bin/open").arg("-R").arg(path))
}

#[cfg(target_os = "macos")]
fn spawn_open(command: &mut Command) -> io::Result<()> {
    // `spawn` (not `status`) so the launcher never waits on the app starting.
    let mut child = command.spawn()?;
    // Reap `open` when it exits; a dropped Child is never waited on and stays
    // a zombie for as long as the (long-running) launcher lives.
    std::thread::spawn(move || {
        let _ = child.wait();
    });
    Ok(())
}

#[cfg(not(target_os = "macos"))]
pub fn open_path(path: &Path) -> io::Result<()> {
    let _ = (path, Command::new("true"));
    Err(io::Error::new(io::ErrorKind::Unsupported, "opening is macOS-only for now"))
}

#[cfg(not(target_os = "macos"))]
pub fn open_with(target: impl AsRef<std::ffi::OsStr>, _app: &Path) -> io::Result<()> {
    open_path(Path::new(target.as_ref()))
}

#[cfg(not(target_os = "macos"))]
pub fn open_url(url: &str) -> io::Result<()> {
    open_path(Path::new(url))
}

#[cfg(not(target_os = "macos"))]
pub fn reveal_in_finder(path: &Path) -> io::Result<()> {
    open_path(path)
}
