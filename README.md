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
- **Home screen**: clock with lunar date, toggles, battery, disk, RAM, weather.

## Shortcuts

| Key | Action |
| --- | --- |
| `⌥ Space` | Open the launcher |
| `⌥⌘V` | Clipboard history |
| `Enter` | Open / run / paste |
| `⌘K` | Actions for the selected item |
| `⌘D` | Bookmark (or remove the bookmark) |
| `⌘⇧D` | Name the bookmark |
| `⌘1`…`⌘9` | Switch to a running app (empty bar) |
| `⌘,` | Settings |
| `Esc` | Back / hide |
| `⌘Q` | Quit |

## Install

```bash
brew install --cask minhduoc-tran/tap/cast
```

Apple Silicon only. Or build it yourself: `scripts/bundle-macos-app.sh --install`
puts `Cast.app` in `/Applications`. For paste (clipboard, emoji, calculator),
allow Cast under Privacy & Security → Accessibility.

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
Bookmarks are kept next to it, in `bookmarks.db`.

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
core/storage    bookmarks (SQLite)
core/lunar      Vietnamese lunar calendar
core/system     macOS system readouts and toggles
cli             debug CLI (cargo run -p cast-cli -- <query>)
apps/desktop    the launcher app (gpui-ce)
```
