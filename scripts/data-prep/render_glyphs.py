#!/usr/bin/env python3
"""Render one PNG per Lontara syllable or sign from letters.csv with an open-licensed font.

Font: Noto Sans Buginese (SIL Open Font License 1.1), kept with its license in
resources/fonts/noto-sans-buginese/. Shaping uses raqm (HarfBuzz) so vowel signs sit
where the script puts them. All images use one font size, so letters keep their real
relative size, and the size is chosen so the largest one fits the canvas.

Signs that cannot stand alone (vowel signs, pallawa, section end) are drawn on a dotted
circle, as the Unicode charts do. If the font has no dotted circle, the script stops
instead of drawing a wrong picture.

Output: resources/lontara-letters/glyphs/{key}.png (RGBA, transparent background) and
glyphs_contact_sheet.png (a overview for a quick visual check).
"""
from __future__ import annotations

import argparse
import csv
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont, features

ROOT = Path(__file__).resolve().parents[2]
DOTTED_CIRCLE = "◌"


def main() -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--letters", default=str(ROOT / "resources" / "lontara-letters" / "letters.csv"))
    ap.add_argument("--font", default=str(ROOT / "resources" / "fonts" / "noto-sans-buginese" / "NotoSansBuginese-Regular.ttf"))
    ap.add_argument("--out", default=str(ROOT / "resources" / "lontara-letters" / "glyphs"))
    ap.add_argument("--size", type=int, default=512, help="canvas size in pixels (square)")
    ap.add_argument("--ink", default="#222222")
    ap.add_argument("--force", action="store_true")
    a = ap.parse_args()

    if not features.check("raqm"):
        raise SystemExit("raqm is not available in this Pillow build, so vowel signs would be misplaced. Stopping.")
    font_path, out = Path(a.font), Path(a.out)
    if not font_path.is_file():
        raise SystemExit(f"font not found: {font_path}")

    with open(a.letters, encoding="utf-8-sig", newline="") as f:
        rows = list(csv.DictReader(f))
    engine = ImageFont.Layout.RAQM

    def shown(r):
        return DOTTED_CIRCLE + r["text"] if r["kind"] in ("vowel_sign", "mark") else r["text"]

    probe = ImageFont.truetype(str(font_path), 300, layout_engine=engine)
    if any(r["kind"] in ("vowel_sign", "mark") for r in rows):
        # a missing glyph would be drawn as a box of the notdef shape, so compare against it
        d = ImageDraw.Draw(Image.new("L", (10, 10)))
        if d.textbbox((0, 0), DOTTED_CIRCLE, font=probe) == d.textbbox((0, 0), "￿", font=probe):
            raise SystemExit("the font has no dotted circle (U+25CC); refusing to draw standalone signs wrongly")

    draw0 = ImageDraw.Draw(Image.new("L", (10, 10)))
    boxes = {r["key"]: draw0.textbbox((0, 0), shown(r), font=probe) for r in rows}
    largest = max(max(b[2] - b[0], b[3] - b[1]) for b in boxes.values())
    target = int(a.size * 0.70)
    size = max(8, int(300 * target / largest))
    font = ImageFont.truetype(str(font_path), size, layout_engine=engine)

    out.mkdir(parents=True, exist_ok=True)
    made = skipped = 0
    for r in rows:
        path = out / f"{r['key']}.png"
        if path.exists() and not a.force:
            skipped += 1
            continue
        img = Image.new("RGBA", (a.size, a.size), (0, 0, 0, 0))
        d = ImageDraw.Draw(img)
        l, t, rr, b = d.textbbox((0, 0), shown(r), font=font)
        x = (a.size - (rr - l)) / 2 - l
        y = (a.size - (b - t)) / 2 - t
        d.text((x, y), shown(r), font=font, fill=a.ink)
        tmp = path.with_name(path.name + ".tmp")
        img.save(tmp, "PNG")
        tmp.replace(path)
        made += 1
    print(f"font size {size} px, canvas {a.size}; wrote {made}, skipped {skipped}, total rows {len(rows)}")

    # contact sheet of everything, for one visual check
    cols, cell = 12, 120
    sheet = Image.new("RGBA", (cols * cell, -(-len(rows) // cols) * cell), (250, 247, 240, 255))
    for i, r in enumerate(rows):
        im = Image.open(out / f"{r['key']}.png").resize((cell - 10, cell - 10), Image.Resampling.LANCZOS)
        sheet.alpha_composite(im, ((i % cols) * cell + 5, (i // cols) * cell + 5))
    sheet.convert("RGB").save(out.parent / "glyphs_contact_sheet.png")
    return 0


if __name__ == "__main__":
    sys.exit(main())
