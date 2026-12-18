"""Draw the Microsoft Store package images in msix/Assets from the app icon.

Run it again only when the icon changes, and commit the PNGs: packaging just copies them.
Needs what assets/icon/build_icon.py needs (Pillow and Microsoft Edge).
Run: python msix/build_assets.py
"""
import sys
import tempfile
from pathlib import Path

from PIL import Image

HERE = Path(__file__).resolve().parent
ICON = HERE.parent / "assets" / "icon"
sys.path.insert(0, str(ICON))
import build_icon  # noqa: E402

# name at 100 %, width of the whole image, width of the icon in it
TILES = (("Square150x150Logo", 150, 100), ("Square44x44Logo", 44, 44), ("StoreLogo", 50, 50))
SCALES = (1, 2, 4)
# Taskbar, Start and Alt+Tab pick one of these; "unplated" stops Windows adding a backplate.
TARGETS = (16, 20, 24, 32, 48, 256)
FORMS = ("", "_altform-unplated", "_altform-lightunplated")


def main():
    out = HERE / "Assets"
    out.mkdir(exist_ok=True)
    for old in out.glob("*.png"):
        old.unlink()
    with tempfile.TemporaryDirectory(ignore_cleanup_errors=True) as tmp:
        drawn = {}

        def icon(size):
            small = ICON / f"snaprkaps-{size}.svg"
            source = small if small.is_file() else ICON / "snaprkaps.svg"
            if size not in drawn:
                drawn[size] = build_icon.rasterize(source, size, Path(tmp))
            return drawn[size]

        for name, whole, part in TILES:
            for f in SCALES:
                canvas = Image.new("RGBA", (whole * f, whole * f))
                edge = (whole - part) * f // 2
                canvas.paste(icon(part * f), (edge, edge))
                canvas.save(out / f"{name}.scale-{f * 100}.png", optimize=True)
        for size in TARGETS:
            for form in FORMS:
                icon(size).save(out / f"Square44x44Logo.targetsize-{size}{form}.png", optimize=True)
    files = sorted(out.glob("*.png"))
    print(f"{len(files)} images, {sum(p.stat().st_size for p in files) // 1024} KB")


if __name__ == "__main__":
    main()
