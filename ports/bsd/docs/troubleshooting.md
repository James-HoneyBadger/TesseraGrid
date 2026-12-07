# Troubleshooting

## Build fails with "rustc is not supported"

The repository pins the MSRV in `rust-toolchain.toml` (`1.95.0`). Run
`rustup toolchain install 1.95.0` (or `rustup update`) so the pinned toolchain
is available; the build then selects it automatically.

## The GUI window does not open

Tessera Grid needs a display server (X11/Wayland on Linux; a normal macOS or
Windows session elsewhere). Use `--headless` or any CLI flag to run without a
window. On Linux, the GUI build also needs the development libraries listed in
the README prerequisites.

## A config or state file is rejected

Config, state and experiment files are validated before use. A newer-version
file is refused with a warning (and the config is copied to a `.bak`). A
corrupt `.tessera` file is reported as an error rather than silently repaired.
If you edited a file by hand, re-check the declared dimensions, cell count and
version field.

## RLE import is empty or truncated

The importer is bounded (8,388,608 cells, 1,000,000 per run). Oversized or
malformed input is reported in the status bar; the valid prefix is imported.
Unknown characters are reported as warnings.

## Export is refused

Image export is capped at 64 megapixels. Reduce the grid or the cell size.
GIF export needs at least one recorded step (`--steps` on the CLI, or enable
"Record frames" in the GUI).

## Getting diagnostics

The headless CLI is the fastest way to isolate a problem:

```bash
tessera --list-modes
tessera --pattern "Glider" --steps 10 --stats --analyze
tessera --rule W110 --width 160 --height 80 --steps 79 --analysis-csv run.csv
```

For issues, report the Rust version (`rustc --version`), OS, the exact command
and the output.
