//! Construction de la scène 3D : décor statique, entités, particules et lumières.
use crate::gfx::{Batch, Instance, Light};
use crate::mesh::Mesh;
use crate::view::{UnitV, View};
use glam::{Mat4, Quat, Vec2, Vec3};
use shared::defs::*;
use shared::map::MapDef;
use shared::proto::*;
use shared::*;
use std::f32::consts::{PI, TAU};

pub const BLUE: [f32; 3] = [0.2, 0.6, 1.0];
pub const RED: [f32; 3] = [1.0, 0.32, 0.3];

// Matériaux (voir le shader de scène)
const M_STONE: f32 = 1.0;
const M_ICE: f32 = 2.0;
const M_CLIFF: f32 = 4.0;
const M_METAL: f32 = 5.0;
const M_MIST: f32 = 6.0;
const M_ROCK: f32 = 8.0;
const M_PAVED: f32 = 9.0;

const WHITE: [f32; 3] = [1.0, 1.0, 1.0];
const STEEL: [f32; 3] = [0.62, 0.66, 0.74];
const WOOD: [f32; 3] = [0.4, 0.27, 0.16];
const LEATHER: [f32; 3] = [0.3, 0.2, 0.14];
const DARK: [f32; 3] = [0.13, 0.14, 0.2];
const SKIN: [f32; 3] = [0.92, 0.76, 0.62];
const FIRE: [f32; 3] = [1.0, 0.5, 0.15];

pub fn team_col(team: u8) -> [f32; 3] {
    match team {
        0 => BLUE,
        1 => RED,
        _ => [0.55, 1.0, 0.65],
    }
}

fn mixc(a: [f32; 3], b: [f32; 3], t: f32) -> [f32; 3] {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t]
}

fn v3(x: f32, y: f32, z: f32) -> Vec3 {
    Vec3::new(x, y, z)
}

fn ts(pos: Vec3, scale: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(scale, Quat::IDENTITY, pos)
}

fn trs(pos: Vec3, rot: Quat, scale: Vec3) -> Mat4 {
    Mat4::from_scale_rotation_translation(scale, rot, pos)
}

pub fn addm(b: &mut Batch, mesh: Mesh, m: Mat4, col: [f32; 3], em: f32, mat: f32) {
    b.opaque[mesh as usize].push(Instance { model: m.to_cols_array_2d(), color: [col[0], col[1], col[2], 1.0], params: [em, 0.12, mat, 1.0] });
}

pub fn add(b: &mut Batch, mesh: Mesh, m: Mat4, col: [f32; 3], em: f32) {
    addm(b, mesh, m, col, em, 0.0);
}

pub fn add_a(b: &mut Batch, mesh: Mesh, m: Mat4, col: [f32; 4], em: f32) {
    b.alpha[mesh as usize].push(Instance { model: m.to_cols_array_2d(), color: col, params: [em, 0.0, 0.0, 1.0] });
}

/// Halo additif (lumière, feu, magie).
pub fn add_g(b: &mut Batch, mesh: Mesh, m: Mat4, col: [f32; 3], strength: f32) {
    b.glow[mesh as usize].push(Instance { model: m.to_cols_array_2d(), color: [col[0], col[1], col[2], strength], params: [1.0, 0.0, 7.0, 1.0] });
}

fn light(b: &mut Batch, pos: Vec3, radius: f32, color: [f32; 3], intensity: f32) {
    b.lights.push(Light { pos, radius, color, intensity });
}

/// Disque ou anneau posé au sol.
fn ground(b: &mut Batch, mesh: Mesh, p: Vec2, diameter: f32, y: f32, col: [f32; 4], em: f32) {
    // Mode 2 : chaque sommet épouse le relief du terrain.
    b.alpha[mesh as usize].push(Instance { model: ts(v3(p.x, y, p.y), v3(diameter, 1.0, diameter)).to_cols_array_2d(), color: col, params: [em, 0.0, 0.0, 2.0] });
}

/// Objet à hauteur absolue, qui ne suit pas le relief (socles, eau).
fn add_fixed(b: &mut Batch, mesh: Mesh, m: Mat4, col: [f32; 3], mat: f32) {
    b.opaque[mesh as usize].push(Instance { model: m.to_cols_array_2d(), color: [col[0], col[1], col[2], 1.0], params: [0.0, 0.12, mat, 0.0] });
}

/// Poutre lumineuse entre deux points.
fn beam(b: &mut Batch, from: Vec3, to: Vec3, thick: f32, col: [f32; 3], strength: f32) {
    let d = to - from;
    let len = d.length();
    if len < 1e-3 {
        return;
    }
    let rot = Quat::from_rotation_arc(Vec3::X, d / len);
    add_g(b, Mesh::Cube, trs((from + to) * 0.5, rot, v3(len, thick, thick)), col, strength);
}

struct Lcg(u32);
impl Lcg {
    fn f(&mut self) -> f32 {
        self.0 = self.0.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.0 >> 8) as f32 / 16_777_216.0
    }
    fn r(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

fn hashf(i: u32) -> f32 {
    let mut x = i.wrapping_mul(0x9E3779B1) ^ 0x85EBCA6B;
    x ^= x >> 15;
    x = x.wrapping_mul(0x2C1B3C6D);
    x ^= x >> 12;
    (x & 0xFFFFFF) as f32 / 16_777_216.0
}

// ---------------------------------------------------------------- décor

fn lantern_post(b: &mut Batch, x: f32, z: f32, h: f32) {
    if crate::mesh::sculpted() {
        // Lanterne de pierre sculptée, avec sa flamme
        let k = (h / 2.5).clamp(0.7, 1.1);
        add(b, Mesh::Lanterne, Mat4::from_translation(v3(x, 0.0, z)) * Mat4::from_rotation_y(x * 0.7) * Mat4::from_scale(Vec3::splat(k)), WHITE, 0.0);
        add(b, Mesh::Cube, ts(v3(x, 1.72 * k, z), Vec3::splat(0.34 * k)), [1.0, 0.72, 0.3], 2.4);
        add_g(b, Mesh::Sphere, ts(v3(x, 1.72 * k, z), Vec3::splat(2.0)), FIRE, 0.3);
        return;
    }
    let stone = [0.7, 0.66, 0.6];
    addm(b, Mesh::Cube, ts(v3(x, h * 0.5, z), v3(0.5, h, 0.5)), stone, 0.0, 0.0);
    add(b, Mesh::Cube, ts(v3(x, h + 0.3, z), v3(0.46, 0.5, 0.46)), FIRE, 2.4);
    addm(b, Mesh::Cone, ts(v3(x, h + 0.8, z), v3(1.1, 0.5, 1.1)), DARK, 0.0, 0.0);
    add_g(b, Mesh::Sphere, ts(v3(x, h + 0.5, z), Vec3::splat(2.2)), FIRE, 0.35);
}

/// Portique torii rouge.
fn torii(b: &mut Batch, base: Vec3, yaw: f32, k: f32) {
    let m = Mat4::from_translation(base) * Mat4::from_rotation_y(yaw) * Mat4::from_scale(Vec3::splat(k));
    if crate::mesh::sculpted() {
        add(b, Mesh::Torii, m, WHITE, 0.0);
        return;
    }
    let red = [0.82, 0.16, 0.12];
    for s in [-1.0f32, 1.0] {
        add(b, Mesh::Cyl, m * ts(v3(s * 1.7, 1.9, 0.0), v3(0.32, 3.8, 0.32)), red, 0.0);
    }
    add(b, Mesh::Cube, m * ts(v3(0.0, 3.2, 0.0), v3(4.2, 0.26, 0.3)), red, 0.0);
    add(b, Mesh::Cube, m * ts(v3(0.0, 3.95, 0.0), v3(5.0, 0.34, 0.44)), [0.14, 0.12, 0.13], 0.0);
}

/// Bosquet de bambous.
fn bamboo(b: &mut Batch, base: Vec3, s: f32, seed: u32) {
    if crate::mesh::sculpted() {
        add(b, Mesh::Bambou, trs(base, Quat::from_rotation_y(hashf(seed) * 6.0), Vec3::splat(s)), WHITE, 0.0);
        return;
    }
    for k in 0..4u32 {
        let a = k as f32 * 1.7 + hashf(seed + k) * 2.0;
        let h = (3.0 + hashf(seed + k * 7) * 2.0) * s;
        add(b, Mesh::Cyl, ts(base + v3(a.cos() * 0.5 * s, h * 0.5, a.sin() * 0.5 * s), v3(0.14 * s, h, 0.14 * s)), [0.4, 0.68, 0.24], 0.0);
        add(b, Mesh::Sphere, ts(base + v3(a.cos() * 0.5 * s, h, a.sin() * 0.5 * s), v3(1.1 * s, 0.7 * s, 1.1 * s)), [0.36, 0.7, 0.22], 0.0);
    }
}

fn statue(b: &mut Batch, x: f32, z: f32) {
    let st = [0.72, 0.68, 0.62];
    let st2 = [0.52, 0.48, 0.44];
    // Console qui porte la statue, accrochée au pont
    addm(b, Mesh::Cube, ts(v3(x, -1.2, z), v3(4.4, 2.4, 3.6)), st2, 0.0, M_STONE);
    addm(b, Mesh::Cube, ts(v3(x, 0.25, z), v3(3.4, 0.5, 2.8)), st, 0.0, M_STONE);
    // Gardien de pierre
    addm(b, Mesh::Cube, ts(v3(x - 0.55, 1.4, z), v3(0.75, 1.8, 0.9)), st, 0.0, M_STONE);
    addm(b, Mesh::Cube, ts(v3(x + 0.55, 1.4, z), v3(0.75, 1.8, 0.9)), st, 0.0, M_STONE);
    addm(b, Mesh::Cyl, ts(v3(x, 3.3, z), v3(2.3, 2.4, 1.6)), st, 0.0, M_STONE);
    addm(b, Mesh::Cube, ts(v3(x, 4.5, z), v3(3.6, 0.8, 1.7)), st2, 0.0, M_STONE);
    for s in [-1.0f32, 1.0] {
        addm(b, Mesh::Sphere, ts(v3(x + s * 1.75, 4.7, z), Vec3::splat(1.3)), st, 0.0, M_STONE);
        addm(b, Mesh::Cyl, ts(v3(x + s * 1.8, 3.4, z + 0.5), v3(0.7, 2.2, 0.7)), st, 0.0, M_STONE);
        let horn = trs(v3(x + s * 0.75, 6.75, z), Quat::from_rotation_z(-s * 0.55), v3(0.4, 1.5, 0.4));
        addm(b, Mesh::Cone, horn, st2, 0.0, M_STONE);
        add(b, Mesh::Sphere, ts(v3(x + s * 0.28, 5.75, z + 0.62), Vec3::splat(0.2)), [1.0, 0.75, 0.3], 2.5);
    }
    addm(b, Mesh::Sphere, ts(v3(x, 5.65, z), v3(1.35, 1.5, 1.35)), st, 0.0, M_STONE);
    addm(b, Mesh::Cube, ts(v3(x, 5.2, z + 0.55), v3(0.9, 0.5, 0.4)), st2, 0.0, M_STONE);
    // Épée plantée devant lui
    addm(b, Mesh::Cube, ts(v3(x, 2.3, z + 1.15), v3(0.34, 3.6, 0.16)), [0.8, 0.82, 0.86], 0.0, M_METAL);
    addm(b, Mesh::Cube, ts(v3(x, 3.9, z + 1.15), v3(1.4, 0.24, 0.28)), st2, 0.0, M_STONE);
    addm(b, Mesh::Cyl, ts(v3(x, 4.4, z + 1.15), v3(0.22, 0.9, 0.22)), st2, 0.0, M_STONE);
    // Neige sur les épaules
    for s in [-1.0f32, 1.0] {
        add(b, Mesh::Sphere, ts(v3(x + s * 1.75, 5.25, z), v3(1.1, 0.35, 1.0)), [0.3, 0.55, 0.2], 0.0);
    }
}

fn banner(b: &mut Batch, x: f32, y: f32, z: f32, col: [f32; 3]) {
    addm(b, Mesh::Cyl, ts(v3(x, y + 1.3, z), v3(0.1, 3.0, 0.1)), WOOD, 0.0, 0.0);
    addm(b, Mesh::Cube, ts(v3(x, y + 2.65, z + 0.1), v3(1.5, 0.1, 0.1)), WOOD, 0.0, 0.0);
    add(b, Mesh::Cube, ts(v3(x, y + 1.65, z + 0.12), v3(1.3, 1.9, 0.05)), mixc(col, DARK, 0.25), 0.12);
    add(b, Mesh::Cube, ts(v3(x, y + 1.9, z + 0.16), v3(0.5, 0.5, 0.03)), mixc(col, WHITE, 0.7), 0.5);
    let tip = trs(v3(x, y + 0.6, z + 0.12), Quat::from_rotation_x(PI), v3(1.3, 0.5, 0.05));
    add(b, Mesh::Cone, tip, mixc(col, DARK, 0.25), 0.12);
}

/// Décor fixe de la carte (construit une seule fois).
fn build_duel() -> Batch {
    let mut b = Batch::default();
    let mut rng = Lcg(20261126);
    let stone = [1.0, 1.0, 1.0];
    let wall = [0.74, 0.15, 0.12];

    // Sol : voie et bases
    addm(&mut b, Mesh::Cube, ts(v3(0.0, -0.75, 0.0), v3(BASE_X * 2.0, 1.5, LANE_HALF_W * 2.0 + 0.6)), stone, 0.0, M_STONE);
    for s in [-1.0f32, 1.0] {
        addm(&mut b, Mesh::Cube, ts(v3(s * 51.75, -0.75, 0.0), v3(23.5, 1.5, BASE_HALF_W * 2.0 + 0.6)), [1.0, 1.0, 1.0], 0.0, M_STONE);
    }
    // Corniche sous le tablier
    addm(&mut b, Mesh::Cube, ts(v3(0.0, -1.8, 0.0), v3(BASE_X * 2.0 + 4.0, 0.6, LANE_HALF_W * 2.0 + 1.6)), [0.4, 0.1, 0.09], 0.0, M_STONE);

    // Parapets de la voie avec lanternes
    for side in [-1.0f32, 1.0] {
        let z = side * (LANE_HALF_W + 0.45);
        let far = side < 0.0;
        let h = if far { 1.2 } else { 0.6 };
        addm(&mut b, Mesh::Cube, ts(v3(0.0, h * 0.5, z), v3(BASE_X * 2.0, h, 0.9)), wall, 0.0, M_STONE);
        addm(&mut b, Mesh::Cube, ts(v3(0.0, h + 0.05, z), v3(BASE_X * 2.0, 0.1, 1.1)), [0.14, 0.12, 0.13], 0.0, 0.0);
        if far {
            let mut x = -39.0;
            while x < 39.5 {
                addm(&mut b, Mesh::Cube, ts(v3(x, h + 0.35, z), v3(0.9, 0.6, 0.9)), wall, 0.0, M_STONE);
                x += 2.0;
            }
        }
        let mut x = -36.0;
        while x <= 36.0 {
            lantern_post(&mut b, x, z, if far { 1.9 } else { 1.1 });
            x += 8.0;
        }
    }
    // Statues de gardiens le long du côté lointain
    for x in [-28.0f32, -12.0, 12.0, 28.0] {
        statue(&mut b, x, -(LANE_HALF_W + 2.7));
    }

    // Bases : murs, créneaux, bannières, campement
    for s in [-1.0f32, 1.0] {
        let team = if s < 0.0 { 0u8 } else { 1 };
        let tc = team_col(team);
        for side in [-1.0f32, 1.0] {
            let far = side < 0.0;
            let h = if far { 2.8 } else { 0.8 };
            let wz = side * (BASE_HALF_W + 0.45);
            addm(&mut b, Mesh::Cube, ts(v3(s * 51.75, h * 0.5, wz), v3(24.4, h, 0.9)), wall, 0.0, M_STONE);
            addm(&mut b, Mesh::Cube, ts(v3(s * (BASE_X - 0.45), h * 0.5, side * 9.25), v3(0.9, h, 4.5)), wall, 0.0, M_STONE);
            if far {
                for k in 0..12 {
                    addm(&mut b, Mesh::Cube, ts(v3(s * (41.0 + k as f32 * 2.0), h + 0.35, wz), v3(0.9, 0.7, 0.9)), wall, 0.0, M_STONE);
                }
                for k in 0..3 {
                    banner(&mut b, s * (44.0 + k as f32 * 7.0), 0.4, wz + 0.5, tc);
                }
            }
            for k in 0..3 {
                let x = s * (44.0 + k as f32 * 7.5);
                add(&mut b, Mesh::Cube, ts(v3(x, h + 0.3, wz), v3(0.5, 0.5, 0.5)), FIRE, 2.2);
                add_g(&mut b, Mesh::Sphere, ts(v3(x, h + 0.3, wz), Vec3::splat(1.8)), FIRE, 0.35);
                light(&mut b, v3(x, h + 0.6, wz - side * 0.8), 8.0, FIRE, 1.0);
            }
        }
        // Tour d'angle et mur du fond
        addm(&mut b, Mesh::Cube, ts(v3(s * (MAP_HALF_LEN + 1.45), 1.4, 0.0), v3(0.9, 2.8, BASE_HALF_W * 2.0 + 1.8)), wall, 0.0, M_STONE);
        for z in [-(BASE_HALF_W + 0.6), BASE_HALF_W + 0.6] {
            let h = if z < 0.0 { 5.5 } else { 1.6 };
            addm(&mut b, Mesh::Cyl, ts(v3(s * (MAP_HALF_LEN + 1.4), h * 0.5, z), v3(2.6, h, 2.6)), wall, 0.0, M_STONE);
            if z < 0.0 {
                addm(&mut b, Mesh::Cone, ts(v3(s * (MAP_HALF_LEN + 1.4), h + 1.2, z), v3(3.2, 2.4, 3.2)), mixc(tc, DARK, 0.6), 0.0, 0.0);
            }
        }
        // Fontaine : estrade, cristaux et halo
        let f = v3(s * 58.0, 0.0, 0.0);
        addm(&mut b, Mesh::Cyl, ts(f + v3(0.0, 0.06, 0.0), v3(9.4, 0.12, 9.4)), [0.9, 0.85, 0.78], 0.0, M_PAVED);
        add(&mut b, Mesh::Cyl, ts(f + v3(0.0, 0.14, 0.0), v3(6.2, 0.06, 6.2)), mixc(tc, [0.12, 0.14, 0.22], 0.8), 0.05);
        add(&mut b, Mesh::Cyl, ts(f + v3(0.0, 0.19, 0.0), v3(2.6, 0.06, 2.6)), mixc(tc, WHITE, 0.2), 0.45);
        for k in 0..6 {
            let a = k as f32 * TAU / 6.0 + 0.3;
            let p = f + v3(a.cos() * 4.1, 0.0, a.sin() * 4.1);
            addm(&mut b, Mesh::Cyl, ts(p + v3(0.0, 0.25, 0.0), v3(0.9, 0.5, 0.9)), wall, 0.0, M_STONE);
            let h = 1.4 + (k % 2) as f32 * 0.6;
            addm(&mut b, Mesh::Cone, ts(p + v3(0.0, 0.5 + h * 0.5, 0.0), v3(0.55, h, 0.55)), mixc(tc, WHITE, 0.25), 0.9, M_ICE);
        }
        add_g(&mut b, Mesh::Cyl, ts(f + v3(0.0, 4.0, 0.0), v3(5.8, 8.0, 5.8)), tc, 0.08);
        light(&mut b, f + v3(0.0, 2.5, 0.0), 10.0, tc, 0.5);
        // Campement du marchand : tente, caisses, tonneaux
        let cx = s * 58.5;
        for (dx, dz) in [(-1.3, -1.1), (1.3, -1.1), (-1.3, 1.1), (1.3, 1.1)] {
            add(&mut b, Mesh::Cyl, ts(v3(cx + dx, 1.0, -8.3 + dz), v3(0.12, 2.0, 0.12)), WOOD, 0.0);
        }
        add(&mut b, Mesh::Cone, ts(v3(cx, 2.7, -8.3), v3(4.2, 1.6, 3.6)), mixc(tc, [0.8, 0.75, 0.6], 0.55), 0.0);
        add(&mut b, Mesh::Cube, ts(v3(cx, 0.55, -8.0), v3(2.0, 0.12, 0.9)), WOOD, 0.0);
        add(&mut b, Mesh::Cube, ts(v3(cx, 0.28, -8.0), v3(1.8, 0.5, 0.7)), LEATHER, 0.0);
        add(&mut b, Mesh::Sphere, ts(v3(cx - 0.5, 0.78, -8.0), Vec3::splat(0.3)), [1.0, 0.8, 0.3], 1.2);
        add(&mut b, Mesh::Cube, ts(v3(cx + 0.4, 0.75, -8.0), v3(0.35, 0.28, 0.25)), [0.7, 0.3, 0.9], 0.8);
        for (dx, dz, sz) in [(2.6, 0.2, 0.9), (3.3, -0.6, 0.7), (2.8, -0.2, 0.55)] {
            let y = if sz < 0.6 { 1.17 } else { sz * 0.5 };
            add(&mut b, Mesh::Cube, trs(v3(cx - s * dx, y, -9.0 + dz), Quat::from_rotation_y(dx), Vec3::splat(sz)), WOOD, 0.0);
        }
        for (dx, dz) in [(-2.4, -0.4), (-3.1, 0.3)] {
            add(&mut b, Mesh::Cyl, ts(v3(cx - s * dx, 0.5, -9.2 + dz), v3(0.7, 1.0, 0.7)), [0.36, 0.24, 0.14], 0.0);
            addm(&mut b, Mesh::Cyl, ts(v3(cx - s * dx, 0.75, -9.2 + dz), v3(0.74, 0.08, 0.74)), STEEL, 0.0, M_METAL);
        }
        light(&mut b, v3(cx, 1.6, -7.6), 6.0, [1.0, 0.75, 0.4], 1.2);
    }

    // Petits rochers gelés et gravats au bord de la voie
    for _ in 0..34 {
        let x = rng.r(-60.0, 60.0);
        let side = if rng.f() < 0.5 { -1.0 } else { 1.0 };
        let z = side * (half_width(x) - rng.r(0.35, 0.8));
        let sz = rng.r(0.3, 0.75);
        addm(&mut b, Mesh::Rock2, trs(v3(x, sz * 0.25, z), Quat::from_rotation_y(rng.r(0.0, 3.0)), v3(sz * 1.5, sz * 1.2, sz * 1.2)), [0.66, 0.6, 0.54], 0.0, M_ROCK);
        if rng.f() < 0.45 {
            let h = rng.r(0.5, 1.3);
            add(&mut b, Mesh::Tuft, ts(v3(x + rng.r(-0.3, 0.3), 0.0, z + side * 0.1), v3(1.0, h, 1.0)), [0.45, 0.8, 0.28], 0.0);
        }
    }
    for _ in 0..70 {
        let x = rng.r(-61.0, 61.0);
        let z = rng.r(-1.0, 1.0) * (half_width(x) - 0.5);
        if z.abs() < 1.6 {
            continue;
        }
        let sz = rng.r(0.06, 0.16);
        addm(&mut b, Mesh::Cube, trs(v3(x, sz * 0.4, z), Quat::from_rotation_y(rng.r(0.0, 3.0)), v3(sz * 1.5, sz, sz)), [0.75, 0.5, 0.56], 0.0, 0.0);
    }

    // Piliers et arches sous le pont
    let mut x = -50.0;
    while x <= 50.0 {
        for z in [-6.0f32, 6.0] {
            addm(&mut b, Mesh::Cube, ts(v3(x, -27.0, z), v3(3.4, 50.0, 3.4)), [0.62, 0.14, 0.12], 0.0, M_STONE);
            addm(&mut b, Mesh::Cube, ts(v3(x, -2.6, z), v3(4.4, 1.0, 4.4)), [0.16, 0.13, 0.14], 0.0, M_STONE);
        }
        addm(&mut b, Mesh::Cube, ts(v3(x, -3.4, 0.0), v3(2.8, 2.6, 12.0)), [0.5, 0.12, 0.1], 0.0, M_STONE);
        x += 20.0;
    }

    // Falaises de glace et pics dans l'abîme
    for _ in 0..130 {
        let x = rng.r(-115.0, 115.0);
        let far = rng.f() < 0.68;
        let z = if far { -rng.r(17.0, 75.0) } else { rng.r(15.0, 40.0) };
        let top = if far { rng.r(-18.0, 1.0 + (-z - 17.0) * 0.3) } else { rng.r(-28.0, -11.0) };
        let w = rng.r(6.0, 19.0);
        let d = rng.r(6.0, 19.0);
        let shade = rng.r(0.8, 1.2);
        let col = [0.62 * shade, 0.54 * shade, 0.46 * shade];
        let rot = Quat::from_rotation_y(rng.r(0.0, 1.5)) * Quat::from_rotation_z(rng.r(-0.08, 0.08));
        addm(&mut b, Mesh::Cube, trs(v3(x, top - 30.0, z), rot, v3(w, 60.0, d)), col, 0.0, M_CLIFF);
        let spikes = (rng.f() * 3.5) as i32;
        for _ in 0..spikes {
            let h = rng.r(4.0, 15.0);
            let cw = rng.r(1.8, 5.5);
            let p = v3(x + rng.r(-0.35, 0.35) * w, top + h * 0.5 - 0.5, z + rng.r(-0.35, 0.35) * d);
            add(&mut b, Mesh::Pine, trs(p - v3(0.0, h * 0.45, 0.0), Quat::from_rotation_y(rng.r(0.0, 6.0)), v3(cw * 2.2, h, cw * 2.2)), WHITE, 0.0);
        }
    }
    // Cristaux luminescents accrochés aux falaises lointaines
    for i in 0..14 {
        let x = -100.0 + i as f32 * 15.0 + rng.r(-4.0, 4.0);
        let z = -rng.r(20.0, 42.0);
        let y = rng.r(-9.0, -1.0);
        let h = rng.r(2.0, 4.5);
        addm(&mut b, Mesh::Cone, trs(v3(x, y, z), Quat::from_rotation_z(rng.r(-0.5, 0.5)), v3(1.0, h, 1.0)), [1.0, 0.8, 0.4], 0.9, M_ICE);
        add_g(&mut b, Mesh::Sphere, ts(v3(x, y, z), Vec3::splat(h * 2.0)), [1.0, 0.7, 0.4], 0.2);
    }
    // Brume dans l'abîme
    for (y, a) in [(-7.0f32, 0.3f32), (-14.0, 0.4), (-24.0, 0.5)] {
        b.alpha[Mesh::Disc as usize].push(Instance {
            model: ts(v3(0.0, y, -10.0), v3(420.0, 1.0, 260.0)).to_cols_array_2d(),
            color: [1.0, 0.95, 0.96, a * 1.6],
            params: [0.5, 0.0, M_MIST, 0.0],
        });
    }
    // Rais de lumière tombant du ciel
    for (x, z, w) in [(-34.0f32, -30.0f32, 7.0f32), (-6.0, -44.0, 10.0), (22.0, -27.0, 6.0), (48.0, -38.0, 9.0), (-58.0, -36.0, 8.0)] {
        add_g(&mut b, Mesh::Cyl, trs(v3(x + 8.0, 12.0, z), Quat::from_rotation_z(0.28), v3(w, 90.0, w)), [1.0, 0.85, 0.6], 0.07);
    }
    // Arrière-plan monumental : rempart et donjons géants qui émergent de l'abîme derrière le pont.
    addm(&mut b, Mesh::Cube, ts(v3(0.0, -22.0, -31.0), v3(190.0, 52.0, 7.0)), [0.8, 0.76, 0.7], 0.0, M_CLIFF);
    let mut cx = -92.0;
    while cx <= 92.0 {
        add(&mut b, Mesh::Pine, ts(v3(cx, 4.0, -31.0), v3(7.0, 8.0, 7.0)), WHITE, 0.0);
        cx += 6.0;
    }
    for (x, z, k) in [(-64.0f32, -30.0f32, 7.5f32), (-22.0, -34.0, 9.0), (22.0, -34.0, 9.0), (64.0, -30.0, 7.5)] {
        add(&mut b, Mesh::Tower, Mat4::from_translation(v3(x, -18.0, z)) * Mat4::from_scale(Vec3::splat(k)), WHITE, 0.0);
        let top = v3(x, -18.0 + 5.6 * k, z);
        addm(&mut b, Mesh::Gem, ts(top, v3(0.9 * k, 1.7 * k, 0.9 * k)), [1.0, 0.8, 0.4], 0.9, M_ICE);
        add_g(&mut b, Mesh::Sphere, ts(top, Vec3::splat(3.4 * k)), [1.0, 0.75, 0.4], 0.15);
    }
    // Fond de l'abîme
    add(&mut b, Mesh::Cube, ts(v3(0.0, -62.0, 0.0), v3(520.0, 1.0, 320.0)), [0.8, 0.86, 0.95], 0.0);
    b
}

// ---------------------------------------------------------------- entités

struct Rig<'a> {
    b: &'a mut Batch,
    root: Mat4,
    flash: f32,
}

impl Rig<'_> {
    fn col(&self, c: [f32; 3]) -> [f32; 3] {
        mixc(c, [1.7, 1.7, 1.7], self.flash)
    }
    fn p(&mut self, mesh: Mesh, pos: Vec3, scale: Vec3, col: [f32; 3], em: f32) {
        let c = self.col(col);
        add(self.b, mesh, self.root * ts(pos, scale), c, em);
    }
    fn pm(&mut self, mesh: Mesh, pos: Vec3, scale: Vec3, col: [f32; 3], em: f32, mat: f32) {
        let c = self.col(col);
        addm(self.b, mesh, self.root * ts(pos, scale), c, em, mat);
    }
    /// Pièce attachée à un repère local (bras, arme...).
    fn at(&mut self, frame: Mat4, mesh: Mesh, pos: Vec3, scale: Vec3, col: [f32; 3], em: f32, mat: f32) {
        let c = self.col(col);
        addm(self.b, mesh, self.root * frame * ts(pos, scale), c, em, mat);
    }
    fn world(&self, local: Vec3) -> Vec3 {
        self.root.transform_point3(local)
    }
}

fn champion(b: &mut Batch, u: &UnitV, time: f32) {
    let def = &CHAMPS[(u.s.def as usize).min(CHAMPS.len() - 1)];
    let p = u.pos;
    let tc = team_col(u.s.team);
    let moving = u.has(F_MOVING);
    let walk = (u.walk * 11.0).sin();
    let bob = if moving { walk.abs() * 0.08 } else { (time * 2.2 + p.x).sin() * 0.015 };
    let leg = if moving { walk * 0.32 } else { 0.0 };
    let sw = u.s.swing;
    let empowered = u.has(F_EMPOWER);
    let glow = if empowered { 2.2 } else { 0.35 };
    let big = if def.model == Model::Shield { 1.14 } else { 1.0 };
    let hover = if def.model == Model::Staff { 0.12 + (time * 2.0).sin() * 0.05 } else { 0.0 };
    let root = Mat4::from_translation(v3(p.x, hover, p.y)) * Mat4::from_rotation_y(-u.facing) * Mat4::from_scale(Vec3::splat(big));
    let body = def.color;
    let body_d = mixc(def.color, DARK, 0.45);

    ground(b, Mesh::Ring, p, 2.0, 0.07, [tc[0], tc[1], tc[2], 0.95], 0.9);
    ground(b, Mesh::Disc, p, 1.9, 0.06, [tc[0], tc[1], tc[2], 0.12], 0.4);

    let mut r = Rig { b, root, flash: (u.flash / 0.15).clamp(0.0, 1.0) * 0.7 };
    let gem = def.color;
    if crate::mesh::sculpted() {
        champion_sculpted(&mut r, def, time, bob, leg, sw, glow, tc, moving, empowered);
    } else {
    let robe = def.model == Model::Staff;
    if robe {
        r.p(Mesh::Cone, v3(0.0, 0.62, 0.0), v3(1.1, 1.25, 1.0), body_d, 0.0);
        r.p(Mesh::Cyl, v3(0.0, 0.08, 0.0), v3(1.12, 0.1, 1.02), body, 0.3);
    } else {
        for (s, l) in [(1.0f32, leg), (-1.0, -leg)] {
            r.p(Mesh::Capsule, v3(l, 0.38, s * 0.19), v3(0.5, 0.6, 0.5), DARK, 0.0);
            r.p(Mesh::Cube, v3(l + 0.05, 0.11, s * 0.19), v3(0.38, 0.22, 0.3), LEATHER, 0.0);
            r.pm(Mesh::Cube, v3(l + 0.1, 0.42, s * 0.19), v3(0.1, 0.3, 0.27), STEEL, 0.0, M_METAL);
        }
        r.p(Mesh::Cube, v3(0.0, 0.68, 0.0), v3(0.42, 0.22, 0.6), body_d, 0.0);
    }
    // Torse, ceinture, plastron
    r.p(Mesh::Torso, v3(0.0, 1.1 + bob, 0.0), v3(0.8, 0.9, 0.68), body, 0.05);
    r.p(Mesh::Cyl, v3(0.0, 0.76 + bob, 0.0), v3(0.74, 0.12, 0.64), LEATHER, 0.0);
    r.p(Mesh::Cube, v3(0.36, 0.76 + bob, 0.0), v3(0.06, 0.16, 0.18), [1.0, 0.82, 0.3], 0.5);
    r.p(Mesh::Cube, v3(0.28, 1.2 + bob, 0.0), v3(0.16, 0.42, 0.44), mixc(body, WHITE, 0.25), 0.1);
    r.p(Mesh::Cube, v3(0.37, 1.24 + bob, 0.0), v3(0.04, 0.16, 0.16), tc, 1.0);
    // Cape
    let cape = Mat4::from_translation(v3(-0.36, 1.42 + bob, 0.0)) * Mat4::from_rotation_z(-0.14 - if moving { 0.3 } else { 0.0 } - (time * 3.0 + p.y).sin() * 0.03);
    r.at(cape, Mesh::Cube, v3(0.0, -0.55, 0.0), v3(0.05, 1.1, 0.74), mixc(tc, DARK, 0.35), 0.08, 0.0);
    // Épaules, cou, tête
    for s in [-1.0f32, 1.0] {
        r.p(Mesh::Sphere, v3(0.0, 1.46 + bob, s * 0.43), Vec3::splat(0.36), tc, 0.3);
    }
    r.p(Mesh::Cyl, v3(0.02, 1.56 + bob, 0.0), v3(0.2, 0.14, 0.2), SKIN, 0.0);
    r.p(Mesh::Sphere, v3(0.04, 1.84 + bob, 0.0), Vec3::splat(0.46), SKIN, 0.0);
    for s in [-1.0f32, 1.0] {
        r.p(Mesh::Cube, v3(0.24, 1.87 + bob, s * 0.09), v3(0.04, 0.06, 0.07), [0.05, 0.05, 0.1], 0.0);
    }
    // Bras : celui de l'arme suit l'attaque, l'autre balance en marchant
    let off_arm = Mat4::from_translation(v3(0.0, 1.44 + bob, -0.44)) * Mat4::from_rotation_z(-leg * 1.4);
    r.at(off_arm, Mesh::Capsule, v3(0.0, -0.3, 0.0), v3(0.38, 0.72, 0.38), body_d, 0.0, 0.0);
    r.at(off_arm, Mesh::Sphere, v3(0.0, -0.64, 0.0), Vec3::splat(0.18), SKIN, 0.0, 0.0);

    match def.model {
        Model::Sword => {
            let arm = Mat4::from_translation(v3(0.0, 1.44 + bob, 0.44)) * Mat4::from_rotation_z(0.9 - sw * 2.3 + leg);
            r.at(arm, Mesh::Capsule, v3(0.0, -0.3, 0.0), v3(0.38, 0.72, 0.38), body_d, 0.0, 0.0);
            let hand = arm * Mat4::from_translation(v3(0.0, -0.64, 0.0)) * Mat4::from_rotation_z(-1.55);
            r.at(hand, Mesh::Cyl, v3(0.0, 0.05, 0.0), v3(0.08, 0.34, 0.08), LEATHER, 0.0, 0.0);
            r.at(hand, Mesh::Sphere, v3(0.0, -0.16, 0.0), Vec3::splat(0.14), [1.0, 0.82, 0.3], 0.3, M_METAL);
            r.at(hand, Mesh::Cube, v3(0.0, 0.24, 0.0), v3(0.12, 0.08, 0.5), [1.0, 0.82, 0.3], 0.3, M_METAL);
            r.at(hand, Mesh::Blade, v3(0.0, 0.28, 0.0), v3(0.1, 1.7, 0.26), [0.7, 0.9, 1.0], glow, M_ICE);
            if empowered {
                add_g(r.b, Mesh::Cube, r.root * hand * ts(v3(0.0, 1.0, 0.0), v3(0.3, 1.7, 0.45)), gem, 0.35);
            }
            // Heaume à crête
            r.pm(Mesh::Sphere, v3(0.02, 1.93 + bob, 0.0), v3(0.52, 0.42, 0.52), STEEL, 0.0, M_METAL);
            r.pm(Mesh::Cube, v3(0.22, 1.8 + bob, 0.0), v3(0.06, 0.26, 0.08), STEEL, 0.0, M_METAL);
            r.p(Mesh::Cube, v3(-0.02, 2.18 + bob, 0.0), v3(0.46, 0.16, 0.06), tc, 0.4);
            // Petit écu dans le dos
            r.pm(Mesh::Cyl, v3(-0.42, 1.15 + bob, 0.0), v3(0.08, 0.62, 0.62), STEEL, 0.0, M_METAL);
        }
        Model::Bow => {
            let arm = Mat4::from_translation(v3(0.0, 1.44 + bob, 0.44)) * Mat4::from_rotation_z(1.45);
            r.at(arm, Mesh::Capsule, v3(0.0, -0.3, 0.0), v3(0.38, 0.72, 0.38), body_d, 0.0, 0.0);
            let grip = Mat4::from_translation(v3(0.68, 1.36 + bob, 0.44));
            r.at(grip, Mesh::Cube, Vec3::ZERO, v3(0.09, 0.4, 0.1), LEATHER, 0.0, 0.0);
            for s in [-1.0f32, 1.0] {
                let mut f = grip * Mat4::from_translation(v3(0.0, s * 0.2, 0.0));
                for k in 0..3 {
                    f = f * Mat4::from_rotation_z(s * (0.22 + 0.06 * sw));
                    r.at(f, Mesh::Cube, v3(0.0, s * 0.16, 0.0), v3(0.07 - k as f32 * 0.012, 0.34, 0.09), WOOD, 0.0, 0.0);
                    f = f * Mat4::from_translation(v3(0.0, s * 0.32, 0.0));
                }
                r.at(f, Mesh::Sphere, Vec3::ZERO, Vec3::splat(0.09), [1.0, 0.82, 0.3], 0.6, M_METAL);
            }
            r.at(grip, Mesh::Cube, v3(-0.34 - sw * 0.22, 0.0, 0.0), v3(0.015, 1.7, 0.015), [0.95, 0.95, 0.9], 0.4, 0.0);
            if sw > 0.0 {
                r.at(grip, Mesh::Cube, v3(0.05 - sw * 0.22, 0.0, 0.0), v3(0.9, 0.04, 0.04), [1.0, 0.9, 0.5], 1.4, 0.0);
                r.at(grip, Mesh::Cone, v3(0.52 - sw * 0.22, 0.0, 0.0), v3(0.1, 0.1, 0.1), [1.0, 0.95, 0.7], 2.0, 0.0);
            }
            // Capuche, tresse, carquois
            r.p(Mesh::Cone, v3(-0.04, 2.02 + bob, 0.0), v3(0.62, 0.55, 0.62), [0.2, 0.4, 0.27], 0.0);
            r.p(Mesh::Sphere, v3(-0.03, 1.86 + bob, 0.0), v3(0.5, 0.42, 0.52), [0.2, 0.4, 0.27], 0.0);
            let braid = Mat4::from_translation(v3(-0.22, 1.72 + bob, 0.0)) * Mat4::from_rotation_z(-0.5 - if moving { 0.4 } else { 0.0 });
            r.at(braid, Mesh::Cyl, v3(0.0, -0.3, 0.0), v3(0.12, 0.6, 0.12), [0.9, 0.7, 0.3], 0.0, 0.0);
            let quiver = Mat4::from_translation(v3(-0.36, 1.2 + bob, -0.12)) * Mat4::from_rotation_x(0.45);
            r.at(quiver, Mesh::Cyl, Vec3::ZERO, v3(0.2, 0.8, 0.2), LEATHER, 0.0, 0.0);
            for k in 0..3 {
                r.at(quiver, Mesh::Cube, v3((k as f32 - 1.0) * 0.05, 0.5, 0.0), v3(0.03, 0.28, 0.03), [0.95, 0.9, 0.7], 0.3, 0.0);
            }
        }
        Model::Staff => {
            let arm = Mat4::from_translation(v3(0.0, 1.44 + bob, 0.44)) * Mat4::from_rotation_z(1.0 + sw * 0.6);
            r.at(arm, Mesh::Capsule, v3(0.0, -0.3, 0.0), v3(0.44, 0.72, 0.44), body_d, 0.0, 0.0);
            let staff = Mat4::from_translation(v3(0.5, 0.2 + bob, 0.5)) * Mat4::from_rotation_z(-0.12 - sw * 0.5);
            r.at(staff, Mesh::Cyl, v3(0.0, 1.1, 0.0), v3(0.08, 2.3, 0.08), [0.3, 0.2, 0.26], 0.0, 0.0);
            for k in 0..3 {
                let a = k as f32 * TAU / 3.0;
                let claw = staff * Mat4::from_translation(v3(a.cos() * 0.16, 2.3, a.sin() * 0.16));
                r.at(claw, Mesh::Cone, Vec3::ZERO, v3(0.08, 0.42, 0.08), [0.75, 0.7, 0.85], 0.0, M_METAL);
            }
            let orb_size = 0.4 + sw * 0.18;
            r.at(staff, Mesh::Sphere, v3(0.0, 2.55, 0.0), Vec3::splat(orb_size), gem, 2.4 + sw * 2.0, M_ICE);
            let orb_w = r.world((staff * Mat4::from_translation(v3(0.0, 2.55, 0.0))).transform_point3(Vec3::ZERO));
            add_g(r.b, Mesh::Sphere, ts(orb_w, Vec3::splat(1.5 + sw)), gem, 0.3);
            light(r.b, orb_w, 5.5, gem, 1.3 + sw * 1.5);
            for k in 0..3 {
                let a = time * 2.5 + k as f32 * TAU / 3.0;
                let q = orb_w + v3(a.cos() * 0.48, (a * 1.7).sin() * 0.16, a.sin() * 0.48);
                addm(r.b, Mesh::Cube, trs(q, Quat::from_rotation_y(a * 2.0) * Quat::from_rotation_x(a), Vec3::splat(0.12)), gem, 2.0, M_ICE);
            }
            // Chapeau à large bord
            r.p(Mesh::Cyl, v3(0.0, 2.05 + bob, 0.0), v3(1.05, 0.06, 1.05), [0.24, 0.12, 0.38], 0.0);
            let hat = Mat4::from_translation(v3(0.0, 2.08 + bob, 0.0)) * Mat4::from_rotation_z(0.25);
            r.at(hat, Mesh::Cone, v3(0.0, 0.42, 0.0), v3(0.58, 0.9, 0.58), [0.3, 0.15, 0.46], 0.0, 0.0);
            r.p(Mesh::Cyl, v3(0.0, 2.12 + bob, 0.0), v3(0.6, 0.1, 0.6), gem, 0.8);
        }
        Model::Shield => {
            // Bouclier pavois porté devant
            let sh = Mat4::from_translation(v3(0.52, 1.0 + bob, -0.38)) * Mat4::from_rotation_y(0.25);
            r.at(sh, Mesh::Shield, Vec3::ZERO, v3(1.0, 1.55, 1.1), mixc(tc, [0.55, 0.57, 0.66], 0.4), 0.1, M_METAL);
            r.at(sh, Mesh::Sphere, v3(0.16, 0.18, 0.0), Vec3::splat(0.3), [1.0, 0.82, 0.3], 0.5, M_METAL);
            // Marteau de guerre
            let arm = Mat4::from_translation(v3(0.0, 1.44 + bob, 0.48)) * Mat4::from_rotation_z(0.9 - sw * 2.3 + leg);
            r.at(arm, Mesh::Capsule, v3(0.0, -0.3, 0.0), v3(0.48, 0.72, 0.48), body_d, 0.0, 0.0);
            let hand = arm * Mat4::from_translation(v3(0.0, -0.64, 0.0)) * Mat4::from_rotation_z(-1.55);
            r.at(hand, Mesh::Cyl, v3(0.0, 0.5, 0.0), v3(0.09, 1.3, 0.09), WOOD, 0.0, 0.0);
            r.at(hand, Mesh::Cube, v3(0.0, 1.15, 0.0), v3(0.62, 0.42, 0.42), [0.5, 0.5, 0.56], glow * 0.4, M_METAL);
            r.at(hand, Mesh::Cube, v3(0.33, 1.15, 0.0), v3(0.06, 0.5, 0.5), [1.0, 0.6, 0.25], 0.5 + glow * 0.5, 0.0);
            // Casque à cornes, grosses épaulières
            r.pm(Mesh::Sphere, v3(0.03, 1.92 + bob, 0.0), v3(0.54, 0.44, 0.56), [0.45, 0.42, 0.42], 0.0, M_METAL);
            for s in [-1.0f32, 1.0] {
                let horn = Mat4::from_translation(v3(0.02, 2.02 + bob, s * 0.26)) * Mat4::from_rotation_x(s * 0.9);
                r.at(horn, Mesh::Cone, v3(0.0, 0.2, 0.0), v3(0.14, 0.46, 0.14), [0.92, 0.88, 0.76], 0.0, 0.0);
                r.pm(Mesh::Cube, v3(0.0, 1.56 + bob, s * 0.5), v3(0.5, 0.26, 0.42), [0.45, 0.42, 0.42], 0.0, M_METAL);
            }
            r.p(Mesh::Cube, v3(0.12, 1.66 + bob, 0.0), v3(0.2, 0.24, 0.34), [0.5, 0.3, 0.16], 0.0);
        }
    }
    }
    let head = r.world(v3(0.0, 1.3, 0.0));
    let b = r.b;

    if empowered {
        light(b, head, 4.5, gem, 1.6);
    }
    if u.s.shield > 0.0 {
        add_a(b, Mesh::Sphere, ts(v3(p.x, 1.15, p.y), Vec3::splat(2.6)), [0.6, 0.85, 1.0, 0.2], 0.5);
        add_g(b, Mesh::Sphere, ts(v3(p.x, 1.15, p.y), Vec3::splat(2.75)), [0.5, 0.8, 1.0], 0.12);
        for k in 0..6 {
            let a = time * 1.5 + k as f32 * TAU / 6.0;
            addm(b, Mesh::Cube, trs(v3(p.x + a.cos() * 1.3, 1.15 + (a * 2.0).sin() * 0.5, p.y + a.sin() * 1.3), Quat::from_rotation_y(-a), v3(0.06, 0.45, 0.35)), [0.75, 0.92, 1.0], 1.4, M_ICE);
        }
        light(b, head, 4.0, [0.5, 0.8, 1.0], 1.0);
    }
    if u.has(F_STUN) {
        for k in 0..3 {
            let a = time * 5.0 + k as f32 * TAU / 3.0;
            add(b, Mesh::Sphere, ts(v3(p.x + a.cos() * 0.5, 2.6 * big, p.y + a.sin() * 0.5), Vec3::splat(0.2)), [1.0, 0.9, 0.2], 2.2);
        }
        add_g(b, Mesh::Ring, ts(v3(p.x, 2.6 * big, p.y), v3(1.1, 1.0, 1.1)), [1.0, 0.9, 0.3], 0.8);
    }
    if u.has(F_SLOW) {
        ground(b, Mesh::Disc, p, 1.8, 0.065, [0.3, 0.6, 1.0, 0.35], 0.5);
        for k in 0..4 {
            let a = k as f32 * TAU / 4.0 + 0.4;
            addm(b, Mesh::Cone, ts(v3(p.x + a.cos() * 0.6, 0.22, p.y + a.sin() * 0.6), v3(0.18, 0.44, 0.18)), [0.6, 0.85, 1.0], 0.8, M_ICE);
        }
    }
    if u.has(F_BUFF) {
        add_g(b, Mesh::Ring, ts(v3(p.x, 0.09, p.y), Vec3::splat(2.4 + (time * 6.0).sin() * 0.12)), [1.0, 0.8, 0.35], 0.9);
        for k in 0..5 {
            let ph = (time * 0.9 + k as f32 * 0.2).fract();
            let a = k as f32 * 2.4 + time;
            add_g(b, Mesh::Cube, ts(v3(p.x + a.cos() * 0.8, ph * 2.4, p.y + a.sin() * 0.8), v3(0.05, 0.3, 0.05)), [1.0, 0.8, 0.35], 1.0 - ph);
        }
    }
    if u.has(F_RECALL) {
        add_g(b, Mesh::Cyl, ts(v3(p.x, 3.5, p.y), v3(1.9, 7.0, 1.9)), [0.35, 0.7, 1.0], 0.22);
        add_g(b, Mesh::Cyl, ts(v3(p.x, 3.5, p.y), v3(0.6, 7.0, 0.6)), [0.6, 0.85, 1.0], 0.3);
        for k in 0..3 {
            let ph = (time * 0.8 + k as f32 / 3.0).fract();
            add_g(b, Mesh::Ring, ts(v3(p.x, ph * 4.0, p.y), Vec3::splat(2.6 - ph * 1.2)), [0.5, 0.85, 1.0], 1.0 - ph);
        }
        light(b, head, 6.0, [0.4, 0.75, 1.0], 1.6);
    }
}

#[allow(clippy::too_many_arguments)]
fn champion_sculpted(r: &mut Rig, def: &ChampDef, time: f32, bob: f32, leg: f32, sw: f32, glow: f32, tc: [f32; 3], moving: bool, empowered: bool) {
    let (body, weapon) = match def.model {
        Model::Sword => (Mesh::KaelenCorps, Mesh::KaelenArme),
        Model::Bow => (Mesh::LyraCorps, Mesh::LyraArme),
        Model::Staff => (Mesh::MorvaneCorps, Mesh::MorvaneArme),
        Model::Shield => (Mesh::BrakkCorps, Mesh::BrakkArme),
    };
    let one = Vec3::ONE;
    let sleeve = match def.model {
        Model::Bow | Model::Staff => [0.96, 0.94, 0.9],
        _ => mixc(def.color, [0.5, 0.5, 0.55], 0.3),
    };
    let gem = def.color;
    if def.model != Model::Staff {
        for (s, l) in [(1.0f32, leg), (-1.0, -leg)] {
            r.at(Mat4::from_translation(v3(l, 0.0, s * 0.19)), Mesh::Jambe, Vec3::ZERO, one, WHITE, 0.0, 0.0);
        }
    }
    r.at(Mat4::from_translation(v3(0.0, bob, 0.0)), body, Vec3::ZERO, one, WHITE, 0.03, 0.0);
    // Cape aux couleurs de l'équipe
    // Bannière dorsale aux couleurs de l'équipe (sashimono)
    let sway = (time * 3.0).sin() * 0.04 + if moving { 0.18 } else { 0.0 };
    let pole = Mat4::from_translation(v3(-0.36, 1.2 + bob, 0.0)) * Mat4::from_rotation_z(0.12 + sway);
    r.at(pole, Mesh::Cyl, v3(0.0, 0.75, 0.0), v3(0.04, 1.5, 0.04), [0.2, 0.15, 0.12], 0.0, 0.0);
    r.at(pole, Mesh::Cube, v3(-0.02, 1.1, 0.0), v3(0.03, 0.72, 0.4), tc, 0.25, 0.0);
    r.at(pole, Mesh::Cube, v3(-0.03, 1.2, 0.0), v3(0.035, 0.2, 0.2), [1.0, 1.0, 1.0], 0.1, 0.0);
    let shoulder = 1.46 + bob;
    match def.model {
        Model::Sword => {
            let off = Mat4::from_translation(v3(0.0, shoulder, -0.47)) * Mat4::from_rotation_z(-leg * 1.4);
            r.at(off, Mesh::Bras, Vec3::ZERO, one, sleeve, 0.0, 0.0);
            let arm = Mat4::from_translation(v3(0.0, shoulder, 0.47)) * Mat4::from_rotation_z(0.9 - sw * 2.3 + leg);
            r.at(arm, Mesh::Bras, Vec3::ZERO, one, sleeve, 0.0, 0.0);
            let hand = arm * Mat4::from_translation(v3(0.0, -0.62, 0.0)) * Mat4::from_rotation_z(-1.55);
            r.at(hand, weapon, Vec3::ZERO, one, WHITE, glow * 0.45, M_ICE);
            if empowered {
                add_g(r.b, Mesh::Cube, r.root * hand * ts(v3(0.0, 1.05, 0.0), v3(0.3, 1.7, 0.5)), gem, 0.35);
            }
        }
        Model::Shield => {
            let off = Mat4::from_translation(v3(0.0, shoulder, -0.52)) * Mat4::from_rotation_z(1.1);
            r.at(off, Mesh::Bras, Vec3::ZERO, v3(1.2, 1.0, 1.2), sleeve, 0.0, 0.0);
            let sh = Mat4::from_translation(v3(0.6, 1.0 + bob, -0.42)) * Mat4::from_rotation_y(0.25);
            r.at(sh, Mesh::Shield, Vec3::ZERO, v3(1.0, 1.55, 1.1), mixc(tc, [0.55, 0.57, 0.66], 0.4), 0.1, M_METAL);
            r.at(sh, Mesh::Sphere, v3(0.16, 0.18, 0.0), Vec3::splat(0.3), [1.0, 0.82, 0.3], 0.5, M_METAL);
            let arm = Mat4::from_translation(v3(0.0, shoulder, 0.52)) * Mat4::from_rotation_z(0.9 - sw * 2.3 + leg);
            r.at(arm, Mesh::Bras, Vec3::ZERO, v3(1.2, 1.0, 1.2), sleeve, 0.0, 0.0);
            let hand = arm * Mat4::from_translation(v3(0.0, -0.62, 0.0)) * Mat4::from_rotation_z(-1.55);
            r.at(hand, weapon, Vec3::ZERO, one, WHITE, glow * 0.3, M_METAL);
        }
        Model::Bow => {
            let off = Mat4::from_translation(v3(0.0, shoulder, -0.42)) * Mat4::from_rotation_z(0.6 + sw * 0.7);
            r.at(off, Mesh::Bras, Vec3::ZERO, one, sleeve, 0.0, 0.0);
            let arm = Mat4::from_translation(v3(0.0, shoulder, 0.42)) * Mat4::from_rotation_z(1.5);
            r.at(arm, Mesh::Bras, Vec3::ZERO, one, sleeve, 0.0, 0.0);
            let grip = Mat4::from_translation(v3(0.66, shoulder - 0.05, 0.42));
            r.at(grip, weapon, Vec3::ZERO, one, WHITE, 0.0, 0.0);
            r.at(grip, Mesh::Cube, v3(-0.52 - sw * 0.2, 0.0, 0.0), v3(0.014, 1.75, 0.014), [0.95, 0.95, 0.9], 0.4, 0.0);
            if sw > 0.0 {
                r.at(grip, Mesh::Cube, v3(-0.05 - sw * 0.2, 0.0, 0.0), v3(0.95, 0.04, 0.04), [1.0, 0.9, 0.5], 1.4, 0.0);
                r.at(grip * Mat4::from_rotation_z(-PI * 0.5), Mesh::Cone, v3(0.0, 0.47 - sw * 0.2, 0.0), v3(0.1, 0.14, 0.1), [1.0, 0.95, 0.7], 2.0, 0.0);
            }
        }
        Model::Staff => {
            let off = Mat4::from_translation(v3(0.0, shoulder, -0.42)) * Mat4::from_rotation_z(0.3 + (time * 2.0).sin() * 0.05);
            r.at(off, Mesh::Bras, Vec3::ZERO, v3(1.3, 1.0, 1.3), sleeve, 0.0, 0.0);
            let arm = Mat4::from_translation(v3(0.0, shoulder, 0.42)) * Mat4::from_rotation_z(1.0 + sw * 0.6);
            r.at(arm, Mesh::Bras, Vec3::ZERO, v3(1.3, 1.0, 1.3), sleeve, 0.0, 0.0);
            let staff = Mat4::from_translation(v3(0.5, 0.2 + bob, 0.5)) * Mat4::from_rotation_z(-0.12 - sw * 0.5);
            r.at(staff, weapon, Vec3::ZERO, one, WHITE, 0.0, 0.0);
            let orb_size = 0.4 + sw * 0.18;
            r.at(staff, Mesh::Sphere, v3(0.02, 2.55, 0.0), Vec3::splat(orb_size), gem, 2.4 + sw * 2.0, M_ICE);
            let orb_w = r.world((staff * Mat4::from_translation(v3(0.02, 2.55, 0.0))).transform_point3(Vec3::ZERO));
            add_g(r.b, Mesh::Sphere, ts(orb_w, Vec3::splat(1.5 + sw)), gem, 0.3);
            light(r.b, orb_w, 5.5, gem, 1.3 + sw * 1.5);
            for k in 0..3 {
                let a = time * 2.5 + k as f32 * TAU / 3.0;
                let q = orb_w + v3(a.cos() * 0.48, (a * 1.7).sin() * 0.16, a.sin() * 0.48);
                addm(r.b, Mesh::Gem, trs(q, Quat::from_rotation_y(a * 2.0) * Quat::from_rotation_x(a), v3(0.14, 0.26, 0.14)), gem, 2.0, M_ICE);
            }
        }
    }
}

/// Sbires sculptés : un corps d'une seule pièce, teinté par l'équipe, plus l'arme animée.
fn minion_sculpted(r: &mut Rig, mk: MinionKind, tc: [f32; 3], bob: f32, sw: f32, p: Vec2) {
    let tint = mixc(tc, WHITE, 0.12);
    let lift = Mat4::from_translation(v3(0.0, bob, 0.0));
    match mk {
        MinionKind::Melee => {
            r.at(lift, Mesh::SbireMelee, Vec3::ZERO, Vec3::ONE, tint, 0.08, 0.0);
            for s in [-1.0f32, 1.0] {
                r.p(Mesh::Sphere, v3(0.16, 1.02 + bob, s * 0.07), Vec3::splat(0.06), tc, 2.5);
            }
            let hand = Mat4::from_translation(v3(0.1, 0.62 + bob, 0.36)) * Mat4::from_rotation_z(0.5 - sw * 2.0);
            r.at(hand, Mesh::Blade, v3(0.0, 0.08, 0.0), v3(0.07, 0.9, 0.17), [0.82, 0.85, 0.92], 0.15, M_METAL);
            r.at(hand, Mesh::Cube, v3(0.0, 0.06, 0.0), v3(0.09, 0.06, 0.26), LEATHER, 0.0, 0.0);
        }
        MinionKind::Caster => {
            r.at(lift, Mesh::SbireMage, Vec3::ZERO, Vec3::ONE, tint, 0.08, 0.0);
            for s in [-1.0f32, 1.0] {
                r.p(Mesh::Sphere, v3(0.15, 1.0 + bob, s * 0.07), Vec3::splat(0.055), tc, 2.5);
            }
            let orb = r.world(v3(0.3, 1.36 + bob, 0.28));
            add(r.b, Mesh::Sphere, ts(orb, Vec3::splat(0.17 + sw * 0.12)), tc, 2.0 + sw * 2.0);
            add_g(r.b, Mesh::Sphere, ts(orb, Vec3::splat(0.6 + sw * 0.5)), tc, 0.3);
        }
        MinionKind::Siege => {
            r.at(Mat4::from_translation(v3(-sw * 0.12, 0.0, 0.0)), Mesh::SbireCanon, Vec3::ZERO, Vec3::ONE, tint, 0.08, 0.0);
            r.p(Mesh::Sphere, v3(0.9 - sw * 0.12, 1.22, 0.0), Vec3::splat(0.16), tc, 1.0 + sw * 4.0);
        }
        MinionKind::Super => {
            ground(r.b, Mesh::Ring, p, 2.0, 0.07, [tc[0], tc[1], tc[2], 0.8], 0.9);
            r.at(lift, Mesh::SbireSuper, Vec3::ZERO, Vec3::ONE, tint, 0.1, 0.0);
            for s in [-1.0f32, 1.0] {
                r.p(Mesh::Sphere, v3(0.3, 1.9 + bob, s * 0.09), Vec3::splat(0.08), tc, 3.0);
            }
            let hand = Mat4::from_translation(v3(0.25, 1.1 + bob, 0.86)) * Mat4::from_rotation_z(0.5 - sw * 2.1);
            r.at(hand, Mesh::Cyl, v3(0.0, 0.5, 0.0), v3(0.1, 1.5, 0.1), WOOD, 0.0, 0.0);
            r.at(hand, Mesh::Cube, v3(0.14, 1.1, 0.0), v3(0.5, 0.6, 0.08), [0.75, 0.78, 0.86], 0.3, M_METAL);
            light(r.b, v3(p.x, 1.4, p.y), 4.0, tc, 0.9);
        }
    }
}

fn minion(b: &mut Batch, u: &UnitV, mk: MinionKind, time: f32) {
    let p = u.pos;
    let root = Mat4::from_translation(v3(p.x, 0.0, p.y)) * Mat4::from_rotation_y(-u.facing);
    let base = team_col(u.s.team);
    let tc = base;
    let dk = mixc(base, [0.08, 0.08, 0.13], 0.68);
    let moving = u.has(F_MOVING);
    let walk = (u.walk * 12.0).sin();
    let bob = if moving { walk.abs() * 0.06 } else { 0.0 };
    let leg = if moving { walk * 0.2 } else { 0.0 };
    let sw = u.s.swing;
    let mut r = Rig { b, root, flash: (u.flash / 0.15).clamp(0.0, 1.0) * 0.7 };
    if crate::mesh::sculpted() {
        minion_sculpted(&mut r, mk, tc, bob, sw, p);
    } else {
    match mk {
        MinionKind::Melee => {
            for (s, l) in [(1.0f32, leg), (-1.0, -leg)] {
                r.p(Mesh::Cube, v3(l, 0.16, s * 0.13), v3(0.16, 0.32, 0.16), dk, 0.0);
            }
            r.p(Mesh::Torso, v3(0.0, 0.6 + bob, 0.0), v3(0.58, 0.62, 0.52), tc, 0.12);
            r.p(Mesh::Cyl, v3(0.0, 0.36 + bob, 0.0), v3(0.54, 0.1, 0.5), dk, 0.0);
            r.p(Mesh::Sphere, v3(0.02, 1.02 + bob, 0.0), Vec3::splat(0.36), dk, 0.0);
            r.pm(Mesh::Cone, v3(0.02, 1.24 + bob, 0.0), v3(0.36, 0.3, 0.36), STEEL, 0.0, M_METAL);
            for s in [-1.0f32, 1.0] {
                r.p(Mesh::Sphere, v3(0.15, 1.04 + bob, s * 0.08), Vec3::splat(0.07), tc, 2.5);
            }
            r.pm(Mesh::Shield, v3(0.22, 0.62 + bob, -0.3), v3(0.5, 0.62, 0.52), mixc(tc, STEEL, 0.4), 0.1, M_METAL);
            let hand = Mat4::from_translation(v3(0.12, 0.62 + bob, 0.33)) * Mat4::from_rotation_z(0.5 - sw * 2.0);
            r.at(hand, Mesh::Blade, v3(0.0, 0.08, 0.0), v3(0.07, 0.85, 0.16), [0.82, 0.85, 0.92], 0.15, M_METAL);
            r.at(hand, Mesh::Cube, v3(0.0, 0.06, 0.0), v3(0.09, 0.06, 0.26), LEATHER, 0.0, 0.0);
        }
        MinionKind::Caster => {
            r.p(Mesh::Cone, v3(0.0, 0.46 + bob, 0.0), v3(0.62, 0.92, 0.6), tc, 0.12);
            r.p(Mesh::Cyl, v3(0.0, 0.05, 0.0), v3(0.64, 0.08, 0.62), dk, 0.0);
            r.p(Mesh::Sphere, v3(0.0, 0.98 + bob, 0.0), Vec3::splat(0.32), dk, 0.0);
            r.p(Mesh::Cyl, v3(0.0, 1.13 + bob, 0.0), v3(0.56, 0.04, 0.56), dk, 0.0);
            r.p(Mesh::Cone, v3(0.0, 1.36 + bob, 0.0), v3(0.36, 0.5, 0.36), dk, 0.0);
            for s in [-1.0f32, 1.0] {
                r.p(Mesh::Sphere, v3(0.14, 1.0 + bob, s * 0.07), Vec3::splat(0.06), tc, 2.5);
            }
            let st = Mat4::from_translation(v3(0.3, 0.0, 0.28)) * Mat4::from_rotation_z(-sw * 0.5);
            r.at(st, Mesh::Cyl, v3(0.0, 0.62, 0.0), v3(0.05, 1.24, 0.05), WOOD, 0.0, 0.0);
            r.at(st, Mesh::Sphere, v3(0.0, 1.32, 0.0), Vec3::splat(0.18 + sw * 0.12), tc, 2.0 + sw * 2.0, M_ICE);
            let orb = r.world((st * Mat4::from_translation(v3(0.0, 1.32, 0.0))).transform_point3(Vec3::ZERO));
            add_g(r.b, Mesh::Sphere, ts(orb, Vec3::splat(0.6 + sw * 0.5)), tc, 0.3);
        }
        MinionKind::Siege => {
            r.p(Mesh::Cube, v3(0.0, 0.42, 0.0), v3(1.1, 0.34, 0.78), WOOD, 0.0);
            r.p(Mesh::Cube, v3(-0.1, 0.68, 0.0), v3(0.74, 0.2, 0.84), tc, 0.2);
            r.pm(Mesh::Cube, v3(0.5, 0.52, 0.0), v3(0.14, 0.5, 0.9), mixc(tc, STEEL, 0.6), 0.0, M_METAL);
            for (x, z) in [(0.34, 0.44), (-0.34, 0.44), (0.34, -0.44), (-0.34, -0.44)] {
                let m = Mat4::from_translation(v3(x, 0.26, z)) * Mat4::from_rotation_x(TAU / 4.0) * Mat4::from_rotation_y(u.walk * 6.0);
                r.at(m, Mesh::Cyl, Vec3::ZERO, v3(0.52, 0.1, 0.52), [0.22, 0.17, 0.13], 0.0, 0.0);
                r.at(m, Mesh::Cube, Vec3::ZERO, v3(0.5, 0.12, 0.08), STEEL, 0.0, M_METAL);
            }
            let barrel = Mat4::from_translation(v3(0.2 - sw * 0.18, 0.98, 0.0)) * Mat4::from_rotation_z(-TAU / 4.0 + 0.28);
            r.at(barrel, Mesh::Cyl, v3(0.0, 0.2, 0.0), v3(0.3, 1.0, 0.3), [0.23, 0.24, 0.3], 0.0, M_METAL);
            r.at(barrel, Mesh::Cyl, v3(0.0, 0.68, 0.0), v3(0.36, 0.1, 0.36), STEEL, 0.0, M_METAL);
            r.at(barrel, Mesh::Cyl, v3(0.0, 0.71, 0.0), v3(0.2, 0.06, 0.2), tc, 1.0 + sw * 4.0, 0.0);
            r.p(Mesh::Cyl, v3(-0.48, 1.2, 0.0), v3(0.04, 1.3, 0.04), WOOD, 0.0);
            r.p(Mesh::Cube, v3(-0.48, 1.6, 0.2 + (time * 4.0 + p.x).sin() * 0.02), v3(0.03, 0.4, 0.42), tc, 0.4);
        }
        MinionKind::Super => {
            ground(r.b, Mesh::Ring, p, 2.0, 0.07, [tc[0], tc[1], tc[2], 0.8], 0.9);
            for (s, l) in [(1.0f32, leg), (-1.0, -leg)] {
                r.p(Mesh::Cube, v3(l, 0.3, s * 0.25), v3(0.32, 0.6, 0.32), dk, 0.0);
            }
            r.p(Mesh::Torso, v3(0.0, 1.05 + bob, 0.0), v3(1.1, 1.1, 0.98), tc, 0.15);
            r.pm(Mesh::Cube, v3(0.32, 1.15 + bob, 0.0), v3(0.3, 0.6, 0.66), STEEL, 0.0, M_METAL);
            r.p(Mesh::Sphere, v3(0.4, 1.2 + bob, 0.0), Vec3::splat(0.26), tc, 2.5);
            for s in [-1.0f32, 1.0] {
                r.pm(Mesh::Sphere, v3(0.0, 1.62 + bob, s * 0.6), Vec3::splat(0.56), dk, 0.0, M_METAL);
                r.pm(Mesh::Cone, v3(0.0, 1.98 + bob, s * 0.6), v3(0.2, 0.42, 0.2), STEEL, 0.0, M_METAL);
                let horn = Mat4::from_translation(v3(0.05, 2.08 + bob, s * 0.2)) * Mat4::from_rotation_x(s * 0.8);
                r.at(horn, Mesh::Cone, v3(0.0, 0.18, 0.0), v3(0.13, 0.42, 0.13), [0.9, 0.86, 0.75], 0.0, 0.0);
                r.p(Mesh::Sphere, v3(0.24, 1.94 + bob, s * 0.1), Vec3::splat(0.09), tc, 3.0);
            }
            r.p(Mesh::Sphere, v3(0.05, 1.9 + bob, 0.0), Vec3::splat(0.5), dk, 0.0);
            let hand = Mat4::from_translation(v3(0.25, 1.1 + bob, 0.78)) * Mat4::from_rotation_z(0.5 - sw * 2.1);
            r.at(hand, Mesh::Cyl, v3(0.0, 0.5, 0.0), v3(0.1, 1.5, 0.1), WOOD, 0.0, 0.0);
            r.at(hand, Mesh::Cube, v3(0.14, 1.1, 0.0), v3(0.5, 0.6, 0.08), [0.75, 0.78, 0.86], 0.3, M_METAL);
            light(r.b, v3(p.x, 1.4, p.y), 4.0, tc, 0.9);
        }
    }
    }
    if u.has(F_STUN) {
        add(r.b, Mesh::Sphere, ts(v3(p.x, 1.8, p.y), Vec3::splat(0.2)), [1.0, 0.9, 0.2], 2.0);
    }
    if u.has(F_SLOW) {
        ground(r.b, Mesh::Disc, p, 1.2, 0.065, [0.3, 0.6, 1.0, 0.3], 0.4);
    }
}

fn rubble(b: &mut Batch, p: Vec2, size: f32, time: f32) {
    let mut rng = Lcg((p.x * 31.0 + p.y * 17.0) as i32 as u32 ^ 0x5bd1e995);
    for _ in 0..14 {
        let s = rng.r(0.25, 0.85) * size;
        let rot = Quat::from_rotation_y(rng.r(0.0, 3.0)) * Quat::from_rotation_x(rng.r(-0.5, 0.5));
        addm(b, Mesh::Cube, trs(v3(p.x + rng.r(-1.1, 1.1) * size, s * 0.3, p.y + rng.r(-1.1, 1.1) * size), rot, v3(s, s * 0.7, s * 0.9)), [0.2, 0.23, 0.32], 0.0, M_STONE);
    }
    // Braises encore fumantes
    for k in 0..3 {
        let a = k as f32 * 2.1 + p.x;
        let fl = 0.6 + 0.4 * (time * 3.0 + a).sin();
        add(b, Mesh::Sphere, ts(v3(p.x + a.cos() * 0.5 * size, 0.15, p.y + a.sin() * 0.5 * size), Vec3::splat(0.22 * size)), FIRE, 1.2 * fl);
    }
}

fn structure(b: &mut Batch, u: &UnitV, time: f32) {
    let p = u.pos;
    let tc = team_col(u.s.team);
    let flash = (u.flash / 0.15).clamp(0.0, 1.0) * 0.5;
    let stone = mixc([0.34, 0.39, 0.54], WHITE, flash);
    let stone2 = mixc([0.22, 0.26, 0.39], WHITE, flash);
    let locked = !u.has(F_TARGETABLE);
    let em = if locked { 0.6 } else { 1.5 };
    let li = if locked { 0.3 } else { 0.7 };
    let hp = (u.s.hp / u.s.max_hp.max(1.0)).clamp(0.0, 1.0);
    let at = |x: f32, y: f32, z: f32| v3(p.x + x, y, p.y + z);
    match u.s.kind {
        Kind::Tower => {
            if !u.alive() {
                addm(b, Mesh::Cyl, ts(at(0.0, 0.3, 0.0), v3(2.6, 0.6, 2.6)), stone2, 0.0, M_STONE);
                rubble(b, p, 1.0, time);
                return;
            }
            // Corps de la tourelle : modèle sculpté (fût, plate-forme, créneaux, contreforts)
            add(b, Mesh::Tower, Mat4::from_translation(at(0.0, 0.0, 0.0)) * Mat4::from_rotation_y(p.x * 0.37), mixc(WHITE, [1.6, 1.6, 1.6], flash), 0.0);
            let _ = (stone, stone2);
            // Bague aux couleurs de l'équipe et meurtrières lumineuses
            add(b, Mesh::Cyl, ts(at(0.0, 4.4, 0.0), v3(0.95, 0.12, 0.95)), tc, 0.9);
            // Bannières aux couleurs de l'équipe sur le premier étage
            for k in 0..4 {
                let a = k as f32 * TAU / 4.0;
                add(b, Mesh::Cube, trs(at(a.cos() * 0.9, 1.1, a.sin() * 0.9), Quat::from_rotation_y(-a), v3(0.05, 0.7, 0.42)), tc, 0.35);
            }
            for k in 0..4 {
                let a = k as f32 * TAU / 4.0;
                add(b, Mesh::Cube, trs(at(a.cos() * 0.67, 2.42, a.sin() * 0.67), Quat::from_rotation_y(-a), v3(0.06, 0.4, 0.3)), [1.0, 0.85, 0.5], 1.8);
            }
            // Cristal flottant et éclats en orbite
            let bobble = (time * 2.0 + p.x).sin() * 0.12;
            let c = at(0.0, 5.6 + bobble, 0.0);
            addm(b, Mesh::Gem, trs(c, Quat::from_rotation_y(time * 1.5), v3(0.95, 1.75, 0.95)), tc, em, M_ICE);
            for k in 0..4 {
                let a = time * 1.8 + k as f32 * TAU / 4.0;
                let q = c + v3(a.cos() * 0.95, (a * 2.0).sin() * 0.2, a.sin() * 0.95);
                addm(b, Mesh::Cube, trs(q, Quat::from_rotation_y(a) * Quat::from_rotation_x(a * 1.3), v3(0.14, 0.34, 0.14)), mixc(tc, WHITE, 0.4), em * 0.8, M_ICE);
            }
            add_g(b, Mesh::Sphere, ts(c, Vec3::splat(2.6)), tc, 0.5 * li);
            add_g(b, Mesh::Ring, trs(c, Quat::from_rotation_x(0.5) * Quat::from_rotation_y(time), Vec3::splat(2.6)), tc, 0.5 * li);
            light(b, c, 9.0, tc, li);
            if u.s.swing > 0.0 {
                add_g(b, Mesh::Sphere, ts(c, Vec3::splat(1.0 + u.s.swing * 2.0)), mixc(tc, WHITE, 0.5), 0.5 * u.s.swing);
            }
            // Fumée de dégâts : braises quand la tour est entamée
            if hp < 0.5 {
                for k in 0..4 {
                    let ph = (time * 0.6 + k as f32 * 0.25).fract();
                    let a = k as f32 * 1.9;
                    add_g(b, Mesh::Sphere, ts(at(a.cos() * 0.7, 2.0 + ph * 3.0, a.sin() * 0.7), Vec3::splat(0.25 + ph * 0.3)), FIRE, (1.0 - ph) * 0.7);
                }
            }
        }
        Kind::Inhibitor => {
            addm(b, Mesh::Cyl, ts(at(0.0, 0.15, 0.0), v3(3.8, 0.3, 3.8)), stone2, 0.0, M_STONE);
            addm(b, Mesh::Cyl, ts(at(0.0, 0.42, 0.0), v3(3.0, 0.26, 3.0)), stone, 0.0, M_STONE);
            add(b, Mesh::Cyl, ts(at(0.0, 0.57, 0.0), v3(2.0, 0.05, 2.0)), tc, if u.alive() { 0.9 } else { 0.1 });
            if !u.alive() {
                rubble(b, p, 0.8, time);
                return;
            }
            for k in 0..4 {
                let a = k as f32 * TAU / 4.0 + TAU / 8.0;
                let base = at(a.cos() * 1.35, 0.0, a.sin() * 1.35);
                addm(b, Mesh::Cube, trs(base + v3(0.0, 1.2, 0.0), Quat::from_rotation_y(-a) * Quat::from_rotation_z(0.22), v3(0.4, 1.9, 0.5)), stone, 0.0, M_STONE);
                addm(b, Mesh::Cone, trs(base + v3(-a.cos() * 0.35, 2.55, -a.sin() * 0.35), Quat::from_rotation_y(-a) * Quat::from_rotation_z(0.75), v3(0.34, 1.1, 0.34)), [0.75, 0.78, 0.86], 0.0, M_METAL);
            }
            let bobble = (time * 1.7).sin() * 0.15;
            let c = at(0.0, 2.1 + bobble, 0.0);
            addm(b, Mesh::Sphere, ts(c, Vec3::splat(1.25)), tc, em, M_ICE);
            add(b, Mesh::Sphere, ts(c, Vec3::splat(0.7)), mixc(tc, WHITE, 0.6), em * 1.4);
            for (tilt, sp) in [(0.5f32, 1.0f32), (-0.7, -1.4)] {
                add_g(b, Mesh::Ring, trs(c, Quat::from_rotation_y(time * sp) * Quat::from_rotation_x(PI * 0.5 + tilt), Vec3::splat(2.4)), tc, 0.7 * li);
            }
            add_g(b, Mesh::Sphere, ts(c, Vec3::splat(3.0)), tc, 0.5 * li);
            light(b, c, 9.0, tc, li);
        }
        Kind::Nexus => {
            addm(b, Mesh::Cyl, ts(at(0.0, 0.2, 0.0), v3(5.8, 0.4, 5.8)), stone2, 0.0, M_STONE);
            addm(b, Mesh::Cyl, ts(at(0.0, 0.55, 0.0), v3(4.8, 0.3, 4.8)), stone, 0.0, M_STONE);
            addm(b, Mesh::Cyl, ts(at(0.0, 0.85, 0.0), v3(3.6, 0.3, 3.6)), stone2, 0.0, M_STONE);
            add(b, Mesh::Cyl, ts(at(0.0, 1.02, 0.0), v3(2.6, 0.05, 2.6)), tc, if u.alive() { 1.2 } else { 0.1 });
            if !u.alive() {
                rubble(b, p, 1.9, time);
                return;
            }
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0;
                let base = at(a.cos() * 2.15, 0.0, a.sin() * 2.15);
                addm(b, Mesh::Cyl, ts(base + v3(0.0, 1.5, 0.0), v3(0.5, 2.2, 0.5)), stone, 0.0, M_STONE);
                addm(b, Mesh::Cyl, ts(base + v3(0.0, 2.65, 0.0), v3(0.66, 0.16, 0.66)), stone2, 0.0, M_STONE);
                addm(b, Mesh::Cone, ts(base + v3(0.0, 3.2, 0.0), v3(0.36, 1.0, 0.36)), tc, em * 0.7, M_ICE);
                add(b, Mesh::Cube, trs(base + v3(-a.cos() * 0.27, 1.5, -a.sin() * 0.27), Quat::from_rotation_y(-a), v3(0.06, 1.2, 0.16)), tc, 1.4);
            }
            let pulse = 1.0 + (time * 2.4).sin() * 0.05;
            let bobble = (time * 1.3).sin() * 0.2;
            let c = at(0.0, 3.6 + bobble, 0.0);
            addm(b, Mesh::Gem, trs(c, Quat::from_rotation_y(time * 0.8), v3(2.5 * pulse, 4.4 * pulse, 2.5 * pulse)), tc, em, M_ICE);
            add(b, Mesh::Sphere, ts(c, Vec3::splat(1.0 * pulse)), mixc(tc, WHITE, 0.7), em * 1.5);
            for (tilt, sp, sz) in [(0.35f32, 0.9f32, 5.4f32), (-0.5, -1.3, 4.6), (1.2, 0.6, 6.2)] {
                add_g(b, Mesh::Ring, trs(c, Quat::from_rotation_y(time * sp) * Quat::from_rotation_x(PI * 0.5 + tilt), Vec3::splat(sz)), tc, 0.6 * li);
            }
            for k in 0..6 {
                let a = k as f32 * TAU / 6.0 - time * 1.1;
                let q = c + v3(a.cos() * 2.5, (a * 2.0).sin() * 0.6, a.sin() * 2.5);
                addm(b, Mesh::Cube, trs(q, Quat::from_rotation_y(time * 2.0) * Quat::from_rotation_x(a), Vec3::splat(0.34)), mixc(tc, WHITE, 0.4), 1.6, M_ICE);
            }
            add_g(b, Mesh::Sphere, ts(c, Vec3::splat(5.4)), tc, 0.45 * li);
            add_g(b, Mesh::Cyl, ts(c + v3(0.0, 9.0, 0.0), v3(0.9, 18.0, 0.9)), tc, 0.12 * li);
            light(b, c, 13.0, tc, li);
        }
        _ => {}
    }
}

/// Hauteur de la barre de vie au-dessus d'une unité.
pub fn bar_height(kind: Kind) -> f32 {
    match kind {
        Kind::Champion => 2.9,
        Kind::Minion(MinionKind::Super) => 2.7,
        Kind::Minion(MinionKind::Siege) => 1.9,
        Kind::Minion(_) => 1.7,
        Kind::Monster(MonsterKind::Small) => 1.5,
        Kind::Monster(MonsterKind::Big) => 2.7,
        Kind::Monster(MonsterKind::Epic) => 5.2,
        Kind::Tower => 7.2,
        Kind::Inhibitor => 3.9,
        Kind::Nexus => 6.6,
    }
}

pub fn u_radius(kind: Kind) -> f32 {
    match kind {
        Kind::Champion => 0.65,
        Kind::Minion(MinionKind::Super) => 0.75,
        Kind::Minion(MinionKind::Siege) => 0.6,
        Kind::Minion(_) => 0.45,
        Kind::Monster(MonsterKind::Small) => 0.5,
        Kind::Monster(MonsterKind::Big) => 0.85,
        Kind::Monster(MonsterKind::Epic) => 1.8,
        Kind::Tower => 1.2,
        Kind::Inhibitor => 1.7,
        Kind::Nexus => 2.6,
    }
}

pub struct SceneOpts {
    pub hover: Option<u32>,
    pub range_ring: Option<f32>,
    pub cam: Vec2,
    pub duel: bool,
}

/// Neige qui tombe et braises des lanternes : animation sans état, calculée depuis le temps.
fn ambient(b: &mut Batch, cam: Vec2, time: f32, duel: bool) {
    for i in 0..260u32 {
        let (hx, hz, hs, hp) = (hashf(i * 4), hashf(i * 4 + 1), hashf(i * 4 + 2), hashf(i * 4 + 3));
        let speed = 0.7 + hs * 0.7;
        let ph = (time * speed / 20.0 + hp).fract();
        let y = 17.0 - ph * 20.0;
        let wx = hx * 64.0 + (time * 0.9 + hp * 6.0).sin() * 1.4 + time * 0.9;
        let x = cam.x - 32.0 + (wx - cam.x).rem_euclid(64.0);
        let z = cam.y - 24.0 + (hz * 44.0 - cam.y).rem_euclid(44.0);
        let s = 0.05 + hs * 0.06;
        let rot = Quat::from_rotation_y(time * 1.3 + hp * 6.0) * Quat::from_rotation_x(time * 2.1 * (0.5 + hs) + hx * 6.0);
        b.opaque[Mesh::Cube as usize].push(Instance { model: trs(v3(x, y, z), rot, v3(s * 1.5, s * 0.2, s * 1.0)).to_cols_array_2d(), color: [1.0, 0.5 + hz * 0.18, 0.66, 1.0], params: [0.1, 0.0, 0.0, 0.0] });
    }
    if !duel {
        return;
    }
    // Braises au-dessus des lanternes proches
    for k in 0..10 {
        let x = -36.0 + k as f32 * 8.0;
        if (x - cam.x).abs() > 30.0 {
            continue;
        }
        for (side, h) in [(-1.0f32, 1.9f32), (1.0, 1.1)] {
            let z = side * (LANE_HALF_W + 0.45);
            for e in 0..4u32 {
                let seed = k as u32 * 16 + e + if side > 0.0 { 8 } else { 0 };
                let ph = (time * (0.35 + hashf(seed) * 0.3) + hashf(seed + 100)).fract();
                let dx = (hashf(seed + 200) - 0.5) * 0.5 + (time * 2.0 + seed as f32).sin() * 0.12 * ph;
                add_g(b, Mesh::Sphere, ts(v3(x + dx, h + 0.7 + ph * 2.2, z + (hashf(seed + 300) - 0.5) * 0.4), Vec3::splat(0.07 * (1.0 - ph * 0.6))), FIRE, (1.0 - ph) * 1.4);
            }
            let fl = 0.85 + 0.15 * (time * 9.0 + k as f32 * 3.7).sin();
            add_g(b, Mesh::Cone, ts(v3(x, h + 0.75, z), v3(0.34, 0.7 * fl, 0.34)), [1.0, 0.7, 0.25], 0.7);
        }
    }
}

pub fn build_dynamic(b: &mut Batch, view: &View, time: f32, opts: &SceneOpts) {
    let my_pos = view.my_unit().filter(|u| u.alive()).map(|u| u.pos);
    // Sources de vision de l'équipe, les plus importantes d'abord.
    let mut vis: Vec<(u8, f32, [f32; 3])> = view
        .units
        .values()
        .filter(|u| u.alive() && u.s.team as usize == view.team && u.pos.distance(opts.cam) < 60.0)
        .map(|u| {
            let (pri, r) = match u.s.kind {
                Kind::Champion => (0, 13.0),
                Kind::Tower => (1, 11.0),
                Kind::Nexus | Kind::Inhibitor => (1, 8.0),
                _ => (2, 9.0),
            };
            (pri, u.pos.distance(opts.cam), [u.pos.x, u.pos.y, r])
        })
        .collect();
    vis.extend(view.wards.iter().filter(|w| w.team as usize == view.team).map(|w| (1, Vec2::new(w.x, w.z).distance(opts.cam), [w.x, w.z, WARD_SIGHT])));
    vis.sort_by(|a, b| a.0.cmp(&b.0).then(a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)));
    b.vision = vis.into_iter().map(|v| v.2).collect();
    for u in view.units.values() {
        match u.s.kind {
            Kind::Champion => {
                if u.alive() {
                    champion(b, u, time);
                }
            }
            Kind::Minion(mk) => {
                if u.alive() {
                    minion(b, u, mk, time);
                }
            }
            Kind::Monster(mk) => {
                if u.alive() {
                    monster(b, u, mk, time);
                }
            }
            _ => {
                structure(b, u, time);
                // Portée et ligne de visée des tourelles ennemies
                if u.s.kind == Kind::Tower && u.alive() && u.s.team as usize != view.team {
                    if let Some(mp) = my_pos {
                        let r = TOWER_RANGE + 1.2 + 0.65;
                        let d = mp.distance(u.pos);
                        if d < r + 4.0 {
                            let a = (1.0 - (d - r).max(0.0) / 4.0) * 0.8;
                            ground(b, Mesh::Ring, u.pos, r * 2.0, 0.06, [1.0, 0.25, 0.2, a], 1.0);
                        }
                        if u.s.target == view.me().unit {
                            beam(b, v3(u.pos.x, 5.6, u.pos.y), v3(mp.x, 1.2, mp.y), 0.08, [1.0, 0.2, 0.15], 0.9);
                        }
                    }
                }
            }
        }
        if opts.hover == Some(u.s.id) && u.alive() {
            ground(b, Mesh::Ring, u.pos, (u_radius(u.s.kind) + 0.35) * 2.0, 0.1, [1.0, 0.3, 0.25, 1.0], 1.5);
        }
    }
    if let (Some(mp), Some(r)) = (my_pos, opts.range_ring) {
        if r > 0.0 {
            ground(b, Mesh::Ring, mp, r * 2.0, 0.08, [0.6, 0.9, 1.0, 0.7], 1.0);
        }
    }

    for p in view.projs.values() {
        let pos = v3(p.pos.x, 1.2, p.pos.y);
        let c = p.s.color;
        let hot = mixc(c, WHITE, 0.45);
        if p.s.line {
            let rot = Quat::from_rotation_y(-p.s.dz.atan2(p.s.dx));
            let sz = p.s.size;
            add(b, Mesh::Sphere, trs(pos, rot, v3(sz * 3.2, sz * 0.7, sz * 1.0)), hot, 3.0);
            add(b, Mesh::Cone, trs(pos, rot * Quat::from_rotation_z(-PI * 0.5), v3(sz * 0.9, sz * 2.4, sz * 0.9)) * Mat4::from_translation(v3(0.0, 0.9, 0.0)), hot, 3.0);
            add_g(b, Mesh::Sphere, trs(pos, rot, v3(sz * 6.0, sz * 2.0, sz * 2.6)), c, 0.4);
            add_g(b, Mesh::Sphere, trs(pos - v3(p.s.dx, 0.0, p.s.dz) * sz * 3.0, rot, v3(sz * 7.0, sz * 1.0, sz * 1.4)), c, 0.25);
            ground(b, Mesh::Disc, p.pos, sz * 2.4, 0.06, [c[0], c[1], c[2], 0.3], 0.8);
            light(b, pos, 5.5, c, 1.6);
        } else {
            add(b, Mesh::Sphere, ts(pos, Vec3::splat(p.s.size * 1.8)), hot, 3.0);
            add_g(b, Mesh::Sphere, ts(pos, Vec3::splat(p.s.size * 4.2)), c, 0.35);
            if p.s.size > 0.3 {
                light(b, pos, 4.5, c, 1.3);
            }
        }
    }

    for z in &view.zones {
        let p = Vec2::new(z.x, z.z);
        let c = if z.team as usize == view.team { z.color } else { mixc(z.color, [1.0, 0.2, 0.15], 0.5) };
        ground(b, Mesh::Ring, p, z.radius * 2.0, 0.07, [c[0], c[1], c[2], 0.95], 1.6);
        ground(b, Mesh::Disc, p, z.radius * 2.0, 0.055, [c[0], c[1], c[2], 0.16], 0.5);
        ground(b, Mesh::Disc, p, z.radius * 2.0 * z.progress.max(0.05), 0.065, [c[0], c[1], c[2], 0.32], 1.0);
        add_g(b, Mesh::Ring, trs(v3(p.x, 0.12, p.y), Quat::from_rotation_y(time * 2.0), Vec3::splat(z.radius * 2.0 * (1.0 - z.progress * 0.6))), c, 0.8);
        // Colonne de lumière qui se resserre avant l'explosion
        let w = z.radius * (1.2 - z.progress);
        add_g(b, Mesh::Cyl, ts(v3(p.x, 5.0, p.y), v3(w, 10.0, w)), c, 0.12 + z.progress * 0.15);
        light(b, v3(p.x, 1.5, p.y), z.radius * 2.2, c, 0.6 + z.progress * 1.2);
    }

    for f in &view.fx {
        let k = (f.t / f.dur).clamp(0.0, 1.0);
        let a = 1.0 - k;
        let c = f.color;
        match f.kind {
            FxKind::Ring => {
                add_g(b, Mesh::Ring, ts(v3(f.a.x, 0.1, f.a.y), Vec3::splat(f.radius * 2.0 * (0.3 + 0.7 * k))), c, a);
            }
            FxKind::Burst => {
                ground(b, Mesh::Disc, f.a, f.radius * 2.0, 0.09, [c[0], c[1], c[2], a * 0.4], 1.4);
                add_g(b, Mesh::Ring, ts(v3(f.a.x, 0.1, f.a.y), Vec3::splat(f.radius * 2.0 * (0.5 + 0.5 * k))), c, a);
                add_g(b, Mesh::Ring, ts(v3(f.a.x, 0.12, f.a.y), Vec3::splat(f.radius * 2.0 * (0.2 + 0.6 * k))), mixc(c, WHITE, 0.5), a * 0.7);
                let h = f.radius * (0.5 + k * 1.2);
                add_g(b, Mesh::Sphere, ts(v3(f.a.x, 0.3, f.a.y), v3(f.radius * 1.6, h, f.radius * 1.6)), c, a * 0.35);
                // Éclats de glace projetés
                let n = (f.radius * 3.0).clamp(4.0, 14.0) as u32;
                for i in 0..n {
                    let ang = i as f32 * TAU / n as f32 + f.a.x;
                    let d = f.radius * (0.3 + 0.75 * k) * (0.7 + 0.3 * hashf(i + 7));
                    let y = (k * PI).sin() * f.radius * 0.5 * (0.5 + hashf(i + 31));
                    let m = trs(v3(f.a.x + ang.cos() * d, 0.15 + y, f.a.y + ang.sin() * d), Quat::from_rotation_y(-ang) * Quat::from_rotation_z(k * 5.0), Vec3::splat(0.07 + 0.08 * a));
                    addm(b, Mesh::Cube, m, mixc(c, WHITE, 0.3), 2.0 * a, M_ICE);
                }
                light(b, v3(f.a.x, 1.2, f.a.y), f.radius * 3.0 + 2.0, c, 2.4 * a);
            }
            FxKind::Beam => {
                beam(b, v3(f.a.x, 3.5, f.a.y), v3(f.b.x, 1.0, f.b.y), f.radius * a + 0.04, c, a);
                beam(b, v3(f.a.x, 3.5, f.a.y), v3(f.b.x, 1.0, f.b.y), f.radius * a * 3.0, c, a * 0.3);
                light(b, v3(f.b.x, 1.0, f.b.y), 5.0, c, 2.0 * a);
            }
            FxKind::Blink => {
                for q in [f.a, f.b] {
                    add_g(b, Mesh::Ring, ts(v3(q.x, 0.1, q.y), Vec3::splat(f.radius * 2.0 * (1.0 - 0.5 * k))), c, a);
                    add_g(b, Mesh::Cyl, ts(v3(q.x, 2.0, q.y), v3(f.radius * a, 4.0, f.radius * a)), c, a * 0.45);
                    light(b, v3(q.x, 1.2, q.y), 5.0, c, 2.0 * a);
                }
            }
        }
    }

    for pt in &view.particles {
        let k = (pt.life / pt.max).clamp(0.0, 1.0);
        add_g(b, Mesh::Sphere, ts(pt.pos, Vec3::splat(pt.size * (0.4 + 0.6 * k))), pt.color, k);
    }
    for a in &view.altars {
        altar(b, a, time);
    }
    for w in &view.wards {
        ward(b, w, time);
    }
    ambient(b, opts.cam, time, opts.duel);
}

/// Scène de fond du menu : uniquement l'ambiance.
pub fn build_menu(b: &mut Batch, cam: Vec2, time: f32) {
    ambient(b, cam, time, true);
}

// ---------------------------------------------------------------- cartes à plusieurs voies

fn fountain_decor(b: &mut Batch, f: Vec3, tc: [f32; 3]) {
    let wall = [0.75, 0.7, 0.64];
    addm(b, Mesh::Cyl, ts(f + v3(0.0, 0.06, 0.0), v3(9.4, 0.12, 9.4)), [0.9, 0.85, 0.78], 0.0, M_PAVED);
    add(b, Mesh::Cyl, ts(f + v3(0.0, 0.14, 0.0), v3(6.2, 0.06, 6.2)), mixc(tc, [0.12, 0.14, 0.22], 0.8), 0.05);
    add(b, Mesh::Cyl, ts(f + v3(0.0, 0.19, 0.0), v3(2.6, 0.06, 2.6)), mixc(tc, WHITE, 0.2), 0.45);
    for k in 0..6 {
        let a = k as f32 * TAU / 6.0 + 0.3;
        let p = f + v3(a.cos() * 4.1, 0.0, a.sin() * 4.1);
        addm(b, Mesh::Cyl, ts(p + v3(0.0, 0.25, 0.0), v3(0.9, 0.5, 0.9)), wall, 0.0, M_STONE);
        let h = 1.4 + (k % 2) as f32 * 0.6;
        addm(b, Mesh::Gem, trs(p + v3(0.0, 0.5 + h * 0.5, 0.0), Quat::from_rotation_y(a), v3(0.7, h * 1.15, 0.7)), mixc(tc, WHITE, 0.25), 0.9, M_ICE);
    }
    add_g(b, Mesh::Cyl, ts(f + v3(0.0, 4.0, 0.0), v3(5.8, 8.0, 5.8)), tc, 0.08);
    light(b, f + v3(0.0, 2.5, 0.0), 10.0, tc, 0.5);
}

fn pine(b: &mut Batch, base: Vec3, s: f32) {
    let rot = Quat::from_rotation_y(base.x * 1.7 + base.z * 0.9);
    add(b, Mesh::Pine, trs(base, rot, v3(2.3 * s, 3.7 * s, 2.3 * s)), WHITE, 0.0);
}

fn rock_mesh(seed: u32) -> Mesh {
    match seed % 3 {
        0 => Mesh::Rock1,
        1 => Mesh::Rock2,
        _ => Mesh::Rock3,
    }
}

/// Décor généré à partir de la définition d'une carte : sol, relief gelé, lanternes, bases, camps.
fn build_map(map: &MapDef) -> Batch {
    let mut b = Batch::default();
    let (min, max) = (map.min, map.max);
    let c = (min + max) * 0.5;
    let size = max - min;
    add_fixed(&mut b, Mesh::Cube, ts(v3(c.x, -21.5, c.y), v3(size.x + 12.0, 40.0, size.y + 12.0)), [0.5, 0.42, 0.34], M_CLIFF);
    // Terrain : carreaux de 8 m finement découpés, déformés par la carte de relief.
    let patch = 8.0;
    let (nx, nz) = (((size.x + 16.0) / patch).ceil() as i32, ((size.y + 16.0) / patch).ceil() as i32);
    for gz in 0..nz {
        for gx in 0..nx {
            let px = c.x + (gx as f32 - nx as f32 * 0.5 + 0.5) * patch;
            let pz = c.y + (gz as f32 - nz as f32 * 0.5 + 0.5) * patch;
            b.opaque[Mesh::Grid as usize].push(Instance { model: ts(v3(px, 0.0, pz), v3(patch, 1.0, patch)).to_cols_array_2d(), color: [1.0, 1.0, 1.0, 1.0], params: [0.0, 0.12, M_STONE, 2.0] });
        }
    }

    // Sol des bases : dalles claires en anneaux concentriques.
    for (k, &(c, r)) in map.bases.iter().enumerate() {
        let tc = team_col(k as u8);
        for (q, (f, col)) in [(1.0f32, [0.95, 0.9, 0.82]), (0.8, mixc([0.82, 0.76, 0.68], tc, 0.14)), (0.58, [1.0, 0.95, 0.86]), (0.36, mixc([0.86, 0.8, 0.72], tc, 0.22))].into_iter().enumerate() {
            let h = 0.05 + q as f32 * 0.02;
            addm(&mut b, Mesh::Cyl, ts(v3(c.x, h * 0.5, c.y), v3(r * 2.0 * f, h, r * 2.0 * f)), col, 0.0, M_PAVED);
        }
    }

    // Relief : un socle bas, puis des rochers arrondis, plus gros loin des chemins.
    let (x0, z0) = (min.x.floor() as i32 - 7, min.y.floor() as i32 - 7);
    let w = (max.x.ceil() as i32 + 7 - x0) as usize;
    let h = (max.y.ceil() as i32 + 7 - z0) as usize;
    let mut cls = vec![0u8; w * h];
    for z in 0..h {
        for x in 0..w {
            let p = Vec2::new(x0 as f32 + x as f32 + 0.5, z0 as f32 + z as f32 + 0.5);
            cls[z * w + x] = if map.walkable(p, -0.55) {
                0
            } else if map.walkable(p, -1.05) {
                1
            } else if map.walkable(p, -2.2) {
                2
            } else if map.walkable(p, -4.4) {
                3
            } else {
                4
            };
        }
    }
    let rock = [0.62, 0.56, 0.5];
    for z in 0..h {
        for x in 0..w {
            let k = cls[z * w + x];
            if k < 2 {
                continue;
            }
            let step = match k {
                2 => 1,
                3 => 2,
                _ => 3,
            };
            if x % step != 0 || z % step != 0 {
                continue;
            }
            let seed = (x as u32).wrapping_mul(7349) ^ (z as u32).wrapping_mul(9133);
            let (h1, h2, h3) = (hashf(seed), hashf(seed ^ 0x55), hashf(seed ^ 0x99));
            let (dia, height) = match k {
                2 => (1.9 + 0.5 * h1, 1.3 + 1.0 * h2),
                3 => (3.6 + 1.0 * h1, 2.0 + 1.0 * h2),
                _ => (6.0 + 1.8 * h1, 2.8 + 1.6 * h2),
            };
            let jit = if k == 2 { 0.0 } else { 0.5 };
            let wx = x0 as f32 + x as f32 + 0.5 + (h3 - 0.5) * jit;
            let wz = z0 as f32 + z as f32 + 0.5 + (h1 - 0.5) * jit;
            let shade = 0.8 + 0.4 * h3;
            let rot = Quat::from_rotation_y(h2 * 6.0) * Quat::from_rotation_z((h1 - 0.5) * 0.3);
            addm(&mut b, rock_mesh(seed), trs(v3(wx, height * 0.3, wz), rot, v3(dia * 1.15, height * 1.5, dia * (0.9 + 0.3 * h2))), [rock[0] * shade, rock[1] * shade, rock[2] * shade], 0.0, M_ROCK);
            if k >= 3 {
                let r = hashf(seed ^ 0xA7);
                let top = v3(wx, height * 0.9, wz);
                if r < 0.26 {
                    pine(&mut b, top - v3(0.0, 0.3, 0.0), 0.9 + hashf(seed ^ 0x31) * 0.8);
                } else if r < 0.4 {
                    bamboo(&mut b, top - v3(0.0, 0.3, 0.0), 0.8 + hashf(seed ^ 0x77) * 0.6, seed);
                } else if r < 0.52 {
                    // Buisson rond
                    let sz = 1.2 + hashf(seed ^ 0x13) * 1.2;
                    add(&mut b, Mesh::Sphere, ts(top + v3(0.0, sz * 0.2, 0.0), v3(sz * 1.3, sz * 0.9, sz * 1.2)), [0.2, 0.5, 0.16], 0.0);
                    add(&mut b, Mesh::Sphere, ts(top + v3(sz * 0.4, sz * 0.35, sz * 0.2), Vec3::splat(sz * 0.7)), [0.3, 0.62, 0.2], 0.0);
                }
            }
        }
    }

    // Lanternes le long des voies
    for li in 0..map.lanes.len() {
        let len = map.lane_len(li);
        let mut s = 14.0;
        while s < len - 12.0 {
            let (c, dir) = map.lane_at(li, s);
            for side in [-1.0f32, 1.0] {
                let p = c + dir.perp() * side * 7.4;
                if !map.walkable(p, -0.5) {
                    lantern_post(&mut b, p.x, p.y, 2.5);
                    let lp = c + dir.perp() * side * 6.2;
                    light(&mut b, v3(lp.x, 3.0, lp.y), 9.5, FIRE, 1.5);
                }
            }
            s += 11.0;
        }
    }
    // Garde-corps de pierre le long des voies, là où elles longent un mur.
    for li in 0..map.lanes.len() {
        let len = map.lane_len(li);
        for side in [-1.0f32, 1.0] {
            let mut prev: Option<Vec2> = None;
            let mut s = 10.0;
            while s < len - 10.0 {
                let (c, dir) = map.lane_at(li, s);
                let post = c + dir.perp() * side * 5.95;
                let ok = map.walkable(post, 0.0) && !map.walkable(c + dir.perp() * side * 7.3, -0.3);
                if ok {
                    add(&mut b, Mesh::Cube, ts(v3(post.x, 0.45, post.y), v3(0.28, 0.9, 0.28)), [0.72, 0.14, 0.12], 0.0);
                    add(&mut b, Mesh::Cube, ts(v3(post.x, 0.94, post.y), v3(0.4, 0.1, 0.4)), [0.15, 0.12, 0.12], 0.0);
                    if let Some(q) = prev {
                        let d = post - q;
                        if d.length() < 3.2 {
                            let mid = (post + q) * 0.5;
                            let rot = Quat::from_rotation_y(-d.y.atan2(d.x));
                            add(&mut b, Mesh::Cube, trs(v3(mid.x, 0.7, mid.y), rot, v3(d.length(), 0.14, 0.16)), [0.78, 0.16, 0.13], 0.0);
                            add(&mut b, Mesh::Cube, trs(v3(mid.x, 0.32, mid.y), rot, v3(d.length(), 0.1, 0.12)), [0.78, 0.16, 0.13], 0.0);
                        }
                    }
                    prev = Some(post);
                } else {
                    prev = None;
                }
                s += 2.6;
            }
        }
    }
    // Périphérie : un anneau de falaises, de forêts et de pics au-delà de la zone de jeu.
    {
        let mut rng = Lcg(4242 + map.id as u32);
        let (c, half) = ((min + max) * 0.5, (max - min) * 0.5);
        for ring in 0..3 {
            let dist = 12.0 + ring as f32 * 16.0;
            let count = 46 + ring * 14;
            for k in 0..count {
                let t = k as f32 / count as f32 * 4.0;
                let (side, f) = (t as i32, t.fract() * 2.0 - 1.0);
                let (ex, ez) = (half.x + dist + rng.r(-4.0, 4.0), half.y + dist + rng.r(-4.0, 4.0));
                let pos = match side {
                    0 => Vec2::new(c.x + f * ex, c.y - ez),
                    1 => Vec2::new(c.x + ex, c.y + f * ez),
                    2 => Vec2::new(c.x - f * ex, c.y + ez),
                    _ => Vec2::new(c.x - ex, c.y - f * ez),
                };
                // Côté caméra (z positif) : relief bas pour ne pas masquer le jeu.
                let near = pos.y > c.y + half.y;
                let w = rng.r(10.0, 20.0) + ring as f32 * 4.0;
                let hgt = if near { rng.r(2.0, 5.0) } else { rng.r(6.0, 14.0) + ring as f32 * 9.0 };
                let shade = rng.r(0.75, 1.1);
                let rot = Quat::from_rotation_y(rng.r(0.0, 6.0));
                addm(&mut b, rock_mesh(k as u32 + ring as u32), trs(v3(pos.x, hgt * 0.25, pos.y), rot, v3(w, hgt * 1.6, w * rng.r(0.7, 1.1))), [0.6 * shade, 0.54 * shade, 0.46 * shade], 0.0, M_ROCK);
                if !near {
                    for _ in 0..(2 + ring) {
                        let q = pos + Vec2::new(rng.r(-0.4, 0.4), rng.r(-0.4, 0.4)) * w;
                        pine(&mut b, v3(q.x, hgt * 0.7, q.y), rng.r(1.6, 3.2) + ring as f32 * 0.6);
                    }
                    if ring == 2 && k % 3 == 0 {
                        let ph = rng.r(28.0, 55.0);
                        addm(&mut b, Mesh::Cone, trs(v3(pos.x * 1.25, ph * 0.4, pos.y * 1.25 - 20.0), Quat::from_rotation_y(rng.r(0.0, 3.0)), v3(ph * 0.9, ph, ph * 0.8)), [0.42, 0.5, 0.7], 0.0, 0.0);
                        add(&mut b, Mesh::Cone, ts(v3(pos.x * 1.25, ph * 0.76, pos.y * 1.25 - 20.0), v3(ph * 0.3, ph * 0.3, ph * 0.27)), [1.0, 1.0, 1.0], 0.2);
                    }
                }
            }
        }
    }
    // Rivière gelée de la grande carte
    for &(a, bq, r) in &map.river {
        let d = bq - a;
        let mid = (a + bq) * 0.5;
        // Nappe de glace à hauteur fixe, au fond du lit creusé dans le terrain.
        b.alpha[Mesh::Cube as usize].push(Instance {
            model: trs(v3(mid.x, -0.16, mid.y), Quat::from_rotation_y(-d.y.atan2(d.x)), v3(d.length(), 0.04, r * 2.0 + 1.0)).to_cols_array_2d(),
            color: [0.25, 0.8, 0.85, 0.62],
            params: [0.25, 0.0, 0.0, 0.0],
        });
    }
    // Bases
    for team in 0..2u8 {
        let f = map.fountains[team as usize];
        fountain_decor(&mut b, v3(f.x, 0.0, f.y), team_col(team));
    }
    // Camps de jungle : cercle de pierres et cristal vert
    for camp in &map.camps {
        let p = camp.pos;
        let epic = camp.monsters.iter().any(|m| m.0 == MonsterKind::Epic);
        let r = if epic { 5.0 } else { 3.4 };
        add_a(&mut b, Mesh::Disc, ts(v3(p.x, 0.035, p.y), v3(r * 2.0, 1.0, r * 2.0)), [0.05, 0.12, 0.1, 0.45], 0.0);
        let n = if epic { 10 } else { 7 };
        for k in 0..n {
            let a = k as f32 * TAU / n as f32;
            let sz = 0.35 + 0.3 * hashf(k as u32 * 31 + p.x as i32 as u32);
            addm(&mut b, rock_mesh(k as u32), trs(v3(p.x + a.cos() * r, sz * 0.3, p.y + a.sin() * r), Quat::from_rotation_y(a * 3.0), v3(sz * 1.6, sz * 1.4, sz * 1.4)), [0.34, 0.4, 0.54], 0.0, M_ROCK);
            if epic && k % 2 == 0 {
                addm(&mut b, Mesh::Cone, ts(v3(p.x + a.cos() * r, 1.0, p.y + a.sin() * r), v3(0.4, 1.8, 0.4)), [0.5, 1.0, 0.7], 0.9, M_ICE);
            }
        }
        if epic {
            light(&mut b, v3(p.x, 2.0, p.y), 9.0, [0.4, 1.0, 0.6], 0.8);
        }
    }
    // Autels
    for &a in &map.altars {
        addm(&mut b, Mesh::Cyl, ts(v3(a.x, 0.1, a.y), v3(7.2, 0.2, 7.2)), [0.8, 0.75, 0.68], 0.0, M_PAVED);
        addm(&mut b, Mesh::Cyl, ts(v3(a.x, 0.28, a.y), v3(4.4, 0.16, 4.4)), [1.0, 0.96, 0.88], 0.0, M_PAVED);
        for k in 0..4 {
            let ang = k as f32 * TAU / 4.0 + TAU / 8.0;
            let p = v3(a.x + ang.cos() * 3.1, 0.0, a.y + ang.sin() * 3.1);
            add(&mut b, Mesh::Cyl, ts(p + v3(0.0, 1.2, 0.0), v3(0.45, 2.4, 0.45)), [0.78, 0.16, 0.13], 0.0);
            add(&mut b, Mesh::Cone, ts(p + v3(0.0, 2.7, 0.0), v3(0.9, 0.6, 0.9)), [0.16, 0.14, 0.16], 0.0);
            torii(&mut b, v3(a.x + ang.cos() * 5.4, 0.0, a.y + ang.sin() * 5.4), -ang + PI * 0.5, 0.8);
        }
    }
    // Grotte vide : une paroi rocheuse en fer à cheval, des stalactites et une lueur froide.
    for &p in &map.caves {
        let mut rng = Lcg(909);
        for k in 0..15 {
            // Arc ouvert vers le sud (vers la caméra et l'entrée)
            let a = PI * 1.5 + (k as f32 / 14.0 - 0.5) * PI * 1.05;
            let rad = 9.6 + rng.r(-0.3, 0.8);
            let q = p + Vec2::new(a.cos(), a.sin()) * rad;
            // Plus haut au fond (nord), plus bas sur les côtés pour ne pas masquer l'intérieur
            let back = (-a.sin()).max(0.0);
            let hgt = 2.5 + back * back * 5.5 + rng.r(0.0, 1.5);
            let w = rng.r(4.8, 6.2);
            addm(&mut b, rock_mesh(k), trs(v3(q.x, hgt * 0.3, q.y), Quat::from_rotation_y(rng.r(0.0, 6.0)), v3(w, hgt * 1.5, w)), [0.42, 0.38, 0.36], 0.0, M_ROCK);
            // Stalactites accrochées au surplomb, penchées vers l'intérieur
            let inner = p + Vec2::new(a.cos(), a.sin()) * (rad - 2.9);
            let len = rng.r(1.6, 3.6);
            addm(&mut b, Mesh::Cone, trs(v3(inner.x, hgt * 0.75, inner.y), Quat::from_rotation_x(PI) * Quat::from_rotation_z(rng.r(-0.2, 0.2)), v3(0.5, len, 0.5)), [0.5, 0.45, 0.42], 0.0, M_ROCK);
        }
        b.alpha[Mesh::Disc as usize].push(Instance { model: ts(v3(p.x, 0.05, p.y), v3(13.0, 1.0, 13.0)).to_cols_array_2d(), color: [0.02, 0.04, 0.08, 0.55], params: [0.0, 0.0, 0.0, 2.0] });
        for k in 0..5 {
            let a = k as f32 * 1.3 + 0.4;
            let q = p + Vec2::new(a.cos(), a.sin()) * 5.2;
            addm(&mut b, Mesh::Gem, trs(v3(q.x, 0.5, q.y), Quat::from_rotation_z(0.3), v3(0.5, 1.3, 0.5)), [1.0, 0.8, 0.4], 1.2, M_ICE);
        }
        light(&mut b, v3(p.x, 3.0, p.y), 12.0, [1.0, 0.75, 0.4], 0.8);
        torii(&mut b, v3(p.x, 0.0, p.y + 8.6), 0.0, 1.25);
    }
    b
}

/// Touffe d'herbes hautes givrées : des lames claires assez hautes pour cacher un personnage.
fn brush_patch(b: &mut Batch, br: &shared::map::Brush, seed: u32) {
    let d = br.b - br.a;
    let len = d.length();
    let dir = d.normalize_or_zero();
    let n = ((len + br.r * 2.0) * br.r * 9.0) as u32;
    add_a(b, Mesh::Disc, trs(v3((br.a.x + br.b.x) * 0.5, 0.16, (br.a.y + br.b.y) * 0.5), Quat::from_rotation_y(-d.y.atan2(d.x)), v3(len + br.r * 2.0, 1.0, br.r * 2.0)), [0.1, 0.3, 0.08, 0.5], 0.0);
    for i in 0..(n / 4).max(3) {
        let s0 = seed.wrapping_mul(977).wrapping_add(i * 13);
        let t = hashf(s0) * (len + br.r * 1.6) - br.r * 0.8;
        let o = (hashf(s0 + 1) - 0.5) * 1.7 * br.r;
        let c = br.a + dir * t + dir.perp() * o;
        let hgt = 1.15 + hashf(s0 + 2) * 0.7;
        let tint = 0.8 + hashf(s0 + 3) * 0.3;
        let rot = Quat::from_rotation_y(hashf(s0 + 4) * 6.0);
        add(b, Mesh::Tuft, trs(v3(c.x, 0.0, c.y), rot, v3(1.5, hgt, 1.5)), [0.42 * tint, 0.78 * tint, 0.26 * tint], 0.0);
    }
}

/// Rectangle couvert par le champ de proximité : (min x, min z, 1/largeur, 1/hauteur).
pub fn field_rect(map: &MapDef) -> [f32; 4] {
    let (min, size) = (map.min - Vec2::splat(4.0), map.max - map.min + Vec2::splat(8.0));
    [min.x, min.y, 1.0 / size.x, 1.0 / size.y]
}

fn seg_dist(a: Vec2, b: Vec2, p: Vec2) -> f32 {
    let ab = b - a;
    let t = ((p - a).dot(ab) / ab.length_squared().max(1e-6)).clamp(0.0, 1.0);
    (a + ab * t).distance(p)
}

fn smooth_noise(p: Vec2, seed: u32) -> f32 {
    let f = p.floor();
    let t = p - f;
    let u = t * t * (Vec2::splat(3.0) - 2.0 * t);
    let h = |dx: f32, dy: f32| hashf(((f.x + dx) as i32 as u32).wrapping_mul(73856093) ^ ((f.y + dy) as i32 as u32).wrapping_mul(19349663) ^ seed);
    let a = h(0.0, 0.0) + (h(1.0, 0.0) - h(0.0, 0.0)) * u.x;
    let b = h(0.0, 1.0) + (h(1.0, 1.0) - h(0.0, 1.0)) * u.x;
    a + (b - a) * u.y
}

/// Carte du terrain (RVBA) : R = proximité des murs (0 à 3 m), V = hauteur du sol, B = sol dallé.
/// Le sol ondule doucement, monte en talus vers les murs et se creuse dans le lit de la rivière.
pub fn build_field(map: &MapDef) -> Vec<u8> {
    let n = crate::gfx::FIELD_SIZE as usize;
    let r = field_rect(map);
    let (cw, ch) = (1.0 / r[2] / n as f32, 1.0 / r[3] / n as f32);
    let pos = |x: usize, y: usize| Vec2::new(r[0] + (x as f32 + 0.5) * cw, r[1] + (y as f32 + 0.5) * ch);
    let walk: Vec<bool> = (0..n * n).map(|i| map.walkable(pos(i % n, i / n), 0.0)).collect();
    // Transformée de distance en deux passes : distance au mur (dedans) et au sol praticable (dehors).
    let dt = |inside: bool| {
        let mut d = vec![f32::MAX; n * n];
        for i in 0..n * n {
            if walk[i] != inside {
                d[i] = 0.0;
            }
        }
        let diag = (cw * cw + ch * ch).sqrt();
        for y in 0..n {
            for x in 0..n {
                let i = y * n + x;
                let mut v = d[i];
                if x > 0 {
                    v = v.min(d[i - 1] + cw);
                }
                if y > 0 {
                    v = v.min(d[i - n] + ch);
                    if x > 0 {
                        v = v.min(d[i - n - 1] + diag);
                    }
                    if x + 1 < n {
                        v = v.min(d[i - n + 1] + diag);
                    }
                }
                d[i] = v;
            }
        }
        for y in (0..n).rev() {
            for x in (0..n).rev() {
                let i = y * n + x;
                let mut v = d[i];
                if x + 1 < n {
                    v = v.min(d[i + 1] + cw);
                }
                if y + 1 < n {
                    v = v.min(d[i + n] + ch);
                    if x + 1 < n {
                        v = v.min(d[i + n + 1] + diag);
                    }
                    if x > 0 {
                        v = v.min(d[i + n - 1] + diag);
                    }
                }
                d[i] = v;
            }
        }
        d
    };
    let (din, dout) = (dt(true), dt(false));
    let flat = map.id == 0;
    let mut out = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let p = pos(x, y);
            let lane = map.lanes.iter().flat_map(|l| l.windows(2)).map(|w| seg_dist(w[0], w[1], p)).fold(f32::MAX, f32::min);
            let in_base = map.bases.iter().any(|&(c, rad)| c.distance(p) < rad - 1.0);
            let paved = if flat || in_base { 1.0 } else { (1.0 - ((lane - 4.2) / 1.2).clamp(0.0, 1.0)).max(0.0) };
            let mut hgt = 0.0;
            if !flat {
                let und = (smooth_noise(p / 9.0, 11) - 0.5) * 0.3 + (smooth_noise(p / 3.7, 23) - 0.5) * 0.09;
                if walk[i] {
                    let edge = (1.0 - din[i] / 1.7).clamp(0.0, 1.0);
                    hgt = 0.32 * edge * edge + und * (1.0 - paved * 0.65) * if in_base { 0.0 } else { 1.0 } * (din[i] / 1.5).clamp(0.0, 1.0);
                    for &(a, b, rad) in &map.river {
                        let k = (1.0 - seg_dist(a, b, p) / rad).clamp(0.0, 1.0);
                        hgt -= 0.5 * k * k * (3.0 - 2.0 * k) * (1.0 - paved);
                    }
                } else {
                    hgt = 0.32 + dout[i].min(3.6) * 0.42 + und * 0.8;
                }
            }
            out[i * 4] = ((din[i].min(3.0) / 3.0) * 255.0) as u8;
            out[i * 4 + 1] = ((hgt / 4.0 + 0.25).clamp(0.0, 1.0) * 255.0).round() as u8;
            out[i * 4 + 2] = (paved * 255.0) as u8;
            out[i * 4 + 3] = 255;
        }
    }
    out
}

pub fn build_static(map: &MapDef) -> Batch {
    let mut b = if map.id == 0 { build_duel() } else { build_map(map) };
    // Socle de pierre sous chaque structure
    for s in &map.structs {
        let r = u_radius(s.kind) + 1.3;
        addm(&mut b, Mesh::Cyl, ts(v3(s.pos.x, 0.05, s.pos.y), v3(r * 2.0 + 0.7, 0.1, r * 2.0 + 0.7)), [0.6, 0.55, 0.5], 0.0, M_PAVED);
        addm(&mut b, Mesh::Cyl, ts(v3(s.pos.x, 0.09, s.pos.y), v3(r * 2.0, 0.18, r * 2.0)), [1.0, 0.96, 0.88], 0.0, M_PAVED);
    }
    for (i, br) in map.brush.iter().enumerate() {
        brush_patch(&mut b, br, i as u32 + 1);
    }
    b
}

fn monster(b: &mut Batch, u: &UnitV, mk: MonsterKind, time: f32) {
    let p = u.pos;
    let sw = u.s.swing;
    let moving = u.has(F_MOVING);
    let walk = (u.walk * 10.0).sin();
    let glowc = [1.0, 0.8, 0.35];
    let root = Mat4::from_translation(v3(p.x, 0.0, p.y)) * Mat4::from_rotation_y(-u.facing);
    let mut r = Rig { b, root, flash: (u.flash / 0.15).clamp(0.0, 1.0) * 0.7 };
    // Yōkai sculptés : la variété du camp choisit la créature.
    let (ymesh, scale) = match (mk, u.s.def) {
        (MonsterKind::Small, 1) => (Mesh::Tanuki, 1.0),
        (MonsterKind::Small, 2) => (Mesh::LanterneFantome, 1.0),
        (MonsterKind::Small, _) => (Mesh::Kitsune, 1.0),
        (MonsterKind::Big, 1) => (Mesh::Kappa, 1.15),
        (MonsterKind::Big, _) => (Mesh::Oni, 1.0),
        (MonsterKind::Epic, 1) => (Mesh::Dragon, 1.0),
        (MonsterKind::Epic, 2) => (Mesh::Raijin, 2.0),
        (MonsterKind::Epic, _) => (Mesh::Tengu, 1.9),
    };
    if crate::mesh::has(ymesh) {
        let floaty = ymesh == Mesh::LanterneFantome || mk == MonsterKind::Epic;
        let bob = if floaty { (time * 2.2 + p.x).sin() * 0.1 * scale } else if moving { walk.abs() * 0.1 } else { (time * 2.0 + p.y).sin() * 0.015 };
        let lunge = Mat4::from_translation(v3(sw * 0.35 * scale, bob, 0.0)) * Mat4::from_rotation_z(-sw * 0.18) * Mat4::from_scale(Vec3::splat(scale));
        let em = if ymesh == Mesh::LanterneFantome { 0.55 } else { 0.03 };
        r.at(lunge, ymesh, Vec3::ZERO, Vec3::ONE, WHITE, em, 0.0);
        match ymesh {
            Mesh::Kitsune => {
                // Feux follets au bout des queues
                for z in [-0.42f32, 0.0, 0.42] {
                    let q = r.world(v3(-1.04, 1.16 + bob + (time * 4.0 + z).sin() * 0.04, z));
                    add(r.b, Mesh::Sphere, ts(q, Vec3::splat(0.14)), [0.5, 0.9, 1.0], 2.6);
                    add_g(r.b, Mesh::Sphere, ts(q, Vec3::splat(0.6)), [0.4, 0.8, 1.0], 0.45);
                }
            }
            Mesh::LanterneFantome => {
                let q = r.world(v3(0.0, 1.0 + bob, 0.0));
                add_g(r.b, Mesh::Sphere, ts(q, Vec3::splat(1.5)), [1.0, 0.65, 0.25], 0.4);
                light(r.b, q, 4.5, [1.0, 0.7, 0.3], 1.2);
            }
            Mesh::Tengu => {
                let c = r.world(v3(0.0, 2.2, 0.0));
                ground(r.b, Mesh::Ring, p, 4.6 + (time * 2.0).sin() * 0.15, 0.07, [1.0, 0.35, 0.25, 0.85], 1.0);
                // Tourbillon de plumes
                for k in 0..8 {
                    let a = time * 1.6 + k as f32 * TAU / 8.0;
                    let q = v3(p.x + a.cos() * 2.6, 1.0 + (a * 1.3).sin() * 0.8 + k as f32 * 0.35, p.y + a.sin() * 2.6);
                    add(r.b, Mesh::Cube, trs(q, Quat::from_rotation_y(-a) * Quat::from_rotation_x(a * 2.0), v3(0.36, 0.03, 0.12)), [0.12, 0.1, 0.14], 0.0);
                }
                light(r.b, c, 10.0, [1.0, 0.5, 0.3], 1.0);
            }
            Mesh::Dragon => {
                // Perle lumineuse et anneau d'eau
                let c = v3(p.x, 3.9 + (time * 1.6).sin() * 0.2, p.y);
                add(r.b, Mesh::Sphere, ts(c, Vec3::splat(0.6)), [0.6, 1.0, 0.95], 2.6);
                add_g(r.b, Mesh::Sphere, ts(c, Vec3::splat(2.4)), [0.4, 0.95, 0.9], 0.4);
                ground(r.b, Mesh::Ring, p, 5.6 + (time * 2.0).sin() * 0.2, 0.07, [0.3, 0.95, 0.9, 0.85], 1.0);
                ground(r.b, Mesh::Disc, p, 5.4, 0.06, [0.2, 0.8, 0.85, 0.22], 0.5);
                light(r.b, c, 11.0, [0.4, 0.95, 0.9], 1.3);
            }
            Mesh::Raijin => {
                let c = r.world(v3(0.0, 3.4, 0.0));
                ground(r.b, Mesh::Ring, p, 5.4 + (time * 3.0).sin() * 0.2, 0.07, [1.0, 0.95, 0.4, 0.9], 1.2);
                // Éclairs qui crépitent autour des tambours
                for k in 0..6u32 {
                    let seed = (time * 9.0) as u32 * 7 + k;
                    if hashf(seed) < 0.55 {
                        let a = hashf(seed + 3) * TAU;
                        let from = c + v3(a.cos() * 2.4, hashf(seed + 5) * 2.0 - 0.6, a.sin() * 2.4);
                        let to = from + v3(hashf(seed + 9) - 0.5, -(1.2 + hashf(seed + 11) * 2.2), hashf(seed + 13) - 0.5) * 1.6;
                        beam(r.b, from, to, 0.09, [1.0, 0.97, 0.6], 0.95);
                    }
                }
                let flick = 0.8 + 0.6 * hashf((time * 12.0) as u32);
                add_g(r.b, Mesh::Sphere, ts(c, Vec3::splat(5.5)), [1.0, 0.95, 0.5], 0.14 * flick);
                light(r.b, c, 13.0, [1.0, 0.95, 0.55], 1.4 * flick);
            }
            _ => {}
        }
    } else {
    match mk {
        MonsterKind::Small => {
            // Loup des glaces
            let fur = [0.98, 0.56, 0.2];
            let bob = if moving { walk.abs() * 0.05 } else { (time * 2.0 + p.x).sin() * 0.01 };
            r.p(Mesh::Cube, v3(0.0, 0.5 + bob, 0.0), v3(0.95, 0.42, 0.42), fur, 0.0);
            r.p(Mesh::Cube, v3(0.35, 0.62 + bob, 0.0), v3(0.4, 0.5, 0.5), mixc(fur, WHITE, 0.4), 0.0);
            let head = Mat4::from_translation(v3(0.6 + sw * 0.25, 0.72 + bob, 0.0));
            r.at(head, Mesh::Cube, Vec3::ZERO, v3(0.36, 0.32, 0.34), fur, 0.0, 0.0);
            r.at(head, Mesh::Cube, v3(0.24, -0.05, 0.0), v3(0.22, 0.16, 0.2), [0.5, 0.56, 0.68], 0.0, 0.0);
            for s in [-1.0f32, 1.0] {
                r.at(head, Mesh::Cone, v3(-0.05, 0.25, s * 0.12), v3(0.1, 0.22, 0.1), fur, 0.0, 0.0);
                r.at(head, Mesh::Sphere, v3(0.17, 0.05, s * 0.11), Vec3::splat(0.07), glowc, 3.0, 0.0);
                for (x, ph) in [(0.3f32, 1.0f32), (-0.32, -1.0)] {
                    let l = if moving { walk * 0.14 * ph * s } else { 0.0 };
                    r.p(Mesh::Cube, v3(x + l, 0.16, s * 0.16), v3(0.12, 0.34, 0.12), [0.55, 0.62, 0.75], 0.0);
                }
            }
            let tail = Mat4::from_translation(v3(-0.48, 0.6 + bob, 0.0)) * Mat4::from_rotation_z(0.9 + (time * 5.0).sin() * 0.2);
            r.at(tail, Mesh::Cone, v3(0.0, 0.2, 0.0), v3(0.16, 0.5, 0.16), mixc(fur, WHITE, 0.5), 0.0, 0.0);
        }
        MonsterKind::Big | MonsterKind::Epic => {
            // Golem de givre (le Colosse est sa version géante)
            let epic = mk == MonsterKind::Epic;
            let k = if epic { 2.1 } else { 1.0 };
            let rock = if epic { [0.6, 0.55, 0.5] } else { [0.7, 0.64, 0.58] };
            let bob = (time * 1.6 + p.y).sin() * 0.03 + if moving { walk.abs() * 0.06 } else { 0.0 };
            let s = |x: f32, y: f32, z: f32| v3(x * k, y * k, z * k);
            for sd in [-1.0f32, 1.0] {
                let l = if moving { walk * 0.2 * sd } else { 0.0 };
                r.pm(Mesh::Cube, s(l, 0.3, sd * 0.3), s(0.4, 0.6, 0.4), rock, 0.0, M_CLIFF);
            }
            r.pm(Mesh::Rock3, s(0.0, 1.0 + bob, 0.0), s(1.4, 1.3, 1.45), mixc(rock, WHITE, 0.25), 0.0, M_ROCK);
            r.pm(Mesh::Sphere, s(0.5, 1.0 + bob, 0.0), s(0.3, 0.42, 0.42), glowc, 1.6 + (time * 3.0).sin() * 0.4, M_ICE);
            r.pm(Mesh::Cube, s(0.25, 1.62 + bob, 0.0), s(0.5, 0.42, 0.55), mixc(rock, WHITE, 0.15), 0.0, M_CLIFF);
            for sd in [-1.0f32, 1.0] {
                r.p(Mesh::Sphere, s(0.5, 1.68 + bob, sd * 0.13), Vec3::splat(0.09 * k), glowc, 3.0);
                r.pm(Mesh::Rock1, s(0.0, 1.45 + bob, sd * 0.72), s(0.78, 0.75, 0.78), mixc(rock, WHITE, 0.25), 0.0, M_ROCK);
                let arm = Mat4::from_translation(s(0.0, 1.4 + bob, sd * 0.78)) * Mat4::from_rotation_z(0.25 - if sd > 0.0 { sw * 2.0 } else { 0.0 });
                r.at(arm, Mesh::Cube, s(0.05, -0.55, 0.0), s(0.34, 0.9, 0.36), rock, 0.0, M_CLIFF);
                r.at(arm, Mesh::Sphere, s(0.08, -1.05, 0.0), s(0.5, 0.46, 0.5), mixc(rock, DARK, 0.2), 0.0, M_CLIFF);
                let n = if epic { 4 } else { 2 };
                for q in 0..n {
                    let a = sd * (0.25 + q as f32 * 0.3);
                    let sp = Mat4::from_translation(s(-0.25 - q as f32 * 0.08, 1.75 + bob, a)) * Mat4::from_rotation_z(0.5) * Mat4::from_rotation_x(a * 0.8);
                    r.at(sp, Mesh::Cone, s(0.0, 0.3, 0.0), s(0.2, 0.75 + q as f32 * 0.08, 0.2), [0.3, 0.6, 0.2], 0.0, 0.0);
                }
                if epic {
                    let horn = Mat4::from_translation(s(0.25, 1.9 + bob, sd * 0.22)) * Mat4::from_rotation_x(sd * 0.7);
                    r.at(horn, Mesh::Cone, s(0.0, 0.3, 0.0), s(0.14, 0.6, 0.14), [0.92, 0.9, 0.8], 0.0, 0.0);
                }
            }
            let core = r.world(s(0.5, 1.0, 0.0));
            if epic {
                ground(r.b, Mesh::Ring, p, 4.4 + (time * 2.0).sin() * 0.15, 0.07, [glowc[0], glowc[1], glowc[2], 0.8], 1.0);
                add_g(r.b, Mesh::Sphere, ts(core, Vec3::splat(4.5)), glowc, 0.2);
                light(r.b, core, 10.0, glowc, 1.2);
            } else {
                add_g(r.b, Mesh::Sphere, ts(core, Vec3::splat(1.4)), glowc, 0.25);
            }
        }
    }
    }
    if u.has(F_STUN) {
        add(r.b, Mesh::Sphere, ts(v3(p.x, bar_height(u.s.kind) - 0.4, p.y), Vec3::splat(0.22)), [1.0, 0.9, 0.2], 2.0);
    }
    if u.has(F_SLOW) {
        ground(r.b, Mesh::Disc, p, u_radius(u.s.kind) * 2.6, 0.065, [0.3, 0.6, 1.0, 0.3], 0.4);
    }
}

/// Balise de vision : petite lanterne de guet aux couleurs de l'équipe, qui clignote avant de s'éteindre.
fn ward(b: &mut Batch, w: &WardSnap, time: f32) {
    let col = team_col(w.team);
    let blink = if w.left < 10.0 { 0.5 + 0.5 * (time * 9.0).sin() } else { 1.0 };
    let bob = (time * 2.0 + w.x).sin() * 0.05;
    if crate::mesh::sculpted() {
        add(b, Mesh::Lanterne, Mat4::from_translation(v3(w.x, 0.0, w.z)) * Mat4::from_rotation_y(w.x) * Mat4::from_scale(Vec3::splat(0.55)), WHITE, 0.0);
    } else {
        addm(b, Mesh::Cyl, ts(v3(w.x, 0.5, w.z), v3(0.22, 1.0, 0.22)), [0.7, 0.66, 0.6], 0.0, 0.0);
    }
    add(b, Mesh::Sphere, ts(v3(w.x, 1.25 + bob, w.z), Vec3::splat(0.3)), col, 2.2 * blink);
    add_g(b, Mesh::Sphere, ts(v3(w.x, 1.25 + bob, w.z), Vec3::splat(1.3)), col, 0.3 * blink);
    add_a(b, Mesh::Disc, ts(v3(w.x, 0.12, w.z), v3(0.9, 1.0, 0.9)), [col[0], col[1], col[2], 0.3], 0.5);
    light(b, v3(w.x, 1.4, w.z), 5.0, col, 0.8 * blink);
}

fn altar(b: &mut Batch, a: &AltarSnap, time: f32) {
    let col = if a.owner < 2 { team_col(a.owner) } else { [0.8, 0.85, 1.0] };
    let c = v3(a.x, 2.2 + (time * 1.5).sin() * 0.15, a.z);
    addm(b, Mesh::Gem, trs(c, Quat::from_rotation_y(time), v3(1.25, 2.3, 1.25)), col, if a.owner < 2 { 1.6 } else { 0.7 }, M_ICE);
    add_g(b, Mesh::Sphere, ts(c, Vec3::splat(3.0)), col, 0.25);
    add_g(b, Mesh::Cyl, ts(c + v3(0.0, 6.0, 0.0), v3(0.5, 12.0, 0.5)), col, if a.owner < 2 { 0.2 } else { 0.06 });
    light(b, c, 9.0, col, if a.owner < 2 { 1.2 } else { 0.5 });
    // Anneau de capture
    if a.progress.abs() > 0.01 {
        let pc = team_col(if a.progress < 0.0 { 0 } else { 1 });
        let d = 7.2 * a.progress.abs();
        add_a(b, Mesh::Disc, ts(v3(a.x, 0.4, a.z), v3(d, 1.0, d)), [pc[0], pc[1], pc[2], 0.45], 0.8);
    }
    let ring = if a.lock > 0.0 { 0.4 } else { 0.9 };
    add_g(b, Mesh::Ring, ts(v3(a.x, 0.42, a.z), Vec3::splat(7.2)), col, ring);
}
