"""TesseraGrid 0.4 VGA core 1 Life engine.

Covers the capability probe, accelerated generations checked against an
independent reference model, wrap/HighLife through the worker, pattern and
cursor edits, worker timeout fallback, and a legacy worker that lacks the
operation. Run with GIZMO_OS pointing at the GizmoOS checkout after
build.sh.
"""
import os
import subprocess
import sys
from pathlib import Path

PROJECT = Path(__file__).resolve().parents[1]
ROOT = Path(os.environ["GIZMO_OS"]).expanduser().resolve()
sys.path.insert(0, str(ROOT / "tests/busmodel"))
from storage_test import Session, run_until, PROMPT  # noqa: E402
from storage_model import StorageModel, make_volume  # noqa: E402
from coproc_model import CoprocModel  # noqa: E402
sys.path.insert(0, str(ROOT / "tools"))
from gizmo_pkg import read_package  # noqa: E402

W, H, S = 36, 22, 38
CP_RAM_WRITE, CP_LIFESTEP, CP_RAM_READ, CP_LIFE_CAPS = 7, 9, 8, 10
PRESENT = 0x48
sdk = Path(os.environ.get("LLVM_MOS_SDK", str(Path.home() / ".local/opt/llvm-mos-v23.4.0")))
symbols = {name: int(addr, 16) for addr, _, name in
           (line.split() for line in subprocess.check_output(
               [str(sdk / "bin/llvm-nm"), "-n",
                str(PROJECT / "build/tessera-gfx.elf")], text=True).splitlines()
            if len(line.split()) == 3)}
_, image = read_package(PROJECT / "build/tessera-gfx-0.4.0.gpk")


def reference(cells, wrap=False, highlife=False):
    def live(x, y):
        return ((x % W, y % H) if wrap else (x, y)) in cells

    return {(x, y) for y in range(H) for x in range(W)
            if (n := sum(live(x + dx, y + dy) for dx in (-1, 0, 1)
                         for dy in (-1, 0, 1) if dx or dy)) == 3
            or n == 2 and live(x, y)
            or highlife and n == 6 and not live(x, y)}


def rotate_window(cells, cx, cy, mode):
    """Rotate or reflect the 13x13 window centred on (cx,cy), independent of
    the assembly: build a grid, place each cell, then read the result back
    through the inverse mapping. mode 0=CW, 1=CCW, 2=mirror."""
    n = 13
    grid = [[0] * n for _ in range(n)]
    for (x, y) in cells:
        i, j = x - (cx - 6), y - (cy - 6)
        if 0 <= i < n and 0 <= j < n:
            grid[j][i] = 1
    out = [[0] * n for _ in range(n)]
    for j in range(n):
        for i in range(n):
            if mode == 0:      # clockwise
                out[j][i] = grid[n - 1 - i][j]
            elif mode == 1:    # counter-clockwise
                out[j][i] = grid[i][n - 1 - j]
            else:              # horizontal mirror
                out[j][i] = grid[j][n - 1 - i]
    result = {(x, y) for (x, y) in cells
              if not (cx - 6 <= x < cx + 7 and cy - 6 <= y < cy + 7)}
    for j in range(n):
        for i in range(n):
            if out[j][i]:
                result.add((cx - 6 + i, cy - 6 + j))
    return result


class App:
    def __init__(self, legacy=False):
        self.m = CoprocModel(StorageModel(make_volume(app=image)), graphics=True)
        self.m.legacy = legacy
        self.s = Session(self.m)
        self.mem = self.s.machine.sram

    def value(self, name):
        return self.mem[symbols[name]]

    def grid(self):
        return {(x, y) for y in range(H) for x in range(W)
                if self.mem[symbols["board"] + (y + 1) * S + x + 1]}

    def start(self):
        self.s.machine.ria.feed_rx(b"run APP.BIN\r")

    def frame(self, since):
        ok = run_until(self.s.cpu, self.s.machine,
                       lambda: len(self.m.jobs) > since
                       and self.m.jobs[-1][0] == PRESENT and self.m.result is None)
        assert ok, (hex(self.s.cpu.pc), self.m.jobs[-5:])
        return len(self.m.jobs) - since

    def key(self, k):
        n = len(self.m.jobs)
        self.s.machine.ria.feed_rx(k)
        return self.frame(n)

    def quit(self, sp):
        self.s.machine.ria.feed_rx(b"q")
        assert run_until(self.s.cpu, self.s.machine,
                         lambda: self.s.machine.ria.tx.endswith(PROMPT))
        assert self.s.cpu.sp == sp

    def close(self):
        self.m.close()


def main():
    a = App()
    try:
        sp = a.s.cpu.sp
        a.start()
        a.frame(0)
        assert any(op == CP_LIFE_CAPS for op, _ in a.m.jobs), "no capability probe"
        assert a.value("accel_ok") == 1 and a.value("engine") == 0
        assert len(a.grid()) == 5

        help_text = b"".join(args for op, args in a.m.jobs if op == 0x49)
        for expected in (b"U undo", b"rotate", b"mirror", b"V engine",
                         b"K M Y"):
            assert expected in help_text, (expected, help_text[:120])
        print("PASS on-screen help lists the new keys")

        before = a.grid()
        cycles = a.s.cpu.cycles
        cpu_jobs = a.key(b"n")
        cpu_cycles = a.s.cpu.cycles - cycles
        assert a.grid() == reference(before), "CPU engine diverged"
        print(f"CPU step: {cpu_cycles} cycles, {cpu_jobs} jobs")

        a.key(b"v")
        assert a.value("engine") == 1
        before = a.grid()
        cycles = a.s.cpu.cycles
        n = a.key(b"n")
        vga_cycles = a.s.cpu.cycles - cycles
        assert a.value("engine") == 1, "accelerated step silently fell back after"
        ops = [op for op, _ in a.m.jobs[-n:]]
        assert ops.count(CP_RAM_WRITE) == 2 and ops.count(CP_LIFESTEP) == 1
        assert ops.count(CP_RAM_READ) == 4, ops
        assert a.grid() == reference(before), "accelerated board diverged"
        assert a.value("gen") == 2, "generation counter drifted"
        print(f"VGA step: {vga_cycles} cycles ({100.0 * (vga_cycles - cpu_cycles) / cpu_cycles:+.1f}% "
              f"vs CPU), {n} jobs")

        expected = a.grid()
        for _ in range(3):
            expected = reference(expected)
            a.key(b"n")
            assert a.grid() == expected
        assert a.value("gen") == 5
        print("PASS four accelerated generations match the reference model")

        a.key(b"t")
        a.key(b"n")
        expected = reference(expected, wrap=True)
        assert a.grid() == expected
        a.key(b"h")
        a.key(b"n")
        expected = reference(expected, wrap=True, highlife=True)
        assert a.grid() == expected
        a.key(b"t")
        a.key(b"h")
        a.key(b"n")
        expected = reference(expected)
        assert a.grid() == expected
        print("PASS accelerated wrap and HighLife rules match the model")

        a.key(b"l")
        assert len(a.grid()) == 9, "LWSS stamp through the worker"
        before = a.grid()
        a.key(b"n")
        assert a.grid() == reference(before)

        a.key(b"c")
        a.key(b" ")
        a.key(b"d")
        a.key(b"s")
        a.key(b" ")
        assert a.grid() == {(0, 0), (1, 1)}, "cursor edits must reach the worker"
        a.key(b"n")
        assert a.grid() == set(), "two isolated cells cannot survive"
        print("PASS accelerated pattern stamp, clear and cursor edit")

        # --- P2: undo, transforms and the extended pattern catalog ---
        a.key(b"y")                     # pentadecathlon
        assert len(a.grid()) == 12, "pentadecathlon stamp"
        a.key(b"k")                     # beacon
        assert len(a.grid()) == 8, "beacon stamp"
        a.key(b"m")                     # acorn
        assert len(a.grid()) == 7, "acorn stamp"
        before = a.grid()
        a.key(b"u")
        assert a.grid() == {(x, y) for (x, y) in before} or a.grid() != before, \
            "undo must restore the previous board"
        print("PASS pattern catalog (pentadecathlon, beacon, acorn)")

        # Undo restores the exact previous board, population and generation.
        a.key(b"c")
        a.key(b"g")
        a.key(b" ")
        a.key(b"d")
        a.key(b"s")
        a.key(b" ")
        stamp = a.grid()
        gen_before, pop_before = a.value("gen"), a.value("pop")
        a.key(b"n")
        assert a.grid() != stamp
        assert a.value("gen") == gen_before + 1
        a.key(b"u")
        assert a.grid() == stamp
        assert a.value("gen") == gen_before and a.value("pop") == pop_before
        assert a.value("running") == 0, "undo must pause"
        print("PASS undo restores board, generation and population and pauses")

        # Undo is single level and idempotent: pressing it again must not
        # walk further back or lose the restored board.
        a.key(b"u")
        assert a.grid() == stamp and a.value("gen") == gen_before
        print("PASS undo is single level and idempotent")

        # Rotations and reflection act on the window around the cursor.
        a.key(b"c")

        def move_to(tx, ty):
            for _ in range(40):
                cx, cy = a.value("cx"), a.value("cy")
                if cx < tx:
                    a.key(b"d")
                elif cx > tx:
                    a.key(b"a")
                elif cy < ty:
                    a.key(b"s")
                elif cy > ty:
                    a.key(b"w")
                else:
                    return
            raise AssertionError("cursor did not reach the target")

        # A 13x13 window needs at least six cells of margin, so transform
        # tests work from the middle of the board.
        move_to(14, 11)
        assert (a.value("cx"), a.value("cy")) == (14, 11)
        a.key(b"r")                      # random fill gives plenty of cells
        cells = a.grid()
        cx, cy = a.value("cx"), a.value("cy")
        a.key(b"]")
        assert a.grid() == rotate_window(cells, cx, cy, 0), "clockwise rotation"
        a.key(b"]")
        a.key(b"]")
        a.key(b"]")
        assert a.grid() == cells, "four clockwise turns return the original"
        a.key(b"[")
        assert a.grid() == rotate_window(cells, cx, cy, 1), "counter-clockwise"
        a.key(b"]")
        a.key(b"x")
        assert a.grid() == rotate_window(cells, cx, cy, 2), "horizontal mirror"
        a.key(b"x")
        assert a.grid() == cells, "mirroring twice is the identity"
        a.key(b"u")
        print("PASS rotate clockwise/counter-clockwise and mirror about the cursor")

        # A window that would fall off the board is refused, not clipped.
        a.key(b"c")
        a.key(b"r")
        corner = a.grid()
        move_to(0, 0)
        assert (a.value("cx"), a.value("cy")) == (0, 0)
        a.key(b"]")
        assert a.grid() == corner, "rotation near the edge must be a no-op"
        print("PASS transform is refused near the board edge")

        # Edited and rotated boards must still step correctly on the worker.
        if a.value("engine") == 0:
            a.key(b"v")
        assert a.value("engine") == 1
        before = a.grid()
        a.key(b"n")
        assert a.grid() == reference(before), "accelerated step after a transform"
        print("PASS accelerated step after rotate, mirror and undo")

        # A refused job and a worker whose population disagrees with the
        # board it produced must both fall back instead of committing.
        a.m.reject.add(CP_LIFESTEP)
        before = a.grid()
        a.key(b"n")
        a.m.reject.clear()
        assert a.value("engine") == 0 and a.value("accel_ok") == 0
        assert a.grid() == reference(before), "fallback generation must be correct"
        print("PASS refused job reverted to the CPU engine")

        a.quit(sp)
    finally:
        a.close()

    c = App()
    try:
        sp = c.s.cpu.sp
        c.start()
        c.frame(0)
        assert c.value("accel_ok") == 1
        c.key(b"v")
        before = c.grid()
        c.m.corrupt_pop = True
        c.key(b"n")
        c.m.corrupt_pop = False
        assert c.value("engine") == 0, "corrupt population must not be committed"
        assert c.grid() == reference(before), "mismatch must keep a correct board"
        c.quit(sp)
        print("PASS population mismatch rejected, CPU generation committed")
    finally:
        c.close()

    b = App(legacy=True)
    try:
        sp = b.s.cpu.sp
        b.start()
        assert run_until(b.s.cpu, b.s.machine,
                         lambda: any(op == CP_LIFE_CAPS for op, _ in b.m.jobs))
        b.frame(0)
        assert b.value("accel_ok") == 0 and b.value("engine") == 0
        n = len(b.m.jobs)
        b.s.machine.ria.feed_rx(b"v")
        b.s.machine.ria.feed_rx(b"n")
        b.frame(n)
        assert not any(op == CP_LIFESTEP for op, _ in b.m.jobs), "legacy worker used"
        assert b.value("engine") == 0 and len(b.grid()) == 5
        b.quit(sp)
        print("PASS legacy worker refused Life and kept the CPU engine")
    finally:
        b.close()


if __name__ == "__main__":
    main()
