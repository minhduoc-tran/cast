#!/bin/bash
# Build the separate native Color Picker plugin. No changes to the installed Cast app.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
app="$tmp/root/Color Picker.app"
resources="$app/Contents/Resources"
mkdir -p "$app/Contents/MacOS" "$resources" "$tmp/ColorPicker.iconset"
cp Info.plist "$app/Contents/"
cp CastCommands.plist "$resources/"
swiftc -O -target arm64-apple-macos13.0 Sources/*.swift -o "$app/Contents/MacOS/ColorPicker"
swift Icon.swift "$tmp/ColorPicker.iconset"
iconutil -c icns "$tmp/ColorPicker.iconset" -o "$resources/ColorPicker.icns"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
if [[ "${1:-}" == "--embed" ]]; then
    ditto -c -k --keepParent "$app" "$2/color-picker.zip"
    cp "$tmp/ColorPicker.iconset/icon_128x128.png" "$2/color-picker.png"
    exit 0
fi
out="$(cd ../.. && pwd)/bundle"
mkdir -p "$out"
version=$(/usr/libexec/PlistBuddy -c 'Print CFBundleShortVersionString' Info.plist)
id=$(/usr/libexec/PlistBuddy -c 'Print CFBundleIdentifier' Info.plist)
name="Cast-Color-Picker-$version-arm64"
ditto -c -k --keepParent "$app" "$out/$name.zip"
pkgbuild --analyze --root "$tmp/root" "$tmp/components.plist"
/usr/libexec/PlistBuddy -c 'Add :0:BundleIsRelocatable bool false' "$tmp/components.plist"
pkgbuild --root "$tmp/root" --ownership preserve --component-plist "$tmp/components.plist" --identifier "$id" --version "$version" \
    --install-location "/Applications/Cast Plugins" "$tmp/picker.pkg"
cat > "$tmp/distribution.xml" <<XML
<installer-gui-script minSpecVersion="2">
  <title>Cast Color Picker $version</title>
  <domains enable_anywhere="false" enable_currentUserHome="true" enable_localSystem="false"/>
  <options customize="never" require-scripts="false" hostArchitectures="arm64"/>
  <allowed-os-versions><os-version min="13.0"/></allowed-os-versions>
  <choices-outline><line choice="picker"/></choices-outline>
  <choice id="picker" title="Color Picker" visible="false"><pkg-ref id="$id"/></choice>
  <pkg-ref id="$id" version="$version">picker.pkg</pkg-ref>
</installer-gui-script>
XML
productbuild --distribution "$tmp/distribution.xml" --package-path "$tmp" "$out/$name.pkg"
echo "Ready in $out"
