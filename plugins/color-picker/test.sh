#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
trap 'rm -rf "$tmp"' EXIT
swiftc -target arm64-apple-macos13.0 Sources/ColorValue.swift Sources/ColorMixer.swift Sources/Library.swift Tests/Checks.swift -o "$tmp/checks"
"$tmp/checks"
