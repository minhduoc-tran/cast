# Color Picker for Cast

A native macOS menu bar plugin for Apple Silicon, macOS 13 or later.
Open **Color Picker** from Cast to start the system eyedropper. Click a pixel to
copy it or press Escape to cancel. The picker stays in the menu bar until you
choose **Quit Color Picker**. It does not add a login item.

## Install

In Cast, search for **Color Picker** and click **Install** or press Enter.
The plugin ships with Cast on Apple Silicon. Installation works offline and
places the app in `~/Applications/Cast Plugins/`. When the result changes to
an app, press Enter to sample a color. After updating Cast, use
Settings → Extensions → **Update** to get the plugin's newer version. To uninstall, select it in Cast and
press ⌃X twice, or use Settings → Extensions.

### Manual installation for older builds

1. If Color Picker is running, quit it from its menu bar icon. Open `bundle/Cast-Color-Picker-1.2.0-arm64.pkg` to install for the current user.
   Alternatively, unzip the matching ZIP and move `Color Picker.app` into
   `~/Applications/Cast Plugins/`. Create the folder if necessary.
2. Quit and reopen Cast to reindex applications. On builds with native plugin
   command support, **Reload Config** also refreshes the index.
3. Search for **Color Picker** in Cast. To assign a shortcut such as `cp`,
   select the app result and press ⌘⇧A.

Cast 0.1.38 launches the plugin as a regular application. Its menu contains
all six commands. Builds with native plugin support also index them individually.

| Command | Action |
| --- | --- |
| Pick Color | Hide the palette, sample a pixel and copy it in the chosen format. |
| Color Wheel | Adjust a color and its opacity in the macOS color panel. Click Save & Copy Color. |
| Convert Color | Enter HEX, RGB, HSL, OKLCH or a supported color name. Click a format to copy it. Return saves the value. |
| Organize Colors | Search, name, favorite or delete colors. Use slash-separated groups such as Work/Calendar. Export the filtered list as CSS variables or JSON. |
| Favorite Colors | Show only starred colors. |
| Extract Colors from Image | Choose a local image and save up to eight distinct colors to the library. |

## Edit and copy

Open **Organize Colors** in the eyedropper menu. The current color is at
the top left. Click a swatch, then drag in the color field to adjust
saturation and brightness. The rainbow track sets hue and the checkerboard
track sets opacity. Previewing a new shade keeps the original intact. Click
**Save Color** or press ⌘S to add the new shade. The color chart offers
starting points and enters your library only when you save from it.

Click the HEX code to copy it. Click the pencil or press ⌘L to paste a
color. Clicking an RGB, HSL or OKLCH row copies that format. Use ⌘⇧C to copy
your default format, ⌘F to find a color, ⌘P to sample a pixel and ⌘I to
extract a palette from an image. Favorites, groups and search results are
listed with their names.

Use the **…** menu or the menu bar's **Copy as** to set the default format,
which starts as HEX. The **…** menu also opens the native macOS color panel. The menu bar
includes up to nine recent colors and nine favorites. The library retains
100 ordinary colors plus named, grouped and favorite colors. Colors use
8-bit sRGB and optional alpha. Wide-gamut input is mapped into sRGB.
Automatic names are approximate matches from a small built-in list.

The plugin stores data in its own local preferences. It uses the macOS picker,
reads only an image selected through the file dialog and does not send colors
to a service. Preferences are kept for a future reinstall.

## Build and test

From this directory on an Apple Silicon Mac with Xcode command line tools:

```sh
./test.sh
./build.sh
```

Builds an ad hoc signed app, a ZIP and a current-user installer in the
repository's ignored `bundle/` directory. The package is not notarized or
signed with a Developer ID Installer certificate.

## Integration

Cast scans `~/Applications/Cast Plugins/*.app/Contents/Resources/CastCommands.plist`
at startup and on config reload. The dictionary maps a lowercase command ID
to its searchable name. The launcher displays the owning app alongside the
command. It opens `cast-plugin://command/<id>` with that specific bundle via
macOS Launch Services. The plugin accepts only its bundled commands.
A plain app launch or reopen runs Pick Color.

These are native apps running in their own processes with the user's privileges.
Only install trusted packages. The manifest contains no shell commands and
Cast sends no search terms or clipboard contents with the command.
