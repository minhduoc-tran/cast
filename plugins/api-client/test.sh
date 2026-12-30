#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
tmp=$(mktemp -d)
cleanup() {
    if [[ -n "${server:-}" ]]; then kill "$server" 2>/dev/null || true; wait "$server" 2>/dev/null || true; fi
    rm -rf "$tmp"
}
trap cleanup EXIT
(cd Bridge && go build -mod=readonly -o "$tmp/fixture" ./internal/fixture && go build -mod=readonly -o "$tmp/bridge" .)
sources=()
for source in Sources/*.swift; do
    if [[ "$source" != Sources/AppMain.swift ]]; then sources+=("$source"); fi
done
swiftc -target arm64-apple-macos13.0 "${sources[@]}" Tests/*.swift -o "$tmp/checks"
"$tmp/fixture" "$tmp/addresses" &
server=$!
for attempt in {1..100}; do
  [[ -s "$tmp/addresses" ]] && break
  sleep .05
done
"$tmp/checks" "${1:-$tmp/bridge}" "$tmp/saved.json" "$tmp/addresses"
