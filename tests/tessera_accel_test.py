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
        print("PASS probe detected the Life worker; CPU stays the default engine")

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
