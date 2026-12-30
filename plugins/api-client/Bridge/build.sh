#!/bin/bash
set -euo pipefail
cd "$(dirname "$0")"
app=$1
mkdir -p "$app/Contents/Helpers" "$app/Contents/Resources"
out=$app/Contents/Helpers/CastNetwork
export GOOS=darwin GOARCH=arm64 CGO_ENABLED=0
go build -mod=readonly -trimpath -buildvcs=false -ldflags="-s -w" -o "$out" .
codesign --force --sign - "$out"
{
    root=$(go env GOROOT)
    # Homebrew puts the license one level above libexec.
    if [[ -f "$root/LICENSE" ]]; then cat "$root/LICENSE"; else cat "$root/../LICENSE"; fi
    go list -mod=readonly -deps -f '{{if and .Module (not .Module.Main)}}{{.Module.Dir}}{{end}}' . | sort -u |
    while IFS= read -r module; do
        printf '\n\n%s\n\n' "$(basename "$module")"
        cat "$module/LICENSE"
        if [[ -f "$module/NOTICE" ]]; then cat "$module/NOTICE"; fi
    done
} > "$app/Contents/Resources/ThirdPartyNotices.txt"
