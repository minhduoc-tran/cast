//! `Notes`'s own window, laid out like Inkdrop: traffic lights over a
//! navigation column (All Notes, the nested notebooks with icons,
//! Trash), the note list beside it (search, pins, status, tags), the open
//! note on the right: a title field over a Markdown source editor with
//! syntax highlighting (line numbers in code only), shown as Edit, Split or Preview.
//! Notes are saved as you type (see `cast_storage::NoteStore`, kept in
//! `notes-library.db`); a note left without title and text is dropped.
//!
//! Keys: ⌘N new note, ⌘⇧N new notebook, ⌘⇧M move the note to a notebook,
//! ⌘⇧L hide or show the navigation column, ⌘F find in the note (⌘⇧F in all of them), ↑↓ through the list,
//! Enter (or a click in the text) to edit, ⌘E cycle Edit/Split/Preview,
//! ⌘⇧P pin, ⌘⇧S status, ⌘⇧T tags, ⌘[ ⌘] back and forward through the notes
//! opened, ⌘⌫ moves the selected note to the Trash (in the Trash, deletes
//! it). `/` in the text opens the quick-insert commands. Esc leaves the text
//! or search for the list, then goes back to the launcher; ⌘W (or the red
//! button) just closes.

mod code_syntax_colors;
mod diagram_node_move_actions;
mod editor_mode;
mod follow_launcher_appearance;
mod markdown_editor_style;
mod markdown_preview;
#[cfg(feature = "scroll-bench")]
mod notes_bench;
#[cfg(feature = "scroll-bench")]
mod notes_bench_report;
#[cfg(feature = "scroll-bench")]
mod notes_bench_seed;
mod note_edit_saving;
mod note_external_changes;
mod note_find;
mod note_find_bar;
mod note_find_matches;
mod note_flush_saving;
mod note_editing;
mod note_editor_toolbar;
mod note_editor_pane;
mod note_filter;
mod note_history;
mod note_list_pane;
mod note_list_resize;
mod note_list_row;
mod preview_selection_actions;
mod note_text_keys;
mod note_text_summary;
mod notebook_editing;
mod notebook_icon_picker;
mod notebook_icon_set;
mod notebook_picker_popover;
mod notebook_tree;
mod notebook_tree_actions;
mod notebook_tree_rows;
mod notes_drag_drop;
mod notes_icons;
mod notes_nav_sidebar;
mod notes_navigation;
mod quick_insert_controller;
mod quick_insert_menu_model;
mod quick_insert_popup;
mod notes_window_chrome;
mod notes_window_keys;
mod notes_window_open;
mod notes_window_render;
mod trash_actions;
mod delete_confirm_dialog;
mod delete_dialog_view;
mod trash_banner;
mod note_list_header;
mod note_meta_row;
mod note_paste;
mod note_metadata_actions;
mod nav_counts;
mod nav_section_buttons;
mod nav_status_and_tags;
mod nav_status_rows;
mod notes_popover;
mod status_display;
mod status_picker_popover;
mod status_sidebar_actions;
mod tag_chip;
mod tag_picker_popover;
mod tag_sidebar_actions;

use std::cell::RefCell;
use std::collections::HashSet;
use std::rc::Rc;

use cast_notes::Block;

use cast_config::Language;
use cast_storage::{EMPTY_NOTE_GRACE_SECS, NoteStore, StoredNotebook, StoredStatus, StoredTag};
use gpui::{
    AppContext, Bounds, Context, Entity, FocusHandle, Focusable, Pixels, Subscription, UniformListScrollHandle, Window,
    WindowHandle,
};
use gpui_ce_elements::editable_text::{EditableTextState, StringStorage, TextChanged};

use crate::launcher_theme::LauncherTheme;
use crate::launcher_view::LauncherView;
use crate::notes_strings::NotesStrings;
pub use editor_mode::EditorMode;
use note_editing::SelectCause;
use note_filter::{NoteEntry, NotesFilter};
use note_history::NoteHistory;
use notes_popover::NotesPopover;
use notebook_editing::NotebookDraft;
pub use notes_window_chrome::ClosingState;
pub use notes_window_keys::notes_key_bindings;
use notes_window_chrome::hand_back;


/// What the launcher hands the window as it opens.
pub struct NotesSetup {
    pub store: NoteStore,
    pub library_dir: std::path::PathBuf,
    /// Where the window was when it last closed; centred the first time.
    pub bounds: Option<Bounds<Pixels>>,
    /// Whether the navigation column was hidden when it last closed.
    pub nav_collapsed: bool,
    /// Whether the note list was hidden too (the editor alone) when it last closed.
    pub list_collapsed: bool,
    /// How the note showed when it last closed.
    pub editor_mode: EditorMode,
    /// The notebooks folded in the sidebar's tree when it last closed (the others show their sub-notebooks).
    pub collapsed_notebooks: HashSet<i64>,
    /// The note list's width when it last closed, if its edge was dragged.
    pub list_width: Option<f32>,
    /// To go back to it.
    pub launcher_window: WindowHandle<LauncherView>,
    /// Watched, so a theme or language picked in Settings shows here at once.
    pub launcher: gpui::Entity<LauncherView>,
    pub theme: LauncherTheme,
    pub language: Language,
}

/// The note in the editor, with its own text states (so ⌘Z never crosses
/// into another note or field).
struct OpenNote {
    id: i64,
    /// One line above the text.
    title_input: Entity<EditableTextState>,
    input: Entity<EditableTextState>,
    /// The text parsed for the preview; dropped when the text changes.
    preview: RefCell<Option<Rc<Vec<Block>>>>,
    /// What is selected in the preview (see `markdown_preview::PreviewSelection`).
    preview_selection: Rc<markdown_preview::PreviewSelection>,
    /// The preview's diagram node being dragged (see `markdown_preview::DiagramDrag`).
    diagram_drag: Rc<markdown_preview::DiagramDrag>,
    /// A field changed since the note was last saved (see `note_flush_saving`).
    dirty: bool,
    /// The timer that saves it once typing pauses.
    save_task: Option<gpui::Task<()>>,
    _title_changes: Subscription,
    _changes: Subscription,
}

pub struct NotesWindow {
    launcher_window: WindowHandle<LauncherView>,
    store: NoteStore,
    library_dir: std::path::PathBuf,
    paste_error: Option<gpui::Task<()>>,
    /// The last edited first, as the list shows them.
    notes: Vec<NoteEntry>,
    notebooks: Vec<StoredNotebook>,
    /// The navigation column's counts; dropped (`invalidate_counts`) when notes, notebooks or tags change.
    nav_counts: RefCell<Option<Rc<nav_counts::NavCounts>>>,
    /// The navigation column's pick; the list shows its notes.
    filter: NotesFilter,
    nav_collapsed: bool,
    /// The note list (and the navigation with it) hidden: the editor takes the whole window.
    list_collapsed: bool,
    /// Text, text and preview, or preview.
    editor_mode: EditorMode,
    /// A notebook's name being typed, in the navigation column.
    notebook_draft: Option<NotebookDraft>,
    /// The sidebar row under the pointer, which shows its buttons instead of its count.
    hovered_nav_row: Option<notes_nav_sidebar::NavRowKey>,
    /// The notes opened by the user, for ⌘[ and ⌘].
    history: NoteHistory,
    /// The notebooks folded in the tree; the others show their sub-notebooks.
    collapsed: HashSet<i64>,
    /// The note list's dragged width; `None`: a share of the window (see `note_list_resize`).
    list_width: Option<f32>,
    /// The list's right edge is held.
    dragging_list_edge: bool,
    /// The filtered notebook and everything below it (empty for All and the Inbox).
    filter_scope: HashSet<i64>,
    /// The popover open, if any (only one at a time).
    popover: Option<NotesPopover>,
    /// The "/" menu in the text.
    quick_insert: quick_insert_controller::QuickInsertState,
    tags: Vec<StoredTag>,
    /// By position: the built-ins, then the ones the user added.
    statuses: Vec<StoredStatus>,
    /// The tag list's filter field.
    tag_input: Entity<EditableTextState>,
    /// The tag list's rows, under the pinned filter field (scrolls to the ↑↓ highlight).
    tag_list_scroll: gpui::ScrollHandle,
    /// The sidebar's Status and Tags sections are unfolded.
    status_section_open: bool,
    tags_section_open: bool,
    search_input: Entity<EditableTextState>,
    /// The search, folded (see `note_text_summary::note_matches`).
    query: String,
    open_note: Option<OpenNote>,
    /// The find bar over the note's text, while it is open.
    find: Option<note_find::NoteFind>,
    /// The list's: focused, ↑↓ Enter and ⌫ act on the selected note.
    focus: FocusHandle,
    /// The preview's, after a press in it: ⌘C copies what is selected there, ⌘A selects all of it.
    preview_focus: FocusHandle,
    /// The delete question over the window, while it is up, and its keys' focus.
    delete_dialog: Option<delete_confirm_dialog::DeleteDialog>,
    delete_dialog_focus: FocusHandle,
    list_scroll: UniformListScrollHandle,
    /// After ⌘⌫ deleted a note, until a key is let go: a held key repeats,
    /// and each repeat would delete the next note.
    awaits_key_release: bool,
    theme: LauncherTheme,
    language: Language,
    /// The Liquid Glass under the window: with it the background is see-through (see `window_fill`).
    #[cfg(target_os = "macos")]
    glass: Option<crate::macos_window_glass::WindowGlass>,
    /// `PRAGMA data_version` when the lists were last read; another cast's write changes it.
    data_version: Option<i64>,
    _search_changes: Subscription,
    _tag_changes: Subscription,
    _activation: Option<Subscription>,
    _quit: Option<Subscription>,
    _launcher_changes: Option<Subscription>,
    _watch_for_writes_elsewhere: Option<gpui::Task<()>>,
}

impl NotesWindow {
    fn new(setup: NotesSetup, window: &mut Window, cx: &mut Context<Self>) -> Self {
        // Left by a quit or crash before they could be dropped (a young one may be another cast's).
        if let Err(error) = setup.store.delete_empty(EMPTY_NOTE_GRACE_SECS) {
            eprintln!("cast: could not drop empty notes: {error}");
        }
        let notes = setup.store.list().unwrap_or_else(|error| {
            eprintln!("cast: could not read the notes: {error}");
            Vec::new()
        });
        let notebooks = setup.store.list_notebooks().unwrap_or_else(|error| {
            eprintln!("cast: could not read the notebooks: {error}");
            Vec::new()
        });
        let tags = setup.store.list_tags().unwrap_or_else(|error| {
            eprintln!("cast: could not read the tags: {error}");
            Vec::new()
        });
        let statuses = setup.store.list_statuses().unwrap_or_else(|error| {
            eprintln!("cast: could not read the statuses: {error}");
            Vec::new()
        });
        let tag_input = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let tag_changes = cx.subscribe(&tag_input, |this, _, _: &TextChanged, cx| {
            // A new filter starts at its first row.
            if let Some(NotesPopover::Tags { highlight }) = &mut this.popover {
                *highlight = 0;
            }
            this.tag_list_scroll.scroll_to_item(0);
            cx.notify();
        });
        let search_input = cx.new(|cx| EditableTextState::new(StringStorage::default(), cx));
        let search_changes = cx.subscribe(&search_input, |this, input, _: &TextChanged, cx| {
            let query = input.read(cx).as_str().trim().to_owned();
            this.on_search_changed(&query, cx);
        });
        let mut this = Self {
            launcher_window: setup.launcher_window,
            store: setup.store,
            library_dir: setup.library_dir,
            paste_error: None,
            notes: notes.into_iter().map(NoteEntry::new).collect(),
            notebooks,
            nav_counts: RefCell::new(None),
            filter: NotesFilter::All,
            nav_collapsed: setup.nav_collapsed,
            list_collapsed: setup.list_collapsed,
            editor_mode: setup.editor_mode,
            notebook_draft: None,
            hovered_nav_row: None,
            history: NoteHistory::default(),
            collapsed: setup.collapsed_notebooks,
            list_width: setup.list_width,
            dragging_list_edge: false,
            filter_scope: HashSet::new(),
            popover: None,
            quick_insert: Default::default(),
            tags,
            statuses,
            tag_input,
            tag_list_scroll: gpui::ScrollHandle::new(),
            status_section_open: true,
            tags_section_open: true,
            search_input,
            query: String::new(),
            find: None,
            open_note: None,
            focus: cx.focus_handle(),
            preview_focus: cx.focus_handle(),
            delete_dialog: None,
            delete_dialog_focus: cx.focus_handle(),
            list_scroll: UniformListScrollHandle::new(),
            awaits_key_release: false,
            theme: setup.theme,
            language: setup.language,
            #[cfg(target_os = "macos")]
            glass: None,
            data_version: None,
            _search_changes: search_changes,
            _tag_changes: tag_changes,
            _activation: None,
            _quit: None,
            _launcher_changes: None,
            _watch_for_writes_elsewhere: None,
        };
        this.data_version = this.store.data_version().ok();
        this._watch_for_writes_elsewhere = Some(Self::watch_for_writes_elsewhere(cx));
        this._launcher_changes = Some(cx.observe_in(&setup.launcher, window, |this, launcher, window, cx| {
            this.follow_launcher_appearance(&launcher, window, cx)
        }));
        this._activation = Some(cx.observe_window_activation(window, |this, window, cx| {
            this.on_activation_changed(window, cx)
        }));
        // Nothing typed in the last moments may be lost to a quit.
        this._quit = Some(cx.on_app_quit(|this, cx| {
            this.flush_open_note(cx);
            std::future::ready(())
        }));
        // Ready to type: in the last edited note, or a new one.
        match this.visible_ids().first().copied() {
            Some(id) => {
                this.select_as(id, SelectCause::Auto, cx);
                this.focus_editor(window, cx);
            }
            None => {
                this.create_note(cx);
                this.focus_title(window, cx);
            }
        }
        this
    }

    fn strings(&self) -> &'static NotesStrings {
        NotesStrings::for_language(self.language)
    }

    /// ⌘W and Esc: the window goes and the launcher takes over (see
    /// `LauncherView::on_notes_window_closed` for `back`).
    fn close(&mut self, back: bool, window: &mut Window, cx: &mut Context<Self>) {
        self.drop_open_note_if_empty(cx);
        let state = self.closing_state(window);
        window.remove_window();
        hand_back(self.launcher_window, state, back, cx);
    }

    /// Esc: the notebook's name field or its list closes first; in the
    /// search, a search is cleared first; then the list takes the keys.
    /// Esc in the list is `GoBack`.
    fn on_escape(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        let in_search = self.search_input.focus_handle(cx).is_focused(window);
        if self.popover.is_some() {
            // That was Esc's one job.
            self.dismiss_popovers(window, cx);
        } else if self.draft_is_focused(window, cx) {
            self.cancel_notebook_draft();
            window.focus(&self.focus, cx);
        } else if !in_search && !self.focus.is_focused(window) && self.close_find(window, cx) {
            // The text has the keys again.
        } else if in_search && !self.search_input.read(cx).as_str().is_empty() {
            self.search_input.update(cx, |input, cx| input.emplace("", cx));
        } else {
            window.focus(&self.focus, cx);
        }
        cx.notify();
    }

    /// Enter in a one-line field (it comes up here): a notebook's name is
    /// kept, the search and the title go into the note's text.
    fn on_enter(&mut self, window: &mut Window, cx: &mut Context<Self>) {
        if self.draft_is_focused(window, cx) {
            self.commit_notebook_draft(window, cx);
        } else {
            self.focus_editor(window, cx);
        }
    }

    /// ↑↓ in the list: the open status or tag list's highlight, else the note.
    fn on_list_arrow(&mut self, step: isize, cx: &mut Context<Self>) {
        if !self.step_popover(step, cx) {
            self.move_selection(step, cx);
        }
    }

    /// ↑↓ in the search walk the list (the field has one line to move in).
    fn on_search_arrow(&mut self, step: isize, window: &mut Window, cx: &mut Context<Self>) {
        if self.step_popover(step, cx) {
            cx.stop_propagation();
        } else if self.search_input.focus_handle(cx).is_focused(window) {
            self.move_selection(step, cx);
            cx.stop_propagation();
        }
    }
}

#[cfg(feature = "scroll-bench")]
pub use notes_bench::run_bench;
#[cfg(feature = "scroll-bench")]
pub use notes_bench_seed::seed_library;
