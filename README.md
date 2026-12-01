# TesseraGrid Pico

A planned native cellular automata application for PicoCalc running Mellivora OS,
inspired by [Tessera Grid](https://github.com/James-HoneyBadger/TesseraGrid).

**Status: planning and engineering setup. No working firmware or hardware
qualification is claimed.**

The first independently maintained Honey Badger application project targeting
Mellivora OS PicoCalc. Targets: Raspberry Pi Pico (RP2040), Pico 2 (RP2350),
and Pico 2 W (RP2350). Bounded memory, offline operation and responsive
controls are design requirements. Wi-Fi is not required.

## Development

Slackware AMD64 is the initial development host. Start with the
[implementation kickoff](docs/ai-prompts/00-KICKOFF.md) and
[phased prompts](docs/ai-prompts/README.md). See [progress](PROGRESS.md).
A separately installable MAPP is preferred if the SDK permits it; the
integration decision is still open.

## Related projects

- [Mellivora OS PicoCalc](https://github.com/James-HoneyBadger/Mellivora_OS_PicoCalc)
- [Tessera Grid](https://github.com/James-HoneyBadger/TesseraGrid)
- [Honey Badger Universe](https://github.com/James-HoneyBadger)

## License and standards

New first-party work is GPL-3.0-only; preserve applicable third-party
licenses and MIT attribution for reused desktop Tessera Grid code.
See [LICENSE](LICENSE), [HBSS](HBSS.md) and [community conduct](CODE_OF_CONDUCT.md).
