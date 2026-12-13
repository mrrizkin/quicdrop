#!/usr/bin/env python3
"""Render every raster icon from assets/icons/quicdrop*.svg.

Needs rsvg-convert, Pillow, and URW Gothic for the Play feature graphic.
"""

import re
import shutil
import subprocess
import tempfile
from pathlib import Path

from PIL import Image

ROOT = Path(__file__).resolve().parent.parent
ICONS = ROOT / "assets" / "icons"
MARK_PATH = re.search(r'<path d="([^"]+)"', (ICONS / "quicdrop-mark.svg").read_text())[1]
FONT = "URW Gothic"

MARK_W, MARK_H = 327.0, 382.0
GLYPH_RATIO = 0.586


def mark_group(size: float, ratio: float, color: str) -> str:
    """The mark centred in a square canvas, its ink `ratio` of the canvas."""
    height = size * ratio
    scale = height / MARK_H
    x = (size - MARK_W * scale) / 2
    y = (size - height) / 2
    return (
        f'<g transform="translate({x:.3f} {y:.3f}) scale({scale:.6f})" stroke="{color}" '
        f'stroke-width="64" stroke-linecap="round" stroke-linejoin="round"><path d="{MARK_PATH}"/></g>'
    )


def gradient(x: float, y: float, to: float) -> str:
    return (
        f'<linearGradient id="tile" x1="{x}" y1="{y}" x2="{to}" y2="{to}" '
        'gradientUnits="userSpaceOnUse">'
        '<stop offset="0" stop-color="#1C4436"/><stop offset="1" stop-color="#38C789"/>'
        "</linearGradient>"
    )


def svg(size: int, body: str, defs: str = "") -> str:
    return (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{size}" height="{size}" '
        f'viewBox="0 0 {size} {size}" fill="none"><defs>{defs}</defs>{body}</svg>'
    )


def tile(size: float, x: float = 0, y: float = 0) -> str:
    """The rounded tile with its own gradient and the ink mark."""
    radius = 0.195 * size
    return (
        f'<rect x="{x}" y="{y}" width="{size}" height="{size}" rx="{radius:.3f}" fill="url(#tile)"/>'
        + f'<g transform="translate({x} {y})">{mark_group(size, GLYPH_RATIO, "#061A12")}</g>'
    )


def render(source: str, width: int, height: int | None = None) -> Image.Image:
    with tempfile.TemporaryDirectory() as tmp:
        svg_path = Path(tmp) / "icon.svg"
        png_path = Path(tmp) / "icon.png"
        svg_path.write_text(source)
        subprocess.run(
            [
                "rsvg-convert",
                "-w",
                str(width),
                "-h",
                str(height or width),
                str(svg_path),
                "-o",
                str(png_path),
            ],
            check=True,
        )
        return Image.open(png_path).convert("RGBA")


def write(image: Image.Image, path: Path) -> None:
    path.parent.mkdir(parents=True, exist_ok=True)
    image.save(path)
    print(f"{path.relative_to(ROOT)} {image.size[0]}x{image.size[1]}")


def app_icon(size: int) -> Image.Image:
    return render(svg(size, tile(size), gradient(0, 0, size)), size)


def splash(size: int) -> Image.Image:
    """The bare mark, drawn over the launch screen colour."""
    return render(svg(size, mark_group(size, 0.62, "#38C789")), size)


def backdrop(size: int) -> Image.Image:
    """The bare gradient, for Android's adaptive icon background layer."""
    rect = f'<rect width="{size}" height="{size}" fill="url(#tile)"/>'
    return render(svg(size, rect, gradient(0, 0, size)), size)


def feature_graphic() -> Image.Image:
    width, height = 1024, 500
    graphic_tile = 258
    source = (
        f'<svg xmlns="http://www.w3.org/2000/svg" width="{width}" height="{height}" '
        f'viewBox="0 0 {width} {height}" fill="none">'
        f"<defs>{gradient(0, 0, width)}</defs>"
        f'<rect width="{width}" height="{height}" fill="url(#tile)"/>'
        f"{tile(graphic_tile, 96, 120)}"
        f'<text font-family="{FONT}" font-weight="bold" font-size="81.3" fill="#FFFFFF" '
        'x="423" y="263">QuicDrop</text>'
        f'<text font-family="{FONT}" font-size="29.5" fill="#FFFFFF" x="425" y="314">'
        "Files straight to the devices</text>"
        f'<text font-family="{FONT}" font-size="29.5" fill="#FFFFFF" x="425" y="352">'
        "on your network</text>"
        "</svg>"
    )
    return render(source, width, height)


def main() -> None:
    for name, size in [("icon.png", 512), ("128x128@2x.png", 256), ("128x128.png", 128)]:
        write(app_icon(size), ICONS / name)

    big = app_icon(1024)
    ico = big.resize((256, 256), Image.LANCZOS)
    ico.save(
        ICONS / "icon.ico",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    print("assets/icons/icon.ico")
    big.save(ICONS / "icon.icns", format="ICNS")
    print("assets/icons/icon.icns")

    mobile = ROOT / "apps" / "mobile" / "assets"
    write(app_icon(1024), mobile / "icon.png")
    write(splash(1024), mobile / "splash-icon.png")
    write(app_icon(48), mobile / "favicon.png")
    write(backdrop(1024), mobile / "android-icon-background.png")
    write(
        render(svg(1024, mark_group(1024, GLYPH_RATIO, "#061A12")), 1024),
        mobile / "android-icon-foreground.png",
    )
    write(
        render(svg(1024, mark_group(1024, GLYPH_RATIO, "#FFFFFF")), 1024),
        mobile / "android-icon-monochrome.png",
    )

    store = ROOT / "packaging" / "store"
    write(app_icon(512), store / "icon-512.png")
    write(feature_graphic(), store / "feature-graphic.png")

    shutil.copyfile(ICONS / "quicdrop-mark.svg", ROOT / "apps" / "desktop" / "assets" / "icons" / "mark.svg")
    print("apps/desktop/assets/icons/mark.svg")


if __name__ == "__main__":
    main()
