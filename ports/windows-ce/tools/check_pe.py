"""Check the target metadata of a candidate Windows CE 2.0 SH3 executable."""
import struct
import sys
from pathlib import Path

def main():
    if len(sys.argv) != 2:
        raise SystemExit("usage: python check_pe.py TesseraGrid.exe")
    data = Path(sys.argv[1]).read_bytes()
    try:
        assert data[:2] == b"MZ", "not an MZ executable"
        off = struct.unpack_from("<I", data, 0x3c)[0]
        assert data[off:off+4] == b"PE\0\0", "not PE"
        machine = struct.unpack_from("<H", data, off+4)[0]
        opt = off+24
        magic = struct.unpack_from("<H", data, opt)[0]
        version = struct.unpack_from("<HH", data, opt+48)
        subsystem = struct.unpack_from("<H", data, opt+68)[0]
        assert machine == 0x1a2, f"not SH3: {machine:#x}"
        assert magic == 0x10b, "not PE32"
        assert version == (2, 0), f"not CE 2.0: {version}"
        assert subsystem == 9, f"not Windows CE GUI: {subsystem}"
    except (AssertionError, struct.error) as error:
        raise SystemExit(f"PE check failed: {error}")
    print("SH3 PE32, Windows CE GUI subsystem 2.0; runtime compatibility still unverified")

if __name__ == "__main__":
    main()
