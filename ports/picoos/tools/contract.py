"""Apply the published v2 MAPP contract to the SDK-packed artifact."""
import pathlib
import struct
import sys
p = pathlib.Path(sys.argv[1])
b = bytearray(p.read_bytes())
magic, version, kind, header, image, bss, entry, relocs = struct.unpack_from("<4sHHIIIII", b)
assert (magic, version, kind, header) == (b"MAPP", 2, 1, 128)
assert 0 < image and image + bss <= 16384 and entry < image and entry % 2 == 0
assert len(b) == header + 4 * relocs + image
assert all(v == 0 for v in b[84:128])
for i in range(relocs):
    offset, = struct.unpack_from("<I", b, header + i * 4)
    assert offset % 4 == 0 and offset + 4 <= image
    target, = struct.unpack_from("<I", b, header + relocs * 4 + offset)
    assert target < image + bss
# ABI 2, firmware 3.x inclusive/exclusive, Thumb, DISPLAY|KEYS|TIMER|GFX|YIELD.
struct.pack_into("<I6BHIII", b, 60, 2, 3, 0, 0, 4, 0, 0, 1, 0xB5, 16384, 0)
p.write_bytes(b)
print(f"Contract: ABI 2, Pico/OS 3.x, {image+bss}/16384 arena bytes, {relocs} verified relocations")
