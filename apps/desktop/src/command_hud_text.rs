//! What the HUD says after a command ran: the new state of a toggle
//! ("Wi-Fi: On"), a done message ("Trash emptied"), or the failure. `None`
//! means show nothing (lock, sleep, shut down: the screen goes away anyway).

use cast_commands::CommandId;
use cast_config::Language;

use crate::home_strings::HomeStrings;
use crate::ui_strings::UiStrings;

/// `Ok(Some(on))`: a toggle's new state; `Ok(None)`: done, no state to tell.
pub type CommandOutcome = Result<Option<bool>, String>;

pub fn command_hud_text(command: CommandId, outcome: &CommandOutcome, language: Language) -> Option<String> {
    let is_vietnamese = language == Language::Vi;
    let name = UiStrings::for_language(language).command_text(command).name;
    match outcome {
        Err(_) => Some(format!("{}: {name}", if is_vietnamese { "Không chạy được" } else { "Couldn't run" })),
        Ok(Some(on)) => toggle_subject(command, is_vietnamese).map(|subject| {
            let home = HomeStrings::for_language(language);
            format!("{subject}: {}", if *on { home.on } else { home.off })
        }),
        Ok(None) => done_text(command, is_vietnamese).or(is_toggle(command).then_some(name)).map(str::to_owned),
    }
}

/// The thing a toggle switches, as the HUD names it. Mute reports the sound:
/// "Sound: Off" reads better than "Mute: On".
fn toggle_subject(command: CommandId, is_vietnamese: bool) -> Option<&'static str> {
    Some(match (command, is_vietnamese) {
        (CommandId::ToggleDarkMode, true) => "Chế độ tối",
        (CommandId::ToggleDarkMode, false) => "Dark Mode",
        (CommandId::ToggleBluetooth, _) => "Bluetooth",
        (CommandId::ToggleWifi, _) => "Wi-Fi",
        (CommandId::ToggleKeepAwake, true) => "Giữ thức",
        (CommandId::ToggleKeepAwake, false) => "Keep Awake",
        (CommandId::ToggleMute, true) => "Âm thanh",
        (CommandId::ToggleMute, false) => "Sound",
        _ => return None,
    })
}

fn is_toggle(command: CommandId) -> bool {
    toggle_subject(command, false).is_some()
}

fn done_text(command: CommandId, is_vietnamese: bool) -> Option<&'static str> {
    Some(match (command, is_vietnamese) {
        (CommandId::EmptyTrash, true) => "Đã dọn thùng rác",
        (CommandId::EmptyTrash, false) => "Trash emptied",
        (CommandId::EjectDisks, true) => "Đã tháo ổ đĩa",
        (CommandId::EjectDisks, false) => "Disks ejected",
        (CommandId::ReloadConfig, true) => "Đã tải lại cấu hình",
        (CommandId::ReloadConfig, false) => "Config reloaded",
        _ => return None,
    })
}

/// After "Clean Up AI Leftovers": how much space it freed, how many servers it stopped, and how many ticked items it
/// left because they changed or came into use since the scan.
pub fn ai_cleanup_hud_text(report: &cast_system::AiCleanupReport, language: Language) -> String {
    let vi = language == Language::Vi;
    let mut parts = Vec::new();
    if report.items_removed > 0 || report.processes_stopped > 0 {
        let size = human_size(report.bytes_freed);
        parts.push(if vi { format!("Đã dọn {size}") } else { format!("Freed {size}") });
    }
    if report.processes_stopped > 0 {
        let count = report.processes_stopped;
        parts.push(if vi { format!("dừng {count} tiến trình") } else { format!("stopped {count} processes") });
    }
    if report.items_skipped > 0 {
        let count = report.items_skipped;
        parts.push(if vi { format!("giữ lại {count} mục vừa đổi hoặc đang dùng") } else { format!("kept {count} changed or in use") });
    }
    if parts.is_empty() {
        return (if vi { "Không có rác AI để dọn" } else { "No AI leftovers to clean" }).to_owned();
    }
    parts.join(" · ")
}

/// Bytes as the HUD shows them: "512 KB", "1.4 GB".
pub fn human_size(bytes: u64) -> String {
    const UNITS: [&str; 4] = ["KB", "MB", "GB", "TB"];
    let mut value = bytes as f64 / 1024.;
    let mut unit = 0;
    while value >= 1024. && unit + 1 < UNITS.len() {
        value /= 1024.;
        unit += 1;
    }
    let decimals = if value >= 10. || unit == 0 { 0 } else { 1 };
    format!("{value:.decimals$} {}", UNITS[unit])
}

/// The config file doesn't parse (or can't be read): nothing was changed.
pub fn reload_failed_text(language: Language) -> &'static str {
    match language {
        Language::Vi => "config.toml bị lỗi: vẫn giữ cấu hình cũ",
        Language::En => "config.toml has an error: kept the old settings",
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn toggles_tell_their_new_state() {
        assert_eq!(command_hud_text(CommandId::ToggleWifi, &Ok(Some(true)), Language::Vi).as_deref(), Some("Wi-Fi: Bật"));
        assert_eq!(command_hud_text(CommandId::ToggleMute, &Ok(Some(false)), Language::En).as_deref(), Some("Sound: Off"));
    }

    #[test]
    fn a_toggle_without_a_known_state_shows_its_name() {
        assert_eq!(command_hud_text(CommandId::ToggleMute, &Ok(None), Language::Vi).as_deref(), Some("Bật/tắt tiếng"));
    }

    #[test]
    fn one_shot_commands_say_done_or_nothing() {
        assert_eq!(command_hud_text(CommandId::EmptyTrash, &Ok(None), Language::En).as_deref(), Some("Trash emptied"));
        assert_eq!(command_hud_text(CommandId::LockScreen, &Ok(None), Language::En), None);
    }

    #[test]
    fn reloading_the_config_says_how_it_went() {
        assert_eq!(command_hud_text(CommandId::ReloadConfig, &Ok(None), Language::En).as_deref(), Some("Config reloaded"));
        assert!(reload_failed_text(Language::Vi).contains("giữ cấu hình cũ"));
    }

    #[test]
    fn failures_name_the_command() {
        let failed = Err("osascript: no permission".to_owned());
        assert_eq!(command_hud_text(CommandId::EjectDisks, &failed, Language::Vi).as_deref(), Some("Không chạy được: Tháo tất cả ổ đĩa"));
    }

    #[test]
    fn the_clean_up_hud_tells_the_space_freed() {
        let report = |bytes, items, processes| cast_system::AiCleanupReport {
            bytes_freed: bytes,
            items_removed: items,
            processes_stopped: processes,
            items_skipped: 0,
        };
        assert_eq!(ai_cleanup_hud_text(&report(0, 0, 0), Language::En), "No AI leftovers to clean");
        assert_eq!(ai_cleanup_hud_text(&report(512 * 1024 * 1024, 3, 0), Language::Vi), "Đã dọn 512 MB");
        let text = ai_cleanup_hud_text(&report(1_500_000_000, 9, 2), Language::En);
        assert_eq!(text, "Freed 1.4 GB · stopped 2 processes");
        assert_eq!(ai_cleanup_hud_text(&report(4096, 1, 0), Language::En), "Freed 4 KB");
        let skipped = cast_system::AiCleanupReport { items_skipped: 2, ..report(4096, 1, 0) };
        assert_eq!(ai_cleanup_hud_text(&skipped, Language::En), "Freed 4 KB · kept 2 changed or in use");
        let all_skipped = cast_system::AiCleanupReport { items_skipped: 1, ..report(0, 0, 0) };
        assert_eq!(ai_cleanup_hud_text(&all_skipped, Language::Vi), "giữ lại 1 mục vừa đổi hoặc đang dùng");
    }
}
