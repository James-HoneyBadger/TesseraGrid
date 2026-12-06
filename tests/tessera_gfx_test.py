"""Native 65C02 graphical Life through actual FAT and C graphics service."""
from pathlib import Path
import ctypes as c, os, subprocess, sys
PROJECT=Path(__file__).resolve().parents[1]
ROOT=Path(os.environ["GIZMO_OS"]).expanduser().resolve()
sys.path.insert(0,str(ROOT/"tests/busmodel"))
from storage_test import Session, run_until, PROMPT
from storage_model import StorageModel, make_volume
from coproc_model import CoprocModel
sys.path.insert(0,str(ROOT/"tools"))
from gizmo_pkg import read_package
W,H,S=36,22,38
sdk=Path(os.environ.get("LLVM_MOS_SDK",str(Path.home()/".local/opt/llvm-mos-v23.4.0")))
symbols={name:int(addr,16) for addr,_,name in
    (line.split() for line in subprocess.check_output([str(sdk/"bin/llvm-nm"),"-n",str(PROJECT/"build/tessera-gfx.elf")],text=True).splitlines() if len(line.split())==3)}
_,image=read_package(PROJECT/"build/tessera-gfx-0.4.0.gpk")
def reference(cells,wrap=False,highlife=False):
    def live(x,y):
        return ((x%W,y%H) if wrap else (x,y)) in cells
    return {(x,y) for y in range(H) for x in range(W)
            if (n:=sum(live(x+dx,y+dy) for dx in (-1,0,1) for dy in (-1,0,1) if dx or dy))==3
            or n==2 and live(x,y) or highlife and n==6 and not live(x,y)}
for graphics in (False,True):
    m=CoprocModel(StorageModel(make_volume(app=image)),graphics=graphics)
    try:
        s=Session(m);sp=s.cpu.sp;mem=s.machine.sram
        start=len(s.machine.ria.tx)
        s.machine.ria.feed_rx(b"run APP.BIN\r")
        if graphics:
            def value(name):return mem[symbols[name]]
            def grid():return {(x,y) for y in range(H) for x in range(W) if mem[symbols["board"]+(y+1)*S+x+1]}
            def pixel(x,y):
                v=c.cast(m.gfx,c.POINTER(c.c_uint8))[38432+y*160+x//2]
                return v>>4 if x&1 else v&15
            def frame(n):
                assert run_until(s.cpu,s.machine,lambda:len(m.jobs)>n and m.jobs[-1][0]==0x48 and m.result is None), (s.cpu.pc,m.jobs[-3:])
                cells=grid()
                for y in range(H):
                    for x in range(W):
                        cursor=not value("running") and (x,y)==(value("cx"),value("cy"))
                        expected=(15 if (x,y) in cells else 14) if cursor else (10 if (x,y) in cells else 1)
                        assert pixel(16+x*8,32+y*8)==expected,(x,y,expected,pixel(16+x*8,32+y*8))
                assert m.jobs[-2][0]==0x49
                assert f"Pop {len(cells):05}".encode() in m.jobs[-2][1]
                return len(m.jobs)-n
            def key(k):
                n=len(m.jobs);s.machine.ria.feed_rx(k);return frame(n)
            frame(0);orig=grid();assert len(orig)==5
            for i in range(4):
                expect=reference(grid());assert key(b"n")<30;assert grid()==expect
            assert grid()=={(x+1,y+1) for x,y in orig}
            key(b"b");orig=grid();key(b"n");key(b"n");assert grid()==orig
            key(b"o");assert len(grid())==48
            key(b"l");assert len(grid())==9
            key(b"c");key(b" ");assert grid()=={(0,0)}
            key(b"d");key(b"s");key(b" ");assert grid()=={(0,0),(1,1)}
            key(b"t");key(b"h");expect=reference(grid(),True,True);key(b"n");assert grid()==expect
            key(b"r");assert 100<len(grid())<300
            key(b"+");key(b"p");assert value("running")==1
            frame(len(m.jobs));key(b"p");assert value("running")==0
            print("PASS graphical board, dirty updates, counters, patterns, rules, cursor, play/pause")
            s.machine.ria.feed_rx(b"q")
        assert run_until(s.cpu,s.machine,lambda:len(s.machine.ria.tx)>start and s.machine.ria.tx.endswith(PROMPT))
        assert s.cpu.sp==sp
        assert (b"graphics closed" if graphics else b"Graphics unavailable") in s.machine.ria.tx[start:]
        print("PASS", "graphics exit and stack" if graphics else "unsupported VGA fallback")
    finally:m.close()
