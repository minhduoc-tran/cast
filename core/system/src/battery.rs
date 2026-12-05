//! Battery state from `pmset -g batt`.

use crate::command::run;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BatteryStatus {
    pub percent: u8,
    pub charging: bool,
}

/// Parse `pmset -g batt` output. None when there is no internal battery.
pub(crate) fn parse_pmset_batt(text: &str) -> Option<BatteryStatus> {
    let line = text.lines().find(|l| l.contains("InternalBattery"))?;
    let pct_pos = line.find('%')?;
    let digits: String = line[..pct_pos]
        .chars()
        .rev()
        .take_while(char::is_ascii_digit)
        .collect::<Vec<_>>()
        .into_iter()
        .rev()
        .collect();
    let percent = digits.parse::<u8>().ok()?.min(100);
    let lower = line.to_lowercase();
    let charging = lower.contains("charging") && !lower.contains("discharging");
    Some(BatteryStatus { percent, charging })
}

pub(crate) fn read_battery() -> Option<BatteryStatus> {
    parse_pmset_batt(&run("/usr/bin/pmset", &["-g", "batt"]).ok()?)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn charging() {
        let s = "Now drawing from 'AC Power'\n -InternalBattery-0 (id=1234)\t85%; charging; 1:02 remaining present: true\n";
        assert_eq!(parse_pmset_batt(s), Some(BatteryStatus { percent: 85, charging: true }));
    }

    #[test]
    fn discharging() {
        let s = "Now drawing from 'Battery Power'\n -InternalBattery-0 (id=1)\t39%; discharging; 2:44 remaining present: true\n";
        assert_eq!(parse_pmset_batt(s), Some(BatteryStatus { percent: 39, charging: false }));
    }

    #[test]
    fn charged() {
        let s = " -InternalBattery-0 (id=1)\t100%; charged; 0:00 remaining present: true";
        assert_eq!(parse_pmset_batt(s), Some(BatteryStatus { percent: 100, charging: false }));
    }

    #[test]
    fn no_battery() {
        assert_eq!(parse_pmset_batt("Now drawing from 'AC Power'\n"), None);
    }
}
