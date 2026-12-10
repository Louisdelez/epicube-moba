#!/usr/bin/env python3
"""Génère le code des objets (shared/src/items.rs) et le tableau du guide d'illustration
à partir de tools/objets/catalogue.txt. Vérifie aussi la cohérence du catalogue.

Utilisation : python3 tools/objets/generer.py
"""
import collections
import os
import re
import sys

ROOT = os.path.dirname(os.path.dirname(os.path.dirname(os.path.abspath(__file__))))
SRC = os.path.join(ROOT, "tools/objets/catalogue.txt")
OUT_RS = os.path.join(ROOT, "shared/src/items.rs")
OUT_MD = os.path.join(ROOT, "assets/ui/GUIDE_ILLUSTRATION_OBJETS.md")
HEAD_MD = os.path.join(ROOT, "tools/objets/guide_entete.md")

STATS = ["ad", "ap", "hp", "mana", "armor", "mr", "as", "crit", "ls", "haste", "ms", "regen", "mregen", "leth", "apen", "mpenp", "mpen", "omni", "ten"]
RS_STAT = {"as": "as_pct", "ls": "lifesteal", "mpenp": "mpen_pct", "ten": "tenacity"}
CLASSES = "ATSMDU"
CLASS_NAMES = ["Combattant", "Tireur", "Assassin", "Mage", "Défenseur", "Soutien"]
TIER_NAMES = ["Départ", "Base", "Intermédiaire", "Légendaire", "Bottes", "Consommable"]
COLORS = {"A": (0.9, 0.42, 0.28), "T": (0.98, 0.78, 0.3), "S": (0.55, 0.4, 0.75), "M": (0.45, 0.6, 0.98), "D": (0.5, 0.78, 0.55), "U": (0.4, 0.82, 0.8)}
FX = ["OnHit", "OnHitHp", "Spellblade", "Burn", "Chill", "Frost", "Wound", "Thorns", "Lifeline", "Revive", "Execute", "Giant", "Rage", "Energize", "Swift", "Trophy", "TrophyAd", "ManaAp", "ManaAd", "HpAd", "Amp", "CritPower", "Aura", "Scorch", "Income", "Bounty", "ManaFlow", "Guard", "Momentum", "Hunter", "Siege", "Heal", "Mana", "ElixAd", "ElixAp", "ElixHp", "WardRefill", "ActStasis", "ActCleanse", "ActHaste", "ActDash", "ActShield", "ActHeal", "ActNuke", "ActSlow", "ActFury"]

items = []
keys = {}
for n, line in enumerate(open(SRC, encoding="utf-8"), 1):
    line = line.strip()
    if not line or line.startswith("#"):
        continue
    p = [x.strip() for x in line.split("|")]
    if len(p) != 8:
        sys.exit("ligne %d : 8 champs attendus, %d trouvés" % (n, len(p)))
    key, name, tci, comp, price, stats, fx, motif = p
    tier, cls, icon = tci.split()
    st = {}
    for tok in stats.split():
        m = re.fullmatch(r"([a-z]+?)(\.?\d[\d.]*)", tok)
        if not m or m.group(1) not in STATS:
            sys.exit("ligne %d : statistique inconnue « %s »" % (n, tok))
        st[m.group(1)] = float(m.group(2))
    fxs = []
    for tok in fx.split():
        k, v = tok.split(":")
        if k not in FX:
            sys.exit("ligne %d : effet inconnu « %s »" % (n, k))
        fxs.append((k, float(v)))
    if key in keys:
        sys.exit("ligne %d : clé en double « %s »" % (n, key))
    keys[key] = len(items)
    items.append(dict(key=key, name=name, tier=int(tier), cls=cls, icon=int(icon), comp=[] if comp == "-" else comp.split("+"), price=float(price), stats=st, fx=fxs, motif=motif))

names = collections.Counter(i["name"] for i in items)
dup = [n for n, c in names.items() if c > 1]
if dup:
    sys.exit("noms en double : %s" % dup)
for it in items:
    for c in it["comp"]:
        if c not in keys:
            sys.exit("%s : composant inconnu « %s »" % (it["key"], c))
        if keys[c] >= keys[it["key"]]:
            sys.exit("%s : le composant « %s » doit être défini avant" % (it["key"], c))
    it["cost"] = it["price"] + sum(items[keys[c]]["cost"] for c in it["comp"])
if len(items) > 250:
    sys.exit("trop d'objets pour un identifiant sur un octet")

# ------------------------------------------------------------------ Rust
out = ["//! Catalogue des objets — FICHIER GÉNÉRÉ par tools/objets/generer.py à partir de tools/objets/catalogue.txt.", "//! Ne pas modifier à la main.", "use crate::defs::{IFx, ItemDef, ItemStats, ZS};", "", "pub const ITEM_COUNT: usize = %d;" % len(items), ""]
for i, it in enumerate(items):
    out.append("pub const %s: u8 = %d;" % (it["key"].upper(), i))
out += ["", "pub static ITEMS: [ItemDef; ITEM_COUNT] = ["]
for it in items:
    st = ", ".join("%s: %s" % (RS_STAT.get(k, k), repr(float(v))) for k, v in it["stats"].items())
    st = "ItemStats { %s%s..ZS }" % (st, ", " if st else "")
    fx = ", ".join("(IFx::%s, %s)" % (k, repr(float(v))) for k, v in it["fx"])
    frm = ", ".join(c.upper() for c in it["comp"])
    col = COLORS[it["cls"]]
    out.append('    ItemDef { name: "%s", cost: %s, from: &[%s], stats: %s, color: [%s, %s, %s], tier: %d, class: %d, icon: %d, fx: &[%s] },' % (it["name"], repr(it["cost"]), frm, st, col[0], col[1], col[2], it["tier"], CLASSES.index(it["cls"]), it["icon"], fx))
out.append("];")
open(OUT_RS, "w", encoding="utf-8").write("\n".join(out) + "\n")

# ------------------------------------------------------------------ consignes d'illustration
STYLE = "Icône d'objet de jeu vidéo entièrement peinte, format carré, style animation japonaise et manga, cel-shading doux, contour encré fin brun foncé, couleurs chaudes, lumineuses et saturées, formes rondes aux proportions légèrement exagérées, reflets nets sur le métal et la laque."
CADRE = "Un seul objet en gros plan, entier, centré, en diagonale ou de trois quarts, remplissant 85 à 90 % du carré ; lumière chaude en haut à gauche et liseré de lumière vive sur le bord opposé ; fond simple sans décor ; lisible en très petite taille. Aucun personnage, aucune main, aucun texte, aucun cadre ni bordure."
AMBIANCE = {
    "A": ("halo rouge vermillon virant au brun rouge sur les bords", "des rayons de soleil levant"),
    "T": ("halo jaune doré virant à l'ocre sur les bords", "des traits de vent"),
    "S": ("halo violet virant à l'indigo nuit sur les bords", "un croissant de lune et de la brume"),
    "M": ("halo bleu virant au lavande sur les bords", "des étoiles et des volutes"),
    "D": ("halo vert jade virant au vert sapin sur les bords", "des écailles ou un tomoe"),
    "U": ("halo turquoise virant au bleu canard sur les bords", "des pétales de cerisier"),
}
RICHESSE = [
    "Objet modeste et un peu usé, matériaux simples, charme artisanal.",
    "Objet neuf mais sans ornement, un seul matériau dominant.",
    "Objet soigné aux ornements visibles : tresse, gravure, cordon ou garde travaillée.",
    "Pièce d'exception : accents d'or, aura lumineuse discrète, quelques pétales ou étincelles en suspension.",
    "La paire entière, de trois quarts, l'une légèrement devant l'autre.",
    "Présentation appétissante et soignée, vapeur légère ou reflets brillants.",
]
INDICES = {
    "OnHit": "de petites étincelles magiques jaillissent de sa pointe",
    "OnHitHp": "son tranchant paraît énorme et menaçant, une entaille lumineuse le suit",
    "Spellblade": "un éclair bleu court le long de l'objet, comme s'il venait d'être chargé de magie",
    "Burn": "des flammes stylisées l'enveloppent et laissent des braises flottantes",
    "Chill": "du givre et de petits cristaux de glace recouvrent une partie de l'objet",
    "Frost": "un souffle de givre et des flocons s'en échappent",
    "Wound": "des barbelures ou des crocs acérés, avec une unique goutte rouge",
    "Thorns": "des piquants hérissent sa surface",
    "Lifeline": "une bulle protectrice translucide l'entoure",
    "Revive": "des plumes de feu dorées s'élèvent autour de lui",
    "Execute": "une lueur rouge inquiétante souligne son fil",
    "Giant": "il paraît surdimensionné, épais et lourd",
    "Rage": "des traits de vitesse et des rubans claquent autour de lui",
    "Energize": "de petits éclairs jaunes crépitent autour de lui",
    "Swift": "des volutes de vent et quelques feuilles tourbillonnent à sa suite",
    "Trophy": "de petites flammes d'âmes bleutées gravitent autour de lui",
    "TrophyAd": "des pompons ou des trophées y sont accrochés, comptant ses victoires",
    "ManaAp": "de l'eau lumineuse y circule en spirale",
    "ManaAd": "une vague bleue en épouse la forme",
    "HpAd": "il est massif, large et lourd, d'une solidité évidente",
    "Amp": "une constellation et une étoile à cinq branches brillent au-dessus de lui",
    "CritPower": "un éclat blanc en étoile marque son point le plus acéré",
    "Aura": "un cercle de lumière douce rayonne à partir de lui",
    "Scorch": "de la chaleur vibre autour de lui, avec des braises et une lueur de lave",
    "Income": "quelques pièces de monnaie percées, enfilées sur un cordon, l'accompagnent",
    "Bounty": "des pièces d'or et de petits lingots sont posés à côté",
    "ManaFlow": "des gouttes d'eau bleue lumineuse perlent à sa surface",
    "Guard": "il est renforcé de plaques et de rivets, visiblement fait pour encaisser",
    "Momentum": "un nuage de poussière et des traits de course partent de lui",
    "Hunter": "une feuille et une empreinte de patte rappellent la forêt et la chasse",
    "Siege": "un fanion de guerre y est attaché",
    "Heal": "une lueur verte apaisante et de petites croix de lumière s'en dégagent",
    "Mana": "une vapeur bleutée et scintillante s'en élève",
    "ElixAd": "un sceau rouge de force ferme le récipient, une vapeur rouge s'en échappe",
    "ElixAp": "une fumée violette piquée d'étoiles s'en élève",
    "ElixHp": "une vapeur grise épaisse et réconfortante s'en élève",
    "WardRefill": "une petite flamme en forme d'œil brille à l'intérieur",
    "ActStasis": "des grains de sable dorés restent suspendus, immobiles dans l'air",
    "ActCleanse": "une onde d'eau claire et des pétales blancs s'en écartent",
    "ActHaste": "des rubans et des volutes filent derrière lui",
    "ActDash": "une traînée de lumière en arc suggère un bond",
    "ActShield": "un bouclier de lumière hexagonal se déploie devant lui",
    "ActHeal": "des volutes de fumée d'encens verte montent en spirale",
    "ActNuke": "un petit tourbillon de vent se forme au-dessus de lui",
    "ActSlow": "des ondes de choc concentriques partent de sa base",
    "ActFury": "une aura orangée et vive l'enveloppe",
}


def consigne(it):
    couleur, decor = AMBIANCE[it["cls"]]
    indices = [INDICES[k] for k, _ in it["fx"] if k in INDICES]
    effets = (" Effets visuels : " + " ; ".join(indices) + ".") if indices else ""
    return "%s Sujet : « %s » — %s.%s %s Fond : %s, avec en filigrane discret %s. %s" % (STYLE, it["name"], it["motif"], effets, RICHESSE[it["tier"]], couleur, decor, CADRE)


md = []
for t in [0, 1, 4, 5, 2, 3]:
    sel = [i for i in items if i["tier"] == t]
    md.append("\n### %s (%d)\n" % (TIER_NAMES[t], len(sel)))
    for it in sel:
        fichier = "objet_%03d_%s.png" % (keys[it["key"]], it["key"])
        c = consigne(it)
        md.append("**%s** — %s · `%s`\n\n> %s\n" % (it["name"], CLASS_NAMES[CLASSES.index(it["cls"])], fichier, c))
open(OUT_MD, "w", encoding="utf-8").write(open(HEAD_MD, encoding="utf-8").read() + "\n%d objets à illustrer.\n" % len(items) + "\n".join(md) + "\n")

# ------------------------------------------------------------------ bilan
by_tier = collections.Counter(i["tier"] for i in items)
print("%d objets :" % len(items), ", ".join("%s %d" % (TIER_NAMES[t], by_tier[t]) for t in sorted(by_tier)))
leg = [i for i in items if i["tier"] == 3]
print("légendaires par classe :", ", ".join("%s %d" % (CLASS_NAMES[k], sum(1 for i in leg if i["cls"] == c)) for k, c in enumerate(CLASSES)))
for t in sorted(by_tier):
    c = sorted(i["cost"] for i in items if i["tier"] == t)
    print("  %-14s prix %4.0f à %4.0f (médiane %4.0f)" % (TIER_NAMES[t], c[0], c[-1], c[len(c) // 2]))
print("effets utilisés :", ", ".join("%s %d" % (k, v) for k, v in collections.Counter(k for i in items for k, _ in i["fx"]).most_common()))
