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

def strich(d, b, x1, y1, x2, y2, w, fill):
    d.line((x1 * b, y1 * b, x2 * b, y2 * b), fill=fill, width=int(w * b))
    r = w * b / 2
    for x, y in ((x1, y1), (x2, y2)):
        d.ellipse((x * b - r, y * b - r, x * b + r, y * b + r), fill=fill)

def zeichen(d, b, fill, dick=1.0, rand=0.0):
    """Schallbalken, aus dem höchsten sprüht ein Funke (Zündschnur)."""
    w = 0.07 * dick
    for x, h in ((0.2, 0.14), (0.35, 0.26), (0.5, 0.42), (0.65, 0.26), (0.8, 0.14)):
        strich(d, b, x, 0.70 - h / 2 + rand, x, 0.70 + h / 2 + rand, w, fill)
    stern(d, b * 0.5, b * (0.255 + rand), b * 0.135 * dick, fill)

def kachel(n):
    b = n * S
    im = Image.new("RGBA", (b, b), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    d.rounded_rectangle((0, 0, b - 1, b - 1), radius=int(b * 0.225), fill=LILA)
    zeichen(d, b, WEISS)
    return im.resize((n, n), Image.LANCZOS)

def schablone(n):
    b = n * S
    im = Image.new("RGBA", (b, b), (0, 0, 0, 0))
    d = ImageDraw.Draw(im)
    zeichen(d, b, (0, 0, 0, 255), dick=1.25, rand=0.06)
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
