"""Erzeugt das Funkel-Zeichen (Funke: vierzackiger Stern) als PNG und icns.
Aufruf: python3 scripts/logo.py  (schreibt nach ressourcen/)"""
import math, os, subprocess, shutil
from PIL import Image, ImageDraw

LILA = (36, 32, 95, 255)
WEISS = (255, 255, 255, 255)
S = 4  # Überabtastung

def stern(d, cx, cy, r, fill):
    pts = []
    for i in range(720):
        t = 2 * math.pi * i / 720
        c, s = math.cos(t), math.sin(t)
        x = math.copysign(abs(c) ** 2.6, c)
        y = math.copysign(abs(s) ** 2.6, s)
        pts.append((cx + r * x, cy + r * y))
    d.polygon(pts, fill=fill)

def kachel(n):
    b = n * S
    im = Image.new("RGBA", (b, b), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, b - 1, b - 1), radius=int(b * 0.225), fill=LILA)
    stern(d, b * 0.46, b * 0.54, b * 0.34, WEISS)
    stern(d, b * 0.76, b * 0.25, b * 0.115, WEISS)
    return im.resize((n, n), Image.LANCZOS)

def schablone(n):
    b = n * S
    im = Image.new("RGBA", (b, b), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    stern(d, b * 0.44, b * 0.56, b * 0.42, (0, 0, 0, 255))
    stern(d, b * 0.82, b * 0.2, b * 0.15, (0, 0, 0, 255))
    return im.resize((n, n), Image.LANCZOS)

here = os.path.join(os.path.dirname(__file__), "..", "ressourcen")
kachel(256).save(os.path.join(here, "logo.png"))
schablone(44).save(os.path.join(here, "menueleiste.png"))
iset = "/tmp/funkel.iconset"
shutil.rmtree(iset, ignore_errors=True); os.makedirs(iset)
for g in (16, 32, 128, 256, 512):
    kachel(g).save(f"{iset}/icon_{g}x{g}.png")
    kachel(g * 2).save(f"{iset}/icon_{g}x{g}@2x.png")
subprocess.check_call(["iconutil", "-c", "icns", iset, "-o", os.path.join(here, "icon.icns")])
shutil.rmtree(iset)
