# Security Policy

Tessera Grid is a local-first desktop application: it runs offline, collects no
telemetry, requires no account, and stores its data (configuration, saved
grids, the pattern library) in the user's own application-data directory. There
is no server, database or network service to attack.

## Reporting a vulnerability

Please report suspected vulnerabilities privately rather than opening a public
issue:

- Email: **james@amiga-fan.net**
- Subject line: `Tessera Grid security report`

Include:

- The affected version (`tessera --version`).
- Steps to reproduce, with a minimal `.tessera`, RLE or configuration file when
  relevant.
- What you observed versus what you expected.

This is a hobbyist, single-maintainer project with no service-level agreement.
Reports are handled as volunteer time allows; acknowledged and fixed
vulnerabilities will be credited in the changelog unless you ask to remain
anonymous.

## Scope

In scope: crashes, panics, excessive memory use, or unintended file access
triggered by crafted input to the desktop application or the headless CLI —
for example malformed `.tessera` state files, RLE documents, experiment
definitions, configuration files or pattern-library entries.

Out of scope: anything requiring the attacker to already run arbitrary code on
the machine, and social engineering. The application does not process untrusted
network input, because it makes no network requests.

## Supported versions

Only the latest release is supported. Older releases do not receive security
fixes. There is no paid support, no SLA and no bug bounty.
