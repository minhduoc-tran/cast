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
  - open cast's settings, quit cast

  The launcher hides as a command runs; a HUD then shows the result
  ("Wi-Fi: On", "Trash emptied", or what failed).
- **Clipboard history.** `⌥⌘V` (or the `Clipboard History` command) lists
  what you copied, text and images, newest first; type to filter.
  - `Enter` pastes the clip into the app you were in, `⌘Enter` only copies
    it, `⌃X` forgets it.
  - Pasting types `⌘V` for you, so macOS asks once to allow cast under
    Privacy & Security → Accessibility.
  - Kept in memory only (up to 100 texts and 20 images); quitting cast
    clears it. Clips marked secret by password managers and file copies are
    skipped.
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
core/engine     search over the index and the commands
core/commands   built-in command catalog (names, keywords)
core/clipboard  clipboard history (in memory), search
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
