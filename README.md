# cast

A keyboard-first app launcher for macOS, written in Rust on
[gpui-ce](https://crates.io/crates/gpui-ce), drawn over native Liquid Glass
(macOS 26+). Inspired by [look](https://github.com/kunkka19xx/look) and
Raycast.

## Features

- **Apps and commands**: search installed apps and system commands (lock,
  sleep, restart, Wi-Fi, Bluetooth, dark mode, empty Trash…). Vietnamese
  marks are optional.
- **Calculator**: type `200k + 10%` or `sqrt(2) * 3`; `Enter` pastes the answer.
- **File search**: find files and folders by name or extension, with a
  preview and a `⌘K` action menu.
- **Prefixes**: `@app`, `@file`, `@folder`, `@recent`, `@bookmark` (`@bm`)
  to search one kind.
- **Bookmarks**: `⌘D` bookmarks the selected app, command, file, folder or
  copied text (in the clipboard history, kept after a restart); `⌘⇧D` gives
  it a name to find it by. List them with `@bm`; `Enter` on a text pastes it.
- **Running apps**: open apps get a dot under their icon in the results;
  the empty bar shows them on its right (up to nine, alphabetical), and
  `⌘1`…`⌘9` (or a click) switches to one.
- **Web search**: the last row searches the web (default browser's engine,
  or one you choose).
- **Aliases**: short names for apps and commands (`vs` → Visual Studio Code).
- **Camera**: `Open Camera` shows a floating, resizable camera window; copy
  or save a photo.
- **Clipboard history**: `⌥⌘V` lists recent text and images; paste, copy or
  delete.
- **Emoji picker**: search emoji in English or Vietnamese.
- **Notes**: `Notes` opens its own window, laid out like Inkdrop. Nested
  notebooks with icons, All Notes and Trash on the left (drag a note onto a
  notebook or the Inbox to move it; drag a notebook onto another to nest it,
  onto the Notebooks header to bring it to the top); the note
  list in the middle (search, pins, status, tags, checklist progress); the
  note on the right with a title field and a Markdown editor (syntax
  highlighting, line numbers) in Edit, Split or Preview mode. Saved as you
  type. Type `/` in the text for commands (heading 1–4, bullet, numbered,
  todo, code, quote, divider, table, alerts, Mermaid diagram, link, note link
  `[[`, date). Typing ```` ``` ```` offers a language (36 of them: TypeScript,
  Python, Rust, Go, SQL, YAML…) or a framework (React, Next.js, Vue, Svelte,
  Angular, Express, NestJS, Django, Flask, FastAPI, Laravel, Rails, Spring Boot,
  Flutter, SwiftUI); code blocks are coloured in the editor and the preview
  (JSX and Vue/Svelte `<script>`/`<style>` too), and words in them complete from
  the language's keywords, the framework's API and the note's own names. In the
  preview a block gets a header with its language and file, and numbered lines
  (```` ```php title="src/Order.php" line=12 ````; after the language a space
  suggests `title=""` and `line=`). Tab / Shift+Tab nest list items or indent lines. A
  ```` ```mermaid ```` code block renders as a flowchart or sequence diagram
  in the preview, where text can be selected (drag, double click a word,
  `⌘A`) and copied with `⌘C`. `⌘⌫` moves a note to the Trash (restore or
  delete it there); every delete asks first. `⌘[` / `⌘]` go back and forward
  through the notes you opened.
- **Clean Up** (`Dọn dẹp`): finds caches worth dropping (browsers' caches
  once the browser is closed; Homebrew, Go, npm, Yarn, pip, uv, Cargo, Gradle,
  Xcode DerivedData after an hour unused; other apps' `~/Library/Caches` folders
  while the app isn't running) and what AI coding tools left
  behind: `/tmp` scratch untouched for an hour, AI and test scratch in `$TMPDIR` (Playwright profiles, Codex sessions; never anything holding a socket,
  named by a running process, or with a private-looking name), `npx` packages
  older than a week, Claude Code undo history older than a month, old MCP logs,
  uninstalled plugin versions, and MCP or dev servers whose parent quit. Press
  Scan (nothing runs before); it lists them, grouped, with size and age; untick what to keep (`↑↓`,
  `Space`, `⌘A`), then `Enter` or Clean. Each item is checked again just before
  it goes; the HUD says how much was freed.
- **Home screen**: clock with lunar date, toggles, battery, disk, RAM, weather.

## Shortcuts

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
| `⌘F` | Search |
| `↑` `↓`, `Enter` | Pick a note, edit it |
| `⌘E` | Cycle Edit, Split, Preview |
| `⌘⇧P` | Pin or unpin |
| `⌘⇧S` | Status (none, active, on hold, completed, dropped) |
| `⌘⇧T` | Tags |
| `⌘[` / `⌘]` | Back / forward through opened notes |
| `⌘⌫` | Move to Trash (in Trash: delete for good) |
| `/` | Commands in the text (`↑` `↓`, `Enter`, `Esc`) |
| ```` ``` ```` | Pick the code block's language |
| `Tab` / `⇧Tab` | Nest / un-nest a list item; indent lines (completion open: take it) |
| `Esc` | Text or search to the list, then back to the launcher |
| `⌘W` | Close the window |

## Install

```bash
brew install --cask minhduoc-tran/tap/cast
```

Apple Silicon only. Or build it yourself: `scripts/bundle-macos-app.sh --install`
puts `Cast.app` in `/Applications`. For paste (clipboard, emoji, calculator),
allow Cast under Privacy & Security → Accessibility.

## MCP (AI notes)

`Cast.app` ships `cast-mcp`, an [MCP](https://modelcontextprotocol.io) server
(stdio) that lets an AI chat write to and read your Notes. Add it once:

```bash
claude mcp add cast -s user -- /Applications/Cast.app/Contents/MacOS/cast-mcp
codex mcp add cast -- /Applications/Cast.app/Contents/MacOS/cast-mcp
```

Then say "note this" or "ghi chú lại" in the chat. Tools: `create_note`
(Markdown body, notebook path, tags, status, pin; the Inbox by default),
`append_to_note`, `create_notebook` (a path like `Work/Projects`; missing
notebooks along it are made), `search_notes`, `get_note`, `list_notebooks`,
`list_tags`, `list_statuses`. There is no delete or overwrite tool. It uses the same
`notes-library.db` as the app (`$CAST_CONFIG_PATH` is honoured), and the Notes
window shows the changes when you switch back to it.

Step-by-step setup for Claude Code, Claude Desktop and Codex (CLI and desktop), with troubleshooting:
[docs/mcp-notes-setup.md](docs/mcp-notes-setup.md) (Vietnamese).

## Run from source

```bash
cargo run -p cast-desktop             # debug
cargo build --release -p cast-desktop
cargo test --workspace
```

Requires macOS. Without macOS 26 the cards fall back to plain translucency.

## Config

Settings are saved to `~/.config/cast/config.toml` (or `$CAST_CONFIG_PATH`).
Edit it by hand and run `Reload Config` to apply without restarting.
Bookmarks are kept next to it, in `bookmarks.db`. Notes live in
`notes-library.db`: the first time, it is imported from `notes.db`, which is
left untouched so older cast versions keep working (notes made afterwards
stay in the new file only).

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
core/system     macOS system readouts and toggles
cli             debug CLI (cargo run -p cast-cli -- <query>)
apps/desktop    the launcher app (gpui-ce)
apps/mcp        cast-mcp, the MCP server for Notes
```
