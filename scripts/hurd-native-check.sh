#!/usr/bin/env bash
set -euo pipefail
cd "$(dirname "$0")/.."
host="${HURD_SSH_HOST:-root@127.0.0.1}"
port="${HURD_SSH_PORT:-2222}"
ssh_opts=(-o BatchMode=yes -o ConnectTimeout=8 -p "$port")
ssh "${ssh_opts[@]}" "$host" 'uname -a; dpkg --print-architecture; df -h /; command -v rustc && command -v cargo && rustc -vV && cargo --version'
# Transfer only source and manifest into a fresh verification directory.
guest=$(ssh "${ssh_opts[@]}" "$host" 'mkdir -p /root/hb-dev; mktemp -d /root/hb-dev/native-check.XXXXXX')
success=0
cleanup() {
  if [ "$success" -eq 1 ]; then
    ssh "${ssh_opts[@]}" "$host" "rm -rf '$guest'" >/dev/null 2>&1 || true
  else
    echo "guest workspace kept for inspection: $guest" >&2
  fi
}
trap cleanup EXIT

tar --no-mac-metadata --no-xattrs -C hurd-native -cf - Cargo.toml Cargo.lock src | ssh "${ssh_opts[@]}" "$host" "tar -C '$guest' -xf -"
# Host mtimes can be ahead of the guest clock; reset them so Cargo does not
# rebuild the same targets on every subsequent invocation.
ssh "${ssh_opts[@]}" "$host" "find '$guest' -type f -exec touch {} +"
ssh "${ssh_opts[@]}" "$host" "set -eu
cd '$guest'
cargo test --locked --offline --features x11
cargo build --locked --offline --features x11 --bins
ls -l target/debug/tesseragrid-hurd
file target/debug/tesseragrid-hurd
cargo run --locked --offline --bin tesseragrid-hurd -- --steps 10
cargo run --locked --offline --bin tesseragrid-hurd -- --seed 42 --width 16 --height 16 --steps 3 --boundary fixed
printf '#N Glider\nx = 3, y = 3, rule = B3/S23\nbo\$2bo\$3o!\n' > glider.rle
cargo run --locked --offline --bin tesseragrid-hurd -- --rle glider.rle --steps 0 --export out.rle
cat out.rle
"
success=1
