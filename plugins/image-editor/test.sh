#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
# Everything but the entry point.
sources=()
for file in Sources/*.swift; do
    [[ $file == *Main.swift ]] || sources+=("$file")
done
swiftc -target arm64-apple-macos13.0 "${sources[@]}" Tests/Checks.swift -o "$tmp/checks"
"$tmp/checks"
defaults delete cast.image-editor.checks >/dev/null 2>&1 || true
