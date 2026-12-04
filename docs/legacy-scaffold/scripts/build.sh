#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
sh scripts/probe.sh
test -f upstream/tessera-grid-rs/Cargo.toml || { echo "Run scripts/fetch-upstream.sh first" >&2; exit 1; }
cd upstream/tessera-grid-rs
# Use the selected native compiler rather than forcing rustup's pinned version.
# If rustup is installed, select its stable toolchain explicitly.
if command -v rustup >/dev/null 2>&1; then
  export RUSTUP_TOOLCHAIN="${RUSTUP_TOOLCHAIN:-stable}"
fi
rustc --version
cargo build --release --locked
cargo test --locked
