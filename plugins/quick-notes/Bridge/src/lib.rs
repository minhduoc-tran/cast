//! What the Quick Notes plugin's Swift app calls: one JSON request in, one JSON answer out.
//!
//! - `{"op": "…", …}` → `{"ok": …}` or `{"error": "…"}`; the ops are in `store_calls` (the library on
//!   disk), `text_calls` (what a key does to the text), `menu_calls` (the "/" menu) and here.
//! - [`cast_notes_highlight`] runs on every keystroke, so it answers with packed numbers instead.
//!
//! Every text position that crosses the boundary counts UTF-16 units, as `NSString` does; inside,
//! `cast-notes` counts UTF-8 bytes (see `offsets`).

mod blocks_json;
mod diagram_node_moves;
mod diagram_node_shifts;
mod diagram_render;
mod find_matches;
mod format_names;
mod highlight_runs;
mod menu_calls;
mod offsets;
mod store_calls;
mod text_calls;
mod theme_call;

use std::panic::{AssertUnwindSafe, catch_unwind};

use serde_json::{Value, json};

type Answer = Result<Value, String>;

fn dispatch(request: &Value) -> Answer {
    let op = request["op"].as_str().unwrap_or_default();
    match op {
        "theme" => theme_call::theme(request),
        "blocks" => Ok(blocks_json::blocks(string(request, "text")?)),
        "diagram" => diagram_render::diagram(request),
        "menu" => menu_calls::menu(request),
        "menuPick" => menu_calls::pick(request),
        _ => match text_calls::call(op, request) {
            Some(answer) => answer,
            None => store_calls::call(op, request),
        },
    }
}

fn string<'a>(request: &'a Value, key: &str) -> Result<&'a str, String> {
    request[key].as_str().ok_or_else(|| format!("{key} is missing"))
}

fn number(request: &Value, key: &str) -> Result<i64, String> {
    request[key].as_i64().ok_or_else(|| format!("{key} is missing"))
}

fn answer(request: &[u8]) -> Vec<u8> {
    let result = catch_unwind(AssertUnwindSafe(|| {
        let request: Value = serde_json::from_slice(request).map_err(|error| error.to_string())?;
        dispatch(&request)
    }))
    .unwrap_or_else(|_| Err("the notes library failed".to_owned()));
    let answer = match result {
        Ok(value) => json!({ "ok": value }),
        Err(error) => json!({ "error": error }),
    };
    answer.to_string().into_bytes()
}

/// # Safety
/// `bytes` points to `len` readable bytes (or `len` is 0).
unsafe fn borrowed<'a>(bytes: *const u8, len: usize) -> &'a [u8] {
    if len == 0 || bytes.is_null() { &[] } else { unsafe { std::slice::from_raw_parts(bytes, len) } }
}

fn handed_out<T>(items: Vec<T>, len: *mut usize) -> *mut T {
    let items = items.into_boxed_slice();
    unsafe { *len = items.len() };
    Box::into_raw(items).cast()
}

/// Answers a request (see the module). The answer goes back to [`cast_notes_free`].
///
/// # Safety
/// `request` points to `len` readable bytes and `answer_len` to a writable length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cast_notes_call(request: *const u8, len: usize, answer_len: *mut usize) -> *mut u8 {
    handed_out(answer(unsafe { borrowed(request, len) }), answer_len)
}

/// # Safety
/// `bytes` and `len` come from one [`cast_notes_call`], once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cast_notes_free(bytes: *mut u8, len: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(bytes, len)) });
}

/// The styles and code panels of a note's UTF-8 text, packed (see `highlight_runs::pack`). The
/// numbers go back to [`cast_notes_free_numbers`].
///
/// # Safety
/// `text` points to `len` readable bytes and `count` to a writable length.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cast_notes_highlight(text: *const u8, len: usize, count: *mut usize) -> *mut i32 {
    let text = std::str::from_utf8(unsafe { borrowed(text, len) }).unwrap_or_default();
    let numbers = catch_unwind(|| highlight_runs::pack(text)).unwrap_or_else(|_| vec![0, 0]);
    handed_out(numbers, count)
}

/// # Safety
/// `numbers` and `count` come from one [`cast_notes_highlight`], once.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn cast_notes_free_numbers(numbers: *mut i32, count: usize) {
    drop(unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(numbers, count)) });
}

#[cfg(test)]
mod tests {
    use super::*;

    fn call(request: Value) -> Value {
        serde_json::from_slice(&answer(request.to_string().as_bytes())).unwrap()
    }

    #[test]
    fn unknown_and_broken_requests_are_answered_with_an_error() {
        assert!(call(json!({ "op": "nope" }))["error"].is_string());
        let broken: Value = serde_json::from_slice(&answer(b"{")).unwrap();
        assert!(broken["error"].is_string());
    }

    #[test]
    fn bytes_cross_the_boundary_and_come_back() {
        let request = json!({ "op": "blocks", "text": "# Chào 👋" }).to_string();
        let mut len = 0;
        let bytes = unsafe { cast_notes_call(request.as_ptr(), request.len(), &mut len) };
        let answer: Value = serde_json::from_slice(unsafe { borrowed(bytes, len) }).unwrap();
        unsafe { cast_notes_free(bytes, len) };
        assert_eq!(answer["ok"][0]["spans"][0]["text"], "Chào 👋");
        let mut count = 0;
        let numbers = unsafe { cast_notes_highlight(std::ptr::null(), 0, &mut count) };
        assert_eq!(count, 2);
        unsafe { cast_notes_free_numbers(numbers, count) };
    }
}
