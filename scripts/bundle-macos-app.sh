#!/usr/bin/env bash
# Builds Cast.app (release, this Mac's architecture) into bundle/, signs it,
# and zips it for a GitHub release / the Homebrew cask.
#
#   scripts/bundle-macos-app.sh            # bundle/Cast-<version>-<arch>.zip
#   scripts/bundle-macos-app.sh --install  # same, and Cast.app in /Applications
#
# The built Cast.app is removed after zipping: left in the repo, Spotlight
# and Launch Services would list a second Cast next to the installed one.
set -euo pipefail

cd "$(dirname "$0")/.."
VERSION=$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)
ARCH=$(uname -m)
APP=bundle/Cast.app
ZIP="bundle/Cast-$VERSION-$ARCH.zip"
BUNDLE_ID=io.github.minhduoc-tran.cast

cargo build --release -p cast-desktop -p cast-mcp
RELEASE_DIR="$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')/release"
BIN="$RELEASE_DIR/cast-desktop"

rm -rf "$APP" "$ZIP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp "$BIN" "$APP/Contents/MacOS/cast"
# The MCP server AI chats run (see README); signed with the app below, --deep covers it.
cp "$RELEASE_DIR/cast-mcp" "$APP/Contents/MacOS/cast-mcp"
cp apps/desktop/assets/AppIcon.icns "$APP/Contents/Resources/AppIcon.icns"
# Extensions every Cast has: installed from here at the first start, without a download.
python3 scripts/plugins.py plugin build quick-notes --out "$APP/Contents/Resources/Extensions"
rm -f "$APP/Contents/Resources/Extensions/.registry.lock"

# The usage descriptions are what macOS shows when it asks for access. A
# bundled app touching a protected service without its key is killed on the
# spot (TCC): Bluetooth is read at launch by the home screen, the camera by
# Open Camera.
cat > "$APP/Contents/Info.plist" <<PLIST
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key><string>Cast</string>
  <key>CFBundleDisplayName</key><string>Cast</string>
  <key>CFBundleIdentifier</key><string>$BUNDLE_ID</string>
  <key>CFBundleExecutable</key><string>cast</string>
  <key>CFBundleIconFile</key><string>AppIcon</string>
  <key>CFBundlePackageType</key><string>APPL</string>
  <key>CFBundleShortVersionString</key><string>$VERSION</string>
  <key>CFBundleVersion</key><string>$VERSION</string>
  <key>LSMinimumSystemVersion</key><string>13.0</string>
  <key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
  <key>NSHighResolutionCapable</key><true/>
  <!-- A background app, like Raycast: no Dock icon, never; the menu bar icon and the hotkey bring it up. -->
  <key>LSUIElement</key><true/>
  <key>NSCameraUsageDescription</key><string>Open Camera shows your camera so you can check how you look, and copy or save a photo.</string>
  <key>NSBluetoothAlwaysUsageDescription</key><string>The home screen shows whether Bluetooth is on and turns it on or off.</string>
  <key>NSAppleEventsUsageDescription</key><string>System commands (empty Trash, log out, dark mode…) ask the system to run them.</string>
  <key>NSDesktopFolderUsageDescription</key><string>File search finds files on your Desktop.</string>
  <key>NSDocumentsFolderUsageDescription</key><string>File search finds files in your Documents.</string>
  <key>NSDownloadsFolderUsageDescription</key><string>File search finds files in your Downloads.</string>
</dict>
</plist>
PLIST

# With $CAST_SIGNING_IDENTITY (in $CAST_SIGNING_KEYCHAIN, if given), as the
# release workflow does: every release signed by the same certificate is the
# same app to macOS, so permissions it was given (Accessibility) survive an
# update. Without it, ad hoc (Apple Silicon runs nothing unsigned), which
# macOS sees as a new app on every build. Neither is a Developer ID, so macOS
# still asks once before the first launch of a downloaded copy.
SIGN_IDENTITY="${CAST_SIGNING_IDENTITY:--}"
codesign --force --deep --sign "$SIGN_IDENTITY" ${CAST_SIGNING_KEYCHAIN:+--keychain "$CAST_SIGNING_KEYCHAIN"} \
  --identifier "$BUNDLE_ID" "$APP"
codesign --verify --deep --strict "$APP"
codesign -dr - "$APP" 2>&1 | tail -1
ditto -c -k --keepParent "$APP" "$ZIP"

echo "Built $APP ($VERSION, $ARCH)"
echo "Zip   $ZIP  sha256 $(shasum -a 256 "$ZIP" | cut -d' ' -f1)"

if [[ "${1:-}" == "--install" ]]; then
  rm -rf /Applications/Cast.app
  cp -R "$APP" /Applications/Cast.app
  echo "Installed /Applications/Cast.app"
fi
/System/Library/Frameworks/CoreServices.framework/Frameworks/LaunchServices.framework/Support/lsregister -u "$PWD/$APP" 2>/dev/null || true
rm -rf "$APP"
