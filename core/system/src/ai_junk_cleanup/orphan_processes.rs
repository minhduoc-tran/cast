//! MCP and dev servers left running after the program that started them (a Claude Code or Codex session, an
//! `npm run dev`) quit: macOS hands such a process to launchd (parent 1). Only the user's own, only ones that look
//! like an AI tool's server, only after an hour. A server whose parent is alive is in use, however old it is.

use std::time::Duration;

use super::{HOUR, my_uid};
use crate::command::run;

/// A line of `ps`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(super) struct RunningProcess {
    pub pid: i32,
    pub parent: i32,
    pub uid: u32,
    pub running_for: Duration,
    pub command: String,
}

/// Words in the command line of the servers AI tools start.
const SERVER_MARKERS: &[&str] = &[
    "mcp",
    "vite",
    "next dev",
    "webpack serve",
    "npm exec",
    "npx ",
    "uvx ",
    "playwright",
    "chrome-devtools",
    "--remote-debugging-port",
];

/// Every process, from `ps`.
pub(super) fn running_processes() -> Result<Vec<RunningProcess>, String> {
    let out = run("/bin/ps", &["-axww", "-o", "pid=,ppid=,uid=,etime=,command="])?;
    Ok(out.lines().filter_map(parse_line).collect())
}

/// The working folders of this user's processes (a server started in a `/tmp` folder may never name it). `lsof`
/// exits non-zero when it can't see some process; what it printed still counts.
pub(super) fn working_directories() -> Vec<String> {
    let uid = my_uid().to_string();
    let out = std::process::Command::new("/usr/sbin/lsof").args(["-a", "-u", &uid, "-d", "cwd", "-Fn"]).output();
    match out {
        Ok(out) => String::from_utf8_lossy(&out.stdout).lines().filter_map(|line| line.strip_prefix('n')).map(str::to_owned).collect(),
        Err(error) => {
            eprintln!("cast: lsof: {error}");
            Vec::new()
        }
    }
}

/// The orphaned servers among `processes` (never Cast itself).
pub(super) fn orphans(processes: &[RunningProcess]) -> impl Iterator<Item = &RunningProcess> {
    let (uid, me) = (my_uid(), std::process::id() as i32);
    processes.iter().filter(move |process| process.pid != me && is_orphaned_server(process, uid))
}

/// Whether `pid` is still the orphaned server the scan found: same command (a reused pid is another program).
pub(super) fn is_still_orphaned(processes: &[RunningProcess], pid: i32, command: &str) -> bool {
    orphans(processes).any(|process| process.pid == pid && process.command == command)
}

/// Sends SIGTERM; whether it reached the process.
pub(super) fn stop(pid: i32) -> bool {
    // SAFETY: plain kill(2) on a pid read from ps; a pid gone since is reported as an error, nothing else.
    unsafe { libc::kill(pid, libc::SIGTERM) == 0 }
}

fn is_orphaned_server(process: &RunningProcess, uid: u32) -> bool {
    let command = process.command.to_lowercase();
    process.parent == 1
        && process.uid == uid
        && process.running_for >= HOUR
        && !command.contains("cast")
        && SERVER_MARKERS.iter().any(|marker| command.contains(marker))
}

fn parse_line(line: &str) -> Option<RunningProcess> {
    let mut fields = line.split_whitespace();
    let pid = fields.next()?.parse().ok()?;
    let parent = fields.next()?.parse().ok()?;
    let uid = fields.next()?.parse().ok()?;
    let running_for = parse_elapsed(fields.next()?)?;
    let command = fields.collect::<Vec<_>>().join(" ");
    Some(RunningProcess { pid, parent, uid, running_for, command })
}

/// `ps`'s elapsed time: `[[dd-]hh:]mm:ss`.
fn parse_elapsed(text: &str) -> Option<Duration> {
    let (days, clock) = match text.split_once('-') {
        Some((days, clock)) => (days.parse::<u64>().ok()?, clock),
        None => (0, text),
    };
    let parts = clock.split(':').map(|part| part.parse::<u64>().ok()).collect::<Option<Vec<_>>>()?;
    let seconds = match parts.as_slice() {
        [minutes, seconds] => minutes * 60 + seconds,
        [hours, minutes, seconds] => hours * 3600 + minutes * 60 + seconds,
        _ => return None,
    };
    Some(Duration::from_secs(days * 86_400 + seconds))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn elapsed_times_parse() {
        assert_eq!(parse_elapsed("05:07"), Some(Duration::from_secs(307)));
        assert_eq!(parse_elapsed("17:10:08"), Some(Duration::from_secs(17 * 3600 + 608)));
        assert_eq!(parse_elapsed("04-23:37:06"), Some(Duration::from_secs(4 * 86_400 + 23 * 3600 + 37 * 60 + 6)));
        assert_eq!(parse_elapsed("x"), None);
    }

    #[test]
    fn only_old_orphaned_servers_of_this_user_are_stopped() {
        let line = |parent: i32, uid: u32, elapsed: &str, command: &str| {
            parse_line(&format!("4242 {parent} {uid} {elapsed} {command}")).unwrap()
        };
        let server = "npm exec chrome-devtools-mcp@1.6.0";
        assert!(is_orphaned_server(&line(1, 501, "02-01:00:00", server), 501));
        assert!(!is_orphaned_server(&line(2934, 501, "04-23:00:00", server), 501), "its session is alive");
        assert!(!is_orphaned_server(&line(1, 0, "02-01:00:00", server), 501), "another user's");
        assert!(!is_orphaned_server(&line(1, 501, "10:00", server), 501), "just started");
        assert!(!is_orphaned_server(&line(1, 501, "02-01:00:00", "/usr/sbin/cfprefsd agent"), 501), "not a server");
        assert!(!is_orphaned_server(&line(1, 501, "02-01:00:00", "/Applications/Cast.app/cast-mcp"), 501));
    }
}
