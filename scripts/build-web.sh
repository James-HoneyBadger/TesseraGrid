#!/usr/bin/env bash
# Build the WebAssembly preview and regenerate its JS glue.
#
# Uses the pinned Rust 1.95.0 toolchain and Cargo.lock, then the
# wasm-bindgen CLI pinned to the version recorded in Cargo.lock (0.2.129).
# Generated assets are written to web/ and are fully local (no CDN).
set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
APP_DIR="$SCRIPT_DIR/../tessera-grid-rs"
WEB_DIR="$SCRIPT_DIR/../web"
WASM_BINDGEN_VERSION="0.2.129"

cd "$APP_DIR"

cargo build --locked --lib --release --target wasm32-unknown-unknown

WASM="$APP_DIR/target/wasm32-unknown-unknown/release/tessera_grid.wasm"

command -v wasm-bindgen >/dev/null 2>&1 || {
  echo "Error: wasm-bindgen not found. Install it with:" >&2
  echo "  cargo install wasm-bindgen-cli --version $WASM_BINDGEN_VERSION --locked" >&2
  exit 1
}

if ! wasm-bindgen --version | grep -q "$WASM_BINDGEN_VERSION"; then
  echo "Error: expected wasm-bindgen $WASM_BINDGEN_VERSION, got $(wasm-bindgen --version)" >&2
  exit 1
fi

mkdir -p "$WEB_DIR"
wasm-bindgen --target web --out-dir "$WEB_DIR" --no-typescript "$WASM"

echo "Built:"
ls -lh "$WEB_DIR/tessera_grid.js" "$WEB_DIR/tessera_grid_bg.wasm"
