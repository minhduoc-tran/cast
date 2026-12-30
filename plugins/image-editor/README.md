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
Click a tool or a style, then press a letter or digit to reassign it.
The editor remembers your choices and warns if a key is taken. Esc cancels
recording. Restore Defaults returns these keys to the bindings below.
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

Drawings stay inside the result: dragging stops at its edge, and pixelated
areas and spotlights stop at the edge of the picture. One that is turned in a
corner moves in as far as it has to.

Right-click a drawing or a selection to change its layer, copy its style to
others, group, align, mirror, duplicate or delete it. Layers, groups, styles and mirroring
are in the Arrange and Edit menus too. Right-click beside the drawings to paste an
image or copy the result.

`⌘G` groups the selection and `⇧⌘G` takes a group apart. A group is selected,
moved, turned, aligned and stacked as one, and may hold other groups. Double-click
it to edit a single drawing inside; `Esc` goes back to the group. The eraser
removes a whole group.

Drag the round rotation handle above a selection to rotate one drawing or
a group. It snaps to every 45° when close; hold Shift for steps of 15°, or `⌘`
to turn freely. The handle moves to another
edge if there is no room above the drawing. A single line or arrow has no
handle: drag one of its ends to turn it. The Rotate buttons on the right still turn the whole picture.

With the arrow or the line, shapes, texts and numbers show a dot in the middle
of each side. An end dragged close to one is tied to it and follows when the
shape moves or changes size. Hold `⌘` to leave it free, or drag the end away.

Drag anywhere inside a rectangle, ellipse or diamond to move it, even if
it has no fill. This works with Select and the shape tools. Hold Option
(`⌥`) while drawing to start another shape inside it.

Drag the middle dot of an arrow or line to bend it. If either end is linked,
dragging the shaft also bends it and keeps both endpoints in place. To
disconnect an end, select the line and drag that endpoint away.

The bar below the picture sets the look of the selected drawings, of one or of
several at once, and of the next one. In a wide window every choice has its own
button. In a narrow one each group is a single button that shows the current
choice and opens a menu, or switches when there are only two.

- **Color**, and **size** in five steps.
- **Fill:** none, hatched, cross-hatched or solid.
- **Line:** solid, dashed or dotted.
- **Sloppiness:** exact, hand-drawn or very hand-drawn. Texts choose between a
  hand-written and a plain font.
- **Edges:** sharp or round corners, for rectangles and diamonds.
- **Opacity:** 10 to 100 %. It returns to 100 % when the editor is opened again.
- **Layers:** to the back, backward, forward, to the front.

Each has a key that goes to the next choice, or with Shift to the one before:

| Key | Style | Key | Style |
| --- | --- | --- | --- |
| `K` | Color | `W` | Sloppiness, or the font of a text |
| `F` | Fill | `U` | Edges |
| `B` | Line | `O` | Opacity, by quarters |
| `1` – `5` | Size | | |

New drawings start with the last choices. The look follows
[Excalidraw](https://excalidraw.com). The pen draws thinner where it moves
faster. The wobble of a line follows [rough.js](https://roughjs.com) (MIT,
© Preet Shihn).

Shift keeps shapes square and lines straight. Arrow keys move the selection,
`⌘D` duplicates it and `⌫` deletes it. With any
tool, a click on a drawing selects it. Drag a text to move it, click it with the
text tool or double-click it to change it. Pinch or `⌘+` zooms, `⌃⌘F` fills the screen. Everything stays
editable, a crop too, and `⌘Z` also returns to the picture opened before.

The panel on the right sets the background (gradient, color or your own image),
padding, corners, shadow, output ratio and position, and rotates or mirrors.
For passwords and the like, cover them with a rectangle in solid fill at
100 % opacity: it leaves nothing to guess from, unlike pixels.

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
