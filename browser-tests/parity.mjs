// Browser parity test: drive the compiled WebAssembly engine in Chrome and
// compare its canonical-state fingerprints with the native golden values
// recorded in tessera-grid-rs/src/parity.rs. This proves deterministic
// native/browser equivalence in a real browser, not just compilation.

import { launchBrowser } from "./browser.mjs";
import { startServer } from "./server.mjs";

function assert(condition, message) {
  if (!condition) throw new Error(`Assertion failed: ${message}`);
}

const CASES = [
  // [name, mode, width, height, pattern, steps, expectedBigIntHex]
  ["conway-glider-1", "Conway's Game of Life", 64, 64, "Glider", 1, 0xd3a648c6465bc26fn],
  ["conway-glider-4", "Conway's Game of Life", 64, 64, "Glider", 4, 0x930b71221dedc70en],
  ["conway-gun-30", "Conway's Game of Life", 64, 64, "Glider Gun", 30, 0xb3bbd715a74fb54an],
  ["conway-acorn-100", "Conway's Game of Life", 64, 64, "Acorn", 100, 0x51b3c79689b74d3dn],
  ["conway-rpent-120", "Conway's Game of Life", 64, 64, "R-Pentomino", 120, 0xfd078714f53f5aa9n],
  ["ant-1", "Langton's Ant", 32, 32, "Empty", 1, 0x2a71222bcc8ac28bn],
  ["ant-110", "Langton's Ant", 32, 32, "Empty", 110, 0x528091643a12546bn],
  ["ant-11000", "Langton's Ant", 32, 32, "Empty", 11000, 0x667f4a4e70663e2bn],
  ["wireworld-clock-24", "Wireworld", 32, 32, "Clock", 24, 0xe5350ca8cae1f863n],
  ["wireworld-clock-120", "Wireworld", 32, 32, "Clock", 120, 0xd4d931718be6bac3n],
  ["wireworld-junction-20", "Wireworld", 32, 32, "Junction", 20, 0x6f7fd919f6c927efn],
  ["wireworld-empty-10", "Wireworld", 32, 32, "Empty", 10, 0x102ec423443ad96an],
];

const server = await startServer();
let browser;
try {
  browser = await launchBrowser();
  const page = await browser.newPage();
  const pageErrors = [];
  page.on("pageerror", (err) => pageErrors.push(String(err)));

  await page.goto(server.url, { waitUntil: "networkidle" });

  const results = await page.evaluate(async (cases) => {
    const mod = await import("./tessera_grid.js");
    await mod.default();
    const { BrowserSimulation } = mod;
    return cases.map(([name, mode, width, height, pattern, steps]) => {
      const sim = new BrowserSimulation(mode, width, height, pattern);
      // `step` is bounded to 32 generations per call by design, so drive the
      // exact requested count in bounded chunks.
      for (let done = 0; done < steps; done += 32) {
        sim.step(Math.min(32, steps - done));
      }
      const fingerprint = sim.fingerprint().toString();
      sim.free();
      return [name, fingerprint];
    });
  }, CASES);

  for (let i = 0; i < CASES.length; i += 1) {
    const [name, actual] = results[i];
    const expected = CASES[i][6];
    assert(
      BigInt(actual) === expected,
      `${name}: browser fingerprint 0x${BigInt(actual).toString(16)} != native 0x${expected.toString(16)}`
    );
  }

  assert(pageErrors.length === 0, `no page errors (got: ${pageErrors.join("; ")})`);

  console.log(`parity: PASS (${CASES.length} fingerprints match native)`);
} finally {
  if (browser) await browser.close();
  await server.close();
}
