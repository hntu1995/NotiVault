"""Generate crisp Windows 11 MSIX PNG assets matching NotiVault's bell emblem."""

from pathlib import Path
import math
import struct
import zlib


def render_bell_asset(width: int, height: int, transparent_outside: bool = False) -> bytes:
    rows = bytearray()
    cx = width / 2.0
    cy = height / 2.0
    badge_half = min(width, height) * (0.44 if transparent_outside else 0.34)
    corner_r = badge_half * 0.42
    scale = badge_half / 14.0

    bg_r, bg_g, bg_b = 15, 23, 42  # #0F172A

    for y in range(height):
        rows.append(0)
        fy = y + 0.5
        for x in range(width):
            fx = x + 0.5

            # Signed distance to rounded-square Ocean Blue badge
            dx = abs(fx - cx) - (badge_half - corner_r)
            dy = abs(fy - cy) - (badge_half - corner_r)
            outside = math.hypot(max(dx, 0.0), max(dy, 0.0)) + min(max(dx, dy), 0.0) - corner_r

            if outside > 0.75:
                if transparent_outside:
                    rows.extend((0, 0, 0, 0))
                else:
                    rows.extend((bg_r, bg_g, bg_b, 255))
                continue

            badge_alpha = max(0.0, min(1.0, 1.0 - (outside + 0.25)))
            # Vertical gradient (#38BDF8 -> #0284C7)
            t = max(0.0, min(1.0, (fy - (cy - badge_half)) / max(2.0 * badge_half, 1.0)))
            r = 56.0 * (1.0 - t) + 2.0 * t
            g = 189.0 * (1.0 - t) + 132.0 * t
            b = 248.0 * (1.0 - t) + 199.0 * t

            # Normalized coordinates inside bell space (-14..14)
            nx = (fx - cx) / max(scale, 0.01)
            ny = (fy - cy) / max(scale, 0.01)

            in_dome = ((nx / 4.8) ** 2 + ((ny + 1.5) / 5.2) ** 2) <= 1.0 and ny <= 1.2
            in_skirt = -1.0 <= ny <= 4.3 and abs(nx) <= 4.8 + (ny + 1.0) * 0.42
            in_rim = 3.8 <= ny <= 5.8 and abs(nx) <= 7.6
            in_knob = (nx ** 2 + (ny + 6.4) ** 2) <= 1.35 ** 2
            in_clapper = (nx ** 2 + (ny - 7.3) ** 2) <= 1.85 ** 2

            if in_dome or in_skirt or in_rim or in_knob or in_clapper:
                r, g, b = 255.0, 255.0, 255.0

            if transparent_outside:
                rows.extend((round(r), round(g), round(b), round(badge_alpha * 255.0)))
            else:
                # Composite badge onto #0F172A background
                cr = round(bg_r * (1.0 - badge_alpha) + r * badge_alpha)
                cg = round(bg_g * (1.0 - badge_alpha) + g * badge_alpha)
                cb = round(bg_b * (1.0 - badge_alpha) + b * badge_alpha)
                rows.extend((cr, cg, cb, 255))

    return bytes(rows)


def write_png(path: Path, width: int, height: int, transparent_outside: bool = False) -> None:
    raw = render_bell_asset(width, height, transparent_outside=transparent_outside)

    def chunk(tag: bytes, data: bytes) -> bytes:
        crc = zlib.crc32(tag + data) & 0xFFFFFFFF
        return struct.pack(">I", len(data)) + tag + data + struct.pack(">I", crc)

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(raw, level=6)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")
    path.write_bytes(png)


def main() -> None:
    root = Path(__file__).resolve().parent.parent
    assets_dir = root / "msix" / "Assets"
    assets_dir.mkdir(parents=True, exist_ok=True)

    specs = {
        "StoreLogo.png": (50, 50, True),
        "Square44x44Logo.png": (44, 44, True),
        "Square71x71Logo.png": (71, 71, False),
        "Square150x150Logo.png": (150, 150, False),
        "Wide310x150Logo.png": (310, 150, False),
        "Square310x310Logo.png": (310, 310, False),
        "SplashScreen.png": (620, 300, False),
        "StoreListingIcon300.png": (300, 300, False),
    }
    for name, (w, h, transp) in specs.items():
        write_png(assets_dir / name, w, h, transparent_outside=transp)
    print(f"Generated {len(specs)} MSIX assets in {assets_dir}")


if __name__ == "__main__":
    main()
