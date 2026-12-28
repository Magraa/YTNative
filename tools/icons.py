#!/usr/bin/env python3
"""Draws the application's icon: packaging/icons/ytnative.svg and .ico.

The mark is a play triangle with three speed lines on a rounded square. Below
40 pixels the lines would blur, so the small one is the triangle alone, which
is also what the top bar draws (`brand_mark` in crates/ytnative-ui). The ICO
is embedded in the Windows executable and gives the window its icon
(crates/ytnative/build.rs), and the installer uses it too.

Needs Pillow. Change the shapes here, run it, and commit the results.
"""
import io
import struct
from pathlib import Path

ICONS = Path(__file__).resolve().parent.parent / "packaging/icons"
ICO_SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256]
SMALL_BELOW = 40

# Every measure is on a 128 by 128 canvas.
CANVAS = 128
SQUARE = (4, 4, 124, 124)
CORNER = 30
TOP = (0x8F, 0x6B, 0xFF)
BOTTOM = (0x3D, 0x5A, 0xF1)
WHITE = (255, 255, 255)
# The triangle's corners, and the round stroke that softens them.
TRIANGLE = [(58, 38), (102, 64), (58, 90)]
TRIANGLE_STROKE = 12
LINES = [((30, 42), (43, 42)), ((17, 64), (43, 64)), ((25, 86), (43, 86))]
LINE_WIDTH = 6
SMALL_TRIANGLE = [(46, 36), (94, 64), (46, 92)]
SMALL_STROKE = 14


def svg(small=False):
    hexed = lambda color: "#" + "".join(f"{part:02x}" for part in color)
    points = SMALL_TRIANGLE if small else TRIANGLE
    stroke = SMALL_STROKE if small else TRIANGLE_STROKE
    left, top, right, bottom = SQUARE
    path = " ".join(f"{'M' if index == 0 else 'L'}{x} {y}" for index, (x, y) in enumerate(points))
    lines = [] if small else [
        f'  <path d="M{x0} {y0} L{x1} {y1}" stroke="{hexed(WHITE)}" stroke-width="{LINE_WIDTH}" '
        'stroke-linecap="round"/>'
        for (x0, y0), (x1, y1) in LINES
    ]
    return "\n".join([
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {CANVAS} {CANVAS}" '
        f'width="{CANVAS}" height="{CANVAS}">',
        f'  <linearGradient id="face" x1="0" y1="{top}" x2="0" y2="{bottom}" '
        'gradientUnits="userSpaceOnUse">'
        f'<stop offset="0" stop-color="{hexed(TOP)}"/>'
        f'<stop offset="1" stop-color="{hexed(BOTTOM)}"/></linearGradient>',
        f'  <rect x="{left}" y="{top}" width="{right - left}" height="{bottom - top}" '
        f'rx="{CORNER}" fill="url(#face)"/>',
        *lines,
        f'  <path d="{path} Z" fill="{hexed(WHITE)}" stroke="{hexed(WHITE)}" '
        f'stroke-width="{stroke}" stroke-linejoin="round"/>',
        "</svg>", "",
    ])


def render(size):
    """The mark as PNG bytes, drawn large and scaled down for smooth edges."""
    from PIL import Image, ImageDraw

    small = size < SMALL_BELOW
    big = max(size * 8, 1024)
    scale = big / CANVAS
    at = lambda *values: [value * scale for value in values]

    face = Image.new("RGBA", (1, big))
    top, bottom = SQUARE[1] * scale, SQUARE[3] * scale
    for y in range(big):
        along = min(max((y - top) / (bottom - top), 0), 1)
        face.putpixel((0, y), tuple(
            round(a + (b - a) * along) for a, b in zip(TOP, BOTTOM)) + (255,))
    face = face.resize((big, big))
    shape = Image.new("L", (big, big))
    ImageDraw.Draw(shape).rounded_rectangle(at(*SQUARE), CORNER * scale, fill=255)
    image = Image.new("RGBA", (big, big))
    image.paste(face, mask=shape)

    draw = ImageDraw.Draw(image)

    def dot(x, y, radius):
        draw.ellipse(at(x - radius, y - radius, x + radius, y + radius), fill=WHITE)

    def stroke(start, end, width):
        draw.line(at(*start, *end), fill=WHITE, width=round(width * scale))
        dot(*start, width / 2)
        dot(*end, width / 2)

    points = SMALL_TRIANGLE if small else TRIANGLE
    draw.polygon([tuple(at(*point)) for point in points], fill=WHITE)
    for start, end in zip(points, points[1:] + points[:1]):
        stroke(start, end, SMALL_STROKE if small else TRIANGLE_STROKE)
    if not small:
        for start, end in LINES:
            stroke(start, end, LINE_WIDTH)

    png = io.BytesIO()
    image.resize((size, size), Image.Resampling.LANCZOS).save(png, "PNG", optimize=True)
    return png.getvalue()


def ico(images):
    header = struct.pack("<HHH", 0, 1, len(images))
    offset = len(header) + 16 * len(images)
    entries, data = b"", b""
    for size, png in images:
        # A width or height of 0 means 256.
        entries += struct.pack("<BBBBHHII", size % 256, size % 256, 0, 0, 1, 32,
                               len(png), offset + len(data))
        data += png
    return header + entries + data


def main():
    (ICONS / "ytnative.svg").write_text(svg(), encoding="utf-8", newline="\n")
    (ICONS / "ytnative-small.svg").write_text(svg(small=True), encoding="utf-8", newline="\n")
    (ICONS / "ytnative.ico").write_bytes(ico([(size, render(size)) for size in ICO_SIZES]))


if __name__ == "__main__":
    main()
