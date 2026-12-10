# Sculpte les modèles du jeu avec Blender et les exporte pour Epicube MOBA.
# Thème : cartoon chaleureux d'inspiration japonaise (cerisiers, pagodes, torii, lanternes de pierre).
#
# Utilisation :
#   /Applications/Blender.app/Contents/MacOS/Blender -b --python tools/blender/creer_modeles.py -- assets/modeles_blender
#
# Chaque modèle est exporté en .fmsh (format binaire simple lu par le client) :
#   "FMSH", nb sommets (u32), nb indices (u32), sommets (position, normale, couleur : 9 float32), indices (u32).
# La couleur de sommet contient la teinte et l'occlusion ambiante cuite.
# Un fichier .blend par modèle est aussi enregistré pour pouvoir le retoucher à la main.
import bpy
import bmesh
import math
import os
import random
import struct
import sys
from mathutils import Vector, noise
from mathutils.bvhtree import BVHTree

OUT = sys.argv[sys.argv.index("--") + 1] if "--" in sys.argv else "assets/modeles_blender"
os.makedirs(OUT, exist_ok=True)

# Repère du jeu : x vers l'avant, y vers le haut, z vers la droite. Blender : z vers le haut.
SKIN = (0.96, 0.8, 0.66)
STEEL = (0.66, 0.7, 0.78)
STEEL_D = (0.36, 0.38, 0.46)
GOLD = (1.0, 0.8, 0.25)
LEATHER = (0.34, 0.22, 0.15)
DARK = (0.13, 0.12, 0.16)
WOOD = (0.5, 0.32, 0.18)
RED = (0.84, 0.17, 0.13)
BLACK = (0.1, 0.09, 0.11)
WHITE = (0.98, 0.96, 0.92)
STONE = (0.78, 0.74, 0.68)
HAIR = (0.1, 0.08, 0.12)


def reset():
    bpy.ops.wm.read_factory_settings(use_empty=True)


def paint(obj, fn):
    """Remplit l'attribut de couleur « Col » ; fn(polygone, sommet, co) -> (r, v, b)."""
    me = obj.data
    col = me.color_attributes.get("Col") or me.color_attributes.new("Col", "FLOAT_COLOR", "CORNER")
    for poly in me.polygons:
        for li in poly.loop_indices:
            v = me.vertices[me.loops[li].vertex_index]
            c = fn(poly, v, v.co)
            col.data[li].color = (c[0], c[1], c[2], 1.0)


def solid(obj, color, jitter=0.0):
    r = random.Random(hash(obj.name) & 0xFFFF)
    k = 1.0 + (r.random() - 0.5) * 2.0 * jitter
    paint(obj, lambda p, v, co: (color[0] * k, color[1] * k, color[2] * k))
    return obj


def bevel(obj, width, segments=1):
    m = obj.modifiers.new("biseau", "BEVEL")
    m.width = width
    m.segments = segments
    m.limit_method = "ANGLE"
    return obj


def G(x, y, z):
    return Vector((x, -z, y))


def _finish(o, size, color, bev, jitter):
    o.scale = size
    bpy.context.view_layer.objects.active = o
    bpy.ops.object.transform_apply(location=False, rotation=False, scale=True)
    solid(o, color, jitter)
    if bev > 0:
        bevel(o, bev)
    return o


def ell(c, r, color, sub=2, jitter=0.0, yaw=0.0, pitch=0.0, roll=0.0):
    """Ellipsoïde : r = (avant, haut, droite)."""
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=sub, radius=1.0, location=G(*c), rotation=(roll, -pitch, yaw))
    return _finish(bpy.context.object, (r[0], r[2], r[1]), color, 0.0, jitter)


def cyl(c, r1, r2, h, color, segs=10, bev=0.0, pitch=0.0, roll=0.0, yaw=0.0, jitter=0.0):
    """Tronc de cône d'axe vertical (r1 en bas, r2 en haut), centré en c."""
    bpy.ops.mesh.primitive_cone_add(vertices=segs, radius1=r1, radius2=r2, depth=h, location=G(*c), rotation=(roll, -pitch, yaw))
    return _finish(bpy.context.object, (1, 1, 1), color, bev, jitter)


def bx(c, size, color, bev=0.02, yaw=0.0, pitch=0.0, roll=0.0, jitter=0.0):
    """Pavé : size = (avant, haut, droite)."""
    bpy.ops.mesh.primitive_cube_add(size=1, location=G(*c), rotation=(roll, -pitch, yaw))
    return _finish(bpy.context.object, (size[0], size[2], size[1]), color, bev, jitter)


def mul(c, k):
    return (c[0] * k, c[1] * k, c[2] * k)


def face(y, x=0.2, gap=0.085, size=0.07):
    """Grands yeux de style manga : blanc, iris sombre, reflet."""
    for s in (-1, 1):
        bx((x, y, s * gap), (0.03, size * 1.25, size), WHITE, bev=0.0)
        bx((x + 0.012, y - 0.005, s * gap), (0.03, size * 0.95, size * 0.7), (0.12, 0.1, 0.2), bev=0.0)
        bx((x + 0.022, y + size * 0.3, s * gap - 0.012), (0.02, size * 0.3, size * 0.25), WHITE, bev=0.0)


def join_all():
    objs = [o for o in bpy.context.scene.objects if o.type == "MESH"]
    for o in objs:
        bpy.context.view_layer.objects.active = o
        for m in list(o.modifiers):
            bpy.ops.object.modifier_apply(modifier=m.name)
    bpy.ops.object.select_all(action="DESELECT")
    for o in objs:
        o.select_set(True)
    bpy.context.view_layer.objects.active = objs[0]
    if len(objs) > 1:
        bpy.ops.object.join()
    o = bpy.context.view_layer.objects.active
    bpy.ops.object.transform_apply(location=True, rotation=True, scale=True)
    bm = bmesh.new()
    bm.from_mesh(o.data)
    bmesh.ops.recalc_face_normals(bm, faces=bm.faces)
    bm.to_mesh(o.data)
    bm.free()
    o.data.update()
    return o


RAYS = []
_r = random.Random(7)
while len(RAYS) < 28:
    d = Vector((_r.uniform(-1, 1), _r.uniform(-1, 1), _r.uniform(-1, 1)))
    if 0.05 < d.length <= 1.0:
        RAYS.append(d.normalized())


def export(obj, name, ao_dist=1.5, ground=True, ao_min=0.45):
    """Triangule, cuit l'occlusion ambiante par lancer de rayons et écrit le fichier .fmsh."""
    dg = bpy.context.evaluated_depsgraph_get()
    tree = BVHTree.FromObject(obj, dg)
    me = obj.data
    me.calc_loop_triangles()
    col = me.color_attributes.get("Col")
    verts = []
    for tri in me.loop_triangles:
        fn = tri.normal
        for li in tri.loops:
            v = me.vertices[me.loops[li].vertex_index]
            p = v.co
            origin = p + fn * 0.012
            hits = 0.0
            for d in RAYS:
                if d.dot(fn) < 0:
                    d = -d
                if tree.ray_cast(origin, d, ao_dist)[0] is not None:
                    hits += 1.0
                elif ground and d.z < -0.05 and origin.z / -d.z < ao_dist:
                    hits += 0.7
            ao = ao_min + (1.0 - ao_min) * (1.0 - hits / len(RAYS))
            c = col.data[li].color if col else (1, 1, 1, 1)
            verts.append((p.x, p.z, -p.y, fn.x, fn.z, -fn.y, c[0] * ao, c[1] * ao, c[2] * ao))
    path = os.path.join(OUT, name + ".fmsh")
    with open(path, "wb") as f:
        f.write(b"FMSH")
        f.write(struct.pack("<II", len(verts), len(verts)))
        for v in verts:
            f.write(struct.pack("<9f", *v))
        f.write(struct.pack("<%dI" % len(verts), *range(len(verts))))
    bpy.ops.wm.save_as_mainfile(filepath=os.path.abspath(os.path.join(OUT, name + ".blend")))
    print("exporté : %s (%d triangles)" % (path, len(verts) // 3))


def finish(name, ao_dist=0.38, ground=False):
    export(join_all(), name, ao_dist=ao_dist, ground=ground)


# ================================================================== décor

# ---- Rochers taillés (la mousse est ajoutée par le jeu sur le dessus)
def make_rock(name, seed, squash, rough):
    reset()
    bpy.ops.mesh.primitive_ico_sphere_add(subdivisions=4, radius=0.5)
    o = bpy.context.object
    off = Vector((seed * 1.31, seed * 0.73, seed * 2.17))
    for v in o.data.vertices:
        d = v.co.normalized()
        n1 = noise.noise(d * 1.3 + off)
        n2 = noise.noise(d * 3.1 + off * 2.0)
        cell = noise.voronoi(d * 2.2 + off, distance_metric="DISTANCE", exponent=2.5)[0][0]
        r = 0.5 * (1.0 + rough * 0.4 * n1 + rough * 0.15 * n2 - rough * 0.35 * (0.5 - min(cell, 0.5)))
        q = d * r
        q.z *= squash
        cut = -0.2 * squash
        if q.z < cut:
            q.z = cut + (q.z - cut) * 0.15
        v.co = q
    m = o.modifiers.new("decimer", "DECIMATE")
    m.ratio = 0.2
    bpy.ops.object.modifier_apply(modifier=m.name)
    r = random.Random(seed)
    tints = {p.index: 0.84 + r.random() * 0.28 for p in o.data.polygons}
    paint(o, lambda p, v, co: (tints[p.index],) * 3)
    export(o, name, ao_dist=0.6, ao_min=0.55)


make_rock("rocher_1", 3, 0.85, 1.0)
make_rock("rocher_2", 8, 0.62, 1.25)
make_rock("rocher_3", 15, 1.0, 0.85)

# ---- Cerisier en fleurs (hauteur 1, base au sol)
reset()
rnd = random.Random(42)
BARK = (0.36, 0.22, 0.16)
cyl((0.0, 0.16, 0.0), 0.07, 0.05, 0.32, BARK, segs=7)
cyl((0.03, 0.42, 0.02), 0.05, 0.04, 0.26, BARK, segs=7, pitch=0.25)
for a in (0.4, 2.5, 4.4):
    cyl((math.cos(a) * 0.1, 0.56, math.sin(a) * 0.1), 0.03, 0.02, 0.3, BARK, segs=5, pitch=-math.cos(a) * 0.8, roll=-math.sin(a) * 0.8)
PINKS = [(1.0, 0.56, 0.72), (1.0, 0.68, 0.8), (1.0, 0.8, 0.88), (0.98, 0.48, 0.66)]
blobs = [(0.0, 0.76, 0.0, 0.3), (0.2, 0.68, 0.12, 0.2), (-0.2, 0.7, -0.08, 0.21), (0.05, 0.66, -0.24, 0.19), (-0.08, 0.64, 0.24, 0.19), (0.12, 0.88, -0.06, 0.18), (-0.13, 0.86, 0.1, 0.17)]
for k, (x, y, z, r) in enumerate(blobs):
    ell((x, y, z), (r, r * 0.78, r), PINKS[k % len(PINKS)], sub=1, yaw=rnd.random() * 3.0)
finish("sapin", ao_dist=0.2)

# ---- Bosquet de bambous (hauteur environ 4,5 m)
reset()
rnd = random.Random(5)
BAM = (0.5, 0.74, 0.28)
LEAF = (0.32, 0.66, 0.2)
for k in range(6):
    a = k * 1.05 + rnd.random() * 0.5
    rad = 0.15 + rnd.random() * 0.4
    h = 3.2 + rnd.random() * 1.6
    lx, lz = rnd.uniform(-0.07, 0.07), rnd.uniform(-0.07, 0.07)
    x, z = math.cos(a) * rad, math.sin(a) * rad
    segs = 5
    for s in range(segs):
        y0 = h * s / segs
        cyl((x + lx * y0, y0 + h / segs * 0.5, z + lz * y0), 0.065, 0.06, h / segs * 0.96, mul(BAM, 0.9 + 0.2 * rnd.random()), segs=6)
        cyl((x + lx * y0, y0 + 0.02, z + lz * y0), 0.075, 0.075, 0.04, mul(BAM, 0.7), segs=6)
    for j in range(3):
        b = rnd.random() * 6.28
        ell((x + lx * h + math.cos(b) * 0.25, h - 0.1 - j * 0.35, z + lz * h + math.sin(b) * 0.25), (0.42, 0.1, 0.2), mul(LEAF, 0.85 + 0.3 * rnd.random()), sub=1, yaw=b, pitch=-0.3)
finish("bambou", ao_dist=0.3)

# ---- Portique torii (largeur environ 5 m, hauteur 4 m)
reset()
for s in (-1, 1):
    cyl((s * 1.7, 0.12, 0.0), 0.3, 0.26, 0.24, BLACK, segs=10, bev=0.02)
    cyl((s * 1.7, 1.95, 0.0), 0.19, 0.16, 3.5, RED, segs=10)
bx((0.0, 3.0, 0.0), (4.1, 0.24, 0.26), RED, bev=0.03)
bx((0.0, 3.3, 0.0), (0.3, 0.42, 0.1), mul(GOLD, 0.9), bev=0.02)
bx((0.0, 3.56, 0.0), (4.5, 0.2, 0.34), RED, bev=0.03)
bx((0.0, 3.8, 0.0), (5.1, 0.26, 0.5), BLACK, bev=0.04)
for s in (-1, 1):
    bx((s * 2.62, 3.9, 0.0), (0.5, 0.24, 0.5), BLACK, bev=0.04, pitch=s * 0.35)
finish("torii", ao_dist=0.6, ground=True)

# ---- Lanterne de pierre (la flamme est ajoutée par le jeu à 1,72 m)
reset()
cyl((0.0, 0.1, 0.0), 0.5, 0.44, 0.2, STONE, segs=6, bev=0.02)
cyl((0.0, 0.26, 0.0), 0.3, 0.26, 0.12, mul(STONE, 0.85), segs=6)
cyl((0.0, 0.8, 0.0), 0.15, 0.13, 0.98, STONE, segs=8)
cyl((0.0, 1.36, 0.0), 0.26, 0.48, 0.16, mul(STONE, 0.9), segs=6, bev=0.02)
for k in range(4):
    a = k / 4 * math.tau + math.tau / 8
    bx((math.cos(a) * 0.27, 1.72, math.sin(a) * 0.27), (0.08, 0.56, 0.08), STONE, bev=0.01)
cyl((0.0, 2.02, 0.0), 0.46, 0.4, 0.08, mul(STONE, 0.9), segs=6)
cyl((0.0, 2.24, 0.0), 0.78, 0.14, 0.4, mul(STONE, 0.72), segs=6, bev=0.02)
ell((0.0, 2.52, 0.0), (0.12, 0.15, 0.12), STONE, sub=1)
finish("lanterne_pierre", ao_dist=0.5, ground=True)

# ---- Tourelle : pagode à trois étages (le cristal du jeu flotte au-dessus, à 5,6 m)
reset()
rnd = random.Random(1234)
ROOF = (0.17, 0.22, 0.3)
cyl((0.0, 0.18, 0.0), 1.6, 1.5, 0.36, mul(STONE, 0.8), segs=8, bev=0.04)
cyl((0.0, 0.48, 0.0), 1.34, 1.28, 0.26, STONE, segs=8, bev=0.03)
tiers = [(0.6, 1.0, 1.7, 1.85, 1.05, 0.42), (2.02, 0.8, 1.3, 1.5, 0.82, 0.36), (3.18, 0.7, 0.98, 1.22, 0.3, 0.46)]
for ti, (y0, hb, wb, r1, r2, hr) in enumerate(tiers):
    bx((0.0, y0 + hb / 2, 0.0), (wb, hb, wb), RED, bev=0.03)
    # Panneaux clairs et montants sombres
    for k in range(4):
        a = k / 4 * math.tau
        bx((math.cos(a) * wb * 0.5, y0 + hb * 0.5, math.sin(a) * wb * 0.5), (0.04, hb * 0.62, wb * 0.5), WHITE, bev=0.0, yaw=-a)
        ca = a + math.tau / 8
        bx((math.cos(ca) * wb * 0.7, y0 + hb * 0.5, math.sin(ca) * wb * 0.7), (0.12, hb, 0.12), mul(RED, 0.7), bev=0.01, yaw=-ca)
    # Toit à quatre pans, coins relevés
    yr = y0 + hb
    cyl((0.0, yr + hr / 2, 0.0), r1, r2, hr, ROOF, segs=4, yaw=math.tau / 8, bev=0.02)
    cyl((0.0, yr + 0.03, 0.0), r1 * 1.02, r1 * 1.02, 0.07, mul(RED, 0.85), segs=4, yaw=math.tau / 8)
    for k in range(4):
        a = k / 4 * math.tau + math.tau / 8
        bx((math.cos(a) * r1 * 0.97, yr + 0.12, math.sin(a) * r1 * 0.97), (0.36, 0.1, 0.16), ROOF, bev=0.02, yaw=-a, pitch=0.5)
        ell((math.cos(a) * r1 * 1.08, yr + 0.22, math.sin(a) * r1 * 1.08), (0.07, 0.07, 0.07), GOLD, sub=1)
cyl((0.0, 4.22, 0.0), 0.2, 0.16, 0.26, GOLD, segs=8)
cyl((0.0, 4.5, 0.0), 0.3, 0.3, 0.08, GOLD, segs=8)
tower = join_all()
export(tower, "tourelle", ao_dist=0.8, ao_min=0.5)

# ================================================================== personnages

# ---- Jambe (origine au sol) : hakama et sandale
reset()
bx((0.07, 0.04, 0.0), (0.34, 0.06, 0.18), (0.75, 0.62, 0.4), bev=0.02)     # semelle de paille
bx((0.05, 0.11, 0.0), (0.26, 0.1, 0.15), WHITE, bev=0.03)                   # chaussette tabi
cyl((0.0, 0.42, 0.0), 0.2, 0.13, 0.6, DARK, segs=8)                         # hakama évasé
cyl((0.0, 0.14, 0.0), 0.21, 0.2, 0.05, mul(DARK, 1.6), segs=8)              # ourlet
finish("jambe")

# ---- Bras (origine à l'épaule) : manche large, main
reset()
ell((0.0, -0.02, 0.0), (0.13, 0.13, 0.13), (1, 1, 1), sub=1)
cyl((0.0, -0.24, 0.0), 0.15, 0.1, 0.38, (1, 1, 1), segs=8)                  # manche (teintée par le jeu)
cyl((0.0, -0.44, 0.0), 0.155, 0.15, 0.04, (0.75, 0.75, 0.75), segs=8)       # revers
cyl((0.0, -0.5, 0.0), 0.07, 0.06, 0.12, SKIN, segs=7)
ell((0.0, -0.61, 0.0), (0.085, 0.09, 0.085), SKIN, sub=1)
finish("bras")


def head(y, hair, x=0.03):
    cyl((0.0, y - 0.24, 0.0), 0.1, 0.09, 0.12, SKIN, segs=8)
    ell((x, y, 0.0), (0.24, 0.25, 0.23), SKIN, sub=2)
    ell((x - 0.07, y + 0.05, 0.0), (0.25, 0.25, 0.25), hair, sub=2)
    face(y + 0.0, x=x + 0.215, gap=0.095, size=0.075)
    bx((x + 0.24, y - 0.11, 0.0), (0.02, 0.02, 0.06), (0.75, 0.3, 0.3), bev=0.0)   # bouche


# ---- Kaelen : samouraï en armure bleue
reset()
K = (0.2, 0.55, 0.95)
cyl((0.0, 0.72, 0.0), 0.3, 0.33, 0.22, DARK, bev=0.02)
for k in range(5):                                                           # jupe d'armure (kusazuri)
    a = (k - 2) * 0.62
    bx((math.cos(a) * 0.3, 0.56, math.sin(a) * 0.3), (0.08, 0.3, 0.22), K, bev=0.02, yaw=-a)
    bx((math.cos(a) * 0.32, 0.45, math.sin(a) * 0.32), (0.08, 0.05, 0.22), GOLD, bev=0.0, yaw=-a)
cyl((0.0, 1.1, 0.0), 0.3, 0.42, 0.58, K, segs=10, bev=0.02)                  # cuirasse (dō)
for y in (0.95, 1.1, 1.25):
    cyl((0.0, y, 0.0), 0.37 + (y - 0.95) * 0.2, 0.37 + (y - 0.95) * 0.2, 0.03, GOLD, segs=10)
cyl((0.0, 0.84, 0.0), 0.34, 0.34, 0.1, WHITE, segs=12)                       # ceinture (obi)
bx((0.3, 0.84, 0.12), (0.1, 0.12, 0.12), RED, bev=0.03)
for s in (-1, 1):                                                            # épaulières lamellaires (sode)
    for k in range(3):
        bx((0.0, 1.52 - k * 0.11, s * (0.46 + k * 0.04)), (0.42, 0.1, 0.16), mul(K, 1.0 - k * 0.12), bev=0.02, roll=s * 0.5)
        bx((0.0, 1.47 - k * 0.11, s * (0.5 + k * 0.04)), (0.42, 0.025, 0.16), GOLD, bev=0.0, roll=s * 0.5)
head(1.86, HAIR)
ell((-0.02, 1.98, 0.0), (0.29, 0.2, 0.29), K, sub=2)                          # casque (kabuto)
cyl((-0.06, 1.84, 0.0), 0.42, 0.3, 0.14, mul(K, 0.8), segs=10)               # couvre-nuque
bx((0.24, 2.0, 0.0), (0.05, 0.1, 0.4), mul(K, 0.7), bev=0.02)                # visière
for s in (-1, 1):                                                            # croissant doré (maedate)
    cyl((0.2, 2.24, s * 0.14), 0.045, 0.0, 0.42, GOLD, segs=5, roll=s * 0.55)
ell((0.22, 2.08, 0.0), (0.05, 0.07, 0.07), RED, sub=1)
finish("kaelen_corps")

# ---- Lyra : archère en kimono
reset()
L = (1.0, 0.86, 0.5)
cyl((0.0, 0.55, 0.0), 0.36, 0.26, 0.4, (0.7, 0.2, 0.25), segs=10)            # hakama court rouge
cyl((0.0, 0.36, 0.0), 0.37, 0.36, 0.04, (0.5, 0.12, 0.16), segs=10)
cyl((0.0, 1.1, 0.0), 0.25, 0.35, 0.58, WHITE, segs=10, bev=0.02)             # kimono blanc
bx((0.26, 1.2, 0.04), (0.06, 0.5, 0.2), L, bev=0.02, roll=0.35)              # col croisé
bx((0.26, 1.2, -0.04), (0.06, 0.5, 0.2), mul(L, 0.85), bev=0.02, roll=-0.35)
cyl((0.0, 0.84, 0.0), 0.29, 0.29, 0.16, L, segs=12)                          # large ceinture (obi)
ell((-0.3, 0.9, 0.0), (0.12, 0.16, 0.22), mul(L, 0.9), sub=1)                # nœud dans le dos
bx((0.25, 1.22, -0.2), (0.14, 0.34, 0.3), LEATHER, bev=0.04)                 # plastron d'archère
head(1.86, (0.16, 0.1, 0.1))
for s in (-1, 1):                                                            # mèches
    bx((0.12, 1.78, s * 0.22), (0.1, 0.3, 0.05), (0.16, 0.1, 0.1), bev=0.02)
ell((-0.16, 2.1, 0.0), (0.12, 0.12, 0.12), (0.16, 0.1, 0.1), sub=1)          # chignon
bx((-0.16, 2.02, 0.0), (0.05, 0.06, 0.32), RED, bev=0.01)                    # ruban
for k in range(5):                                                           # queue de cheval
    ell((-0.3 - 0.04 * k, 2.0 - 0.17 * k, 0.0), (0.09, 0.12, 0.09), (0.16, 0.1, 0.1), sub=1)
cyl((-0.34, 1.2, -0.14), 0.1, 0.09, 0.78, (0.5, 0.14, 0.14), segs=8, roll=0.45, bev=0.01)   # carquois laqué
for k in range(3):
    cyl((-0.34, 1.62, -0.32 + 0.05 * k), 0.013, 0.013, 0.34, WOOD, segs=5, roll=0.45)
    bx((-0.34, 1.8, -0.4 + 0.05 * k), (0.02, 0.1, 0.06), WHITE, bev=0.0, roll=0.45)
finish("lyra_corps")

# ---- Morvane : prêtresse onmyōji
reset()
M = (0.62, 0.36, 0.95)
MD = (0.26, 0.14, 0.42)
cyl((0.0, 0.5, 0.0), 0.52, 0.27, 0.92, RED, segs=12)                          # hakama long rouge
cyl((0.0, 0.07, 0.0), 0.55, 0.52, 0.08, mul(RED, 0.7), segs=12, bev=0.02)
cyl((0.0, 1.14, 0.0), 0.27, 0.37, 0.52, WHITE, segs=10, bev=0.02)             # haut blanc
bx((0.27, 1.22, 0.05), (0.06, 0.5, 0.2), M, bev=0.02, roll=0.35)
bx((0.27, 1.22, -0.05), (0.06, 0.5, 0.2), MD, bev=0.02, roll=-0.35)
cyl((0.0, 0.9, 0.0), 0.31, 0.31, 0.12, M, segs=12)
ell((0.3, 0.9, 0.0), (0.06, 0.08, 0.08), GOLD, sub=1)
for k in range(3):                                                            # talismans de papier à la ceinture
    bx((0.31, 0.72, (k - 1) * 0.14), (0.02, 0.24, 0.09), WHITE, bev=0.0)
    bx((0.322, 0.74, (k - 1) * 0.14), (0.01, 0.12, 0.03), RED, bev=0.0)
for s in (-1, 1):
    ell((0.0, 1.47, s * 0.4), (0.2, 0.13, 0.2), WHITE, sub=1)
head(1.86, (0.2, 0.12, 0.3))
for s in (-1, 1):                                                             # longs cheveux violets
    bx((0.02, 1.52, s * 0.25), (0.14, 0.62, 0.07), (0.2, 0.12, 0.3), bev=0.03)
bx((-0.24, 1.5, 0.0), (0.08, 0.7, 0.4), (0.2, 0.12, 0.3), bev=0.03)
cyl((-0.02, 2.2, 0.0), 0.16, 0.12, 0.3, BLACK, segs=8)                        # haute coiffe (eboshi)
cyl((-0.08, 2.42, 0.0), 0.12, 0.05, 0.2, BLACK, segs=8, pitch=0.5)
cyl((-0.02, 2.06, 0.0), 0.21, 0.21, 0.05, M, segs=10)
finish("morvane_corps")

# ---- Brakk : colosse au masque d'oni
reset()
B = (0.9, 0.45, 0.2)
IRON = (0.3, 0.28, 0.32)
cyl((0.0, 0.72, 0.0), 0.34, 0.38, 0.24, DARK, bev=0.02)
for k in range(5):
    a = (k - 2) * 0.62
    bx((math.cos(a) * 0.36, 0.54, math.sin(a) * 0.36), (0.1, 0.32, 0.26), IRON, bev=0.03, yaw=-a)
    bx((math.cos(a) * 0.38, 0.42, math.sin(a) * 0.38), (0.1, 0.05, 0.26), RED, bev=0.0, yaw=-a)
cyl((0.0, 1.1, 0.0), 0.37, 0.54, 0.6, B, segs=10, bev=0.02)
ell((0.16, 1.2, 0.0), (0.34, 0.3, 0.44), mul(B, 0.8), sub=2)
# Grosse corde sacrée (shimenawa) autour de la taille
for k in range(12):
    a = k / 12 * math.tau
    ell((math.cos(a) * 0.42, 0.86 + (0.03 if k % 2 else -0.03), math.sin(a) * 0.42), (0.11, 0.1, 0.11), WHITE, sub=1)
for k in (-1, 0, 1):
    bx((0.45, 0.68, k * 0.2), (0.02, 0.26, 0.1), WHITE, bev=0.0)
for s in (-1, 1):
    bx((0.0, 1.56, s * 0.56), (0.54, 0.26, 0.42), IRON, bev=0.06)
    bx((0.0, 1.7, s * 0.56), (0.5, 0.04, 0.38), RED, bev=0.0)
    cyl((0.0, 1.82, s * 0.6), 0.08, 0.0, 0.26, GOLD, segs=6)
head(1.88, (0.2, 0.1, 0.08), x=0.04)
bx((0.2, 1.84, 0.0), (0.16, 0.34, 0.42), RED, bev=0.06)                       # masque d'oni
bx((0.3, 1.74, 0.0), (0.03, 0.08, 0.3), WHITE, bev=0.0)                       # dents
for s in (-1, 1):
    bx((0.295, 1.92, s * 0.1), (0.02, 0.07, 0.1), GOLD, bev=0.0)              # yeux dorés
    cyl((0.3, 1.7, s * 0.13), 0.03, 0.0, 0.12, WHITE, segs=5)                 # crocs
    cyl((0.14, 2.14, s * 0.2), 0.09, 0.0, 0.36, (0.98, 0.92, 0.75), segs=7, roll=s * 0.45, pitch=-0.2)   # cornes
ell((-0.02, 1.96, 0.0), (0.29, 0.24, 0.3), (0.2, 0.1, 0.08), sub=2)           # crinière
finish("brakk_corps")

# ---- Armes (origine à la poignée, l'arme s'étend vers le haut)
# Katana : lame courbe, garde ronde
reset()
cyl((0.0, 0.03, 0.0), 0.045, 0.045, 0.36, DARK, segs=8)
for k in range(4):
    cyl((0.0, -0.1 + k * 0.09, 0.0), 0.05, 0.05, 0.02, GOLD, segs=8)
cyl((0.0, 0.23, 0.0), 0.15, 0.15, 0.03, GOLD, segs=10, bev=0.01)             # garde (tsuba)
pts, faces = [], []
n = 9
for i in range(n + 1):
    t = i / n
    y = 0.26 + t * 1.6
    curve = -0.16 * t * t                                                     # courbure vers l'arrière
    w = 0.075 * (1.0 - 0.3 * t) if i < n else 0.0
    th = 0.022 if i < n else 0.0
    pts += [G(curve, y, w), G(curve + th, y, 0), G(curve - 0.02, y, -w), G(curve - th, y, 0)]
for i in range(n):
    for k in range(4):
        a, b2 = i * 4 + k, i * 4 + (k + 1) % 4
        faces.append((a, b2, b2 + 4, a + 4))
me = bpy.data.meshes.new("lame")
me.from_pydata([tuple(p) for p in pts], [], faces)
me.update()
o = bpy.data.objects.new("lame", me)
bpy.context.scene.collection.objects.link(o)
paint(o, lambda p, v, co: (1.0, 1.02, 1.08) if p.index % 4 < 2 else (0.7, 0.76, 0.86))
finish("kaelen_arme")

# Massue cloutée (kanabō)
reset()
cyl((0.0, 0.1, 0.0), 0.05, 0.05, 0.5, LEATHER, segs=8)
ell((0.0, -0.17, 0.0), (0.08, 0.08, 0.08), IRON, sub=1)
cyl((0.0, 0.95, 0.0), 0.09, 0.2, 1.2, IRON, segs=8, bev=0.02)
for row in range(5):
    for k in range(4):
        a = k / 4 * math.tau + row * 0.4
        r = 0.11 + row * 0.022
        y = 0.5 + row * 0.24
        cyl((math.cos(a) * r, y, math.sin(a) * r), 0.045, 0.0, 0.12, GOLD, segs=5, pitch=-math.cos(a) * 1.57, roll=-math.sin(a) * 1.57)
cyl((0.0, 1.58, 0.0), 0.21, 0.16, 0.08, RED, segs=8)
finish("brakk_arme")

# Bâton à anneaux (shakujō) : l'orbe est ajouté par le jeu à 2,55 m
reset()
cyl((0.0, 1.05, 0.0), 0.045, 0.04, 2.2, (0.36, 0.22, 0.16), segs=7)
for y in (0.3, 1.1, 1.9):
    cyl((0.0, y, 0.0), 0.055, 0.055, 0.07, GOLD, segs=8)
cyl((0.0, 2.2, 0.0), 0.07, 0.07, 0.1, GOLD, segs=8)
for k in range(10):                                                           # grand anneau doré autour de l'orbe
    a = k / 10 * math.tau
    ell((math.cos(a) * 0.34 + 0.02, 2.55 + math.sin(a) * 0.34, 0.0), (0.045, 0.045, 0.045), GOLD, sub=1)
for s in (-1, 1):                                                             # banderoles de papier
    bx((0.02, 2.02, s * 0.1), (0.02, 0.3, 0.09), WHITE, bev=0.0)
    bx((0.03, 2.04, s * 0.1), (0.01, 0.14, 0.03), RED, bev=0.0)
finish("morvane_arme")

# Grand arc asymétrique (yumi)
reset()
bx((0.0, 0.0, 0.0), (0.08, 0.34, 0.09), LEATHER, bev=0.02)
for s, count in ((1, 5), (-1, 3)):
    x, y, ang = 0.0, s * 0.17, 0.0
    for k in range(count):
        ang += 0.2
        ln = 0.3
        nx, ny = x - math.sin(ang) * ln, y + s * math.cos(ang) * ln
        bx(((x + nx) / 2, (y + ny) / 2, 0.0), (0.06 - 0.006 * k, ln + 0.03, 0.08 - 0.008 * k), (0.55, 0.16, 0.14), bev=0.015, pitch=s * ang)
        if k == 1:
            bx(((x + nx) / 2, (y + ny) / 2, 0.0), (0.07, 0.08, 0.09), GOLD, bev=0.01, pitch=s * ang)
        x, y = nx, ny
    ell((x, y, 0.0), (0.045, 0.055, 0.045), GOLD, sub=1)
finish("lyra_arme")

# ---- Sbires : les zones claires prennent la couleur de l'équipe dans le jeu
T1 = (1.0, 1.0, 1.0)
T2 = (0.6, 0.6, 0.64)
T3 = (0.3, 0.3, 0.34)
MET = (1.3, 1.3, 1.35)
STRAW = (1.5, 1.3, 0.8)

# Fantassin au chapeau conique
reset()
for s in (-1, 1):
    cyl((0.0, 0.18, s * 0.13), 0.13, 0.09, 0.36, T3, segs=7)
    bx((0.05, 0.04, s * 0.13), (0.26, 0.07, 0.16), STRAW, bev=0.02)
cyl((0.0, 0.58, 0.0), 0.23, 0.3, 0.5, T1, segs=9, bev=0.02)
cyl((0.0, 0.42, 0.0), 0.28, 0.26, 0.1, T3, segs=10)
for k in range(4):
    a = (k - 1.5) * 0.6
    bx((math.cos(a) * 0.26, 0.3, math.sin(a) * 0.26), (0.05, 0.2, 0.17), T2, bev=0.02, yaw=-a)
ell((0.03, 1.0, 0.0), (0.18, 0.19, 0.18), (1.3, 1.1, 0.9), sub=1)            # visage
for s in (-1, 1):
    bx((0.2, 1.02, s * 0.07), (0.02, 0.07, 0.05), (0.1, 0.1, 0.14), bev=0.0)
cyl((0.0, 1.2, 0.0), 0.42, 0.04, 0.24, STRAW, segs=10)                        # chapeau conique (jingasa)
for s in (-1, 1):
    ell((0.0, 0.84, s * 0.3), (0.11, 0.1, 0.11), T2, sub=1)
    cyl((0.0, 0.64, s * 0.31), 0.06, 0.08, 0.34, T1, segs=6)
cyl((0.2, 0.64, -0.37), 0.27, 0.27, 0.05, T3, segs=8, pitch=math.pi / 2, bev=0.015)     # petit bouclier
ell((0.25, 0.64, -0.37), (0.04, 0.1, 0.1), MET, sub=1)
finish("sbire_melee")

# Moine lanceur de sorts
reset()
cyl((0.0, 0.46, 0.0), 0.33, 0.17, 0.88, T1, segs=10)
cyl((0.0, 0.05, 0.0), 0.35, 0.33, 0.08, T3, segs=10, bev=0.015)
cyl((0.0, 0.62, 0.0), 0.22, 0.22, 0.08, T3, segs=10)
bx((0.2, 0.8, 0.0), (0.04, 0.3, 0.12), (1.4, 1.4, 1.3), bev=0.0)             # talisman
ell((0.03, 0.99, 0.0), (0.17, 0.18, 0.17), (1.3, 1.1, 0.9), sub=1)
for s in (-1, 1):
    bx((0.19, 1.0, s * 0.065), (0.02, 0.06, 0.045), (0.1, 0.1, 0.14), bev=0.0)
cyl((0.0, 1.16, 0.0), 0.44, 0.3, 0.1, STRAW, segs=12)                         # grand chapeau de paille
cyl((0.0, 1.26, 0.0), 0.3, 0.06, 0.14, STRAW, segs=12)
for s in (-1, 1):
    cyl((0.06, 0.72, s * 0.25), 0.07, 0.13, 0.36, T2, segs=6, pitch=0.5)
cyl((0.3, 0.62, 0.28), 0.028, 0.028, 1.24, (0.7, 0.5, 0.3), segs=6)
for k in range(6):
    a = k / 6 * math.tau
    ell((0.3 + math.cos(a) * 0.12, 1.36 + math.sin(a) * 0.12, 0.28), (0.03, 0.03, 0.03), MET, sub=1)
finish("sbire_mage")

# Chariot à canon laqué
reset()
bx((0.0, 0.42, 0.0), (1.12, 0.3, 0.74), (0.75, 0.5, 0.3), bev=0.04)
bx((-0.1, 0.66, 0.0), (0.76, 0.2, 0.84), T1, bev=0.04)
bx((0.54, 0.5, 0.0), (0.1, 0.56, 0.92), T2, bev=0.03)
for sx in (-1, 1):
    for sz in (-1, 1):
        cyl((sx * 0.34, 0.27, sz * 0.45), 0.27, 0.27, 0.09, (0.5, 0.34, 0.2), segs=10, roll=math.pi / 2, bev=0.02)
        cyl((sx * 0.34, 0.27, sz * 0.5), 0.08, 0.08, 0.06, MET, segs=6, roll=math.pi / 2)
cyl((0.42, 1.08, 0.0), 0.16, 0.13, 1.0, T3, segs=10, pitch=-math.pi / 2 + 0.28, bev=0.02)
for d in (0.2, 0.55, 0.83):
    cyl((d, 1.02 + d * 0.21, 0.0), 0.17, 0.17, 0.06, STRAW, segs=10, pitch=-math.pi / 2 + 0.28)
cyl((0.0, 0.9, 0.0), 0.2, 0.16, 0.26, T2, segs=8)
cyl((-0.48, 1.3, 0.0), 0.025, 0.025, 1.5, (0.7, 0.5, 0.3), segs=5)
bx((-0.48, 1.6, 0.16), (0.03, 0.8, 0.32), T1, bev=0.0)                        # bannière verticale (nobori)
finish("sbire_canon")

# Brute oni
reset()
for s in (-1, 1):
    cyl((0.0, 0.3, s * 0.26), 0.2, 0.17, 0.6, T3, segs=8)
    bx((0.1, 0.07, s * 0.26), (0.44, 0.12, 0.32), STRAW, bev=0.04)
cyl((0.0, 1.05, 0.0), 0.44, 0.58, 0.9, T1, segs=10, bev=0.03)
bx((0.36, 1.12, 0.0), (0.3, 0.6, 0.72), T2, bev=0.06)
for k in range(12):
    a = k / 12 * math.tau
    ell((math.cos(a) * 0.5, 0.66 + (0.03 if k % 2 else -0.03), math.sin(a) * 0.5), (0.12, 0.11, 0.12), (1.4, 1.4, 1.3), sub=1)
for s in (-1, 1):
    ell((0.0, 1.62, s * 0.62), (0.3, 0.3, 0.3), T3, sub=2)
    cyl((0.0, 1.16, s * 0.72), 0.14, 0.16, 0.7, T1, segs=7)
    cyl((0.1, 2.14, s * 0.2), 0.09, 0.0, 0.36, (1.3, 1.2, 0.9), segs=6, roll=s * 0.45)
    cyl((0.3, 1.74, s * 0.13), 0.035, 0.0, 0.14, (1.4, 1.4, 1.3), segs=5)
ell((0.05, 1.9, 0.0), (0.27, 0.27, 0.27), T1, sub=2)
bx((0.27, 1.8, 0.0), (0.05, 0.1, 0.3), (1.4, 1.4, 1.3), bev=0.0)
finish("sbire_super")


# ================================================================== yōkai de la jungle
FUR = (0.99, 0.97, 0.93)
FLAME = (0.45, 0.85, 1.0)

# ---- Kitsune : renard blanc à trois queues
reset()
ell((0.0, 0.42, 0.0), (0.42, 0.2, 0.19), FUR, sub=2)
ell((0.26, 0.5, 0.0), (0.2, 0.2, 0.19), FUR, sub=1)
ell((0.5, 0.7, 0.0), (0.19, 0.17, 0.17), FUR, sub=2)                        # tête
cyl((0.7, 0.66, 0.0), 0.09, 0.02, 0.24, FUR, segs=7, pitch=-math.pi / 2)    # museau
ell((0.82, 0.67, 0.0), (0.03, 0.03, 0.03), BLACK, sub=1)
for s in (-1, 1):
    cyl((0.44, 0.92, s * 0.1), 0.07, 0.0, 0.22, FUR, segs=5, roll=s * 0.2)   # oreilles
    cyl((0.445, 0.9, s * 0.1), 0.04, 0.0, 0.14, RED, segs=5, roll=s * 0.2)
    bx((0.64, 0.74, s * 0.08), (0.03, 0.03, 0.07), (0.9, 0.6, 0.1), bev=0.0)  # yeux dorés
    bx((0.58, 0.78, s * 0.12), (0.1, 0.02, 0.04), RED, bev=0.0)               # marques rouges
    for x in (0.26, -0.26):
        cyl((x, 0.16, s * 0.12), 0.05, 0.04, 0.32, FUR, segs=6)
        ell((x + 0.03, 0.03, s * 0.12), (0.07, 0.04, 0.06), mul(FUR, 0.8), sub=1)
bx((0.6, 0.82, 0.0), (0.05, 0.02, 0.1), RED, bev=0.0)
cyl((0.26, 0.4, 0.0), 0.2, 0.21, 0.06, RED, segs=10, pitch=0.5)             # collier rouge
ell((0.38, 0.32, 0.0), (0.05, 0.05, 0.05), GOLD, sub=1)                      # grelot
for k, a in enumerate((-0.55, 0.0, 0.55)):                                   # trois queues à pointe de feu follet
    for j in range(5):
        t = j / 4
        x = -0.4 - 0.16 * j
        y = 0.46 + 0.3 * t * t * 2.2
        z = math.sin(a) * (0.1 + 0.42 * t)
        r = 0.1 + 0.05 * math.sin(t * math.pi)
        ell((x, y, z), (r * 1.3, r, r), FUR if j < 4 else FLAME, sub=1)
finish("yokai_kitsune", ao_dist=0.25)

# ---- Tanuki : rondouillard, chapeau de paille et gourde
reset()
TAN = (0.56, 0.38, 0.22)
ell((0.0, 0.42, 0.0), (0.34, 0.4, 0.36), TAN, sub=2)
ell((0.14, 0.38, 0.0), (0.26, 0.3, 0.28), (0.95, 0.86, 0.68), sub=2)        # ventre clair
ell((0.06, 0.92, 0.0), (0.24, 0.22, 0.25), TAN, sub=2)
ell((0.2, 0.86, 0.0), (0.14, 0.11, 0.14), (0.95, 0.86, 0.68), sub=1)
ell((0.33, 0.87, 0.0), (0.035, 0.03, 0.04), BLACK, sub=1)
for s in (-1, 1):
    ell((0.22, 0.96, s * 0.11), (0.06, 0.07, 0.08), (0.2, 0.13, 0.1), sub=1)   # masque sombre
    bx((0.27, 0.97, s * 0.11), (0.02, 0.05, 0.04), WHITE, bev=0.0)
    ell((-0.02, 1.12, s * 0.17), (0.07, 0.07, 0.07), TAN, sub=1)             # oreilles
    ell((0.12, 0.08, s * 0.2), (0.14, 0.08, 0.1), (0.3, 0.2, 0.14), sub=1)   # pattes
    cyl((0.14, 0.55, s * 0.34), 0.06, 0.07, 0.3, TAN, segs=6, roll=s * 0.5)
cyl((-0.14, 1.12, 0.0), 0.42, 0.06, 0.2, (0.88, 0.74, 0.42), segs=10, pitch=0.5)   # chapeau de paille dans le dos
bx((0.08, 1.16, 0.06), (0.16, 0.02, 0.1), (0.3, 0.7, 0.25), bev=0.0, yaw=0.5)        # feuille sur la tête
ell((0.3, 0.42, 0.32), (0.1, 0.13, 0.1), (0.85, 0.8, 0.7), sub=1)            # gourde de saké
cyl((0.3, 0.57, 0.32), 0.035, 0.03, 0.08, (0.85, 0.8, 0.7), segs=6)
for j in range(4):
    ell((-0.32 - 0.1 * j, 0.24 + 0.05 * j, 0.0), (0.12, 0.12 - 0.01 * j, 0.12), TAN if j % 2 == 0 else (0.2, 0.13, 0.1), sub=1)
finish("yokai_tanuki", ao_dist=0.25)

# ---- Lanterne fantôme (chōchin-obake) : flotte au-dessus du sol
reset()
PAPER = (1.0, 0.86, 0.56)
for k in range(6):
    y = 0.62 + k * 0.13
    r = 0.28 * math.sin((k + 0.9) / 6.8 * math.pi) + 0.06
    cyl((0.0, y, 0.0), r, r, 0.125, PAPER if k % 2 == 0 else mul(PAPER, 0.86), segs=10)
cyl((0.0, 0.52, 0.0), 0.16, 0.2, 0.08, BLACK, segs=10)
cyl((0.0, 1.42, 0.0), 0.2, 0.14, 0.08, BLACK, segs=10)
cyl((0.0, 1.52, 0.0), 0.02, 0.02, 0.16, BLACK, segs=5)
ell((0.25, 1.14, 0.0), (0.06, 0.11, 0.12), WHITE, sub=1)                     # œil unique
ell((0.3, 1.13, 0.0), (0.03, 0.06, 0.06), (0.1, 0.05, 0.05), sub=1)
bx((0.26, 0.86, 0.0), (0.08, 0.06, 0.36), (0.25, 0.05, 0.05), bev=0.01)      # bouche fendue
bx((0.36, 0.76, 0.0), (0.2, 0.04, 0.14), (0.95, 0.3, 0.35), bev=0.02, pitch=-0.5)   # langue
for s in (-1, 1):
    cyl((0.0, 0.42 - 0.0, s * 0.08), 0.02, 0.0, 0.2, mul(PAPER, 0.8), segs=4)
finish("yokai_lanterne", ao_dist=0.25)

# ---- Oni bleu : brute à massue
reset()
OB = (0.3, 0.55, 0.9)
TIGER = (0.98, 0.62, 0.15)
for s in (-1, 1):
    cyl((0.0, 0.32, s * 0.24), 0.17, 0.14, 0.64, OB, segs=8)
    ell((0.08, 0.06, s * 0.24), (0.2, 0.07, 0.14), mul(OB, 0.8), sub=1)
cyl((0.0, 0.74, 0.0), 0.44, 0.36, 0.34, TIGER, segs=10)                      # pagne en peau de tigre
for k in range(8):
    a = k / 8 * math.tau
    bx((math.cos(a) * 0.41, 0.74, math.sin(a) * 0.41), (0.03, 0.3, 0.07), (0.15, 0.1, 0.08), bev=0.0, yaw=-a)
cyl((0.0, 1.2, 0.0), 0.4, 0.58, 0.7, OB, segs=10, bev=0.03)
ell((0.2, 1.3, 0.0), (0.3, 0.3, 0.46), mul(OB, 1.12), sub=2)
for s in (-1, 1):
    ell((0.0, 1.6, s * 0.6), (0.24, 0.24, 0.24), OB, sub=2)
    cyl((0.02, 1.2, s * 0.68), 0.14, 0.17, 0.74, OB, segs=8)
    ell((0.02, 0.8, s * 0.68), (0.14, 0.14, 0.14), mul(OB, 0.9), sub=1)
    cyl((0.02, 1.0, s * 0.68), 0.16, 0.16, 0.08, GOLD, segs=8)
ell((0.08, 1.9, 0.0), (0.3, 0.3, 0.3), OB, sub=2)
ell((-0.04, 2.02, 0.0), (0.3, 0.24, 0.32), (0.12, 0.1, 0.14), sub=2)         # cheveux
for s in (-1, 1):
    cyl((0.16, 2.2, s * 0.15), 0.07, 0.0, 0.3, (0.98, 0.92, 0.75), segs=6, roll=s * 0.3)
    bx((0.34, 1.94, s * 0.11), (0.03, 0.07, 0.1), GOLD, bev=0.0)
    bx((0.35, 1.94, s * 0.11), (0.03, 0.04, 0.04), BLACK, bev=0.0)
    cyl((0.33, 1.74, s * 0.12), 0.035, 0.0, 0.14, WHITE, segs=5)
bx((0.33, 1.8, 0.0), (0.04, 0.06, 0.3), (0.25, 0.05, 0.08), bev=0.0)
cyl((0.26, 1.0, 0.72), 0.07, 0.17, 1.3, (0.3, 0.26, 0.3), segs=8, pitch=0.5)     # massue
for k in range(6):
    a = k / 6 * math.tau
    cyl((0.56 + math.cos(a) * 0.1, 1.42 + math.sin(a) * 0.1, 0.72), 0.04, 0.0, 0.14, GOLD, segs=5)
finish("yokai_oni", ao_dist=0.4)

# ---- Kappa : carapace, bec et coupelle d'eau sur la tête
reset()
KG = (0.36, 0.7, 0.36)
for s in (-1, 1):
    cyl((0.0, 0.26, s * 0.18), 0.1, 0.09, 0.52, KG, segs=7)
    ell((0.1, 0.05, s * 0.18), (0.2, 0.05, 0.14), (0.9, 0.8, 0.3), sub=1)     # pieds palmés
cyl((0.0, 0.86, 0.0), 0.3, 0.36, 0.7, KG, segs=10, bev=0.02)
ell((0.16, 0.84, 0.0), (0.24, 0.3, 0.26), (0.92, 0.88, 0.6), sub=2)          # plastron clair
ell((-0.24, 0.9, 0.0), (0.22, 0.42, 0.4), (0.2, 0.4, 0.22), sub=2)           # carapace
for k in range(5):
    a = k / 5 * math.tau
    ell((-0.42, 0.9 + math.sin(a) * 0.2, math.cos(a) * 0.2), (0.05, 0.1, 0.1), (0.3, 0.52, 0.28), sub=1)
for s in (-1, 1):
    cyl((0.06, 0.82, s * 0.44), 0.08, 0.09, 0.62, KG, segs=7, roll=s * 0.2)
    ell((0.08, 0.5, s * 0.5), (0.12, 0.05, 0.12), (0.9, 0.8, 0.3), sub=1)
ell((0.06, 1.46, 0.0), (0.27, 0.25, 0.27), KG, sub=2)
cyl((0.32, 1.4, 0.0), 0.12, 0.03, 0.2, (0.98, 0.82, 0.25), segs=6, pitch=-math.pi / 2)   # bec
cyl((0.04, 1.7, 0.0), 0.2, 0.22, 0.05, WHITE, segs=10)                       # coupelle
cyl((0.04, 1.73, 0.0), 0.17, 0.17, 0.02, (0.5, 0.85, 1.0), segs=10)
for k in range(10):
    a = k / 10 * math.tau
    bx((0.04 + math.cos(a) * 0.24, 1.6, math.sin(a) * 0.24), (0.04, 0.16, 0.08), (0.12, 0.2, 0.12), bev=0.0, yaw=-a, pitch=-0.4)
for s in (-1, 1):
    bx((0.29, 1.52, s * 0.12), (0.03, 0.09, 0.09), WHITE, bev=0.0)
    bx((0.3, 1.52, s * 0.12), (0.03, 0.06, 0.05), BLACK, bev=0.0)
finish("yokai_kappa", ao_dist=0.35)

# ================================================================== grands esprits

# ---- Daitengu : grand tengu aux ailes noires (maître de la grotte, carte 3v3)
reset()
TR = (0.86, 0.2, 0.16)
for s in (-1, 1):
    bx((0.06, 0.08, s * 0.22), (0.4, 0.06, 0.2), WOOD, bev=0.02)             # sandales hautes (geta)
    for x in (-0.04, 0.16):
        bx((x, 0.03, s * 0.22), (0.06, 0.1, 0.2), WOOD, bev=0.0)
    cyl((0.0, 0.5, s * 0.22), 0.24, 0.14, 0.8, WHITE, segs=8)                # hakama blanc
cyl((0.0, 1.3, 0.0), 0.34, 0.46, 0.7, BLACK, segs=10, bev=0.02)              # robe d'ascète
bx((0.34, 1.36, 0.06), (0.06, 0.6, 0.22), WHITE, bev=0.02, roll=0.35)
bx((0.34, 1.36, -0.06), (0.06, 0.6, 0.22), WHITE, bev=0.02, roll=-0.35)
cyl((0.0, 0.94, 0.0), 0.38, 0.38, 0.14, RED, segs=12)
for k, (y, z) in enumerate(((1.5, 0.16), (1.5, -0.16), (1.2, 0.2), (1.2, -0.2))):   # pompons
    ell((0.4, y, z), (0.09, 0.09, 0.09), GOLD, sub=1)
for s in (-1, 1):
    ell((0.0, 1.66, s * 0.48), (0.2, 0.17, 0.22), BLACK, sub=1)
    cyl((0.06, 1.3, s * 0.56), 0.18, 0.12, 0.6, BLACK, segs=8, roll=s * 0.15)
    ell((0.08, 0.96, s * 0.6), (0.1, 0.11, 0.1), TR, sub=1)
    # Ailes : rangées de plumes noires déployées
    for k in range(7):
        t = k / 6
        ln = 1.5 - 0.5 * abs(t - 0.35)
        bx((-0.34 - 0.1 * t, 1.75 - 0.75 * t + ln * 0.18, s * (0.55 + 0.95 * (1 - t) * 0.9)), (0.05, ln, 0.26), mul(BLACK, 1.0 + 0.5 * (k % 2)), bev=0.02, roll=s * (1.25 - 0.9 * t))
ell((0.06, 2.06, 0.0), (0.26, 0.28, 0.25), TR, sub=2)                         # visage rouge
cyl((0.5, 2.02, 0.0), 0.06, 0.045, 0.56, TR, segs=7, pitch=-math.pi / 2)      # long nez
ell((-0.06, 2.14, 0.0), (0.28, 0.26, 0.28), WHITE, sub=2)                     # crinière blanche
for s in (-1, 1):
    bx((0.28, 2.14, s * 0.11), (0.03, 0.05, 0.1), GOLD, bev=0.0)
    bx((0.29, 2.2, s * 0.11), (0.04, 0.04, 0.14), WHITE, bev=0.0, roll=s * 0.4)   # sourcils
    bx((0.2, 1.84, s * 0.14), (0.06, 0.3, 0.06), WHITE, bev=0.01)             # moustache
cyl((0.08, 2.4, 0.0), 0.09, 0.08, 0.1, BLACK, segs=6)                         # petit couvre-chef
for k in range(7):                                                            # éventail de plumes
    a = (k - 3) * 0.22
    bx((0.3 + math.cos(a) * 0.3, 1.2 + math.sin(a) * 0.3 + 0.2, 0.66), (0.5, 0.08, 0.03), (0.95, 0.9, 0.8), bev=0.0, pitch=a + 0.6)
finish("esprit_tengu", ao_dist=0.5)

# ---- Ryūjin : dragon des eaux lové sur lui-même
reset()
DG = (0.2, 0.72, 0.66)
BELLY = (0.98, 0.86, 0.5)
segs_n = 26
pts = []
for i in range(segs_n):
    t = i / (segs_n - 1)
    a = t * math.tau * 1.55
    rad = 1.9 - 1.15 * t
    y = 0.35 + 2.6 * t * t
    pts.append((math.cos(a) * rad - 0.2, y, math.sin(a) * rad, 0.42 - 0.2 * t, a))
for i, (x, y, z, r, a) in enumerate(pts):
    ell((x, y, z), (r * 1.25, r, r), DG if i % 2 == 0 else mul(DG, 0.85), sub=1, yaw=-a - math.pi / 2)
    ell((x, y - r * 0.45, z), (r * 0.9, r * 0.6, r * 0.8), BELLY, sub=1, yaw=-a - math.pi / 2)
    if i % 2 == 0:
        cyl((x, y + r * 1.0, z), r * 0.28, 0.0, r * 0.9, RED, segs=4)          # crête rouge
hx, hy, hz, _, ha = pts[-1]
hd = (math.cos(ha + math.pi / 2), math.sin(ha + math.pi / 2))
head_c = (hx + hd[0] * 0.45, hy + 0.15, hz + hd[1] * 0.45)
yaw_h = -(ha + math.pi / 2)
ell(head_c, (0.5, 0.3, 0.32), DG, sub=2, yaw=yaw_h)
ell((head_c[0] + hd[0] * 0.5, head_c[1] - 0.06, head_c[2] + hd[1] * 0.5), (0.34, 0.18, 0.24), mul(DG, 1.1), sub=1, yaw=yaw_h)    # museau
side = (-hd[1], hd[0])
for s in (-1, 1):
    ex = (head_c[0] + hd[0] * 0.18 + side[0] * s * 0.22, head_c[1] + 0.16, head_c[2] + hd[1] * 0.18 + side[1] * s * 0.22)
    ell(ex, (0.09, 0.09, 0.09), GOLD, sub=1)
    cyl((head_c[0] - hd[0] * 0.2 + side[0] * s * 0.2, head_c[1] + 0.5, head_c[2] - hd[1] * 0.2 + side[1] * s * 0.2), 0.06, 0.0, 0.7, (0.98, 0.9, 0.7), segs=5, roll=s * 0.3)   # bois
    cyl((head_c[0] + hd[0] * 0.7 + side[0] * s * 0.3, head_c[1] - 0.2, head_c[2] + hd[1] * 0.7 + side[1] * s * 0.3), 0.025, 0.01, 0.8, GOLD, segs=4, roll=s * 0.9)        # moustaches
for k in range(5):
    ell((head_c[0] - hd[0] * (0.3 + 0.12 * k), head_c[1] + 0.2 - 0.05 * k, head_c[2] - hd[1] * (0.3 + 0.12 * k)), (0.16, 0.2, 0.3), RED, sub=1, yaw=yaw_h)
finish("esprit_dragon", ao_dist=0.6, ground=True)

# ---- Raijin : démon du tonnerre et son cercle de tambours
reset()
RJ = (0.34, 0.4, 0.62)
for s in (-1, 1):
    cyl((0.0, 0.34, s * 0.3), 0.2, 0.16, 0.68, RJ, segs=8)
    ell((0.1, 0.07, s * 0.3), (0.24, 0.08, 0.17), mul(RJ, 0.8), sub=1)
    cyl((0.0, 0.14, s * 0.3), 0.19, 0.19, 0.07, GOLD, segs=8)
cyl((0.0, 0.8, 0.0), 0.52, 0.42, 0.4, TIGER, segs=10)
for k in range(8):
    a = k / 8 * math.tau
    bx((math.cos(a) * 0.48, 0.8, math.sin(a) * 0.48), (0.03, 0.34, 0.08), (0.15, 0.1, 0.08), bev=0.0, yaw=-a)
cyl((0.0, 1.34, 0.0), 0.46, 0.7, 0.8, RJ, segs=10, bev=0.03)
ell((0.26, 1.46, 0.0), (0.34, 0.34, 0.54), mul(RJ, 1.15), sub=2)
for s in (-1, 1):
    ell((0.0, 1.82, s * 0.72), (0.3, 0.3, 0.3), RJ, sub=2)
    cyl((0.14, 1.5, s * 0.92), 0.18, 0.2, 0.7, RJ, segs=8, roll=s * 0.7, pitch=0.3)
    ell((0.3, 1.26, s * 1.14), (0.17, 0.17, 0.17), mul(RJ, 0.9), sub=1)
    cyl((0.42, 1.5, s * 1.14), 0.035, 0.035, 0.6, WOOD, segs=5, pitch=0.3)   # baguettes
    ell((0.52, 1.8, s * 1.14), (0.08, 0.08, 0.08), GOLD, sub=1)
    cyl((0.14, 1.4, s * 0.98), 0.21, 0.21, 0.08, GOLD, segs=8, roll=s * 0.7)
ell((0.1, 2.16, 0.0), (0.34, 0.33, 0.34), RJ, sub=2)
for k in range(9):                                                            # chevelure dressée, dorée
    a = (k - 4) * 0.36
    cyl((-0.06, 2.5 + 0.1 * math.cos(a * 2), math.sin(a) * 0.36), 0.12, 0.0, 0.6, GOLD, segs=5, roll=a * 0.9, pitch=-0.25)
for s in (-1, 1):
    cyl((0.22, 2.5, s * 0.18), 0.08, 0.0, 0.36, (0.98, 0.92, 0.75), segs=6, roll=s * 0.3)
    bx((0.4, 2.2, s * 0.13), (0.03, 0.08, 0.13), (1.0, 0.95, 0.4), bev=0.0)
    cyl((0.38, 1.98, s * 0.14), 0.04, 0.0, 0.18, WHITE, segs=5)
bx((0.38, 2.04, 0.0), (0.05, 0.08, 0.36), (0.25, 0.05, 0.08), bev=0.0)
# Cercle de tambours dans le dos, reliés par un arc
for k in range(8):
    a = math.pi * (0.08 + 0.84 * k / 7)
    y = 1.7 + math.sin(a) * 1.25
    z = math.cos(a) * 1.45
    cyl((-0.6, y, z), 0.26, 0.26, 0.2, (0.6, 0.16, 0.14), segs=10, pitch=math.pi / 2, bev=0.02)
    cyl((-0.49, y, z), 0.22, 0.22, 0.02, (0.98, 0.94, 0.84), segs=10, pitch=math.pi / 2)
    bx((-0.47, y, z), (0.02, 0.14, 0.14), GOLD, bev=0.0, roll=0.78)
    if k < 7:
        a2 = math.pi * (0.08 + 0.84 * (k + 0.5) / 7)
        bx((-0.62, 1.7 + math.sin(a2) * 1.25, math.cos(a2) * 1.45), (0.07, 0.5, 0.07), GOLD, bev=0.0, roll=a2)
bx((-0.34, 2.0, 0.0), (0.08, 0.16, 1.9), (0.5, 0.85, 1.0), bev=0.02)         # écharpe flottante
for s in (-1, 1):
    bx((-0.4, 1.4, s * 0.98), (0.06, 1.1, 0.16), (0.5, 0.85, 1.0), bev=0.02, roll=s * 0.25)
finish("esprit_raijin", ao_dist=0.6)

print("Terminé : modèles dans", OUT)
