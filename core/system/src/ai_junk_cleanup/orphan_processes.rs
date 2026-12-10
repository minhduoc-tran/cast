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

/// Sends SIGTERM to each orphaned server (`dry_run`: only names it); how many it reached.
pub(super) fn stop_orphans(processes: &[RunningProcess], dry_run: bool) -> usize {
    let (uid, me) = (my_uid(), std::process::id() as i32);
    let orphans = processes.iter().filter(|process| process.pid != me && is_orphaned_server(process, uid));
    if dry_run {
        return orphans.inspect(|process| eprintln!("would stop {} {}", process.pid, process.command)).count();
    }
    // SAFETY: plain kill(2) on a pid read from ps; a pid gone since is reported as an error, nothing else.
    orphans.filter(|process| unsafe { libc::kill(process.pid, libc::SIGTERM) } == 0).count()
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
