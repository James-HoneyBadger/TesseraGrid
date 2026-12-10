# TesseraGrid for Windows CE

An experimental native C / GDI edition for the HP 620LX (Handheld PC,
Windows CE 2.0, Hitachi SH-3, 640 x 240 colour display, 16 MB RAM).
MIT, Honey Badger Universe LLC. It runs Conway's Life with a 96 x 32
board, bounded or wrapped edges, a glider, random seeding and editing.
The two cell buffers occupy 6 KiB. The simulation has no networking or
third-party runtime dependencies. No Rust or Qt is required.

## Controls

Tap the board to toggle a cell; use the toolbar to run/pause, step, clear,
randomize, insert a glider at the cursor or toggle wrap. Keyboard: Space
run/pause, S step, C clear, R randomize, G glider, W wrap, arrows move,
Enter edits, Escape pauses, plus/minus adjust the timer (125-2000 ms).
The target uses ordinary GDI and a resizable client area.

## Build and qualification

Host engine test (macOS/Linux): `make test`. The code is C89 so it can
be compiled with legacy compilers. The native GUI is not host-tested.

For a candidate executable, use a legitimate Windows CE **2.0 Handheld
PC SH3** SDK and matching compiler/linker on a compatible Windows machine.
Run `build-sh3.cmd` from the SDK prompt; set CE_CC if necessary. This
batch recipe is provisional until verified on the actual SDK. Do not
substitute an ARM, Pocket PC or CE 2.11 SDK: a newer subsystem version
or imported API may prevent startup on CE 2.0. No SDK files are distributed.

Check the candidate PE header with
`python tools/check_pe.py build/TesseraGrid.exe` before copying it to
CompactFlash. Header checks alone do not establish runtime compatibility.
On the HP 620LX, verify launch, controls, editing, glider motion, repaint,
pause/resume, and closing cleanly. Check performance at each timer setting.

Status: source preview only; no native CE executable or hardware
qualification yet. Historical references:
[HP 620LX hardware](https://vintagecomputermuseum.com/collection/hp-620lx/);
[NetBSD discussion of CE 2.0 versus 2.11 compatibility](https://groups.google.com/g/muc.lists.netbsd.bugs/c/zMdJnT0Ib6s).
