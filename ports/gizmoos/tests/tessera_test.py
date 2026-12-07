"""Exercise the native binary through the real FAT loader and compare Life rules."""
from pathlib import Path
import os, sys, subprocess, random
PROJECT=Path(__file__).resolve().parents[1]
ROOT=Path(os.environ["GIZMO_OS"]).expanduser().resolve()
sys.path.insert(0,str(ROOT/"tests/busmodel"))
from storage_test import Session, run_until, PROMPT
from storage_model import StorageModel, make_volume
sys.path.insert(0, str(ROOT / "tools"))
from gizmo_pkg import read_package
W,H,S=36,22,38
sdk=Path(os.environ.get("LLVM_MOS_SDK", str(Path.home()/".local/opt/llvm-mos-v23.4.0")))
symbols={name:int(addr,16) for addr,_,name in
         (line.split() for line in subprocess.check_output([str(sdk/"bin/llvm-nm"),"-n",str(PROJECT/"build/tessera.elf")],text=True).splitlines() if len(line.split())==3)}
_, image = read_package(PROJECT / "build/tessera-0.2.0.gpk")
storage = StorageModel(make_volume(app=image))
footer=b"RAM only.                 \r\n"

def reference(cells, wrap=False, highlife=False):
    def live(x,y):
        if wrap: return int((x%W,y%H) in cells)
        return int((x,y) in cells)
    result=set()
    for y in range(H):
        for x in range(W):
            n=sum(live(x+dx,y+dy) for dx in (-1,0,1) for dy in (-1,0,1) if dx or dy)
            if n==3 or (n==2 and live(x,y)) or (highlife and n==6 and not live(x,y)):
                result.add((x,y))
    return result

try:
    s=Session(storage); sp=s.cpu.sp; mem=s.machine.sram; base=symbols["board"]
    def wait_frame(start):
        assert run_until(s.cpu,s.machine,lambda:len(s.machine.ria.tx)>start and s.machine.ria.tx.endswith(footer)),bytes(s.machine.ria.tx[start:])[-300:]
        return bytes(s.machine.ria.tx[start:])
    def key(k):
        start=len(s.machine.ria.tx); s.machine.ria.feed_rx(k)
        return wait_frame(start)
    def grid():
        return {(x,y) for y in range(H) for x in range(W) if mem[base+(y+1)*S+x+1]}
    def inject(cells):
        for y in range(H):
            for x in range(W):
                mem[base+(y+1)*S+x+1]=int((x,y) in cells)
    def value(name):
        return mem[symbols[name]]
    def check_steps(n,wrap=False,highlife=False):
        expect=grid()
        for i in range(n):
            expect=reference(expect,wrap,highlife)
            out=key(b"n")
            assert grid()==expect,(i,len(grid()),len(expect),grid()^expect)
            assert f"Population {len(expect):05}".encode() in out
    out=key(b"run APP.BIN\r")
    assert b"TesseraGrid 0.2" in out and b"Generation 00000" in out and b"Population 00005" in out
    assert len(grid())==5
    orig=grid(); check_steps(4)
    assert grid()=={(x+1,y+1) for x,y in orig}
    print("PASS native glider moves after four generations")
    key(b"b"); assert len(grid())==3; orig=grid(); check_steps(2); assert grid()==orig
    key(b"o"); assert len(grid())==48; orig=grid(); check_steps(3); assert grid()==orig
    key(b"l"); assert len(grid())==9; check_steps(4)
    print("PASS blinker, pulsar, spaceship patterns")
    key(b"c"); assert not grid()
    key(b"a"); key(b"w"); assert value("cx")==0 and value("cy")==0
    key(b" "); assert grid()=={(0,0)}
    key(b"d"); key(b"s"); key(b" "); assert grid()=={(0,0),(1,1)}
    key(b" "); assert grid()=={(0,0)}
    key(b"c"); key(b"r"); assert 100<len(grid())<300
    check_steps(3)
    print("PASS cursor editing, clear, pseudorandom fill, population")
    # Exercise all edges and corners and changing the boundary mode.
    edge={(W-1,H-1),(0,H-1),(W-1,0),(W-2,H-1),(0,1),(1,1)}
    inject(edge); check_steps(1)
    key(b"t"); inject(edge); check_steps(3,True)
    key(b"h"); inject({(x,y) for y in range(3) for x in range(3)}-{(1,1),(0,0),(2,2)})
    check_steps(1,True,True); assert (1,1) in grid()
    key(b"t"); key(b"h")
    rng=random.Random(6502)
    inject({(x,y) for y in range(H) for x in range(W) if rng.randrange(4)==0})
    check_steps(5)
    print("PASS fixed/wrap edges, HighLife B36/S23, seeded reference simulation")
    key(b"g"); key(b"+"); key(b"+"); assert value("speed")==2
    key(b"p"); assert value("running")==1
    start=len(s.machine.ria.tx); out=wait_frame(start)
    assert b"Generation 00001" in out
    key(b"p"); assert value("running")==0
    key(b"-"); assert value("speed")==1
    s.machine.ria.feed_rx(b"\x1b")
    assert run_until(s.cpu,s.machine,lambda:s.machine.ria.tx.endswith(PROMPT))
    assert s.cpu.sp==sp
    s.command(b"version\r",b"GizmoOS 0.1.0-dev / ABI 1.0\r\n")
    print("PASS continuous run, pause, relative speeds and shell return")
finally: storage.close()
