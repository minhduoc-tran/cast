#!/bin/bash
# The app's own model, editor and core on a library in a temporary folder.
# CAST_CHECK_CLICKS=1 also clicks in its window, which takes the keys: leave the Mac alone for those seconds.
set -euo pipefail
cd "$(dirname "$0")"
library=$(bash Bridge/library.sh)
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sources=()
for file in Sources/*.swift; do [[ "$file" == Sources/AppMain.swift ]] || sources+=("$file"); done
sources=("${sources[@]/Sources\/MainMenu.swift/}")
swiftc -D CHECKS -parse-as-library -target arm64-apple-macos13.0 ${sources[@]} Tests/Checks.swift "$library" -o "$tmp/checks"
CAST_CONFIG_PATH="$tmp/cast/config.toml" "$tmp/checks"
