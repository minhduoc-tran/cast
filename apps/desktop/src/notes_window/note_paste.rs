//! Explicit pastes into the Markdown editor, independent of clipboard history.

use std::fs::{self, File};
use std::io::{self, Write};
use std::path::{Path, PathBuf};
use std::time::{Duration, SystemTime, UNIX_EPOCH};

use cast_notes::paste_link;
use gpui::{Context, Entity, Focusable, Window};
use gpui_ce_elements::editable_text::EditableTextState;

use super::NotesWindow;
use super::note_text_keys::apply_edit;

const IMAGE_FOLDER: &str = "note-images";

/// Markdown from other sources must not be able to load arbitrary files.
pub(super) fn attachment_path(library: &Path, link: &str) -> Option<PathBuf> {
    let id = link.strip_prefix(IMAGE_FOLDER)?.strip_prefix('/')?.strip_suffix(".png")?;
    (id.len() == 32 && id.bytes().all(|b| b.is_ascii_hexdigit())).then(|| library.join(link))
}

fn save_image(library: &Path, bytes: Vec<u8>) -> io::Result<String> {
    let png = crate::clip_image_processing::attachment_png(bytes)
        .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "invalid or oversized image"))?;
    fs::create_dir_all(library.join(IMAGE_FOLDER))?;
    let nanos = SystemTime::now().duration_since(UNIX_EPOCH).unwrap_or_default().as_nanos();
    let id = (nanos << 32) | u128::from(std::process::id());
    let link = format!("{IMAGE_FOLDER}/{id:032x}.png");
    let path = library.join(&link);
    let mut file = File::create_new(&path)?;
    if let Err(error) = file.write_all(&png) {
        let _ = fs::remove_file(path);
        return Err(error);
    }
    Ok(link)
}

fn insert(input: &Entity<EditableTextState>, text: &str, cx: &mut Context<NotesWindow>) -> bool {
    let selection = input.read(cx).selection_byte_range();
    let caret = selection.start + text.len();
    input.update(cx, |state, cx| state.edit_range_and_place_caret(selection, text, caret, cx))
}

impl NotesWindow {
    /// Leave other fields and IME marked ranges to EditableText.
    #[cfg(target_os = "macos")]
    pub(super) fn paste_into_note(&mut self, window: &mut Window, cx: &mut Context<Self>) -> bool {
        use crate::macos_pasteboard::{PasteboardClip, read_for_paste};

        let Some(open) = &self.open_note else { return false };
        // Selecting a row leaves focus on the list until Enter or a click.
        let from_list = self.focus.is_focused(window) && self.popover.is_none() && self.notebook_draft.is_none();
        let body = self.editor_mode.shows_text() && (from_list || open.input.focus_handle(cx).is_focused(window));
        let input = if body {
            open.input.clone()
        } else if open.title_input.focus_handle(cx).is_focused(window) {
            open.title_input.clone()
        } else {
            return false;
        };
        if self.delete_dialog.is_some() || self.note(open.id).is_none_or(|note| note.stored.deleted_at.is_some()) {
            return true;
        }
        if input.read(cx).is_composing() {
            return false;
        }
        let handled = match read_for_paste() {
            Some(PasteboardClip::Text(text)) => {
                let text = text.replace("\r\n", "\n").replace('\r', "\n");
                let text = if body { text } else { text.replace('\n', " ") };
                let state = input.read(cx);
                let link = body.then(|| paste_link(state.as_str(), state.selection_byte_range(), &text)).flatten();
                match link {
                    Some(link) => apply_edit(&input, link, cx),
                    None => insert(&input, &text, cx),
                }
            }
            // New notes start in the title. A picture belongs in the
            // empty body, never in the single-line title.
            Some(PasteboardClip::Image(bytes))
                if body || (self.editor_mode.shows_text() && open.input.read(cx).as_str().is_empty()) =>
            {
                self.paste_image(open.input.clone(), bytes, cx);
                self.focus_editor(window, cx);
                return true;
            }
            _ => false,
        };
        if handled && from_list {
            self.focus_editor(window, cx);
        }
        handled
    }

    #[cfg(not(target_os = "macos"))]
    pub(super) fn paste_into_note(&mut self, _: &Window, _: &mut Context<Self>) -> bool {
        false
    }

    fn paste_image(&mut self, input: Entity<EditableTextState>, bytes: Vec<u8>, cx: &mut Context<Self>) {
        let state = input.read(cx);
        let (version, selection) = (state.version(), state.selection_byte_range());
        let library = self.library_dir.clone();
        let saved = cx.background_executor().spawn(async move {
            let link = save_image(&library, bytes)?;
            Ok::<_, io::Error>((library.join(&link), link))
        });
        cx.spawn(async move |this, cx| {
            let result = saved.await;
            let inserted = this
                .update(cx, |this, cx| {
                    // A slow conversion must never replace later typing or a different note.
                    let current = this.open_note.as_ref().is_some_and(|open| {
                        open.input == input && this.note(open.id).is_some_and(|note| note.stored.deleted_at.is_none())
                    });
                    let state = input.read(cx);
                    if let Ok((_, link)) = &result
                        && current
                        && state.version() == version
                        && state.selection_byte_range() == selection
                        && insert(&input, &format!("![Image]({link})"), cx)
                    {
                        this.paste_error = None;
                        if let Some(open) = &this.open_note {
                            open.preview.replace(None);
                            open.preview_selection.clear();
                        }
                        return true;
                    }
                    if let Err(error) = &result {
                        eprintln!("cast: could not save pasted image: {error}");
                    }
                    this.paste_error = Some(cx.spawn(async move |this, cx| {
                        cx.background_executor().timer(Duration::from_secs(4)).await;
                        let _ = this.update(cx, |this, cx| {
                            this.paste_error = None;
                            cx.notify();
                        });
                    }));
                    cx.notify();
                    false
                })
                .unwrap_or(false);
            if !inserted && let Ok((path, _)) = result {
                let _ = fs::remove_file(path);
            }
        })
        .detach();
    }
}
