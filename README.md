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
  - search emoji, open cast's settings, quit cast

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
- **Clipboard history.** `⌥⌘V` (or the `Clipboard History` command) lists
  what you copied, text and images, newest first; type to filter.
  - `Enter` pastes the clip into the app you were in, `⌘Enter` only copies
    it, `⌃X` forgets it.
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

  Every change is saved to `~/.config/cast/config.toml`, or to the path in
  `$CAST_CONFIG_PATH`.

## Layout

```
core/indexing   scan installed .app bundles
core/matching   fuzzy match scoring
core/engine     search over the index and the commands, plus the answer
core/calc       calculator: intent check, parser, number formatting, words
core/commands   built-in command catalog (names, keywords)
core/clipboard  clipboard history (in memory), search
core/emoji      emoji catalog, EN/VI keyword search, recent emojis
core/config     settings model + TOML file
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
