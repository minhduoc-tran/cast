# Cast Notch

Find **Cast Notch** under Extensions in Cast. Press Enter to install, then
open it. You can also install the standalone Apple Silicon package and open
`~/Applications/Cast Plugins/Cast Notch.app`. Requires macOS 13 or later.

The panel uses the display with a camera cutout when available. With the lid
closed or on a Mac without a notch, a small pill sits below the main menu bar.
Hover briefly or click to expand it. Move away to collapse, pin to keep it
open or use the up chevron to collapse immediately. Right-click to open
Settings, turn **Open on Hover** off or quit. The extension runs until quit, with
no Dock or menu bar icon. The open panel and Settings follow the light or dark
appearance of macOS. The pill stays black to match the camera. It does not register a login item.

The panel opens on **Overview**: the timer on the left and a line for every other
widget beside it. The **Focus** and **Files** tabs open the timer or the file shelf
on its own.

- **Focus** (command **Notch Focus Timer**) counts down 5, 15, 25 or 50 minutes.
  In Overview, click the arrows in the ring to change the duration. Pause and resume, or reset to
  choose a new duration. The countdown uses a deadline, so time asleep counts
  too. A completed session opens the timer and plays the Glass sound. This timer
  does not change the macOS Focus mode.
- **Files** (command **Notch File Shelf**) is a temporary tray. Drag files or
  folders from Finder onto the collapsed or expanded panel. Drag individual items
  out to another app, or click to reveal in Finder. Scroll horizontally to see
  more. The Files tab shows names and removes files one at a time. The shelf keeps paths in memory. Clearing it or quitting leaves the
  originals alone. Moving or renaming a file can break its reference.
- **Codex** shows how much of the 5-hour and weekly limits is used and when they
  reset, in orange from 80%. It reads the session files in `~/.codex/sessions`
  and nothing else: no sign-in token, no network. The figures change when you use
  Codex. The lines are hidden when there are none.
- **Battery** shows the charge and the time left when macOS reports it.
  Connecting or disconnecting external power briefly replaces the compact
  readout. The timer takes priority over the file count otherwise. The line is
  hidden on a Mac without a battery.
- **Activity** shows the minutes of completed focus sessions for the last 14
  days, today's total and the current streak. It is stored on this Mac only.
- **Settings** (the gear, or right-click) has three sections and a live preview.
  *Widgets* turns widgets on or off, changes the order of the lines by dragging and pins up to
  two of them to the left and right of the pill. The time and battery are pinned
  at first, each with its own switch here and in the right-click menu. *Appearance* sets the color,
  the edge and the pill's place on a display without a notch. *Behavior* sets
  opening on hover, its delay and the sound. A widget that is neither on nor
  pinned does nothing in the background, except a running timer. Codex is reread
  every minute while pinned.
- **Quit Cast Notch** ends the session, including the timer and file shelf.

## Development

Run `./plugins/build.sh notch` from the repository root to produce a local
package and ZIP in `bundle/`. Run `./plugins/notch/test.sh` in a macOS GUI
session to exercise timing, layout, power changes and file handling. It
briefly shows a nonactivating panel and uses a private test pasteboard.

The interaction was inspired by [NotchThing](https://github.com/jamesng-minhkhoi/notchthing).
Cast Notch is implemented independently with AppKit, SwiftUI and IOKit.
