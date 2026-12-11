"""Generate clean Windows 11 MSIX PNG assets using only the Python standard library."""

from pathlib import Path
import struct
import zlib


def write_png(path: Path, width: int, height: int) -> None:
    rows = bytearray()
    cx = width / 2.0
    cy = height / 2.0
    radius = min(width, height) * 0.28

    for y in range(height):
        rows.append(0)  # PNG filter type 0
        for x in range(width):
            fx = x + 0.5
            fy = y + 0.5

            # Background #202020 with subtle blue badge center
            dx = (fx - cx) / max(radius, 1.0)
            dy = (fy - cy) / max(radius, 1.0)
            dist2 = dx * dx + dy * dy

            if dist2 <= 1.0:
                # Windows 11 accent blue circle (#0078D4) with white bell dot
                bell_dist = ((fx - cx) / max(radius * 0.45, 1.0)) ** 2 + (
                    (fy - cy) / max(radius * 0.45, 1.0)
                ) ** 2
                if bell_dist <= 1.0:
                    r, g, b, a = 255, 255, 255, 255
                else:
                    r, g, b, a = 0, 120, 212, 255
            else:
                r, g, b, a = 32, 32, 32, 255

            rows.extend((r, g, b, a))

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(rows), level=6)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")
    path.write_bytes(png)


def main() -> None:
    assets_dir = Path(__file__).resolve().parent.parent / "msix" / "Assets"
    assets_dir.mkdir(parents=True, exist_ok=True)

    specs = {
        "StoreLogo.png": (50, 50),
        "Square44x44Logo.png": (44, 44),
        "Square71x71Logo.png": (71, 71),
        "Square150x150Logo.png": (150, 150),
        "Wide310x150Logo.png": (310, 150),
        "Square310x310Logo.png": (310, 310),
        "SplashScreen.png": (620, 300),
    }
    for name, (w, h) in specs.items():
        write_png(assets_dir / name, w, h)
    print(f"Generated {len(specs)} MSIX assets in {assets_dir}")


if __name__ == "__main__":
    main()
