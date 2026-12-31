//! The notes on disk (`cast-storage`), shared with Cast's MCP server: `open` once, then the rest.

use std::path::Path;
use std::sync::{Mutex, PoisonError};

use cast_notes::digest;
use cast_storage::{
    EMPTY_NOTE_GRACE_SECS, NoteStore, SaveOutcome, StorageError, StoredNote, StoredNotebook, StoredStatus, StoredTag,
    next_palette_color,
};
use serde_json::{Value, json};

use crate::{Answer, number, string};

static STORE: Mutex<Option<NoteStore>> = Mutex::new(None);

pub fn call(op: &str, request: &Value) -> Answer {
    let mut open = STORE.lock().unwrap_or_else(PoisonError::into_inner);
    if op == "open" {
        let folder = Path::new(string(request, "folder")?);
        let store = NoteStore::open_importing(&folder.join("notes-library.db"), &folder.join("notes.db"));
        *open = Some(store.map_err(message)?);
        return Ok(Value::Null);
    }
    run(open.as_ref().ok_or("the notes are not open")?, op, request)
}

fn message(error: StorageError) -> String {
    error.to_string()
}

fn run(store: &NoteStore, op: &str, request: &Value) -> Answer {
    let id = || number(request, "id");
    let name = || string(request, "name");
    let maybe = |key: &str| request[key].as_i64();
    let color = || number(request, "color").map(|color| color as u8);
    let done = |result: Result<bool, StorageError>| result.map(Value::from).map_err(message);
    let none = |result: Result<(), StorageError>| result.map(|()| Value::Null).map_err(message);
    match op {
        "list" => everything(store).map_err(message),
        "version" => store.data_version().map(Value::from).map_err(message),
        "dropEmpty" => store.delete_empty(EMPTY_NOTE_GRACE_SECS).map(Value::from).map_err(message),
        "create" => store.create(maybe("notebook")).map(|note| note_json(&note)).map_err(message),
        "save" => save(store, request),
        "pin" => none(store.set_pinned(id()?, request["on"] == true)),
        "file" => none(store.set_notebook(id()?, maybe("notebook"))),
        "status" => none(store.set_status(id()?, number(request, "status")?)),
        "tag" if request["on"] == true => none(store.add_tag(id()?, number(request, "tag")?)),
        "tag" => none(store.remove_tag(id()?, number(request, "tag")?)),
        "trash" => done(store.trash(id()?)),
        "restore" => done(store.restore(id()?)),
        "delete" => done(store.delete(id()?)),
        // Only while nothing is written in it: another Cast may have since.
        "deleteBlank" => match store.get(id()?).map_err(message)? {
            Some(note) if !note.title.trim().is_empty() || !note.body.trim().is_empty() => Ok(json!(false)),
            _ => store.delete(id()?).map(|_| json!(true)).map_err(message),
        },
        "emptyTrash" => store.empty_trash().map(Value::from).map_err(message),
        "createNotebook" => {
            let created = store.create_notebook(name()?, maybe("parent")).map_err(message)?;
            if let Some(icon) = request["icon"].as_str() {
                store.set_notebook_icon(created.id, Some(icon)).map_err(message)?;
            }
            Ok(json!(created.id))
        }
        "renameNotebook" => done(store.rename_notebook(id()?, name()?)),
        "notebookIcon" => done(store.set_notebook_icon(id()?, request["icon"].as_str())),
        "moveNotebook" => done(store.move_notebook(id()?, maybe("parent"))),
        "deleteNotebook" => store.delete_notebook(id()?).map(Value::from).map_err(message),
        "createTag" => {
            let used = store.list_tags().map_err(message)?;
            let color = next_palette_color(used.iter().map(|tag| tag.color));
            store.create_tag(name()?, color).map(|tag| json!(tag.id)).map_err(message)
        }
        "renameTag" => done(store.rename_tag(id()?, name()?)),
        "tagColor" => done(store.set_tag_color(id()?, color()?)),
        "deleteTag" => done(store.delete_tag(id()?)),
        "createStatus" => {
            let used = store.list_statuses().map_err(message)?;
            let own = used.iter().filter(|status| !status.builtin).filter_map(|status| status.color);
            store.create_status(name()?, next_palette_color(own)).map(|status| json!(status.id)).map_err(message)
        }
        "renameStatus" => done(store.rename_status(id()?, name()?)),
        "statusColor" => done(store.set_status_color(id()?, color()?)),
        "deleteStatus" => done(store.delete_status(id()?)),
        _ => Err(format!("unknown op {op}")),
    }
}

fn everything(store: &NoteStore) -> Result<Value, StorageError> {
    Ok(json!({
        "version": store.data_version()?,
        "notes": store.list()?.iter().map(note_json).collect::<Vec<_>>(),
        "notebooks": store.list_notebooks()?.iter().map(notebook_json).collect::<Vec<_>>(),
        "tags": store.list_tags()?.iter().map(tag_json).collect::<Vec<_>>(),
        "statuses": store.list_statuses()?.iter().map(status_json).collect::<Vec<_>>(),
    }))
}

/// `{"id", "title", "body", "revision", "suffix"}` → the note as saved, and a `copy` when another
/// Cast had written it meanwhile: its text is kept in a new note named with `suffix`. A note
/// deleted elsewhere is made again, under a new id.
fn save(store: &NoteStore, request: &Value) -> Answer {
    let (id, title, body) = (number(request, "id")?, string(request, "title")?, string(request, "body")?);
    let mut copy = None;
    let outcome = store.save_text(id, title, body, number(request, "revision")?).map_err(message)?;
    let outcome = match outcome {
        SaveOutcome::Conflict { theirs } => {
            copy = Some(store.create_conflict_copy(&theirs, string(request, "suffix")?).map_err(message)?);
            store.save_text(id, title, body, theirs.revision).map_err(message)?
        }
        outcome => outcome,
    };
    let note = match outcome {
        SaveOutcome::Saved { .. } => store.get(id).map_err(message)?.ok_or("the note is gone")?,
        SaveOutcome::Conflict { .. } => return Err("the note is being written elsewhere".to_owned()),
        SaveOutcome::Gone => store.recreate(&gone_note(request, title, body)?).map_err(message)?,
    };
    Ok(json!({ "note": note_json(&note), "copy": copy.as_ref().map(note_json) }))
}

/// The deleted note as the app still has it.
fn gone_note(request: &Value, title: &str, body: &str) -> Result<StoredNote, String> {
    let now = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap_or_default().as_secs() as i64;
    let tags = request["tags"].as_array().into_iter().flatten().filter_map(Value::as_i64);
    Ok(StoredNote {
        id: number(request, "id")?,
        title: title.to_owned(),
        body: body.to_owned(),
        created_at: request["created"].as_i64().unwrap_or(now),
        updated_at: now,
        notebook_id: request["notebook"].as_i64(),
        pinned: request["pinned"] == true,
        status: request["status"].as_i64().unwrap_or(0),
        tag_ids: tags.collect(),
        deleted_at: None,
        revision: 0,
    })
}

fn note_json(note: &StoredNote) -> Value {
    let digest = digest(&note.body);
    json!({
        "id": note.id,
        "title": note.title,
        "body": note.body,
        "created": note.created_at,
        "updated": note.updated_at,
        "notebook": note.notebook_id,
        "pinned": note.pinned,
        "status": note.status,
        "tags": note.tag_ids,
        "deleted": note.deleted_at,
        "revision": note.revision,
        "preview": digest.preview,
        "done": digest.tasks.done,
        "tasks": digest.tasks.total,
    })
}

fn notebook_json(notebook: &StoredNotebook) -> Value {
    json!({ "id": notebook.id, "name": notebook.name, "parent": notebook.parent_id, "icon": notebook.icon })
}

fn tag_json(tag: &StoredTag) -> Value {
    json!({ "id": tag.id, "name": tag.name, "color": tag.color })
}

fn status_json(status: &StoredStatus) -> Value {
    json!({ "id": status.id, "name": status.name, "color": status.color, "builtin": status.builtin })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn ok(store: &NoteStore, op: &str, request: Value) -> Value {
        run(store, op, &request).unwrap()
    }

    #[test]
    fn a_note_from_new_to_trash() {
        let store = NoteStore::open_in_memory().unwrap();
        let book = ok(&store, "createNotebook", json!({ "name": "Việc", "icon": "book" }));
        let note = ok(&store, "create", json!({ "notebook": book }));
        let tag = ok(&store, "createTag", json!({ "name": "gấp" }));
        ok(&store, "tag", json!({ "id": note["id"], "tag": tag, "on": true }));
        let saved = ok(&store, "save", json!({
            "id": note["id"], "title": "T", "body": "- [x] a\n- [ ] b", "revision": note["revision"], "suffix": "(copy)",
        }));
        assert_eq!((&saved["note"]["done"], &saved["note"]["tasks"], &saved["copy"]), (&json!(1), &json!(2), &Value::Null));
        ok(&store, "trash", json!({ "id": note["id"] }));
        let all = ok(&store, "list", json!({}));
        assert!(all["notes"][0]["deleted"].is_i64() && all["notes"][0]["tags"] == json!([tag]));
        assert_eq!((&all["notebooks"][0]["icon"], all["statuses"].as_array().unwrap().len()), (&json!("book"), 4));
    }

    #[test]
    fn a_conflict_keeps_both_texts_and_a_deleted_note_comes_back() {
        let store = NoteStore::open_in_memory().unwrap();
        let note = ok(&store, "create", json!({}));
        let id = note["id"].as_i64().unwrap();
        store.save_text(id, "Mine", "theirs", note["revision"].as_i64().unwrap()).unwrap();
        let ours = json!({ "id": id, "title": "Mine", "body": "ours", "revision": note["revision"], "suffix": "(copy)", "pinned": true });
        let saved = ok(&store, "save", ours.clone());
        assert_eq!((&saved["note"]["body"], &saved["copy"]["body"]), (&json!("ours"), &json!("theirs")));
        assert_eq!(saved["copy"]["title"], "Mine (copy)");
        store.delete(id).unwrap();
        let saved = ok(&store, "save", ours);
        assert_eq!((&saved["note"]["body"], &saved["note"]["pinned"]), (&json!("ours"), &json!(true)));
    }
}
