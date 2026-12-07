# Compatibility matrix

| Target | Native build | CLI | GUI | Package |
|---|---|---|---|---|
| Debian GNU/Hurd i386 | Passed (Rust 1.85.0) | Passed | X11, 0.3.1 accepted under XFCE | 0.3.1 candidate staged, 0.3.0 installed |

## 0.3.0 validation — December 6, 2026

- Native GNU/Hurd build, 23 library and 8 CLI tests passed with the x11 feature.
- CLI smoke: glider generation 10, population 5; seeded fixed-boundary run generation 3, population 45; RLE round trip passed.
- Fresh release package built from source revision c16870d, with subsequent release documentation changes only. Package inputs are unchanged.
- SHA-256: `c152b35c6d490f0fb312a3b9598988ee0870a479b87814ae78ed832f376db2b1`.
- Installed as an upgrade from 0.2.0; installed CLI verified under a regular user. Debian package audit reported no issues.
- Maintainer accepted the running 0.3.0 GUI. Native Xorg, XFCE session manager and xfwm4, and tessera-x11 running as a regular user were independently confirmed (Xorg runs as root).
- The Hurd guest uses QEMU i386 emulation. XFCE core components installed from the August 2025 Debian Ports snapshot; xfdesktop4 omitted due to version conflicts.
- Experimental package, not an official Debian archive submission. Exhaustive GUI control testing, physical hardware qualification and independent security review remain outstanding.

## 0.3.1 — December 6, 2026 (accepted)

Focused change: eliminate the visible per-frame blinking by rendering every frame into an offscreen Xlib pixmap at the window depth and presenting it with a single `XCopyArea`. No core, CLI or file-format changes.

- Source: branch `development/0.3.1`, commit `76651dc` ("Render X11 frames through an offscreen pixmap backbuffer").
- `hurd-native/src/bin/tessera-x11.rs` allocates a backbuffer pixmap at the window depth (`XDefaultDepth`), draws background, labels, batched cells and cursor into it, then presents with `XCopyArea`; the visible window is no longer cleared mid-frame. `XSetGraphicsExposures` is disabled.
- The pixmap is reallocated only on real size changes and freed on every exit path. Allocation is bounded to a 4096 px edge and an installed `XSetErrorHandler` records X errors so a failed allocation falls back to direct drawing instead of aborting; small windows are clamped to 1 px.
- Simulation ticks are unchanged: monotonic `Instant`, one step per elapsed delay, no catch-up burst. No external Rust crates.

Native Hurd validation (guest `root@127.0.0.1:2222`, rustc 1.85.0, `i686-unknown-hurd-gnu`, isolated workspace `/root/hb-dev/031-candidate.*`):

- `cargo test --locked --offline --features x11`: 38 passed (23 library, 7 X11 frontend, 8 CLI), 0 failed.
- `cargo build --locked --offline --features x11 --bins`: both binaries are `ELF 32-bit LSB pie executable, Intel i386, ... for GNU/Hurd 0.0.0`; `tessera-x11` resolves the new Xlib entry points from `/lib/i386-gnu/libX11.so.6`.
- CLI smoke: glider `generation=10 population=5`; seeded fixed-boundary run `generation=3 population=45`; RLE round trip `x = 3, y = 3, rule = B3/S23` then `bo$2bo$3o!`.
- No-display run exits cleanly with `No X11 display; start X first and set DISPLAY` (status 1).
- Fresh .deb built with `packaging/hurd/build-deb.sh`: `tesseragrid-hurd_0.3.1_hurd-i386.deb`, SHA-256 `cf3c04912a87ccac7e16fd1d8a8ce26d2f168238543a982cb3cb4645ef64b3bd`; depends `libc0.3 (>= 2.41), libgcc-s1 (>= 4.2), libx11-6`. The installed 0.3.0 package and the owner's XFCE session were left untouched.
- Host (macOS, Rust 1.85.0): 31 core/CLI tests pass without x11; the x11 frontend type-checks clean with `cargo +1.85.0 check --features x11 --bin tessera-x11 --tests`; clippy is clean with `--features x11 --all-targets`.

Before owner acceptance, actual rendering on the running XFCE session had not yet been verified. The flicker fix is a candidate until the owner visually accepts it. No claim of flicker-free rendering is made before that. A non-intrusive headless GUI smoke test was not possible on this guest (`Xvfb`/`Xnest`/nested servers are absent, and installing system packages is out of scope), so the rendering path was exercised up to build, ELF/symbol resolution and the no-display failure path only.

### Owner acceptance

The owner launched the candidate as the regular `demo` user on the running XFCE session (`DISPLAY=:0`) and accepted it on 2026-12-06: "good enough, given reality of my physical setup". The backbuffer fix is accepted; residual animation smoothness is attributed to the QEMU-emulated display rather than the rendering path. The running test instance used the staged binary `/home/demo/tessera-x11-031` (release build, SHA-256 `3ddc9a0a796199dcabe0e3d35654d98e9f1bc87deefecb857f7d9d00fbe5c5bd`) and stayed alive with a clean log. At the time of acceptance, no install, tag or publication had been performed.

### Owner GUI checklist (0.3.1 acceptance)

Launch the candidate as the regular `demo` user in the running XFCE session without installing (0.3.0 stays in place). The built binary lives in the root-owned workspace; copy it somewhere `demo` can read, then run:

```sh
# as demo, in an XFCE terminal
DISPLAY=:0 /path/to/tessera-x11
```

Check: play/pause smoothness with no blinking per movement, single step, speed up/down, zoom, resize, maximize/restore, obscure/re-expose, mouse draw/erase, keyboard cursor and cell toggle, load/save no-overwrite, close/reopen. Record CPU/memory (for example `ps`) while animating.

The 0.3.1 gate is accepted (see Owner acceptance above). The maintainer authorized release of qualified versions on December 6, 2026. The 0.4.0 candidate remains separately gated.

The earlier engineering notes describe historical milestones.
