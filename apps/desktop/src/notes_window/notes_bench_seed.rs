//! Fills a notes library for the benchmarks (`--features scroll-bench`): 1,000 notes of realistic
//! Markdown over nested notebooks and tags, then one ~200 KB note as the newest (so it opens first).

use std::path::Path;

use cast_storage::{NoteStatus, NoteStore};

const NOTE_COUNT: usize = 1000;
const BIG_NOTE_BYTES: usize = 200_000;
const WORDS: [&str; 24] = [
    "plan", "launcher", "design", "review", "meeting", "budget", "refactor", "release", "notes", "search", "latency",
    "frame", "cache", "index", "widget", "layout", "sync", "draft", "idea", "todo", "cách", "nấu", "phở", "tuần",
];

/// A small deterministic generator, so every seeded library is the same.
struct Lcg(u64);

impl Lcg {
    fn next(&mut self, below: usize) -> usize {
        self.0 = self.0.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
        ((self.0 >> 33) as usize) % below
    }

    fn words(&mut self, count: usize) -> String {
        (0..count).map(|_| WORDS[self.next(WORDS.len())]).collect::<Vec<_>>().join(" ")
    }
}

/// One section of Markdown: a heading, a paragraph, a list or checklist, sometimes code and a link.
fn section(rng: &mut Lcg, index: usize) -> String {
    let (heading, prose, bold, code) = (rng.words(3), rng.words(18), rng.words(2), rng.words(1));
    let mut text = format!(
        "## {heading} {index}\n\n{prose} **{bold}** and `{code}`, see [docs](https://example.com/{index}).\n\n"
    );
    match rng.next(3) {
        0 => (0..4).for_each(|i| text.push_str(&format!("- {} {i}\n", rng.words(6)))),
        1 => (0..4).for_each(|i| {
            let mark = if i % 2 == 0 { "x" } else { " " };
            text.push_str(&format!("- [{mark}] {}\n", rng.words(5)));
        }),
        _ => {
            text.push_str(&format!("```rust\nfn {}() {{\n    let value = {};\n}}\n```\n", rng.words(1), rng.next(100)))
        }
    }
    text.push('\n');
    text
}

pub fn seed_library(path: &Path) -> Result<(), Box<dyn std::error::Error>> {
    let store = NoteStore::open(path)?;
    let mut rng = Lcg(42);
    let mut notebooks = Vec::new();
    for top in 0..6 {
        let parent = store.create_notebook(&format!("Notebook {top}"), None)?;
        for child in 0..3 {
            notebooks.push(store.create_notebook(&format!("Child {top}.{child}"), Some(parent.id))?.id);
        }
        notebooks.push(parent.id);
    }
    let mut tags = Vec::new();
    for i in 0..12 {
        tags.push(store.create_tag(&format!("tag{i}"), (i % 8) as u8)?.id);
    }
    for index in 0..NOTE_COUNT {
        let note = store.create(None)?;
        let sections = 1 + rng.next(4);
        let body: String = (0..sections).map(|s| section(&mut rng, s)).collect();
        let title = format!("{} {index}", rng.words(3));
        store.save_text(note.id, &title, &body, note.revision)?;
        if index % 3 != 0 {
            store.set_notebook(note.id, Some(notebooks[rng.next(notebooks.len())]))?;
        }
        if index % 25 == 0 {
            store.set_pinned(note.id, true)?;
        }
        if index % 7 == 0 {
            store.set_status(note.id, NoteStatus::Active)?;
        }
        for _ in 0..rng.next(4) {
            store.add_tag(note.id, tags[rng.next(tags.len())])?;
        }
    }
    let mut big = String::new();
    let mut index = 0;
    while big.len() < BIG_NOTE_BYTES {
        big.push_str(&section(&mut rng, index));
        index += 1;
    }
    let note = store.create(None)?;
    store.save_text(note.id, "Big note", &big, note.revision)?;
    Ok(())
}
