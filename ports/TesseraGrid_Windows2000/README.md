# TesseraGrid_Windows2000 (Classic 0.2)
Honey Badger Universe LLC | MIT

Native Windows 2000 x86 desktop laboratory inspired by the canonical TesseraGrid Rust application. Separate from the HP620LX port; the Pocket engine and UI are unchanged.

Copy this port directory to a Windows 2000 workstation (or attach a USB drive containing it), then double-click BUILD-CLASSIC.BAT in this directory. Uses desktop Visual C++ 6.0 with static C runtime, no CE SDK. Output: C:\Development\TesseraGridClassic\TesseraGridClassic.exe. Built successfully with Visual C++ 6.0 and run on Windows 2000 x86 in UTM on December 7, 2026. Owner observed live Conway simulation, statistics and multicolor Rainbow mode. Remaining GUI features and physical x86 hardware have not been qualified.

## Included
- Eleven modes: Conway, HighLife, Brian's Brain, Wireworld, Langton's Ant, custom B/S, Generations, Hexagonal Life, Immigration, Rainbow, Elementary 1D.
- Grid dimensions 16-512 per axis, seed and density, delay, custom B/S, 3-16 Generations states and Wolfram rules 0-255. Apply settings before use. Resizing, changing mode or decay state count clears the grid. Ant and hex always wrap; other modes support wrap, fixed dead and clamp.
- Resizable desktop, menu, sidebar, pattern presets, mouse painting, run/pause, step, bounded run-N, one-level undo, color/monochrome.
- Live generation, nonzero population, density and binary occupancy entropy; CSV summary export.
- Versioned Classic-specific .tgc session preserves grid, rules and auxiliary state. Not interchangeable with Rust sessions.
- Portable C89 engine tests: all modes deterministic, session round trips, selected known rule fixtures. Not full cross-engine parity verification.

## Remaining relative to the Rust desktop
RLE, larger pattern gallery/editor, timeline and redo, cycle/damage analysis, rule sweeps, comparative views, full scientific exports, 3D, PNG/GIF, CLI and exact session interoperability. Hex neighborhood follows odd-r but the desktop renders a square raster. This is a substantial native port, not a feature-identical replacement.

## Provenance and testing
Imported unchanged C sources and build script from [TesseraGrid_HP620LX at 12586be](https://github.com/HoneyBadgerUniverseLLC/TesseraGrid_HP620LX/commit/12586be). Canonical future Windows 2000 development belongs here. The original Pocket port remains separate.

Host engine checks: `cc -std=c89 -pedantic -Wall -Wextra classic.c classic_test.c -o classic_test && ./classic_test`. Session files are validated for grid dimensions, rule ranges and cell state bounds. Full GUI and cross-engine parity tests remain pending. Windows 2000 is obsolete; use an isolated VM or trusted offline environment.
