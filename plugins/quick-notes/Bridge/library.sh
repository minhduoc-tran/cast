#!/bin/bash
# Build the Rust half as a static library and print where it is.
set -euo pipefail
cd "$(dirname "$0")/../../.."
export MACOSX_DEPLOYMENT_TARGET=13.0
nice cargo build --release --locked -j "${CARGO_BUILD_JOBS:-2}" -p cast-notes-bridge --lib >&2
echo "$PWD/target/release/libcast_notes_bridge.a"
