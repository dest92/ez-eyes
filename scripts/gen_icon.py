"""Deterministic generator for ezeyes app/tray icons (Python 3 stdlib only).

Renders the geometry defined in assets/icon.svg and assets/icon-paused.svg using
4x4 supersampled anti-aliasing into:
  - assets/icon-{16,20,24,32,48,64,256}.png
  - assets/icon-paused-32.png
  - assets/icon.ico (multi-size PNG-in-ICO: 16, 20, 24, 32, 48, 64, 256)
  - assets/icon-32.rgba & assets/icon-paused-32.rgba (raw RGBA for zero-dep embedding)
"""

import math
import struct
import zlib
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
ASSETS = ROOT / "assets"
SIZES = (16, 20, 24, 32, 48, 64, 256)
SUPERSAMPLE = 4

# Design-system palette (docs/design-system.md §2 & §9): no pure white/black/blue.
CHARCOAL = (0x1E, 0x1A, 0x16, 255)
SURFACE_RAISED = (0x2A, 0x24, 0x1E, 255)
CREAM = (0xE8, 0xDD, 0xD0, 255)
TAUPE = (0xB5, 0xA4, 0x92, 255)
AMBER = (0xD9, 0x9A, 0x4E, 255)
AMBER_WARM = (0xE5, 0xA9, 0x5C, 255)

# Shared geometry on a 256x256 canvas matching assets/icon.svg.
EYE_W = 94.0
EYE_H = 60.0
EYE_R = (EYE_W * EYE_W + EYE_H * EYE_H) / (2.0 * EYE_H)  # 103.6333...
EYE_DY = EYE_R - EYE_H  # 43.6333...

PAUSED_W = 84.0
PAUSED_H = 52.0
PAUSED_R = (PAUSED_W * PAUSED_W + PAUSED_H * PAUSED_H) / (2.0 * PAUSED_H)
PAUSED_DY = PAUSED_R - PAUSED_H


def sd_rounded_box(px: float, py: float, half: float, radius: float) -> float:
    qx = abs(px) - (half - radius)
    qy = abs(py) - (half - radius)
    outside = math.hypot(max(qx, 0.0), max(qy, 0.0))
    inside = min(max(qx, qy), 0.0)
    return outside + inside - radius


def sd_eye(px: float, py: float, dy: float, r: float) -> float:
    # Intersection of upper-lid circle (center y = +dy) and lower-lid circle (y = -dy).
    d1 = math.hypot(px, py - dy) - r
    d2 = math.hypot(px, py + dy) - r
    return max(d1, d2)


def sd_segment(px: float, py: float, ax: float, ay: float, bx: float, by: float) -> float:
    pax, pay = px - ax, py - ay
    bax, bay = bx - ax, by - ay
    h = max(0.0, min(1.0, (pax * bax + pay * bay) / (bax * bax + bay * bay)))
    return math.hypot(pax - bax * h, pay - bay * h)


def over(dst: tuple[float, float, float, float], src: tuple[int, int, int, int]) -> tuple[float, float, float, float]:
    sa = src[3] / 255.0
    if sa <= 0.0:
        return dst
    dr, dg, db, da = dst
    oa = sa + da * (1.0 - sa)
    if oa <= 0.0:
        return (0.0, 0.0, 0.0, 0.0)
    r = (src[0] * sa + dr * da * (1.0 - sa)) / oa
    g = (src[1] * sa + dg * da * (1.0 - sa)) / oa
    b = (src[2] * sa + db * da * (1.0 - sa)) / oa
    return (r, g, b, oa)


def sample_active(x: float, y: float) -> tuple[float, float, float, float]:
    px, py = x - 128.0, y - 128.0
    c = (0.0, 0.0, 0.0, 0.0)

    # Rounded-square badge (fill #1E1A16, rim #B5A492 stroke 10).
    d_badge = sd_rounded_box(px, py, 114.0, 56.0)
    if d_badge <= 5.0:
        c = over(c, TAUPE if d_badge >= -5.0 else CHARCOAL)

    # Almond eye interior.
    d_eye = sd_eye(px, py, EYE_DY, EYE_R)
    if d_eye <= 0.0:
        c = over(c, SURFACE_RAISED)
        # Setting sun centered at (128, 130), radius 46.
        if math.hypot(px, py - 2.0) <= 46.0:
            c = over(c, AMBER_WARM)
        # Calm horizon below y = 144.
        if y >= 144.0:
            c = over(c, CHARCOAL)
        # Warm amber reflection pill under the horizon.
        if sd_segment(x, y, 97.0, 165.0, 159.0, 165.0) <= 5.0:
            c = over(c, AMBER)
        # Crisp warm-cream horizon bar.
        if sd_segment(x, y, 56.5, 144.5, 199.5, 144.5) <= 4.5:
            c = over(c, CREAM)

    # Bold eye outline (stroke 14 centered on eye boundary).
    if abs(d_eye) <= 7.0:
        c = over(c, CREAM)

    return c


def sample_paused(x: float, y: float) -> tuple[float, float, float, float]:
    px, py = x - 128.0, y - 128.0
    c = (0.0, 0.0, 0.0, 0.0)

    # Hollow outlined badge with non-clipping charcoal contrast halo.
    d_badge = abs(sd_rounded_box(px, py, 106.0, 52.0))
    if d_badge <= 12.0:
        c = over(c, CHARCOAL)
    if d_badge <= 7.0:
        c = over(c, TAUPE)

    # Hollow outlined eye with charcoal halo (zero amber fill).
    d_eye = abs(sd_eye(px, py, PAUSED_DY, PAUSED_R))
    if d_eye <= 11.0:
        c = over(c, CHARCOAL)
    if d_eye <= 6.0:
        c = over(c, TAUPE)

    # 45-degree diagonal slash with dark halo.
    d_slash = sd_segment(x, y, 54.0, 202.0, 202.0, 54.0)
    if d_slash <= 17.0:
        c = over(c, CHARCOAL)
    if d_slash <= 9.0:
        c = over(c, TAUPE)

    return c


def render(size: int, paused: bool) -> bytes:
    sampler = sample_paused if paused else sample_active
    scale = 256.0 / size
    ss = SUPERSAMPLE
    inv_n = 1.0 / (ss * ss)
    out = bytearray(size * size * 4)
    idx = 0
    for py in range(size):
        for px in range(size):
            ar = ag = ab = aa = 0.0
            for sy in range(ss):
                for sx in range(ss):
                    x = (px + (sx + 0.5) / ss) * scale
                    y = (py + (sy + 0.5) / ss) * scale
                    r, g, b, a = sampler(x, y)
                    ar += r * a
                    ag += g * a
                    ab += b * a
                    aa += a
            aa *= inv_n
            if aa > 0.0:
                out[idx] = max(0, min(255, round((ar * inv_n) / aa)))
                out[idx + 1] = max(0, min(255, round((ag * inv_n) / aa)))
                out[idx + 2] = max(0, min(255, round((ab * inv_n) / aa)))
                out[idx + 3] = max(0, min(255, round(aa * 255.0)))
            idx += 4
    return bytes(out)


def png_chunk(chunk_type: bytes, data: bytes) -> bytes:
    crc = zlib.crc32(chunk_type + data) & 0xFFFFFFFF
    return struct.pack(">I", len(data)) + chunk_type + data + struct.pack(">I", crc)


def encode_png(size: int, rgba: bytes) -> bytes:
    ihdr = struct.pack(">IIBBBBB", size, size, 8, 6, 0, 0, 0)
    raw = bytearray()
    stride = size * 4
    for y in range(size):
        raw.append(0)  # Filter type: None
        raw.extend(rgba[y * stride : (y + 1) * stride])
    idat = zlib.compress(bytes(raw), level=9)
    return b"\x89PNG\r\n\x1a\n" + png_chunk(b"IHDR", ihdr) + png_chunk(b"IDAT", idat) + png_chunk(b"IEND", b"")


def encode_ico(entries: list[tuple[int, bytes]]) -> bytes:
    header = struct.pack("<HHH", 0, 1, len(entries))
    offset = 6 + 16 * len(entries)
    dir_entries = bytearray()
    payload = bytearray()
    for size, png_data in entries:
        dim = 0 if size >= 256 else size
        dir_entries.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png_data), offset))
        payload.extend(png_data)
        offset += len(png_data)
    return header + bytes(dir_entries) + bytes(payload)


def main() -> None:
    ASSETS.mkdir(parents=True, exist_ok=True)
    ico_entries: list[tuple[int, bytes]] = []
    for size in SIZES:
        rgba = render(size, paused=False)
        png = encode_png(size, rgba)
        (ASSETS / f"icon-{size}.png").write_bytes(png)
        ico_entries.append((size, png))
        if size == 32:
            (ASSETS / "icon-32.rgba").write_bytes(rgba)

    paused_rgba = render(32, paused=True)
    (ASSETS / "icon-paused-32.png").write_bytes(encode_png(32, paused_rgba))
    (ASSETS / "icon-paused-32.rgba").write_bytes(paused_rgba)

    (ASSETS / "icon.ico").write_bytes(encode_ico(ico_entries))
    print(f"Generated {len(SIZES)} PNGs, icon-paused-32.png, 2 raw RGBA files, and icon.ico in {ASSETS}")


if __name__ == "__main__":
    main()
