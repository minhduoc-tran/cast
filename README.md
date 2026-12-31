# cast

Cast is a keyboard-first launcher for macOS, written in Rust on
[gpui-ce](https://crates.io/crates/gpui-ce) and drawn over native Liquid Glass
(macOS 26+). Press `⌥ Space`, type a few letters, press `Enter`: open an app,
run a command, find a file, do a sum, paste from your clipboard history, or
write a note, without reaching for the mouse.

## Install

```bash
brew install --cask minhduoc-tran/tap/cast
```

Apple Silicon only.

### Updates

Cast checks for app and installed plugin updates at startup and every six
hours. A newer Cast fills the space under the empty search bar when you
open the launcher, with what changed and an **Update** button (`Enter`);
updates to extensions are listed there as results. `⌘K` postpones one for an
hour, a day or three days. Typing searches as usual.

Reminders are saved next to your config in `update-reminders.json` and only
apply to that version. **Check for Updates** also lists postponed updates.

Cast verifies the app signature before replacing itself and reopening.
Plugin updates only replace the selected extension. You can also update
Cast with `brew upgrade --cask cast`.

For app releases, add optional notes in `releases/v<version>.md`. Use
`## English` and `## Tiếng Việt` for translated sections and an optional
`<!-- cast:minor -->` line to override the impact inferred from the version
(`major`, `minor` or `patch`). Without a file, the release workflow uses
commit titles since the last app tag. For extensions see the
[plugin release guide](plugins/README.md#releases).

Cast runs in the background: no Dock icon, just the menu bar icon and the
hotkey. To let it paste (clipboard history, emoji, calculator answers), allow
Cast under System Settings → Privacy & Security → Accessibility.

## Optional plugins

[Color Picker](plugins/color-picker/README.md) adds a system eyedropper,
color conversion, a color library and image color extraction. On Apple
Silicon, search for **Color Picker** in Cast and click **Install** or press
Enter. Cast downloads just that plugin for your user. Press Enter
again to pick a color. The six plugin commands are searchable immediately.

Extensions add no icons to the menu bar: each one is a submenu, with its
commands, in the menu of Cast's icon.

[Kill Process](plugins/kill-process/README.md) lists what is running, heaviest
CPU or memory use first, and quits or force quits it. Search for **Kill
Process** and install it the same way.

[Image Editor](plugins/image-editor/README.md) draws on, redacts and crops a
screenshot or image, then puts it on a background with the spacing and shape
you choose. Search for **Image Editor**, or for **Edit Latest Screenshot** once
it is installed.

[API Client](plugins/api-client/README.md) organizes HTTP, GraphQL, gRPC and
WebSocket requests by project and environment. Import Postman or OpenAPI
JSON, paste cURL and run saved requests with response checks. Search for
**API Client** and press Enter to install. Use **Open API Project** to link
a source folder.

[Cast Notch](plugins/notch/README.md) adds a focus timer, file shelf, battery
and Codex limits to the MacBook notch. Search for **Notch**, install the
extension and open it. Hover or click to expand it, and use the gear to choose
what it shows. On a display without a notch, use the small pill below the menu
bar.

Type `@extensions` to list extensions, or manage them in Settings →
Extensions. When a newer version is available, click
**Update** there. Cast quits the extension and replaces it, keeping its saved
data. To uninstall one, select it and press `⌃X` twice (also in its `⌘K`
menu), or click **Uninstall** twice in Settings. Cast quits it and moves it to
the Trash; its saved data stays for the next install.

Cast refreshes its plugin registry on launch and every six hours. Use
**Settings → Extensions → Refresh** to check now. An internet connection is
needed to download a new plugin or update. Installed plugins continue to work
offline, including ones installed with earlier versions of Cast.

### Contribute a plugin

From a checkout on an Apple Silicon Mac with Xcode Command Line Tools and
Python 3.9 or later, try the native Swift starter.

```bash
./cast plugin create my-plugin
./cast plugin dev my-plugin
```

Save a Swift file to rebuild and relaunch the development copy. Press
Ctrl-C to end the session. See the [contributor guide](plugins/README.md)
for local testing, registry entries and independent releases.

## The launcher

Press `⌥ Space` and start typing. Results update as you type; `↑` `↓` (or the
mouse wheel) move through them, `Enter` or a click opens one, `Esc` goes back
or hides the launcher. Vietnamese marks are optional.

- **Apps and commands**: installed apps and system commands (lock, sleep,
  restart, Wi-Fi, Bluetooth, dark mode, empty Trash…). Open apps get a dot
  under their icon. With the bar empty, the running apps sit on its right (up
  to nine, alphabetical); `⌘1`…`⌘9` or a click switches to one.
- **Calculator**: type `200k + 10%` or `sqrt(2) * 3`; `Enter` pastes the answer.
- **Files and folders**: search by name or extension, with a preview. `⌘K`
  lists what you can do with the selected file.
- **Search one kind**: start with `@app`, `@file`, `@folder`, `@recent` or
  `@bookmark` (`@bm`).
- **Bookmarks**: `⌘D` bookmarks the selected app, command, file, folder or
  copied text (kept after a restart); `⌘⇧D` names it so you can find it by
  that name. List them with `@bm`; `Enter` on a text bookmark pastes it.
- **Aliases**: give apps and commands short names (`vs` → Visual Studio Code)
  with `Manage Aliases` (`⌘⇧A`).
- **Links and web search**. Paste an HTTP or HTTPS link and press `Enter` to
  open it directly in your default browser. For keywords, the last row searches
  the web with your browser's engine or one you choose.
- **Home screen**: with nothing typed, the launcher shows the time with the
  lunar date, quick toggles, battery, disk, memory and the weather.

## Clipboard history

`⌥⌘V` lists the text and images you copied recently. `Enter` pastes the
selected one into the app you were in; `⌘K` copies or deletes it instead.
A copied color code (HEX, RGB, HSL or OKLCH) shows its color as the icon.

## Emoji

`Search Emoji` finds an emoji by name, in English or Vietnamese; `Enter` pastes
it into the app you were in.

## Camera

`Open Camera` opens a small floating camera window you can move and resize.
Copy or save a photo from it.

## Notes

`Quick Notes` opens a notes window with three columns: where your notes live on the
left, the notes in it in the middle, and the open note on the right. Notes
save as you type.

### Organising

- **Notebooks**: make one with `⌘⇧N` or the `+` beside "Notebooks"; hover a
  notebook for `+` (a notebook inside it), move and delete. Notebooks nest as
  deep as you like and can have an icon (click it). The Inbox holds notes
  without a notebook.
- **Drag and drop**: drag a note onto a notebook or the Inbox to move it. Drag
  a notebook onto another to put it inside, or onto the "Notebooks" header to
  bring it back to the top.
- **Status and tags**: give a note a status (`⌘⇧S`: active, on hold,
  completed, dropped, or your own) and tags (`⌘⇧T`). The left column lists
  them; click one to see its notes. Pin a note to the top with `⌘⇧P`.
- **Search**: `⌘⇧F` (or `⌘F` from the list) searches your notes.
- The left column's Notebooks, Status and Tags sections each scroll on their
  own; click the Status or Tags title to fold it.
- **Trash**: `⌘⌫` moves a note to the Trash, where you can restore it or delete
  it for good. Every delete asks first.

### Writing

Notes are Markdown. `⌘E` cycles between Edit, Split (text and preview side by
side) and Preview.

Use `⌘V` in Edit or Split to paste text or a copied image. Cast inserts a
Markdown image at the cursor and shows it in Split and Preview. You can also
open Clipboard History from Notes and press Enter on a clip.

- **`/` commands**: type `/` for headings 1–4, bulleted, numbered and todo
  lists, code, quote, divider, table, alerts, a Mermaid diagram, a link, a
  link to another note (`[[`) and today's date.
- **Formatting**: `⌘B` bold, `⌘I` italic, `⌘⇧X` strikethrough, `⌘⇧C` inline code, on
  the selection or the word at the caret; the same key takes it off. `⌘K` makes
  a link, and an address pasted over selected words links them. Typing `*`, `` ` ``,
  `"` or a bracket over a selection wraps it.
- **Find and replace**: `⌘F` while writing finds in the open note (`tieng` finds
  `tiếng` too). `Enter` / `⇧Enter` go through the matches; `Tab` (or `⌥⌘F`) opens the
  line to replace them; one `⌘Z` undoes Replace All.
- **Lines**: `⌥↑` / `⌥↓` move the line (or selected lines), `⌘⇧D` doubles it.
- **Lists**: `⌘Enter` ticks a to-do, or makes the line one. `Tab` / `⇧Tab` nest and un-nest list items (or indent lines).
  Todo items (`- [ ]`) show as checkboxes in the preview; click one to tick it,
  and the note list shows how many are done.
- **Diagrams**: a ```` ```mermaid ```` block renders as a flowchart or
  sequence diagram in the preview, its lines in the accent colour. Drag a
  box of a flowchart (or class, state, ER diagram) to move it; its arrows
  follow, and the move is kept in the block as a `%% cast-layout …` comment
  (other Mermaid viewers ignore it; delete the line to undo every move).
- **Preview**: text there can be selected (drag, double click a word, `⌘A`)
  and copied with `⌘C`.
- `⌘[` / `⌘]` go back and forward through the notes you opened.

### Code blocks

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

## Clean Up

`Clean Up` (`Dọn dẹp`) frees disk space without touching anything in use.
Press Scan (nothing runs before); it lists what it found, grouped, with size
and age:

- browsers' caches, once the browser is closed;
- Homebrew, Go, npm, Yarn, pip, uv, Cargo, Gradle and Xcode DerivedData caches
  unused for an hour;
- other apps' caches in `~/Library/Caches`, while the app isn't running;
- what AI coding tools leave behind: `/tmp` scratch untouched for an hour, AI
  and test scratch in `$TMPDIR` (Playwright profiles, Codex sessions), `npx`
  packages older than a week, Claude Code undo history older than a month, old
  MCP logs, uninstalled plugin versions, and MCP or dev servers whose parent
  quit. Nothing holding a socket, named by a running process or with a
  private-looking name is listed.

Untick what to keep (`↑` `↓`, `Space`, `⌘A`), then `Enter` or Clean. Each item
is checked again just before it goes, and a message says how much was freed.

## Shortcuts

### Launcher

| Key | Action |
| --- | --- |
| `⌥ Space` | Open the launcher |
| `⌥⌘V` | Clipboard history |
| `Enter` | Open / run / paste |
| Click / scroll | Open a row as `Enter` does / scroll the list |
| `⌘K` | Actions for the selected item |
| `⌘D` | Bookmark (or remove the bookmark) |
| `⌘⇧D` | Name the bookmark |
| `⌘1`…`⌘9` | Switch to a running app (empty bar) |
| `⌘,` | Settings |
| `Esc` | Back / hide |
| `⌘Q` | Quit |

### Notes window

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
| `⌥↑` / `⌥↓`, `⌘⇧D` | Move / double the line |
| `⌘Enter` | Tick a to-do; in code, a line below |
| `⌘/` | Comment code |
| `↑` `↓`, `Enter` | Pick a note, edit it |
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

## Notes from your AI chat (MCP)

`Cast.app` ships `cast-mcp`, an [MCP](https://modelcontextprotocol.io) server
(stdio) that lets an AI chat write to and read your Notes. Add it once:

```bash
claude mcp add cast -s user -- /Applications/Cast.app/Contents/MacOS/cast-mcp
codex mcp add cast -- /Applications/Cast.app/Contents/MacOS/cast-mcp
```

Then say "note this" or "ghi chú lại" in the chat. Tools: `create_note`
(Markdown body, notebook path, tags, status, pin; the Inbox by default),
`append_to_note`, `replace_in_note` (edit part of the text), `update_note`
(title, body, notebook, tags, status, pin; a new body needs the revision
`get_note` showed, so typing in the app is never overwritten), `delete_note`
(to the Trash) and `restore_note`, `create_notebook` (a path like
`Work/Projects`; missing notebooks along it are made), `rename_notebook`,
`move_notebook`, `delete_notebook` (its notes go to the Trash), `search_notes`,
`get_note`, `list_notebooks`, `list_tags`, `list_statuses`. Nothing is deleted
for good. It uses the same `notes-library.db` as the app (`$CAST_CONFIG_PATH`
is honoured), and an open Notes window shows the changes within a second or two.

Step-by-step setup for Claude Code, Claude Desktop and Codex (CLI and desktop),
with troubleshooting: [docs/mcp-notes-setup.md](docs/mcp-notes-setup.md)
(Vietnamese).

## Settings and data

Settings are saved to `~/.config/cast/config.toml` (or `$CAST_CONFIG_PATH`).
Change them in Settings (`⌘,`), or edit the file by hand and run
`Reload Config` to apply it without restarting.

Next to it: bookmarks in `bookmarks.db`, notes in `notes-library.db`. The first
time, notes are imported from `notes.db`, which is left untouched so older Cast
versions keep working (notes made afterwards stay in the new file only).
Pasted images are saved as PNGs in `note-images/` beside `notes-library.db`.
Back up both together. Removing an image link or deleting a note keeps the
file, since other notes may still link to it.

## Build from source

```bash
cargo run -p cast-desktop             # debug
cargo build --release -p cast-desktop
cargo test --workspace
scripts/bundle-macos-app.sh --install # build Cast.app into /Applications
```

Requires macOS and the Xcode Command Line Tools. Only building the optional API Client plugin requires Go 1.24.1 or later. Without macOS 26 the windows fall back to plain translucency.

## Layout

```
core/indexing   scan apps and files
core/matching   fuzzy match scoring
core/engine     search over apps, commands and files
core/calc       calculator
core/commands   built-in commands
core/clipboard  clipboard history
core/emoji      emoji catalog and search
core/config     settings and TOML file
core/home       home screen tiles and layout
core/storage    bookmarks and notes (SQLite)
core/notes      Markdown highlight/preview logic, `/` commands
core/lunar      Vietnamese lunar calendar
core/system     macOS system readouts, toggles and Clean Up
cli             debug CLI (cargo run -p cast-cli -- <query>)
apps/desktop    the launcher app (gpui-ce)
apps/mcp        cast-mcp, the MCP server for Notes
```
