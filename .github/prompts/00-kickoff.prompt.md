---
description: Start the GNU/Hurd 1.0 roadmap with 0.3.1 rendering fixes
---
# Start here: TesseraGrid GNU/Hurd

Read the repository instructions, docs/ROADMAP-1.0.md, docs/STATUS.md and .github/prompts/01-rendering-031.prompt.md. Verify HEAD and the v0.3.0 baseline, working tree, toolchain and authorized Hurd guest access. The owner reports that v0.3.0 works in XFCE but visibly blinks each animation movement.

Execute milestone 0.3.1 now, not just a review or plan. Diagnose the direct-window redraw, implement a safe offscreen pixmap/backbuffer, preserve simulation behavior and existing controls, write focused tests, build and test the native candidate, and prepare a concise graphical qualification checklist. Use the current expanded Hurd VM without disturbing its running desktop or installed v0.3.0. Make a local commit when checks pass. Stop at the maintainer's test gate. Do not publish or advance to 0.4.0 without explicit approval. Follow the detailed 0.3.1 prompt.
