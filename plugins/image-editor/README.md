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

Hover over a control for its name and current shortcut. Click the keyboard
button, press `⌘/` or type `?` outside a text field to open Keyboard Shortcuts.
Click a tool in the left column, then press a letter or digit to reassign it.
The editor remembers your choices and warns if a key is taken. Esc cancels
recording. Restore Defaults returns all tool keys to the bindings below.
Menu commands and canvas gestures are shown for reference.

| Key | Tool | Key | Tool |
| --- | --- | --- | --- |
| `V` | Select, move, resize | `H` | Highlight |
| `C` | Crop | `T` | Text |
| `R` | Rectangle | `N` | Step numbers |
| `E` | Ellipse | `P` | Pixelate |
| `A` | Arrow | `S` | Spotlight |
| `L` | Line | `D` | Draw freely |
| `X` | Erase whole drawings | `G` | Diamond |

The eraser shows a shadow at its tip and a short trail as you drag. The trail
fades on its own and is disabled when macOS Reduce Motion is on. Neither
appears in the copied or saved image.

After you draw a shape, connector, pixel mask or spotlight, the editor returns
to Select. Press `Q` or click the lock to keep drawing with the same tool.
The pen, highlighter, text and number tools stay active for repeated marks.

In Select, drag a box around several drawings or Shift-click to add and remove
individual items. Use `⌘A` to select all visible drawings. Drag any selected
item or use the arrow keys to move the group. `⌘D` duplicates the selection,
including connectors between selected shapes, and `⌫` removes the selection.
A group move takes one undo step.

Drag the round rotation handle above a selection to rotate one drawing or
a group. Hold Shift to snap to 15° increments. The handle moves to another
edge if there is no room above the drawing. An arrow with one linked end
pivots on that end. With both ends attached, rotate the connected shapes
together. The Rotate buttons on the right still turn the whole picture.

With the arrow or the line, shapes, texts and numbers show a dot in the middle
of each side. An end dragged close to one is tied to it and follows when the
shape moves or changes size. Hold `⌘` to leave it free, or drag the end away.

Drag anywhere inside a rectangle, ellipse or diamond to move it, even if
it has no fill. This works with Select and the shape tools. Hold Option
(`⌥`) while drawing to start another shape inside it.

Drag the middle dot of an arrow or line to bend it. If either end is linked,
dragging the shaft also bends it and keeps both endpoints in place. To
disconnect an end, select the line and drag that endpoint away.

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
under a new name. The original file is never changed. Large inputs are scaled to fit 16,000 pixels
on the longest edge and 100 megapixels in total. If the framed result exceeds
100 megapixels, reduce the padding or export at half size.

The plugin is in the Dock while its window is open, and quits when it closes.

## Build and test

```sh
./test.sh
./test.sh --performance  # offscreen timings for a dense drawing
../build.sh image-editor
```
