//! Textures générées : dalles, neige et roche, avec relief (cartes de normales) et mipmaps.
//! Toutes les textures sont répétables sans raccord visible.

pub const TEX_SIZE: usize = 512;
pub const TEX_LAYERS: usize = 3;
pub const TEX_NAMES: [&str; TEX_LAYERS] = ["dalles", "herbe", "roche"];

pub struct Texture {
    /// RVB = teinte (128 = neutre), A = hauteur.
    pub albedo: Vec<u8>,
    /// Normale en espace tangent (X, Y, Z dans RVB).
    pub normal: Vec<u8>,
}

fn hash(x: i32, y: i32, seed: u32) -> f32 {
    let mut h = (x as u32).wrapping_mul(374761393) ^ (y as u32).wrapping_mul(668265263) ^ seed.wrapping_mul(0x9E3779B1);
    h = (h ^ (h >> 13)).wrapping_mul(1274126177);
    h ^= h >> 16;
    (h & 0xFFFFFF) as f32 / 16_777_216.0
}

/// Bruit de valeur périodique (période `per` cellules), entre 0 et 1.
fn vnoise(x: f32, y: f32, per: i32, seed: u32) -> f32 {
    let (fx, fy) = (x.floor(), y.floor());
    let (ix, iy) = (fx as i32, fy as i32);
    let (tx, ty) = (x - fx, y - fy);
    let s = |v: f32| v * v * (3.0 - 2.0 * v);
    let (u, v) = (s(tx), s(ty));
    let c = |dx: i32, dy: i32| hash((ix + dx).rem_euclid(per), (iy + dy).rem_euclid(per), seed);
    let a = c(0, 0) + (c(1, 0) - c(0, 0)) * u;
    let b = c(0, 1) + (c(1, 1) - c(0, 1)) * u;
    a + (b - a) * v
}

/// Bruit fractal périodique : `u`, `v` entre 0 et 1.
fn fbm(u: f32, v: f32, base: i32, octaves: u32, seed: u32) -> f32 {
    let (mut sum, mut amp, mut norm, mut per) = (0.0, 0.5, 0.0, base);
    for o in 0..octaves {
        sum += amp * vnoise(u * per as f32, v * per as f32, per, seed + o * 31);
        norm += amp;
        amp *= 0.5;
        per *= 2;
    }
    sum / norm
}

/// Cellules de Voronoï périodiques : (distance au bord, valeur aléatoire de la cellule).
fn voronoi(u: f32, v: f32, cells: i32, seed: u32) -> (f32, f32) {
    let (x, y) = (u * cells as f32, v * cells as f32);
    let (ix, iy) = (x.floor() as i32, y.floor() as i32);
    let (mut f1, mut f2, mut id) = (f32::MAX, f32::MAX, 0.0);
    for dy in -1..=1 {
        for dx in -1..=1 {
            let (cx, cy) = (ix + dx, iy + dy);
            let (wx, wy) = (cx.rem_euclid(cells), cy.rem_euclid(cells));
            let px = cx as f32 + 0.15 + 0.7 * hash(wx, wy, seed);
            let py = cy as f32 + 0.15 + 0.7 * hash(wx, wy, seed + 1);
            let d = ((px - x).powi(2) + (py - y).powi(2)).sqrt();
            if d < f1 {
                f2 = f1;
                f1 = d;
                id = hash(wx, wy, seed + 2);
            } else if d < f2 {
                f2 = d;
            }
        }
    }
    (f2 - f1, id)
}

fn smoothstep(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Construit une texture à partir d'une fonction (u, v) -> (teinte, hauteur).
fn make(f: impl Fn(f32, f32) -> (f32, f32), strength: f32) -> Texture {
    let n = TEX_SIZE;
    let mut tint = vec![0.0f32; n * n];
    let mut height = vec![0.0f32; n * n];
    for y in 0..n {
        for x in 0..n {
            let (t, h) = f((x as f32 + 0.5) / n as f32, (y as f32 + 0.5) / n as f32);
            tint[y * n + x] = t;
            height[y * n + x] = h;
        }
    }
    let mut albedo = vec![0u8; n * n * 4];
    let mut normal = vec![0u8; n * n * 4];
    for y in 0..n {
        for x in 0..n {
            let i = y * n + x;
            let hx = height[y * n + (x + 1) % n] - height[y * n + (x + n - 1) % n];
            let hy = height[((y + 1) % n) * n + x] - height[((y + n - 1) % n) * n + x];
            let (nx, ny, nz) = (-hx * strength, -hy * strength, 1.0);
            let l = (nx * nx + ny * ny + nz * nz).sqrt();
            let t = (tint[i] * 128.0).clamp(0.0, 255.0) as u8;
            albedo[i * 4..i * 4 + 4].copy_from_slice(&[t, t, t, (height[i] * 255.0).clamp(0.0, 255.0) as u8]);
            normal[i * 4..i * 4 + 4].copy_from_slice(&[((nx / l) * 127.0 + 128.0) as u8, ((ny / l) * 127.0 + 128.0) as u8, ((nz / l) * 127.0 + 128.0) as u8, 255]);
        }
    }
    Texture { albedo, normal }
}

/// Les trois textures du jeu : dalles irrégulières, neige, roche stratifiée.
pub fn build() -> Vec<Texture> {
    let flag = make(
        |u, v| {
            // Dalles irrégulières : cellules de Voronoï déformées, joints creusés, fissures fines.
            let wu = u + (fbm(u, v, 6, 3, 5) - 0.5) * 0.035;
            let wv = v + (fbm(u, v, 6, 3, 9) - 0.5) * 0.035;
            let (edge, id) = voronoi(wu, wv, 5, 11);
            let slab = smoothstep(0.03, 0.13, edge);
            let (crack, _) = voronoi(u + 0.31, v + 0.17, 9, 23);
            let cracked = if id > 0.55 { 1.0 - smoothstep(0.0, 0.025, crack) * 1.0 } else { 0.0 };
            let grain = fbm(u, v, 24, 4, 3);
            let wear = fbm(u, v, 5, 3, 41);
            let h = (slab * (0.72 + 0.2 * id) + grain * 0.12 - cracked * 0.25 * slab).clamp(0.0, 1.0);
            let tint = (0.74 + 0.5 * id) * (0.82 + 0.36 * grain) * (0.85 + 0.3 * wear) * (0.56 + 0.44 * slab) * (1.0 - cracked * 0.35);
            (tint, h)
        },
        34.0,
    );
    let snow = make(
        |u, v| {
            // Herbe stylisée : grandes taches douces et petits traits de brins
            let patch = fbm(u, v, 5, 4, 71);
            let blades = vnoise(u * 64.0, v * 64.0, 64, 77) * 0.6 + vnoise(u * 128.0, v * 128.0, 128, 79) * 0.4;
            let h = (patch * 0.6 + blades * 0.4).clamp(0.0, 1.0);
            (0.78 + 0.3 * patch + 0.16 * (blades - 0.5), h)
        },
        6.0,
    );
    let rock = make(
        |u, v| {
            // Roche : strates plissées et arêtes vives.
            let warp = fbm(u, v, 4, 4, 91) * 0.9;
            let strata = ((v * 9.0 + warp * 3.0) * std::f32::consts::TAU).sin() * 0.5 + 0.5;
            let ridged = 1.0 - (fbm(u, v, 6, 5, 97) * 2.0 - 1.0).abs();
            let (edge, id) = voronoi(u, v, 4, 59);
            let chip = smoothstep(0.0, 0.06, edge);
            let h = (ridged * 0.55 + strata * 0.2 + chip * 0.25).clamp(0.0, 1.0);
            let tint = (0.66 + 0.5 * ridged) * (0.85 + 0.25 * strata) * (0.8 + 0.3 * id) * (0.6 + 0.4 * chip);
            (tint, h)
        },
        22.0,
    );
    vec![flag, snow, rock]
}

/// Chaîne de mipmaps par moyenne 2x2 ; chaque niveau est (taille, pixels RVBA).
pub fn mips(base: &[u8]) -> Vec<(usize, Vec<u8>)> {
    let mut out = vec![(TEX_SIZE, base.to_vec())];
    let mut size = TEX_SIZE;
    while size > 1 {
        let half = size / 2;
        let prev = &out.last().unwrap().1;
        let mut next = vec![0u8; half * half * 4];
        for y in 0..half {
            for x in 0..half {
                for c in 0..4 {
                    let s = |dx: usize, dy: usize| prev[((y * 2 + dy) * size + x * 2 + dx) * 4 + c] as u32;
                    next[(y * half + x) * 4 + c] = ((s(0, 0) + s(1, 0) + s(0, 1) + s(1, 1) + 2) / 4) as u8;
                }
            }
        }
        out.push((half, next));
        size = half;
    }
    out
}

fn write_bmp(path: &std::path::Path, size: usize, rgba: &[u8], alpha_as_grey: bool) -> std::io::Result<()> {
    let row = (size * 3 + 3) / 4 * 4;
    let mut out = Vec::with_capacity(54 + row * size);
    out.extend_from_slice(b"BM");
    out.extend_from_slice(&((54 + row * size) as u32).to_le_bytes());
    out.extend_from_slice(&[0; 4]);
    out.extend_from_slice(&54u32.to_le_bytes());
    out.extend_from_slice(&40u32.to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&(size as i32).to_le_bytes());
    out.extend_from_slice(&1u16.to_le_bytes());
    out.extend_from_slice(&24u16.to_le_bytes());
    out.extend_from_slice(&[0; 24]);
    for y in (0..size).rev() {
        for x in 0..size {
            let p = &rgba[(y * size + x) * 4..(y * size + x) * 4 + 4];
            if alpha_as_grey {
                out.extend_from_slice(&[p[3], p[3], p[3]]);
            } else {
                out.extend_from_slice(&[p[2], p[1], p[0]]);
            }
        }
        out.extend(std::iter::repeat(0u8).take(row - size * 3));
    }
    std::fs::write(path, out)
}

/// Exporte les textures (teinte, hauteur, normales) en images BMP.
pub fn export(dir: &std::path::Path) -> std::io::Result<()> {
    std::fs::create_dir_all(dir)?;
    for (t, name) in build().iter().zip(TEX_NAMES) {
        write_bmp(&dir.join(format!("{}_teinte.bmp", name)), TEX_SIZE, &t.albedo, false)?;
        write_bmp(&dir.join(format!("{}_hauteur.bmp", name)), TEX_SIZE, &t.albedo, true)?;
        write_bmp(&dir.join(format!("{}_normales.bmp", name)), TEX_SIZE, &t.normal, false)?;
    }
    Ok(())
}
