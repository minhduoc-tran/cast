# Image Editor for Cast

Edits a screenshot or an image: draw, explain, redact, crop, and put it on a
background. A native plugin for Apple Silicon, macOS 13 or later. Its features
follow [WinShot](https://winshot.claudekit.cc), a screenshot tool for Windows;
no code is shared.

## Install

In Cast, search for **Image Editor** and press Enter to install it, then Enter
again to open it. Update or uninstall it in Settings → Extensions.

## Open a picture

| Cast command | In the window | |
| --- | --- | --- |
| Edit Image from Clipboard | `⌘V` | `⌃⇧⌘4` copies an area of the screen. |
| Edit Latest Screenshot | `⌘L` | From the folder where macOS saves them. |
| Capture Area and Edit | `⌘N` | Space captures a window. macOS asks for Screen Recording, and may ask again after an update. |
| Edit Image File | `⌘O` | Or drop a file, or use Open With in Finder. |

## Edit

| Key | Tool | Key | Tool |
| --- | --- | --- | --- |
| `V` | Select, move, resize | `H` | Highlight |
| `C` | Crop | `T` | Text |
| `R` | Rectangle | `N` | Step numbers |
| `E` | Ellipse | `P` | Pixelate |
| `A` | Arrow | `S` | Spotlight |
| `L` | Line | `D` | Draw freely |
| `X` | Erase whole drawings | `G` | Diamond |

With the arrow or the line, shapes, texts and numbers show a dot in the middle
of each side. An end dragged close to one is tied to it and follows when the
shape moves or changes size. Hold `⌘` to leave it free, or drag the end away.

Drag the dot in the middle of an arrow or line to bend it.

Shapes, lines and texts look hand-drawn, as in
[Excalidraw](https://excalidraw.com); the hand button below the picture makes
them exact. Next to it are hatched and flat fills, and solid, dashed and dotted
lines. The pen draws thinner where it moves faster. The wobble of a line follows
[rough.js](https://roughjs.com) (MIT, © Preet Shihn).

Shift keeps shapes square and lines straight. Arrow keys move the selection,
`⌘D` duplicates it and `⌫` deletes it. With any
tool, a click on a drawing selects it. Drag a text to move it, click it with the
text tool or double-click it to change it. Pinch or `⌘+` zooms, `⌃⌘F` fills the screen. Everything stays
editable, a crop too, and `⌘Z` also returns to the picture opened before.

The panel on the right sets the background (gradient, color or your own image),
padding, corners, shadow, output ratio and position, and rotates or mirrors.
For passwords and the like, cover them with a filled rectangle: it leaves
nothing to guess from, unlike pixels.

`⌘C` copies the result. `⌘S` saves it as PNG or JPEG, in full or half size,
under a new name. The original file is never changed.

The plugin is in the Dock while its window is open, and quits when it closes.

## Build and test

```sh
./test.sh
../build.sh image-editor
```
