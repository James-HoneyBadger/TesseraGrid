# TesseraGrid BSD — 0.1.0 release handoff

Read AGENTS.md, HBSS.md, FREEBSD.md, packaging/freebsd/README.md, then all numbered files in this directory. Act as the implementing engineer, not a status reporter. Work through the gates in order, execute commands, inspect logs, fix reproducible issues, rerun checks, and keep STATUS.md updated with real evidence. Proceed autonomously until a genuine blocker or human-only approval gate. Do not claim success from a process being started.

Canonical checkout on Mac: ~/TesseraGrid-BSD-version, branch bsd-version-0.1.0, initial HEAD aa96f30. Canonical repository: James-HoneyBadger/TesseraGrid_BSD. The older ~/TesseraGrid-FreeBSD checkout contains other uncommitted work; inspect it only if needed and do not overwrite or merge it wholesale. Preserve all existing changes and other projects. Independent BSD version is 0.1.0, not upstream Linux 6.5.1.

Start by checking the already-running AMD64 native build and the completed Ports tree checkout (01). Do not start duplicate builds or reboot the VM. Then qualify the actual Ports recipe, validate GUI and package lifecycle, prepare a release candidate and submission packet. Do not publish a release, submit Bugzilla, or force-push without owner approval. An existing Bugzilla API key must remain private and must never appear in prompts, commands echoed to logs, output, commits or artifacts. No need to ask for it.

Use small, factual commits on the development branch. Keep documentation understated and practical, preserve licenses/attribution, use Honey Badger Universe LLC where appropriate. No fabricated tests or claims of official Ports acceptance.

