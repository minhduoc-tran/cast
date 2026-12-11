//! Which apps are open, so their caches are left alone: the bundle ids of the running apps (`lsappinfo`) and the
//! names of the user's running programs (`ps`).

use std::collections::HashSet;

use super::my_uid;
use super::orphan_processes::RunningProcess;

/// Whose cache a folder is, checked when the scan lists it and again just before it goes.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) enum CacheOwner {
    /// An app known by its bundle id, and its bundle's name (`Google Chrome`) in case `lsappinfo` can't tell.
    App { bundle_id: &'static str, bundle: &'static str },
    /// A tool busy while a process's command line holds one of these (`GradleDaemon`, `Xcode.app`).
    Busy(&'static [&'static str]),
    /// A folder of `~/Library/Caches`, named after its app's bundle id or program.
    Folder(String),
}

/// The running apps and programs at one moment.
#[derive(Debug, Default)]
pub(super) struct RunningApps {
    /// Lowercase.
    bundle_ids: Vec<String>,
    /// The user's programs' file names, lowercase.
    programs: HashSet<String>,
    /// The user's processes' command lines.
    commands: Vec<String>,
}

impl RunningApps {
    /// What runs now. Without `lsappinfo`, only the programs `ps` listed are known.
    pub(super) fn now(processes: &[RunningProcess]) -> Self {
        let apps = crate::command::run("/usr/bin/lsappinfo", &["list"]).unwrap_or_default();
        Self::from_parts(&apps, processes, my_uid())
    }

    pub(super) fn from_parts(lsappinfo: &str, processes: &[RunningProcess], uid: u32) -> Self {
        let bundle_ids = lsappinfo
            .lines()
            .filter_map(|line| line.trim().strip_prefix("bundleID=\"")?.strip_suffix('"'))
            .map(str::to_ascii_lowercase)
            .collect();
        let mine: Vec<_> = processes.iter().filter(|process| process.uid == uid).collect();
        let programs = mine.iter().filter_map(|process| program_name(&process.command)).collect();
        let commands = mine.iter().map(|process| process.command.clone()).collect();
        Self { bundle_ids, programs, commands }
    }

    /// Whether `owner`'s app or tool is running.
    pub(super) fn runs(&self, owner: &CacheOwner) -> bool {
        match owner {
            CacheOwner::App { bundle_id, bundle } => {
                let program_path = format!("/{bundle}.app/Contents/MacOS/");
                self.bundle_ids.iter().any(|running| running.eq_ignore_ascii_case(bundle_id))
                    || self.commands.iter().any(|command| command.contains(&program_path))
            }
            CacheOwner::Busy(markers) => {
                self.commands.iter().any(|command| markers.iter().any(|marker| command.contains(marker)))
            }
            CacheOwner::Folder(name) => self.runs_folder_app(name),
        }
    }

    /// A cache folder is its app's when its name is the app's bundle id (or one inside it, `com.vng.zalo.ShipIt`),
    /// or the program's name (`Codex`, `zen`), or a bundle id ending in it (`com.tdesktop.Telegram`).
    fn runs_folder_app(&self, name: &str) -> bool {
        let name = name.to_ascii_lowercase();
        let in_bundle =
            |id: &String| name == *id || name.strip_prefix(id.as_str()).is_some_and(|rest| rest.starts_with('.'));
        let last_word = name.rsplit('.').next().unwrap_or(&name);
        self.bundle_ids.iter().any(in_bundle) || self.programs.contains(&name) || self.programs.contains(last_word)
    }
}

/// A command line's program file name, lowercase: `/Applications/Zed.app/Contents/MacOS/zed --foo` is `zed`.
fn program_name(command: &str) -> Option<String> {
    // App paths hold spaces ("Google Chrome.app"): the program ends where its arguments start, after the bundle.
    let program = match command.find(".app/Contents/MacOS/") {
        Some(at) => {
            let rest = &command[at + ".app/Contents/MacOS/".len()..];
            rest.split(" -").next().unwrap_or(rest).trim()
        }
        None => command.split_whitespace().next()?.rsplit('/').next()?,
    };
    (!program.is_empty()).then(|| program.to_ascii_lowercase())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn process(command: &str, uid: u32) -> RunningProcess {
        RunningProcess { pid: 1, parent: 1, uid, running_for: std::time::Duration::ZERO, command: command.into() }
    }

    fn running() -> RunningApps {
        let lsappinfo = "  bundleID=\"com.google.Chrome\"\n  bundleID=[ NULL ]\n  bundleID=\"com.vng.zalo\"\n";
        let processes = [
            process("/Applications/Zed.app/Contents/MacOS/zed --foreground", 501),
            process("/Applications/Google Chrome.app/Contents/MacOS/Google Chrome --flag", 501),
            process("/usr/local/bin/telegram", 501),
            process("java -cp x org.gradle.launcher.daemon.bootstrap.GradleDaemon 8.5", 501),
            process("/usr/sbin/someone-elses", 0),
        ];
        RunningApps::from_parts(lsappinfo, &processes, 501)
    }

    #[test]
    fn bundles_and_busy_tools_are_found() {
        let apps = running();
        assert!(apps.runs(&CacheOwner::App { bundle_id: "com.google.Chrome", bundle: "Google Chrome" }));
        assert!(!apps.runs(&CacheOwner::App { bundle_id: "app.zen-browser.zen", bundle: "Zen" }));
        // Without lsappinfo, the program's path still tells.
        let ps_only = RunningApps::from_parts("", &[process("/Applications/Zen.app/Contents/MacOS/zen", 501)], 501);
        assert!(ps_only.runs(&CacheOwner::App { bundle_id: "app.zen-browser.zen", bundle: "Zen" }));
        assert!(apps.runs(&CacheOwner::Busy(&["GradleDaemon"])));
        assert!(!apps.runs(&CacheOwner::Busy(&["xcodebuild"])));
    }

    #[test]
    fn cache_folders_match_their_app() {
        let apps = running();
        let runs = |name: &str| apps.runs(&CacheOwner::Folder(name.into()));
        assert!(runs("com.google.Chrome"));
        assert!(runs("com.vng.zalo.ShipIt"), "inside a running app's bundle id");
        assert!(runs("Zed"), "the program's name");
        assert!(runs("com.tdesktop.Telegram"), "a bundle id ending in the program's name");
        assert!(!runs("Codex"));
        assert!(!runs("com.vng"), "a shorter id is another vendor's folder");
        assert!(!runs("someone-elses"), "another user's program");
    }

    #[test]
    fn program_names_keep_spaces_inside_app_bundles() {
        assert_eq!(program_name("/A/Google Chrome.app/Contents/MacOS/Google Chrome --x").as_deref(), Some("google chrome"));
        assert_eq!(program_name("/usr/bin/go build ./...").as_deref(), Some("go"));
        assert_eq!(program_name("").as_deref(), None);
    }
}
