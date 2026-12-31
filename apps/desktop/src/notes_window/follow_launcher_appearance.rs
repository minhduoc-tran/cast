//! The notes window draws with the launcher's theme and language. It used to take them once, when it opened, so a
//! theme, colour, font or language picked in Settings while it was open only showed after closing it. Now it
//! watches the launcher and takes them again whenever they change, transparency (the glass tint and the fill over
//! it) included.

use gpui::{Context, Entity, Window};

use super::NotesWindow;
use crate::launcher_view::LauncherView;

impl NotesWindow {
    /// The window's background, behind the list and the editor: over glass, the launcher's card colour at its
    /// see-through (Settings → Appearance), so the transparency slider changes both alike; without glass, solid.
    pub(super) fn window_fill(&self) -> gpui::Rgba {
        #[cfg(target_os = "macos")]
        if self.glass.is_some() {
            return self.theme.panel_bg;
        }
        self.theme.solid(self.theme.panel_bg)
    }

    /// The launcher changed (it redraws for many reasons): redraw only if its theme or language did.
    pub(super) fn follow_launcher_appearance(
        &mut self,
        launcher: &Entity<LauncherView>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let launcher = launcher.read(cx);
        let (theme, language) = (launcher.theme(), launcher.settings().language);
        if theme == self.theme && language == self.language {
            return;
        }
        // The title bar and native controls follow light/dark too.
        #[cfg(target_os = "macos")]
        if theme.is_dark != self.theme.is_dark
            && let Err(error) = crate::macos_native_window::set_window_appearance(window, theme.is_dark)
        {
            eprintln!("cast: notes window: {error}");
        }
        if language != self.language {
            // The window's name (Mission Control, the Window menu).
            window.set_window_title(crate::notes_strings::NotesStrings::for_language(language).title);
        }
        #[cfg(target_os = "macos")]
        if let Some(glass) = &self.glass
            && theme.glass_tint != self.theme.glass_tint
        {
            glass.set_tint(theme.glass_tint);
        }
        self.theme = theme;
        self.language = language;
        self.restyle_text(cx);
        cx.notify();
    }
}
