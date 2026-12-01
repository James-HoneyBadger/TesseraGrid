# CLI Reference

The binary is `tessera`; run `tessera --help` for the generated reference. Passing
any option at all — `--steps`, an export path, or even just `--mode` — skips the
GUI entirely, which makes scripted runs, CI jobs and reproducible experiments
straightforward. With no arguments the window opens.

| Flag | Description |
|------|-------------|
| `--headless` | Never open a window |
| `--mode <MODE>` | Automaton mode (see `--list-modes`) |
| `--rule <RULE>` | Custom rule (`B36/S23`) or Wolfram code (`W110`); selects the matching mode |
| `--pattern <NAME>` | Starting pattern (defaults to the mode's first) |
| `--width`, `--height` | Grid size in cells (default 100) |
| `--boundary <wrap\|fixed\|reflect>` | Edge behaviour |
| `--steps <N>` | Generations to simulate (default 0; the flag alone implies headless) |
| `--randomize` | Fill with a random soup |
| `--seed <N>` | Seed for `--randomize` (implies it) |
| `--png <PATH>` | Write a PNG snapshot |
| `--gif <PATH>` | Record frames and write a GIF |
| `--gif-fps <N>` | GIF frame rate (default 10) |
| `--gif-stride <N>` | Record every Nth generation for `--gif` (default 1) |
| `--cell-size <N>` | Pixels per cell for PNG/GIF (default 4) |
| `--rle <PATH>` | Write the final grid as RLE |
| `--stats` | Print final statistics |
| `--analyze` | Print entropy, bounds, bounding box and cycle information |
| `--analysis-csv <PATH>` | Stream active-state metrics and run metadata as CSV; time series include generation 0 |
| `--divergence <N>` | Measure damage spreading from two copies of the configured initial state, for N positive steps |
| `--sweep-elementary` | Run all 256 elementary rules and print one metrics row each |
| `--replicates <N>` | Repeat a random run over 1–10,000 seeds and report mean and population standard deviation |
| `--save-experiment <PATH>` | Save the resolved configuration and exact initial state as a versioned experiment definition |
| `--experiment <PATH>` | Load an experiment definition and re-run it headlessly |
| `--list-modes` | List modes and exit |

## Examples

```bash
# Reproducible High Life run with PNG + GIF + RLE output
cargo run --release -- --rule B36/S23 --randomize --seed 42 \
    --steps 300 --png highlife.png --gif highlife.gif --rle highlife.rle

# Conway glider gun captured as a GIF
cargo run --release -- --pattern "Glider Gun" --steps 120 --gif gun.gif

# Machine-readable summary for scripts
cargo run --release -- --steps 100 --stats
```

## Additional examples

```bash
tessera --rule B36/S23 --randomize --seed 42 --steps 300 \
    --png highlife.png --gif highlife.gif --rle highlife.rle

tessera --rule W110 --width 160 --height 80 --steps 79 --analyze

tessera --sweep-elementary --width 128 --height 96 --steps 95 \
    --analysis-csv elementary-sweep.csv

tessera --replicates 20 --steps 200 --seed 1 --analysis-csv replicates.csv

tessera --rule B36/S23 --randomize --seed 42 --steps 200 \
    --save-experiment highlife-42.json
tessera --experiment highlife-42.json --analysis-csv replay.csv
```

Incompatible flags are rejected instead of ignored; closed stdout pipes are
harmless.
