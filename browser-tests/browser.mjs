// Shared headless-browser launcher for the smoke and parity tests.
//
// Local development can use the system Chrome by setting
// `PLAYWRIGHT_CHANNEL=chrome`; CI installs Playwright's bundled Chromium and
// leaves the variable unset.

import { chromium } from "playwright";

export async function launchBrowser() {
  if (process.env.PLAYWRIGHT_CHANNEL === "chrome") {
    return chromium.launch({ channel: "chrome", headless: true });
  }
  return chromium.launch({ headless: true });
}
