#!/usr/bin/env python3
"""Dessine les icônes et portraits 2D de l'interface de Epicube MOBA avec VectorCraft (suite ArtCraft).

Chaque dessin est une suite de commandes VectorCraft (tracés, remplissages, contours à l'encre)
exécutée par `vectorcraft-cli run`. Pour chaque dessin on obtient :
  - un fichier .vectorcraft, à rouvrir et retoucher dans VectorCraft ;
  - un PNG transparent, assemblé ensuite dans l'atlas par assembler_atlas.sh.

Utilisation : python3 tools/artcraft/dessiner_icones.py [dossier de sortie] [numéros...]
"""
import json
import math
import os
import subprocess
import sys

OUT = sys.argv[1] if len(sys.argv) > 1 else "assets/ui/dessins"
ONLY = set(sys.argv[2:])
os.makedirs(OUT, exist_ok=True)

INK = (0.17, 0.1, 0.07)
STEEL = (0.8, 0.86, 0.94)
STEEL_D = (0.5, 0.56, 0.68)
GOLD = (1.0, 0.78, 0.22)
GOLD_D = (0.86, 0.55, 0.12)
WOOD = (0.62, 0.4, 0.22)
WOOD_D = (0.4, 0.25, 0.15)
LEATHER = (0.6, 0.38, 0.22)
RED = (0.92, 0.26, 0.2)
RED_D = (0.68, 0.14, 0.14)
WHITE = (1.0, 0.98, 0.93)
CREAM = (0.97, 0.9, 0.74)
BLACK = (0.2, 0.15, 0.16)
ICE = (0.62, 0.9, 1.0)
ICE_D = (0.3, 0.64, 0.96)
PURPLE = (0.66, 0.38, 0.94)
PURPLE_D = (0.4, 0.2, 0.62)
GREEN = (0.45, 0.84, 0.42)
GREEN_D = (0.24, 0.62, 0.32)
JADE = (0.34, 0.78, 0.66)
ORANGE = (1.0, 0.58, 0.18)
YELLOW = (1.0, 0.9, 0.35)
STONE = (0.7, 0.68, 0.66)
STONE_D = (0.5, 0.48, 0.5)
BLUE = (0.3, 0.52, 0.96)
BLUE_D = (0.18, 0.34, 0.74)
PINK = (1.0, 0.66, 0.72)
SKIN = (1.0, 0.86, 0.72)
SKIN_D = (0.94, 0.72, 0.58)


def hexc(c):
    return "#%02x%02x%02x" % tuple(int(max(0.0, min(1.0, v)) * 255 + 0.5) for v in c)


def lt(c, k=0.35):
    return tuple(v + (1.0 - v) * k for v in c)


def dk(c, k=0.25):
    return tuple(v * (1.0 - k) for v in c)


class Draw:
    def __init__(self, size, stroke):
        self.size = size
        self.k = size * 0.5 * 0.82
        self.sw = stroke
        self.cmds = [{"command": "file.new", "params": {"name": "icone", "width": size, "height": size, "units": "Pixels"}}]
        self.stack = [(1.0, 0.0, 0.0, 1.0, 0.0, 0.0)]

    # --- transformations (x à droite, z vers le haut, rotation horaire en degrés)
    def push(self, x=0.0, z=0.0, rot=0.0, s=1.0, sx=None):
        a = math.radians(-rot)
        c, n = math.cos(a) * s, math.sin(a) * s
        fx = sx if sx is not None else 1.0
        m = (c * fx, n * fx, -n, c, x, z)
        p = self.stack[-1]
        self.stack.append((p[0] * m[0] + p[2] * m[1], p[1] * m[0] + p[3] * m[1], p[0] * m[2] + p[2] * m[3], p[1] * m[2] + p[3] * m[3], p[0] * m[4] + p[2] * m[5] + p[4], p[1] * m[4] + p[3] * m[5] + p[5]))

    def pop(self):
        self.stack.pop()

    def scale(self):
        m = self.stack[-1]
        return math.sqrt(abs(m[0] * m[3] - m[1] * m[2]))

    def pt(self, p):
        m = self.stack[-1]
        x = m[0] * p[0] + m[2] * p[1] + m[4]
        z = m[1] * p[0] + m[3] * p[1] + m[5]
        return "%.2f %.2f" % (self.size * 0.5 + x * self.k, self.size * 0.5 - z * self.k)

    def emit(self, d, fill, sw, ink, closed=True, cap="round"):
        self.cmds.append({"command": "path.create", "params": {"d": d, "closed": closed}})
        self.cmds.append({"command": "paint.setFill", "params": {"color": hexc(fill)} if fill is not None else {"none": True}})
        if sw > 0.0:
            self.cmds.append({"command": "paint.setStroke", "params": {"color": hexc(ink)}})
            self.cmds.append({"command": "stroke.set", "params": {"weight": round(sw * self.k * self.scale(), 2), "join": "round", "cap": cap}})
        else:
            self.cmds.append({"command": "paint.setStroke", "params": {"none": True}})

    # --- formes
    def P(self, pts, fill, sw=None, ink=INK, smooth=False):
        """Polygone fermé ; `smooth` arrondit le contour (courbes passant par les points)."""
        sw = self.sw if sw is None else sw
        if not smooth:
            d = "M" + " L".join(self.pt(p) for p in pts) + " Z"
        else:
            n = len(pts)
            d = "M" + self.pt(pts[0])
            for i in range(n):
                p0, p1, p2, p3 = pts[(i - 1) % n], pts[i], pts[(i + 1) % n], pts[(i + 2) % n]
                c1 = (p1[0] + (p2[0] - p0[0]) / 6.0, p1[1] + (p2[1] - p0[1]) / 6.0)
                c2 = (p2[0] - (p3[0] - p1[0]) / 6.0, p2[1] - (p3[1] - p1[1]) / 6.0)
                d += " C%s %s %s" % (self.pt(c1), self.pt(c2), self.pt(p2))
            d += " Z"
        self.emit(d, fill, sw, ink)

    def E(self, x, z, rx, fill, rz=None, rot=0.0, sw=None, ink=INK):
        rz = rx if rz is None else rz
        sw = self.sw if sw is None else sw
        self.push(x, z, rot)
        k = 0.5523
        seg = [((rx, 0), (rx, rz * k), (rx * k, rz), (0, rz)), ((0, rz), (-rx * k, rz), (-rx, rz * k), (-rx, 0)), ((-rx, 0), (-rx, -rz * k), (-rx * k, -rz), (0, -rz)), ((0, -rz), (rx * k, -rz), (rx, -rz * k), (rx, 0))]
        d = "M" + self.pt(seg[0][0])
        for s in seg:
            d += " C%s %s %s" % (self.pt(s[1]), self.pt(s[2]), self.pt(s[3]))
        self.emit(d + " Z", fill, sw, ink)
        self.pop()

    def R(self, x, z, w, h, fill, rot=0.0, sw=None, ink=INK):
        self.push(x, z, rot)
        self.P([(-w / 2, -h / 2), (w / 2, -h / 2), (w / 2, h / 2), (-w / 2, h / 2)], fill, sw, ink)
        self.pop()

    def L(self, pts, col=INK, w=None, smooth=False):
        """Trait ouvert (détails à l'encre, reflets)."""
        w = self.sw * 0.7 if w is None else w
        if smooth and len(pts) > 2:
            d = "M" + self.pt(pts[0])
            n = len(pts)
            for i in range(n - 1):
                p0, p1, p2, p3 = pts[max(i - 1, 0)], pts[i], pts[i + 1], pts[min(i + 2, n - 1)]
                c1 = (p1[0] + (p2[0] - p0[0]) / 6.0, p1[1] + (p2[1] - p0[1]) / 6.0)
                c2 = (p2[0] - (p3[0] - p1[0]) / 6.0, p2[1] - (p3[1] - p1[1]) / 6.0)
                d += " C%s %s %s" % (self.pt(c1), self.pt(c2), self.pt(p2))
        else:
            d = "M" + " L".join(self.pt(p) for p in pts)
        self.emit(d, None, w, col, closed=False)

    def run(self, name):
        cj = os.path.join(OUT, name + ".json")
        json.dump(self.cmds, open(cj, "w"))
        r = subprocess.run(["vectorcraft-cli", "run", "--commands", cj, "--export", os.path.join(OUT, name + ".png"), "--export", os.path.join(OUT, name + ".vectorcraft"), "--scale", "1"], capture_output=True, text=True)
        os.remove(cj)
        if r.returncode != 0 or '"error"' in r.stdout:
            print("ERREUR", name, (r.stdout + r.stderr)[-400:])


def arc(R, th, a0, a1, n=18, cx=0.0, cz=0.0):
    out = []
    for i in range(n + 1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        out.append((cx + math.cos(a) * (R + th * 0.5), cz + math.sin(a) * (R + th * 0.5)))
    for i in range(n, -1, -1):
        a = math.radians(a0 + (a1 - a0) * i / n)
        out.append((cx + math.cos(a) * (R - th * 0.5), cz + math.sin(a) * (R - th * 0.5)))
    return out


def star(n, r1, r2, a0=90.0):
    return [(math.cos(math.radians(a0 + i * 180.0 / n)) * (r1 if i % 2 == 0 else r2), math.sin(math.radians(a0 + i * 180.0 / n)) * (r1 if i % 2 == 0 else r2)) for i in range(n * 2)]


# ------------------------------------------------------------------ éléments réutilisés

def sparkle(d, x, z, s, col=WHITE):
    d.push(x, z)
    d.P(star(4, s, s * 0.3), col, d.sw * 0.6)
    d.pop()


def katana(d, blade=STEEL, guard=GOLD, grip=RED_D, length=1.3, width=0.2):
    w = width * 0.5
    d.P([(-w, 0.0), (w, 0.0), (w, length - 0.26), (-w + 0.03, length)], blade)
    d.P([(-w + 0.045, 0.06), (-0.01, 0.06), (-0.01, length - 0.34), (-w + 0.055, length - 0.14)], lt(blade, 0.6), 0)
    d.R(0.0, -0.3, 0.17, 0.56, grip)
    for k in range(3):
        d.L([(-0.08, -0.12 - k * 0.15), (0.08, -0.2 - k * 0.15)], lt(grip, 0.45), d.sw * 0.5)
    d.E(0.0, -0.62, 0.1, guard)
    d.E(0.0, 0.0, 0.23, guard, rz=0.085)


def arrow(d, length=1.6, head=STEEL, shaft=WOOD, feather=RED):
    h = length * 0.5
    d.R(0.0, -0.05, 0.075, length - 0.36, shaft)
    for s in (-1, 1):
        d.P([(0.0, -h + 0.44), (s * 0.18, -h + 0.3), (s * 0.18, -h + 0.02), (0.0, -h + 0.14)], feather)
    d.P([(-0.17, h - 0.34), (0.0, h), (0.17, h - 0.34), (0.0, h - 0.25)], head)
    d.P([(-0.09, h - 0.3), (-0.01, h - 0.1), (-0.01, h - 0.26)], lt(head, 0.6), 0)


def boot(d, col, sole=WOOD_D, cuff=CREAM):
    d.R(0.1, -0.62, 1.12, 0.14, sole)
    d.P([(-0.42, 0.6), (0.08, 0.6), (0.1, -0.02), (0.34, -0.14), (0.58, -0.26), (0.66, -0.42), (0.62, -0.55), (-0.42, -0.55)], col, smooth=False)
    d.P([(-0.34, 0.5), (-0.2, 0.5), (-0.2, -0.46), (-0.34, -0.46)], lt(col, 0.3), 0)
    d.R(-0.17, 0.62, 0.64, 0.22, cuff)


def flame(d, col, s=1.0):
    d.P([(-0.3 * s, 0.0), (-0.38 * s, 0.42 * s), (-0.14 * s, 0.3 * s), (0.0, 0.9 * s), (0.16 * s, 0.4 * s), (0.36 * s, 0.52 * s), (0.3 * s, 0.0), (0.0, -0.25 * s)], col)


def torso(d, col, trim, w=1.0):
    d.P([(-0.58 * w, 0.6), (-0.28 * w, 0.72), (0.0, 0.52), (0.28 * w, 0.72), (0.58 * w, 0.6), (0.64 * w, 0.18), (0.42 * w, 0.04), (0.42 * w, -0.68), (-0.42 * w, -0.68), (-0.42 * w, 0.04), (-0.64 * w, 0.18)], col)
    d.P([(-0.34 * w, 0.0), (-0.2 * w, 0.0), (-0.2 * w, -0.2), (-0.34 * w, -0.2)], lt(col, 0.35), 0)
    d.R(0.0, -0.36, 0.84 * w, 0.15, trim)


def heart_pts(s=1.0):
    pts = []
    for i in range(24):
        t = math.tau * i / 24
        pts.append((s * 0.05 * 16 * math.sin(t) ** 3, s * 0.05 * (13 * math.cos(t) - 5 * math.cos(2 * t) - 2 * math.cos(3 * t) - math.cos(4 * t)) + 0.06))
    return pts


def heart(d, col, s=1.0):
    d.P(heart_pts(s), col, smooth=True)
    d.L([(-0.52 * s, 0.34 * s), (-0.44 * s, 0.52 * s), (-0.3 * s, 0.58 * s)], lt(col, 0.65), d.sw, smooth=True)


def gem(d, x, z, w, h, col, rot=0.0):
    """Gemme taillée : contour, facettes claires et sombres."""
    d.push(x, z, rot)
    pts = [(0.0, h), (w, h * 0.35), (w * 0.72, -h * 0.72), (0.0, -h), (-w * 0.72, -h * 0.72), (-w, h * 0.35)]
    d.P(pts, col)
    d.P([(0.0, h), (-w, h * 0.35), (-w * 0.4, h * 0.3), (0.0, h * 0.5)], lt(col, 0.5), 0)
    d.P([(0.0, -h), (w * 0.72, -h * 0.72), (w, h * 0.35), (w * 0.4, h * 0.3), (0.0, -h * 0.3)], dk(col, 0.22), 0)
    d.L([(-w * 0.4, h * 0.3), (0.0, h * 0.5), (w * 0.4, h * 0.3), (0.0, -h * 0.3), (-w * 0.4, h * 0.3)], dk(col, 0.4), d.sw * 0.35)
    d.P(pts, None)
    d.pop()


def chain(d, x0, z0, x1, z1, n, col=STEEL):
    ang = math.degrees(math.atan2(x1 - x0, z1 - z0))
    for i in range(n):
        t = i / max(n - 1, 1)
        d.E(x0 + (x1 - x0) * t, z0 + (z1 - z0) * t, 0.09 if i % 2 else 0.05, None, rz=0.15, rot=ang, sw=d.sw * 2.1)
        d.E(x0 + (x1 - x0) * t, z0 + (z1 - z0) * t, 0.09 if i % 2 else 0.05, None, rz=0.15, rot=ang, sw=d.sw * 0.75, ink=col)


def shield_shape(d, col, edge):
    pts = [(-0.66, 0.66), (0.0, 0.8), (0.66, 0.66), (0.62, -0.1), (0.36, -0.56), (0.0, -0.82), (-0.36, -0.56), (-0.62, -0.1)]
    d.P(pts, edge)
    d.P([(x * 0.76, z * 0.76) for x, z in pts], col, d.sw * 0.6)
    d.P([(-0.4, 0.42), (-0.24, 0.46), (-0.24, -0.2), (-0.4, 0.0)], lt(col, 0.4), 0)


def bow(d, col):
    d.L([(-0.04, 0.74), (-0.04, -0.74)], INK, d.sw * 1.1)
    d.L([(-0.04, 0.74), (-0.04, -0.74)], WHITE, d.sw * 0.45)
    d.P(arc(0.82, 0.15, -62, 62, cx=-0.42), col)
    d.R(0.4, 0.0, 0.16, 0.36, LEATHER)
    for s in (-1, 1):
        d.E(-0.04, s * 0.73, 0.08, GOLD)


def roof(d, z, w, col=(0.3, 0.52, 0.6)):
    d.P([(-w, z), (-w * 0.5, z + 0.1), (0.0, z + 0.32), (w * 0.5, z + 0.1), (w, z), (w * 0.92, z - 0.08), (-w * 0.92, z - 0.08)], col)
    d.L([(-w * 0.4, z + 0.08), (0.0, z + 0.22)], lt(col, 0.5), d.sw * 0.5)


# ------------------------------------------------------------------ objets

def i_long_sword(d):
    d.push(-0.3, -0.34, 42)
    katana(d)
    d.pop()


def i_tome(d):
    d.push(0, 0, -10)
    d.R(0.07, -0.06, 1.04, 1.34, CREAM)
    d.R(0.0, 0.0, 1.06, 1.38, PURPLE)
    d.R(-0.44, 0.0, 0.18, 1.38, PURPLE_D)
    d.P([(-0.26, 0.56), (0.42, 0.56), (0.42, 0.44), (-0.26, 0.44)], lt(PURPLE, 0.3), 0)
    d.push(0.08, -0.02)
    d.P(star(4, 0.34, 0.13), GOLD)
    d.E(0.0, 0.0, 0.1, ICE, sw=d.sw * 0.6)
    d.pop()
    d.pop()


def i_ruby(d):
    gem(d, 0.0, 0.0, 0.7, 0.76, RED, 12)
    sparkle(d, -0.5, 0.56, 0.2)


def i_cloth(d):
    torso(d, (0.9, 0.78, 0.54), LEATHER)
    d.L([(0.0, 0.5), (0.0, -0.28)], LEATHER, d.sw * 1.2)
    for z in (0.3, 0.02):
        d.E(0.0, z, 0.07, GOLD, sw=d.sw * 0.6)


def i_cloak(d):
    d.P([(-0.3, 0.72), (0.3, 0.72), (0.76, -0.5), (0.5, -0.74), (0.26, -0.52), (0.0, -0.76), (-0.26, -0.52), (-0.5, -0.74), (-0.76, -0.5)], JADE)
    d.P([(-0.14, 0.62), (0.14, 0.62), (0.26, -0.3), (0.0, -0.52), (-0.26, -0.3)], dk(JADE, 0.22), d.sw * 0.5)
    d.L([(-0.36, 0.4), (-0.56, -0.36)], lt(JADE, 0.5), d.sw * 0.7)
    d.R(0.0, 0.72, 0.74, 0.18, GOLD)
    d.E(0.0, 0.72, 0.1, ICE, sw=d.sw * 0.6)


def i_dagger(d):
    d.push(0.32, -0.36, -40)
    katana(d, length=0.98, width=0.18, grip=LEATHER, guard=STEEL_D)
    d.pop()


def i_sapphire(d):
    gem(d, 0.0, 0.0, 0.52, 0.84, BLUE)
    sparkle(d, -0.5, 0.5, 0.2)


def i_boots(d):
    boot(d, LEATHER)
    d.R(0.38, -0.12, 0.3, 0.09, GOLD, rot=22, sw=d.sw * 0.6)


def i_pickaxe(d):
    d.push(0.0, 0.0, 40)
    d.R(0.0, -0.15, 0.13, 1.5, WOOD)
    d.P(arc(1.1, 0.22, 58, 122, cz=-0.52), STEEL)
    d.L([(-0.4, 0.5), (0.0, 0.62)], lt(STEEL, 0.7), d.sw * 0.5)
    d.R(0.0, 0.58, 0.26, 0.26, STEEL_D)
    d.pop()


def i_scepter(d):
    d.push(0.1, -0.1, 30)
    d.R(0.0, -0.3, 0.12, 1.3, WOOD_D)
    d.R(0.0, 0.26, 0.24, 0.1, GOLD)
    d.E(0.0, 0.54, 0.3, GOLD)
    d.E(0.0, 0.54, 0.19, PURPLE, sw=d.sw * 0.6)
    d.E(-0.06, 0.6, 0.05, WHITE, sw=0)
    d.pop()
    sparkle(d, 0.6, 0.5, 0.17)


def i_boots2(d):
    for k in range(3):
        d.P([(-0.2, 0.5 - k * 0.2), (-0.84 + k * 0.1, 0.64 - k * 0.18), (-0.56, 0.36 - k * 0.14), (-0.2, 0.3 - k * 0.2)], WHITE)
    boot(d, GREEN, cuff=WHITE)


def i_bloodblade(d):
    d.push(-0.28, -0.34, 42)
    katana(d, blade=RED, guard=BLACK, grip=BLACK, length=1.34, width=0.26)
    d.pop()
    d.P([(0.52, -0.14), (0.7, -0.44), (0.64, -0.62), (0.52, -0.68), (0.4, -0.62), (0.34, -0.44)], RED, smooth=True)
    d.E(0.47, -0.5, 0.04, WHITE, sw=0)


def i_fate_edge(d):
    d.push(-0.28, -0.34, 42)
    katana(d, blade=GOLD, guard=RED, grip=RED_D, length=1.34, width=0.22)
    d.pop()
    sparkle(d, 0.5, -0.42, 0.28, YELLOW)
    sparkle(d, -0.56, 0.54, 0.17)


def i_storm_bow(d):
    d.push(-0.04, 0.0, -32)
    bow(d, (0.42, 0.84, 0.95))
    d.push(0.1, 0.0, 90)
    arrow(d, 1.35, head=YELLOW, feather=WHITE)
    d.pop()
    d.pop()
    d.P([(0.66, -0.2), (0.44, -0.5), (0.56, -0.5), (0.46, -0.84), (0.72, -0.44), (0.6, -0.44)], YELLOW, d.sw * 0.7)


def i_archmage(d):
    d.E(0.0, -0.44, 0.82, PURPLE_D, rz=0.2)
    d.P([(-0.48, -0.42), (0.48, -0.42), (0.3, 0.1), (0.36, 0.5), (0.64, 0.74), (0.2, 0.8), (-0.1, 0.4)], PURPLE)
    d.L([(-0.26, -0.1), (-0.06, 0.36)], lt(PURPLE, 0.45), d.sw * 0.8)
    d.P([(-0.5, -0.24), (0.5, -0.24), (0.48, -0.42), (-0.48, -0.42)], GOLD)
    d.push(0.04, 0.06)
    d.P(star(5, 0.17, 0.07), YELLOW, d.sw * 0.5)
    d.pop()


def i_void_staff(d):
    d.push(0.12, -0.1, 28)
    d.R(0.0, -0.32, 0.12, 1.25, BLACK)
    d.R(0.0, 0.12, 0.24, 0.1, GOLD)
    d.P(arc(0.36, 0.14, -40, 220, cz=0.54), PURPLE_D)
    d.E(0.0, 0.54, 0.2, (0.5, 0.46, 1.0))
    d.E(-0.06, 0.6, 0.05, WHITE, sw=0)
    d.pop()
    sparkle(d, 0.62, 0.46, 0.16, ICE)


def i_frost_heart(d):
    heart(d, ICE_D, 1.0)
    gem(d, -0.06, 0.08, 0.26, 0.4, ICE, -12)
    gem(d, 0.28, -0.1, 0.14, 0.24, WHITE, 20)
    sparkle(d, 0.6, 0.6, 0.17)


def i_colossus(d):
    torso(d, (0.86, 0.56, 0.3), GOLD, w=1.08)
    for s in (-1, 1):
        d.E(s * 0.62, 0.52, 0.27, STEEL_D)
        d.E(s * 0.68, 0.6, 0.07, lt(STEEL_D, 0.5), sw=0)
    d.E(0.0, 0.16, 0.24, GOLD)
    d.E(0.0, 0.16, 0.11, RED, sw=d.sw * 0.6)


def i_spirit_veil(d):
    d.P([(-0.52, 0.2), (-0.36, 0.62), (0.0, 0.8), (0.36, 0.62), (0.52, 0.2), (0.68, -0.52), (0.42, -0.76), (0.2, -0.5), (0.0, -0.74), (-0.2, -0.5), (-0.42, -0.76), (-0.68, -0.52)], (0.42, 0.9, 0.8), smooth=True)
    d.L([(-0.34, 0.4), (-0.2, 0.6)], WHITE, d.sw * 0.8)
    for s in (-1, 1):
        d.E(s * 0.19, 0.24, 0.085, BLACK, rz=0.13, sw=0)
        d.E(s * 0.19 - 0.03, 0.28, 0.03, WHITE, sw=0)
    d.R(0.0, -0.14, 0.24, 0.4, WHITE, sw=d.sw * 0.6)
    d.L([(0.0, 0.0), (0.0, -0.28)], RED, d.sw * 0.9)


def i_cleaver(d):
    d.push(0.0, -0.05, 35)
    d.R(0.0, -0.2, 0.14, 1.5, WOOD)
    d.P([(0.06, 0.74), (0.5, 0.88), (0.74, 0.5), (0.68, 0.1), (0.44, -0.08), (0.06, 0.12)], STEEL)
    d.P([(0.5, 0.8), (0.66, 0.5), (0.6, 0.14), (0.46, 0.02), (0.5, 0.42)], lt(STEEL, 0.75), 0)
    d.R(0.0, 0.42, 0.22, 0.68, RED_D)
    d.E(0.0, -0.98, 0.1, GOLD)
    d.pop()


def i_potion(d):
    d.R(0.0, 0.66, 0.2, 0.2, WOOD)
    d.E(0.0, 0.3, 0.32, RED)
    d.E(0.0, -0.3, 0.54, RED)
    d.E(0.0, 0.3, 0.3, RED, sw=0)
    d.L([(-0.3, 0.07), (0.3, 0.07)], INK, d.sw * 1.6)
    d.L([(-0.3, 0.07), (0.3, 0.07)], CREAM, d.sw * 0.8)
    d.L([(-0.34, -0.1), (-0.3, -0.36)], lt(RED, 0.7), d.sw * 1.1, smooth=True)
    d.E(-0.14, 0.4, 0.05, lt(RED, 0.7), sw=0)


# ------------------------------------------------------------------ sorts

def i_k_q(d):
    d.push(-0.32, -0.4, 45)
    katana(d, blade=ICE, guard=GOLD)
    d.pop()
    for x, z, s, r in [(0.46, -0.3, 0.26, 20), (0.16, -0.6, 0.18, -25), (0.66, 0.14, 0.14, 40)]:
        gem(d, x, z, s * 0.55, s, WHITE, r)


def i_k_w(d):
    shield_shape(d, ICE_D, WHITE)
    gem(d, 0.0, 0.0, 0.24, 0.38, ICE)
    sparkle(d, 0.62, 0.66, 0.17)


def i_k_e(d):
    for k in range(3):
        c = [(1.0, 0.62, 0.2), (1.0, 0.8, 0.32), WHITE][k]
        d.push(-0.52 + k * 0.5, 0.0)
        d.P([(-0.3, 0.62), (0.04, 0.62), (0.42, 0.0), (0.04, -0.62), (-0.3, -0.62), (0.08, 0.0)], c)
        d.pop()


def i_k_r(d):
    for k in range(6):
        d.push(0, 0, k * 60)
        d.P([(-0.11, 0.1), (0.0, 0.94), (0.11, 0.1)], ICE)
        d.P([(-0.07, 0.42), (-0.32, 0.68), (-0.04, 0.58)], WHITE, d.sw * 0.6)
        d.P([(0.07, 0.42), (0.32, 0.68), (0.04, 0.58)], WHITE, d.sw * 0.6)
        d.pop()
    d.E(0.0, 0.0, 0.22, WHITE)


def i_l_q(d):
    d.push(0, 0, 45)
    for k in range(2):
        d.P(arc(0.3 + k * 0.22, 0.08, 40, 140, cz=-0.1 - k * 0.3), ICE, d.sw * 0.6)
    arrow(d, 1.7, head=STEEL)
    d.pop()


def i_l_w(d):
    for k, x in enumerate((-0.46, 0.0, 0.46)):
        d.push(x, -0.1 + (0.18 if k == 1 else 0.0), (k - 1) * 14)
        arrow(d, 1.35, head=YELLOW if k == 1 else STEEL, feather=GREEN)
        d.pop()


def i_l_e(d):
    d.P(arc(0.56, 0.22, -40, 220), GREEN)
    d.push(0.44, -0.36, 130)
    d.P([(-0.36, 0.0), (0.0, 0.44), (0.36, 0.0)], GREEN)
    d.pop()
    d.L(arc(0.62, 0.0, 60, 160, n=8)[:9], lt(GREEN, 0.6), d.sw * 0.6)
    sparkle(d, 0.0, 0.0, 0.2)


def i_l_r(d):
    d.push(0.12, 0.12, 45)
    d.push(0, -0.55, 180)
    flame(d, ORANGE, 1.1)
    d.push(0, 0.05, 0, 0.6)
    d.P([(-0.3, 0.0), (0.0, 0.85), (0.3, 0.0), (0.0, -0.25)], YELLOW, d.sw * 0.8)
    d.pop()
    d.pop()
    arrow(d, 1.6, head=GOLD, feather=RED, shaft=WOOD_D)
    d.pop()
    d.push(-0.58, 0.54)
    d.P(star(5, 0.21, 0.09), YELLOW, d.sw * 0.6)
    d.pop()


def i_m_q(d):
    d.push(0, 0, -25)
    d.E(0.0, 0.0, 0.76, None, rz=0.28, sw=d.sw * 2.2)
    d.E(0.0, 0.0, 0.76, None, rz=0.28, sw=d.sw * 0.9, ink=(0.86, 0.64, 1.0))
    d.pop()
    d.E(0.0, 0.0, 0.5, PURPLE)
    d.P(arc(0.36, 0.1, 110, 170), lt(PURPLE, 0.55), 0)
    d.push(0, 0, -25)
    d.L([(-0.76, 0.0), (-0.6, -0.17), (-0.3, -0.26), (0.0, -0.28), (0.3, -0.26), (0.6, -0.17), (0.76, 0.0)], INK, d.sw * 2.2, smooth=True)
    d.L([(-0.76, 0.0), (-0.6, -0.17), (-0.3, -0.26), (0.0, -0.28), (0.3, -0.26), (0.6, -0.17), (0.76, 0.0)], (0.86, 0.64, 1.0), d.sw * 0.9, smooth=True)
    d.pop()
    sparkle(d, 0.6, 0.56, 0.16)


def i_m_w(d):
    d.E(0.0, -0.3, 0.84, PURPLE, rz=0.38)
    d.E(0.0, -0.3, 0.6, PURPLE_D, rz=0.24, sw=d.sw * 0.6)
    for x, s in [(-0.32, 0.7), (0.3, 0.75), (0.0, 1.0)]:
        d.push(x, -0.3, 0, s)
        d.P([(-0.15, 0.0), (0.0, 0.94), (0.15, 0.0)], (0.86, 0.64, 1.0))
        d.L([(-0.05, 0.12), (-0.01, 0.6)], WHITE, d.sw * 0.5)
        d.pop()


def i_m_e(d):
    chain(d, -0.5, -0.4, 0.5, 0.4, 5)
    for s in (-1, 1):
        d.E(s * 0.64, s * 0.52, 0.17, None, sw=d.sw * 2.6)
        d.E(s * 0.64, s * 0.52, 0.17, None, sw=d.sw * 1.2, ink=PURPLE)


def i_m_r(d):
    d.push(-0.1, -0.12)
    d.push(0.3, 0.3, 45)
    flame(d, RED, 1.25)
    d.push(0, 0, 0, 0.65)
    flame(d, ORANGE, 1.25)
    d.pop()
    d.pop()
    d.E(0.0, 0.0, 0.46, PURPLE)
    for x, z, r in [(-0.15, 0.1, 0.12), (0.14, -0.12, 0.09), (-0.05, -0.24, 0.07)]:
        d.E(x, z, r, PURPLE_D, sw=d.sw * 0.5)
    d.pop()
    d.push(-0.58, -0.6)
    d.P(star(6, 0.24, 0.1), YELLOW, d.sw * 0.6)
    d.pop()


def i_b_q(d):
    for k in range(2):
        d.P(arc(0.5 + k * 0.3, 0.1, 200, 340, cz=-0.2), ORANGE if k == 0 else YELLOW, d.sw * 0.7)
    d.push(0.1, 0.18, -30)
    d.R(0.0, -0.2, 0.14, 1.0, WOOD)
    d.R(0.0, 0.42, 0.76, 0.46, STONE)
    d.P([(-0.3, 0.58), (-0.1, 0.58), (-0.1, 0.5), (-0.3, 0.5)], lt(STONE, 0.6), 0)
    d.R(0.0, 0.42, 0.8, 0.13, GOLD, sw=d.sw * 0.7)
    d.pop()


def i_b_w(d):
    d.P([(-0.5, 0.52), (0.1, 0.72), (0.66, 0.36), (0.72, -0.3), (0.3, -0.72), (-0.44, -0.62), (-0.74, -0.06)], STONE)
    d.P([(-0.5, 0.52), (0.1, 0.72), (0.14, 0.3), (-0.3, 0.12), (-0.74, -0.06)], lt(STONE, 0.45), 0)
    d.P([(0.72, -0.3), (0.3, -0.72), (-0.44, -0.62), (0.1, -0.3)], dk(STONE, 0.2), 0)
    d.L([(-0.74, -0.06), (-0.3, 0.12), (0.14, 0.3), (0.1, 0.72)], STONE_D, d.sw * 0.4)
    d.L([(-0.3, 0.12), (0.1, -0.3), (0.72, -0.3)], STONE_D, d.sw * 0.4)
    d.push(0.26, -0.18)
    d.P([(0.0, 0.44), (0.38, 0.0), (0.15, 0.0), (0.15, -0.38), (-0.15, -0.38), (-0.15, 0.0), (-0.38, 0.0)], GOLD)
    d.pop()


def i_b_e(d):
    chain(d, -0.74, -0.74, -0.06, -0.06, 5, STEEL_D)
    d.push(0.22, 0.2, 45)
    d.P(arc(0.42, 0.18, 180, 360), STEEL)
    d.R(0.0, 0.26, 0.17, 0.6, STEEL)
    for s in (-1, 1):
        d.P([(s * 0.42 - 0.22, 0.0), (s * 0.42, 0.36), (s * 0.42 + 0.22, 0.0)], STEEL)
    d.E(0.0, 0.64, 0.1, None, sw=d.sw * 2.2)
    d.E(0.0, 0.64, 0.1, None, sw=d.sw * 0.9, ink=GOLD)
    d.pop()


def i_b_r(d):
    d.P([(-0.88, -0.72), (-0.6, -0.08), (-0.36, -0.36), (-0.1, 0.22), (0.0, -0.72)], STONE_D)
    d.P([(0.0, -0.72), (0.14, 0.36), (0.42, -0.2), (0.62, 0.04), (0.88, -0.72)], STONE)
    d.P([(-0.06, 0.74), (0.12, 0.3), (0.0, 0.26), (0.14, -0.14), (0.02, -0.18), (0.1, -0.74), (-0.1, -0.2), (0.02, -0.16), (-0.14, 0.26), (0.0, 0.3), (-0.2, 0.74)], ORANGE, d.sw * 0.7)
    d.push(0.54, 0.56)
    d.P(star(6, 0.27, 0.11), YELLOW, d.sw * 0.6)
    d.pop()


# ------------------------------------------------------------------ symboles

def i_blink(d):
    d.P([(0.2, 0.88), (-0.44, 0.02), (-0.06, 0.02), (-0.28, -0.88), (0.46, 0.16), (0.06, 0.16)], YELLOW)
    d.P([(0.1, 0.62), (-0.26, 0.1), (-0.14, 0.1)], WHITE, 0)
    sparkle(d, -0.56, 0.6, 0.18)
    sparkle(d, 0.56, -0.54, 0.14)


def i_heal(d):
    heart(d, GREEN, 1.05)
    d.P([(-0.1, 0.38), (0.1, 0.38), (0.1, 0.18), (0.3, 0.18), (0.3, -0.02), (0.1, -0.02), (0.1, -0.22), (-0.1, -0.22), (-0.1, -0.02), (-0.3, -0.02), (-0.3, 0.18), (-0.1, 0.18)], WHITE, d.sw * 0.7)


def i_gold(d):
    d.E(0.0, 0.0, 0.8, GOLD_D)
    d.E(0.0, 0.0, 0.62, GOLD, sw=d.sw * 0.6)
    d.L(arc(0.5, 0.0, 110, 165, n=6)[:7], lt(GOLD, 0.7), d.sw * 0.9)
    d.R(0.0, 0.0, 0.3, 0.3, (0.52, 0.32, 0.08))
    sparkle(d, 0.56, 0.6, 0.17)


def i_gear(d):
    pts = []
    n = 8
    for i in range(n):
        for da, r in [(-0.36, 0.56), (-0.22, 0.82), (0.22, 0.82), (0.36, 0.56)]:
            a = math.tau * i / n + da * (math.tau / n) * 0.9
            pts.append((math.cos(a) * r, math.sin(a) * r))
    d.P(pts, STEEL)
    d.E(0.0, 0.0, 0.4, STEEL_D, sw=d.sw * 0.6)
    d.E(0.0, 0.0, 0.2, CREAM)


def i_skull(d):
    d.R(0.0, -0.44, 0.56, 0.42, WHITE)
    d.E(0.0, 0.14, 0.64, WHITE, rz=0.58)
    d.R(0.0, -0.3, 0.5, 0.2, WHITE, sw=0)
    for s in (-1, 1):
        d.E(s * 0.25, 0.06, 0.16, BLACK, rz=0.19, sw=0)
    d.P([(0.0, -0.1), (0.08, -0.3), (-0.08, -0.3)], BLACK, 0)
    for k in range(3):
        d.L([(-0.16 + k * 0.16, -0.44), (-0.16 + k * 0.16, -0.62)], INK, d.sw * 0.5)
    d.L([(-0.4, 0.44), (-0.22, 0.6)], (1.0, 1.0, 1.0), d.sw * 0.8)


def i_swords(d):
    d.push(-0.36, -0.42, 40)
    katana(d, length=1.24)
    d.pop()
    d.push(0.36, -0.42, -40)
    katana(d, length=1.24, grip=BLUE_D)
    d.pop()


def i_minion(d):
    d.R(0.0, -0.68, 0.52, 0.28, RED)
    d.E(0.0, -0.22, 0.42, SKIN)
    for s in (-1, 1):
        d.E(s * 0.15, -0.24, 0.05, BLACK, rz=0.08, sw=0)
        d.E(s * 0.27, -0.36, 0.07, PINK, rz=0.04, sw=0)
    d.P([(-0.9, 0.0), (0.0, 0.68), (0.9, 0.0), (0.62, -0.12), (-0.62, -0.12)], (0.97, 0.84, 0.48))
    d.L([(-0.5, 0.16), (-0.1, 0.48)], lt((0.97, 0.84, 0.48), 0.6), d.sw * 0.7)


def i_lock(d):
    d.E(0.0, 0.26, 0.34, None, rz=0.42, sw=d.sw * 3.0)
    d.E(0.0, 0.26, 0.34, None, rz=0.42, sw=d.sw * 1.5, ink=STEEL)
    d.R(0.0, -0.3, 1.04, 0.82, GOLD)
    d.P([(-0.42, 0.0), (-0.28, 0.0), (-0.28, -0.56), (-0.42, -0.56)], lt(GOLD, 0.55), 0)
    d.E(0.0, -0.2, 0.12, BLACK, sw=0)
    d.R(0.0, -0.38, 0.1, 0.24, BLACK, sw=0)


def i_clock(d):
    d.E(0.0, 0.0, 0.82, WOOD)
    d.E(0.0, 0.0, 0.64, CREAM, sw=d.sw * 0.6)
    d.L([(0.0, 0.0), (0.0, 0.44)], INK, d.sw * 1.0)
    d.L([(0.0, 0.0), (0.32, 0.0)], INK, d.sw * 1.0)
    d.E(0.0, 0.0, 0.09, RED, sw=d.sw * 0.5)


def i_torii(d):
    for s in (-1, 1):
        d.R(s * 0.46, -0.2, 0.18, 1.24, RED, rot=-s * 3)
        d.R(s * 0.48, -0.8, 0.26, 0.13, BLACK)
    d.R(0.0, 0.22, 1.32, 0.13, RED)
    d.R(0.0, 0.38, 0.17, 0.24, GOLD, sw=d.sw * 0.7)
    d.P([(-0.92, 0.62), (-0.76, 0.46), (0.76, 0.46), (0.92, 0.62), (0.92, 0.7), (0.0, 0.6), (-0.92, 0.7)], RED)
    d.P([(-0.96, 0.7), (0.0, 0.6), (0.96, 0.7), (0.98, 0.82), (0.0, 0.72), (-0.98, 0.82)], BLACK)


def i_ward(d):
    """Balise de vision : lanterne de guet dont la flamme est un œil."""
    d.R(0.0, -0.76, 0.74, 0.16, STONE_D)
    d.R(0.0, -0.48, 0.26, 0.44, STONE)
    d.R(0.0, -0.04, 0.8, 0.52, lt(STONE, 0.35))
    d.P([(-0.3, -0.04), (-0.12, 0.12), (0.0, 0.15), (0.12, 0.12), (0.3, -0.04), (0.12, -0.2), (0.0, -0.23), (-0.12, -0.2)], YELLOW, d.sw * 0.7, smooth=True)
    d.E(0.0, -0.04, 0.12, BLUE, sw=d.sw * 0.5)
    d.E(0.0, -0.04, 0.05, BLACK, sw=0)
    d.E(-0.04, 0.0, 0.03, WHITE, sw=0)
    roof(d, 0.3, 0.72, RED)
    d.E(0.0, 0.7, 0.09, GOLD)
    sparkle(d, 0.62, 0.72, 0.15)
    sparkle(d, -0.66, 0.5, 0.11)


ICONS = [
    i_long_sword, i_tome, i_ruby, i_cloth, i_cloak, i_dagger, i_sapphire, i_boots,
    i_pickaxe, i_scepter, i_boots2, i_bloodblade, i_fate_edge, i_storm_bow, i_archmage, i_void_staff,
    i_frost_heart, i_colossus, i_spirit_veil, i_cleaver, i_potion,
    i_k_q, i_k_w, i_k_e, i_k_r, i_l_q, i_l_w, i_l_e, i_l_r,
    i_m_q, i_m_w, i_m_e, i_m_r, i_b_q, i_b_w, i_b_e, i_b_r,
    i_blink, i_heal, i_gold, i_gear, i_skull, i_swords, i_minion, i_lock, i_clock, i_torii, i_ward,
]

# ------------------------------------------------------------------ portraits (style manga)


def face(d, skin, eye, brow=BLACK, angry=False):
    d.R(0.0, -0.36, 0.26, 0.3, dk(skin, 0.12))
    for s in (-1, 1):
        d.E(s * 0.47, 0.08, 0.09, skin, rz=0.12)
    d.E(0.0, 0.12, 0.48, skin, rz=0.5)
    d.P(arc(0.4, 0.1, 200, 250, cz=0.12), dk(skin, 0.1), 0)
    for s in (-1, 1):
        x = s * 0.2
        d.E(x, 0.06, 0.105, WHITE, rz=0.14, sw=d.sw * 0.6)
        d.E(x + 0.01 * s, 0.045, 0.078, eye, rz=0.115, sw=0)
        d.E(x + 0.01 * s, 0.03, 0.04, BLACK, rz=0.065, sw=0)
        d.E(x - 0.03, 0.105, 0.03, WHITE, sw=0)
        d.L([(x - 0.13, 0.17), (x, 0.22), (x + 0.13, 0.17)], INK, d.sw * 0.9, smooth=True)
        if angry:
            d.L([(x - s * 0.14, 0.24), (x + s * 0.12, 0.36)], brow, d.sw * 1.3)
        else:
            d.L([(x - 0.12, 0.31), (x, 0.34), (x + 0.12, 0.31)], brow, d.sw * 0.8, smooth=True)
        d.E(s * 0.3, -0.1, 0.08, PINK, rz=0.045, sw=0)
    d.L([(-0.07, -0.19), (0.0, -0.22), (0.07, -0.19)], INK, d.sw * 0.7, smooth=True)


def shoulders(d, col, trim=None):
    d.P([(-0.98, -1.25), (-0.92, -0.72), (-0.6, -0.5), (-0.2, -0.44), (0.2, -0.44), (0.6, -0.5), (0.92, -0.72), (0.98, -1.25)], col)
    if trim is not None:
        d.P([(-0.24, -0.42), (0.0, -0.86), (0.24, -0.42), (0.12, -0.42), (0.0, -0.66), (-0.12, -0.42)], trim, d.sw * 0.7)


def p_kaelen(d):
    blue, blue_d = (0.26, 0.56, 0.95), (0.16, 0.36, 0.76)
    shoulders(d, (0.86, 0.9, 0.96), blue)
    for s in (-1, 1):
        d.push(s * 0.74, -0.7, s * 14)
        for k in range(3):
            d.R(0.0, -0.12 - k * 0.16, 0.5 + k * 0.03, 0.18, blue)
            d.L([(-0.22, -0.18 - k * 0.16), (0.22, -0.18 - k * 0.16)], GOLD, d.sw * 0.5)
        d.pop()
    # couvre-nuque du casque, derrière la tête
    d.P([(-0.74, 0.3), (-0.84, -0.26), (-0.5, -0.4), (0.5, -0.4), (0.84, -0.26), (0.74, 0.3)], blue_d)
    face(d, SKIN, (0.3, 0.45, 0.8))
    for s in (-1, 1):
        d.P([(s * 0.1, 0.72), (s * 0.5, 1.2), (s * 0.3, 0.7)], GOLD)
    d.P([(-0.6, 0.3), (-0.56, 0.62), (-0.3, 0.86), (0.0, 0.92), (0.3, 0.86), (0.56, 0.62), (0.6, 0.3)], blue, smooth=False)
    d.L([(-0.4, 0.62), (-0.22, 0.8)], lt(blue, 0.55), d.sw)
    d.P([(-0.72, 0.24), (0.0, 0.42), (0.72, 0.24), (0.66, 0.36), (0.0, 0.54), (-0.66, 0.36)], blue_d)
    d.E(0.0, 0.66, 0.1, RED)


def p_lyra(d):
    hair, hair_d = (0.52, 0.32, 0.22), (0.38, 0.22, 0.16)
    # arc et carquois derrière
    d.P(arc(1.1, 0.1, 115, 215, cx=0.1, cz=-0.2), RED)
    for k in range(3):
        d.L([(0.58 + k * 0.09, -0.6), (0.72 + k * 0.09, 0.3)], INK, d.sw * 1.7)
        d.L([(0.58 + k * 0.09, -0.6), (0.72 + k * 0.09, 0.3)], WOOD, d.sw * 0.7)
        d.P([(0.66 + k * 0.09, 0.2), (0.78 + k * 0.09, 0.26), (0.76 + k * 0.09, 0.46), (0.68 + k * 0.09, 0.4)], WHITE, d.sw * 0.6)
    # cheveux derrière et queue de cheval
    d.P([(0.3, 0.7), (0.66, 0.76), (0.86, 0.44), (0.8, 0.0), (0.6, -0.3), (0.5, 0.2)], hair, smooth=True)
    d.P([(-0.56, 0.4), (-0.6, -0.3), (-0.36, -0.5), (0.36, -0.5), (0.6, -0.3), (0.56, 0.4), (0.0, 0.7)], hair_d, smooth=True)
    shoulders(d, WHITE, (1.0, 0.82, 0.4))
    d.R(0.0, -1.06, 1.3, 0.2, (1.0, 0.82, 0.4))
    face(d, SKIN, (0.36, 0.3, 0.7))
    d.P([(-0.54, 0.1), (-0.56, 0.5), (-0.3, 0.74), (0.04, 0.8), (0.36, 0.7), (0.56, 0.44), (0.52, 0.1), (0.4, 0.36), (0.16, 0.48), (-0.02, 0.34), (-0.2, 0.5), (-0.4, 0.34)], hair)
    d.L([(-0.3, 0.56), (-0.1, 0.68)], lt(hair, 0.4), d.sw)
    d.E(0.46, 0.66, 0.08, RED)


def p_morvane(d):
    hair, hair_d = (0.6, 0.36, 0.86), (0.42, 0.22, 0.66)
    d.P([(-0.6, 0.5), (-0.74, -0.2), (-0.7, -0.9), (-0.3, -0.9), (0.3, -0.9), (0.7, -0.9), (0.74, -0.2), (0.6, 0.5), (0.0, 0.74)], hair_d, smooth=True)
    shoulders(d, WHITE, hair)
    d.P([(-0.3, 0.7), (-0.2, 1.3), (0.0, 1.42), (0.2, 1.3), (0.3, 0.7)], BLACK, smooth=False)
    d.L([(-0.12, 0.86), (-0.06, 1.24)], lt(BLACK, 0.3), d.sw)
    face(d, (1.0, 0.9, 0.82), (0.56, 0.3, 0.8))
    d.P([(-0.54, 0.0), (-0.56, 0.5), (-0.3, 0.72), (0.0, 0.78), (0.3, 0.72), (0.56, 0.5), (0.54, 0.0), (0.42, 0.4), (0.0, 0.54), (-0.42, 0.4)], hair)
    d.L([(-0.3, 0.52), (-0.1, 0.64)], lt(hair, 0.45), d.sw)
    d.R(0.0, 0.72, 0.66, 0.12, hair_d)
    d.E(0.0, 0.72, 0.07, GOLD, sw=d.sw * 0.6)


def p_brakk(d):
    oni, hair = (0.92, 0.3, 0.24), (0.5, 0.3, 0.2)
    d.P([(-0.7, 0.3), (-0.84, 0.74), (-0.5, 0.66), (-0.3, 0.98), (0.0, 0.76), (0.3, 0.98), (0.5, 0.66), (0.84, 0.74), (0.7, 0.3), (0.6, -0.2), (-0.6, -0.2)], hair)
    shoulders(d, (0.96, 0.56, 0.22), GOLD)
    for s in (-1, 1):
        d.P([(s * 0.62, -0.5), (s * 0.76, -0.06), (s * 0.9, -0.5)], GOLD)
        d.R(s * 0.76, -0.66, 0.6, 0.3, STONE)
        d.L([(s * 0.76 - 0.22, -0.58), (s * 0.76 + 0.1, -0.58)], lt(STONE, 0.6), d.sw * 0.7)
    for s in (-1, 1):
        d.P([(s * 0.2, 0.52), (s * 0.44, 1.06), (s * 0.44, 0.46)], CREAM)
    face(d, oni, YELLOW, angry=True)
    d.P([(-0.2, -0.16), (0.2, -0.16), (0.16, -0.3), (-0.16, -0.3)], WHITE, d.sw * 0.6)
    for s in (-1, 1):
        d.P([(s * 0.2, -0.3), (s * 0.15, -0.06), (s * 0.08, -0.3)], WHITE, d.sw * 0.6)


PORTRAITS = [p_kaelen, p_lyra, p_morvane, p_brakk]

for i, fn in enumerate(ICONS):
    name = "icone_%02d" % i
    if ONLY and name not in ONLY and str(i) not in ONLY:
        continue
    d = Draw(256, 0.085)
    fn(d)
    d.run(name)
for i, fn in enumerate(PORTRAITS):
    name = "portrait_%d" % i
    if ONLY and name not in ONLY:
        continue
    d = Draw(512, 0.05)
    d.push(0.0, -0.12, 0.0, 0.8)
    fn(d)
    d.pop()
    d.run(name)
print("DESSINS OK")
