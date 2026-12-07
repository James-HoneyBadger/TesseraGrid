#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
bin="$PWD/upstream/tessera-grid-rs/target/release/tessera"
test -x "$bin" || { echo "Build binary first" >&2; exit 1; }
mkdir -p artifacts
"$bin" --help
"$bin" --list-modes
"$bin" --headless --rule B36/S23 --width 64 --height 64 --seed 42 --steps 20 --stats --png artifacts/smoke.png --rle artifacts/smoke.rle
test -s artifacts/smoke.png
test -s artifacts/smoke.rle
echo "Smoke run completed; inspect outputs and record native environment."
