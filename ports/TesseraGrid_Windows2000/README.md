# TesseraGrid 2000

Native Windows 2000 x86 cellular automata laboratory, developed toward feature parity with TesseraGrid desktop. Eleven automata, native GDI display, editable grids, history, scientific measurements and a headless CLI. Exact cycle detection, three brush sizes and optional two-worker stepping are available.

Build with cmd /c build-vc6.bat from a Visual C++ 6.0 command prompt. For portable engine tests, run make test.

Version 0.4 is a development preview. See [parity and qualification](PARITY.md) for implemented features and remaining work. Existing Classic TGC1 sessions are supported; TGC2 uses the canonical Wireworld state numbering. Rust session interchange is pending.

Select Simulation > Two worker threads for grids of at least 16,384 cells. Ant and elementary modes remain serial. Use View > Brush size to cycle through 1, 3 and 5 cells. The CLI accepts --workers 1|2 and --cycle; cycle periods are reported on stderr.

Honey Badger Universe LLC | MIT
