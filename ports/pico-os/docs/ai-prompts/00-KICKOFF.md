# TesseraGrid Pico — master kickoff

Act as lead embedded engineer for Honey Badger Universe LLC. Read all six numbered prompts and the actual Pico/OS AGENTS.md and HBSS.md. Slackware AMD64 is the primary development host. Source repositories are under ~/HoneyBadgerUniverse/sources.

Develop TesseraGrid Pico, a bounded-memory native PicoCalc cellular automaton application derived conceptually from desktop TesseraGrid. Inspect the native MAPP SDK and built-in application interfaces; prefer a separately installable native MAPP if it can safely provide required graphics, keyboard and timing APIs; otherwise use a feature branch of Pico/OS for built-in integration. Document the decision and ABI constraints. License original TesseraGrid Pico work under MIT and preserve MIT notices for reused desktop Tessera Grid code. Keep Pico/OS SDK and any other upstream material under its applicable terms; do not relabel it as MIT.

Baseline Pico/OS 2.9.1 uses Pico SDK 2.3.1 pinned to 079c6f39023649b154152db30f1d781e884879bc. Verify actual checkout and toolchain before building. Qualify pico, pico2 and pico2_w separately, keeping Wi-Fi unnecessary. Do not claim hardware testing without evidence. Keep host tests independent of SDK. Use at most two compilation jobs initially on the 8 GiB VM. Do not modify upstream main, flash devices, publish, or push without approval. Maintain PROGRESS.md with exact results and blockers. Do not copy private Continuum data or credentials.

Execute phases in order. Start with Phase 01; continue only when its prerequisites pass. If the ARM toolchain is not yet installed, perform host-side design and tests without representing them as firmware validation.
