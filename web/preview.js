// Tessera Grid browser preview.
//
// Drives the WebAssembly build of the native simulation engine. The page is
// fully self-contained: no backend, analytics, CDN runtime dependencies or
// external fetches. All work happens on the main thread with a serial,
// bounded engine (grids 16–128 per side, at most 32 steps per frame).

import init, { BrowserSimulation } from "./tessera_grid.js";

const CELL_PALETTE = [
  [247, 241, 230], // 0 — empty / card
  [54, 46, 38], // 1 — alive / head / flipped
  [29, 112, 184], // 2 — tail / ant marker
  [230, 159, 0], // 3 — conductor
  [86, 180, 233], // 4
  [0, 158, 115], // 5
  [240, 228, 66], // 6
  [213, 94, 0], // 7
  [150, 140, 124], // 8+
];

const LEGEND = {
  "Conway's Game of Life": [
    [0, "Empty"],
    [1, "Alive"],
  ],
  "Langton's Ant": [
    [0, "Empty"],
    [1, "Flipped"],
    [2, "Ant"],
  ],
  Wireworld: [
    [0, "Empty"],
    [1, "Head"],
    [2, "Tail"],
    [3, "Conductor"],
  ],
};

const GRID = 64; // bounded, serial-friendly default

const DEFAULT_PATTERN = {
  "Conway's Game of Life": "Glider",
  "Langton's Ant": "Empty",
  Wireworld: "Clock",
};

const elements = {
  mode: document.querySelector("#mode-select"),
  pattern: document.querySelector("#pattern-select"),
  play: document.querySelector("#play-toggle"),
  step: document.querySelector("#step"),
  reset: document.querySelector("#reset"),
  speed: document.querySelector("#speed-select"),
  status: document.querySelector("#status"),
  error: document.querySelector("#error"),
  canvas: document.querySelector("#grid-canvas"),
  legend: document.querySelector("#legend"),
};

let sim = null;
let playing = false;
let animationFrame = 0;

function fail(message) {
  elements.error.textContent = message;
  elements.error.hidden = false;
  elements.status.textContent = "Failed to start the WebAssembly engine.";
}

function setStatus() {
  if (!sim) return;
  const mode = sim.mode;
  const pattern = elements.pattern.value;
  const generation = sim.generation.toString();
  const state = playing ? "Playing" : "Paused";
  elements.status.innerHTML = `Generation <strong>${generation}</strong> · ${mode} · ${pattern} · ${state}`;
}

function replaceSim(next) {
  if (sim) {
    sim.free();
    sim = null;
  }
  sim = next;
}

function populateModes() {
  const modes = BrowserSimulation.available_modes();
  elements.mode.textContent = "";
  for (const mode of modes) {
    const option = document.createElement("option");
    option.value = mode;
    option.textContent = mode;
    elements.mode.appendChild(option);
  }
}

function populatePatterns() {
  const patterns = sim.available_patterns;
  const selected = elements.pattern.value;
  elements.pattern.textContent = "";
  for (const pattern of patterns) {
    const option = document.createElement("option");
    option.value = pattern;
    option.textContent = pattern;
    elements.pattern.appendChild(option);
  }
  if (patterns.includes(selected)) {
    elements.pattern.value = selected;
  }
}

function updateLegend() {
  const entries = LEGEND[sim.mode] ?? [];
  elements.legend.textContent = "";
  for (const [state, label] of entries) {
    const item = document.createElement("div");
    const swatch = document.createElement("span");
    swatch.className = "swatch";
    swatch.style.background = `rgb(${CELL_PALETTE[state].join(", ")})`;
    const text = document.createElement("span");
    text.textContent = label;
    item.append(swatch, text);
    elements.legend.appendChild(item);
  }
}

function draw() {
  const cells = sim.cells();
  const width = sim.width;
  const height = sim.height;

  if (elements.canvas.width !== width || elements.canvas.height !== height) {
    elements.canvas.width = width;
    elements.canvas.height = height;
  }

  const ctx = elements.canvas.getContext("2d");
  const image = ctx.createImageData(width, height);
  const data = image.data;
  for (let i = 0; i < cells.length; i += 1) {
    const state = Math.min(cells[i], CELL_PALETTE.length - 1);
    const [r, g, b] = CELL_PALETTE[state];
    const offset = i * 4;
    data[offset] = r;
    data[offset + 1] = g;
    data[offset + 2] = b;
    data[offset + 3] = 255;
  }
  ctx.putImageData(image, 0, 0);
}

function tick() {
  if (playing && document.visibilityState === "visible" && sim) {
    const steps = Number(elements.speed.value) || 1;
    sim.step(steps);
    draw();
    setStatus();
  }
  animationFrame = requestAnimationFrame(tick);
}

function setPlaying(next) {
  playing = next;
  elements.play.textContent = playing ? "Pause" : "Play";
  elements.play.setAttribute("aria-pressed", String(playing));
  setStatus();
}

elements.play.addEventListener("click", () => {
  if (!sim) return;
  setPlaying(!playing);
});

elements.step.addEventListener("click", () => {
  if (!sim) return;
  if (playing) setPlaying(false);
  sim.step(1);
  draw();
  setStatus();
});

elements.reset.addEventListener("click", () => {
  if (!sim) return;
  setPlaying(false);
  sim.reset();
  draw();
  setStatus();
});

elements.mode.addEventListener("change", () => {
  if (!sim) return;
  setPlaying(false);
  try {
    const mode = elements.mode.value;
    // Probe the new mode to enumerate its validated patterns, then release the
    // probe before constructing the live simulation.
    const probe = new BrowserSimulation(mode, GRID, GRID, "Empty");
    const modePatterns = probe.available_patterns;
    probe.free();

    elements.pattern.textContent = "";
    for (const pattern of modePatterns) {
      const option = document.createElement("option");
      option.value = pattern;
      option.textContent = pattern;
      elements.pattern.appendChild(option);
    }
    const preferred = DEFAULT_PATTERN[mode];
    const pattern = modePatterns.includes(preferred) ? preferred : modePatterns[0];

    replaceSim(new BrowserSimulation(mode, GRID, GRID, pattern));
    updateLegend();
    draw();
    setStatus();
  } catch (err) {
    fail(String(err));
  }
});

elements.pattern.addEventListener("change", () => {
  if (!sim) return;
  setPlaying(false);
  try {
    sim.load_pattern(elements.pattern.value);
    draw();
    setStatus();
  } catch (err) {
    fail(String(err));
  }
});

document.addEventListener("visibilitychange", () => {
  if (document.visibilityState === "hidden") {
    setPlaying(false);
  }
});

window.addEventListener("keydown", (event) => {
  const target = event.target;
  if (
    target instanceof HTMLInputElement ||
    target instanceof HTMLSelectElement ||
    target instanceof HTMLTextAreaElement ||
    target instanceof HTMLButtonElement
  ) {
    return;
  }
  if (event.key === " ") {
    event.preventDefault();
    setPlaying(!playing);
  } else if (event.key === "s" || event.key === "S") {
    event.preventDefault();
    if (playing) setPlaying(false);
    elements.step.click();
  } else if (event.key === "r" || event.key === "R") {
    event.preventDefault();
    elements.reset.click();
  }
});

async function main() {
  try {
    await init();
    populateModes();
    // Start paused on a Conway glider.
    const mode = "Conway's Game of Life";
    elements.mode.value = mode;
    replaceSim(new BrowserSimulation(mode, GRID, GRID, "Glider"));
    populatePatterns();
    updateLegend();
    draw();
    setPlaying(false);
    requestAnimationFrame(tick);
  } catch (err) {
    fail(String(err));
  }
}

main();
