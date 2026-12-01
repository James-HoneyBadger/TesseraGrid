# Browser preview (WebAssembly)

[Launch the limited public preview](https://james-honeybadger.github.io/TesseraGrid/). This is a demonstration of the native engine, not a replacement for the desktop edition.

Tessera Grid ships an experimental, fully offline browser preview. The same
Rust simulation engine is compiled to WebAssembly; there is no JavaScript
reimplementation of any automaton, no backend, no analytics, no CDN and no
runtime external fetches. The page runs the engine on the main thread with a
deliberately bounded, serial configuration.

The preview exposes three validated modes — Conway&rsquo;s Game of Life,
Langton&rsquo;s Ant and Wireworld — with their built-in patterns. Deterministic
native/browser parity for those modes is asserted by tests (see below); it is
not claimed for the omitted native GUI features (theming, painting, RLE
authoring, analysis, export, persistence and the other automata).

## Reproducible build

Prerequisites:

- Rust 1.95.0 (pinned by `rust-toolchain.toml`) with the
  `wasm32-unknown-unknown` target installed:
  `rustup target add wasm32-unknown-unknown`
- `wasm-bindgen` CLI `0.2.129`, the version recorded in `Cargo.lock`:
  `cargo install wasm-bindgen-cli --version 0.2.129 --locked`

Build the WebAssembly and regenerate its JavaScript glue:

```sh
./scripts/build-web.sh
```

This writes `web/tessera_grid.js` and `web/tessera_grid_bg.wasm`, which are
generated artefacts (git-ignored) and are never edited by hand. The page also
uses `web/index.html`, `web/style.css` and `web/preview.js`, which are source
files.

## Local HTTP serve

The preview must be served over HTTP (a `file://` origin is not used), from any
subpath. From the repository root:

```sh
python3 -m http.server 8080 --directory web
```

Then open <http://localhost:8080/>. Subpath hosting is supported: serve the
`web` directory under any mount point (for example GitHub Pages under a project
path) and the ES module imports resolve relative to the page.

## Tests

Native parity (also runs as part of the normal test suite):

```sh
cd tessera-grid-rs && cargo test --locked --all-targets
```

WASM parity and bridge tests in Node (uses the pinned
`wasm-bindgen-test-runner` configured in `tessera-grid-rs/.cargo/config.toml`):

```sh
cd tessera-grid-rs && cargo test --locked --lib --target wasm32-unknown-unknown
```

Headless-browser smoke and parity tests (build the web assets first):

```sh
./scripts/build-web.sh
cd browser-tests
npm ci
PLAYWRIGHT_CHANNEL=chrome node smoke.mjs   # system Chrome, or:
npx playwright install chromium && node smoke.mjs
PLAYWRIGHT_CHANNEL=chrome node parity.mjs
```

The browser parity test computes the engine&rsquo;s canonical-state fingerprint
inside a real browser and compares it with the native golden values recorded in
`tessera-grid-rs/src/parity.rs`.

## Preview limitations

- Bounded grids: 16&ndash;128 cells per side, serial stepping, at most 32
  generations per animation frame.
- Three modes only; no custom rules, painting, RLE import/export, analysis,
  GIF/PNG export, persistence or timeline.
- The ant&rsquo;s marker is a render overlay, matching the native engine; it is
  never part of the canonical state.
