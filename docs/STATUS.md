# Compatibility matrix

| Target | Native build | CLI | GUI | Package |
|---|---|---|---|---|
| Debian GNU/Hurd i386 | Passed (Rust 1.85.0) | Passed | X11, maintainer accepted under XFCE | 0.3.0 installed and tested |

## 0.3.0 validation — December 6, 2026

- Native GNU/Hurd build, 23 library and 8 CLI tests passed with the x11 feature.
- CLI smoke: glider generation 10, population 5; seeded fixed-boundary run generation 3, population 45; RLE round trip passed.
- Fresh release package built from source revision c16870d, with subsequent release documentation changes only. Package inputs are unchanged.
- SHA-256: `c152b35c6d490f0fb312a3b9598988ee0870a479b87814ae78ed832f376db2b1`.
- Installed as an upgrade from 0.2.0; installed CLI verified under a regular user. Debian package audit reported no issues.
- Maintainer accepted the running 0.3.0 GUI. Native Xorg, XFCE session manager and xfwm4, and tessera-x11 running as a regular user were independently confirmed (Xorg runs as root).
- The Hurd guest uses QEMU i386 emulation. XFCE core components installed from the August 2025 Debian Ports snapshot; xfdesktop4 omitted due to version conflicts.
- Experimental package, not an official Debian archive submission. Exhaustive GUI control testing, physical hardware qualification and independent security review remain outstanding.

The earlier engineering notes describe historical milestones.
