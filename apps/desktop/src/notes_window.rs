//! `Notes`'s own window, laid out like Apple Notes: traffic lights over a
//! sidebar with the search and the notes (title, date, a line of preview),
//! the open note on the right, its date above the text. Notes are plain
//! text, saved as you type (see `cast_storage::NoteStore`); a note left
//! empty is dropped.
//!
//! Keys: ⌘N new note, ⌘F search, ↑↓ through the list, Enter (or a click
//! in the text) to edit, ⌘⌫ deletes the selected note from the list.
//! Esc leaves the text or search for the list, then goes back to the
//! launcher; ⌘W (or the red button) just closes.

mod note_editing;
mod note_editor_pane;
mod note_text_summary;
mod notes_sidebar;

use cast_config::Language;
use cast_storage::{NoteStore, StoredNote};
use gpui::{
    App, Bounds, Context, Entity, FocusHandle, Focusable, KeyBinding, MouseButton, MouseDownEvent, Pixels, Rgba, ScrollHandle,
    Subscription, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, actions, div, point, prelude::*,
    px, size,
};
use gpui_ce_elements::editable_text::actions::{Enter, Escape, NavDown, NavUp};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged};

use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::notes_strings::NotesStrings;

const NOTES_KEY_CONTEXT: &str = "NotesWindow";
const DEFAULT_SIZE: (f32, f32) = (880., 560.);
const MIN_SIZE: (f32, f32) = (560., 360.);
/// The strip the traffic lights sit in, over both panes; dragging it moves
/// the window.
const TOOLBAR_HEIGHT: f32 = 52.;

actions!(notes, [
    NewNote,
    DeleteNote,
    FocusSearch,
    SelectPrevious,
    SelectNext,
    /// Enter in the list: into the selected note's text.
    EditNote,
    /// Esc in the list: back to the launcher.
    GoBack,
    /// ⌘W: just close.
    CloseNotes,
]);

pub fn notes_key_bindings() -> Vec<KeyBinding> {
    // Typing in the text or the search, its own bindings come first (⌫
    // deletes a letter there, not the note).
    let context = Some(NOTES_KEY_CONTEXT);
    vec![
        KeyBinding::new("cmd-n", NewNote, context),
        KeyBinding::new("cmd-f", FocusSearch, context),
        // Only the chord: a stray ⌫ in the list must not lose a note.
        KeyBinding::new("cmd-backspace", DeleteNote, context),
        KeyBinding::new("up", SelectPrevious, context),
        KeyBinding::new("down", SelectNext, context),
        KeyBinding::new("enter", EditNote, context),
        KeyBinding::new("escape", GoBack, context),
        KeyBinding::new("cmd-w", CloseNotes, context),
    ]
}

/// What the launcher hands the window as it opens.
pub struct NotesSetup {
    pub store: NoteStore,
    /// Where the window was when it last closed; centred the first time.
    pub bounds: Option<Bounds<Pixels>>,
    /// To go back to it.
    pub launcher_window: WindowHandle<LauncherView>,
    pub theme: LauncherTheme,
    pub language: Language,
}

/// The note in the editor, with its own text state (so ⌘Z never crosses
/// into another note).
struct OpenNote {
    id: i64,
    input: Entity<EditableTextState>,
    _changes: Subscription,
}

pub struct NotesWindow {
    launcher_window: WindowHandle<LauncherView>,
    store: NoteStore,
    /// The last edited first, as the list shows them.
    notes: Vec<StoredNote>,
    search_input: Entity<EditableTextState>,
    /// The search, folded (see `note_text_summary::note_matches`).
    query: String,
    open_note: Option<OpenNote>,
    /// The list's: focused, ↑↓ Enter and ⌫ act on the selected note.
    focus: FocusHandle,
    list_scroll: ScrollHandle,
    /// After ⌘⌫ deleted a note, until a key is let go: a held key repeats,
    /// and each repeat would delete the next note.
    awaits_key_release: bool,
    theme: LauncherTheme,
    language: Language,
    _search_changes: Subscription,
}

impl NotesWindow {
    pub fn open(setup: NotesSetup, cx: &mut App) -> Option<WindowHandle<Self>> {
        let strings = NotesStrings::for_language(setup.language);
        let default_size = size(px(DEFAULT_SIZE.0), px(DEFAULT_SIZE.1));
        let bounds = setup.bounds.unwrap_or_else(|| Bounds::centered(None, default_size, cx));
        let options = WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            titlebar: Some(TitlebarOptions {
                title: Some(strings.title.into()),
                appears_transparent: true,
                traffic_light_position: Some(point(px(18.), px(18.))),
            }),
            is_resizable: true,
            // No Dock icon to bring a minimised window back from.
            is_minimizable: false,
            window_min_size: Some(size(px(MIN_SIZE.0), px(MIN_SIZE.1))),
            // The toolbar moves the window itself (see `render_toolbar_strip`).
            app_owns_titlebar_drag: true,
            ..Default::default()
        };
        let (launcher_window, is_dark) = (setup.launcher_window, setup.theme.is_dark);
        let handle = match cx.open_window(options, |window, cx| cx.new(|cx| Self::new(setup, window, cx))) {
            Ok(handle) => handle,
            Err(error) => {
                eprintln!("cast: could not open the notes window: {error:?}");
                return None;
            }
        };
        let _ = handle.update(cx, |_, window, cx| {
            #[cfg(target_os = "macos")]
            setup_native_window(window, is_dark);
            #[cfg(not(target_os = "macos"))]
            let _ = is_dark;
            // The red button: same as ⌘W.
            let view = cx.weak_entity();
            window.on_window_should_close(cx, move |window, cx| {
                let _ = view.update(cx, |this, _| this.drop_open_note_if_empty());
                hand_back(launcher_window, window.bounds(), false, cx);
                true
            });
            cx.activate(true);
            window.activate();
        });
        Some(handle)
    }

    fn new(setup: NotesSetup, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Left by a quit or crash before they could be dropped.
        if let Err(error) = setup.store.delete_empty() {
            eprintln!("cast: could not drop empty notes: {error}");
        }
        let notes = setup.store.list().unwrap_or_else(|error| {
            eprintln!("cast: could not read the notes: {error}");
            Vec::new()
        });
        let search_input = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let search_changes = cx.subscribe(&search_input, |this, input, _: &TextChanged, cx| {
            let query = input.read(cx).as_str().trim().to_owned();
            this.on_search_changed(&query, cx);
        });
        let mut this = Self {
            launcher_window: setup.launcher_window,
            store: setup.store,
            notes,
            search_input,
            query: String::new(),
            open_note: None,
            focus: cx.focus_handle(),
            list_scroll: ScrollHandle::new(),
            awaits_key_release: false,
            theme: setup.theme,
            language: setup.language,
            _search_changes: search_changes,
        };
        // Ready to type: in the last edited note, or a new one.
        match this.notes.first().map(|note| note.id) {
            Some(id) => this.select(id, cx),
            None => this.create_note(cx),
        }
        this.focus_editor(window, cx);
        this
    }

    fn strings(&self) -> &'static NotesStrings {
        NotesStrings::for_language(self.language)
    }

    /// ⌘W and Esc: the window goes and the launcher takes over (see
    /// `LauncherView::on_notes_window_closed` for `back`).
    fn close(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_open_note_if_empty();
        let bounds = window.bounds();
        window.remove_window();
        hand_back(self.launcher_window, bounds, back, cx);
    }

    /// Esc in the text or the search: a search is cleared first, then the
    /// list takes the keys. Esc in the list is `GoBack`.
    fn on_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let in_search = self.search_input.focus_handle(cx).is_focused(window);
        if in_search && !self.search_input.read(cx).as_str().is_empty() {
            self.search_input.update(cx, |input, cx| input.emplace("", cx));
        } else {
            window.focus(&self.focus, cx);
            cx.notify();
        }
    }

    /// ↑↓ in the search walk the list (the field has one line to move in).
    fn on_search_arrow(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.search_input.focus_handle(cx).is_focused(window) {
            self.move_selection(step, cx);
            cx.stop_propagation();
        }
    }
}

/// Now, in Unix seconds (the notes' dates are compared with it).
fn unix_now() -> i64 {
    std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map_or(0, |elapsed| elapsed.as_secs() as i64)
}

/// Tells the launcher, once the closing window's update is over.
fn hand_back(launcher_window: WindowHandle<LauncherView>, bounds: Bounds<Pixels>, back: bool, cx: &mut App) {
    cx.defer(move |cx| {
        let _ = launcher_window.update(cx, |launcher, window, cx| {
            launcher.on_notes_window_closed(bounds, back, window, cx);
        });
    });
}

#[cfg(target_os = "macos")]
fn setup_native_window(window: &mut Window, is_dark: bool) {
    use crate::macos_native_window::{follow_active_space, set_window_appearance};
    for error in [follow_active_space(window), set_window_appearance(window, is_dark)].into_iter().filter_map(Result::err) {
        eprintln!("cast: notes window: {error}");
    }
}

/// The editor's background: the card colour, made solid.
fn editor_color(theme: &LauncherTheme) -> Rgba {
    theme.solid(theme.panel_bg)
}

/// The sidebar's: the editor's, a step lighter in the dark and darker in
/// the light, as in Notes.
fn sidebar_color(theme: &LauncherTheme) -> Rgba {
    let (base, target, amount) = (editor_color(theme), if theme.is_dark { 1. } else { 0. }, 0.04);
    let mix = |channel: f32| channel + (target - channel) * amount;
    Rgba::new(mix(base.color.red), mix(base.color.green), mix(base.color.blue), 1.)
}

/// A press on a toolbar strip moves the window; a double press zooms it,
/// as on any title bar.
fn on_toolbar_mouse_down(event: &MouseDownEvent, window: &mut Window, _: &mut App) {
    if event.click_count == 2 {
        window.titlebar_double_click();
    } else {
        window.start_window_move();
    }
}

impl Render for NotesWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        let theme = &self.theme;
        div()
            .key_context(NOTES_KEY_CONTEXT)
            .track_focus(&self.focus)
            .size_full()
            .flex()
            .bg(editor_color(theme))
            .text_color(theme.text_primary)
            .text_size(theme.text_body())
            .when_some(theme.font_family.clone(), |root, family| root.font_family(family))
            .capture_action(cx.listener(|this, _: &Escape, window, cx| {
                this.on_escape(window, cx);
                cx.stop_propagation();
            }))
            .capture_action(cx.listener(|this, _: &NavUp, window, cx| this.on_search_arrow(-1, window, cx)))
            .capture_action(cx.listener(|this, _: &NavDown, window, cx| this.on_search_arrow(1, window, cx)))
            // Enter in the search (one line, so it comes up here): into the note.
            .on_action(cx.listener(|this, _: &Enter, window, cx| this.focus_editor(window, cx)))
            .on_action(cx.listener(|this, _: &EditNote, window, cx| this.focus_editor(window, cx)))
            .on_action(cx.listener(|this, _: &NewNote, window, cx| this.new_note(window, cx)))
            .on_key_up(cx.listener(|this, _, _, _| this.awaits_key_release = false))
            .on_action(cx.listener(|this, _: &DeleteNote, window, cx| {
                if !std::mem::replace(&mut this.awaits_key_release, true) {
                    this.delete_selected(window, cx);
                }
            }))
            .on_action(cx.listener(|this, _: &FocusSearch, window, cx| this.focus_search(window, cx)))
            .on_action(cx.listener(|this, _: &SelectPrevious, _, cx| this.move_selection(-1, cx)))
            .on_action(cx.listener(|this, _: &SelectNext, _, cx| this.move_selection(1, cx)))
            .on_action(cx.listener(|this, _: &GoBack, window, cx| this.close(true, window, cx)))
            .on_action(cx.listener(|this, _: &CloseNotes, window, cx| this.close(false, window, cx)))
            .child(self.render_sidebar(window, cx))
            .child(div().flex_none().w(px(1.)).h_full().bg(theme.panel_border))
            .child(self.render_editor_pane(cx))
    }
}

/// A strip of `TOOLBAR_HEIGHT` that moves the window; buttons on it stop
/// the press from reaching it.
fn render_toolbar_strip() -> gpui::Div {
    div()
        .flex_none()
        .h(px(TOOLBAR_HEIGHT))
        .flex()
        .items_center()
        .on_mouse_down(MouseButton::Left, on_toolbar_mouse_down)
}
