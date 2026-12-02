#!/usr/bin/env bash
set -euo pipefail
root="$(cd "$(dirname "${BASH_SOURCE[0]}")/../.." && pwd)"
arch="$(uname -m)"
case "$arch" in
  x86_64) tool_sha=ed4ce84f0d9caff66f50bcca6ff6f35aae54ce8135408b3fa33abfc3cb384eb0; runtime_sha=617aa77314d57c8b8e4fae9c3f0b35af7b30d5529cb69e98f64f92510ed98a46 ;;
  aarch64) tool_sha=f0837e7448a0c1e4e650a93bb3e85802546e60654ef287576f46c71c126a9158; runtime_sha=9a72a744d221576c9347ec074243acc5c3c7568896b12714e0e82e9f0bf47900 ;;
  *) echo "Unsupported architecture: $arch" >&2; exit 1 ;;
esac
version="$(sed -n 's/^version[[:space:]]*=[[:space:]]*"\([^"]*\)".*/\1/p' "$root/tessera-grid-rs/Cargo.toml" | head -1)"
test -n "$version"
out="${1:-$root/dist/appimage}"
mkdir -p "$out"
out="$(cd "$out" && pwd)"
tmp="$(mktemp -d)"
trap 'rm -rf -- "$tmp"' EXIT
id=io.github.james_honeybadger.TesseraGrid
meta="$root/packaging/appstream"
(cd "$root/tessera-grid-rs" && cargo build --release --locked)
app="$tmp/TesseraGrid.AppDir"
install -Dm755 "$root/tessera-grid-rs/target/release/tessera" "$app/usr/bin/tessera"
install -Dm644 "$meta/$id.desktop" "$app/$id.desktop"
install -Dm644 "$meta/$id.desktop" "$app/usr/share/applications/$id.desktop"
install -Dm644 "$meta/$id.svg" "$app/$id.svg"
install -Dm644 "$meta/$id.svg" "$app/usr/share/icons/hicolor/scalable/apps/$id.svg"
install -Dm644 "$meta/$id.metainfo.xml" "$app/usr/share/metainfo/$id.appdata.xml"
install -Dm644 "$root/LICENSE" "$app/usr/share/licenses/tesseragrid/LICENSE"
cat > "$app/AppRun" <<'APP_RUN'
#!/bin/sh
HERE="$(dirname "$(readlink -f "$0")")"
exec "$HERE/usr/bin/tessera" "$@"
APP_RUN
chmod +x "$app/AppRun"
desktop-file-validate "$app/$id.desktop"
appstreamcli validate "$app/usr/share/metainfo/$id.appdata.xml"
"$app/AppRun" --version
ldd "$app/usr/bin/tessera" | tee "$out/dependencies-$arch.txt"
readelf --version-info "$app/usr/bin/tessera" > "$out/symbol-versions-$arch.txt"
curl --fail --location --retry 3 "https://github.com/AppImage/appimagetool/releases/download/1.9.1/appimagetool-$arch.AppImage" -o "$tmp/appimagetool"
curl --fail --location --retry 3 "https://github.com/AppImage/type2-runtime/releases/download/continuous/runtime-$arch" -o "$tmp/runtime"
printf '%s  %s\n' "$tool_sha" "$tmp/appimagetool" "$runtime_sha" "$tmp/runtime" | sha256sum -c -
chmod +x "$tmp/appimagetool"
name="TesseraGrid-$version-$arch.AppImage"
ARCH="$arch" APPIMAGE_EXTRACT_AND_RUN=1 "$tmp/appimagetool" --runtime-file "$tmp/runtime" "$app" "$out/$name"
APPIMAGE_EXTRACT_AND_RUN=1 "$out/$name" --version
APPIMAGE_EXTRACT_AND_RUN=1 "$out/$name" --list-modes
(cd "$out" && sha256sum "$name" > "$name.sha256")

