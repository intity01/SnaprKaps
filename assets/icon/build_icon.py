"""Build the SnaprKaps yellow bear icon: SVG sources, snaprkaps.ico, and snaprkaps-about.png.

The mark is a yellow head with two round ears holding an app window, with a thick crop mark in each
lower corner. 16-32 px are drawn on their own pixel grids; 40 px and up are rendered from
snaprkaps.svg. Needs Python with Pillow, and Microsoft Edge for rendering.
Run: python assets/icon/build_icon.py
"""
import io
import struct
import subprocess
import tempfile
import time
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
EDGE = r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"
Y, K, W = "#FFC93C", "#1F1F23", "#FFFDF5"
PIXEL_SIZES = (16, 20, 24, 32)
VECTOR_SIZES = (40, 48, 64, 256)


def big():
    parts = ['<circle cx="52" cy="54" r="40" {0}/>', '<circle cx="204" cy="54" r="40" {0}/>',
             '<rect x="14" y="36" width="228" height="208" rx="62" {0}/>']
    head = ("".join(p.format(f'fill="{K}" stroke="{K}" stroke-width="20"') for p in parts)
            + "".join(p.format(f'fill="{Y}"') for p in parts))
    eyes = "".join(
        f'<circle cx="{x}" cy="{y}" r="38" fill="{W}" stroke="{K}" stroke-width="9"/>'
        f'<circle cx="{x+dx}" cy="{y+4}" r="20" fill="{K}"/><circle cx="{x+dx+7}" cy="{y-4}" r="7" fill="{W}"/>'
        for x, y, dx in ((84, 100, 6), (172, 90, -4)))
    mouth = f'<path d="M48 156Q128 130 212 138Q212 232 134 232Q58 232 48 156Z" fill="{K}"/>'
    shape = "M88 154H178q12 0 12 12v44q0 12 -12 12H88q-12 0 -12 -12v-44q0 -12 12 -12z"
    window = (f'<g transform="rotate(-7 133 188)"><clipPath id="w"><path d="{shape}"/></clipPath>'
              f'<path d="{shape}" fill="{W}"/><rect x="76" y="154" width="114" height="22" fill="{Y}" clip-path="url(#w)"/>'
              f'<path d="{shape}" fill="none" stroke="{K}" stroke-width="9"/>'
              f'<path d="M80 176H186" stroke="{K}" stroke-width="7"/></g>')
    marks = (f'<path d="M30 192V214Q30 228 44 228H62M226 192V214Q226 228 212 228H194" fill="none" '
             f'stroke="{K}" stroke-width="13" stroke-linecap="round"/>')
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 256 256">{head}{eyes}{mouth}{window}{marks}</svg>\n'


def box(x, y, w, h, cut=0):
    """Pixels of a box with its four corners stepped off by `cut` pixels."""
    return {(i, j) for i in range(x, x + w) for j in range(y, y + h)
            if min(i - x, x + w - 1 - i) + min(j - y, y + h - 1 - j) >= cut}


# head, ears, eyes, pupils, mouth, title bar, window body, crop marks
# (no crop marks below 24 px: there is no free pixel between them and the mouth)
GRID = {
    16: ((1, 3, 14, 12, 2), [(1, 1, 5, 5, 1), (10, 1, 5, 5, 1)], [(3, 5, 4, 4, 1), (9, 4, 4, 4, 1)],
         [(4, 6, 2, 2, 0), (10, 5, 2, 2, 0)], (3, 9, 10, 5, 1), (5, 10, 6, 1, 0), (5, 11, 6, 2, 0), []),
    20: ((1, 4, 18, 15, 3), [(1, 1, 6, 6, 1), (13, 1, 6, 6, 1)], [(4, 6, 5, 5, 1), (11, 5, 5, 5, 1)],
         [(5, 7, 3, 3, 0), (12, 6, 3, 3, 0)], (4, 12, 12, 6, 1), (6, 13, 8, 1, 0), (6, 14, 8, 3, 0), []),
    24: ((1, 5, 22, 18, 4), [(1, 1, 7, 7, 2), (16, 1, 7, 7, 2)], [(4, 7, 7, 7, 2), (13, 6, 7, 7, 2)],
         [(6, 9, 4, 4, 1), (14, 8, 4, 4, 1)], (5, 14, 14, 7, 2), (7, 15, 10, 2, 0), (7, 17, 10, 3, 0),
         [(2, 19, 1, 3, 0), (2, 21, 3, 1, 0), (21, 19, 1, 3, 0), (19, 21, 3, 1, 0)]),
    32: ((1, 6, 30, 25, 6), [(1, 1, 10, 10, 3), (21, 1, 10, 10, 3)], [(5, 9, 10, 10, 3), (17, 8, 10, 10, 3)],
         [(8, 12, 5, 5, 1), (19, 11, 5, 5, 1)], (6, 19, 20, 10, 3), (10, 20, 12, 3, 0), (10, 23, 12, 5, 0),
         [(3, 24, 2, 5, 0), (3, 27, 4, 2, 0), (27, 24, 2, 5, 0), (25, 27, 4, 2, 0)]),
}


def small(size):
    head, ears, eyes, pupils, mouth, bar, body, marks = GRID[size]
    union = lambda boxes: set().union(set(), *(box(*b) for b in boxes))
    skin = union([head, *ears])
    ring = {(x + dx, y + dy) for x, y in skin for dx in (-1, 0, 1) for dy in (-1, 0, 1)} - skin
    whites = union(eyes)
    around = {(x + dx, y + dy) for x, y in whites for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1))} - whites
    layers = [(ring, K), (skin, Y), (around if size >= 24 else set(), K), (whites, W), (union(pupils), K),
              (box(*mouth), K), (box(*bar), Y), (box(*body), W), (union(marks), K)]
    rects = "".join(f'<rect x="{x}" y="{y}" width="1" height="1" fill="{c}"/>'
                    for cells, c in layers for x, y in sorted(cells) if 0 <= x < size and 0 <= y < size)
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {size} {size}" shape-rendering="crispEdges">'
            f'{rects}</svg>\n')


def rasterize(svg, size, work):
    """Render an SVG file to a transparent size x size image with headless Edge."""
    page = work / f"{size}.html"
    page.write_text(f'<!doctype html><body style="margin:0"><img src="{svg.as_uri()}" width="{size}" '
                    f'height="{size}" style="display:block">', encoding="utf-8", newline="\n")
    png = work / f"{size}.png"
    subprocess.run([EDGE, "--headless=new", "--disable-gpu", "--hide-scrollbars", "--force-device-scale-factor=1",
                    f"--user-data-dir={work / 'profile'}", f"--window-size={max(600, size)},{max(400, size)}",
                    "--default-background-color=00000000", f"--screenshot={png}", page.as_uri()],
                   check=True, capture_output=True)
    # Edge may return before its other process has written the picture.
    for _ in range(100):
        try:
            Image.open(png).load()
            break
        except OSError:
            time.sleep(0.1)
    return Image.open(png).convert("RGBA").crop((0, 0, size, size))


def write_ico(path, images):
    """An ICO whose entries are PNG images, one per size, exactly as rendered."""
    blobs = []
    for image in images:
        buffer = io.BytesIO()
        image.save(buffer, format="PNG")
        blobs.append(buffer.getvalue())
    offset = 6 + 16 * len(images)
    entries = []
    for image, blob in zip(images, blobs):
        side = 0 if image.width == 256 else image.width
        entries.append(struct.pack("<BBBBHHII", side, side, 0, 0, 1, 32, len(blob), offset))
        offset += len(blob)
    path.write_bytes(struct.pack("<HHH", 0, 1, len(images)) + b"".join(entries) + b"".join(blobs))


def main():
    sources = {256: HERE / "snaprkaps.svg"}
    sources[256].write_text(big(), encoding="utf-8", newline="\n")
    for size in PIXEL_SIZES:
        sources[size] = HERE / f"snaprkaps-{size}.svg"
        sources[size].write_text(small(size), encoding="utf-8", newline="\n")
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        work = Path(tmp)
        images = [rasterize(sources[s if s in PIXEL_SIZES else 256], s, work)
                  for s in PIXEL_SIZES + VECTOR_SIZES]
    for image in images:
        if image.width == 64:
            image.save(HERE / "snaprkaps-about.png", format="PNG")
    write_ico(HERE / "snaprkaps.ico", images)
    print("snaprkaps.ico:", ", ".join(str(i.width) for i in images))


if __name__ == "__main__":
    main()
