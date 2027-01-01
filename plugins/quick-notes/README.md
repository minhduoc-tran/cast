# Quick Notes

A Markdown notebook for Cast. It comes with Cast and is installed the first time
Cast starts, without a download. Uninstall it from **Settings → Extensions** and it stays
uninstalled; install it again from there. Your notes are not touched either way.

Search for **Quick Notes** (or `note`, `ghi chú`…) in Cast to open it, or **New Note** to start
writing at once. It needs Apple Silicon and macOS 13; the window is Liquid Glass on macOS 26. Its
colours, text size and language follow Cast's settings, without reopening it.

The window has three columns: where your notes live on the
left, the notes in it in the middle, and the open note on the right. Notes
save as you type.

## Organising

- **Notebooks**: make one with `⌘⇧N` or the `+` beside "Notebooks"; hover a
  notebook for `+` (a notebook inside it), move and delete. Notebooks nest as
  deep as you like and can have an icon (click it). The Inbox holds notes
  without a notebook.
- **Drag and drop**: drag a note onto a notebook or the Inbox to move it, onto a
  tag or status to give it that, or onto the Trash. Drag a notebook onto another to put it inside, or onto the "Notebooks" header to
  bring it back to the top.
- **Status and tags**: give a note a status (`⌘⇧S`: active, on hold,
  completed, dropped, or your own) and tags (`⌘⇧T`; point at a tag for its ×). The left column lists
  them; click one to see its notes. A note in the list has its notebook over its title: click that, or a tag, to
  list only its notes, and again for all. Pin a note to the top with `⌘⇧P`.
- **Search**: `⌘⇧F` (or `⌘F` from the list) searches your notes.
- **The left column**: right-click a row to rename, colour, move or delete it. Click
  a section's title to fold it; drag the column's edge to widen it (double click
  to put it back). `←` from the list goes there, `↑` `↓` walk it, `→` comes back.
- **Trash**: `⌘⌫` moves a note to the Trash, where you can restore it or delete
  it for good. Every delete asks first, except a note dropped on the Trash.

## Writing

Notes are Markdown. `⌘E` cycles between Edit, Split (text and preview side by
side) and Preview. The note's date and word count are under it.

Headings are set larger as you type, and Markdown's marks are faint except on the line you are on.

Use `⌘V` in Edit or Split to paste text or a copied image: a Markdown image goes in at the cursor
and shows in Split and Preview. `Enter` on a clip in Cast's Clipboard History pastes it too, once
Cast has the Accessibility permission.

- **`/` commands**: type `/` for headings 1–4, bulleted, numbered and todo
  lists, code, quote, divider, table, alerts, a Mermaid diagram, a link, a
  link to another note (`[[`) and today's date.
- **The bar over selected text**: bold, italic, strikethrough, code, link, headings,
  lists and quotes. In a table it aligns columns and adds or deletes rows and columns
  (right-click in the table for the same). Esc hides it.
- **Copying a block**: point at a code block, in the text or the preview, and press the button in
  its corner. A diagram in the preview has two: its picture and its Mermaid source.
- **Formatting**: `⌘B` bold, `⌘I` italic, `⌘⇧X` strikethrough, `⌘⇧C` inline code, on
  the selection or the word at the caret; the same key takes it off. `⌘K` makes
  a link, and an address pasted over selected words links them. Typing `*`, `` ` ``,
  `"` or a bracket over a selection wraps it.
- **Find and replace**: `⌘F` while writing finds in the open note (`tieng` finds
  `tiếng` too). `Enter` / `⇧Enter` go through the matches; `Tab` (or `⌥⌘F`) opens the
  line to replace them; one `⌘Z` undoes Replace All.
- **Lines**: `⌥↑` / `⌥↓` move the line (or selected lines), `⌘⇧D` doubles it.
- **Lists**: `⌘Enter` ticks a to-do, or makes the line one. `Tab` / `⇧Tab` nest and un-nest list items (or indent lines).
  Todo items (`- [ ]`) show as checkboxes in the preview; click one there, or its `[ ]` in the text, to tick it,
  and the note list shows how many are done.
- **Diagrams**: a ```` ```mermaid ```` block renders as a flowchart or
  sequence diagram in the preview, its lines in the accent colour. Drag a
  box of a flowchart (or class, state, ER diagram) to move it; its arrows
  follow, and the move is kept in the block as a `%% cast-layout …` comment
  (other Mermaid viewers ignore it; delete the line to undo every move).
- **Preview**: text there can be selected (drag, double click a word, `⌘A`)
  and copied with `⌘C`.
- `⌘[` / `⌘]` go back and forward through the notes you opened.

## Code blocks

Type ```` ``` ```` and pick a language (36 of them: TypeScript, Python, Rust,
Go, SQL, YAML…) or a framework (React, Next.js, Vue, Svelte, Angular, Express,
NestJS, Django, Flask, FastAPI, Laravel, Rails, Spring Boot, Flutter,
SwiftUI). Code is coloured in the editor and the preview (JSX and Vue/Svelte
`<script>`/`<style>` too), and words complete from the language's keywords, the
framework's API and the names already in the note.

Brackets, quotes and HTML/JSX tags close themselves, `Enter` between two
brackets opens an indented line, a closing bracket lines up with its opener, and
`⌫` takes an empty pair or one indent at a time. `⌘/` comments the selected lines
in the language's own way; `⌘Enter` starts a line below. Only code is set in the
code font, with its own line numbers.

After the language, a space suggests two settings for the block's header:

````markdown
```php title="src/Order.php" line=12
````

`title` is the file name shown in the header, `line` the number of the first
line. The preview shows the language and file above the code, with line
numbers.

## Shortcuts

| Key | Action |
| --- | --- |
| `⌘N` / `⌘⇧N` | New note / new notebook |
| `⌘⇧M` | Move the note to a notebook |
| `⌘⇧L` | Hide or show the notebook column |
| `⌘\` | Hide or show the note list too: the editor alone (also the button left of ← →) |
| `⌘F` | Find in the note (from the list: search the notes) |
| `⌥⌘F` | Find and replace in the note |
| `⌘⇧F` | Search the notes |
| `⌘G` / `⌘⇧G` | Next / previous match |
| `⌘B` / `⌘I` / `⌘⇧X` / `⌘⇧C` | Bold / italic / strikethrough / inline code |
| `⌘K` | Link |
| `⌥⌘1` / `⌥⌘2` / `⌥⌘3` | Heading 1 / 2 / 3 |
| `⌥⌘4` / `⌥⌘5` / `⌥⌘6` / `⌥⌘7` | Bulleted list / numbered list / to-do / quote |
| `⌃⌘↑` / `⌃⌘↓`, `⌃⌘←` / `⌃⌘→` | In a table: add a row above / below, a column before / after |
| `⌃⌘⌫` / `⌃⌘⇧⌫` | In a table: delete the row / the column |
| `⌥⌘L` / `⌥⌘E` / `⌥⌘R` | In a table: align the column left / center / right |
| `⌥↑` / `⌥↓`, `⌘⇧D` | Move / double the line |
| `⌘Enter` | Tick a to-do; in code, a line below |
| `⌘/` | Comment code |
| `⌥⌘C` | Copy the whole code block (the caret's, or the one under the pointer) |
| `↑` `↓`, `Enter` | Pick a note, edit it |
| `←` / `→` | From the list to the left column / back; on a notebook: close / open it |
| `⌘E` | Cycle Edit, Split, Preview |
| `⌘⇧P` | Pin or unpin |
| `⌘⇧S` | Status |
| `⌘⇧T` | Tags |
| `⌘[` / `⌘]` | Back / forward through opened notes |
| `⌘⌫` | Move to Trash (in Trash: delete for good) |
| `/` | Commands in the text (`↑` `↓`, `Enter`, `Esc`) |
| ```` ``` ```` | Pick the code block's language |
| `Tab` / `⇧Tab` | Nest / un-nest a list item; indent lines (completion open: take it) |
| `Esc` | Text or search to the list, then back to the launcher |
| `⌘W` | Close the window |

## Files

Notes are in `notes-library.db` beside Cast's `config.toml` (`~/.config/cast`, or where
`$CAST_CONFIG_PATH` says), with pasted images in `note-images/` and how the window was left in
`notes-window.json`. The first time, notes are imported from an older Cast's `notes.db`, which is
left untouched. Back up the library and the images together. Removing an image link or deleting a
note keeps the file, since other notes may still link to it. AI chats write to the same library
through [Cast's MCP server](../../README.md#notes-from-your-ai-chat-mcp).

## Working on it

The interface is Swift (`Sources/`). What is stored and how Markdown, code and diagrams are read is
Cast's own Rust code (`core/notes`, `core/storage`), linked in as a static library through
`Bridge/`: one JSON request, one JSON answer. So this plugin needs a Rust toolchain besides the
Xcode Command Line Tools.

```sh
CAST_CONFIG_PATH=/tmp/notes-dev/config.toml ./cast plugin dev quick-notes  # not your own notes
bash plugins/quick-notes/test.sh
cargo test -p cast-notes-bridge
```
