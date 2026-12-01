# TesseraGrid Pico — patterns and interoperability

Extend working app with compact flash-resident patterns: block, blinker, toad, beacon, glider, LWSS, R-pentomino, Diehard, Acorn, Gosper gun if dimensions permit. Verify expected behavior. Inspect desktop TesseraGrid formats and implement a documented compatible subset of standard Life RLE where feasible; avoid proprietary formats. Use existing Mellivora storage APIs to load/save patterns and rule metadata. Bound dimensions, coordinates, counts, input length; reject malformed/oversized files safely. Handle missing/unmounted SD gracefully; application remains useful without SD. Test known patterns, round trips in both directions, malformed inputs, missing storage, memory bounds, all three firmware builds and OS regressions. Document supported subset and limits.

Work incrementally in a feature branch. Do not merge main or publish. Report changes, tests, blockers and next steps before proceeding.
