#!/usr/bin/env python3
"""Generate assets/print.png and assets/demo.gif (PIL, deterministic)."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..")
ACC = (248, 113, 113)
BG, PANEL, LINE, TXT, MUT = (11,15,23), (22,32,47), (38,52,76), (232,237,245), (159,176,199)
TITLE = 'Plant-Based Protein Planner'
SUB = 'A protein bowl by sections: sources, groups and how they add up to your own target.'
STATS = [('Protein (g)', 62.3), ('Foods', 5), ('Groups', 4), ('Of target %', 103.8)]
N = 1959

def font(size, bold=False):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    for base in ("/usr/share/fonts/truetype/dejavu/", "/usr/share/fonts/"):
        p = base + name
        if os.path.exists(p):
            return ImageFont.truetype(p, size)
    return ImageFont.load_default()

def motif(d, cx, cy, s, phase=0.0):
    cx0, cy0, r = cx-190*s, cy-10*s, 150*s
    parts = [((248,113,113),-90,40),((251,146,60),40,173),((250,204,21),173,224),((74,222,128),224,270)]
    for col, a, b in parts:
        d.pieslice([cx0-r, cy0-r, cx0+r, cy0+r], a, b, fill=col)
    d.ellipse([cx0-r, cy0-r, cx0+r, cy0+r], outline=LINE, width=4)
    d.ellipse([cx0-52*s, cy0-52*s, cx0+52*s, cy0+52*s], fill=(14,22,38), outline=LINE, width=3)
    for i, (lab, val) in enumerate((("LEGUME","22.5 g"),("SOY","23 g"),("GRAIN","8.8 g"),("NUT-SEED","8 g"))):
        y = cy + (-120 + i*62)*s
        d.ellipse([cx+30*s, y, cx+58*s, y+28*s], fill=parts[i][0])
        d.text((cx+74*s, y), f"{lab}   {val}", font=font(int(25*s), True), fill=TXT)

def frame(wpx, hpx, phase=0.0, full=True):
    img = Image.new("RGB", (wpx, hpx), BG)
    d = ImageDraw.Draw(img)
    for i in range(160):
        d.line([(wpx-i*3, 0), (wpx, i*2)], fill=tuple(int(BG[c]+(ACC[c]-BG[c])*0.10*(1-i/160)) for c in range(3)))
    d.text((48, 40), f"ara{N}", font=font(30, True), fill=ACC)
    d.text((48, 82), TITLE, font=font(42 if full else 32, True), fill=TXT)
    d.text((48, 140 if full else 128), SUB[:76], font=font(20), fill=MUT)
    for i, lab in enumerate(("EN", "PT", "ES")):
        x = wpx-250+i*66
        d.rounded_rectangle([x, 44, x+56, 84], radius=20, fill=ACC if i == 0 else PANEL, outline=LINE)
        d.text((x+14, 54), lab, font=font(19, True), fill=BG if i == 0 else MUT)
    motif(d, wpx//2, int(hpx*0.52), 1.4 if full else 1.0, phase)
    dx = 48 + int((phase*110) % max(1,(wpx-120)))
    d.ellipse([dx, hpx-34, dx+18, hpx-16], fill=ACC)
    if full:
        cw = (wpx-96-3*16)//4
        for i, (lab, val) in enumerate(STATS[:4]):
            x = 48+i*(cw+16); y = hpx-168
            d.rounded_rectangle([x, y, x+cw, y+118], radius=18, fill=PANEL, outline=LINE, width=2)
            d.text((x+20, y+18), str(val), font=font(36, True), fill=ACC)
            d.text((x+20, y+72), lab.upper()[:26], font=font(15, True), fill=MUT)
    return img

def main():
    os.makedirs(os.path.join(ROOT, "assets"), exist_ok=True)
    frame(1280, 800).save(os.path.join(ROOT, "assets", "print.png"))
    frames = [frame(800, 500, phase=i*0.45, full=False) for i in range(14)]
    frames[0].save(os.path.join(ROOT, "assets", "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=110, loop=0)
    print("assets ok")

if __name__ == "__main__":
    main()
