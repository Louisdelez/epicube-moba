//! Cartes du jeu : zones praticables, voies, structures, camps de jungle et navigation.
use crate::proto::{Kind, MonsterKind};
use glam::Vec2;
use std::collections::BinaryHeap;
use std::sync::OnceLock;

pub const NO_LANE: usize = usize::MAX;
pub const MAP_COUNT: usize = 3;

/// Forme praticable élémentaire ; la carte est l'union de ces formes.
#[derive(Clone, Copy)]
pub enum Shape {
    Capsule(Vec2, Vec2, f32),
    Circle(Vec2, f32),
    Rect(Vec2, Vec2),
}

fn seg_closest(a: Vec2, b: Vec2, p: Vec2) -> Vec2 {
    let ab = b - a;
    let l2 = ab.length_squared();
    if l2 < 1e-6 {
        return a;
    }
    a + ab * ((p - a).dot(ab) / l2).clamp(0.0, 1.0)
}

impl Shape {
    pub fn contains(&self, p: Vec2, r: f32) -> bool {
        match *self {
            Shape::Capsule(a, b, rad) => seg_closest(a, b, p).distance(p) <= rad - r,
            Shape::Circle(c, rad) => c.distance(p) <= rad - r,
            Shape::Rect(min, max) => p.x >= min.x + r && p.x <= max.x - r && p.y >= min.y + r && p.y <= max.y - r,
        }
    }

    /// Point le plus proche de `p` à l'intérieur de la forme rétrécie de `r`.
    pub fn clamp(&self, p: Vec2, r: f32) -> Vec2 {
        match *self {
            Shape::Capsule(a, b, rad) => {
                let q = seg_closest(a, b, p);
                let d = p - q;
                let lim = (rad - r).max(0.0);
                if d.length() > lim {
                    q + d.normalize_or_zero() * lim
                } else {
                    p
                }
            }
            Shape::Circle(c, rad) => {
                let d = p - c;
                let lim = (rad - r).max(0.0);
                if d.length() > lim {
                    c + d.normalize_or_zero() * lim
                } else {
                    p
                }
            }
            Shape::Rect(min, max) => Vec2::new(p.x.clamp(min.x + r, max.x - r), p.y.clamp(min.y + r, max.y - r)),
        }
    }
}

pub struct StructDef {
    pub kind: Kind,
    pub team: u8,
    pub pos: Vec2,
    pub lane: usize,
    pub hp: f32,
    pub ad: f32,
    /// Structures qui doivent toutes être détruites avant celle-ci.
    pub all: Vec<usize>,
    /// Si non vide : au moins une de ces structures doit être détruite.
    pub any: Vec<usize>,
}

/// Touffe d'herbes hautes (capsule) : une unité dedans est cachée des ennemis éloignés.
#[derive(Clone, Copy)]
pub struct Brush {
    pub a: Vec2,
    pub b: Vec2,
    pub r: f32,
}

pub struct CampDef {
    pub pos: Vec2,
    pub monsters: Vec<(MonsterKind, Vec2)>,
    pub respawn: f32,
    pub first: f32,
    /// Variété des créatures du camp (choisit le yōkai affiché).
    pub variant: u8,
}

/// Grille de navigation pour la recherche de chemin.
pub struct Nav {
    pub cell: f32,
    pub w: usize,
    pub h: usize,
    pub origin: Vec2,
    pub walk: Vec<bool>,
}

pub struct MapDef {
    pub id: u8,
    pub name: &'static str,
    pub desc: &'static str,
    pub team_size: usize,
    pub min: Vec2,
    pub max: Vec2,
    pub shapes: Vec<Shape>,
    pub fountains: [Vec2; 2],
    /// Points de passage de chaque voie, du nexus de l'équipe 0 à celui de l'équipe 1.
    pub lanes: Vec<Vec<Vec2>>,
    pub lane_names: Vec<&'static str>,
    pub structs: Vec<StructDef>,
    pub camps: Vec<CampDef>,
    /// Autels capturables.
    pub altars: Vec<Vec2>,
    pub brush: Vec<Brush>,
    /// Disques des bases (centre, rayon) pour le rendu du sol.
    pub bases: Vec<(Vec2, f32)>,
    /// Lit de rivière (capsules) : le terrain y est creusé.
    pub river: Vec<(Vec2, Vec2, f32)>,
    /// Grottes décoratives (centre de la poche).
    pub caves: Vec<Vec2>,
    pub nav: Nav,
}

#[derive(PartialEq)]
struct Node(f32, usize);
impl Eq for Node {}
impl Ord for Node {
    fn cmp(&self, o: &Self) -> std::cmp::Ordering {
        o.0.partial_cmp(&self.0).unwrap_or(std::cmp::Ordering::Equal)
    }
}
impl PartialOrd for Node {
    fn partial_cmp(&self, o: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(o))
    }
}

impl MapDef {
    /// Indice de la touffe d'herbes contenant `p`, s'il y en a une.
    pub fn brush_at(&self, p: Vec2) -> Option<usize> {
        self.brush.iter().position(|b| seg_closest(b.a, b.b, p).distance(p) <= b.r)
    }

    /// Ligne de vue sur la grille de navigation (rapide).
    pub fn sight(&self, a: Vec2, b: Vec2) -> bool {
        let d = a.distance(b);
        let n = (d / 1.0).ceil().max(1.0) as usize;
        (1..n).all(|i| {
            let (x, y) = self.cell_of(a.lerp(b, i as f32 / n as f32));
            self.cell_ok(x, y)
        })
    }

    pub fn walkable(&self, p: Vec2, r: f32) -> bool {
        self.shapes.iter().any(|s| s.contains(p, r))
    }

    /// Ramène un point dans la zone praticable.
    pub fn clamp(&self, p: Vec2, r: f32) -> Vec2 {
        let mut best = p;
        let mut bd = f32::MAX;
        for s in &self.shapes {
            let q = s.clamp(p, r);
            let d = q.distance_squared(p);
            if d < bd {
                bd = d;
                best = q;
                if d < 1e-8 {
                    break;
                }
            }
        }
        best
    }

    /// Ligne droite dégagée entre deux points ?
    pub fn los(&self, a: Vec2, b: Vec2, r: f32) -> bool {
        let d = a.distance(b);
        let n = (d / 0.75).ceil().max(1.0) as usize;
        (0..=n).all(|i| self.walkable(a.lerp(b, i as f32 / n as f32), r))
    }

    pub fn lane_len(&self, lane: usize) -> f32 {
        self.lanes[lane].windows(2).map(|w| w[0].distance(w[1])).sum()
    }

    /// Abscisse curviligne du point de la voie le plus proche de `p`.
    pub fn lane_progress(&self, lane: usize, p: Vec2) -> f32 {
        let mut acc = 0.0;
        let mut best = 0.0;
        let mut bd = f32::MAX;
        for w in self.lanes[lane].windows(2) {
            let q = seg_closest(w[0], w[1], p);
            let d = q.distance_squared(p);
            if d < bd {
                bd = d;
                best = acc + w[0].distance(q);
            }
            acc += w[0].distance(w[1]);
        }
        best
    }

    /// Point et direction de la voie à l'abscisse `s`.
    pub fn lane_at(&self, lane: usize, s: f32) -> (Vec2, Vec2) {
        let pts = &self.lanes[lane];
        let mut left = s.max(0.0);
        for w in pts.windows(2) {
            let l = w[0].distance(w[1]);
            if left <= l {
                return (w[0].lerp(w[1], left / l.max(1e-4)), (w[1] - w[0]).normalize_or_zero());
            }
            left -= l;
        }
        let n = pts.len();
        (pts[n - 1], (pts[n - 1] - pts[n - 2]).normalize_or_zero())
    }

    fn cell_of(&self, p: Vec2) -> (i32, i32) {
        let q = (p - self.nav.origin) / self.nav.cell;
        (q.x.floor() as i32, q.y.floor() as i32)
    }

    fn cell_center(&self, x: i32, y: i32) -> Vec2 {
        self.nav.origin + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * self.nav.cell
    }

    fn cell_ok(&self, x: i32, y: i32) -> bool {
        x >= 0 && y >= 0 && (x as usize) < self.nav.w && (y as usize) < self.nav.h && self.nav.walk[y as usize * self.nav.w + x as usize]
    }

    fn nearest_cell(&self, p: Vec2) -> Option<(i32, i32)> {
        let (cx, cy) = self.cell_of(p);
        for rad in 0..6i32 {
            let mut best = None;
            let mut bd = f32::MAX;
            for dy in -rad..=rad {
                for dx in -rad..=rad {
                    if dx.abs().max(dy.abs()) != rad || !self.cell_ok(cx + dx, cy + dy) {
                        continue;
                    }
                    let d = self.cell_center(cx + dx, cy + dy).distance_squared(p);
                    if d < bd {
                        bd = d;
                        best = Some((cx + dx, cy + dy));
                    }
                }
            }
            if best.is_some() {
                return best;
            }
        }
        None
    }

    /// Chemin de `from` à `to` (points de passage, départ exclu, arrivée incluse).
    pub fn find_path(&self, from: Vec2, to: Vec2) -> Vec<Vec2> {
        let r = 0.45;
        let to = self.clamp(to, 0.5);
        if self.los(from, to, r) {
            return vec![to];
        }
        let (Some(start), Some(goal)) = (self.nearest_cell(from), self.nearest_cell(to)) else {
            return vec![to];
        };
        let w = self.nav.w;
        let idx = |c: (i32, i32)| c.1 as usize * w + c.0 as usize;
        let n = self.nav.w * self.nav.h;
        let mut g = vec![f32::MAX; n];
        let mut prev = vec![usize::MAX; n];
        let mut open = BinaryHeap::new();
        let goal_c = self.cell_center(goal.0, goal.1);
        g[idx(start)] = 0.0;
        open.push(Node(0.0, idx(start)));
        let gi = idx(goal);
        let mut found = false;
        while let Some(Node(_, cur)) = open.pop() {
            if cur == gi {
                found = true;
                break;
            }
            let (cx, cy) = ((cur % w) as i32, (cur / w) as i32);
            for (dx, dy) in [(1, 0), (-1, 0), (0, 1), (0, -1), (1, 1), (1, -1), (-1, 1), (-1, -1)] {
                let (nx, ny) = (cx + dx, cy + dy);
                if !self.cell_ok(nx, ny) {
                    continue;
                }
                if dx != 0 && dy != 0 && (!self.cell_ok(cx + dx, cy) || !self.cell_ok(cx, cy + dy)) {
                    continue;
                }
                let ni = idx((nx, ny));
                let cost = g[cur] + if dx != 0 && dy != 0 { 1.4142 } else { 1.0 };
                if cost < g[ni] {
                    g[ni] = cost;
                    prev[ni] = cur;
                    let hcost = self.cell_center(nx, ny).distance(goal_c) / self.nav.cell;
                    open.push(Node(cost + hcost, ni));
                }
            }
        }
        if !found {
            return vec![to];
        }
        let mut cells = Vec::new();
        let mut cur = gi;
        while cur != usize::MAX {
            cells.push(self.cell_center((cur % w) as i32, (cur / w) as i32));
            cur = prev[cur];
        }
        cells.reverse();
        cells.push(to);
        // Lissage : on saute directement au point visible le plus lointain.
        let mut out = Vec::new();
        let mut at = from;
        let mut i = 0;
        while i < cells.len() {
            let mut j = cells.len() - 1;
            while j > i && !self.los(at, cells[j], r) {
                j -= 1;
            }
            out.push(cells[j]);
            at = cells[j];
            i = j + 1;
        }
        out
    }
}

fn build_nav(m: &mut MapDef) {
    let cell = 1.5;
    let w = ((m.max.x - m.min.x) / cell).ceil() as usize;
    let h = ((m.max.y - m.min.y) / cell).ceil() as usize;
    let mut walk = vec![false; w * h];
    for y in 0..h {
        for x in 0..w {
            let c = m.min + Vec2::new(x as f32 + 0.5, y as f32 + 0.5) * cell;
            walk[y * w + x] = m.walkable(c, 0.7);
        }
    }
    m.nav = Nav { cell, w, h, origin: m.min, walk };
}

fn v(x: f32, z: f32) -> Vec2 {
    Vec2::new(x, z)
}

fn polyline(shapes: &mut Vec<Shape>, pts: &[Vec2], r: f32) {
    for w in pts.windows(2) {
        shapes.push(Shape::Capsule(w[0], w[1], r));
    }
}

struct SB {
    list: Vec<StructDef>,
}

impl SB {
    fn tower(&mut self, pos: Vec2, lane: usize, hp: f32, ad: f32, all: Vec<usize>, any: Vec<usize>) -> usize {
        self.list.push(StructDef { kind: Kind::Tower, team: 0, pos, lane, hp, ad, all, any });
        self.list.len() - 1
    }
    fn other(&mut self, kind: Kind, pos: Vec2, lane: usize, hp: f32, all: Vec<usize>, any: Vec<usize>) -> usize {
        self.list.push(StructDef { kind, team: 0, pos, lane, hp, ad: 0.0, all, any });
        self.list.len() - 1
    }
    /// Duplique les structures de l'équipe 0 pour l'équipe 1 par symétrie.
    fn finish(self, mirror: impl Fn(Vec2) -> Vec2) -> Vec<StructDef> {
        let n = self.list.len();
        let mut out = self.list;
        for i in 0..n {
            let s = &out[i];
            let d = StructDef {
                kind: s.kind,
                team: 1,
                pos: mirror(s.pos),
                lane: s.lane,
                hp: s.hp,
                ad: s.ad,
                all: s.all.iter().map(|k| k + n).collect(),
                any: s.any.iter().map(|k| k + n).collect(),
            };
            out.push(d);
        }
        out
    }
}

fn empty_nav() -> Nav {
    Nav { cell: 1.5, w: 0, h: 0, origin: Vec2::ZERO, walk: Vec::new() }
}

/// Carte 0 : le pont gelé, une seule voie (1 contre 1).
fn duel() -> MapDef {
    let mut sb = SB { list: Vec::new() };
    let outer = sb.tower(v(-14.0, 0.0), 0, 3000.0, 150.0, vec![], vec![]);
    let inner = sb.tower(v(-30.0, 0.0), 0, 3200.0, 170.0, vec![outer], vec![]);
    let inhib = sb.other(Kind::Inhibitor, v(-37.0, 0.0), 0, 2600.0, vec![inner], vec![]);
    let t1 = sb.tower(v(-44.5, 4.2), NO_LANE, 2500.0, 150.0, vec![inner], vec![inhib]);
    let t2 = sb.tower(v(-44.5, -4.2), NO_LANE, 2500.0, 150.0, vec![inner], vec![inhib]);
    sb.other(Kind::Nexus, v(-50.0, 0.0), NO_LANE, 4500.0, vec![t1, t2], vec![]);
    let mut m = MapDef {
        id: 0,
        name: "Pont des cerisiers",
        desc: "Duel 1 contre 1 sur une seule voie.",
        team_size: 1,
        min: v(-66.0, -14.0),
        max: v(66.0, 14.0),
        shapes: vec![Shape::Rect(v(-62.0, -7.0), v(62.0, 7.0)), Shape::Rect(v(-62.0, -11.0), v(-40.0, 11.0)), Shape::Rect(v(40.0, -11.0), v(62.0, 11.0))],
        fountains: [v(-58.0, 0.0), v(58.0, 0.0)],
        lanes: vec![vec![v(-50.0, 0.0), v(50.0, 0.0)]],
        lane_names: vec!["voie"],
        structs: sb.finish(|p| v(-p.x, p.y)),
        camps: Vec::new(),
        altars: Vec::new(),
        brush: [(-1.0f32, -1.0f32), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)].iter().map(|&(sx, sz)| Brush { a: v(sx * 9.0, sz * 5.5), b: v(sx * 4.5, sz * 5.5), r: 1.3 }).collect(),
        bases: Vec::new(),
        river: Vec::new(),
        caves: Vec::new(),
        nav: empty_nav(),
    };
    build_nav(&mut m);
    m
}

/// Carte 1 : deux voies et une jungle centrale (3 contre 3).
fn trio() -> MapDef {
    let mx = |p: Vec2| v(-p.x, p.y);
    let mz = |p: Vec2| v(p.x, -p.y);
    // Deux voies resserrées : environ 58 m entre leurs bords extérieurs, pour 154 m de large.
    let top: Vec<Vec2> = vec![v(-64.0, 0.0), v(-52.0, -12.0), v(-36.0, -21.0), v(0.0, -23.0), v(36.0, -21.0), v(52.0, -12.0), v(64.0, 0.0)];
    let bot: Vec<Vec2> = top.iter().map(|&p| mz(p)).collect();
    let mut shapes = vec![Shape::Circle(v(-62.0, 0.0), 17.5), Shape::Circle(v(62.0, 0.0), 17.5)];
    polyline(&mut shapes, &top, 6.2);
    polyline(&mut shapes, &bot, 6.2);
    // Jungle : aucun chemin droit au milieu, seulement des sentiers sinueux reliés aux deux voies.
    shapes.push(Shape::Circle(v(0.0, 6.0), 4.2));
    for s in [-1.0f32, 1.0] {
        // Clairière de l'autel
        shapes.push(Shape::Circle(v(s * 13.0, 0.0), 5.8));
        // Boucle latérale d'une voie à l'autre
        polyline(&mut shapes, &[v(s * 27.0, -19.0), v(s * 25.0, -9.0), v(s * 24.0, 0.0), v(s * 25.0, 9.0), v(s * 27.0, 19.0)], 3.0);
        // Camps en alcôve : une poche reliée au sentier par un goulet
        for z in [-6.5f32, 6.5] {
            polyline(&mut shapes, &[v(s * 25.0, z * 1.1), v(s * 34.0, z)], 2.2);
            shapes.push(Shape::Circle(v(s * 34.0, z), 3.9));
        }
        // De la boucle latérale à l'autel, de la voie du haut à l'autel
        polyline(&mut shapes, &[v(s * 24.0, 0.0), v(s * 19.0, 2.6), v(s * 13.0, 0.0)], 2.7);
        polyline(&mut shapes, &[v(s * 7.0, -18.0), v(s * 9.5, -11.0), v(s * 13.0, 0.0)], 2.7);
        // De l'autel à la clairière centrale, puis vers la voie du bas
        polyline(&mut shapes, &[v(s * 13.0, 0.0), v(s * 7.0, 4.6), v(0.0, 6.0)], 2.7);
        polyline(&mut shapes, &[v(0.0, 6.0), v(s * 5.0, 11.5), v(s * 8.0, 18.0)], 2.7);
    }
    // Grotte au nord de la voie du haut : une poche à une seule entrée
    polyline(&mut shapes, &[v(0.0, -27.5), v(0.0, -35.0)], 3.4);
    shapes.push(Shape::Circle(v(0.0, -39.0), 6.2));

    let mut sb = SB { list: Vec::new() };
    let mut inhibs = Vec::new();
    for (lane, f) in [(0usize, 1.0f32), (1, -1.0)] {
        let p = |x: f32, z: f32| v(x, z * f);
        let outer = sb.tower(p(-17.0, -22.0), lane, 2800.0, 150.0, vec![], vec![]);
        let inner = sb.tower(p(-42.5, -17.3), lane, 3000.0, 165.0, vec![outer], vec![]);
        inhibs.push(sb.other(Kind::Inhibitor, p(-56.0, -8.0), lane, 2400.0, vec![inner], vec![]));
    }
    let t1 = sb.tower(v(-59.5, -3.6), NO_LANE, 2500.0, 150.0, vec![], inhibs.clone());
    let t2 = sb.tower(v(-59.5, 3.6), NO_LANE, 2500.0, 150.0, vec![], inhibs.clone());
    sb.other(Kind::Nexus, v(-64.0, 0.0), NO_LANE, 4500.0, vec![t1, t2], vec![]);

    let mut camps = Vec::new();
    for s in [-1.0f32, 1.0] {
        camps.push(CampDef { pos: v(s * 34.0, -6.5), monsters: vec![(MonsterKind::Small, v(-1.2, -0.6)), (MonsterKind::Small, v(1.2, -0.6)), (MonsterKind::Small, v(0.0, 1.2))], respawn: 50.0, first: 35.0, variant: 0 });
        camps.push(CampDef { pos: v(s * 34.0, 6.5), monsters: vec![(MonsterKind::Big, v(0.0, 0.0)), (MonsterKind::Small, v(s * 1.6, 1.3))], respawn: 60.0, first: 35.0, variant: 1 });
    }
    camps.push(CampDef { pos: v(0.0, -39.5), monsters: vec![(MonsterKind::Epic, v(0.0, 0.0))], respawn: 240.0, first: 240.0, variant: 0 });
    camps.push(CampDef { pos: v(0.0, 6.0), monsters: vec![(MonsterKind::Small, v(-1.2, -0.6)), (MonsterKind::Small, v(1.2, -0.6)), (MonsterKind::Small, v(0.0, 1.2))], respawn: 50.0, first: 35.0, variant: 2 });

    let mut m = MapDef {
        id: 1,
        name: "Vallée des deux sanctuaires",
        desc: "3 contre 3 : une voie en haut, une en bas, la jungle et ses deux autels au milieu, la grotte du Daitengu au nord.",
        team_size: 3,
        min: v(-82.0, -48.0),
        max: v(82.0, 33.0),
        shapes,
        fountains: [v(-74.0, 0.0), v(74.0, 0.0)],
        lanes: vec![top, bot],
        lane_names: vec!["haut", "bas"],
        structs: sb.finish(mx),
        camps,
        altars: vec![v(-13.0, 0.0), v(13.0, 0.0)],
        brush: {
            let mut l = Vec::new();
            for sx in [-1.0f32, 1.0] {
                for sz in [-1.0f32, 1.0] {
                    // Bord intérieur des voies près du centre, bord extérieur à mi-voie
                    l.push(Brush { a: v(sx * 17.0, sz * 18.0), b: v(sx * 12.0, sz * 18.3), r: 1.2 });
                    l.push(Brush { a: v(sx * 27.0, sz * 26.4), b: v(sx * 22.0, sz * 26.8), r: 1.2 });
                }
                // Bord des clairières d'autel, sentier du haut et entrée de la grotte
                l.push(Brush { a: v(sx * 17.4, 2.0), b: v(sx * 15.0, 4.2), r: 1.1 });
                l.push(Brush { a: v(sx * 8.3, -14.5), b: v(sx * 9.2, -11.5), r: 1.0 });
                l.push(Brush { a: v(sx * 2.3, -33.5), b: v(sx * 2.3, -30.5), r: 1.0 });
            }
            l
        },
        bases: vec![(v(-62.0, 0.0), 17.5), (v(62.0, 0.0), 17.5)],
        river: Vec::new(),
        caves: vec![v(0.0, -39.0)],
        nav: empty_nav(),
    };
    // Mise à l'échelle réelle : 154 unités de large (15 398 unités de jeu à l'échelle 1/100).
    let k = 77.0 / 82.0;
    let sx = |p: Vec2| v(p.x * k, p.y);
    for s in m.shapes.iter_mut() {
        *s = match *s {
            Shape::Capsule(a, b, r) => Shape::Capsule(sx(a), sx(b), r),
            Shape::Circle(c, r) => Shape::Circle(sx(c), r),
            Shape::Rect(a, b) => Shape::Rect(sx(a), sx(b)),
        };
    }
    m.min = sx(m.min);
    m.max = sx(m.max);
    m.fountains = [sx(m.fountains[0]), sx(m.fountains[1])];
    for l in m.lanes.iter_mut() {
        for p in l.iter_mut() {
            *p = sx(*p);
        }
    }
    for st in m.structs.iter_mut() {
        st.pos = sx(st.pos);
    }
    for c in m.camps.iter_mut() {
        c.pos = sx(c.pos);
    }
    for a in m.altars.iter_mut() {
        *a = sx(*a);
    }
    for b in m.brush.iter_mut() {
        b.a = sx(b.a);
        b.b = sx(b.b);
    }
    for b in m.bases.iter_mut() {
        b.0 = sx(b.0);
    }
    build_nav(&mut m);
    m
}

/// Carte 2 : trois voies, une rivière et quatre quartiers de jungle (5 contre 5).
fn rift() -> MapDef {
    // Symétries : m1 échange les deux équipes, m2 échange les voies haut et bas.
    let m1 = |p: Vec2| v(p.y, p.x);
    let m2 = |p: Vec2| v(-p.y, -p.x);
    let top: Vec<Vec2> = vec![v(-57.0, 57.0), v(-62.0, 38.0), v(-62.0, -48.0), v(-48.0, -62.0), v(38.0, -62.0), v(57.0, -57.0)];
    let mid: Vec<Vec2> = vec![v(-57.0, 57.0), v(57.0, -57.0)];
    let bot: Vec<Vec2> = top.iter().map(|&p| m2(p)).collect();
    let mut shapes = vec![Shape::Circle(v(-54.0, 54.0), 19.5), Shape::Circle(v(54.0, -54.0), 19.5)];
    polyline(&mut shapes, &top, 6.2);
    polyline(&mut shapes, &mid, 6.2);
    polyline(&mut shapes, &bot, 6.2);
    // Rivière et fosses des monstres épiques
    polyline(&mut shapes, &[v(-54.0, -54.0), v(54.0, 54.0)], 4.6);
    // Fosses : une poche à une seule entrée, de chaque côté de la rivière (symétrie centrale)
    let pit = v(-35.7, -24.3);
    for s in [1.0f32, -1.0] {
        polyline(&mut shapes, &[v(-30.5, -30.5) * s, pit * s], 4.0);
        shapes.push(Shape::Circle(pit * s, 5.8));
    }
    // Un quartier de jungle, recopié par symétrie dans les trois autres.
    let (ja, jb, jc) = (v(-45.0, -15.0), v(-43.0, 14.0), v(-26.0, -5.0));
    // Camps en alcôve, à l'écart des carrefours
    let camp_a = v(-48.0, -24.0);
    let camp_b = v(-47.5, 23.0);
    let camp_c = v(-33.0, 4.0);
    let quarter: Vec<Shape> = {
        let mut q = Vec::new();
        polyline(&mut q, &[v(-57.0, -15.0), ja, jc, v(-15.0, -15.0)], 3.2);
        polyline(&mut q, &[ja, jb, v(-31.0, 31.0)], 3.2);
        polyline(&mut q, &[v(-57.0, 14.0), jb], 3.2);
        polyline(&mut q, &[jc, v(-12.0, 12.0)], 3.2);
        for (j, c) in [(ja, camp_a), (jb, camp_b), (jc, camp_c)] {
            q.push(Shape::Circle(j, 3.9));
            polyline(&mut q, &[j, c], 2.3);
            q.push(Shape::Circle(c, 4.3));
        }
        q
    };
    let map_shape = |s: &Shape, f: &dyn Fn(Vec2) -> Vec2| match *s {
        Shape::Capsule(a, b, r) => Shape::Capsule(f(a), f(b), r),
        Shape::Circle(c, r) => Shape::Circle(f(c), r),
        Shape::Rect(a, b) => Shape::Rect(a, b),
    };
    for s in &quarter {
        shapes.push(*s);
        shapes.push(map_shape(s, &m1));
        shapes.push(map_shape(s, &m2));
        shapes.push(map_shape(s, &|p| m1(m2(p))));
    }

    let mut sb = SB { list: Vec::new() };
    let mut inhibs = Vec::new();
    // Voie du haut, puis voie du bas par symétrie
    for (lane, flip) in [(0usize, false), (2, true)] {
        let p = |x: f32, z: f32| if flip { m2(v(x, z)) } else { v(x, z) };
        let outer = sb.tower(p(-62.0, -22.0), lane, 2800.0, 150.0, vec![], vec![]);
        let inner = sb.tower(p(-62.0, 10.0), lane, 3000.0, 160.0, vec![outer], vec![]);
        let third = sb.tower(p(-62.0, 33.0), lane, 3200.0, 170.0, vec![inner], vec![]);
        inhibs.push(sb.other(Kind::Inhibitor, p(-60.6, 43.5), lane, 2400.0, vec![third], vec![]));
    }
    let outer = sb.tower(v(-18.0, 18.0), 1, 2800.0, 150.0, vec![], vec![]);
    let inner = sb.tower(v(-31.0, 31.0), 1, 3000.0, 160.0, vec![outer], vec![]);
    let third = sb.tower(v(-41.5, 41.5), 1, 3200.0, 170.0, vec![inner], vec![]);
    inhibs.push(sb.other(Kind::Inhibitor, v(-47.0, 47.0), 1, 2400.0, vec![third], vec![]));
    let t1 = sb.tower(v(-51.2, 55.8), NO_LANE, 2500.0, 150.0, vec![], inhibs.clone());
    let t2 = sb.tower(v(-55.8, 51.2), NO_LANE, 2500.0, 150.0, vec![], inhibs.clone());
    sb.other(Kind::Nexus, v(-57.0, 57.0), NO_LANE, 4500.0, vec![t1, t2], vec![]);

    let mut camps = Vec::new();
    let fs: [&dyn Fn(Vec2) -> Vec2; 4] = [&|p| p, &m1, &m2, &|p| m1(m2(p))];
    for (qi, f) in fs.into_iter().enumerate() {
        camps.push(CampDef { pos: f(camp_a), monsters: vec![(MonsterKind::Big, v(0.0, 0.0)), (MonsterKind::Small, v(1.8, 1.2))], respawn: 60.0, first: 35.0, variant: 0 });
        camps.push(CampDef { pos: f(camp_b), monsters: vec![(MonsterKind::Small, v(-1.2, -0.6)), (MonsterKind::Small, v(1.2, -0.6)), (MonsterKind::Small, v(0.0, 1.2))], respawn: 50.0, first: 35.0, variant: (1 + qi % 2) as u8 });
        camps.push(CampDef { pos: f(camp_c), monsters: vec![(MonsterKind::Big, v(0.0, 0.0))], respawn: 60.0, first: 35.0, variant: 1 });
    }
    camps.push(CampDef { pos: pit, monsters: vec![(MonsterKind::Epic, v(0.0, 0.0))], respawn: 300.0, first: 300.0, variant: 1 });
    camps.push(CampDef { pos: -pit, monsters: vec![(MonsterKind::Epic, v(0.0, 0.0))], respawn: 360.0, first: 540.0, variant: 2 });

    let mut m = MapDef {
        id: 2,
        name: "Val des trois voies",
        desc: "5 contre 5 : trois voies, une rivière et une grande jungle.",
        team_size: 5,
        min: v(-76.0, -76.0),
        max: v(76.0, 76.0),
        shapes,
        fountains: [v(-66.5, 66.5), v(66.5, -66.5)],
        lanes: vec![top, mid, bot],
        lane_names: vec!["haut", "milieu", "bas"],
        structs: sb.finish(m1),
        camps,
        altars: Vec::new(),
        brush: {
            let mut l = Vec::new();
            let all: [&dyn Fn(Vec2) -> Vec2; 4] = [&|p| p, &m1, &m2, &|p| m1(m2(p))];
            // Motifs dessinés pour un quartier puis recopiés par symétrie
            let base: [(Vec2, Vec2, f32); 7] = [
                (v(-66.4, -32.0), v(-66.4, -26.0), 1.4), // bord extérieur de la voie
                (v(-66.4, -8.0), v(-66.4, -2.0), 1.4),
                (v(-57.6, -40.0), v(-57.6, -35.0), 1.3), // bord intérieur
                (v(-10.6, 17.4), v(-6.6, 13.4), 1.3),    // flanc de la voie du milieu
                (v(10.6, 6.0), v(14.2, 9.6), 1.2),       // berge de la rivière
                (v(-28.6, -7.0), v(-27.0, -8.6), 1.3),   // carrefour de jungle
                (v(-46.0, 10.5), v(-44.0, 9.0), 1.2),    // autre carrefour
            ];
            for f in all {
                for &(a, b, r) in &base {
                    l.push(Brush { a: f(a), b: f(b), r });
                }
            }
            // Entrée des fosses
            for s in [1.0f32, -1.0] {
                l.push(Brush { a: v(-29.0, -34.0) * s, b: v(-26.2, -31.2) * s, r: 1.2 });
            }
            l
        },
        bases: vec![(v(-54.0, 54.0), 19.5), (v(54.0, -54.0), 19.5)],
        river: vec![(v(-54.0, -54.0), v(54.0, 54.0), 4.6)],
        caves: Vec::new(),
        nav: empty_nav(),
    };
    build_nav(&mut m);
    m
}

/// Renvoie la carte demandée (construite une seule fois).
pub fn map(id: u8) -> &'static MapDef {
    static MAPS: OnceLock<Vec<MapDef>> = OnceLock::new();
    let maps = MAPS.get_or_init(|| vec![duel(), trio(), rift()]);
    &maps[(id as usize).min(maps.len() - 1)]
}
