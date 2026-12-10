//! Moteur de rendu wgpu (Vulkan en priorité, repli sur le backend natif).
//! Passes : ombres -> scène HDR (MSAA) -> bloom -> composition -> interface.
use crate::mesh::{self, Vertex, MESH_COUNT};
use crate::texgen;
use bytemuck::{Pod, Zeroable};
use glam::{Mat4, Vec3};
use std::sync::Arc;
use wgpu::util::DeviceExt;
use winit::window::Window;

pub const MAX_LIGHTS: usize = 24;
pub const MAX_VISION: usize = 32;
const SHADOW_SIZE: u32 = 2048;
pub const FIELD_SIZE: u32 = 512;

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct Instance {
    pub model: [[f32; 4]; 4],
    pub color: [f32; 4],
    /// x = émissif, y = brillance, z = matériau
    pub params: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
struct Globals {
    view_proj: [[f32; 4]; 4],
    light_vp: [[f32; 4]; 4],
    cam_pos: [f32; 4],
    light_dir: [f32; 4],
    misc: [f32; 4],
    lpos: [[f32; 4]; MAX_LIGHTS],
    lcol: [[f32; 4]; MAX_LIGHTS],
    vis: [[f32; 4]; MAX_VISION],
    field: [f32; 4],
}

#[repr(C)]
#[derive(Clone, Copy, Pod, Zeroable)]
pub struct UiVertex {
    pub pos: [f32; 2],
    pub uv: [f32; 2],
    pub color: [f32; 4],
    /// Couleur secondaire (bordure).
    pub color2: [f32; 4],
    /// Position par rapport au centre de la forme, puis demi-largeur et demi-hauteur.
    pub local: [f32; 4],
    /// Mode, rayon des coins, épaisseur de bordure, paramètre.
    pub prm: [f32; 4],
}

#[derive(Clone, Copy)]
pub struct Light {
    pub pos: Vec3,
    pub radius: f32,
    pub color: [f32; 3],
    pub intensity: f32,
}

/// Instances regroupées par maillage : opaques, transparentes, puis additives (halos).
#[derive(Clone)]
pub struct Batch {
    pub opaque: [Vec<Instance>; MESH_COUNT],
    pub alpha: [Vec<Instance>; MESH_COUNT],
    pub glow: [Vec<Instance>; MESH_COUNT],
    pub lights: Vec<Light>,
    /// Sources de vision alliées (x, z, rayon) pour le brouillard de guerre.
    pub vision: Vec<[f32; 3]>,
}

impl Default for Batch {
    fn default() -> Batch {
        Batch {
            opaque: std::array::from_fn(|_| Vec::new()),
            alpha: std::array::from_fn(|_| Vec::new()),
            glow: std::array::from_fn(|_| Vec::new()),
            lights: Vec::new(),
            vision: Vec::new(),
        }
    }
}

pub struct FrameParams {
    pub view_proj: Mat4,
    pub eye: Vec3,
    pub target: Vec3,
    pub time: f32,
    /// Carte du pont (lanternes et allée runique calculées dans le shader).
    pub duel: bool,
    /// Rectangle de la carte pour le champ de proximité des murs : (min x, min z, 1/largeur, 1/hauteur).
    pub field: [f32; 4],
    pub shadows: bool,
    pub bloom: bool,
    pub outlines: bool,
}

const GLOBALS_WGSL: &str = r#"
struct Globals {
    view_proj: mat4x4<f32>,
    light_vp: mat4x4<f32>,
    cam_pos: vec4<f32>,
    light_dir: vec4<f32>,
    misc: vec4<f32>,
    lpos: array<vec4<f32>, 24>,
    lcol: array<vec4<f32>, 24>,
    vis: array<vec4<f32>, 32>,
    field: vec4<f32>,
};
@group(0) @binding(0) var<uniform> g: Globals;
// Carte du terrain : R = proximité des murs, V = hauteur du sol, B = sol dallé.
@group(0) @binding(6) var field_tex: texture_2d<f32>;
@group(0) @binding(7) var field_s: sampler;

fn ground_h(xz: vec2<f32>) -> f32 {
    if (g.field.z <= 0.0) {
        return 0.0;
    }
    let uv = (xz - g.field.xy) * g.field.zw;
    return (textureSampleLevel(field_tex, field_s, uv, 0.0).g - 0.25) * 4.0;
}

// Pose un point sur le terrain : mode 1 = hauteur à l'origine de l'objet, mode 2 = hauteur sous chaque sommet.
fn settle(wp: vec3<f32>, origin: vec2<f32>, mode: f32) -> vec3<f32> {
    var p = wp;
    if (mode > 1.5) {
        p.y = p.y + ground_h(p.xz);
    } else if (mode > 0.5) {
        p.y = p.y + ground_h(origin);
    }
    return p;
}
"#;

const SHADOW_WGSL: &str = r#"
@vertex
fn vs(
    @location(0) pos: vec3<f32>,
    @location(2) m0: vec4<f32>,
    @location(3) m1: vec4<f32>,
    @location(4) m2: vec4<f32>,
    @location(5) m3: vec4<f32>,
    @location(7) params: vec4<f32>,
) -> @builtin(position) vec4<f32> {
    let m = mat4x4<f32>(m0, m1, m2, m3);
    let wp = m * vec4<f32>(pos, 1.0);
    return g.light_vp * vec4<f32>(settle(wp.xyz, m3.xz, params.w), 1.0);
}
"#;

const SCENE_WGSL: &str = r#"
@group(0) @binding(1) var shadow_tex: texture_depth_2d;
@group(0) @binding(2) var shadow_samp: sampler_comparison;
// Textures générées : 0 = dalles, 1 = neige, 2 = roche (teinte + hauteur, et normales).
@group(0) @binding(3) var tex_a: texture_2d_array<f32>;
@group(0) @binding(4) var tex_n: texture_2d_array<f32>;
@group(0) @binding(5) var tex_s: sampler;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) wpos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) color: vec4<f32>,
    @location(3) params: vec4<f32>,
};

@vertex
fn vs(
    @location(0) pos: vec3<f32>,
    @location(1) normal: vec3<f32>,
    @location(2) m0: vec4<f32>,
    @location(3) m1: vec4<f32>,
    @location(4) m2: vec4<f32>,
    @location(5) m3: vec4<f32>,
    @location(6) color: vec4<f32>,
    @location(7) params: vec4<f32>,
    @location(8) vcol: vec3<f32>,
) -> VOut {
    var out: VOut;
    let m = mat4x4<f32>(m0, m1, m2, m3);
    let wp0 = m * vec4<f32>(pos, 1.0);
    let wp = vec4<f32>(settle(wp0.xyz, m3.xz, params.w), 1.0);
    out.clip = g.view_proj * wp;
    out.wpos = wp.xyz;
    let n = m0.xyz * (normal.x / max(dot(m0.xyz, m0.xyz), 1e-8))
          + m1.xyz * (normal.y / max(dot(m1.xyz, m1.xyz), 1e-8))
          + m2.xyz * (normal.z / max(dot(m2.xyz, m2.xyz), 1e-8));
    out.normal = normalize(n);
    out.color = vec4<f32>(color.rgb * vcol, color.a);
    out.params = params;
    return out;
}

fn hash2(p: vec2<f32>) -> f32 {
    return fract(sin(dot(p, vec2<f32>(127.1, 311.7))) * 43758.5453);
}

fn vnoise(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    let a = hash2(i);
    let b = hash2(i + vec2<f32>(1.0, 0.0));
    let c = hash2(i + vec2<f32>(0.0, 1.0));
    let d = hash2(i + vec2<f32>(1.0, 1.0));
    return mix(mix(a, b, u.x), mix(c, d, u.x), u.y);
}

fn fbm(p: vec2<f32>) -> f32 {
    return (0.5 * vnoise(p) + 0.25 * vnoise(p * 2.03 + vec2<f32>(7.1, 3.3)) + 0.125 * vnoise(p * 4.01 + vec2<f32>(1.7, 9.2))) / 0.875;
}

fn shadow(wp: vec3<f32>, n: vec3<f32>) -> f32 {
    if (g.light_dir.w > 0.5) {
        return 1.0;
    }
    let p = g.light_vp * vec4<f32>(wp + n * 0.07, 1.0);
    let uv = vec2<f32>(p.x * 0.5 + 0.5, 0.5 - p.y * 0.5);
    if (uv.x < 0.0 || uv.x > 1.0 || uv.y < 0.0 || uv.y > 1.0 || p.z > 1.0) {
        return 1.0;
    }
    var s = 0.0;
    let t = 1.3 / 2048.0;
    for (var i = -1; i <= 1; i = i + 1) {
        for (var j = -1; j <= 1; j = j + 1) {
            s = s + textureSampleCompareLevel(shadow_tex, shadow_samp, uv + vec2<f32>(f32(i), f32(j)) * t, p.z - 0.0012);
        }
    }
    return s / 9.0;
}

struct TP {
    c: vec4<f32>,
    n: vec3<f32>,
};

// Projection triplanaire d'une texture sur une surface quelconque (rochers, falaises).
fn triplanar(p: vec3<f32>, n: vec3<f32>, layer: i32, s: f32, dx: vec3<f32>, dy: vec3<f32>) -> TP {
    var w = pow(abs(n), vec3<f32>(4.0));
    w = w / (w.x + w.y + w.z);
    let cx = textureSampleGrad(tex_a, tex_s, p.zy * s, layer, dx.zy * s, dy.zy * s);
    let cy = textureSampleGrad(tex_a, tex_s, p.xz * s, layer, dx.xz * s, dy.xz * s);
    let cz = textureSampleGrad(tex_a, tex_s, p.xy * s, layer, dx.xy * s, dy.xy * s);
    let nx = textureSampleGrad(tex_n, tex_s, p.zy * s, layer, dx.zy * s, dy.zy * s).xyz * 2.0 - 1.0;
    let ny = textureSampleGrad(tex_n, tex_s, p.xz * s, layer, dx.xz * s, dy.xz * s).xyz * 2.0 - 1.0;
    let nz = textureSampleGrad(tex_n, tex_s, p.xy * s, layer, dx.xy * s, dy.xy * s).xyz * 2.0 - 1.0;
    var out: TP;
    out.c = cx * w.x + cy * w.y + cz * w.z;
    let pert = w.x * vec3<f32>(0.0, nx.y, nx.x) + w.y * vec3<f32>(ny.x, 0.0, ny.y) + w.z * vec3<f32>(nz.x, nz.y, 0.0);
    out.n = normalize(n + pert * 0.9);
    return out;
}

// Brouillard de guerre : 1 = zone vue par l'équipe, 0 = zone hors de vue.
fn seen(p: vec3<f32>) -> f32 {
    let n = i32(g.misc.w);
    if (n == 0) {
        return 1.0;
    }
    var v = 0.0;
    for (var i = 0; i < n; i = i + 1) {
        let d = distance(p.xz, g.vis[i].xy);
        v = max(v, 1.0 - smoothstep(g.vis[i].z * 0.8, g.vis[i].z * 1.06, d));
    }
    return v;
}

// Lanternes du pont : positions régulières, calculées analytiquement.
fn lanterns(p: vec3<f32>, n: vec3<f32>, time: f32) -> vec3<f32> {
    var acc = vec3<f32>(0.0);
    if (g.misc.z < 0.5 || abs(p.x) > 48.0 || p.y < -6.0) {
        return acc;
    }
    let kx = round((p.x + 36.0) / 8.0);
    for (var d = -1; d <= 1; d = d + 1) {
        let k = kx + f32(d);
        if (k < 0.0 || k > 9.0) {
            continue;
        }
        for (var s = -1; s <= 1; s = s + 2) {
            let lp = vec3<f32>(-36.0 + 8.0 * k, 2.1, f32(s) * 6.9);
            let dv = lp - p;
            let dist = length(dv);
            let w = clamp(1.0 - dist / 9.5, 0.0, 1.0);
            let ndl = max(dot(n, dv / max(dist, 1e-3)), 0.0) * 0.75 + 0.25;
            let flick = 0.88 + 0.12 * sin(time * 9.0 + k * 3.7 + f32(s) * 1.3) * sin(time * 5.3 + k);
            acc = acc + vec3<f32>(1.0, 0.5, 0.16) * (w * w * ndl * flick * 1.7);
        }
    }
    return acc;
}

struct FOut {
    @location(0) color: vec4<f32>,
    // Profondeur et normale géométrique, pour tracer les contours à l'encre.
    @location(1) aux: vec4<f32>,
};

@fragment
fn fs(in: VOut) -> FOut {
    var out: FOut;
    var base = pow(max(in.color.rgb, vec3<f32>(0.0)), vec3<f32>(2.2));
    let ng = normalize(in.normal);
    var n = ng;
    let p = in.wpos;
    let time = g.misc.x;
    let duel = g.misc.z > 0.5;
    let mat = i32(in.params.z + 0.5);
    var shine = in.params.y;
    var spec_pow = 32.0;
    var emis = in.params.x;
    var emis_col = base;
    var alpha = in.color.a;
    let dpx = dpdx(in.wpos);
    let dpy = dpdy(in.wpos);
    let cam_dist = length(g.cam_pos.xyz - p);
    out.aux = vec4<f32>(cam_dist / 200.0, ng.x * 0.5 + 0.5, ng.z * 0.5 + 0.5, 1.0);
    var fd = 1.0;
    var pav = select(0.0, 1.0, mat == 9);
    if (g.field.z > 0.0) {
        let fuv = (p.xz - g.field.xy) * g.field.zw;
        if (fuv.x > 0.0 && fuv.x < 1.0 && fuv.y > 0.0 && fuv.y < 1.0) {
            let fl = textureSampleLevel(field_tex, field_s, fuv, 0.0);
            fd = fl.r;
            if (in.params.w > 1.5) {
                pav = fl.b;
                let e = 1.0 / 512.0;
                let hx = textureSampleLevel(field_tex, field_s, fuv + vec2<f32>(e, 0.0), 0.0).g - textureSampleLevel(field_tex, field_s, fuv - vec2<f32>(e, 0.0), 0.0).g;
                let hz = textureSampleLevel(field_tex, field_s, fuv + vec2<f32>(0.0, e), 0.0).g - textureSampleLevel(field_tex, field_s, fuv - vec2<f32>(0.0, e), 0.0).g;
                n = normalize(vec3<f32>(-hx * 4.0 * g.field.z / (2.0 * e), 1.0, -hz * 4.0 * g.field.w / (2.0 * e)));
            }
        }
    }

    if (mat == 1 || mat == 9) {
        if (n.y > 0.45) {
            if (duel) {
                // Tablier du pont : planches de bois posées en travers
                let bx = p.x / 1.15;
                let id = floor(bx);
                let f = fract(bx);
                let gap = smoothstep(0.0, 0.035, min(f, 1.0 - f));
                let off = hash2(vec2<f32>(id, 7.0)) * 5.0;
                let seam = smoothstep(0.0, 0.012, abs(fract((p.z + off) / 5.5) - 0.5));
                let grain = vnoise(vec2<f32>(p.x * 1.6, p.z * 13.0) + vec2<f32>(id * 3.1, 0.0));
                base = base * vec3<f32>(0.6, 0.36, 0.2) * (0.78 + 0.34 * hash2(vec2<f32>(id, 1.0))) * (0.84 + 0.3 * grain);
                base = mix(base * 0.3, base, gap * seam);
                shine = 0.12;
            } else {
                // Herbe, avec un chemin de dalles claires sur les voies
                let uv = p.xz / 7.0;
                let ta = textureSampleGrad(tex_a, tex_s, uv, 0, dpx.xz / 7.0, dpy.xz / 7.0);
                let tn = textureSampleGrad(tex_n, tex_s, uv, 0, dpx.xz / 7.0, dpy.xz / 7.0).xyz * 2.0 - 1.0;
                let guv = p.xz / 5.0;
                let ga = textureSampleGrad(tex_a, tex_s, guv, 1, dpx.xz / 5.0, dpy.xz / 5.0);
                let gn = textureSampleGrad(tex_n, tex_s, guv, 1, dpx.xz / 5.0, dpy.xz / 5.0).xyz * 2.0 - 1.0;
                let stone = ta.rgb * 2.0 * vec3<f32>(0.72, 0.62, 0.47);
                let macro_v = vnoise(p.xz * 0.11);
                var grass = ga.rgb * 2.0 * mix(vec3<f32>(0.24, 0.56, 0.16), vec3<f32>(0.5, 0.72, 0.2), macro_v);
                grass = grass * mix(0.7, 1.0, smoothstep(0.0, 0.5, fd));
                let m = smoothstep(0.35, 0.65, pav + (ta.a - 0.5) * 0.4);
                base = base * mix(grass, stone, m);
                n = normalize(n + mix(vec3<f32>(gn.x * 0.5, 0.0, gn.y * 0.5), vec3<f32>(tn.x * 1.2, 0.0, tn.y * 1.2), m));
                // Pétales tombés et petites fleurs
                let cell = floor(p.xz * 6.5);
                let rnd = hash2(cell);
                let dot_d = length(fract(p.xz * 6.5) - vec2<f32>(0.5));
                let petal = step(0.965, rnd) * step(dot_d, 0.32) * (1.0 - m * 0.6);
                base = mix(base, mix(vec3<f32>(1.0, 0.56, 0.7), vec3<f32>(1.0, 0.95, 0.75), step(0.99, rnd)), petal);
                shine = 0.18 * m;
            }
        } else if (duel) {
            // Bois laqué des parapets
            base = base * (0.86 + 0.22 * vnoise(vec2<f32>((p.x + p.z) * 1.5, p.y * 9.0)));
            shine = 0.35;
        } else {
            let u = (p.x + p.z) / 1.5;
            let v = p.y / 0.6;
            let row = floor(v);
            let tx = u + 0.5 * (row - 2.0 * floor(row * 0.5));
            let cell = vec2<f32>(floor(tx), row);
            let f = vec2<f32>(fract(tx), fract(v));
            let edge = min(min(f.x, 1.0 - f.x) * 2.5, min(f.y, 1.0 - f.y));
            base = base * mix(0.78, 1.1, hash2(cell)) * (0.92 + 0.16 * vnoise(vec2<f32>(u, v) * 3.0));
            base = mix(base * 0.5, base, smoothstep(0.0, 0.08, edge));
        }
    } else if (mat == 2) {
        // Cristal
        shine = 0.9;
        spec_pow = 70.0;
    } else if (mat == 4) {
        // Falaise : roche chaude stratifiée, herbe sur le dessus
        let tpc = triplanar(p, n, 2, 0.11, dpx, dpy);
        base = base * tpc.c.rgb * 2.0;
        n = normalize(mix(n, tpc.n, 0.6));
        let top = smoothstep(0.55, 0.85, ng.y);
        base = mix(base, vec3<f32>(0.2, 0.46, 0.13), top * 0.92);
        shine = 0.1;
    } else if (mat == 8) {
        // Rocher : pierre chaude, mousse sur le dessus
        let tpr = triplanar(p, n, 2, 0.2, dpx, dpy);
        base = base * tpr.c.rgb * 2.0;
        n = normalize(mix(n, tpr.n, 0.6));
        let top = smoothstep(0.6, 0.9, ng.y) * smoothstep(0.25, 0.6, fbm(p.xz * 0.4));
        base = mix(base, vec3<f32>(0.22, 0.48, 0.14), top * 0.85);
        shine = 0.08;
    } else if (mat == 5) {
        // Métal
        shine = 0.75;
        spec_pow = 46.0;
    } else if (mat == 6) {
        // Nuages animés
        let m1 = fbm(p.xz * 0.045 + vec2<f32>(time * 0.02, time * 0.011));
        let m2 = fbm(p.xz * 0.11 - vec2<f32>(time * 0.03, 0.0));
        alpha = alpha * smoothstep(0.3, 0.8, m1 * 0.7 + m2 * 0.4);
    }

    let l = normalize(g.light_dir.xyz);
    let v = normalize(g.cam_pos.xyz - p);
    if (mat == 7) {
        let facing = abs(dot(n, v));
        let soft = facing * facing * facing;
        let gf = 1.0 - clamp((cam_dist - 55.0) / 140.0, 0.0, 0.7);
        out.color = vec4<f32>(base * 1.6 * gf * mix(0.4, 1.0, seen(p)), alpha * soft);
        return out;
    }
    var sh = 1.0;
    if (mat != 6 && p.y > -8.0) {
        sh = shadow(p, n);
    }
    // Ombrage cartoon : la lumière tombe par paliers nets au lieu d'un dégradé.
    let d = max(dot(n, l), 0.0) * sh;
    let band = smoothstep(0.03, 0.09, d) * 0.6 + smoothstep(0.5, 0.56, d) * 0.4;
    let sun = vec3<f32>(1.0, 0.86, 0.66) * 1.0;
    let hemi = mix(vec3<f32>(0.3, 0.27, 0.36), vec3<f32>(0.46, 0.52, 0.66), n.y * 0.5 + 0.5);
    var light = hemi + sun * band;
    light = light + lanterns(p, n, time) * 0.5;
    let nl = i32(g.misc.y);
    for (var i = 0; i < nl; i = i + 1) {
        let dv = g.lpos[i].xyz - p;
        let dist = length(dv);
        let w = clamp(1.0 - dist / g.lpos[i].w, 0.0, 1.0);
        if (w > 0.0) {
            let nd = max(dot(n, dv / max(dist, 1e-3)), 0.0) * 0.7 + 0.3;
            light = light + g.lcol[i].rgb * (g.lcol[i].w * w * w * nd * 0.6);
        }
    }
    let h = normalize(l + v);
    let spec = step(0.5, pow(max(dot(n, h), 0.0), spec_pow)) * shine * sh * 0.5;
    let rim = smoothstep(0.62, 0.72, 1.0 - max(dot(n, v), 0.0)) * max(dot(n, l) * 0.5 + 0.5, 0.0);
    var col = base * light;
    col = col + sun * spec + base * rim * vec3<f32>(1.0, 0.92, 0.8) * 0.35;
    col = col + emis_col * emis * 1.7;
    // Ombrage de contact cuit : le sol et la base des objets s'assombrissent près des murs.
    if (p.y > -0.4 && p.y < 2.6) {
        let hk = clamp(p.y / 2.6, 0.0, 1.0);
        col = col * mix(mix(0.68, 1.0, smoothstep(0.0, 0.6, fd)), 1.0, hk);
    }
    // Brouillard de guerre : zones non vues ternies, sans les noircir
    let fw = seen(p);
    let lum = dot(col, vec3<f32>(0.3, 0.5, 0.2));
    col = mix(vec3<f32>(lum) * vec3<f32>(0.8, 0.86, 1.05), col, 0.4 + 0.6 * fw) * mix(0.62, 1.0, fw);
    // Mer de nuages sous le pont, brume chaude au loin
    let depth = clamp(-p.y / 34.0, 0.0, 1.0);
    col = mix(col, vec3<f32>(0.72, 0.78, 0.92), depth * (1.0 - min(emis, 1.0) * 0.6));
    let fog = clamp((cam_dist - 55.0) / 140.0, 0.0, 0.7);
    col = mix(col, vec3<f32>(0.86, 0.76, 0.74), fog);
    out.color = vec4<f32>(col, alpha);
    return out;
}
"#;

const POST_WGSL: &str = r#"
struct P { v: vec4<f32> };
@group(0) @binding(0) var<uniform> u: P;
@group(0) @binding(1) var t0: texture_2d<f32>;
@group(0) @binding(2) var t1: texture_2d<f32>;
@group(0) @binding(3) var s: sampler;
@group(0) @binding(4) var t2: texture_2d<f32>;

struct VOut {
    @builtin(position) pos: vec4<f32>,
    @location(0) uv: vec2<f32>,
};

@vertex
fn vs(@builtin(vertex_index) i: u32) -> VOut {
    var o: VOut;
    let x = f32((i << 1u) & 2u);
    let y = f32(i & 2u);
    o.pos = vec4<f32>(x * 2.0 - 1.0, 1.0 - y * 2.0, 0.0, 1.0);
    o.uv = vec2<f32>(x, y);
    return o;
}

@fragment
fn fs_bright(in: VOut) -> @location(0) vec4<f32> {
    let d = u.v.xy;
    var c = textureSampleLevel(t0, s, in.uv + d * vec2<f32>(-1.0, -1.0), 0.0).rgb
          + textureSampleLevel(t0, s, in.uv + d * vec2<f32>(1.0, -1.0), 0.0).rgb
          + textureSampleLevel(t0, s, in.uv + d * vec2<f32>(-1.0, 1.0), 0.0).rgb
          + textureSampleLevel(t0, s, in.uv + d * vec2<f32>(1.0, 1.0), 0.0).rgb;
    c = c * 0.25;
    let m = max(c.r, max(c.g, c.b));
    let k = max(m - 1.0, 0.0) / max(m, 1e-4);
    return vec4<f32>(min(c * k, vec3<f32>(8.0)), 1.0);
}

@fragment
fn fs_blur(in: VOut) -> @location(0) vec4<f32> {
    let d = u.v.xy;
    var c = textureSampleLevel(t0, s, in.uv, 0.0).rgb * 0.227027;
    c = c + (textureSampleLevel(t0, s, in.uv + d * 1.3846, 0.0).rgb + textureSampleLevel(t0, s, in.uv - d * 1.3846, 0.0).rgb) * 0.316216;
    c = c + (textureSampleLevel(t0, s, in.uv + d * 3.2308, 0.0).rgb + textureSampleLevel(t0, s, in.uv - d * 3.2308, 0.0).rgb) * 0.070270;
    return vec4<f32>(c, 1.0);
}

@fragment
fn fs_comp(in: VOut) -> @location(0) vec4<f32> {
    let hdr = textureSampleLevel(t0, s, in.uv, 0.0).rgb;
    let bloom = textureSampleLevel(t1, s, in.uv, 0.0).rgb;
    let flags = i32(u.v.y + 0.5);
    var c = hdr + bloom * 0.35 * f32(flags & 1);
    // Courbe douce, puis couleurs plus vives
    c = c / (vec3<f32>(1.0) + c * 0.28);
    let lum = dot(c, vec3<f32>(0.2126, 0.7152, 0.0722));
    c = clamp(mix(vec3<f32>(lum), c, 1.28), vec3<f32>(0.0), vec3<f32>(1.0));
    // Contours à l'encre : ruptures de profondeur et de normale
    let px = u.v.zw * 1.3;
    let a0 = textureSampleLevel(t2, s, in.uv, 0.0);
    var ed = 0.0;
    var en = 0.0;
    for (var k = 0; k < 4; k = k + 1) {
        let o = vec2<f32>(f32(k % 2) * 2.0 - 1.0, f32(k / 2) * 2.0 - 1.0) * px;
        let a = textureSampleLevel(t2, s, in.uv + o, 0.0);
        ed = max(ed, abs(a.r - a0.r) / max(min(a.r, a0.r), 1e-3));
        en = max(en, length(a.gb - a0.gb));
    }
    let edge = clamp(smoothstep(0.035, 0.07, ed) + smoothstep(0.55, 0.85, en) * 0.45, 0.0, 1.0);
    let far = 1.0 - smoothstep(0.35, 0.7, a0.r);
    c = mix(c, c * vec3<f32>(0.22, 0.14, 0.16), edge * 0.85 * far * f32((flags >> 1) & 1));
    let q = in.uv - vec2<f32>(0.5);
    c = c * (1.0 - dot(q, q) * 0.3);
    return vec4<f32>(c, 1.0);
}
"#;

const UI_WGSL: &str = r#"
struct U { screen: vec4<f32> };
@group(0) @binding(0) var<uniform> u: U;
@group(0) @binding(1) var font: texture_2d<f32>;
@group(0) @binding(2) var samp: sampler;
@group(0) @binding(3) var icons: texture_2d<f32>;
@group(0) @binding(4) var objets: texture_2d<f32>;

struct VOut {
    @builtin(position) clip: vec4<f32>,
    @location(0) uv: vec2<f32>,
    @location(1) color: vec4<f32>,
    @location(2) color2: vec4<f32>,
    @location(3) local: vec4<f32>,
    @location(4) prm: vec4<f32>,
};

@vertex
fn vs(@location(0) pos: vec2<f32>, @location(1) uv: vec2<f32>, @location(2) color: vec4<f32>, @location(3) color2: vec4<f32>, @location(4) local: vec4<f32>, @location(5) prm: vec4<f32>) -> VOut {
    var out: VOut;
    out.clip = vec4<f32>(pos.x / u.screen.x * 2.0 - 1.0, 1.0 - pos.y / u.screen.y * 2.0, 0.0, 1.0);
    out.uv = uv;
    out.color = color;
    out.color2 = color2;
    out.local = local;
    out.prm = prm;
    return out;
}

fn lin(c: vec3<f32>) -> vec3<f32> {
    return pow(max(c, vec3<f32>(0.0)), vec3<f32>(2.2));
}

@fragment
fn fs(in: VOut) -> @location(0) vec4<f32> {
    let ft = textureSample(font, samp, in.uv).r;
    let ic = textureSample(icons, samp, in.uv);
    let ob = textureSample(objets, samp, in.uv);
    let mode = i32(in.prm.x + 0.5);
    let col = lin(in.color.rgb);
    let hs = in.local.zw;
    let r = min(in.prm.y, min(hs.x, hs.y));
    let q = abs(in.local.xy) - hs + vec2<f32>(r);
    let d = length(max(q, vec2<f32>(0.0))) + min(max(q.x, q.y), 0.0) - r;
    let aa = 0.7 / u.screen.z;
    let cov = 1.0 - smoothstep(-aa, aa, d);
    if (mode == 1) {
        return vec4<f32>(col, in.color.a * ft);
    }
    if (mode == 2) {
        var rgb = ic.rgb;
        let l = dot(rgb, vec3<f32>(0.3, 0.6, 0.1));
        rgb = mix(rgb, vec3<f32>(l), in.prm.w) * col;
        return vec4<f32>(rgb, ic.a * in.color.a * cov);
    }
    if (mode == 7) {
        var rgb = ob.rgb;
        let l = dot(rgb, vec3<f32>(0.3, 0.6, 0.1));
        rgb = mix(rgb, vec3<f32>(l), in.prm.w) * col;
        return vec4<f32>(rgb, ob.a * in.color.a * cov);
    }
    if (mode == 3) {
        let inner = 1.0 - smoothstep(-aa, aa, d + in.prm.z);
        let g = in.local.y / max(hs.y, 1.0);
        let fill = col * (1.0 - in.prm.w * g);
        let k = select(inner, 1.0, in.prm.z <= 0.0);
        return vec4<f32>(mix(lin(in.color2.rgb), fill, k), cov * mix(in.color2.a, in.color.a, k));
    }
    if (mode == 4) {
        return vec4<f32>(col, in.color.a * (1.0 - smoothstep(-in.prm.w, in.prm.w, d)));
    }
    let ang = fract(atan2(in.local.x, -in.local.y) / 6.2831853 + 1.0);
    if (mode == 5) {
        return vec4<f32>(col, in.color.a * cov * step(1.0 - in.prm.w, ang));
    }
    if (mode == 6) {
        let rad = length(in.local.xy);
        let band = 1.0 - smoothstep(-aa, aa, abs(rad - (hs.x - in.prm.z * 0.5)) - in.prm.z * 0.5);
        return vec4<f32>(col, in.color.a * band * step(ang, in.prm.w));
    }
    return vec4<f32>(col, in.color.a);
}
"#;

const SAMPLES: u32 = 4;
const DEPTH_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Depth32Float;
const HDR_FORMAT: wgpu::TextureFormat = wgpu::TextureFormat::Rgba16Float;

/// Atlas des icônes dessinées (PNG 2048 x 2048) et ses mipmaps.
fn icon_levels(png_bytes: &[u8]) -> Vec<(u32, Vec<u8>)> {
    let dec = png::Decoder::new(std::io::Cursor::new(png_bytes));
    let mut reader = dec.read_info().expect("atlas d'icônes");
    let mut buf = vec![0u8; reader.output_buffer_size()];
    let info = reader.next_frame(&mut buf).expect("atlas d'icônes");
    assert!(info.color_type == png::ColorType::Rgba && info.bit_depth == png::BitDepth::Eight && info.width == info.height, "atlas RVBA 8 bits carré attendu");
    buf.truncate((info.width * info.height * 4) as usize);
    let mut levels = vec![(info.width, buf)];
    while levels.last().unwrap().0 > 4 {
        let (size, prev) = levels.last().unwrap();
        let (size, half) = (*size as usize, *size as usize / 2);
        let mut next = vec![0u8; half * half * 4];
        for y in 0..half {
            for x in 0..half {
                // Moyenne pondérée par l'opacité : pas de frange sombre au bord des dessins.
                let (mut acc, mut asum) = ([0u32; 3], 0u32);
                for (dx, dy) in [(0, 0), (1, 0), (0, 1), (1, 1)] {
                    let o = ((y * 2 + dy) * size + x * 2 + dx) * 4;
                    let a = prev[o + 3] as u32;
                    asum += a;
                    for c in 0..3 {
                        acc[c] += prev[o + c] as u32 * a;
                    }
                }
                let o = (y * half + x) * 4;
                for c in 0..3 {
                    next[o + c] = if asum > 0 { (acc[c] / asum) as u8 } else { 0 };
                }
                next[o + 3] = ((asum + 2) / 4) as u8;
            }
        }
        levels.push((half as u32, next));
    }
    levels
}

/// Cibles de rendu dépendant de la taille de la fenêtre.
struct Targets {
    depth: wgpu::TextureView,
    msaa: wgpu::TextureView,
    msaa_aux: wgpu::TextureView,
    aux: wgpu::TextureView,
    bloom_a: wgpu::TextureView,
    bloom_b: wgpu::TextureView,
    bg_bright: wgpu::BindGroup,
    bg_blur_h: wgpu::BindGroup,
    bg_blur_v: wgpu::BindGroup,
    bg_comp: wgpu::BindGroup,
}

pub struct Gfx {
    surface: wgpu::Surface<'static>,
    device: wgpu::Device,
    queue: wgpu::Queue,
    config: wgpu::SurfaceConfiguration,
    targets: Targets,
    hdr_view: wgpu::TextureView,
    shadow_view: wgpu::TextureView,
    pipe_shadow: wgpu::RenderPipeline,
    pipe_opaque: wgpu::RenderPipeline,
    pipe_alpha: wgpu::RenderPipeline,
    pipe_glow: wgpu::RenderPipeline,
    pipe_bright: wgpu::RenderPipeline,
    pipe_blur: wgpu::RenderPipeline,
    pipe_comp: wgpu::RenderPipeline,
    pipe_ui: wgpu::RenderPipeline,
    post_bgl: wgpu::BindGroupLayout,
    post_sampler: wgpu::Sampler,
    post_uniforms: [wgpu::Buffer; 4],
    globals_buf: wgpu::Buffer,
    shadow_bg: wgpu::BindGroup,
    scene_bg: wgpu::BindGroup,
    vbuf: wgpu::Buffer,
    ibuf: wgpu::Buffer,
    ranges: [(u32, u32); MESH_COUNT],
    inst_buf: wgpu::Buffer,
    inst_cap: usize,
    static_buf: Option<wgpu::Buffer>,
    static_ranges: [[(u32, u32); MESH_COUNT]; 3],
    static_lights: Vec<Light>,
    field_tex: wgpu::Texture,
    ui_buf: wgpu::Buffer,
    ui_cap: usize,
    ui_uniform: wgpu::Buffer,
    ui_bg: wgpu::BindGroup,
    pub scale: f32,
    pub render_scale: f32,
    pub t_acquire: f32,
    pub t_submit: f32,
    pub t_frames: u32,
    pub backend: String,
}

fn tex_view(device: &wgpu::Device, w: u32, h: u32, format: wgpu::TextureFormat, samples: u32, usage: wgpu::TextureUsages) -> wgpu::TextureView {
    device
        .create_texture(&wgpu::TextureDescriptor {
            label: None,
            size: wgpu::Extent3d { width: w.max(1), height: h.max(1), depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: samples,
            dimension: wgpu::TextureDimension::D2,
            format,
            usage,
            view_formats: &[],
        })
        .create_view(&wgpu::TextureViewDescriptor::default())
}

fn make_targets(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    config: &wgpu::SurfaceConfiguration,
    post_bgl: &wgpu::BindGroupLayout,
    sampler: &wgpu::Sampler,
    uniforms: &[wgpu::Buffer; 4],
    render_scale: f32,
) -> (Targets, wgpu::TextureView) {
    // La scène 3D peut être rendue à une résolution réduite, puis agrandie à la composition.
    let (w, h) = (((config.width as f32 * render_scale) as u32).max(16), ((config.height as f32 * render_scale) as u32).max(16));
    let (bw, bh) = ((w / 4).max(1), (h / 4).max(1));
    let rt = wgpu::TextureUsages::RENDER_ATTACHMENT;
    let rts = wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING;
    let depth = tex_view(device, w, h, DEPTH_FORMAT, SAMPLES, rt);
    let msaa = tex_view(device, w, h, HDR_FORMAT, SAMPLES, rt);
    let hdr = tex_view(device, w, h, HDR_FORMAT, 1, rts);
    let msaa_aux = tex_view(device, w, h, HDR_FORMAT, SAMPLES, rt);
    let aux = tex_view(device, w, h, HDR_FORMAT, 1, rts);
    let bloom_a = tex_view(device, bw, bh, HDR_FORMAT, 1, rts);
    let bloom_b = tex_view(device, bw, bh, HDR_FORMAT, 1, rts);
    queue.write_buffer(&uniforms[0], 0, bytemuck::cast_slice(&[1.0 / w as f32, 1.0 / h as f32, 0.0, 0.0]));
    queue.write_buffer(&uniforms[1], 0, bytemuck::cast_slice(&[1.6 / bw as f32, 0.0, 0.0, 0.0]));
    queue.write_buffer(&uniforms[2], 0, bytemuck::cast_slice(&[0.0, 1.6 / bh as f32, 0.0, 0.0]));
    queue.write_buffer(&uniforms[3], 0, bytemuck::cast_slice(&[0.0f32; 4]));
    let bg = |u: &wgpu::Buffer, a: &wgpu::TextureView, b: &wgpu::TextureView, c: &wgpu::TextureView| {
        device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: post_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: u.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(a) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::TextureView(b) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::Sampler(sampler) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(c) },
            ],
        })
    };
    let t = Targets {
        bg_bright: bg(&uniforms[0], &hdr, &hdr, &hdr),
        bg_blur_h: bg(&uniforms[1], &bloom_a, &bloom_a, &bloom_a),
        bg_blur_v: bg(&uniforms[2], &bloom_b, &bloom_b, &bloom_b),
        bg_comp: bg(&uniforms[3], &hdr, &bloom_a, &aux),
        depth,
        msaa,
        msaa_aux,
        aux,
        bloom_a,
        bloom_b,
    };
    (t, hdr)
}

impl Gfx {
    pub fn new(window: Arc<Window>) -> Gfx {
        // Vulkan d'abord (MoltenVK sur macOS), sinon le backend natif.
        let mut found = None;
        for backends in [wgpu::Backends::VULKAN, wgpu::Backends::PRIMARY] {
            let instance = wgpu::Instance::new(wgpu::InstanceDescriptor { backends, ..Default::default() });
            if instance.enumerate_adapters(backends).is_empty() {
                if backends == wgpu::Backends::VULKAN {
                    println!("Vulkan indisponible sur cette machine, repli sur le backend natif.");
                }
                continue;
            }
            let Ok(surface) = instance.create_surface(window.clone()) else { continue };
            let adapter = pollster::block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
                power_preference: wgpu::PowerPreference::HighPerformance,
                compatible_surface: Some(&surface),
                force_fallback_adapter: false,
            }));
            if let Some(adapter) = adapter {
                found = Some((surface, adapter));
                break;
            }
        }
        let (surface, adapter) = found.expect("aucune carte graphique compatible");
        let info = adapter.get_info();
        let backend = format!("{:?} - {}", info.backend, info.name);
        println!("Rendu : {}", backend);

        let (device, queue) = pollster::block_on(adapter.request_device(
            &wgpu::DeviceDescriptor { label: None, required_features: wgpu::Features::empty(), required_limits: wgpu::Limits::default() },
            None,
        ))
        .expect("création du périphérique graphique");

        let size = window.inner_size();
        let caps = surface.get_capabilities(&adapter);
        let format = caps.formats.iter().copied().find(|f| f.is_srgb()).unwrap_or(caps.formats[0]);
        let config = wgpu::SurfaceConfiguration {
            usage: wgpu::TextureUsages::RENDER_ATTACHMENT,
            format,
            width: size.width.max(1),
            height: size.height.max(1),
            present_mode: wgpu::PresentMode::AutoVsync,
            alpha_mode: caps.alpha_modes[0],
            view_formats: vec![],
            desired_maximum_frame_latency: 2,
        };
        surface.configure(&device, &config);

        let uniform_entry = |binding: u32, visibility: wgpu::ShaderStages| wgpu::BindGroupLayoutEntry {
            binding,
            visibility,
            ty: wgpu::BindingType::Buffer { ty: wgpu::BufferBindingType::Uniform, has_dynamic_offset: false, min_binding_size: None },
            count: None,
        };
        let tex_entry = |binding: u32| wgpu::BindGroupLayoutEntry {
            binding,
            visibility: wgpu::ShaderStages::FRAGMENT,
            ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
            count: None,
        };
        let samp_entry = |binding: u32| wgpu::BindGroupLayoutEntry { binding, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None };

        // ---- Ombres et scène
        let globals_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("globals"),
            size: std::mem::size_of::<Globals>() as u64,
            usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });
        let shadow_view = tex_view(&device, SHADOW_SIZE, SHADOW_SIZE, DEPTH_FORMAT, 1, wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::TEXTURE_BINDING);
        let shadow_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            compare: Some(wgpu::CompareFunction::LessEqual),
            ..Default::default()
        });
        let shadow_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX),
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::VERTEX,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 7, visibility: wgpu::ShaderStages::VERTEX, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let scene_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[
                uniform_entry(0, wgpu::ShaderStages::VERTEX_FRAGMENT),
                wgpu::BindGroupLayoutEntry {
                    binding: 1,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Depth, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 2, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Comparison), count: None },
                wgpu::BindGroupLayoutEntry {
                    binding: 3,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry {
                    binding: 4,
                    visibility: wgpu::ShaderStages::FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2Array, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 5, visibility: wgpu::ShaderStages::FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
                wgpu::BindGroupLayoutEntry {
                    binding: 6,
                    visibility: wgpu::ShaderStages::VERTEX_FRAGMENT,
                    ty: wgpu::BindingType::Texture { sample_type: wgpu::TextureSampleType::Float { filterable: true }, view_dimension: wgpu::TextureViewDimension::D2, multisampled: false },
                    count: None,
                },
                wgpu::BindGroupLayoutEntry { binding: 7, visibility: wgpu::ShaderStages::VERTEX_FRAGMENT, ty: wgpu::BindingType::Sampler(wgpu::SamplerBindingType::Filtering), count: None },
            ],
        });
        let field_tex = device.create_texture(&wgpu::TextureDescriptor {
            label: Some("field"),
            size: wgpu::Extent3d { width: FIELD_SIZE, height: FIELD_SIZE, depth_or_array_layers: 1 },
            mip_level_count: 1,
            sample_count: 1,
            dimension: wgpu::TextureDimension::D2,
            format: wgpu::TextureFormat::Rgba8Unorm,
            usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
            view_formats: &[],
        });
        let field_view = field_tex.create_view(&wgpu::TextureViewDescriptor::default());
        let field_sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, address_mode_u: wgpu::AddressMode::ClampToEdge, address_mode_v: wgpu::AddressMode::ClampToEdge, ..Default::default() });
        // Textures générées (dalles, neige, roche) avec mipmaps
        let texs = texgen::build();
        let mip_count = (texgen::TEX_SIZE as f32).log2() as u32 + 1;
        let make_array = |pick: &dyn Fn(&texgen::Texture) -> &Vec<u8>| {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some("materials"),
                size: wgpu::Extent3d { width: texgen::TEX_SIZE as u32, height: texgen::TEX_SIZE as u32, depth_or_array_layers: texgen::TEX_LAYERS as u32 },
                mip_level_count: mip_count,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: wgpu::TextureFormat::Rgba8Unorm,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for (layer, t) in texs.iter().enumerate() {
                for (level, (size, data)) in texgen::mips(pick(t)).iter().enumerate() {
                    queue.write_texture(
                        wgpu::ImageCopyTexture { texture: &tex, mip_level: level as u32, origin: wgpu::Origin3d { x: 0, y: 0, z: layer as u32 }, aspect: wgpu::TextureAspect::All },
                        data,
                        wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(*size as u32 * 4), rows_per_image: Some(*size as u32) },
                        wgpu::Extent3d { width: *size as u32, height: *size as u32, depth_or_array_layers: 1 },
                    );
                }
            }
            tex.create_view(&wgpu::TextureViewDescriptor { dimension: Some(wgpu::TextureViewDimension::D2Array), ..Default::default() })
        };
        let tex_a_view = make_array(&|t| &t.albedo);
        let tex_n_view = make_array(&|t| &t.normal);
        let tex_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            address_mode_u: wgpu::AddressMode::Repeat,
            address_mode_v: wgpu::AddressMode::Repeat,
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            mipmap_filter: wgpu::FilterMode::Linear,
            anisotropy_clamp: 8,
            ..Default::default()
        });
        let shadow_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &shadow_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&field_view) },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::Sampler(&field_sampler) },
            ],
        });
        let scene_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &scene_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: globals_buf.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&shadow_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&shadow_sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&tex_a_view) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&tex_n_view) },
                wgpu::BindGroupEntry { binding: 5, resource: wgpu::BindingResource::Sampler(&tex_sampler) },
                wgpu::BindGroupEntry { binding: 6, resource: wgpu::BindingResource::TextureView(&field_view) },
                wgpu::BindGroupEntry { binding: 7, resource: wgpu::BindingResource::Sampler(&field_sampler) },
            ],
        });
        let shadow_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("shadow"), source: wgpu::ShaderSource::Wgsl(format!("{}{}", GLOBALS_WGSL, SHADOW_WGSL).into()) });
        let scene_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("scene"), source: wgpu::ShaderSource::Wgsl(format!("{}{}", GLOBALS_WGSL, SCENE_WGSL).into()) });
        let shadow_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&shadow_bgl], push_constant_ranges: &[] });
        let scene_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&scene_bgl], push_constant_ranges: &[] });
        let vattrs = wgpu::vertex_attr_array![0 => Float32x3, 1 => Float32x3, 8 => Float32x3];
        let iattrs = wgpu::vertex_attr_array![2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4, 6 => Float32x4, 7 => Float32x4];
        let buffers = [
            wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Vertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &vattrs },
            wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<Instance>() as u64, step_mode: wgpu::VertexStepMode::Instance, attributes: &iattrs },
        ];
        let pipe_shadow = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("shadow"),
            layout: Some(&shadow_layout),
            vertex: wgpu::VertexState { module: &shadow_shader, entry_point: "vs", buffers: &buffers },
            fragment: None,
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: Some(wgpu::DepthStencilState {
                format: DEPTH_FORMAT,
                depth_write_enabled: true,
                depth_compare: wgpu::CompareFunction::Less,
                stencil: wgpu::StencilState::default(),
                bias: wgpu::DepthBiasState { constant: 2, slope_scale: 2.0, clamp: 0.0 },
            }),
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });
        let make_scene = |blend: wgpu::BlendState, depth_write: bool, aux_write: bool| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("scene"),
                layout: Some(&scene_layout),
                vertex: wgpu::VertexState { module: &scene_shader, entry_point: "vs", buffers: &buffers },
                fragment: Some(wgpu::FragmentState {
                    module: &scene_shader,
                    entry_point: "fs",
                    targets: &[
                        Some(wgpu::ColorTargetState { format: HDR_FORMAT, blend: Some(blend), write_mask: wgpu::ColorWrites::ALL }),
                        Some(wgpu::ColorTargetState { format: HDR_FORMAT, blend: None, write_mask: if aux_write { wgpu::ColorWrites::ALL } else { wgpu::ColorWrites::empty() } }),
                    ],
                }),
                primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
                depth_stencil: Some(wgpu::DepthStencilState {
                    format: DEPTH_FORMAT,
                    depth_write_enabled: depth_write,
                    depth_compare: wgpu::CompareFunction::Less,
                    stencil: wgpu::StencilState::default(),
                    bias: wgpu::DepthBiasState::default(),
                }),
                multisample: wgpu::MultisampleState { count: SAMPLES, mask: !0, alpha_to_coverage_enabled: false },
                multiview: None,
            })
        };
        let additive = wgpu::BlendState {
            color: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::SrcAlpha, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
            alpha: wgpu::BlendComponent { src_factor: wgpu::BlendFactor::Zero, dst_factor: wgpu::BlendFactor::One, operation: wgpu::BlendOperation::Add },
        };
        let pipe_opaque = make_scene(wgpu::BlendState::REPLACE, true, true);
        let pipe_alpha = make_scene(wgpu::BlendState::ALPHA_BLENDING, false, false);
        let pipe_glow = make_scene(additive, false, false);

        let md = mesh::build();
        let vbuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("verts"), contents: bytemuck::cast_slice(&md.verts), usage: wgpu::BufferUsages::VERTEX });
        let ibuf = device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("idx"), contents: bytemuck::cast_slice(&md.idx), usage: wgpu::BufferUsages::INDEX });
        let inst_cap = 8192;
        let inst_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("instances"),
            size: (inst_cap * std::mem::size_of::<Instance>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        // ---- Post-traitement
        let post_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor {
            label: None,
            entries: &[uniform_entry(0, wgpu::ShaderStages::FRAGMENT), tex_entry(1), tex_entry(2), samp_entry(3), tex_entry(4)],
        });
        let post_sampler = device.create_sampler(&wgpu::SamplerDescriptor {
            mag_filter: wgpu::FilterMode::Linear,
            min_filter: wgpu::FilterMode::Linear,
            address_mode_u: wgpu::AddressMode::ClampToEdge,
            address_mode_v: wgpu::AddressMode::ClampToEdge,
            ..Default::default()
        });
        let mk_u = || device.create_buffer(&wgpu::BufferDescriptor { label: Some("post"), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let post_uniforms = [mk_u(), mk_u(), mk_u(), mk_u()];
        let post_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("post"), source: wgpu::ShaderSource::Wgsl(POST_WGSL.into()) });
        let post_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&post_bgl], push_constant_ranges: &[] });
        let make_post = |entry: &str, fmt: wgpu::TextureFormat| {
            device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
                label: Some("post"),
                layout: Some(&post_layout),
                vertex: wgpu::VertexState { module: &post_shader, entry_point: "vs", buffers: &[] },
                fragment: Some(wgpu::FragmentState { module: &post_shader, entry_point: entry, targets: &[Some(wgpu::ColorTargetState { format: fmt, blend: None, write_mask: wgpu::ColorWrites::ALL })] }),
                primitive: wgpu::PrimitiveState::default(),
                depth_stencil: None,
                multisample: wgpu::MultisampleState::default(),
                multiview: None,
            })
        };
        let pipe_bright = make_post("fs_bright", HDR_FORMAT);
        let pipe_blur = make_post("fs_blur", HDR_FORMAT);
        let pipe_comp = make_post("fs_comp", format);
        let (targets, hdr_view) = make_targets(&device, &queue, &config, &post_bgl, &post_sampler, &post_uniforms, 1.0);

        // ---- Interface
        let upload = |label: &str, format: wgpu::TextureFormat, bpp: u32, levels: &[(u32, &[u8])]| {
            let tex = device.create_texture(&wgpu::TextureDescriptor {
                label: Some(label),
                size: wgpu::Extent3d { width: levels[0].0, height: levels[0].0, depth_or_array_layers: 1 },
                mip_level_count: levels.len() as u32,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format,
                usage: wgpu::TextureUsages::TEXTURE_BINDING | wgpu::TextureUsages::COPY_DST,
                view_formats: &[],
            });
            for (i, (size, data)) in levels.iter().enumerate() {
                queue.write_texture(
                    wgpu::ImageCopyTexture { texture: &tex, mip_level: i as u32, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                    data,
                    wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(size * bpp), rows_per_image: Some(*size) },
                    wgpu::Extent3d { width: *size, height: *size, depth_or_array_layers: 1 },
                );
            }
            tex.create_view(&wgpu::TextureViewDescriptor::default())
        };
        let fonts = crate::font::fonts();
        let font_levels: Vec<(u32, &[u8])> = fonts.levels.iter().map(|(s, d)| (*s as u32, d.as_slice())).collect();
        let font_view = upload("police", wgpu::TextureFormat::R8Unorm, 1, &font_levels);
        let icons = icon_levels(include_bytes!("../../assets/ui/icones.png"));
        let objets = icon_levels(include_bytes!("../../assets/ui/objets.png"));
        let objet_refs: Vec<(u32, &[u8])> = objets.iter().take(4).map(|(s, d)| (*s, d.as_slice())).collect();
        let objet_view = upload("objets", wgpu::TextureFormat::Rgba8UnormSrgb, 4, &objet_refs);
        let icon_refs: Vec<(u32, &[u8])> = icons.iter().map(|(s, d)| (*s, d.as_slice())).collect();
        let icon_view = upload("icones", wgpu::TextureFormat::Rgba8UnormSrgb, 4, &icon_refs);
        let sampler = device.create_sampler(&wgpu::SamplerDescriptor { mag_filter: wgpu::FilterMode::Linear, min_filter: wgpu::FilterMode::Linear, mipmap_filter: wgpu::FilterMode::Linear, ..Default::default() });
        let ui_uniform = device.create_buffer(&wgpu::BufferDescriptor { label: Some("ui"), size: 16, usage: wgpu::BufferUsages::UNIFORM | wgpu::BufferUsages::COPY_DST, mapped_at_creation: false });
        let ui_bgl = device.create_bind_group_layout(&wgpu::BindGroupLayoutDescriptor { label: None, entries: &[uniform_entry(0, wgpu::ShaderStages::VERTEX | wgpu::ShaderStages::FRAGMENT), tex_entry(1), samp_entry(2), tex_entry(3), tex_entry(4)] });
        let ui_bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: None,
            layout: &ui_bgl,
            entries: &[
                wgpu::BindGroupEntry { binding: 0, resource: ui_uniform.as_entire_binding() },
                wgpu::BindGroupEntry { binding: 1, resource: wgpu::BindingResource::TextureView(&font_view) },
                wgpu::BindGroupEntry { binding: 2, resource: wgpu::BindingResource::Sampler(&sampler) },
                wgpu::BindGroupEntry { binding: 3, resource: wgpu::BindingResource::TextureView(&icon_view) },
                wgpu::BindGroupEntry { binding: 4, resource: wgpu::BindingResource::TextureView(&objet_view) },
            ],
        });
        let ui_shader = device.create_shader_module(wgpu::ShaderModuleDescriptor { label: Some("ui"), source: wgpu::ShaderSource::Wgsl(UI_WGSL.into()) });
        let ui_layout = device.create_pipeline_layout(&wgpu::PipelineLayoutDescriptor { label: None, bind_group_layouts: &[&ui_bgl], push_constant_ranges: &[] });
        let uattrs = wgpu::vertex_attr_array![0 => Float32x2, 1 => Float32x2, 2 => Float32x4, 3 => Float32x4, 4 => Float32x4, 5 => Float32x4];
        let pipe_ui = device.create_render_pipeline(&wgpu::RenderPipelineDescriptor {
            label: Some("ui"),
            layout: Some(&ui_layout),
            vertex: wgpu::VertexState {
                module: &ui_shader,
                entry_point: "vs",
                buffers: &[wgpu::VertexBufferLayout { array_stride: std::mem::size_of::<UiVertex>() as u64, step_mode: wgpu::VertexStepMode::Vertex, attributes: &uattrs }],
            },
            fragment: Some(wgpu::FragmentState {
                module: &ui_shader,
                entry_point: "fs",
                targets: &[Some(wgpu::ColorTargetState { format, blend: Some(wgpu::BlendState::ALPHA_BLENDING), write_mask: wgpu::ColorWrites::ALL })],
            }),
            primitive: wgpu::PrimitiveState { cull_mode: None, ..Default::default() },
            depth_stencil: None,
            multisample: wgpu::MultisampleState::default(),
            multiview: None,
        });
        let ui_cap = 32768;
        let ui_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("ui verts"),
            size: (ui_cap * std::mem::size_of::<UiVertex>()) as u64,
            usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
            mapped_at_creation: false,
        });

        Gfx {
            surface,
            device,
            queue,
            config,
            targets,
            hdr_view,
            shadow_view,
            pipe_shadow,
            pipe_opaque,
            pipe_alpha,
            pipe_glow,
            pipe_bright,
            pipe_blur,
            pipe_comp,
            pipe_ui,
            post_bgl,
            post_sampler,
            post_uniforms,
            globals_buf,
            shadow_bg,
            scene_bg,
            vbuf,
            ibuf,
            ranges: md.ranges,
            inst_buf,
            inst_cap,
            static_buf: None,
            static_ranges: [[(0, 0); MESH_COUNT]; 3],
            static_lights: Vec::new(),
            field_tex,
            ui_buf,
            ui_cap,
            ui_uniform,
            ui_bg,
            scale: window.scale_factor() as f32,
            render_scale: 1.0,
            t_acquire: 0.0,
            t_submit: 0.0,
            t_frames: 0,
            backend,
        }
    }

    /// Taille logique de la fenêtre (pixels d'interface).
    pub fn logical_size(&self) -> (f32, f32) {
        (self.config.width as f32 / self.scale, self.config.height as f32 / self.scale)
    }

    pub fn resize(&mut self, w: u32, h: u32) {
        if w == 0 || h == 0 {
            return;
        }
        self.config.width = w;
        self.config.height = h;
        self.surface.configure(&self.device, &self.config);
        let (t, hdr) = make_targets(&self.device, &self.queue, &self.config, &self.post_bgl, &self.post_sampler, &self.post_uniforms, self.render_scale);
        self.targets = t;
        self.hdr_view = hdr;
    }

    /// Change la résolution de rendu de la scène (fraction de la résolution de la fenêtre).
    pub fn set_render_scale(&mut self, rs: f32) {
        if (rs - self.render_scale).abs() > 1e-3 {
            self.render_scale = rs;
            self.resize(self.config.width, self.config.height);
        }
    }

    /// Envoie le champ de proximité des murs de la carte (FIELD_SIZE x FIELD_SIZE octets).
    pub fn set_field(&mut self, data: &[u8]) {
        self.queue.write_texture(
            wgpu::ImageCopyTexture { texture: &self.field_tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
            data,
            wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(FIELD_SIZE * 4), rows_per_image: Some(FIELD_SIZE) },
            wgpu::Extent3d { width: FIELD_SIZE, height: FIELD_SIZE, depth_or_array_layers: 1 },
        );
    }

    /// Envoie une fois pour toutes le décor fixe de la carte à la carte graphique.
    pub fn set_static(&mut self, batch: &Batch) {
        let mut all: Vec<Instance> = Vec::new();
        for (k, group) in [&batch.opaque, &batch.alpha, &batch.glow].into_iter().enumerate() {
            for m in 0..MESH_COUNT {
                self.static_ranges[k][m] = (all.len() as u32, group[m].len() as u32);
                all.extend_from_slice(&group[m]);
            }
        }
        self.static_lights = batch.lights.clone();
        self.static_buf = if all.is_empty() {
            None
        } else {
            Some(self.device.create_buffer_init(&wgpu::util::BufferInitDescriptor { label: Some("static"), contents: bytemuck::cast_slice(&all), usage: wgpu::BufferUsages::VERTEX }))
        };
    }

    fn globals(&self, fp: &FrameParams, lights: &[Light], vision: &[[f32; 3]]) -> Globals {
        let l = Vec3::new(-0.42, 0.8, 0.43).normalize();
        // Caméra d'ombre orthographique, calée sur la grille de texels pour éviter le scintillement.
        let view0 = Mat4::look_at_rh(l * 80.0, Vec3::ZERO, Vec3::Y);
        let center = fp.target + Vec3::new(0.0, 0.0, -5.0);
        let c = view0.transform_point3(center);
        let (hx, hy) = (40.0, 30.0);
        let texel = hx * 2.0 / SHADOW_SIZE as f32;
        let sx = (c.x / texel).floor() * texel;
        let sy = (c.y / texel).floor() * texel;
        let proj = Mat4::orthographic_rh(sx - hx, sx + hx, sy - hy, sy + hy, 1.0, 190.0);
        let mut sorted: Vec<Light> = lights.to_vec();
        sorted.extend_from_slice(&self.static_lights);
        sorted.sort_by(|a, b| {
            let da = a.pos.distance(fp.target) - a.radius;
            let db = b.pos.distance(fp.target) - b.radius;
            da.partial_cmp(&db).unwrap_or(std::cmp::Ordering::Equal)
        });
        sorted.truncate(MAX_LIGHTS);
        let mut g = Globals {
            view_proj: fp.view_proj.to_cols_array_2d(),
            light_vp: (proj * view0).to_cols_array_2d(),
            cam_pos: [fp.eye.x, fp.eye.y, fp.eye.z, 1.0],
            light_dir: [l.x, l.y, l.z, if fp.shadows { 0.0 } else { 1.0 }],
            misc: [fp.time, sorted.len() as f32, if fp.duel { 1.0 } else { 0.0 }, vision.len().min(MAX_VISION) as f32],
            lpos: [[0.0; 4]; MAX_LIGHTS],
            lcol: [[0.0; 4]; MAX_LIGHTS],
            vis: [[0.0; 4]; MAX_VISION],
            field: fp.field,
        };
        for (i, v) in vision.iter().take(MAX_VISION).enumerate() {
            g.vis[i] = [v[0], v[1], v[2], 0.0];
        }
        for (i, li) in sorted.iter().enumerate() {
            g.lpos[i] = [li.pos.x, li.pos.y, li.pos.z, li.radius.max(0.1)];
            g.lcol[i] = [li.color[0].powf(2.2), li.color[1].powf(2.2), li.color[2].powf(2.2), li.intensity];
        }
        g
    }

    /// Dessine une image. Si `capture` est fourni, l'image est aussi enregistrée en BMP.
    pub fn render(&mut self, fp: &FrameParams, batch: &Batch, ui: &[UiVertex], capture: Option<&str>) {
        let globals = self.globals(fp, &batch.lights, &batch.vision);
        self.queue.write_buffer(&self.globals_buf, 0, bytemuck::bytes_of(&globals));
        self.queue.write_buffer(&self.post_uniforms[3], 0, bytemuck::cast_slice(&[fp.time, (fp.bloom as u32 + 2 * fp.outlines as u32) as f32, 1.0 / (self.config.width as f32 * self.render_scale), 1.0 / (self.config.height as f32 * self.render_scale)]));

        let mut all: Vec<Instance> = Vec::with_capacity(4096);
        let mut ranges = [[(0u32, 0u32); MESH_COUNT]; 3];
        for (k, group) in [&batch.opaque, &batch.alpha, &batch.glow].into_iter().enumerate() {
            for m in 0..MESH_COUNT {
                ranges[k][m] = (all.len() as u32, group[m].len() as u32);
                all.extend_from_slice(&group[m]);
            }
        }
        if all.len() > self.inst_cap {
            self.inst_cap = all.len().next_power_of_two();
            self.inst_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("instances"),
                size: (self.inst_cap * std::mem::size_of::<Instance>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !all.is_empty() {
            self.queue.write_buffer(&self.inst_buf, 0, bytemuck::cast_slice(&all));
        }
        if ui.len() > self.ui_cap {
            self.ui_cap = ui.len().next_power_of_two();
            self.ui_buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("ui verts"),
                size: (self.ui_cap * std::mem::size_of::<UiVertex>()) as u64,
                usage: wgpu::BufferUsages::VERTEX | wgpu::BufferUsages::COPY_DST,
                mapped_at_creation: false,
            });
        }
        if !ui.is_empty() {
            self.queue.write_buffer(&self.ui_buf, 0, bytemuck::cast_slice(ui));
        }
        let (lw, lh) = self.logical_size();
        self.queue.write_buffer(&self.ui_uniform, 0, bytemuck::cast_slice(&[lw, lh, self.scale, 0.0]));

        let t_acq = std::time::Instant::now();
        let frame = match self.surface.get_current_texture() {
            Ok(f) => f,
            Err(_) => {
                self.surface.configure(&self.device, &self.config);
                return;
            }
        };
        self.t_acquire += t_acq.elapsed().as_secs_f32();
        self.t_frames += 1;
        let capture_tex = capture.map(|_| {
            self.device.create_texture(&wgpu::TextureDescriptor {
                label: Some("capture"),
                size: wgpu::Extent3d { width: self.config.width, height: self.config.height, depth_or_array_layers: 1 },
                mip_level_count: 1,
                sample_count: 1,
                dimension: wgpu::TextureDimension::D2,
                format: self.config.format,
                usage: wgpu::TextureUsages::RENDER_ATTACHMENT | wgpu::TextureUsages::COPY_SRC,
                view_formats: &[],
            })
        });
        let view = match &capture_tex {
            Some(t) => t.create_view(&wgpu::TextureViewDescriptor::default()),
            None => frame.texture.create_view(&wgpu::TextureViewDescriptor::default()),
        };

        let mut enc = self.device.create_command_encoder(&wgpu::CommandEncoderDescriptor { label: None });
        // 1. Ombres
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("shadow"),
                color_attachments: &[],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.shadow_view,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Store }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipe_shadow);
            pass.set_bind_group(0, &self.shadow_bg, &[]);
            pass.set_vertex_buffer(0, self.vbuf.slice(..));
            pass.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            for (buf, rg) in [(self.static_buf.as_ref(), &self.static_ranges), (Some(&self.inst_buf), &ranges)] {
                let Some(buf) = buf else { continue };
                pass.set_vertex_buffer(1, buf.slice(..));
                for m in 0..MESH_COUNT {
                    let (first, count) = rg[0][m];
                    if count > 0 {
                        let (i0, ic) = self.ranges[m];
                        pass.draw_indexed(i0..i0 + ic, 0, first..first + count);
                    }
                }
            }
        }
        // 2. Scène HDR
        {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("scene"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.msaa,
                    resolve_target: Some(&self.hdr_view),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 0.5, g: 0.72, b: 0.98, a: 1.0 }), store: wgpu::StoreOp::Discard },
                }),
                Some(wgpu::RenderPassColorAttachment {
                    view: &self.targets.msaa_aux,
                    resolve_target: Some(&self.targets.aux),
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color { r: 1.0, g: 0.5, b: 1.0, a: 1.0 }), store: wgpu::StoreOp::Discard },
                })],
                depth_stencil_attachment: Some(wgpu::RenderPassDepthStencilAttachment {
                    view: &self.targets.depth,
                    depth_ops: Some(wgpu::Operations { load: wgpu::LoadOp::Clear(1.0), store: wgpu::StoreOp::Discard }),
                    stencil_ops: None,
                }),
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_bind_group(0, &self.scene_bg, &[]);
            pass.set_vertex_buffer(0, self.vbuf.slice(..));
            pass.set_index_buffer(self.ibuf.slice(..), wgpu::IndexFormat::Uint32);
            for (k, pipe) in [&self.pipe_opaque, &self.pipe_alpha, &self.pipe_glow].into_iter().enumerate() {
                pass.set_pipeline(pipe);
                for (buf, rg) in [(self.static_buf.as_ref(), &self.static_ranges), (Some(&self.inst_buf), &ranges)] {
                    let Some(buf) = buf else { continue };
                    pass.set_vertex_buffer(1, buf.slice(..));
                    for m in 0..MESH_COUNT {
                        let (first, count) = rg[k][m];
                        if count > 0 {
                            let (i0, ic) = self.ranges[m];
                            pass.draw_indexed(i0..i0 + ic, 0, first..first + count);
                        }
                    }
                }
            }
        }
        // 3. Bloom puis composition
        let post = |enc: &mut wgpu::CommandEncoder, target: &wgpu::TextureView, pipe: &wgpu::RenderPipeline, bg: &wgpu::BindGroup| {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("post"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment {
                    view: target,
                    resolve_target: None,
                    ops: wgpu::Operations { load: wgpu::LoadOp::Clear(wgpu::Color::BLACK), store: wgpu::StoreOp::Store },
                })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(pipe);
            pass.set_bind_group(0, bg, &[]);
            pass.draw(0..3, 0..1);
        };
        post(&mut enc, &self.targets.bloom_a, &self.pipe_bright, &self.targets.bg_bright);
        for _ in 0..2 {
            post(&mut enc, &self.targets.bloom_b, &self.pipe_blur, &self.targets.bg_blur_h);
            post(&mut enc, &self.targets.bloom_a, &self.pipe_blur, &self.targets.bg_blur_v);
        }
        post(&mut enc, &view, &self.pipe_comp, &self.targets.bg_comp);
        // 4. Interface
        if !ui.is_empty() {
            let mut pass = enc.begin_render_pass(&wgpu::RenderPassDescriptor {
                label: Some("ui"),
                color_attachments: &[Some(wgpu::RenderPassColorAttachment { view: &view, resolve_target: None, ops: wgpu::Operations { load: wgpu::LoadOp::Load, store: wgpu::StoreOp::Store } })],
                depth_stencil_attachment: None,
                timestamp_writes: None,
                occlusion_query_set: None,
            });
            pass.set_pipeline(&self.pipe_ui);
            pass.set_bind_group(0, &self.ui_bg, &[]);
            pass.set_vertex_buffer(0, self.ui_buf.slice(..));
            pass.draw(0..ui.len() as u32, 0..1);
        }

        let mut readback = None;
        if let Some(tex) = &capture_tex {
            let (w, h) = (self.config.width, self.config.height);
            let padded = (w * 4 + 255) / 256 * 256;
            let buf = self.device.create_buffer(&wgpu::BufferDescriptor {
                label: Some("readback"),
                size: (padded * h) as u64,
                usage: wgpu::BufferUsages::COPY_DST | wgpu::BufferUsages::MAP_READ,
                mapped_at_creation: false,
            });
            enc.copy_texture_to_buffer(
                wgpu::ImageCopyTexture { texture: tex, mip_level: 0, origin: wgpu::Origin3d::ZERO, aspect: wgpu::TextureAspect::All },
                wgpu::ImageCopyBuffer { buffer: &buf, layout: wgpu::ImageDataLayout { offset: 0, bytes_per_row: Some(padded), rows_per_image: Some(h) } },
                wgpu::Extent3d { width: w, height: h, depth_or_array_layers: 1 },
            );
            readback = Some((buf, padded, w, h));
        }
        let t_sub = std::time::Instant::now();
        self.queue.submit(Some(enc.finish()));
        frame.present();
        self.t_submit += t_sub.elapsed().as_secs_f32();

        if let (Some((buf, padded, w, h)), Some(path)) = (readback, capture) {
            let slice = buf.slice(..);
            slice.map_async(wgpu::MapMode::Read, |_| {});
            self.device.poll(wgpu::Maintain::Wait);
            let data = slice.get_mapped_range();
            let bgra = matches!(self.config.format, wgpu::TextureFormat::Bgra8Unorm | wgpu::TextureFormat::Bgra8UnormSrgb);
            let row = (w * 3 + 3) / 4 * 4;
            let mut out = Vec::with_capacity((54 + row * h) as usize);
            out.extend_from_slice(b"BM");
            out.extend_from_slice(&(54 + row * h).to_le_bytes());
            out.extend_from_slice(&[0; 4]);
            out.extend_from_slice(&54u32.to_le_bytes());
            out.extend_from_slice(&40u32.to_le_bytes());
            out.extend_from_slice(&(w as i32).to_le_bytes());
            out.extend_from_slice(&(h as i32).to_le_bytes());
            out.extend_from_slice(&1u16.to_le_bytes());
            out.extend_from_slice(&24u16.to_le_bytes());
            out.extend_from_slice(&[0; 24]);
            for y in (0..h).rev() {
                let line = &data[(y * padded) as usize..(y * padded + w * 4) as usize];
                for px in line.chunks_exact(4) {
                    if bgra {
                        out.extend_from_slice(&[px[0], px[1], px[2]]);
                    } else {
                        out.extend_from_slice(&[px[2], px[1], px[0]]);
                    }
                }
                out.extend(std::iter::repeat(0u8).take((row - w * 3) as usize));
            }
            if let Err(e) = std::fs::write(path, out) {
                eprintln!("Capture impossible : {}", e);
            }
        }
    }
}
