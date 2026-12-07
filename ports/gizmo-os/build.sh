#!/bin/sh
set -eu
cd "$(dirname "$0")"
: "${GIZMO_OS:?Set GIZMO_OS to a GizmoOS checkout with its graphics-capable SDK}"
SDK=${LLVM_MOS_SDK:-"$HOME/.local/opt/llvm-mos-v23.4.0"}
mkdir -p build/APPS
build_app() {
    name=$1 version=$2 filename=$3
    "$SDK/bin/clang" --target=mos -mcpu=mos65c02 -I "$GIZMO_OS/sdk" -c "src/$name.s" -o "build/$name.o"
    "$SDK/bin/ld.lld" -T "$GIZMO_OS/sdk/app.ld" "build/$name.o" -o "build/$name.elf"
    "$SDK/bin/llvm-objcopy" -O binary "build/$name.elf" "build/APPS/$filename"
    python3 "$GIZMO_OS/tools/gizmo_pkg.py" pack "$name" "$version" "build/APPS/$filename" "build/$name-$version.gpk"
}
build_app tessera 0.2.0 TESSERA2.BIN
# 0.4.0 adds the optional VGA core 1 Life engine with CPU fallback. The
# archived 0.3.0 artifact is TESSERA3.BIN SHA256
# 10123e528a350cb7883555f8e5927892daeb76a1cb90083d69dd83b9b6e4a548,
# built from commit 3ba414b; rebuild it from that revision, not this tree.
build_app tessera-gfx 0.4.0 TESSERA4.BIN
