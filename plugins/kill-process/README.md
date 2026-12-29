# Kill Process for Cast

Finds the app or background process that slows the Mac down and ends it,
without opening Activity Monitor. A native plugin for Apple Silicon, macOS 13
or later.

## Install

In Cast, search for **Kill Process** and press Enter to install it, then Enter
again to open it. Update or uninstall it in Settings → Extensions. Its commands
are also in the menu of Cast's menu bar icon.

## Use

| Key | Action |
| --- | --- |
| Type | Search by name, helper process name or process ID. |
| `↑` `↓` | Choose a row. `⌘↑` and `⌘↓` go to the first and last. |
| `⇥` | Sort by CPU or memory. The choice is kept. |
| `↵` twice | Quit. Apps are asked to quit as with ⌘Q, so they can save. |
| `⌘↵` twice | Force quit. Unsaved work is lost. |
| `esc` | Clear the search, then close. |

An app and its helper processes are one row with their total use. CPU is a
share of one core, so it can pass 100%. Memory is resident memory, which counts
memory shared between helpers more than once, so it can differ from Activity
Monitor. The list refreshes every two seconds. Right-click a row to show it in
Finder or copy its process ID.

Rows with a lock belong to macOS or another user. The plugin does not ask for
administrator rights, so it cannot end them. It checks a process again right
before ending it, so a reused process ID never ends the wrong one.

The plugin quits when its panel closes or loses the keyboard.

## Build and test

```sh
./test.sh
../build.sh kill-process
```
