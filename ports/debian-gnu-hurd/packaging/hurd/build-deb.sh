#!/bin/sh
# Build on Debian GNU/Hurd; no root privileges required.
set -eu
cd "$(dirname "$0")/../../hurd-native"
arch=$(dpkg --print-architecture)
[ "$arch" = hurd-i386 ] || { echo "Requires native hurd-i386" >&2; exit 1; }
version=$(sed -n 's/^version = "\([^"]*\)"/\1/p' Cargo.toml | head -1)
cargo build --release --locked --offline --features x11 --bins
stage=$(mktemp -d)
trap 'rm -rf "$stage"' EXIT HUP INT TERM
mkdir -p "$stage/DEBIAN" "$stage/usr/bin" "$stage/usr/share/doc/tesseragrid-hurd" "$stage/usr/share/applications"
install -m755 target/release/tessera-x11 "$stage/usr/bin/tessera-x11"
install -m755 target/release/tesseragrid-hurd "$stage/usr/bin/tesseragrid-hurd"
install -m644 README.md "$stage/usr/share/doc/tesseragrid-hurd/README.md"
install -m644 ../LICENSE "$stage/usr/share/doc/tesseragrid-hurd/copyright"
cat > "$stage/usr/share/applications/tesseragrid-hurd.desktop" <<DESKTOP
[Desktop Entry]
Name=TesseraGrid GNU/Hurd
Comment=Native cellular automaton simulator
Exec=tessera-x11
Terminal=false
Type=Application
Categories=Education;Science;
DESKTOP
mkdir -p "$stage/meta/debian"
printf "Source: tesseragrid-hurd\nSection: science\nPriority: optional\nMaintainer: Honey Badger Universe LLC <james@amiga-fan.net>\n\nPackage: tesseragrid-hurd\nArchitecture: any\nDescription: Native cellular automata\n" > "$stage/meta/debian/control"
deps=$(cd "$stage/meta"; dpkg-shlibdeps -O -e"$stage/usr/bin/tessera-x11" -e"$stage/usr/bin/tesseragrid-hurd" | sed -n 's/^shlibs:Depends=//p')
rm -rf "$stage/meta"
[ -n "$deps" ] || { echo "Dependency resolution failed" >&2; exit 1; }
cat > "$stage/DEBIAN/control" <<CONTROL
Package: tesseragrid-hurd
Version: $version
Architecture: $arch
Maintainer: Honey Badger Universe LLC <james@amiga-fan.net>
Section: science
Priority: optional
Depends: $deps
Description: Experimental native cellular automaton simulator for GNU/Hurd
 Lightweight Rust command-line and X11 graphical simulator.
CONTROL
dpkg-deb --root-owner-group --build "$stage" "../tesseragrid-hurd_${version}_${arch}.deb"
