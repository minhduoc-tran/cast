//! Typing ⌘V into the app that was in front once the launcher is out of
//! the way (the last step of pasting a clip).

use std::time::Duration;

use gpui::{Context, Task};

use super::LauncherView;
use crate::clipboard_strings::ClipboardStrings;
use crate::macos_paste_keystroke::{is_secure_input_on, modifiers_held, post_command_v};
use crate::macos_pasteboard::frontmost_app;

const POLL: Duration = Duration::from_millis(15);
/// Hiding finishes a couple of frames later, then macOS re-activates the
/// previous app: a ⌘V sent before that lands nowhere.
const FOCUS_TIMEOUT: Duration = Duration::from_secs(1);
/// ⌘ may still be down from ⌘Enter-style chords; typing ⌘V under the
/// user's own modifiers would turn it into another shortcut.
const MODIFIER_TIMEOUT: Duration = Duration::from_secs(1);
/// A freshly activated window still has to hand a text field the focus.
const SETTLE: Duration = Duration::from_millis(40);

impl LauncherView {
    pub(super) fn paste_into_front_app(&mut self, cx: &mut Context<Self>) -> Task<()> {
        let own_pid = std::process::id() as i32;
        cx.spawn(async move |this, cx| {
            let mut waited = Duration::ZERO;
            while frontmost_app().is_none_or(|(_, pid)| pid == own_pid) {
                if waited >= FOCUS_TIMEOUT {
                    eprintln!("cast: paste skipped, the previous app never took focus");
                    return;
                }
                cx.background_executor().timer(POLL).await;
                waited += POLL;
            }
            let mut waited = Duration::ZERO;
            while modifiers_held() && waited < MODIFIER_TIMEOUT {
                cx.background_executor().timer(POLL).await;
                waited += POLL;
            }
            cx.background_executor().timer(SETTLE).await;

            if is_secure_input_on() {
                let _ = this.update(cx, |this, cx| {
                    let strings = ClipboardStrings::for_language(this.settings.language);
                    this.show_hud(strings.hud_secure_input, cx);
                });
            } else if let Err(error) = post_command_v() {
                eprintln!("cast: could not paste: {error}");
            }
        })
    }
}
