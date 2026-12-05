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
    python3 "$GIZMO_OS/tools/gizmo_pkg.py" pack "$name" "$version" "build/APPS/$filename" "build/$name.gpk"
}
build_app tessera 0.2.0 TESSERA2.BIN
build_app tessera-gfx 0.3.0 TESSERA3.BIN
