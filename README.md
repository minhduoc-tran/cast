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

Cast refreshes its plugin registry on launch, every hour, and when the launcher opens. Use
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

`Quick Notes` is a Markdown notebook with nested notebooks, tags, statuses, code
completion, diagrams, and find and replace. It is an extension that comes with
Cast: it is installed the first time Cast starts, and can be uninstalled from
Settings → Extensions (your notes stay). What it does, and its keys:
[plugins/quick-notes](plugins/quick-notes/README.md).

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

Next to it: bookmarks in `bookmarks.db`, notes in `notes-library.db` with their
images in `note-images/` (back up both together), and in `default-extensions.txt`
the extensions that came with Cast and were installed once.

## Build from source

```bash
cargo run -p cast-desktop             # debug
cargo build --release -p cast-desktop
cargo test --workspace
scripts/bundle-macos-app.sh --install # build Cast.app into /Applications
```

Requires macOS and the Xcode Command Line Tools. The app bundle includes the Quick Notes plugin, built with it. Only building the optional API Client plugin requires Go 1.24.1 or later. Without macOS 26 the windows fall back to plain translucency.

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
plugins         extensions, Quick Notes among them (Swift)
```
