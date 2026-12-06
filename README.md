# cast

A keyboard-first app launcher for macOS, written in Rust. The UI is a
[gpui-ce](https://crates.io/crates/gpui-ce) shell drawn over native Liquid
Glass (macOS 26+). The architecture follows
[look](https://github.com/kunkka19xx/look), rewritten from scratch.

## Features

- **App search.** Indexes installed apps, shows real icons, ranks by match
  quality, and opens the selection with `Enter`. Vietnamese marks are
  optional: `khoa` finds `Khoá màn hình`.
- **Commands.** Built-in system commands rank alongside apps, by English or
  Vietnamese name or a keyword (`reboot`, `caffeinate`):
  - lock screen, sleep, sleep displays, screen saver
  - restart, shut down, log out, empty Trash (press `Enter` twice to confirm)
  - eject all disks, toggle dark mode, Bluetooth, Wi-Fi, keep awake, mute
  - search emoji, search files, open camera, manage aliases, open cast's
    settings, reload the config file, quit cast

  The launcher hides as a command runs; a HUD then shows the result
  ("Wi-Fi: On", "Trash emptied", or what failed).
- **Calculator.** Type arithmetic in the search bar and the answer is the
  first result: `2+2`, `200k + 10%` (220,000), `sqrt(2) * 3`, `2^10`, `5!`,
  `17 mod 5`, `sin(pi/2)`. `x` and `:` work as times and divide between
  spaces, and `1,5` is a decimal comma. The answer is also read out in
  words, in the UI language ("Hai trăm hai mươi nghìn").
  - `Enter` pastes the answer into the app you were in, without thousands
    separators (`220000`). `⌘Enter` only copies it.
  - Dates, versions, IPs, times and names with digits (`20-05-2026`,
    `1.2.3`, `10:30`, `1Password`) stay searches.
- **File search.** Files and folders in your home folder (always, like
  Raycast; `~/Library` is left out), plus any folders you add (another
  drive), are found by name, marks optional ("bao cao" finds "Báo cáo.xlsx")
  and spaces matching `-` or `_` ("training feedback" finds
  "training_feedback.md").
  - The main search lists up to 5 files after the apps and commands, when
    the name (not the extension) or a word in it starts with the query.
  - Search by extension with `.json` or `*.py`, or narrow a name with one:
    `bao cao .xlsx`. `.js` lists `.js` files first, then `.json`, `.jsx`.
  - The `Search Files` command lists files only, the newest first until you
    type. The right card previews the selected file (like look): the start
    of a text or source file, what a folder holds, or Quick Look's picture
    of anything else (photos, PDFs, Office and iWork files, videos), above
    its kind, folder, size and date. A file is only read once the selection
    rests on it, off the main thread.
  - `Enter` opens the file in its default app. `⌘K` lists every action, each
    also on its own shortcut: open with another app (`⌘O`: the apps macOS
    knows can open it, with their icons, default first), show in Finder
    (`⌘Enter`), copy the path (`⌘⇧C`), copy the
    file itself to paste into Finder or a chat (`⌘⇧F`), copy the name, open
    a terminal there (`⌘T`; the app is `[files] terminal`, Terminal by
    default), Quick Look (`⌘Y`), move to the Trash (`⌃X` twice).
  - Settings → Files (like look's): add folders to scan or to skip with the
    system folder picker, and set the depth (1–16 levels below the home
    folder, 12 by default, deep enough for notes inside code projects).
    At most 60,000 files and folders are kept.
    System folders and folders overlapping a scanned one are refused. Each
    folder is kept with a macOS bookmark, so renaming or moving it doesn't
    lose it; one that is gone shows in red.
  - Hidden files, `.app` bundles and dependency folders (`node_modules`,
    `target`, …) are skipped. Nothing is read until file search is first
    used (macOS asks for access then); after that the folders are rescanned
    in the background when the launcher opens, at most every 5 minutes, and
    right away when they change in Settings.
- **Search the web.** The last row of every search is `Search Google for
  "…"` (the only one when nothing on the Mac matches); `Enter` opens it in
  the default browser.
  - The engine is the default browser's own (`[web] search_engine =
    "browser"`): read from Chrome, Brave, Edge, Arc, Vivaldi, Opera
    (`Preferences`) or Firefox, Zen, LibreWolf, Floorp, Waterfox
    (`search.json.mozlz4`), again each time the launcher opens. Safari and
    unknown browsers get Google.
  - Or set one: `google`, `duckduckgo`, `bing`, `brave`, `perplexity`,
    `kagi`, `ecosia`, `startpage`, `qwant`, `yahoo`, `wikipedia`, or any
    URL with `{query}` (`"https://kagi.com/search?q={query}"`).
- **Search prefixes** (like look's `a"` / `f"` / `rc"`). Start the query with
  one to search a single kind:
  - `@app` apps only (all of them, A–Z, with nothing after it), `@file`
    files only, `@folder` folders only (newest first until you type).
  - `@recent` what you opened from cast (apps, files, folders), mixed with
    files that just landed in Downloads, Desktop (screenshots) or Documents,
    newest first; type after it to filter. The opened list is kept in
    `recent.txt` next to the config file, so it survives a restart.
  - Typing `@` (or `@f`, `@re`…) lists the prefixes; `Enter` picks one.
  - A prefix in use is a chip in the search bar ("Apps", "Files"…), apart
    from what you type after it. `Backspace` in the empty input or `Esc`
    (once the text is cleared) takes it away.
- **Aliases** (like Raycast's). Give an app or a command a short name of your
  own: `vs` for Visual Studio Code, `lk` for Lock Screen. Typing the whole
  alias puts it first, above any name match; typing its start ranks it like
  the start of a name.
  - The `Manage Aliases` command lists what has an alias first, then every
    app A–Z; type to find any app or command. `Enter` types an alias for
    the selected one (`Enter` again saves it, empty removes it, `Esc` leaves
    it as it was), `⌃X` removes its alias, `Esc` goes back to the search.
  - In the search, `⌘⇧A` on an app or command does the same; the bar then
    holds the new alias, so you see it working right away.
  - Each app or command gets one alias this way; a new one replaces the old,
    and an alias given to another app moves to this one.
  - The alias shows as a tag on the result row and in the detail card.
  - They are kept in `[aliases]` in the config file
    (`vs = "Visual Studio Code"`): by hand, give an app's name or `.app`
    path, or a command's name in either language, and several aliases can
    point to one app. Marks and case are optional (`trinh duyet` finds the
    alias `trình duyệt`).
- **Camera** (like Raycast's `Open Camera`). The `Open Camera` command opens
  a window of its own with the camera live, where the launcher was (it
  hides), to check how you look before a call. It floats above other apps
  until you close it. Drag it anywhere to move it; drag its edges, or press
  `⌘=` / `⌘-`, to resize it (it stays 16:9, and opens at that size next
  time). A shutter covers it while the camera starts, then opens like a
  lens's iris.
  - `Enter` (or `⌘C`) copies the current picture to the clipboard, no file.
    `⌘S` saves it to the Desktop, named like a screenshot (`Cast Photo
    2026-12-06 at 20.51.03.jpg`). `⌘M` mirrors the picture (on by default;
    a photo is what you see), `Tab` switches between cameras (built-in, USB,
    iPhone), `⌘K` lists all of it. `Esc` (or `‹`) goes back to the
    launcher, `⌘W` just closes it.
  - The video is AVFoundation's own preview layer, in a native view under
    the window's drawing, so frames never go through GPUI. The camera is off
    again as soon as the window closes.
  - macOS asks for camera access the first time, for the app cast was
    started from (Terminal, Zed…) when run from one; if access is off,
    `Enter` opens Privacy & Security → Camera.
- **Clipboard history.** `⌥⌘V` (or the `Clipboard History` command) lists
  what you copied, text and images, newest first; type to filter.
  - `Enter` pastes the clip into the app you were in, `⌘Enter` only copies
    it, `⌃X` forgets it (or the trash button that shows when the pointer is
    over a row), `⌃⇧X` forgets them all (pressed twice). `⌘K` lists all of
    it for the selected clip, like Raycast's action panel.
  - Pasting types `⌘V` for you, so macOS asks once to allow cast under
    Privacy & Security → Accessibility.
  - Kept in memory only (up to 100 texts and 20 images); quitting cast
    clears it. Clips marked secret by password managers and file copies are
    skipped.
- **Emoji picker.** The `Search Emoji` command shows every emoji in a grid
  by group, with the ones you picked lately on top.
  - Search by English or Vietnamese name and keywords, marks optional
    ("tim", "cờ việt nam", ":joy:"), from the Unicode CLDR annotations.
  - Arrow keys move through the grid. `Enter` or a click pastes the emoji into
    the app you were in, and `⌘Enter` only copies it.
  - Recently used emojis are kept in memory only.
- **Global hotkeys.** `⌥ Space` opens the launcher, `⌥⌘V` the clipboard;
  change either in Settings. `Esc`, opening an app or clicking away hides the
  launcher, and `⌘Q` quits.
- **Home screen.** While the query is empty, a grid of tiles shows:
  - a clock with the Vietnamese lunar date
  - Bluetooth, Wi-Fi, dark mode and keep-awake toggles
  - battery, disk, RAM and weather (Open-Meteo)
  - lock screen, plus restart and shut down (press twice to confirm)

  Choose a built-in layout or draw your own, and hide tiles; the rest grow to
  fill the room.
- **Settings (`⌘,`).**
  - General: launcher and clipboard hotkeys, Vietnamese or English.
  - Appearance: theme presets, plus sliders for card gap, tint, font and text
    colour.
  - Home: switch the home screen on or off, pick the layout and tiles, set the
    weather city.
  - Files: folders to scan or skip, scan depth.

  Every change is saved to `~/.config/cast/config.toml`, or to the path in
  `$CAST_CONFIG_PATH`. The file explains each setting in a comment, and
  saving from Settings only changes the values: your own comments, blank
  lines and order stay. After editing it by hand, run `Reload Config` (or
  press "Reload from file" in Settings) to apply it without restarting; a
  file with an error changes nothing.

## Layout

```
core/indexing   scan installed .app bundles and the user's files
core/matching   fuzzy match scoring
core/engine     search over the apps, commands and files, plus the answer
core/calc       calculator: intent check, parser, number formatting, words
core/commands   built-in command catalog (names, keywords)
core/clipboard  clipboard history (in memory), search
core/emoji      emoji catalog, EN/VI keyword search, recent emojis
core/config     settings model + TOML file (edited in place, comments kept)
core/home       home tile catalog, layout presets, grid parser, reflow
core/lunar      Vietnamese lunar calendar
core/system     macOS system readouts and toggles, weather
cli             debug CLI (cargo run -p cast-cli -- <query>)
apps/desktop    the launcher (gpui-ce)
```

## Run

```bash
cargo run -p cast-desktop            # debug
cargo build --release -p cast-desktop
cargo test --workspace
```

Requires macOS. Liquid Glass needs macOS 26; older versions fall back to
translucent cards.

### Scroll benchmark

Measures scrolling the emoji grid with gpui's frame profiler. It sends one
synthetic trackpad event per frame, then prints:
- frame intervals
- `Window::draw` times, for rows drawn the first time and drawn again
- CPU per frame

```bash
cargo build --release -p cast-desktop --features scroll-bench
CAST_BENCH_SCROLL=run1 CAST_BENCH_STEP=8 ./target/release/cast-desktop
```

`CAST_BENCH_STEP` sets the pixels scrolled per frame. `CAST_BENCH_WARM` sets
how many emojis are pre-rasterized per frame; `0` turns that off. Set a
scratch `CAST_CONFIG_PATH` so your own settings stay untouched.

The same build has a typing benchmark. `CAST_BENCH_TYPE=<label>` types a few
queries into the search field, one character every 6 frames (~100 ms). It then
prints how late the frame after each keystroke came, `Window::draw` times, CPU
per keystroke, and every frame that came more than 20 ms after the one before
it. Each slow frame is listed with what the field held and whether a file
preview was showing.

### Custom home layout

In `config.toml`, each line of the drawing is a row and each name is a cell.
Repeat a name to make a tile span cells, and use `.` for a gap. A drawing can
be up to 4 rows by 6 columns.

```toml
[home]
layout = "custom"
custom_layout = """
clock clock bluetooth wifi    battery weather
clock clock theme     disk    ram     weather
"""
```

Tile names: `clock`, `bluetooth`, `wifi`, `theme`, `keep-awake`, `battery`,
`disk`, `ram`, `weather`, `lock`, `restart`, `shutdown`.
