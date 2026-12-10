# TesseraGrid platform ports

One project, separate native implementations. The desktop edition remains at
the repository root; no port is a mandatory dependency of another.

| Port | Source | Build / qualification |
| --- | --- | --- |
| BSD | [bsd](bsd/) | FreeBSD ARM64; native Rust/egui; see port README |
| Debian GNU/Hurd | [debian-gnu-hurd](debian-gnu-hurd/) | i386 Rust 1.85, native X11 and CLI |
| Pico/OS | [picoos](picoos/) | C; Pico/OS SDK required for native BITE build |
| Windows 2000 | [TesseraGrid_Windows2000](TesseraGrid_Windows2000/) | Native Win32; see port notes |
| Windows CE | [windows-ce](windows-ce/) | Experimental SH3; see port notes |
| Gizmo/OS | [gizmo-os](gizmo-os/) | 65C02 assembly; Gizmo/OS SDK and LLVM-MOS required |

Host regression tests are not hardware acceptance tests. Run the port's own
documented build and qualification procedure before releasing firmware or packages.
The BSD port currently includes an inherited desktop code tree; reducing duplication
requires a separate compatibility and packaging review, not a blind source merge.

## Migration record

Default-branch trees were imported with non-squashed Git subtrees. The original
commit ancestry is preserved. Each port retains its original license and notices.
The root MIT license does not override the Gizmo/OS GPL license.

| Historical repository | Imported commit |
| --- | --- |
| [TesseraGrid_BSD](https://github.com/James-HoneyBadger/TesseraGrid_BSD) | 4df9e375d36e5748a833dfeea73218e84c254586 |
| [TesseraGrid_Debian_GNU_Hurd](https://github.com/James-HoneyBadger/TesseraGrid_Debian_GNU_Hurd) | 5d2b52140515fee07255e9063363f3d7e2026dcf |
| [TesseraGrid_PicoOS](https://github.com/James-HoneyBadger/TesseraGrid_PicoOS) | cec89a50cd04c2e4dcbfa72ef8f23674849d4e52 |
| [TesseraGrid_GizmoOS](https://github.com/James-HoneyBadger/TesseraGrid_GizmoOS) | 17da0f13d813362c19e50eeca3fba4ab281aae93 |

Original release assets, issues, non-default branches and tags remain in the
historical repositories. Nested workflows are retained as historical build
recipes, not active GitHub Actions. Do not delete the old repositories or move
existing distribution download URLs before validating replacement releases.
Use port-specific release tags (for example, port-bsd/v0.1.2) only after
dedicated release workflows exist; desktop tags remain v*.

## Local portable checks

From the root:

    make -C ports/picoos test
    cd ports/debian-gnu-hurd/hurd-native
    cargo +1.85.0 test --locked --offline

For Gizmo/OS, use the port README with a compatible Gizmo/OS checkout and
LLVM-MOS. For BSD and Hurd GUI qualification, test on the actual target OS.

## Maintenance

New fixes belong here, in the relevant port directory. Share portable rules,
reference patterns and tests where feasible; do not force hardware-specific
implementations into a single runtime. Port versions and release schedules
remain independent.
