# Reproducible Experiments

## The definition

`--save-experiment <file>` writes a versioned JSON object containing:

- automaton and rule,
- grid dimensions and boundary condition,
- initialization description and random seed,
- the exact starting state (RLE for cells, hex for auxiliary state),
- the number of generations,
- the reported metrics,
- the software version that wrote it.

`--experiment <file>` re-runs the definition headlessly, restoring the exact
initial state and stepping through the same engine. On the same build, the
resulting state sequence is bit-identical.

## Reproducibility limits

- **Per-version**: reproducibility is defined for a given build. The
  `app_version` field records which build wrote a definition.
- **Across versions**: if the engine or a rule's reference semantics change,
  results may differ; that is expected and documented, not silently patched.
- **Randomness**: random soups take an explicit seed, and the same seed always
  produces the same soup for a given build.
- **Future versions**: definitions written by a newer build are rejected.

## Example

```bash
tessera --rule B36/S23 --randomize --seed 42 --steps 200 \
    --save-experiment highlife-42.json
tessera --experiment highlife-42.json
tessera --experiment highlife-42.json --analysis-csv replay.csv
```

The GUI can save and load `.tessera` state files; experiment save/load/rerun is
currently CLI-only.

## Detailed reproducibility reference

`--save-experiment` writes a versioned JSON definition containing the automaton,
rule, geometry, boundary, initialization description, seed, the exact starting
state (as RLE plus the auxiliary state, hex-encoded), the generation count and
the software version:

```bash
tessera --rule B36/S23 --randomize --seed 42 --steps 200 \
    --save-experiment highlife-42.json
tessera --experiment highlife-42.json              # re-run the same configuration
tessera --experiment highlife-42.json --analysis-csv replay.csv
```

The exact-state capture means hand-painted grids replay exactly too, not just
named patterns. Definitions written by a newer build are rejected rather than
silently reinterpreted.

Schema version 2 stores the exact initial state as absolute-coordinate RLE so
the spatial offset of every painted cell is preserved. Version 1 definitions
stored portable RLE cropped to the occupied bounding box; they still load, but
their original offset was lost when they were written and cannot be recovered,
so they replay with the historical top-left placement. Exact-state loading is
strict: truncated, malformed or dimension-mismatched RLE is rejected rather
than silently altered.

Reproducibility is defined per software version: the same definition on the
same build uses the same engine and random-number generator, so the state
sequence matches exactly. Across versions, results may differ if the engine or
a rule's reference semantics change; the `app_version` field records which build
wrote the definition. The GUI can save and load `.tessera` state files, but the
experiment save/load/rerun workflow is currently CLI-only.
