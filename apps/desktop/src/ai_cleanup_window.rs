//! The "Clean Up" review window: it opens saying what it looks for and scans (in the background) only
//! when the user presses Scan (or Enter), then lists what it found, grouped by kind, each with its size and age and a tick. Nothing is removed until the user presses Clean (or Enter); only the
//! ticked items go, each checked again (see `cast_system::clean_ai_junk_items`). Esc or Cancel: nothing happens and
//! the launcher comes back. When it is done the window goes and the HUD says what was freed.

use cast_config::Language;
use cast_system::{AiCleanupReport, AiJunkItem};
use gpui::{
    App, Bounds, Context, FocusHandle, KeyDownEvent, ScrollHandle, Task, Window, WindowBounds, WindowHandle,
    WindowOptions, prelude::*, px, size,
};

use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;

const WIDTH: f32 = 680.;
const HEIGHT: f32 = 520.;

/// Where the window is at.
pub(crate) enum Stage {
    /// Just opened: says what a scan looks for; nothing runs until Scan is pressed.
    Ready,
    Scanning,
    Review,
    Cleaning,
    Failed(String),
}

pub struct AiCleanupWindow {
    launcher_window: WindowHandle<LauncherView>,
    pub(crate) theme: LauncherTheme,
    pub(crate) language: Language,
    pub(crate) stage: Stage,
    /// What the scan found, grouped by kind, largest first in each group.
    pub(crate) items: Vec<AiJunkItem>,
    /// Which of `items` go when Clean is pressed (all, to start with).
    pub(crate) ticked: Vec<bool>,
    /// The row ↑↓ moves and Space ticks.
    pub(crate) highlighted: usize,
    pub(crate) focus: FocusHandle,
    pub(crate) scroll: ScrollHandle,
    _work: Option<Task<()>>,
}

impl AiCleanupWindow {
    pub fn open(
        launcher_window: WindowHandle<LauncherView>,
        theme: LauncherTheme,
        language: Language,
        cx: &mut App,
    ) -> Option<WindowHandle<Self>> {
        let bounds = Bounds::centered(None, size(px(WIDTH), px(HEIGHT)), cx);
        #[allow(unused_mut)]
        let mut options = WindowOptions {
            show: !cfg!(target_os = "macos"),
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: None,
            is_resizable: false,
            is_minimizable: false,
            ..Default::default()
        };
        #[cfg(target_os = "macos")]
        {
            options.macos_window_background = gpui::MacosWindowBackground::Transparent;
        }
        let is_dark = theme.is_dark;
        let handle = cx.open_window(options, |window, cx| {
            cx.new(|cx| {
                let focus = cx.focus_handle();
                window.focus(&focus, cx);
                Self {
                    launcher_window,
                    theme,
                    language,
                    stage: Stage::Ready,
                    items: Vec::new(),
                    ticked: Vec::new(),
                    highlighted: 0,
                    focus,
                    scroll: ScrollHandle::new(),
                    _work: None,
                }
            })
        });
        let handle = match handle {
            Ok(handle) => handle,
            Err(error) => {
                eprintln!("cast: could not open the AI clean-up window: {error:?}");
                return None;
            }
        };
        let _ = handle.update(cx, |_, window, cx| {
            #[cfg(target_os = "macos")]
            setup_native_window(window, is_dark);
            #[cfg(not(target_os = "macos"))]
            let _ = is_dark;
            crate::motion::present(window, cx);
        });
        Some(handle)
    }

    /// Lists what can go, on a background thread; removes nothing. Also "Scan again" after a scan.
    pub(crate) fn scan(&mut self, cx: &mut Context<Self>) {
        if matches!(self.stage, Stage::Scanning | Stage::Cleaning) {
            return;
        }
        self.stage = Stage::Scanning;
        self.items.clear();
        self.ticked.clear();
        self.highlighted = 0;
        cx.notify();
        let task = cx.background_executor().spawn(async move { cast_system::scan_ai_junk() });
        self._work = Some(cx.spawn(async move |this, cx| {
            let found = task.await;
            let _ = this.update(cx, |this, cx| {
                match found {
                    Ok(mut items) => {
                        items.sort_by(|a, b| a.kind.cmp(&b.kind).then(b.bytes.cmp(&a.bytes)));
                        // An open browser's cache waits for it to quit: it can't be ticked.
                        this.ticked = items.iter().map(|item| item.open_app.is_none()).collect();
                        this.items = items;
                        this.stage = Stage::Review;
                    }
                    Err(error) => this.stage = Stage::Failed(error),
                }
                cx.notify();
            });
        }));
    }

    /// Removes the ticked items, then closes and hands the report to the launcher's HUD.
    pub(crate) fn clean(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if !matches!(self.stage, Stage::Review) || self.ticked_count() == 0 {
            return;
        }
        let chosen: Vec<AiJunkItem> = self.chosen_items().cloned().collect();
        self.stage = Stage::Cleaning;
        cx.notify();
        let task = cx.background_executor().spawn(async move { cast_system::clean_ai_junk_items(&chosen) });
        self._work = Some(cx.spawn_in(window, async move |this, cx| {
            let outcome = task.await;
            let _ = this.update_in(cx, |this, window, cx| this.close(Some(outcome), window, cx));
        }));
    }

    /// Nothing removed: the window goes and the launcher comes back.
    pub(crate) fn cancel(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        self.close(None, window, cx);
    }

    fn close(&mut self, outcome: Option<Result<AiCleanupReport, String>>, window: &mut Window, cx: &mut Context<Self>) {
        let launcher_window = self.launcher_window;
        window.remove_window();
        cx.defer(move |cx| {
            let _ = launcher_window.update(cx, |launcher, window, cx| {
                launcher.on_ai_cleanup_window_closed(outcome, window, cx);
            });
        });
    }

    pub(crate) fn toggle(&mut self, index: usize, cx: &mut Context<Self>) {
        let can_go = self.items.get(index).is_some_and(|item| item.open_app.is_none());
        if let Some(ticked) = self.ticked.get_mut(index) {
            *ticked = can_go && !*ticked;
            self.highlighted = index;
            cx.notify();
        }
    }

    /// Ticks every item that can go, or none if all of those already are.
    pub(crate) fn toggle_all(&mut self, cx: &mut Context<Self>) {
        let tick = !self.all_ticked();
        for (ticked, item) in self.ticked.iter_mut().zip(&self.items) {
            *ticked = tick && item.open_app.is_none();
        }
        cx.notify();
    }

    /// Whether every item that can go is ticked.
    pub(crate) fn all_ticked(&self) -> bool {
        self.ticked.iter().zip(&self.items).all(|(ticked, item)| *ticked || item.open_app.is_some())
    }

    pub(crate) fn chosen_items(&self) -> impl Iterator<Item = &AiJunkItem> {
        self.items.iter().zip(&self.ticked).filter(|(_, ticked)| **ticked).map(|(item, _)| item)
    }

    pub(crate) fn ticked_count(&self) -> usize {
        self.ticked.iter().filter(|ticked| **ticked).count()
    }

    fn move_highlight(&mut self, down: bool, cx: &mut Context<Self>) {
        let last = self.items.len().saturating_sub(1);
        self.highlighted = if down { (self.highlighted + 1).min(last) } else { self.highlighted.saturating_sub(1) };
        let kinds: Vec<_> = self.items.iter().map(|item| item.kind).collect();
        let row = crate::ai_cleanup_panel::row_child_index(&kinds, self.highlighted);
        // The first of its kind: its group's header comes into view with it.
        let starts_group = self.highlighted == 0 || kinds[self.highlighted - 1] != kinds[self.highlighted];
        self.scroll.scroll_to_item(if starts_group { row - 1 } else { row });
        cx.notify();
    }

    pub(crate) fn on_key_down(&mut self, event: &KeyDownEvent, window: &mut Window, cx: &mut Context<Self>) {
        let keystroke = &event.keystroke;
        // The Enter that ran the command, held down, repeats here: it must not clean what no one has looked at.
        if event.is_held && matches!(keystroke.key.as_str(), "enter" | "space") {
            return;
        }
        let reviewing = matches!(self.stage, Stage::Review);
        let has_list = reviewing && !self.items.is_empty();
        match keystroke.key.as_str() {
            "escape" if !matches!(self.stage, Stage::Cleaning) => self.cancel(window, cx),
            "a" if keystroke.modifiers.platform && reviewing => self.toggle_all(cx),
            _ if keystroke.modifiers.modified() => return,
            "enter" if has_list => self.clean(window, cx),
            "enter" if matches!(self.stage, Stage::Ready) => self.scan(cx),
            // Nothing found, or the scan failed: Enter closes, like the Close button.
            "enter" if !matches!(self.stage, Stage::Scanning | Stage::Cleaning) => self.cancel(window, cx),
            "down" if reviewing => self.move_highlight(true, cx),
            "up" if reviewing => self.move_highlight(false, cx),
            "space" if reviewing => self.toggle(self.highlighted, cx),
            _ => return,
        }
        cx.stop_propagation();
    }
}

#[cfg(target_os = "macos")]
fn setup_native_window(window: &mut Window, is_dark: bool) {
    use crate::macos_native_window::{follow_active_space, make_borderless, set_window_appearance};
    let steps = [make_borderless(window), follow_active_space(window), set_window_appearance(window, is_dark)];
    for error in steps.into_iter().filter_map(Result::err) {
        eprintln!("cast: AI clean-up window: {error}");
    }
}
