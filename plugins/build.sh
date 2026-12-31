#!/bin/bash
# Build one native plugin: build.sh <plugin folder> [--stage|--dev <output folder>].
# No changes to the installed Cast app.
set -euo pipefail
plugin=$1
[[ "$plugin" =~ ^[a-z0-9][a-z0-9-]*$ ]] || exit 2
opt=-O
if [[ "${2:-}" == --dev ]]; then opt=-Onone; fi
bundle="$(cd "$(dirname "$0")/.." && pwd)/bundle"
cd "$(dirname "$0")/$plugin"
info() { /usr/libexec/PlistBuddy -c "Print $1" Info.plist; }
name=$(info CFBundleName)
executable=$(info CFBundleExecutable)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
app="$tmp/root/$name.app"
resources="$app/Contents/Resources"
mkdir -p "$app/Contents/MacOS" "$resources" "$tmp/icon.iconset"
cp Info.plist "$app/Contents/"
cp CastCommands.plist "$resources/"
# A Rust library the app calls (Quick Notes), linked in.
library=()
if [[ -f Bridge/library.sh ]]; then library=("$(bash Bridge/library.sh)" -Xlinker -dead_strip -Xlinker -x); fi
swiftc -parse-as-library "$opt" -target arm64-apple-macos13.0 Sources/*.swift ${library[@]+"${library[@]}"} -o "$app/Contents/MacOS/$executable"
if [[ -f Bridge/build.sh ]]; then bash Bridge/build.sh "$app"; fi
swift Icon.swift "$tmp/icon.iconset"
iconutil -c icns "$tmp/icon.iconset" -o "$resources/$(info CFBundleIconFile)"
codesign --force --sign - "$app"
codesign --verify --strict "$app"
if [[ "${2:-}" == "--stage" || "${2:-}" == "--dev" ]]; then
    ditto "$app" "$3/$name.app"
    cp "$tmp/icon.iconset/icon_128x128.png" "$3/icon.png"
    exit 0
fi
out=$bundle
mkdir -p "$out"
version=$(info CFBundleShortVersionString)
id=$(info CFBundleIdentifier)
title="Cast ${name#Cast }"
package="${title// /-}-$version-arm64"
ditto -c -k --keepParent "$app" "$out/$package.zip"
pkgbuild --analyze --root "$tmp/root" "$tmp/components.plist"
/usr/libexec/PlistBuddy -c 'Add :0:BundleIsRelocatable bool false' "$tmp/components.plist"
pkgbuild --root "$tmp/root" --ownership preserve --component-plist "$tmp/components.plist" --identifier "$id" --version "$version" \
    --install-location "/Applications/Cast Plugins" "$tmp/plugin.pkg"
cat > "$tmp/distribution.xml" <<XML
<installer-gui-script minSpecVersion="2">
  <title>$title $version</title>
  <domains enable_anywhere="false" enable_currentUserHome="true" enable_localSystem="false"/>
  <options customize="never" require-scripts="false" hostArchitectures="arm64"/>
  <allowed-os-versions><os-version min="13.0"/></allowed-os-versions>
  <choices-outline><line choice="plugin"/></choices-outline>
  <choice id="plugin" title="$name" visible="false"><pkg-ref id="$id"/></choice>
  <pkg-ref id="$id" version="$version">plugin.pkg</pkg-ref>
</installer-gui-script>
XML
productbuild --distribution "$tmp/distribution.xml" --package-path "$tmp" "$out/$package.pkg"
echo "Ready in $out"
