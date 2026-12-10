//! Modèles 3D générés par le programme (aucun fichier externe requis).
//! Primitives simples + modèles sculptés : rochers, sapin, tourelle, cristal, membres, armes, herbes.
use bytemuck::{Pod, Zeroable};
use std::collections::HashMap;
use std::f32::consts::{PI, TAU};

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Vertex {
    pub pos: [f32; 3],
    pub normal: [f32; 3],
    /// Couleur du sommet (multipliée par la couleur de l'instance) : teintes, neige, ombrage cuit.
    pub color: [f32; 3],
}

pub const MESH_COUNT: usize = 43;

#[derive(Clone, Copy, PartialEq)]
pub enum Mesh {
    Cube = 0,
    Cyl = 1,
    Sphere = 2,
    Cone = 3,
    Disc = 4,
    Ring = 5,
    Rock1 = 6,
    Rock2 = 7,
    Rock3 = 8,
    Pine = 9,
    Tower = 10,
    Gem = 11,
    Capsule = 12,
    Torso = 13,
    Blade = 14,
    Shield = 15,
    Tuft = 16,
    // Modèles sculptés sous Blender (vides si les fichiers sont absents)
    Jambe = 17,
    Bras = 18,
    KaelenCorps = 19,
    LyraCorps = 20,
    MorvaneCorps = 21,
    BrakkCorps = 22,
    KaelenArme = 23,
    LyraArme = 24,
    MorvaneArme = 25,
    BrakkArme = 26,
    SbireMelee = 27,
    SbireMage = 28,
    SbireCanon = 29,
    SbireSuper = 30,
    /// Carreau de terrain finement découpé (16 x 16 cases), déformé par la carte de relief.
    Grid = 31,
    Torii = 32,
    Lanterne = 33,
    Bambou = 34,
    // Yōkai de la jungle et grands esprits
    Kitsune = 35,
    Tanuki = 36,
    LanterneFantome = 37,
    Oni = 38,
    Kappa = 39,
    Tengu = 40,
    Dragon = 41,
    Raijin = 42,
}

static LOADED: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

/// Vrai si ce modèle a été chargé depuis un fichier sculpté sous Blender.
pub fn has(m: Mesh) -> bool {
    LOADED.load(std::sync::atomic::Ordering::Relaxed) & (1u64 << m as u64) != 0
}

static SCULPTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Vrai si tous les personnages sculptés sous Blender ont été chargés.
pub fn sculpted() -> bool {
    SCULPTED.load(std::sync::atomic::Ordering::Relaxed)
}

pub const MESH_NAMES: [&str; MESH_COUNT] = ["cube", "cylindre", "sphere", "cone", "disque", "anneau", "rocher_1", "rocher_2", "rocher_3", "sapin", "tourelle", "cristal", "capsule", "torse", "lame", "bouclier", "touffe_herbes", "jambe", "bras", "kaelen_corps", "lyra_corps", "morvane_corps", "brakk_corps", "kaelen_arme", "lyra_arme", "morvane_arme", "brakk_arme", "sbire_melee", "sbire_mage", "sbire_canon", "sbire_super", "grille_terrain", "torii", "lanterne_pierre", "bambou", "yokai_kitsune", "yokai_tanuki", "yokai_lanterne", "yokai_oni", "yokai_kappa", "esprit_tengu", "esprit_dragon", "esprit_raijin"];

pub struct MeshData {
    pub verts: Vec<Vertex>,
    pub idx: Vec<u32>,
    /// (premier index, nombre d'index) par maillage.
    pub ranges: [(u32, u32); MESH_COUNT],
}

type V3 = [f32; 3];
const WHITE: V3 = [1.0, 1.0, 1.0];

fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn norm(a: V3) -> V3 {
    let l = (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt().max(1e-8);
    [a[0] / l, a[1] / l, a[2] / l]
}
fn mix(a: V3, b: V3, t: f32) -> V3 {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn hash3(x: i32, y: i32, z: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ (z as u32).wrapping_mul(2147483647) ^ seed.wrapping_mul(0x9E3779B1);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xFFFFFF) as f32 / 16_777_216.0
}

/// Bruit de valeur 3D lissé, entre 0 et 1.
fn noise3(p: V3, seed: u32) -> f32 {
    let f = [p[0].floor(), p[1].floor(), p[2].floor()];
    let (x, y, z) = (f[0] as i32, f[1] as i32, f[2] as i32);
    let t = [p[0] - f[0], p[1] - f[1], p[2] - f[2]];
    let s = |v: f32| v * v * (3.0 - 2.0 * v);
    let (u, v, w) = (s(t[0]), s(t[1]), s(t[2]));
    let l = |a: f32, b: f32, k: f32| a + (b - a) * k;
    let c = |dx: i32, dy: i32, dz: i32| hash3(x + dx, y + dy, z + dz, seed);
    l(l(l(c(0, 0, 0), c(1, 0, 0), u), l(c(0, 1, 0), c(1, 1, 0), u), v), l(l(c(0, 0, 1), c(1, 0, 1), u), l(c(0, 1, 1), c(1, 1, 1), u), v), w)
}

struct Builder {
    verts: Vec<Vertex>,
    idx: Vec<u32>,
}

impl Builder {
    fn vc(&mut self, p: V3, n: V3, c: V3) -> u32 {
        self.verts.push(Vertex { pos: p, normal: norm(n), color: c });
        (self.verts.len() - 1) as u32
    }
    fn v(&mut self, p: V3, n: V3) -> u32 {
        self.vc(p, n, WHITE)
    }
    fn tri(&mut self, a: u32, b: u32, c: u32) {
        self.idx.extend_from_slice(&[a, b, c]);
    }
    fn quad(&mut self, a: u32, b: u32, c: u32, d: u32) {
        self.tri(a, b, c);
        self.tri(a, c, d);
    }

    /// Triangle à facette plate (normale calculée).
    fn flat_tri(&mut self, a: V3, b: V3, c: V3, col: V3) {
        let mut n = cross(sub(b, a), sub(c, a));
        // Normale orientée vers l'extérieur (loin de l'axe vertical du modèle).
        let mid = [(a[0] + b[0] + c[0]) / 3.0, 0.0, (a[2] + b[2] + c[2]) / 3.0];
        if n[0] * mid[0] + n[2] * mid[2] < 0.0 {
            n = [-n[0], -n[1], -n[2]];
        }
        let (i, j, k) = (self.vc(a, n, col), self.vc(b, n, col), self.vc(c, n, col));
        self.tri(i, j, k);
    }

    /// Pavé à faces plates.
    fn boxc(&mut self, c: V3, half: V3, col: V3) {
        let faces: [(V3, V3, V3); 6] = [
            ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
            ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
            ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
            ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
            ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
            ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
        ];
        for (n, u, w) in faces {
            let p = |su: f32, sw: f32| [c[0] + (n[0] + su * u[0] + sw * w[0]) * half[0], c[1] + (n[1] + su * u[1] + sw * w[1]) * half[1], c[2] + (n[2] + su * u[2] + sw * w[2]) * half[2]];
            // Le dessus reçoit un peu de neige, le dessous est assombri.
            let shade = if n[1] > 0.5 { mix(col, [1.5, 1.6, 1.8], 0.45) } else if n[1] < -0.5 { mix(col, [0.0; 3], 0.4) } else { col };
            let a = self.vc(p(-1.0, -1.0), n, shade);
            let b = self.vc(p(1.0, -1.0), n, shade);
            let d = self.vc(p(1.0, 1.0), n, shade);
            let e = self.vc(p(-1.0, 1.0), n, shade);
            self.quad(a, b, d, e);
        }
    }

    /// Surface de révolution autour de l'axe Y à partir d'un profil (rayon, hauteur, couleur).
    fn lathe(&mut self, prof: &[(f32, f32, V3)], seg: usize) {
        let n = prof.len();
        let base = self.verts.len() as u32;
        for i in 0..n {
            let (a, b) = (prof[i.saturating_sub(1)], prof[(i + 1).min(n - 1)]);
            let (dr, dy) = (b.0 - a.0, b.1 - a.1);
            let l = (dr * dr + dy * dy).sqrt().max(1e-6);
            let (nr, ny) = (dy / l, -dr / l);
            for s in 0..=seg {
                let ang = s as f32 / seg as f32 * TAU;
                let (c, sn) = (ang.cos(), ang.sin());
                self.vc([prof[i].0 * c, prof[i].1, prof[i].0 * sn], [nr * c, ny, nr * sn], prof[i].2);
            }
        }
        let ring = seg as u32 + 1;
        for i in 0..(n as u32 - 1) {
            for s in 0..seg as u32 {
                let a = base + i * ring + s;
                self.quad(a, a + 1, a + ring + 1, a + ring);
            }
        }
    }

    /// Recalcule des normales lissées pour les sommets ajoutés depuis `v0` / `i0`.
    fn smooth(&mut self, v0: usize, i0: usize) {
        let mut acc = vec![[0.0f32; 3]; self.verts.len() - v0];
        for t in self.idx[i0..].chunks_exact(3) {
            let (a, b, c) = (self.verts[t[0] as usize].pos, self.verts[t[1] as usize].pos, self.verts[t[2] as usize].pos);
            let n = cross(sub(b, a), sub(c, a));
            for &k in t {
                let e = &mut acc[k as usize - v0];
                *e = [e[0] + n[0], e[1] + n[1], e[2] + n[2]];
            }
        }
        for (k, n) in acc.into_iter().enumerate() {
            self.verts[v0 + k].normal = norm(n);
        }
    }
}

/// Icosphère de rayon 1 : (sommets, triangles).
fn icosphere(subdiv: u32) -> (Vec<V3>, Vec<[u32; 3]>) {
    let t = (1.0 + 5.0f32.sqrt()) / 2.0;
    let mut v: Vec<V3> = [[-1.0, t, 0.0], [1.0, t, 0.0], [-1.0, -t, 0.0], [1.0, -t, 0.0], [0.0, -1.0, t], [0.0, 1.0, t], [0.0, -1.0, -t], [0.0, 1.0, -t], [t, 0.0, -1.0], [t, 0.0, 1.0], [-t, 0.0, -1.0], [-t, 0.0, 1.0]]
        .iter()
        .map(|&p| norm(p))
        .collect();
    let mut f: Vec<[u32; 3]> = vec![
        [0, 11, 5], [0, 5, 1], [0, 1, 7], [0, 7, 10], [0, 10, 11], [1, 5, 9], [5, 11, 4], [11, 10, 2], [10, 7, 6], [7, 1, 8],
        [3, 9, 4], [3, 4, 2], [3, 2, 6], [3, 6, 8], [3, 8, 9], [4, 9, 5], [2, 4, 11], [6, 2, 10], [8, 6, 7], [9, 8, 1],
    ];
    for _ in 0..subdiv {
        let mut cache: HashMap<(u32, u32), u32> = HashMap::new();
        let mut nf = Vec::with_capacity(f.len() * 4);
        for tri in &f {
            let mut m = [0u32; 3];
            for e in 0..3 {
                let (a, b) = (tri[e], tri[(e + 1) % 3]);
                let key = (a.min(b), a.max(b));
                m[e] = *cache.entry(key).or_insert_with(|| {
                    let (pa, pb) = (v[a as usize], v[b as usize]);
                    v.push(norm([pa[0] + pb[0], pa[1] + pb[1], pa[2] + pb[2]]));
                    (v.len() - 1) as u32
                });
            }
            nf.push([tri[0], m[0], m[2]]);
            nf.push([tri[1], m[1], m[0]]);
            nf.push([tri[2], m[2], m[1]]);
            nf.push([m[0], m[1], m[2]]);
        }
        f = nf;
    }
    (v, f)
}

/// Rocher : icosphère déformée par du bruit, base aplatie, neige cuite sur le dessus.
fn rock(b: &mut Builder, seed: u32, squash: f32, rough: f32) {
    let (v, f) = icosphere(2);
    let (v0, i0) = (b.verts.len(), b.idx.len());
    for p in &v {
        let big = noise3([p[0] * 1.3 + 7.0, p[1] * 1.3, p[2] * 1.3 + 3.0], seed) - 0.5;
        let small = noise3([p[0] * 3.7, p[1] * 3.7 + 5.0, p[2] * 3.7], seed + 17) - 0.5;
        let r = 0.5 * (1.0 + big * rough + small * rough * 0.4);
        let mut q = [p[0] * r, p[1] * r * squash, p[2] * r];
        // Facettes : on écrase légèrement vers des plans pour un aspect taillé.
        let cut = 0.5 * squash * 0.62;
        if q[1] < -cut {
            q[1] = -cut + (q[1] + cut) * 0.25;
        }
        b.vc(q, *p, WHITE);
    }
    for t in &f {
        b.tri(v0 as u32 + t[0], v0 as u32 + t[1], v0 as u32 + t[2]);
    }
    b.smooth(v0, i0);
    for k in v0..b.verts.len() {
        let vtx = b.verts[k];
        // Les normales lissées peuvent pointer vers l'intérieur selon l'ordre des triangles.
        let out = vtx.pos[0] * vtx.normal[0] + vtx.pos[1] * vtx.normal[1] + vtx.pos[2] * vtx.normal[2];
        let n = if out < 0.0 { [-vtx.normal[0], -vtx.normal[1], -vtx.normal[2]] } else { vtx.normal };
        let grain = 0.8 + 0.4 * noise3([vtx.pos[0] * 9.0, vtx.pos[1] * 9.0, vtx.pos[2] * 9.0], seed + 5);
        let low = ((vtx.pos[1] / (0.5 * squash)) * 0.5 + 0.5).clamp(0.0, 1.0);
        let mut c = [grain * (0.6 + 0.4 * low); 3];
        let snow = ((n[1] - 0.45) / 0.3).clamp(0.0, 1.0) * (0.5 + 0.5 * low);
        c = mix(c, [2.3, 2.7, 3.3], snow * 0.8);
        b.verts[k].normal = n;
        b.verts[k].color = c;
    }
}

pub fn build() -> MeshData {
    let mut b = Builder { verts: Vec::new(), idx: Vec::new() };
    let mut ranges = [(0u32, 0u32); MESH_COUNT];
    let mut start = 0u32;
    macro_rules! done {
        ($m:expr) => {
            ranges[$m as usize] = (start, b.idx.len() as u32 - start);
            #[allow(unused_assignments)]
            {
                start = b.idx.len() as u32;
            }
        };
    }

    // ---- Cube
    let faces: [(V3, V3, V3); 6] = [
        ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]),
        ([-1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [0.0, 1.0, 0.0]),
        ([0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0]),
        ([0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0]),
        ([0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0]),
        ([0.0, 0.0, -1.0], [0.0, 1.0, 0.0], [1.0, 0.0, 0.0]),
    ];
    for (n, u, w) in faces {
        let p = |su: f32, sw: f32| [(n[0] + su * u[0] + sw * w[0]) * 0.5, (n[1] + su * u[1] + sw * w[1]) * 0.5, (n[2] + su * u[2] + sw * w[2]) * 0.5];
        let a = b.v(p(-1.0, -1.0), n);
        let c = b.v(p(1.0, -1.0), n);
        let d = b.v(p(1.0, 1.0), n);
        let e = b.v(p(-1.0, 1.0), n);
        b.quad(a, c, d, e);
    }
    done!(Mesh::Cube);

    // ---- Cylindre
    let seg = 20;
    for i in 0..seg {
        let a0 = i as f32 / seg as f32 * TAU;
        let a1 = (i + 1) as f32 / seg as f32 * TAU;
        let (c0, s0, c1, s1) = (a0.cos(), a0.sin(), a1.cos(), a1.sin());
        let v0 = b.v([c0 * 0.5, -0.5, s0 * 0.5], [c0, 0.0, s0]);
        let v1 = b.v([c1 * 0.5, -0.5, s1 * 0.5], [c1, 0.0, s1]);
        let v2 = b.v([c1 * 0.5, 0.5, s1 * 0.5], [c1, 0.0, s1]);
        let v3 = b.v([c0 * 0.5, 0.5, s0 * 0.5], [c0, 0.0, s0]);
        b.quad(v0, v1, v2, v3);
        for (y, ny) in [(0.5f32, 1.0f32), (-0.5, -1.0)] {
            let c = b.v([0.0, y, 0.0], [0.0, ny, 0.0]);
            let p0 = b.v([c0 * 0.5, y, s0 * 0.5], [0.0, ny, 0.0]);
            let p1 = b.v([c1 * 0.5, y, s1 * 0.5], [0.0, ny, 0.0]);
            b.tri(c, p0, p1);
        }
    }
    done!(Mesh::Cyl);

    // ---- Sphère
    let (lat, lon) = (12u32, 20u32);
    let base = b.verts.len() as u32;
    for i in 0..=lat {
        let th = i as f32 / lat as f32 * PI;
        for j in 0..=lon {
            let ph = j as f32 / lon as f32 * TAU;
            let n = [th.sin() * ph.cos(), th.cos(), th.sin() * ph.sin()];
            b.v([n[0] * 0.5, n[1] * 0.5, n[2] * 0.5], n);
        }
    }
    for i in 0..lat {
        for j in 0..lon {
            let a = base + i * (lon + 1) + j;
            let c = a + lon + 1;
            b.quad(a, a + 1, c + 1, c);
        }
    }
    done!(Mesh::Sphere);

    // ---- Cône
    for i in 0..seg {
        let a0 = i as f32 / seg as f32 * TAU;
        let a1 = (i + 1) as f32 / seg as f32 * TAU;
        let am = (a0 + a1) * 0.5;
        let v0 = b.v([a0.cos() * 0.5, -0.5, a0.sin() * 0.5], [a0.cos(), 0.5, a0.sin()]);
        let v1 = b.v([a1.cos() * 0.5, -0.5, a1.sin() * 0.5], [a1.cos(), 0.5, a1.sin()]);
        let top = b.v([0.0, 0.5, 0.0], [am.cos(), 0.5, am.sin()]);
        b.tri(v0, v1, top);
        let c = b.v([0.0, -0.5, 0.0], [0.0, -1.0, 0.0]);
        let p0 = b.v([a0.cos() * 0.5, -0.5, a0.sin() * 0.5], [0.0, -1.0, 0.0]);
        let p1 = b.v([a1.cos() * 0.5, -0.5, a1.sin() * 0.5], [0.0, -1.0, 0.0]);
        b.tri(c, p0, p1);
    }
    done!(Mesh::Cone);

    // ---- Disque (plan XZ)
    let dseg = 36;
    for i in 0..dseg {
        let a0 = i as f32 / dseg as f32 * TAU;
        let a1 = (i + 1) as f32 / dseg as f32 * TAU;
        let c = b.v([0.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
        let p0 = b.v([a0.cos() * 0.5, 0.0, a0.sin() * 0.5], [0.0, 1.0, 0.0]);
        let p1 = b.v([a1.cos() * 0.5, 0.0, a1.sin() * 0.5], [0.0, 1.0, 0.0]);
        b.tri(c, p0, p1);
    }
    done!(Mesh::Disc);

    // ---- Anneau (plan XZ)
    let rseg = 48;
    for i in 0..rseg {
        let a0 = i as f32 / rseg as f32 * TAU;
        let a1 = (i + 1) as f32 / rseg as f32 * TAU;
        let up = [0.0, 1.0, 0.0];
        let o0 = b.v([a0.cos() * 0.5, 0.0, a0.sin() * 0.5], up);
        let o1 = b.v([a1.cos() * 0.5, 0.0, a1.sin() * 0.5], up);
        let i1 = b.v([a1.cos() * 0.46, 0.0, a1.sin() * 0.46], up);
        let i0 = b.v([a0.cos() * 0.46, 0.0, a0.sin() * 0.46], up);
        b.quad(o0, o1, i1, i0);
    }
    done!(Mesh::Ring);

    // ---- Rochers (trois variantes)
    rock(&mut b, 11, 0.85, 0.55);
    done!(Mesh::Rock1);
    rock(&mut b, 47, 0.65, 0.7);
    done!(Mesh::Rock2);
    rock(&mut b, 93, 1.0, 0.45);
    done!(Mesh::Rock3);

    // ---- Sapin enneigé : tronc + quatre étages de branches (hauteur 1, base au sol)
    {
        let bark: V3 = [0.42, 0.28, 0.17];
        let green: V3 = [0.1, 0.3, 0.26];
        let green_d: V3 = [0.05, 0.16, 0.15];
        let snow: V3 = [0.86, 0.93, 1.0];
        b.lathe(&[(0.0, 0.0, bark), (0.055, 0.0, bark), (0.045, 0.3, bark), (0.0, 0.3, bark)], 8);
        let tiers = [(0.2f32, 0.38f32, 0.3f32), (0.38, 0.32, 0.27), (0.56, 0.25, 0.24), (0.72, 0.17, 0.28)];
        for (y0, r, hgt) in tiers {
            // Dessous sombre, bord de la jupe enneigé, pente verte.
            b.lathe(&[(r * 0.25, y0 + 0.03, green_d), (r, y0, green_d), (r, y0, snow), (r * 0.78, y0 + hgt * 0.22, snow), (r * 0.6, y0 + hgt * 0.4, green), (r * 0.12, y0 + hgt, mix(green, snow, 0.5))], 10);
        }
    }
    done!(Mesh::Pine);

    // ---- Tourelle : fût de pierre tourné, plate-forme et créneaux (dimensions réelles)
    {
        let s1: V3 = [0.9, 0.95, 1.05];
        let s2: V3 = [0.62, 0.68, 0.82];
        let dk: V3 = [0.42, 0.46, 0.58];
        let sn: V3 = [1.9, 2.1, 2.5];
        b.lathe(
            &[
                (0.0, 0.0, dk), (1.5, 0.0, dk), (1.5, 0.28, s2), (1.5, 0.28, sn), (1.3, 0.3, sn), (1.3, 0.3, s1), (1.28, 0.55, s1), (1.28, 0.55, sn), (1.02, 0.6, sn),
                (1.02, 0.6, dk), (0.86, 0.95, s2), (0.78, 1.5, s1), (0.72, 2.9, s1), (0.72, 2.9, dk), (0.84, 3.1, s2), (0.84, 3.25, s1), (0.84, 3.25, dk), (1.08, 3.7, s2), (1.14, 3.85, s1), (1.14, 4.2, s1), (1.14, 4.2, sn), (0.92, 4.2, sn), (0.92, 4.2, dk),
                (0.92, 4.02, dk), (0.92, 4.02, sn), (0.0, 4.02, sn),
            ],
            20,
        );
        for k in 0..8 {
            let a = k as f32 * TAU / 8.0;
            b.boxc([a.cos() * 1.03, 4.42, a.sin() * 1.03], [0.2, 0.22, 0.2], s1);
        }
        // Contreforts
        for k in 0..4 {
            let a = k as f32 * TAU / 4.0 + TAU / 8.0;
            let (c, s) = (a.cos(), a.sin());
            for (r0, r1, y0, y1) in [(1.2f32, 0.86f32, 0.6f32, 1.25f32), (1.0, 0.8, 1.25, 1.9)] {
                let t = [-s * 0.2, 0.0, c * 0.2];
                let p = |r: f32, y: f32, side: f32| [c * r + t[0] * side, y, s * r + t[2] * side];
                b.flat_tri(p(r0, y0, -1.0), p(r0, y0, 1.0), p(r1, y1, 1.0), s2);
                b.flat_tri(p(r0, y0, -1.0), p(r1, y1, 1.0), p(r1, y1, -1.0), s2);
            }
        }
    }
    done!(Mesh::Tower);

    // ---- Cristal à facettes (bipyramide hexagonale, hauteur 1)
    {
        let top = [0.0, 0.5, 0.0];
        let bot = [0.0, -0.5, 0.0];
        for k in 0..6 {
            let (a0, a1) = (k as f32 * TAU / 6.0, (k + 1) as f32 * TAU / 6.0);
            let p0 = [a0.cos() * 0.5, 0.1, a0.sin() * 0.5];
            let p1 = [a1.cos() * 0.5, 0.1, a1.sin() * 0.5];
            let shade = 0.8 + 0.4 * ((k % 2) as f32);
            b.flat_tri(p0, p1, top, [shade * 1.15; 3]);
            b.flat_tri(p0, p1, bot, [shade * 0.75; 3]);
        }
    }
    done!(Mesh::Gem);

    // ---- Capsule (hauteur 1, rayon 0,25) : bras et jambes
    {
        let mut prof = Vec::new();
        for i in 0..=5 {
            let t = i as f32 / 5.0 * PI * 0.5;
            prof.push((0.25 * t.sin(), -0.25 - 0.25 * t.cos(), WHITE));
        }
        for i in 0..=5 {
            let t = i as f32 / 5.0 * PI * 0.5;
            prof.push((0.25 * t.cos(), 0.25 + 0.25 * t.sin(), WHITE));
        }
        b.lathe(&prof, 12);
    }
    done!(Mesh::Capsule);

    // ---- Torse : buste évasé (hauteur 1, rayon maximal 0,5)
    {
        let lo: V3 = [0.72, 0.72, 0.72];
        b.lathe(
            &[(0.0, -0.5, lo), (0.34, -0.5, lo), (0.4, -0.38, lo), (0.37, -0.1, [0.85; 3]), (0.42, 0.12, WHITE), (0.5, 0.3, WHITE), (0.48, 0.4, [1.08; 3]), (0.34, 0.48, [1.08; 3]), (0.16, 0.5, WHITE), (0.0, 0.5, WHITE)],
            14,
        );
    }
    done!(Mesh::Torso);

    // ---- Lame d'épée : section en losange, pointe effilée (longueur 1 le long de Y)
    {
        let lv = [(0.0f32, 0.5f32), (0.55, 0.46), (0.84, 0.36), (1.0, 0.0)];
        for w in lv.windows(2) {
            let ((y0, w0), (y1, w1)) = (w[0], w[1]);
            for (sx, sz) in [(1.0f32, 1.0f32), (-1.0, 1.0), (1.0, -1.0), (-1.0, -1.0)] {
                let e0 = [0.0, y0, sz * w0];
                let r0 = [sx * 0.5 * w0 / 0.5, y0, 0.0];
                let e1 = [0.0, y1, sz * w1];
                let r1 = [sx * 0.5 * w1 / 0.5, y1, 0.0];
                let col = if sx * sz > 0.0 { [1.1; 3] } else { [0.8; 3] };
                let mut tri = |a: V3, b2: V3, c: V3| {
                    let n = cross(sub(b2, a), sub(c, a));
                    let n = if n[0] * sx < 0.0 { [-n[0], -n[1], -n[2]] } else { n };
                    let (i, j, k) = (b.vc(a, n, col), b.vc(b2, n, col), b.vc(c, n, col));
                    b.tri(i, j, k);
                };
                tri(e0, r0, r1);
                tri(e0, r1, e1);
            }
        }
    }
    done!(Mesh::Blade);

    // ---- Bouclier : écu bombé à pointe (largeur 1 sur Z, hauteur 1 sur Y, bombé vers +X)
    {
        let (nu, nv) = (8u32, 10u32);
        let (v0, i0) = (b.verts.len(), b.idx.len());
        for j in 0..=nv {
            let v = j as f32 / nv as f32 - 0.5;
            let hw = 0.5 * (((v + 0.5) / 0.55).clamp(0.0, 1.0)).sqrt();
            for i in 0..=nu {
                let u = i as f32 / nu as f32 - 0.5;
                let x = 0.16 * (1.0 - (2.0 * u).powi(2)) * (1.0 - (v * 1.2).powi(2)).max(0.0);
                let rim = (u.abs() * 2.0).max(((v + 0.5) / 0.08).min(1.0).mul_add(-1.0, 1.0)).max(((0.5 - v) / 0.08).min(1.0).mul_add(-1.0, 1.0));
                let c = if rim > 0.82 { [0.55, 0.57, 0.62] } else if u.abs() < 0.07 || (v - 0.12).abs() < 0.05 { [1.35; 3] } else { WHITE };
                b.vc([x, v, u * 2.0 * hw], [1.0, 0.0, 0.0], c);
            }
        }
        for j in 0..nv {
            for i in 0..nu {
                let a = v0 as u32 + j * (nu + 1) + i;
                b.quad(a, a + 1, a + nu + 2, a + nu + 1);
            }
        }
        b.smooth(v0, i0);
        for k in v0..b.verts.len() {
            if b.verts[k].normal[0] < 0.0 {
                let n = b.verts[k].normal;
                b.verts[k].normal = [-n[0], -n[1], -n[2]];
            }
        }
    }
    done!(Mesh::Shield);

    // ---- Touffe d'herbes : onze brins courbés (hauteur 1, rayon 0,5)
    {
        for k in 0..11u32 {
            let a = k as f32 * 2.399 + hash3(k as i32, 1, 0, 3) * 0.6;
            let r0 = 0.05 + 0.3 * hash3(k as i32, 2, 0, 3);
            let hgt = 0.6 + 0.4 * hash3(k as i32, 3, 0, 3);
            let lean = 0.1 + 0.3 * hash3(k as i32, 4, 0, 3);
            let (c, s) = (a.cos(), a.sin());
            let side = [-s, 0.0, c];
            let base = b.verts.len() as u32;
            let levels = 4;
            for l in 0..=levels {
                let t = l as f32 / levels as f32;
                let out = r0 + lean * t * t;
                let w = 0.045 * (1.0 - t * 0.9);
                let p = [c * out, hgt * t, s * out];
                let col = mix([0.5, 0.6, 0.72], [1.15, 1.25, 1.4], t);
                let n = norm([c * 0.6, 0.5, s * 0.6]);
                b.vc([p[0] - side[0] * w, p[1], p[2] - side[2] * w], n, col);
                b.vc([p[0] + side[0] * w, p[1], p[2] + side[2] * w], n, col);
            }
            for l in 0..levels {
                let q = base + l * 2;
                b.quad(q, q + 1, q + 3, q + 2);
            }
        }
    }
    done!(Mesh::Tuft);

    // ---- Carreau de terrain : grille 16 x 16 dans le plan XZ (côté 1)
    {
        let n = 16u32;
        let base = b.verts.len() as u32;
        for j in 0..=n {
            for i in 0..=n {
                b.v([i as f32 / n as f32 - 0.5, 0.0, j as f32 / n as f32 - 0.5], [0.0, 1.0, 0.0]);
            }
        }
        for j in 0..n {
            for i in 0..n {
                let a = base + j * (n + 1) + i;
                b.quad(a, a + 1, a + n + 2, a + n + 1);
            }
        }
    }
    done!(Mesh::Grid);

    let mut md = MeshData { verts: b.verts, idx: b.idx, ranges };
    load_overrides(&mut md);
    md
}

/// Remplace les modèles générés par ceux sculptés sous Blender, s'ils sont présents
/// (fichiers .fmsh produits par tools/blender/creer_modeles.py).
fn load_overrides(md: &mut MeshData) {
    let mut dirs = vec![crate::base_dir().join("assets/modeles_blender")];
    if let Ok(exe) = std::env::current_exe() {
        if let Some(root) = exe.parent().and_then(|p| p.parent()).and_then(|p| p.parent()) {
            dirs.push(root.join("assets/modeles_blender"));
        }
    }
    let Some(dir) = dirs.into_iter().find(|d| d.is_dir()) else { return };
    let mut loaded = Vec::new();
    for (m, name) in MESH_NAMES.iter().enumerate() {
        let Ok(data) = std::fs::read(dir.join(format!("{}.fmsh", name))) else { continue };
        if data.len() < 12 || &data[0..4] != b"FMSH" {
            continue;
        }
        let nv = u32::from_le_bytes(data[4..8].try_into().unwrap()) as usize;
        let ni = u32::from_le_bytes(data[8..12].try_into().unwrap()) as usize;
        if data.len() < 12 + nv * 36 + ni * 4 || nv == 0 || ni == 0 {
            continue;
        }
        let f = |o: usize| f32::from_le_bytes(data[o..o + 4].try_into().unwrap());
        let base = md.verts.len() as u32;
        for k in 0..nv {
            let o = 12 + k * 36;
            md.verts.push(Vertex { pos: [f(o), f(o + 4), f(o + 8)], normal: [f(o + 12), f(o + 16), f(o + 20)], color: [f(o + 24), f(o + 28), f(o + 32)] });
        }
        let start = md.idx.len() as u32;
        let io = 12 + nv * 36;
        let mut ok = true;
        for k in 0..ni {
            let i = u32::from_le_bytes(data[io + k * 4..io + k * 4 + 4].try_into().unwrap());
            if i as usize >= nv {
                ok = false;
                break;
            }
            md.idx.push(base + i);
        }
        if ok {
            md.ranges[m] = (start, ni as u32);
            LOADED.fetch_or(1u64 << m as u64, std::sync::atomic::Ordering::Relaxed);
            loaded.push(*name);
        } else {
            md.idx.truncate(start as usize);
        }
    }
    if (Mesh::Jambe as usize..=Mesh::SbireSuper as usize).chain(Mesh::Torii as usize..=Mesh::Bambou as usize).all(|m| md.ranges[m].1 > 0) {
        SCULPTED.store(true, std::sync::atomic::Ordering::Relaxed);
    }
    if !loaded.is_empty() {
        println!("Modèles Blender chargés : {}", loaded.join(", "));
    }
}

/// Exporte chaque modèle au format OBJ (avec couleurs de sommets) dans un dossier.
pub fn export_obj(dir: &std::path::Path) -> std::io::Result<()> {
    use std::io::Write;
    let md = build();
    std::fs::create_dir_all(dir)?;
    for (m, name) in MESH_NAMES.iter().enumerate() {
        let (i0, n) = md.ranges[m];
        if n == 0 {
            continue;
        }
        let tris = &md.idx[i0 as usize..(i0 + n) as usize];
        let mut remap: HashMap<u32, usize> = HashMap::new();
        let mut order: Vec<u32> = Vec::new();
        for &i in tris {
            remap.entry(i).or_insert_with(|| {
                order.push(i);
                order.len()
            });
        }
        let mut f = std::io::BufWriter::new(std::fs::File::create(dir.join(format!("{}.obj", name)))?);
        writeln!(f, "# Epicube MOBA - modele genere : {}", name)?;
        for &i in &order {
            let v = &md.verts[i as usize];
            writeln!(f, "v {:.5} {:.5} {:.5} {:.3} {:.3} {:.3}", v.pos[0], v.pos[1], v.pos[2], v.color[0].min(1.0), v.color[1].min(1.0), v.color[2].min(1.0))?;
        }
        for &i in &order {
            let v = &md.verts[i as usize];
            writeln!(f, "vn {:.4} {:.4} {:.4}", v.normal[0], v.normal[1], v.normal[2])?;
        }
        for t in tris.chunks_exact(3) {
            let (a, b2, c) = (remap[&t[0]], remap[&t[1]], remap[&t[2]]);
            writeln!(f, "f {}//{} {}//{} {}//{}", a, a, b2, b2, c, c)?;
        }
    }
    Ok(())
}
