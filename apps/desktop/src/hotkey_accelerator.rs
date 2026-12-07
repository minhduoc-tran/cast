//! Hotkey strings ("accelerators") like `"alt+space"` or `"cmd+shift+k"`:
//! built from a keystroke recorded in the settings panel, validated against
//! what `global-hotkey` can register, and shown to the user as `⌥ Space`.
//!
//! Keys are stored by their US-layout name: global-hotkey registers a
//! physical key position, so on AZERTY/QWERTZ/Dvorak the chord fires on the
//! key at that US position.

use global_hotkey::hotkey::HotKey;
use gpui::Keystroke;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum HotkeyRejection {
    /// Shift alone (or nothing) would steal ordinary typing system-wide.
    NeedsModifier,
    /// `global-hotkey` has no key code for it (e.g. non-ASCII keys).
    UnsupportedKey,
    /// Registering it would take a standard shortcut (⌘Q, ⌘C, …) from every app.
    Reserved,
}

/// Standard macOS chords a global hotkey would steal from every app.
const RESERVED_ACCELERATORS: &[&str] = &[
    "cmd+q", "cmd+w", "cmd+c", "cmd+v", "cmd+x", "cmd+z", "shift+cmd+z", "cmd+a", "cmd+s", "cmd+n", "cmd+t",
    "cmd+o", "cmd+p", "cmd+f", "cmd+h", "cmd+m", "cmd+,", "cmd+tab",
];

/// gpui reports shift + a symbol key as the shifted character with shift
/// dropped (⌃⇧1 arrives as `ctrl` + `!`); map it back to the US base key.
fn unshifted_us_key(key: &str) -> Option<&'static str> {
    const PAIRS: &[(&str, &str)] = &[
        ("!", "1"), ("@", "2"), ("#", "3"), ("$", "4"), ("%", "5"), ("^", "6"), ("&", "7"), ("*", "8"),
        ("(", "9"), (")", "0"), ("_", "-"), ("+", "="), ("{", "["), ("}", "]"), ("|", "\\"), (":", ";"),
        ("\"", "'"), ("<", ","), (">", "."), ("?", "/"), ("~", "`"),
    ];
    PAIRS.iter().find(|(shifted, _)| *shifted == key).map(|(_, base)| *base)
}

/// The accelerator for a keystroke pressed while recording a new hotkey.
/// Modifiers come first in a fixed order, so the same chord always gives
/// the same string.
pub fn accelerator_from_keystroke(keystroke: &Keystroke) -> Result<String, HotkeyRejection> {
    let modifiers = &keystroke.modifiers;
    let is_function_key = is_function_key(&keystroke.key);
    if !(modifiers.control || modifiers.alt || modifiers.platform || is_function_key) {
        return Err(HotkeyRejection::NeedsModifier);
    }

    let (key, shift) = match unshifted_us_key(&keystroke.key) {
        Some(base) => (base.to_owned(), true),
        None => (keystroke.key.to_lowercase(), modifiers.shift),
    };
    let mut parts = Vec::with_capacity(5);
    for (held, name) in [(modifiers.control, "ctrl"), (modifiers.alt, "alt"), (shift, "shift"), (modifiers.platform, "cmd")] {
        if held {
            parts.push(name);
        }
    }
    parts.push(&key);
    let accelerator = parts.join("+");

    if RESERVED_ACCELERATORS.contains(&accelerator.as_str()) {
        return Err(HotkeyRejection::Reserved);
    }
    accelerator
        .parse::<HotKey>()
        .map(|_| accelerator.clone())
        .map_err(|_| HotkeyRejection::UnsupportedKey)
}

/// `accelerator` (as written in the config, any order or alias) is one of
/// the system chords a global hotkey must not take, like ⌘Q.
pub fn is_reserved_accelerator(accelerator: &str) -> bool {
    let tokens: Vec<String> = accelerator.split('+').map(|token| token.trim().to_lowercase()).collect();
    let modifiers: Vec<&str> = tokens.iter().filter_map(|token| canonical_modifier(token)).collect();
    let Some(key) = tokens.iter().find(|token| canonical_modifier(token).is_none()) else {
        return false;
    };
    let mut parts: Vec<&str> = ["ctrl", "alt", "shift", "cmd"].into_iter().filter(|name| modifiers.contains(name)).collect();
    parts.push(key);
    RESERVED_ACCELERATORS.contains(&parts.join("+").as_str())
}

/// global-hotkey's modifier aliases (as a hand-edited config may use them),
/// folded onto the names this module writes.
fn canonical_modifier(token: &str) -> Option<&'static str> {
    match token {
        "ctrl" | "control" => Some("ctrl"),
        "alt" | "option" => Some("alt"),
        "shift" => Some("shift"),
        "cmd" | "command" | "super" | "meta" | "cmdorctrl" | "commandorcontrol" | "commandorctrl" | "cmdorcontrol" => {
            Some("cmd")
        }
        _ => None,
    }
}

fn is_function_key(key: &str) -> bool {
    key.strip_prefix('f')
        .and_then(|number| number.parse::<u8>().ok())
        .is_some_and(|number| (1..=24).contains(&number))
}

/// `"cmd+shift+k"` → `"⇧ ⌘ K"`, in the macOS menu order ⌃ ⌥ ⇧ ⌘.
pub fn display_accelerator(accelerator: &str) -> String {
    let tokens: Vec<String> = accelerator.split('+').map(|token| token.trim().to_lowercase()).collect();
    let modifiers: Vec<&str> = tokens.iter().filter_map(|token| canonical_modifier(token)).collect();
    let mut symbols: Vec<String> = [("ctrl", "⌃"), ("alt", "⌥"), ("shift", "⇧"), ("cmd", "⌘")]
        .into_iter()
        .filter(|(name, _)| modifiers.contains(name))
        .map(|(_, symbol)| symbol.to_owned())
        .collect();
    if let Some(key) = tokens.iter().rfind(|token| canonical_modifier(token).is_none()) {
        symbols.push(display_key(key));
    }
    symbols.join(" ")
}

fn display_key(key: &str) -> String {
    let named = match key {
        "space" => "Space",
        "enter" => "↩",
        "tab" => "⇥",
        "escape" => "⎋",
        "backspace" => "⌫",
        "delete" => "⌦",
        "up" => "↑",
        "down" => "↓",
        "left" => "←",
        "right" => "→",
        _ => return key.to_uppercase(),
    };
    named.to_owned()
}

#[cfg(test)]
mod tests {
    use super::*;
    use gpui::Modifiers;

    fn keystroke(key: &str, modifiers: Modifiers) -> Keystroke {
        Keystroke { modifiers, key: key.into(), key_char: None }
    }

    #[test]
    fn option_space_is_accepted() {
        let modifiers = Modifiers { alt: true, ..Default::default() };
        assert_eq!(accelerator_from_keystroke(&keystroke("space", modifiers)), Ok("alt+space".into()));
    }

    #[test]
    fn modifiers_are_written_in_a_fixed_order() {
        let modifiers = Modifiers { platform: true, shift: true, control: true, ..Default::default() };
        assert_eq!(accelerator_from_keystroke(&keystroke("k", modifiers)), Ok("ctrl+shift+cmd+k".into()));
    }

    #[test]
    fn plain_or_shift_only_keys_are_rejected() {
        assert_eq!(accelerator_from_keystroke(&keystroke("k", Modifiers::default())), Err(HotkeyRejection::NeedsModifier));
        let shift = Modifiers { shift: true, ..Default::default() };
        assert_eq!(accelerator_from_keystroke(&keystroke("k", shift)), Err(HotkeyRejection::NeedsModifier));
    }

    #[test]
    fn function_keys_need_no_modifier() {
        assert_eq!(accelerator_from_keystroke(&keystroke("f5", Modifiers::default())), Ok("f5".into()));
    }

    #[test]
    fn keys_global_hotkey_cannot_register_are_rejected() {
        let modifiers = Modifiers { alt: true, ..Default::default() };
        assert_eq!(accelerator_from_keystroke(&keystroke("é", modifiers)), Err(HotkeyRejection::UnsupportedKey));
    }

    #[test]
    fn standard_system_shortcuts_are_reserved() {
        let cmd = Modifiers { platform: true, ..Default::default() };
        assert_eq!(accelerator_from_keystroke(&keystroke("q", cmd)), Err(HotkeyRejection::Reserved));
        assert_eq!(accelerator_from_keystroke(&keystroke(",", cmd)), Err(HotkeyRejection::Reserved));
        // As a hand-edited config may spell them.
        assert!(is_reserved_accelerator("cmd+q"));
        assert!(is_reserved_accelerator("Q + Command"));
        assert!(is_reserved_accelerator("cmd+shift+z"));
        assert!(!is_reserved_accelerator("cmd+space"));
        assert!(!is_reserved_accelerator("alt+cmd+q"));
    }

    #[test]
    fn shifted_symbols_map_back_to_shift_plus_base_key() {
        // gpui delivers ⌃⇧1 as ctrl + "!" with shift dropped.
        let ctrl = Modifiers { control: true, ..Default::default() };
        assert_eq!(accelerator_from_keystroke(&keystroke("!", ctrl)), Ok("ctrl+shift+1".into()));
        let cmd = Modifiers { platform: true, ..Default::default() };
        assert_eq!(accelerator_from_keystroke(&keystroke("?", cmd)), Ok("shift+cmd+/".into()));
    }

    #[test]
    fn display_understands_global_hotkey_aliases() {
        assert_eq!(display_accelerator("option+space"), "⌥ Space");
        assert_eq!(display_accelerator("command+shift+k"), "⇧ ⌘ K");
    }

    #[test]
    fn display_uses_mac_symbols_in_menu_order() {
        assert_eq!(display_accelerator("alt+space"), "⌥ Space");
        assert_eq!(display_accelerator("cmd+shift+k"), "⇧ ⌘ K");
        assert_eq!(display_accelerator("ctrl+alt+up"), "⌃ ⌥ ↑");
    }
}
