//! Tiny helpers around `std::process::Command`.

use std::process::Command;

/// Run a program; Ok(stdout) on exit 0, otherwise Err with stderr/exit info.
pub fn run(program: &str, args: &[&str]) -> Result<String, String> {
    let out = Command::new(program)
        .args(args)
        .output()
        .map_err(|e| format!("failed to run {program}: {e}"))?;
    if out.status.success() {
        Ok(String::from_utf8_lossy(&out.stdout).into_owned())
    } else {
        let err = String::from_utf8_lossy(&out.stderr);
        let err = err.trim();
        Err(if err.is_empty() {
            format!("{program} exited with {}", out.status)
        } else {
            format!("{program}: {err}")
        })
    }
}

/// Run an AppleScript snippet via osascript.
pub fn osascript(script: &str) -> Result<(), String> {
    run("/usr/bin/osascript", &["-e", script]).map(|_| ())
}

pub const UNSUPPORTED: &str = "unsupported";
