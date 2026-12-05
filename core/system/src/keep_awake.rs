//! "Keep awake" via a `caffeinate` child that dies with the launcher.

use std::process::{Child, Command, Stdio};

use crate::command::UNSUPPORTED;

#[derive(Default)]
pub struct KeepAwake {
    child: Option<Child>,
}

impl KeepAwake {
    pub fn new() -> Self {
        Self::default()
    }

    /// True while the caffeinate child is alive; reaps an exited child.
    pub fn is_on(&mut self) -> bool {
        match self.child.as_mut().map(Child::try_wait) {
            Some(Ok(None)) => true,
            Some(_) => {
                self.child = None; // exited (or unqueryable): drop it
                false
            }
            None => false,
        }
    }

    pub fn set(&mut self, on: bool) -> Result<(), String> {
        if !cfg!(target_os = "macos") {
            return Err(UNSUPPORTED.into());
        }
        if on {
            if self.is_on() {
                return Ok(());
            }
            // -d: prevent display sleep, -i: prevent idle sleep, -w: exit with this pid.
            let child = Command::new("/usr/bin/caffeinate")
                .args(["-di", "-w", &std::process::id().to_string()])
                .stdin(Stdio::null())
                .stdout(Stdio::null())
                .stderr(Stdio::null())
                .spawn()
                .map_err(|e| format!("failed to start caffeinate: {e}"))?;
            self.child = Some(child);
        } else {
            self.stop();
        }
        Ok(())
    }

    fn stop(&mut self) {
        if let Some(mut c) = self.child.take() {
            let _ = c.kill();
            let _ = c.wait();
        }
    }
}

impl Drop for KeepAwake {
    fn drop(&mut self) {
        self.stop();
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    /// Spawns a real caffeinate (harmless; no system settings changed).
    #[test]
    fn toggle() {
        let mut k = KeepAwake::new();
        assert!(!k.is_on());
        k.set(true).unwrap();
        assert!(k.is_on());
        k.set(true).unwrap();
        k.set(false).unwrap();
        assert!(!k.is_on());
    }
}
