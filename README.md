# TesseraGrid Pico

*Honey Badger Universe LLC*

A native development-stage cellular automata application for PicoCalc running Pico/OS,
inspired by [Tessera Grid](https://github.com/James-HoneyBadger/TesseraGrid).

**Status: native MAPP and BITE candidates built; host engine and SDK simulator verified. Physical PicoCalc qualification pending.**

The first independently maintained Honey Badger application project targeting
Pico/OS. Targets: Raspberry Pi Pico (RP2040), Pico 2 (RP2350),
and Pico 2 W (RP2350). Bounded memory, offline operation and responsive
controls are design requirements. Wi-Fi is not required.

## Development

The current development checkout is on macOS; Linux is also an intended host. Start with the
[implementation kickoff](docs/ai-prompts/00-KICKOFF.md) and
[phased prompts](docs/ai-prompts/README.md). See [progress](PROGRESS.md).
Build the standalone application with `make PICOOS=/path/to/PicoOS`. Run `make sim` for the host simulator. The candidates are `build/tessera.bite` and `build/tessera.mapp`, intended for Pico/OS 3.x. Run `make bite` to build the BITE executable using the shared native MAPP container and ABI 2 contract. No firmware modifications are needed. Hardware validation remains pending.

![Host SDK simulator, not hardware](docs/screenshots/host-simulator.png)

## Related projects

- [Pico/OS](https://github.com/James-HoneyBadger/PicoOS)
- [Tessera Grid](https://github.com/James-HoneyBadger/TesseraGrid)
- [Honey Badger Universe LLC](https://github.com/James-HoneyBadger)

## License and standards

New first-party work is GPL-3.0-only; preserve applicable third-party
licenses and MIT attribution for reused desktop Tessera Grid code.
See [LICENSE](LICENSE), [HBSS](HBSS.md) and [community conduct](CODE_OF_CONDUCT.md).
