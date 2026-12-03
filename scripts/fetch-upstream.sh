#!/bin/sh
set -eu
cd "$(dirname "$0")/.."
ref=f1cd637fb54ff5f9149cf4229fafc7835bc86af2
if [ ! -d upstream/.git ]; then
  git clone https://github.com/James-HoneyBadger/TesseraGrid.git upstream
fi
git -C upstream cat-file -e "$ref^{commit}" || git -C upstream fetch origin tag v6.5.1
[ -z "$(git -C upstream status --porcelain)" ] || { echo "Upstream checkout has edits; refusing to switch." >&2; exit 1; }
git -C upstream checkout --detach "$ref"
git -C upstream rev-parse HEAD
