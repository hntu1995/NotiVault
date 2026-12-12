"""Convert P6 binary PPM screenshots into PNG files using Python stdlib only."""

from pathlib import Path
import struct
import sys
import zlib


def ppm_to_png(ppm_path: Path, png_path: Path) -> None:
    data = ppm_path.read_bytes()
    if not data.startswith(b"P6"):
        raise ValueError(f"Unsupported PPM format in {ppm_path}")

    # Parse P6 header: P6 <width> <height> <maxval>\n<rgb bytes>
    idx = 2
    tokens = []
    while len(tokens) < 3:
        while idx < len(data) and data[idx] in b" \t\r\n":
            idx += 1
        if data[idx : idx + 1] == b"#":
            while idx < len(data) and data[idx : idx + 1] != b"\n":
                idx += 1
            continue
        start = idx
        while idx < len(data) and data[idx] not in b" \t\r\n":
            idx += 1
        tokens.append(int(data[start:idx].decode("ascii")))
    idx += 1  # single whitespace byte after maxval

    width, height, _maxval = tokens
    rgb = data[idx : idx + width * height * 3]
    stride = width * 3
    raw_rows = bytearray()
    for y in range(height):
        raw_rows.append(0)  # filter type 0
        raw_rows.extend(rgb[y * stride : (y + 1) * stride])

    def chunk(tag: bytes, payload: bytes) -> bytes:
        crc = zlib.crc32(tag + payload) & 0xFFFFFFFF
        return struct.pack(">I", len(payload)) + tag + payload + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 2, 0, 0, 0)
    idat = zlib.compress(bytes(raw_rows), level=6)
    png_bytes = (
        b"\x89PNG\r\n\x1a\n"
        + chunk(b"IHDR", ihdr)
        + chunk(b"IDAT", idat)
        + chunk(b"IEND", b"")
    )
    png_path.parent.mkdir(parents=True, exist_ok=True)
    png_path.write_bytes(png_bytes)


def main() -> None:
    if len(sys.argv) != 3:
        raise SystemExit("Usage: convert-ppm-to-png.py <src_ppm_dir> <dst_png_dir>")
    src_dir = Path(sys.argv[1])
    dst_dir = Path(sys.argv[2])
    converted = 0
    for ppm in sorted(src_dir.glob("*.ppm")):
        out = dst_dir / f"{ppm.stem}.png"
        ppm_to_png(ppm, out)
        print(f"Converted {ppm.name} -> {out} ({out.stat().st_size} bytes)")
        converted += 1
    if converted == 0:
        raise SystemExit(f"No .ppm files found in {src_dir}")


if __name__ == "__main__":
    main()
