#!/usr/bin/env bash
# Assemble a conventional macOS .app bundle from a built release binary.
#
# Usage:
#   cd tessera-grid-rs && cargo build --release
#   ../packaging/macos/bundle.sh ./target/release/tessera "Tessera Grid.app"
#
# Unvalidated: the bundle is assembled structurally, but no code signing or
# notarization is performed. An unnotarized build requires right-click → Open
# on first launch. An .icns icon is expected next to this script.

set -euo pipefail

binary="${1:?path to the built tessera binary required}"
app_dir="${2:-Tessera Grid.app}"
here="$(cd "$(dirname "$0")" && pwd)"

rm -rf "$app_dir"
mkdir -p "$app_dir/Contents/MacOS" "$app_dir/Contents/Resources"
cp "$binary" "$app_dir/Contents/MacOS/tessera"
cp "$here/Info.plist" "$app_dir/Contents/Info.plist"

if [[ -f "$here/tessera-grid.icns" ]]; then
  cp "$here/tessera-grid.icns" "$app_dir/Contents/Resources/tessera-grid.icns"
else
  echo "warning: tessera-grid.icns not found; generate it before distribution" >&2
fi

# Record architecture for the qualification report instead of trusting names.
arch -arm64e lipo -info "$binary" 2>/dev/null || lipo -info "$binary" || true
