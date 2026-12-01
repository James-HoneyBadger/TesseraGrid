# Engine-generated demonstrations

Every animation below was produced by the actual headless CLI
(`tessera-grid-rs/target/release/tessera`, version 6.5.1, Rust 1.95.0), not by
hand-drawn or fabricated frames. No logic-gate library or 3D automaton is
claimed; Wireworld demonstrates its Clock and Junction primitives only.

| Demo | Rule | Pattern | Grid | Steps | Sampling | Frames | Dimensions | Size |
| --- | --- | --- | --- | --- | --- | --- | --- | --- |
| Glider Gun | B3/S23 | Glider Gun | 80×60, wrap | 90 | every 1 | 90 | 400×300 | 79 KB |
| Wireworld Clock | WireWorld | Clock | 40×40, wrap | 48 | every 1 | 48 | 320×320 | 42 KB |
| Wireworld Junction | WireWorld | Junction | 32×24, wrap | 20 | every 1 | 20 | 256×192 | 8.9 KB |
| Langton's Ant | LangtonsAnt | Empty | 80×80, wrap | 12000 | every 100 | 120 | 320×320 | 218 KB |

## Conway's Game of Life — Glider Gun

![Glider Gun animation](demos/glider-gun.gif)

Static fallback: [glider-gun.png](demos/glider-gun.png)

```sh
tessera --headless --mode "Conway's Game of Life" --pattern "Glider Gun" \
  --width 80 --height 60 --steps 90 --gif-fps 10 --cell-size 5 \
  --gif docs/demos/glider-gun.gif
```

The Gosper Glider Gun is period 30: population 36 at generation 0, then
41 / 46 / 51 after each full period as one glider is emitted.

## Wireworld — Clock

![Wireworld Clock animation](demos/wireworld-clock.gif)

```sh
tessera --headless --mode Wireworld --pattern Clock \
  --width 40 --height 40 --steps 48 --gif-fps 8 --cell-size 8 \
  --gif docs/demos/wireworld-clock.gif
```

A conductor ring with one electron travelling around it (period 24).

## Wireworld — Junction

![Wireworld Junction animation](demos/wireworld-junction.gif)

```sh
tessera --headless --mode Wireworld --pattern Junction \
  --width 32 --height 24 --steps 20 --gif-fps 6 --cell-size 8 \
  --gif docs/demos/wireworld-junction.gif
```

A passive, bidirectional Y junction: one pulse on the stem reaches both
branches. This is a timing primitive, not a verified logic-gate library.

## Langton's Ant — highway formation

![Langton's Ant animation](demos/langtons-ant.gif)

```sh
tessera --headless --mode "Langton's Ant" --width 80 --height 80 \
  --steps 12000 --gif-stride 100 --gif-fps 12 --cell-size 4 \
  --gif docs/demos/langtons-ant.gif
```

The ant is advanced to highway formation on a bounded wrap grid, with one frame
recorded every 100 generations so the run keeps 120 sampled frames instead of
12,000 full-size snapshots.
