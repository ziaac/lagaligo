#!/usr/bin/env python3
"""Draw the La Galigo Reborn logo from the name written in Lontara.

The mark is the four syllables of "La Galigo" in a 2 x 2 grid: la ga / li go (Unicode letters
LA U+1A12 and GA U+1A01, with the vowel signs i U+1A17 and o U+1A1A). Colors come from the
app (dark ink background, amber accent). Glyph shapes are those of Noto Sans Buginese (SIL OFL).

Outputs in assets/logo/:
  la-galigo-mark.png / .svg   square mark (PNG 1024 px, transparent corners)
  la-galigo-logo.png / .svg   mark and the name "La Galigo Reborn" (PNG 2400 x 640)
The SVG files embed the font so they render the same in a browser. They are not outlines, so a
design tool without the font support of a browser may show different shapes; use the PNG there.
The Lontara spelling of the title has not been checked by a reader of Lontara.
"""
from __future__ import annotations

import base64
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[2]
FONT = ROOT / "resources" / "fonts" / "noto-sans-buginese" / "NotoSansBuginese-Regular.ttf"
OUT = ROOT / "assets" / "logo"
BG, ACCENT, INK = "#14121a", "#e0883b", "#ece6f2"
SYLLABLES = ["\u1A12", "\u1A01", "\u1A12\u1A17", "\u1A01\u1A1A"]  # la ga li go
LATIN_BOLD = ["C:/Windows/Fonts/segoeuib.ttf", "C:/Windows/Fonts/arialbd.ttf"]
LATIN_REG = ["C:/Windows/Fonts/segoeui.ttf", "C:/Windows/Fonts/arial.ttf"]


def latin_font(paths: list[str], size: int) -> ImageFont.FreeTypeFont:
    for p in paths:
        if Path(p).is_file():
            return ImageFont.truetype(p, size)
    return ImageFont.load_default(size)


REF = 1000  # reference size in px for measuring ink boxes; sizes scale linearly
FILL = 0.93  # share of the square the letters may cover (letters nearly touch the edges)
ANGLES = (-4, 3, 3, -4)  # small tilts in degrees (clockwise positive), so the block is not rigid
ROWS = (SYLLABLES[:2], SYLLABLES[2:])


def _font(px: float) -> ImageFont.FreeTypeFont:
    return ImageFont.truetype(str(FONT), px, layout_engine=ImageFont.Layout.RAQM)


def layout(size: int) -> list[tuple[str, float, float, float, float, float, float]]:
    """(text, x, baseline, font px) for every syllable.

    Each row is scaled so that its ink spans the same width, which fills the square like a
    justified block instead of leaving small letters floating in the middle. The rows then get
    different sizes, because "la ga" is narrower than "li go". The stack is centered."""
    ref = _font(REF)
    inner = size * FILL
    gap_k = 0.10  # gap between syllables as a share of the font size
    rows = []
    for row in ROWS:
        boxes = [ref.getbbox(s, anchor="ls") for s in row]
        w_ref = sum((b[2] - b[0]) / REF for b in boxes) + gap_k * (len(row) - 1)
        px = inner / w_ref
        rows.append({"row": row, "boxes": boxes, "px": px,
                     "top": min(b[1] for b in boxes) / REF, "bottom": max(b[3] for b in boxes) / REF})
    heights = [r["px"] * (r["bottom"] - r["top"]) for r in rows]
    if max(heights) > size * 0.34:  # a row must not get taller than a third of the square
        f = size * 0.34 / max(heights)
        for r in rows:
            r["px"] *= f
        heights = [h * f for h in heights]
    out = []
    i = 0
    for r, h, fy in zip(rows, heights, (0.29, 0.71)):
        px = r["px"]
        widths = [(b[2] - b[0]) / REF * px for b in r["boxes"]]
        x = (size - (sum(widths) + gap_k * px * (len(r["row"]) - 1))) / 2
        baseline = size * fy - h / 2 - r["top"] * px
        for s, b, w in zip(r["row"], r["boxes"], widths):
            ox = x - b[0] / REF * px
            cx = ox + (b[0] + b[2]) / 2 / REF * px
            cy = baseline + (b[1] + b[3]) / 2 / REF * px
            out.append((s, ox, baseline, px, cx, cy, ANGLES[i]))
            x += w + gap_k * px
            i += 1
    return out


def stroke(px: float) -> int:
    return max(1, round(px * 0.035))


def draw_mark(size: int) -> Image.Image:
    im = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, size - 1, size - 1), radius=round(size * 0.22), fill=BG)
    for s, ox, oy, px, cx, cy, ang in layout(size):
        layer = Image.new("RGBA", (size, size), (0, 0, 0, 0))
        ImageDraw.Draw(layer).text((ox, oy), s, font=_font(px), fill=ACCENT, anchor="ls",
                                   stroke_width=stroke(px), stroke_fill=ACCENT)
        im.alpha_composite(layer.rotate(-ang, center=(cx, cy), resample=Image.Resampling.BICUBIC))
    return im


def font_css() -> str:
    b64 = base64.b64encode(FONT.read_bytes()).decode("ascii")
    return (f"@font-face{{font-family:'NotoBuginese';src:url(data:font/ttf;base64,{b64}) format('truetype')}}"
            ".g{font-family:'NotoBuginese',serif}")


def mark_svg_body(size: int, x: float = 0, y: float = 0) -> str:
    parts = [f'<rect x="{x}" y="{y}" width="{size}" height="{size}" rx="{round(size * 0.22)}" fill="{BG}"/>']
    for s, ox, oy, px, cx, cy, ang in layout(size):
        parts.append(f'<text class="g" x="{x + ox:.1f}" y="{y + oy:.1f}" font-size="{px:.1f}" fill="{ACCENT}" '
                     f'transform="rotate({ang} {x + cx:.1f} {y + cy:.1f})" '
                     f'stroke="{ACCENT}" stroke-width="{stroke(px)}" stroke-linejoin="round">{s}</text>')
    return "".join(parts)


def main() -> int:
    OUT.mkdir(parents=True, exist_ok=True)
    # square mark
    mark = draw_mark(1024)
    mark.save(OUT / "la-galigo-mark.png")
    (OUT / "la-galigo-mark.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024" width="512" height="512" role="img" '
        f'aria-label="La Galigo Reborn"><title>La Galigo Reborn</title><style>{font_css()}</style>'
        f'{mark_svg_body(1024)}</svg>', encoding="utf-8")

    # horizontal logo: mark at left, name at right
    W, H, M = 2400, 640, 640
    im = Image.new("RGBA", (W, H), (0, 0, 0, 0))
    im.alpha_composite(draw_mark(M), (0, 0))
    d = ImageDraw.Draw(im)
    big, small = latin_font(LATIN_BOLD, 250), latin_font(LATIN_REG, 120)
    tx = M + 90
    d.text((tx, 330), "La Galigo", font=big, fill=INK, anchor="ls")
    # Plain "Reborn": no capital letters spread out with spaces (the app has no letter spacing anywhere).
    sub = "Reborn"
    d.text((tx + 6, 500), sub, font=small, fill=ACCENT, anchor="ls")
    im.save(OUT / "la-galigo-logo.png")
    (OUT / "la-galigo-logo.svg").write_text(
        f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 {W} {H}" width="{W // 2}" height="{H // 2}" role="img" '
        f'aria-label="La Galigo Reborn"><title>La Galigo Reborn</title><style>{font_css()}'
        f'.l{{font-family:"Segoe UI",Arial,sans-serif}}</style>{mark_svg_body(M)}'
        f'<text class="l" x="{tx}" y="330" font-size="250" font-weight="700" fill="{INK}">La Galigo</text>'
        f'<text class="l" x="{tx + 6}" y="500" font-size="120" fill="{ACCENT}">{sub}</text></svg>', encoding="utf-8")
    for f in sorted(OUT.iterdir()):
        print(f.name, f"{f.stat().st_size / 1024:.0f} KB")
    return 0


if __name__ == "__main__":
    raise SystemExit(main())
