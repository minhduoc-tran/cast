//! The launcher's side of the AI clean-up review window (see `ai_cleanup_window`): the command opens it in the
//! launcher's place; when it closes after cleaning the HUD says what was freed and focus goes back to the app before,
//! when it is cancelled the launcher comes back.

use cast_commands::CommandId;
use cast_system::AiCleanupReport;
use gpui::{Context, Window};

use super::LauncherView;
use crate::ai_cleanup_window::AiCleanupWindow;
use crate::command_hud_text::{ai_cleanup_hud_text, command_hud_text};

impl LauncherView {
    /// The launcher steps aside and the review window comes up (or to the front if it is already open).
    pub(super) fn open_ai_cleanup_window(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let launcher_window = window.window_handle().downcast::<LauncherView>();
        self.put_launcher_away(false, window, cx);
        if let Some(handle) = self.ai_cleanup_window {
            if handle.update(cx, |_, window, _| window.activate()).is_ok() {
                return;
            }
            self.ai_cleanup_window = None;
        }
        let Some(launcher_window) = launcher_window else {
            return;
        };
        let (theme, language) = (self.theme(), self.settings.language);
        // Opened once this update is over, not in the middle of it.
        cx.spawn(async move |this, cx| {
            let handle = cx.update(|cx| AiCleanupWindow::open(launcher_window, theme, language, cx));
            let _ = this.update(cx, |this, _| this.ai_cleanup_window = handle);
        })
        .detach();
    }

    /// `outcome`: what cleaning did, or `None` if the window was cancelled (nothing removed).
    pub fn on_ai_cleanup_window_closed(
        &mut self,
        outcome: Option<Result<AiCleanupReport, String>>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        self.ai_cleanup_window = None;
        let Some(outcome) = outcome else {
            self.return_from_own_window(true, window, cx);
            return;
        };
        let language = self.settings.language;
        let text = match &outcome {
            Ok(report) => ai_cleanup_hud_text(report, language),
            Err(error) => {
                eprintln!("cast: AI clean-up failed: {error}");
                command_hud_text(CommandId::CleanAiJunk, &Err(error.clone()), language).unwrap_or_default()
            }
        };
        self.show_hud(&text, cx);
        self.return_from_own_window(false, window, cx);
    }
}
