# TesseraGrid Pico

*Honey Badger Universe LLC*

A planned native cellular automata application for PicoCalc running Pico/OS,
inspired by [Tessera Grid](https://github.com/James-HoneyBadger/TesseraGrid).

**Status: planning and engineering setup. No working firmware or hardware
qualification is claimed.**

The first independently maintained Honey Badger application project targeting
Pico/OS. Targets: Raspberry Pi Pico (RP2040), Pico 2 (RP2350),
and Pico 2 W (RP2350). Bounded memory, offline operation and responsive
controls are design requirements. Wi-Fi is not required.

## Development

Slackware AMD64 is the initial development host. Start with the
[implementation kickoff](docs/ai-prompts/00-KICKOFF.md) and
[phased prompts](docs/ai-prompts/README.md). See [progress](PROGRESS.md).
A separately installable MAPP is preferred if the SDK permits it; the
integration decision is still open.

## Related projects

- [Pico/OS](https://github.com/James-HoneyBadger/Pico_OS)
- [Tessera Grid](https://github.com/James-HoneyBadger/TesseraGrid)
- [Honey Badger Universe LLC](https://github.com/James-HoneyBadger)

## License and standards

First-party TesseraGrid Pico work is licensed under MIT. Preserve copyright
notices for reused desktop Tessera Grid code. Pico/OS and other upstream
material retain their own license terms.
See [LICENSE](LICENSE), [HBSS](HBSS.md) and [community conduct](CODE_OF_CONDUCT.md).

Part of the [Honey Badger Universe workshop](https://github.com/James-HoneyBadger/James-HoneyBadger#philosophy--open-source-commitment). Built for curiosity; shared for anyone interested.
