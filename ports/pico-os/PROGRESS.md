# Development progress

## 2026-12-03 — first native candidate

- macOS ARM embedded GCC available; Pico/OS checkout c68bd956, ABI 3.
- Independent freestanding C application targeting ABI 2 imports; MAPP format 2, firmware range 3.0.0 through <4.0.0.
- 64x64 bit-packed double-buffer engine, three rules, bounded/toroidal edges, deterministic randomization, interactive edit and glider.
- Host ASan/UBSan tests passed (still life, oscillator, boundaries, deterministic seed, bounds, Seeds, HighLife masks, 200-generation run).
- Cortex-M0+ Thumb ELF built and packed by actual Pico/OS SDK. No unresolved symbols. SDK linker emits expected RWX arena warning (native apps are not sandboxed).
- Host SDK simulator executed and produced screenshot. This is not physical hardware or ARM instruction execution evidence.
- Surface request 192x244 indexed = 46,848 bytes; 1,040-byte engine state; physical heap availability not yet measured.
- Remaining: actual 3.0 firmware loader qualification, physical Pico 2 W launch and key/exit checks, additional board testing, UI refinement, persistence/import and Hub packaging. Do not claim compatibility until tested.
