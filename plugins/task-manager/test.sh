#!/bin/bash
# The model, the window's actions and the MCP server, all on throwaway data.
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
sources=()
for file in Sources/*.swift; do
    case "$file" in */AppMain.swift | */MainMenu.swift) ;; *) sources+=("$file") ;; esac
done
swiftc -parse-as-library -target arm64-apple-macos13.0 "${sources[@]}" Tests/*.swift -o "$tmp/check"
"$tmp/check" "$tmp"
python3 Tests/stdio.py "$tmp/check" "$tmp"
