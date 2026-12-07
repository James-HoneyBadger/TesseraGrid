# TesseraGrid for GizmoOS

This port is part of the [TesseraGrid family](../README.md). New development belongs in the canonical repository. Historical releases are retained at their original locations.

A native W65C02 implementation of Conway's Game of Life for the RP6502
running [GizmoOS](https://github.com/James-HoneyBadger/Gizmo_OS), with
RP2350-based RIA and VGA boards. A small hobby project from Honey Badger
Universe LLC.

## Versions

- **0.2.0** — 36 × 22 text-mode board; tested on physical Gizmo hardware.
- **0.3.0 development** — the same board and rules using the native VGA
  graphics service. Host-model tests pass; physical graphics testing
  is pending. Uses changed-cell rectangles to limit display traffic.
- **0.4.0 development** — adds three more patterns (beacon, acorn,
  pentadecathlon), single-level undo, and rotation/reflection of the
  13 × 13 area around the cursor. It also adds an optional VGA core 1
  Life engine. The
  65C02 engine stays authoritative and is the default; `V` toggles the
  accelerator when the VGA worker advertises it, and the status line shows
  `C` or `V`. Any worker refusal, timeout or population mismatch reverts
  to the CPU for that generation. On the 36 × 22 board the accelerator is
  not faster (52 064 CPU cycles versus 59 165 in the host bus model), so
  it is an opt-in experiment rather than a recommended mode.

All versions support Conway Life and HighLife, fixed or wrapping edges,
single-step and continuous animation, cell editing, generation and
population counters, and built-in patterns. Version 0.4 adds undo and
pattern transforms; undo is one level deep and pressing it again keeps the
restored board. Transforms act on the 13 × 13 area centred on the cursor
and are ignored within six cells of an edge rather than clipping.

## Build

Requires LLVM-MOS (tested with 23.4.0), Python 3, and a GizmoOS checkout
containing the graphics-capable SDK and package tool. The graphics firmware
and SDK are in active development; the published GizmoOS main branch may
not yet include all required changes.

```sh
export GIZMO_OS=/path/to/GizmoOS
export LLVM_MOS_SDK=/path/to/llvm-mos
./build.sh
```

Copy the desired binary from `build/APPS` to the APPS directory of your
GizmoOS USB drive. After mounting it, use:

```text
run /APPS/TESSERA2.BIN
run /APPS/TESSERA3.BIN
run /APPS/TESSERA4.BIN
```

The graphical app requires a VGA firmware implementing graphics commands
0x40–0x49 and acknowledged coprocessor requests. Use the text version on
older firmware.

## Controls

| Key | Action |
| --- | --- |
| W A S D | Move cursor |
| Space | Edit cell and pause |
| P | Play/pause |
| N / Enter | Single step |
| + / - | Adjust speed |
| G / B / L / O / R | Glider / blinker / spaceship / pulsar / random |
| C | Clear |
| T | Toggle boundary |
| H | Toggle Life / HighLife |
| V | Toggle the optional VGA Life engine (0.4, when supported) |
| K / M / Y | Beacon / acorn / pentadecathlon |
| U | Undo the last edit, stamp or step (single level) |
| [ / ] | Rotate the 13 × 13 area around the cursor |
| X | Mirror that area horizontally |
| Q / Esc | Quit |

## Tests

With the same SDK checkout and its kernel already built:

```sh
python3 tests/tessera_test.py
python3 tests/tessera_gfx_test.py
python3 tests/tessera_accel_test.py
```

Tests run the native application through GizmoOS's host CPU/FAT model.
The graphical test also checks rendered cell colors and the acknowledged
drawing protocol. These do not replace physical VGA testing.

## Related projects

- [TesseraGrid](https://github.com/James-HoneyBadger/TesseraGrid)
- [TesseraGrid Pico/OS](../pico-os/)
- [TesseraGrid BSD](../bsd/)
- [TesseraGrid Debian GNU/Hurd](../debian-gnu-hurd/)

The implementation originated in GizmoOS's native application tree.
This repository retains its GPLv3 license. Wireless interoperation,
mouse and gamepad support are future work, not current features.

Part of the [Honey Badger Universe workshop](https://github.com/James-HoneyBadger/James-HoneyBadger#philosophy--open-source-commitment). Built for curiosity; shared for anyone interested.
