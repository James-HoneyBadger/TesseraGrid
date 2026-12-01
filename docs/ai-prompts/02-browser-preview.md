# Phase 02 — bounded browser preview

Build a small accessible static HTML/CSS/JS front end around BrowserSimulation.
Use the Contemporary Classic light palette, keyboard-operable controls,
play/pause/step/reset, generation counter, mode and pattern picker, responsive
canvas and meaningful text status. Start paused. Limit grid and steps per frame,
pause on hidden tab, release replaced WASM handles and avoid unbounded history.
No backend, analytics, CDN runtime dependencies or external fetches. Keep all
generated assets local; support subpath hosting and clear errors if WASM fails.

Pin wasm-bindgen CLI to the Cargo.lock version and document reproducible build
and local HTTP serve commands. Add branch CI for native and WASM builds and
browser smoke/parity tests using locally installed headless browser tooling.
Deploy to GitHub Pages only after approval; test actual hosted path and
document preview limitations. Local file import/export is optional follow-up,
not a prerequisite for a useful three-mode preview. Never claim native parity
for omitted GUI features.
