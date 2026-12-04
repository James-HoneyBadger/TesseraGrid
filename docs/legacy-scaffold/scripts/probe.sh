#!/bin/sh
set -eu
uname -a
case "$(uname -s)" in FreeBSD|OpenBSD|NetBSD|DragonFly|MidnightBSD) ;; *) echo "Not a supported BSD target for this probe" >&2; exit 1;; esac
for cmd in git rustc cargo cc pkg-config; do
  if command -v "$cmd" >/dev/null 2>&1; then
    printf '\n%s: ' "$cmd"
    "$cmd" --version 2>&1 | head -n 2
  else
    printf '%s: missing\n' "$cmd"
  fi
done
if command -v rustc >/dev/null 2>&1; then rustc -vV; fi
