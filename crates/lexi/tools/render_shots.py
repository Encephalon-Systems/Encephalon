#!/usr/bin/env python3
"""Draw the TUI cell dumps written by `src/ui/tui/shots.rs` as PNGs.

    python3 crates/lexi/tools/render_shots.py <dir>

Each <name>.<theme>.json becomes <name>.<theme>.png, drawn on that kind of
terminal background, with the terminal's own default foreground wherever a
cell says "reset" (null). The TUI picks its palette from the background, so
each palette is judged on the background it was made for.
"""
import json
import sys
from pathlib import Path

from PIL import Image, ImageDraw, ImageFont

FONTS = "/usr/share/fonts/TTF/DejaVuSansMono{}.ttf"
SIZE = 15
THEMES = {
    "dark": {"bg": "#1c1b22", "fg": "#d6d6de"},
    "light": {"bg": "#fafaf7", "fg": "#2a2a33"},
}


def font(bold, italic):
    style = {(0, 0): "", (1, 0): "-Bold", (0, 1): "-Oblique", (1, 1): "-BoldOblique"}[(bold, italic)]
    return ImageFont.truetype(FONTS.format(style), SIZE)


def render(dump, theme):
    fonts = {(b, i): font(b, i) for b in (0, 1) for i in (0, 1)}
    cw = round(fonts[(0, 0)].getlength("M"))
    ch = SIZE + 5
    img = Image.new("RGB", (dump["w"] * cw + 16, dump["h"] * ch + 16), theme["bg"])
    d = ImageDraw.Draw(img)
    for y, row in enumerate(dump["cells"]):
        for x, (sym, fg, bg, bold, italic, dim) in enumerate(row):
            px, py = 8 + x * cw, 8 + y * ch
            if bg:
                d.rectangle([px, py, px + cw - 1, py + ch - 1], fill=bg)
            if sym.strip():
                d.text((px, py + 2), sym, font=fonts[(bold, italic)], fill=fg or theme["fg"])
    return img


def main():
    out = Path(sys.argv[1])
    for path in sorted(out.glob("*.json")):
        dump = json.loads(path.read_text())
        theme = THEMES[path.stem.rsplit(".", 1)[-1]]
        png = out / f"{path.stem}.png"
        render(dump, theme).save(png)
        print(png)


if __name__ == "__main__":
    main()
