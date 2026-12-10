//! Primitives d'interface 2D : formes arrondies, ombres, icônes dessinées et texte vectoriel.
use crate::font::{self, BODY, TITLE};
use crate::gfx::UiVertex;
use glam::Vec2;

pub type Color = [f32; 4];

// Palette : papier crème, encre brune, vermillon, or, bois, jade.
pub const PAPER: Color = [0.97, 0.92, 0.8, 1.0];
pub const PAPER_D: Color = [0.91, 0.84, 0.69, 1.0];
pub const INK: Color = [0.2, 0.12, 0.09, 1.0];
pub const INK_SOFT: Color = [0.45, 0.34, 0.27, 1.0];
pub const RED: Color = [0.86, 0.25, 0.17, 1.0];
pub const GOLD: Color = [0.98, 0.76, 0.24, 1.0];
pub const GOLD_D: Color = [0.72, 0.47, 0.1, 1.0];
pub const WOOD: Color = [0.5, 0.31, 0.19, 1.0];
pub const WOOD_D: Color = [0.33, 0.2, 0.13, 1.0];
pub const JADE: Color = [0.3, 0.66, 0.5, 1.0];
pub const WHITE: Color = [1.0, 0.99, 0.95, 1.0];
pub const HP: Color = [0.42, 0.8, 0.36, 1.0];
pub const MANA: Color = [0.3, 0.58, 0.95, 1.0];
pub const XP: Color = [0.72, 0.48, 0.95, 1.0];
pub const NONE: Color = [0.0, 0.0, 0.0, 0.0];

pub const IC_POTION: usize = 20;
pub const IC_ABILITY: usize = 21;
pub const IC_BLINK: usize = 37;
pub const IC_GOLD: usize = 39;
pub const IC_GEAR: usize = 40;
pub const IC_SKULL: usize = 41;
pub const IC_SWORDS: usize = 42;
pub const IC_MINION: usize = 43;
pub const IC_LOCK: usize = 44;
pub const IC_CLOCK: usize = 45;
pub const IC_TORII: usize = 46;
pub const IC_WARD: usize = 47;

pub fn rgb(c: [f32; 3], a: f32) -> Color {
    [c[0], c[1], c[2], a]
}

pub fn mix(a: Color, b: Color, t: f32) -> Color {
    [a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t, a[2] + (b[2] - a[2]) * t, a[3] + (b[3] - a[3]) * t]
}

pub fn alpha(c: Color, a: f32) -> Color {
    [c[0], c[1], c[2], c[3] * a]
}

#[derive(Clone, Copy)]
pub struct Rect {
    pub x: f32,
    pub y: f32,
    pub w: f32,
    pub h: f32,
}

impl Rect {
    pub fn new(x: f32, y: f32, w: f32, h: f32) -> Rect {
        Rect { x, y, w, h }
    }
    pub fn contains(&self, p: Vec2) -> bool {
        p.x >= self.x && p.x < self.x + self.w && p.y >= self.y && p.y < self.y + self.h
    }
    pub fn grow(&self, d: f32) -> Rect {
        Rect::new(self.x - d, self.y - d, self.w + d * 2.0, self.h + d * 2.0)
    }
    pub fn cx(&self) -> f32 {
        self.x + self.w * 0.5
    }
    pub fn cy(&self) -> f32 {
        self.y + self.h * 0.5
    }
}

pub struct Ui {
    pub v: Vec<UiVertex>,
    pub w: f32,
    pub h: f32,
    pub mouse: Vec2,
    /// Clics de cette image, pas encore consommés.
    pub lclick: bool,
    pub rclick: bool,
    /// Le curseur est au-dessus d'un élément d'interface.
    pub hot: bool,
}

impl Ui {
    pub fn new(w: f32, h: f32, mouse: Vec2, lclick: bool, rclick: bool) -> Ui {
        Ui { v: Vec::with_capacity(8192), w, h, mouse, lclick, rclick, hot: false }
    }

    fn quad(&mut self, r: Rect, uv: [f32; 4], c: Color, c2: Color, hs: [f32; 2], prm: [f32; 4]) {
        let (hw, hh) = (r.w * 0.5, r.h * 0.5);
        let p = |px: f32, py: f32, u: f32, v: f32, lx: f32, ly: f32| UiVertex { pos: [px, py], uv: [u, v], color: c, color2: c2, local: [lx, ly, hs[0], hs[1]], prm };
        let a = p(r.x, r.y, uv[0], uv[1], -hw, -hh);
        let b = p(r.x + r.w, r.y, uv[2], uv[1], hw, -hh);
        let cc = p(r.x + r.w, r.y + r.h, uv[2], uv[3], hw, hh);
        let d = p(r.x, r.y + r.h, uv[0], uv[3], -hw, hh);
        self.v.extend_from_slice(&[a, b, cc, a, cc, d]);
    }

    pub fn hover(&mut self, r: Rect) -> bool {
        let h = r.contains(self.mouse);
        if h {
            self.hot = true;
        }
        h
    }

    /// Clic gauche dans le rectangle (consommé).
    pub fn clicked(&mut self, r: Rect) -> bool {
        let c = self.hover(r) && self.lclick;
        if c {
            self.lclick = false;
        }
        c
    }

    pub fn rclicked(&mut self, r: Rect) -> bool {
        let c = self.hover(r) && self.rclick;
        if c {
            self.rclick = false;
        }
        c
    }

    pub fn rect(&mut self, r: Rect, c: Color) {
        self.quad(r, [0.0; 4], c, c, [r.w, r.h], [0.0; 4]);
    }

    /// Rectangle arrondi avec bordure ; `shade` assombrit le bas et éclaircit le haut.
    pub fn rrect(&mut self, r: Rect, radius: f32, fill: Color, border: Color, bw: f32, shade: f32) {
        let o = r.grow(1.0);
        self.quad(o, [0.0; 4], fill, border, [r.w * 0.5, r.h * 0.5], [3.0, radius, bw, shade]);
    }

    pub fn shadow(&mut self, r: Rect, radius: f32, blur: f32, a: f32) {
        let s = Rect::new(r.x, r.y + blur * 0.4, r.w, r.h);
        self.quad(s.grow(blur), [0.0; 4], [0.12, 0.06, 0.03, a], NONE, [r.w * 0.5, r.h * 0.5], [4.0, radius, 0.0, blur]);
    }

    /// Panneau de papier : ombre portée, fond crème, bordure à l'encre.
    pub fn panel(&mut self, r: Rect, radius: f32) {
        self.hover(r);
        self.shadow(r, radius, 14.0, 0.4);
        self.rrect(r, radius, PAPER, INK, 2.5, 0.05);
    }

    /// Panneau sombre translucide (au-dessus de la scène).
    pub fn dark(&mut self, r: Rect, radius: f32) {
        self.hover(r);
        self.rrect(r, radius, [0.16, 0.1, 0.08, 0.82], [0.1, 0.06, 0.05, 0.9], 1.5, 0.0);
    }

    fn icon_uv(&mut self, r: Rect, uv: [f32; 4], tint: Color, radius: f32, grey: f32) {
        self.quad(r, uv, tint, NONE, [r.w * 0.5, r.h * 0.5], [2.0, radius, 0.0, grey]);
    }

    pub fn icon(&mut self, r: Rect, idx: usize, tint: Color, grey: f32) {
        let (c, row) = ((idx % 8) as f32, (idx / 8) as f32);
        let e = 0.0012;
        self.icon_uv(r, [c / 8.0 + e, row / 8.0 + e, (c + 1.0) / 8.0 - e, (row + 1.0) / 8.0 - e], tint, 0.0, grey);
    }

    /// Illustration peinte d'un objet (atlas de 16 x 16 vignettes), aux angles arrondis.
    pub fn item_art(&mut self, r: Rect, id: usize, radius: f32, tint: Color, grey: f32) {
        let (c, row) = ((id % 16) as f32, (id / 16) as f32);
        let e = 0.0006;
        let uv = [c / 16.0 + e, row / 16.0 + e, (c + 1.0) / 16.0 - e, (row + 1.0) / 16.0 - e];
        self.quad(r, uv, tint, NONE, [r.w * 0.5, r.h * 0.5], [7.0, radius, 0.0, grey]);
    }

    /// Portrait dessiné d'un champion dans un médaillon rond.
    pub fn portrait(&mut self, cx: f32, cy: f32, r: f32, champ: usize, bg: Color, ring: Color, grey: f32) {
        let rc = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
        self.rrect(rc, r, bg, ring, 0.0, 0.2);
        let k = (champ % 4) as f32;
        self.icon_uv(rc, [k * 0.25 + 0.012, 0.75 + 0.004, (k + 1.0) * 0.25 - 0.012, 0.992], [1.0, 1.0, 1.0, 1.0], r, grey);
        self.rrect(rc, r, NONE, ring, (r * 0.1).clamp(2.0, 4.0), 0.0);
    }

    /// Voile de recharge qui se réduit dans le sens horaire.
    pub fn wipe(&mut self, r: Rect, radius: f32, frac: f32, c: Color) {
        self.quad(r, [0.0; 4], c, NONE, [r.w * 0.5, r.h * 0.5], [5.0, radius, 0.0, frac.clamp(0.0, 1.0)]);
    }

    /// Arc de cercle (progression) centré.
    pub fn ring(&mut self, cx: f32, cy: f32, r: f32, th: f32, frac: f32, c: Color) {
        let rc = Rect::new(cx - r, cy - r, r * 2.0, r * 2.0);
        self.quad(rc.grow(1.0), [0.0; 4], c, NONE, [r, r], [6.0, r, th, frac.clamp(0.0, 1.0)]);
    }

    /// Barre arrondie avec bordure à l'encre.
    pub fn bar(&mut self, r: Rect, frac: f32, fg: Color, bg: Color) {
        self.rrect(r, r.h * 0.5, bg, INK, 1.5, 0.0);
        let f = frac.clamp(0.0, 1.0);
        if f > 0.0 {
            let w = ((r.w - 3.0) * f).max(r.h - 3.0);
            self.rrect(Rect::new(r.x + 1.5, r.y + 1.5, w, r.h - 3.0), (r.h - 3.0) * 0.5, fg, NONE, 0.0, 0.18);
        }
    }

    // ------------------------------------------------------------ texte

    /// Texte ; `y` est le haut des capitales, `align` vaut 0 (gauche), 0.5 (centre) ou 1 (droite).
    pub fn label(&mut self, f: usize, x: f32, y: f32, size: f32, c: Color, align: f32, txt: &str) {
        let fonts = font::fonts();
        let mut cx = x - font::width(f, txt, size) * align;
        let base = y + fonts.cap[f] * size;
        for ch in txt.chars() {
            let Some(g) = fonts.glyphs[f].get(&ch).or_else(|| fonts.glyphs[f].get(&'?')) else { continue };
            if ch != ' ' {
                let r = Rect::new(cx + g.off[0] * size, base + g.off[1] * size, g.size[0] * size, g.size[1] * size);
                self.quad(r, g.uv, c, NONE, [r.w, r.h], [1.0, 0.0, 0.0, 0.0]);
            }
            cx += g.adv * size;
        }
    }

    pub fn text(&mut self, x: f32, y: f32, size: f32, c: Color, txt: &str) {
        self.label(BODY, x, y, size, c, 0.0, txt);
    }
    pub fn text_c(&mut self, x: f32, y: f32, size: f32, c: Color, txt: &str) {
        self.label(BODY, x, y, size, c, 0.5, txt);
    }
    pub fn text_r(&mut self, x: f32, y: f32, size: f32, c: Color, txt: &str) {
        self.label(BODY, x, y, size, c, 1.0, txt);
    }
    pub fn title(&mut self, x: f32, y: f32, size: f32, c: Color, txt: &str) {
        self.label(TITLE, x, y, size, c, 0.0, txt);
    }
    pub fn title_c(&mut self, x: f32, y: f32, size: f32, c: Color, txt: &str) {
        self.label(TITLE, x, y, size, c, 0.5, txt);
    }

    /// Texte cerné d'un contour (lisible au-dessus de la scène).
    pub fn outlined(&mut self, f: usize, x: f32, y: f32, size: f32, c: Color, oc: Color, align: f32, txt: &str) {
        let d = (size * 0.075).clamp(1.0, 4.0);
        let oc = [oc[0], oc[1], oc[2], oc[3] * c[3]];
        for k in 0..8 {
            let a = k as f32 * std::f32::consts::FRAC_PI_4;
            self.label(f, x + a.cos() * d, y + a.sin() * d + d * 0.4, size, oc, align, txt);
        }
        self.label(f, x, y, size, c, align, txt);
    }

    /// Texte centré dans un rectangle.
    pub fn text_in(&mut self, f: usize, r: Rect, size: f32, c: Color, txt: &str) {
        let cap = font::fonts().cap[f] * size;
        self.label(f, r.cx(), r.y + (r.h - cap) * 0.5, size, c, 0.5, txt);
    }

    pub fn wrap(f: usize, txt: &str, size: f32, max_w: f32) -> Vec<String> {
        let mut lines = Vec::new();
        let mut cur = String::new();
        for word in txt.split_whitespace() {
            let cand = if cur.is_empty() { word.to_string() } else { format!("{} {}", cur, word) };
            if !cur.is_empty() && font::width(f, &cand, size) > max_w {
                lines.push(std::mem::replace(&mut cur, word.to_string()));
            } else {
                cur = cand;
            }
        }
        if !cur.is_empty() {
            lines.push(cur);
        }
        lines
    }

    /// Texte renvoyé à la ligne ; renvoie la hauteur occupée.
    pub fn text_wrap(&mut self, x: f32, y: f32, size: f32, c: Color, txt: &str, max_w: f32) -> f32 {
        let lines = Ui::wrap(BODY, txt, size, max_w);
        for (i, l) in lines.iter().enumerate() {
            self.text(x, y + i as f32 * size * 1.4, size, c, l);
        }
        lines.len() as f32 * size * 1.4
    }

    // ------------------------------------------------------------ composants

    /// Bouton ; `kind` : 0 papier, 1 vermillon, 2 or. Renvoie vrai s'il est cliqué.
    pub fn button(&mut self, r: Rect, label: &str, size: f32, kind: u8, enabled: bool) -> bool {
        let hov = self.hover(r) && enabled;
        let (fill, fg) = match kind {
            1 => (RED, WHITE),
            2 => (GOLD, INK),
            _ => (PAPER, INK),
        };
        let fill = if !enabled { [0.72, 0.68, 0.6, 1.0] } else if hov { mix(fill, WHITE, 0.22) } else { fill };
        let radius = (r.h * 0.32).min(14.0);
        self.shadow(r, radius, 6.0, 0.35);
        self.rrect(r, radius, fill, INK, 2.5, 0.12);
        let f = if kind == 1 { TITLE } else { BODY };
        self.text_in(f, r, size, if enabled { fg } else { INK_SOFT }, label);
        hov && self.clicked(r)
    }

    /// Interrupteur ; renvoie vrai s'il est cliqué.
    pub fn toggle(&mut self, r: Rect, on: bool) -> bool {
        let hov = self.hover(r);
        self.rrect(r, r.h * 0.5, if on { JADE } else { [0.7, 0.64, 0.55, 1.0] }, INK, 2.0, 0.1);
        let kx = if on { r.x + r.w - r.h * 0.5 } else { r.x + r.h * 0.5 };
        let k = Rect::new(kx - r.h * 0.5 + 3.0, r.y + 3.0, r.h - 6.0, r.h - 6.0);
        self.rrect(k, k.h * 0.5, if hov { WHITE } else { PAPER }, INK, 1.5, 0.1);
        self.clicked(r)
    }
}
