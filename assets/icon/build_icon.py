"""Build the SnaprKaps Direction A2 icon ("Crop marks, softened"):
- assets/icon/snaprkaps.svg        (canonical 256x256 vector source)
- assets/icon/snaprkaps.ico        (16, 20, 24, 32, 40, 48, 64, 256 px)
- assets/icon/snaprkaps-about.png  (64x64 RGBA PNG for the in-app About page)

Also enforces a WCAG 2.1 contrast gate: >= 60% of opaque pixels (alpha >= 128) at EVERY size
must achieve contrast >= 3.0:1 against both Windows 11 dark (#1C1C1C) and light (#F3F3F3)
taskbars. Run: python assets/icon/build_icon.py
"""
from __future__ import annotations

import io
import struct
import sys
from pathlib import Path

from PIL import Image, ImageDraw

HERE = Path(__file__).resolve().parent

SIZES = (16, 20, 24, 32, 40, 48, 64, 256)
PIXEL_SIZES = (16, 20, 24, 32)

# A2 cobalt blue tile (#4576EB -> #3462D5 around #3B6BE0) passes >= 3.0:1 on BOTH dark and light
# Windows 11 taskbars while avoiding banned Windows #0078D4 and #4CC2FF.
TOP_RGB = (0x45, 0x76, 0xEB)
MID_HEX = "#3B6BE0"
BOT_RGB = (0x34, 0x62, 0xD5)
INNER_RGB = (0x29, 0x4F, 0xB3, 255)
INNER_HEX = "#294FB3"
MARK_RGB = (0xFA, 0xF8, 0xF4, 255)
MARK_HEX = "#FAF8F4"

TASKBAR_DARK = (0x1C, 0x1C, 0x1C)
TASKBAR_LIGHT = (0xF3, 0xF3, 0xF3)
MIN_CONTRAST = 3.0
MIN_PASS_RATIO = 0.60


def srgb_channel_to_linear(c: float) -> float:
    return c / 12.92 if c <= 0.04045 else ((c + 0.055) / 1.055) ** 2.4


def relative_luminance(rgb: tuple[int, int, int]) -> float:
    r, g, b = (srgb_channel_to_linear(v / 255.0) for v in rgb)
    return 0.2126 * r + 0.7152 * g + 0.0722 * b


def contrast_ratio(a: tuple[int, int, int], b: tuple[int, int, int]) -> float:
    la = relative_luminance(a)
    lb = relative_luminance(b)
    hi, lo = max(la, lb), min(la, lb)
    return (hi + 0.05) / (lo + 0.05)


def composite_over(fg: tuple[int, int, int, int], bg: tuple[int, int, int]) -> tuple[int, int, int]:
    a = fg[3] / 255.0
    return tuple(round(fg[i] * a + bg[i] * (1.0 - a)) for i in range(3))  # type: ignore[return-value]


def make_gradient_tile(size: int, radius: int) -> Image.Image:
    """Rounded-square tile with subtle vertical cobalt shading."""
    grad = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = grad.load()
    assert px is not None
    denom = max(1, size - 1)
    for y in range(size):
        t = y / denom
        rgb = tuple(round(TOP_RGB[i] * (1.0 - t) + BOT_RGB[i] * t) for i in range(3))
        for x in range(size):
            px[x, y] = (*rgb, 255)

    mask = Image.new("L", (size, size), 0)
    ImageDraw.Draw(mask).rounded_rectangle((0, 0, size - 1, size - 1), radius=radius, fill=255)
    out = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    out.paste(grad, (0, 0), mask)
    return out


def draw_thick_segment(draw: ImageDraw.ImageDraw, p0: tuple[int, int], p1: tuple[int, int], width: int, fill: tuple[int, int, int, int]) -> None:
    r = width / 2.0
    draw.line((p0, p1), fill=fill, width=width)
    for cx, cy in (p0, p1):
        draw.ellipse((cx - r, cy - r, cx + r, cy + r), fill=fill)


def render_vector_size(size: int) -> Image.Image:
    """Supersampled (4x) A2 icon for 40, 48, 64, 256 px."""
    ss = size * 4
    s = ss / 256.0
    img = make_gradient_tile(ss, round(54 * s))
    draw = ImageDraw.Draw(img)

    # Subtle inner focal square (keeps >= 60% of tile in primary cobalt blue).
    inner_m = round(84 * s)
    draw.rounded_rectangle(
        (inner_m, inner_m, ss - 1 - inner_m, ss - 1 - inner_m),
        radius=round(16 * s),
        fill=INNER_RGB,
    )

    # Four crisp L-shaped crop marks in #FAF8F4.
    m = round(46 * s)
    arm = round(44 * s)
    w = max(4, round(18 * s))
    corners = (
        ((m, m + arm), (m, m), (m + arm, m)),
        ((ss - 1 - m - arm, m), (ss - 1 - m, m), (ss - 1 - m, m + arm)),
        ((m, ss - 1 - m - arm), (m, ss - 1 - m), (m + arm, ss - 1 - m)),
        ((ss - 1 - m - arm, ss - 1 - m), (ss - 1 - m, ss - 1 - m), (ss - 1 - m, ss - 1 - m - arm)),
    )
    for a, b, c in corners:
        draw_thick_segment(draw, a, b, w, MARK_RGB)
        draw_thick_segment(draw, b, c, w, MARK_RGB)

    # Registration crosshair at >= 48 px.
    if size >= 48:
        cx = ss // 2
        half = round(16 * s)
        cw = max(4, round(10 * s))
        draw_thick_segment(draw, (cx - half, cx), (cx + half, cx), cw, MARK_RGB)
        draw_thick_segment(draw, (cx, cx - half), (cx, cx + half), cw, MARK_RGB)

    return img.resize((size, size), Image.Resampling.LANCZOS)


def render_pixel_grid(size: int) -> Image.Image:
    """Crisp integer pixel-grid icon for 16, 20, 24, 32 px (no blur, no subpixel anti-aliasing)."""
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    px = img.load()
    assert px is not None

    cut = {16: 2, 20: 3, 24: 4, 32: 5}[size]
    denom = max(1, size - 1)
    for y in range(size):
        t = y / denom
        rgb = tuple(round(TOP_RGB[i] * (1.0 - t) + BOT_RGB[i] * t) for i in range(3))
        for x in range(size):
            corner_dist = min(x, size - 1 - x) + min(y, size - 1 - y)
            if corner_dist >= cut:
                px[x, y] = (*rgb, 255)

    # Pixel-aligned L-shaped corner brackets: 1 px stroke at 16 px, 2 px at 20..32 px
    # so >= 60% of opaque pixels stay cobalt blue and contrast passes on both taskbars.
    margin, arm, stroke = {
        16: (3, 4, 1),
        20: (3, 5, 2),
        24: (4, 6, 2),
        32: (5, 8, 2),
    }[size]

    def fill_rect(x0: int, y0: int, w: int, h: int, color: tuple[int, int, int, int]) -> None:
        for yy in range(y0, y0 + h):
            for xx in range(x0, x0 + w):
                if 0 <= xx < size and 0 <= yy < size:
                    px[xx, yy] = color

    # Subtle inner focal square at 32 px only (small enough to preserve > 65% cobalt tile).
    if size >= 32:
        fill_rect(12, 12, 8, 8, INNER_RGB)

    # Top-left
    fill_rect(margin, margin, arm, stroke, MARK_RGB)
    fill_rect(margin, margin, stroke, arm, MARK_RGB)
    # Top-right
    fill_rect(size - margin - arm, margin, arm, stroke, MARK_RGB)
    fill_rect(size - margin - stroke, margin, stroke, arm, MARK_RGB)
    # Bottom-left
    fill_rect(margin, size - margin - stroke, arm, stroke, MARK_RGB)
    fill_rect(margin, size - margin - arm, stroke, arm, MARK_RGB)
    # Bottom-right
    fill_rect(size - margin - arm, size - margin - stroke, arm, stroke, MARK_RGB)
    fill_rect(size - margin - stroke, size - margin - arm, stroke, arm, MARK_RGB)

    return img


def build_svg() -> str:
    return (
        '<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">\n'
        '  <defs>\n'
        '    <linearGradient id="bg" x1="0" y1="0" x2="0" y2="1">\n'
        '      <stop offset="0%" stop-color="#4576EB"/>\n'
        '      <stop offset="100%" stop-color="#3462D5"/>\n'
        '    </linearGradient>\n'
        '  </defs>\n'
        '  <rect x="0" y="0" width="256" height="256" rx="54" fill="url(#bg)"/>\n'
        f'  <rect x="84" y="84" width="88" height="88" rx="16" fill="{INNER_HEX}"/>\n'
        f'  <g fill="none" stroke="{MARK_HEX}" stroke-width="18" stroke-linecap="round" stroke-linejoin="round">\n'
        '    <path d="M46 90V46H90"/>\n'
        '    <path d="M166 46H210V90"/>\n'
        '    <path d="M46 166V210H90"/>\n'
        '    <path d="M166 210H210V166"/>\n'
        '  </g>\n'
        f'  <g stroke="{MARK_HEX}" stroke-width="10" stroke-linecap="round">\n'
        '    <line x1="112" y1="128" x2="144" y2="128"/>\n'
        '    <line x1="128" y1="112" x2="128" y2="144"/>\n'
        '  </g>\n'
        '</svg>\n'
    )


def write_ico(frames: list[tuple[int, Image.Image]], dest: Path) -> None:
    blobs: list[tuple[int, bytes]] = []
    for size, im in frames:
        buf = io.BytesIO()
        im.save(buf, format="PNG")
        blobs.append((size, buf.getvalue()))

    header = struct.pack("<HHH", 0, 1, len(blobs))
    offset = 6 + 16 * len(blobs)
    entries = bytearray()
    for size, data in blobs:
        dim = 0 if size >= 256 else size
        entries.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(data), offset))
        offset += len(data)
    dest.write_bytes(header + bytes(entries) + b"".join(data for _, data in blobs))


def check_wcag(size: int, im: Image.Image) -> tuple[bool, float, float, int]:
    px = list(im.get_flattened_data()) if hasattr(im, "get_flattened_data") else list(im.getdata())
    opaque = [p for p in px if p[3] >= 128]
    total = len(opaque)
    dark_pass = sum(
        1 for p in opaque if contrast_ratio(composite_over(p, TASKBAR_DARK), TASKBAR_DARK) >= MIN_CONTRAST
    )
    light_pass = sum(
        1 for p in opaque if contrast_ratio(composite_over(p, TASKBAR_LIGHT), TASKBAR_LIGHT) >= MIN_CONTRAST
    )
    dark_ratio = dark_pass / total
    light_ratio = light_pass / total
    ok = dark_ratio >= MIN_PASS_RATIO and light_ratio >= MIN_PASS_RATIO
    return ok, dark_ratio, light_ratio, total


def main() -> int:
    (HERE / "snaprkaps.svg").write_text(build_svg(), encoding="utf-8", newline="\n")

    frames: list[tuple[int, Image.Image]] = []
    all_ok = True
    for size in SIZES:
        im = render_pixel_grid(size) if size in PIXEL_SIZES else render_vector_size(size)
        frames.append((size, im))
        ok, dark_r, light_r, total = check_wcag(size, im)
        status = "PASS" if ok else "FAIL"
        print(
            f"{size:3d}x{size:<3d}: {status}  "
            f"dark(#1C1C1C)={dark_r*100:5.1f}%  light(#F3F3F3)={light_r*100:5.1f}%  "
            f"(opaque={total})"
        )
        all_ok &= ok
        if size == 64:
            im.save(HERE / "snaprkaps-about.png", format="PNG")

    write_ico(frames, HERE / "snaprkaps.ico")
    if not all_ok:
        print("ERROR: WCAG >= 3.0:1 / >= 60% contrast gate failed!", file=sys.stderr)
        return 1
    print("OK: generated snaprkaps.svg, snaprkaps.ico, snaprkaps-about.png")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
