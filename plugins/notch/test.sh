#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sources=()
for source in Sources/*.swift; do
    if [[ "$source" != Sources/AppMain.swift ]]; then sources+=("$source"); fi
done
swiftc -target arm64-apple-macos13.0 "${sources[@]}" Tests/*.swift -o "$tmp/checks"
"$tmp/checks" "$tmp"
