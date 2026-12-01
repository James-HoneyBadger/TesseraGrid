// Headless-browser smoke test for the WASM preview.
//
// Launches the system Chrome (channel: "chrome") against a local static server
// and verifies the page actually runs the compiled engine: controls populate,
// the WebAssembly bridge steps, resets and switches modes, and the status text
// reflects the real generation counter.

import { launchBrowser } from "./browser.mjs";
import { startServer } from "./server.mjs";

function assert(condition, message) {
  if (!condition) throw new Error(`Assertion failed: ${message}`);
}

const server = await startServer();
let browser;
try {
  browser = await launchBrowser();
  const page = await browser.newPage();
  const consoleErrors = [];
  page.on("console", (msg) => {
    if (msg.type() === "error") consoleErrors.push(msg.text());
  });
  page.on("pageerror", (err) => consoleErrors.push(String(err)));

  await page.goto(server.url, { waitUntil: "networkidle" });

  const errorVisible = await page.isVisible("#error");
  assert(!errorVisible, "no error banner should be shown");

  // The mode picker exposes exactly the three validated modes.
  const modes = await page.$$eval("#mode-select option", (opts) =>
    opts.map((o) => o.value)
  );
  assert(
    JSON.stringify(modes) ===
      JSON.stringify(["Conway's Game of Life", "Langton's Ant", "Wireworld"]),
    `mode list is ${modes}`
  );

  // Starts paused on a Conway glider.
  const initialGeneration = await page.textContent("#status");
  assert(initialGeneration.includes("Generation 0"), "starts at generation 0");
  assert(initialGeneration.includes("Paused"), "starts paused");

  // A single step advances the real engine counter.
  await page.click("#step");
  const stepped = await page.textContent("#status");
  assert(stepped.includes("Generation 1"), `step advanced generation: ${stepped}`);

  // Play runs multiple generations; pause stops it.
  await page.click("#play-toggle");
  await page.waitForFunction(
    () => document.querySelector("#status").textContent.includes("Playing"),
    { timeout: 5000 }
  );
  await page.waitForTimeout(400);
  await page.click("#play-toggle");
  const pausedGeneration = await page.textContent("#status");
  assert(pausedGeneration.includes("Paused"), "play toggles back to pause");

  // Reset returns to generation 0.
  await page.click("#reset");
  const reset = await page.textContent("#status");
  assert(reset.includes("Generation 0"), `reset returns to 0: ${reset}`);

  // Switching mode repopulates patterns and keeps working.
  await page.selectOption("#mode-select", "Wireworld");
  await page.waitForTimeout(100);
  const wireworldPatterns = await page.$$eval(
    "#pattern-select option",
    (opts) => opts.map((o) => o.value)
  );
  assert(
    JSON.stringify(wireworldPatterns) ===
      JSON.stringify(["Clock", "Junction", "Random Soup", "Empty"]),
    `Wireworld patterns are ${wireworldPatterns}`
  );
  await page.click("#step");
  const wireworldStatus = await page.textContent("#status");
  assert(wireworldStatus.includes("Wireworld"), "status names the active mode");

  const canvasWidth = await page.$eval("#grid-canvas", (c) => c.width);
  assert(canvasWidth === 64, `canvas backing store is 64px (got ${canvasWidth})`);

  assert(
    consoleErrors.length === 0,
    `no console errors (got: ${consoleErrors.join("; ")})`
  );

  console.log("smoke: PASS");

  // Prove subpath hosting: the page and its ES-module imports resolve
  // relative to the mount point, not the domain root.
  const subpathServer = await startServer({ mountPath: "/preview/" });
  try {
    const subpathPage = await browser.newPage();
    await subpathPage.goto(subpathServer.url, { waitUntil: "networkidle" });
    const subpathOk = await subpathPage.evaluate(async () => {
      const mod = await import("./tessera_grid.js");
      await mod.default();
      const sim = new mod.BrowserSimulation(
        "Conway's Game of Life",
        16,
        16,
        "Glider"
      );
      sim.step(1);
      const generation = sim.generation.toString();
      sim.free();
      return generation;
    });
    assert(subpathOk === "1", `subpath preview steps to generation 1 (got ${subpathOk})`);
    await subpathPage.close();
    console.log("smoke (subpath): PASS");
  } finally {
    await subpathServer.close();
  }
} finally {
  if (browser) await browser.close();
  await server.close();
}
