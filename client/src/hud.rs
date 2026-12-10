//! Interface de jeu : barres de vie, panneau du champion, boutique, menus, paramètres.
use crate::font::{BODY, TITLE};
use crate::scene::{bar_height, team_col};
use crate::settings::{Settings, PAN_SPEEDS, RENDER_SCALES, UI_SCALES};
use crate::ui::*;
use crate::view::View;
use glam::{Mat4, Vec2, Vec3};
use shared::defs::*;
use shared::map::{MapDef, MAP_COUNT};
use shared::proto::*;
use shared::*;

/// Action demandée par l'interface, traitée par la boucle principale.
pub enum Act {
    Level(u8),
    ToggleShop,
    UsePotion,
    /// Passe en mode pose de balise (ou l'annule).
    Ward,
    Buy(u8),
    Sell(u8),
    ShopSelect(u8),
    ShopTab(u8),
    ShopClass(u8),
    ShopPage(i32),
    /// Déclenche l'effet actif d'un emplacement d'inventaire.
    UseItem(u8),
    Champ(usize),
    Map(usize),
    Play,
    Cancel,
    Settings(bool),
    Toggle(usize),
    Step(u8, i32),
    Pause(bool),
    ToMenu,
    Quit,
}

pub struct HudState<'a> {
    pub shop_open: bool,
    pub shop_sel: u8,
    /// Onglet (0 conseillés, puis 1 + palier), classe filtrée (0 : toutes) et page de la boutique.
    pub shop_tab: u8,
    pub shop_class: u8,
    pub shop_page: usize,
    pub pause: bool,
    pub settings: bool,
    pub score: bool,
    pub info: &'a str,
    pub ward_aim: bool,
}

struct Tip {
    title: String,
    sub: String,
    body: Vec<String>,
}

pub fn project(vp: &Mat4, p: Vec3, w: f32, h: f32) -> Option<Vec2> {
    let c = *vp * p.extend(1.0);
    if c.w <= 0.01 {
        None
    } else {
        Some(Vec2::new((c.x / c.w * 0.5 + 0.5) * w, (0.5 - c.y / c.w * 0.5) * h))
    }
}

fn fmt_time(t: f32) -> String {
    format!("{:02}:{:02}", (t / 60.0) as u32, (t % 60.0) as u32)
}

fn cdef(i: u8) -> &'static ChampDef {
    &CHAMPS[(i as usize).min(CHAMPS.len() - 1)]
}

fn team_c(team: u8) -> Color {
    match team {
        0 => [0.3, 0.6, 1.0, 1.0],
        1 => [1.0, 0.38, 0.3, 1.0],
        _ => rgb(team_col(team), 1.0),
    }
}

/// Décalage qui désigne une illustration d'objet au lieu d'un pictogramme.
const ART: usize = 1000;
/// Objets qui ont une illustration dans l'atlas.
const ITEM_ART: [bool; 256] = include!("../../assets/ui/objets_presents.in");

fn item_info(id: u8) -> (&'static str, usize, [f32; 3]) {
    if id == POTION_ID {
        ("Potion de soin", IC_POTION, [0.9, 0.3, 0.3])
    } else {
        let d = &ITEMS[(id as usize).min(ITEMS.len() - 1)];
        let i = (id as usize).min(ITEMS.len() - 1);
        (d.name, if ITEM_ART[i] { ART + i } else { d.icon as usize }, d.color)
    }
}

/// Couleur du liseré selon le palier de l'objet.
fn tier_color(id: u8) -> Color {
    if id == POTION_ID {
        return [0.55, 0.44, 0.34, 1.0];
    }
    match ITEMS[(id as usize).min(ITEMS.len() - 1)].tier {
        3 => GOLD,
        2 => [0.62, 0.72, 0.9, 1.0],
        4 => JADE,
        5 => [0.95, 0.55, 0.6, 1.0],
        _ => [0.72, 0.6, 0.46, 1.0],
    }
}

fn item_cost(items: &[u8], id: u8) -> f32 {
    if id == POTION_ID {
        POTION_COST
    } else {
        combine_cost(items, id).0
    }
}

/// Objets conseillés pour un champion : son équipement type et tous ses composants.
fn recommended(def: u8) -> Vec<u8> {
    fn add(v: &mut Vec<u8>, it: u8) {
        if !v.contains(&it) {
            v.push(it);
        }
        for &c in ITEMS[it as usize].from {
            add(v, c);
        }
    }
    let mut v = Vec::new();
    for &it in cdef(def).build {
        add(&mut v, it);
    }
    v.sort_by(|a, b| ITEMS[*b as usize].cost.partial_cmp(&ITEMS[*a as usize].cost).unwrap_or(std::cmp::Ordering::Equal));
    v
}

/// Case arrondie contenant une icône dessinée.
fn tile(ui: &mut Ui, r: Rect, icon: usize, tint: [f32; 3], grey: f32, border: Color) {
    if icon >= ART {
        // Illustration peinte : elle remplit la case, sous le liseré de palier.
        let k = 1.0 - grey * 0.35;
        ui.rrect(r, r.w * 0.2, [0.16, 0.1, 0.08, 1.0], border, 0.0, 0.0);
        ui.item_art(r, icon - ART, r.w * 0.2, [k, k, k, 1.0], grey);
        ui.rrect(r, r.w * 0.2, NONE, border, 2.0, 0.0);
        return;
    }
    let bg = mix(mix(PAPER, rgb(tint, 1.0), 0.38), [0.5, 0.46, 0.42, 1.0], grey * 0.7);
    ui.rrect(r, r.w * 0.2, bg, border, 2.0, 0.14);
    ui.icon(r.grow(-r.w * 0.07), icon, [1.0, 1.0, 1.0, 1.0 - grey * 0.35], grey);
}

fn empty_slot(ui: &mut Ui, r: Rect) {
    ui.rrect(r, r.w * 0.2, [0.8, 0.72, 0.58, 1.0], [0.55, 0.44, 0.34, 1.0], 1.5, -0.1);
}

fn key_badge(ui: &mut Ui, r: Rect, key: &str) {
    let b = Rect::new(r.x - 4.0, r.y - 5.0, 18.0, 16.0);
    ui.rrect(b, 6.0, INK, INK, 0.0, 0.0);
    ui.text_in(BODY, b, 10.5, PAPER, key);
}

fn draw_tip(ui: &mut Ui, t: &Tip) {
    let tw = 300.0;
    let mut lines: Vec<String> = Vec::new();
    for b in &t.body {
        lines.extend(Ui::wrap(BODY, b, 12.5, tw - 28.0));
    }
    let th = 52.0 + lines.len() as f32 * 17.0 + if t.sub.is_empty() { -16.0 } else { 0.0 };
    let x = (ui.mouse.x + 16.0).min(ui.w - tw - 8.0).max(6.0);
    let y = (ui.mouse.y - th - 12.0).max(6.0);
    let r = Rect::new(x, y, tw, th);
    ui.shadow(r, 12.0, 12.0, 0.4);
    ui.rrect(r, 12.0, PAPER, INK, 2.5, 0.05);
    ui.title(x + 14.0, y + 13.0, 15.0, RED, &t.title);
    let mut ty = y + 34.0;
    if !t.sub.is_empty() {
        ui.text(x + 14.0, ty, 11.5, INK_SOFT, &t.sub);
        ty += 18.0;
    }
    for l in &lines {
        ui.text(x + 14.0, ty, 12.5, INK, l);
        ty += 17.0;
    }
}

// ---------------------------------------------------------------- disposition

const PW: f32 = 676.0;
const PH: f32 = 114.0;

fn panel_origin(w: f32, h: f32) -> (f32, f32) {
    ((w - PW) * 0.5, h - PH - 8.0)
}
fn ability_rect(i: usize, w: f32, h: f32) -> Rect {
    let (x0, y0) = panel_origin(w, h);
    Rect::new(x0 + 116.0 + i as f32 * 58.0, y0 + 10.0, 52.0, 52.0)
}
fn summoner_rect(i: usize, w: f32, h: f32) -> Rect {
    let (x0, y0) = panel_origin(w, h);
    Rect::new(x0 + 356.0 + i as f32 * 44.0, y0 + 16.0, 40.0, 40.0)
}
fn potion_rect(w: f32, h: f32) -> Rect {
    let (x0, y0) = panel_origin(w, h);
    Rect::new(x0 + 448.0, y0 + 16.0, 40.0, 40.0)
}
fn item_rect(i: usize, w: f32, h: f32) -> Rect {
    let (x0, y0) = panel_origin(w, h);
    Rect::new(x0 + 502.0 + (i % 3) as f32 * 40.0, y0 + 9.0 + (i / 3) as f32 * 40.0, 36.0, 36.0)
}
fn ward_rect(w: f32, h: f32) -> Rect {
    let (x0, y0) = panel_origin(w, h);
    Rect::new(x0 + 628.0, y0 + 29.0, 36.0, 36.0)
}
pub fn minimap_rect(map: &MapDef, w: f32, h: f32) -> Rect {
    let size = map.max - map.min;
    let aspect = size.y / size.x;
    let mut mw = 290.0;
    let mut mh = mw * aspect;
    if mh > 196.0 {
        mh = 196.0;
        mw = mh / aspect;
    }
    Rect::new(w - mw - 16.0, h - mh - 16.0, mw, mh)
}

// ---------------------------------------------------------------- monde

pub fn draw_world(ui: &mut Ui, view: &View, vp: &Mat4) {
    let (w, h) = (ui.w, ui.h);
    for u in view.units.values() {
        if !u.alive() {
            continue;
        }
        let Some(sp) = project(vp, Vec3::new(u.pos.x, bar_height(u.s.kind), u.pos.y), w, h) else { continue };
        if sp.x < -100.0 || sp.x > w + 100.0 || sp.y < -50.0 || sp.y > h + 50.0 {
            continue;
        }
        let ally = u.s.team as usize == view.team;
        let (bw, bh) = match u.s.kind {
            Kind::Champion => (104.0, 13.0),
            Kind::Minion(MinionKind::Super) | Kind::Minion(MinionKind::Siege) => (52.0, 8.0),
            Kind::Minion(_) | Kind::Monster(MonsterKind::Small) => (38.0, 7.0),
            Kind::Monster(MonsterKind::Big) => (62.0, 9.0),
            Kind::Monster(MonsterKind::Epic) => (130.0, 13.0),
            Kind::Tower | Kind::Inhibitor => (92.0, 11.0),
            Kind::Nexus => (134.0, 13.0),
        };
        let r = Rect::new(sp.x - bw * 0.5, sp.y - bh, bw, bh);
        let locked = u.s.kind.is_structure() && !u.has(F_TARGETABLE);
        let fg: Color = if locked {
            [0.62, 0.6, 0.58, 1.0]
        } else if u.s.team == NEUTRAL {
            [1.0, 0.72, 0.25, 1.0]
        } else if u.s.kind == Kind::Champion && ally {
            HP
        } else if ally {
            [0.35, 0.65, 1.0, 1.0]
        } else {
            [0.96, 0.33, 0.26, 1.0]
        };
        let total = (u.s.max_hp + u.s.shield).max(1.0);
        ui.bar(r, u.s.hp / total, fg, [0.2, 0.13, 0.1, 0.92]);
        if u.s.shield > 0.0 {
            let x = r.x + 1.5 + (bw - 3.0) * (u.s.hp / total).clamp(0.0, 1.0);
            ui.rrect(Rect::new(x, r.y + 1.5, (bw - 3.0) * (u.s.shield / total).clamp(0.0, 1.0), bh - 3.0), 3.0, WHITE, NONE, 0.0, 0.0);
        }
        if let Some(c) = view.champs.iter().find(|c| u.s.kind == Kind::Champion && c.unit == u.s.id) {
            let mut hp = 250.0;
            while hp < u.s.max_hp {
                ui.rect(Rect::new(r.x + 1.5 + (bw - 3.0) * hp / total, r.y + 2.0, 1.0, bh * 0.45), [0.1, 0.05, 0.03, 0.55]);
                hp += 250.0;
            }
            ui.bar(Rect::new(r.x + 6.0, r.y + bh - 1.0, bw - 12.0, 7.0), c.mana / c.max_mana.max(1.0), MANA, [0.2, 0.13, 0.1, 0.92]);
            let lv = Rect::new(r.x - 20.0, r.y - 4.0, 22.0, 22.0);
            ui.rrect(lv, 11.0, rgb(team_col(u.s.team), 1.0), INK, 2.0, 0.15);
            ui.text_in(BODY, lv, 12.0, WHITE, &c.level.to_string());
            ui.outlined(TITLE, sp.x, r.y - 16.0, 13.0, WHITE, INK, 0.5, cdef(c.def).name);
        }
        if locked {
            ui.outlined(BODY, sp.x, r.y - 14.0, 11.0, [0.9, 0.88, 0.82, 1.0], INK, 0.5, "protégé");
        }
    }
    for t in &view.texts {
        let Some(sp) = project(vp, Vec3::new(t.pos.x, 2.4 + t.t * 1.6, t.pos.y), w, h) else { continue };
        let a = (1.0 - (t.t - 0.6).max(0.0) / 0.5).clamp(0.0, 1.0);
        let pop = 1.0 + (0.15 - t.t).max(0.0) * 2.5;
        let s = if t.big { 26.0 } else { 16.0 } * pop;
        let txt = if t.big { format!("{}!", t.text) } else { t.text.clone() };
        ui.outlined(TITLE, sp.x, sp.y, s, rgb(t.color, a), INK, 0.5, &txt);
    }
}

// ---------------------------------------------------------------- HUD

fn ability_tip(c: &ChampSnap, slot: usize) -> Tip {
    let a = &cdef(c.def).abilities[slot];
    let r = (c.ranks[slot].max(1) - 1) as usize;
    let mut body = vec![a.desc.to_string()];
    if a.dmg.base[0] > 0.0 {
        let mut s = format!("Dégâts {} : {:.0}", if a.dmg.magic { "magiques" } else { "physiques" }, a.dmg.base[r]);
        if a.dmg.ad > 0.0 {
            s += &format!(" + {:.0}% AD", a.dmg.ad * 100.0);
        }
        if a.dmg.ap > 0.0 {
            s += &format!(" + {:.0}% AP", a.dmg.ap * 100.0);
        }
        s += &format!(" (= {:.0})", a.dmg.base[r] + a.dmg.ad * c.ad + a.dmg.ap * c.ap);
        body.push(s);
    }
    Tip { title: a.name.to_string(), sub: format!("[{}]  rang {}/{}  ·  {:.0} mana  ·  {:.1} s", KEY_NAMES[slot], c.ranks[slot], a.max_rank, a.cost[r], a.cd[r] * 100.0 / (100.0 + c.haste)), body }
}

fn item_tip(items: &[u8], item: u8, sell: bool) -> Tip {
    if item == POTION_ID {
        return Tip { title: "Potion de soin".into(), sub: format!("{:.0} or  ·  touche 1", POTION_COST), body: vec!["Rend 150 PV en 15 secondes. 5 maximum.".into()] };
    }
    let d = &ITEMS[item as usize];
    let mut body = Vec::new();
    let st = d.stats.describe();
    if !st.is_empty() {
        body.push(st);
    }
    body.extend(d.fx.iter().map(|f| f.0.describe(f.1)));
    if !d.from.is_empty() {
        let names: Vec<&str> = d.from.iter().map(|&f| ITEMS[f as usize].name).collect();
        body.push(format!("Recette : {}", names.join(" + ")));
    }
    let kind = format!("{} · {}", TIER_NAMES[d.tier as usize], CLASS_NAMES[d.class as usize]);
    let sub = if sell { format!("{}  ·  clic droit, boutique ouverte : vendre {:.0} or", kind, d.cost * 0.7) } else { format!("{}  ·  {:.0} or", kind, combine_cost(items, item).0) };
    Tip { title: d.name.to_string(), sub, body }
}

pub fn can_shop(view: &View) -> bool {
    let c = view.me();
    !c.alive || view.my_unit().map_or(false, |u| u.pos.distance(view.map.fountains[view.team.min(1)]) < SHOP_RANGE)
}

/// Dessine le HUD. Renvoie la portée à afficher autour du champion (sort survolé).
pub fn draw_hud(ui: &mut Ui, view: &View, st: &HudState, cfg: &mut Settings, acts: &mut Vec<Act>) -> Option<f32> {
    let (w, h) = (ui.w, ui.h);
    let c = view.me();
    let def = cdef(c.def);
    let mut range_ring = None;
    let mut tip: Option<Tip> = None;
    let (x0, y0) = panel_origin(w, h);
    let (hp, max_hp, shield) = view.my_unit().map_or((0.0, 1.0, 0.0), |u| (u.s.hp, u.s.max_hp, u.s.shield));

    // Une fenêtre modale bloque le HUD situé dessous.
    let modal = st.pause || st.settings || view.winner.is_some();
    let saved = (ui.mouse, ui.lclick, ui.rclick);
    if modal {
        ui.mouse = Vec2::new(-9999.0, -9999.0);
        ui.lclick = false;
        ui.rclick = false;
    }

    // ---- Bandeau du haut : éliminations et chronomètre
    let top = Rect::new(w * 0.5 - 150.0, 8.0, 300.0, 40.0);
    ui.shadow(top, 20.0, 10.0, 0.35);
    ui.rrect(top, 20.0, WOOD_D, INK, 2.5, 0.15);
    let clock = Rect::new(w * 0.5 - 46.0, 13.0, 92.0, 30.0);
    ui.rrect(clock, 15.0, PAPER, INK, 2.0, 0.06);
    ui.text_in(TITLE, clock, 17.0, INK, &fmt_time(view.time));
    let kills = |t: u8| view.champs.iter().filter(|c| c.team == t).map(|c| c.kills).sum::<u32>();
    ui.icon(Rect::new(top.x + 12.0, 14.0, 28.0, 28.0), IC_SWORDS, WHITE, 0.0);
    ui.label(TITLE, top.x + 68.0, 20.0, 20.0, team_c(0), 0.5, &kills(0).to_string());
    ui.icon(Rect::new(top.x + top.w - 40.0, 14.0, 28.0, 28.0), IC_SWORDS, WHITE, 0.0);
    ui.label(TITLE, top.x + top.w - 68.0, 20.0, 20.0, team_c(1), 0.5, &kills(1).to_string());
    ui.hover(top);

    // ---- En haut à droite : score personnel, paramètres, FPS
    let gear = Rect::new(w - 46.0, 8.0, 38.0, 38.0);
    let gh = ui.hover(gear);
    ui.shadow(gear, 12.0, 6.0, 0.3);
    ui.rrect(gear, 12.0, if gh { WHITE } else { PAPER }, INK, 2.5, 0.1);
    ui.icon(gear.grow(-4.0), IC_GEAR, WHITE, 0.0);
    if ui.clicked(gear) {
        acts.push(Act::Pause(true));
    }
    let pill = |ui: &mut Ui, x: f32, pw: f32, icon: usize, txt: &str| {
        let r = Rect::new(x, 11.0, pw, 32.0);
        ui.dark(r, 16.0);
        ui.icon(Rect::new(x + 5.0, 14.0, 26.0, 26.0), icon, WHITE, 0.0);
        ui.text(x + 36.0, 21.0, 13.5, PAPER, txt);
    };
    pill(ui, w - 146.0, 92.0, IC_MINION, &c.cs.to_string());
    pill(ui, w - 262.0, 108.0, IC_SKULL, &format!("{} / {}", c.kills, c.deaths));
    if cfg.show_fps {
        ui.outlined(BODY, w - 10.0, 54.0, 11.0, [0.95, 0.93, 0.85, 0.95], INK, 1.0, st.info);
    }

    // ---- Autels et fil d'événements
    let mut feed_y = 58.0;
    if !view.altars.is_empty() {
        let lock = view.altars.iter().map(|a| a.lock).fold(0.0f32, f32::max);
        let state = if view.altars.iter().all(|a| a.owner == 2) && lock > 0.0 {
            format!("ouverture dans {:.0} s", lock)
        } else if view.altars.iter().any(|a| a.lock <= 0.0) {
            "restez sur un autel libre pour le capturer".to_string()
        } else {
            format!("scellés {:.0} s", lock)
        };
        let tw = crate::font::width(BODY, &state, 12.0);
        let n = view.altars.len() as f32;
        let r = Rect::new(w * 0.5 - (tw + n * 28.0 + 30.0) * 0.5, 54.0, tw + n * 28.0 + 30.0, 28.0);
        ui.dark(r, 14.0);
        for (k, a) in view.altars.iter().enumerate() {
            let tint = if a.owner < 2 { team_c(a.owner) } else { [0.8, 0.78, 0.74, 1.0] };
            ui.icon(Rect::new(r.x + 8.0 + k as f32 * 28.0, 56.0, 24.0, 24.0), IC_TORII, tint, if a.owner < 2 { 0.0 } else { 1.0 });
        }
        ui.text(r.x + 14.0 + n * 28.0, 63.0, 12.0, PAPER, &state);
        feed_y = 90.0;
    }
    for (i, (msg, t)) in view.feed.iter().rev().enumerate() {
        let a = t.min(1.0);
        let tw = crate::font::width(BODY, msg, 14.0);
        let r = Rect::new(w * 0.5 - tw * 0.5 - 16.0, feed_y + i as f32 * 32.0, tw + 32.0, 27.0);
        ui.rrect(r, 13.5, [0.16, 0.1, 0.08, 0.8 * a], [0.98, 0.76, 0.24, a], 1.5, 0.0);
        ui.text_in(BODY, r, 14.0, alpha(PAPER, a), msg);
    }

    // ---- Équipes (en haut à gauche)
    let mut ty = 8.0;
    for team in 0..2u8 {
        for (k, ch) in view.champs.iter().enumerate().filter(|(_, ch)| ch.team == team) {
            let d = cdef(ch.def);
            let r = Rect::new(8.0, ty, 216.0, 32.0);
            let me = k == view.slot;
            ui.hover(r);
            ui.rrect(r, 16.0, [0.16, 0.1, 0.08, 0.8], if me { GOLD } else { [0.1, 0.06, 0.05, 0.9] }, if me { 2.0 } else { 1.5 }, 0.0);
            ui.portrait(r.x + 16.0, r.y + 16.0, 14.0, ch.def as usize, mix(rgb(d.color, 1.0), WHITE, 0.45), team_c(team), if ch.alive { 0.0 } else { 1.0 });
            ui.text(r.x + 36.0, r.y + 7.0, 12.0, team_c(team), d.name);
            ui.text(r.x + 36.0, r.y + 20.0, 9.5, [0.85, 0.8, 0.7, 1.0], &format!("niv. {}   {}/{}", ch.level, ch.kills, ch.deaths));
            if ch.alive && !view.units.contains_key(&ch.unit) {
                ui.text_r(r.x + r.w - 12.0, r.y + 12.0, 10.5, [0.7, 0.66, 0.6, 1.0], "hors de vue");
            } else if ch.alive {
                let (uhp, umax) = view.units.get(&ch.unit).map_or((0.0, 1.0), |u| (u.s.hp, u.s.max_hp));
                ui.bar(Rect::new(r.x + 122.0, r.y + 11.0, 84.0, 10.0), uhp / umax, if ch.team as usize == view.team { HP } else { [0.96, 0.33, 0.26, 1.0] }, [0.08, 0.05, 0.04, 1.0]);
            } else {
                ui.text_r(r.x + r.w - 12.0, r.y + 12.0, 10.5, [1.0, 0.6, 0.5, 1.0], &format!("{:.0} s", ch.respawn.max(0.0)));
            }
            ty += 35.0;
        }
        ty += 6.0;
    }

    // ---- Panneau principal
    let pr = Rect::new(x0, y0, PW, PH);
    ui.panel(pr, 22.0);
    let (pcx, pcy) = (x0 + 58.0, y0 + 54.0);
    ui.portrait(pcx, pcy, 40.0, c.def as usize, mix(rgb(def.color, 1.0), WHITE, 0.45), INK, if c.alive { 0.0 } else { 1.0 });
    ui.ring(pcx, pcy, 47.0, 6.0, 1.0, [0.3, 0.2, 0.16, 0.35]);
    ui.ring(pcx, pcy, 47.0, 6.0, if c.level >= 18 { 1.0 } else { c.xp / xp_need(c.level) }, XP);
    let lv = Rect::new(pcx + 18.0, pcy + 22.0, 28.0, 28.0);
    ui.rrect(lv, 14.0, INK, GOLD, 2.0, 0.0);
    ui.text_in(TITLE, lv, 14.0, GOLD, &c.level.to_string());
    ui.label(TITLE, pcx, y0 + PH - 13.0, 11.0, INK, 0.5, def.name);

    // Vie et mana
    let hb = Rect::new(x0 + 116.0, y0 + 69.0, 372.0, 18.0);
    let total = (max_hp + shield).max(1.0);
    ui.bar(hb, hp / total, HP, [0.25, 0.17, 0.13, 1.0]);
    if shield > 0.0 {
        ui.rrect(Rect::new(hb.x + 1.5 + (hb.w - 3.0) * hp / total, hb.y + 1.5, (hb.w - 3.0) * shield / total, hb.h - 3.0), 4.0, WHITE, NONE, 0.0, 0.0);
    }
    ui.outlined(BODY, hb.cx(), hb.y + 4.5, 11.5, WHITE, INK, 0.5, &format!("{:.0} / {:.0}", hp.max(0.0), max_hp));
    let mb = Rect::new(x0 + 116.0, y0 + 91.0, 372.0, 14.0);
    ui.bar(mb, c.mana / c.max_mana.max(1.0), MANA, [0.25, 0.17, 0.13, 1.0]);
    ui.outlined(BODY, mb.cx(), mb.y + 3.0, 10.0, WHITE, INK, 0.5, &format!("{:.0} / {:.0}", c.mana, c.max_mana));

    // Sorts
    for i in 0..4 {
        let a = &def.abilities[i];
        let r = ability_rect(i, w, h);
        let rank = c.ranks[i];
        let ready = rank > 0 && c.cds[i] <= 0.0;
        tile(ui, r, IC_ABILITY + (c.def as usize % 4) * 4 + i, a.color, if rank > 0 { 0.0 } else { 1.0 }, if ready { GOLD_D } else { INK });
        if rank > 0 {
            let cost = a.cost[(rank - 1) as usize];
            if c.cds[i] > 0.0 {
                let full = a.cd[(rank - 1) as usize] * 100.0 / (100.0 + c.haste);
                ui.wipe(r, r.w * 0.2, c.cds[i] / full.max(0.1), [0.1, 0.06, 0.05, 0.72]);
                let txt = if c.cds[i] < 10.0 { format!("{:.1}", c.cds[i]) } else { format!("{:.0}", c.cds[i]) };
                ui.outlined(TITLE, r.cx(), r.cy() - 7.0, 18.0, WHITE, INK, 0.5, &txt);
            } else if c.mana < cost {
                ui.rrect(r, r.w * 0.2, [0.1, 0.25, 0.7, 0.5], NONE, 0.0, 0.0);
            }
        }
        key_badge(ui, r, KEY_NAMES[i]);
        for k in 0..a.max_rank {
            let px = r.cx() - a.max_rank as f32 * 4.5 + k as f32 * 9.0 + 1.0;
            ui.rrect(Rect::new(px, r.y + r.h - 4.0, 7.0, 7.0), 3.5, if k < rank { GOLD } else { [0.6, 0.52, 0.42, 1.0] }, INK, 1.2, 0.0);
        }
        if c.skill_points > 0 {
            let max = if i == 3 { (c.level >= 6) as u8 + (c.level >= 11) as u8 + (c.level >= 16) as u8 } else { 5.min(((c.level + 1) / 2) as u8) };
            if rank < max {
                let lr = Rect::new(r.cx() - 15.0, r.y - 36.0, 30.0, 26.0);
                if ui.button(lr, "+", 17.0, 2, true) {
                    acts.push(Act::Level(i as u8));
                }
            }
        }
        if ui.hover(r) {
            tip = Some(ability_tip(c, i));
            range_ring = Some(a.range());
        }
    }
    if c.skill_points > 0 {
        let r = ability_rect(0, w, h);
        ui.outlined(BODY, r.x + 114.0, r.y - 56.0, 12.0, GOLD, INK, 0.5, "Point de sort disponible : Ctrl + touche, ou cliquez sur +");
    }
    // Sorts d'invocateur
    let keys = ["D", "F"];
    for i in 0..2 {
        let r = summoner_rect(i, w, h);
        tile(ui, r, IC_BLINK + i, [[1.0, 0.85, 0.3], [0.4, 0.85, 0.45]][i], 0.0, INK);
        if c.sum_cds[i] > 0.0 {
            ui.wipe(r, r.w * 0.2, c.sum_cds[i] / SUMMONER_CD[i], [0.1, 0.06, 0.05, 0.72]);
            ui.outlined(TITLE, r.cx(), r.cy() - 5.5, 14.0, WHITE, INK, 0.5, &format!("{:.0}", c.sum_cds[i]));
        }
        key_badge(ui, r, keys[i]);
        if ui.hover(r) {
            tip = Some(Tip { title: SUMMONER_NAMES[i].to_string(), sub: format!("[{}]  ·  recharge {:.0} s", keys[i], SUMMONER_CD[i]), body: vec![SUMMONER_DESC[i].to_string()] });
        }
    }
    // Potion
    let pr2 = potion_rect(w, h);
    tile(ui, pr2, IC_POTION, [0.95, 0.4, 0.4], if c.potions > 0 { 0.0 } else { 1.0 }, INK);
    if c.potion_t > 0.0 {
        ui.wipe(pr2, pr2.w * 0.2, c.potion_t / 15.0, [0.2, 0.8, 0.3, 0.45]);
    }
    key_badge(ui, pr2, "1");
    let cnt = Rect::new(pr2.x + pr2.w - 14.0, pr2.y + pr2.h - 13.0, 18.0, 17.0);
    ui.rrect(cnt, 8.0, PAPER, INK, 1.5, 0.0);
    ui.text_in(BODY, cnt, 10.5, INK, &c.potions.to_string());
    if ui.clicked(pr2) {
        acts.push(Act::UsePotion);
    }
    if ui.hover(pr2) {
        tip = Some(item_tip(&c.items, POTION_ID, false));
    }

    // Inventaire
    for i in 0..6 {
        let r = item_rect(i, w, h);
        match c.items.get(i) {
            Some(&it) => {
                let (_, icon, col) = item_info(it);
                tile(ui, r, icon, col, 0.0, tier_color(it));
                if ITEMS[it as usize].active().is_some() {
                    // Objet à effet actif : touche 2 ou 3 (dans l'ordre de l'inventaire), ou clic.
                    let nth = c.items[..i].iter().filter(|&&o| ITEMS[o as usize].active().is_some()).count();
                    let cd = c.item_cds.get(i).copied().unwrap_or(0.0);
                    if cd > 0.0 {
                        let full = ITEMS[it as usize].active().map_or(60.0, |a| a.0.cooldown());
                        ui.wipe(r, r.w * 0.2, cd / full, [0.1, 0.06, 0.05, 0.72]);
                        ui.outlined(TITLE, r.cx(), r.cy() - 5.0, 12.0, WHITE, INK, 0.5, &format!("{:.0}", cd));
                    }
                    if nth < 2 {
                        key_badge(ui, r, ["2", "3"][nth]);
                    }
                    if !st.shop_open && ui.clicked(r) {
                        acts.push(Act::UseItem(i as u8));
                    }
                }
                if ui.hover(r) {
                    tip = Some(item_tip(&c.items, it, true));
                }
                if st.shop_open && ui.rclicked(r) {
                    acts.push(Act::Sell(i as u8));
                }
            }
            None => empty_slot(ui, r),
        }
    }
    // Septième case : la balise de vision
    let wr = ward_rect(w, h);
    ui.rect(Rect::new(wr.x - 7.0, y0 + 12.0, 1.5, 72.0), [0.5, 0.38, 0.28, 0.35]);
    if st.ward_aim {
        ui.rrect(wr.grow(4.0), 11.0, GOLD, GOLD_D, 2.0, 0.0);
    }
    tile(ui, wr, IC_WARD, [0.95, 0.8, 0.35], if c.wards > 0 { 0.0 } else { 1.0 }, INK);
    if c.wards < WARD_MAX {
        ui.wipe(wr, wr.w * 0.2, c.ward_cd / WARD_CD, [0.1, 0.06, 0.05, if c.wards == 0 { 0.6 } else { 0.25 }]);
        if c.wards == 0 {
            ui.outlined(TITLE, wr.cx(), wr.cy() - 5.0, 13.0, WHITE, INK, 0.5, &format!("{:.0}", c.ward_cd.max(0.0)));
        }
    }
    key_badge(ui, wr, "4");
    let wc = Rect::new(wr.x + wr.w - 14.0, wr.y + wr.h - 13.0, 18.0, 17.0);
    ui.rrect(wc, 8.0, PAPER, INK, 1.5, 0.0);
    ui.text_in(BODY, wc, 10.5, INK, &c.wards.to_string());
    ui.label(BODY, wr.cx(), wr.y + wr.h + 9.0, 8.5, INK_SOFT, 0.5, "balise");
    if ui.clicked(wr) {
        acts.push(Act::Ward);
    }
    if ui.hover(wr) {
        tip = Some(Tip {
            title: "Balise de vision".into(),
            sub: format!("[4]  ·  {} en réserve  ·  recharge {:.0} s", c.wards, WARD_CD),
            body: vec![
                format!("Pose une lanterne de guet qui révèle les alentours pendant {:.0} secondes, même dans les hautes herbes où elle se trouve.", WARD_LIFE),
                format!("Touche 4 : pose sous le curseur. Clic sur la case, puis clic sur le terrain. {} balises posées au maximum.", WARD_LIMIT),
            ],
        });
    }
    if st.ward_aim {
        ui.outlined(TITLE, w * 0.5, y0 - 30.0, 14.0, GOLD, INK, 0.5, "Cliquez sur le terrain pour poser la balise  ·  clic droit ou Échap pour annuler");
    }
    let sb = Rect::new(x0 + 502.0, y0 + 89.0, 116.0, 20.0);
    let sh = ui.hover(sb);
    ui.rrect(sb, 10.0, if sh { mix(GOLD, WHITE, 0.3) } else { GOLD }, INK, 2.0, 0.14);
    ui.icon(Rect::new(sb.x + 3.0, sb.y - 2.0, 24.0, 24.0), IC_GOLD, WHITE, 0.0);
    ui.label(TITLE, sb.x + 30.0, sb.y + 5.5, 12.5, INK, 0.0, &format!("{:.0}", c.gold));
    ui.text_r(sb.x + sb.w - 8.0, sb.y + 6.0, 9.5, WOOD_D, "boutique P");
    if ui.clicked(sb) {
        acts.push(Act::ToggleShop);
    }

    // ---- Statistiques
    let sr = Rect::new(8.0, h - 142.0, 188.0, 134.0);
    ui.panel(sr, 16.0);
    let stats = [
        ("Attaque", format!("{:.0}", c.ad)),
        ("Puissance", format!("{:.0}", c.ap)),
        ("Armure", format!("{:.0}", c.armor)),
        ("Rés. magique", format!("{:.0}", c.mr)),
        ("Vit. d'attaque", format!("{:.2}", c.atk_speed)),
        ("Vitesse", format!("{:.0}", c.move_speed * 100.0)),
        ("Critique", format!("{:.0} %", c.crit * 100.0)),
        ("Accélération", format!("{:.0}", c.haste)),
    ];
    for (i, (name, val)) in stats.iter().enumerate() {
        let y = sr.y + 13.0 + i as f32 * 14.5;
        ui.text(sr.x + 14.0, y, 11.0, INK_SOFT, name);
        ui.label(TITLE, sr.x + sr.w - 14.0, y, 11.0, INK, 1.0, val);
    }

    // ---- Minicarte
    let map = view.map;
    let mr = minimap_rect(map, w, h);
    let frame = mr.grow(8.0);
    ui.hover(frame);
    ui.shadow(frame, 14.0, 12.0, 0.4);
    ui.rrect(frame, 14.0, WOOD, INK, 2.5, 0.2);
    ui.rrect(mr.grow(2.0), 6.0, [0.3, 0.5, 0.36, 1.0], INK, 2.0, 0.0);
    let msize = map.max - map.min;
    let mm = |p: Vec2| Vec2::new(mr.x + (p.x - map.min.x) / msize.x * mr.w, mr.y + (p.y - map.min.y) / msize.y * mr.h);
    let nav = &map.nav;
    let (cw, chh) = (nav.cell / msize.x * mr.w, nav.cell / msize.y * mr.h);
    for y in 0..nav.h {
        let mut x = 0;
        while x < nav.w {
            if !nav.walk[y * nav.w + x] {
                x += 1;
                continue;
            }
            let start = x;
            while x < nav.w && nav.walk[y * nav.w + x] {
                x += 1;
            }
            let (rx, ry) = (mr.x + start as f32 * cw, mr.y + y as f32 * chh);
            let rw = ((x - start) as f32 * cw).min(mr.x + mr.w - rx);
            if ry < mr.y + mr.h && rw > 0.0 {
                ui.rect(Rect::new(rx, ry, rw, (chh + 0.5).min(mr.y + mr.h - ry)), [0.93, 0.85, 0.66, 1.0]);
            }
        }
    }
    for &(k, t) in &view.camp_timers {
        if let Some(camp) = map.camps.get(k as usize) {
            let epic = camp.monsters.iter().any(|m| m.0 == MonsterKind::Epic);
            if t >= 60.0 && !epic {
                continue;
            }
            let p = mm(camp.pos);
            let txt = if t >= 60.0 { format!("{}m", (t / 60.0).ceil() as u32) } else { format!("{:.0}", t) };
            ui.outlined(BODY, p.x, p.y - 4.0, 10.0, GOLD, INK, 0.5, &txt);
        }
    }
    for pass in 0..3 {
        for u in view.units.values() {
            if !u.alive() {
                continue;
            }
            let (order, size) = match u.s.kind {
                Kind::Minion(_) => (0, 4.0),
                Kind::Monster(MonsterKind::Epic) => (1, 9.0),
                Kind::Monster(_) => (0, 4.5),
                Kind::Champion => (2, 11.0),
                Kind::Nexus => (1, 11.0),
                _ => (1, 8.0),
            };
            if order != pass {
                continue;
            }
            let p = mm(u.pos);
            let col = if u.s.team == NEUTRAL { [1.0, 0.75, 0.25, 1.0] } else { team_c(u.s.team) };
            let r = Rect::new(p.x - size * 0.5, p.y - size * 0.5, size, size);
            let radius = if u.s.kind.is_structure() { 2.0 } else { size * 0.5 };
            let mine = u.s.id == c.unit;
            ui.rrect(r, radius, col, if mine { WHITE } else { INK }, if order == 0 { 0.8 } else { 1.6 }, 0.0);
        }
    }
    for wd in &view.wards {
        let p = mm(Vec2::new(wd.x, wd.z));
        ui.rrect(Rect::new(p.x - 3.5, p.y - 3.5, 7.0, 7.0), 2.0, GOLD, INK, 1.4, 0.0);
    }
    for (k, &(team, lane, t)) in view.inhib_respawn.iter().enumerate() {
        let lname = view.map.lane_names.get(lane as usize).copied().unwrap_or("");
        ui.outlined(BODY, frame.x + frame.w, frame.y - 16.0 - k as f32 * 15.0, 11.0, team_c(team), INK, 1.0, &format!("Inhibiteur {} ({}) : {}", TEAM_NAMES[(team as usize).min(1)], lname, fmt_time(t)));
    }

    // ---- Rappel, mort
    if c.recall > 0.0 {
        let r = Rect::new(w * 0.5 - 140.0, y0 - 44.0, 280.0, 18.0);
        ui.bar(r, 1.0 - c.recall / RECALL_TIME, [0.45, 0.8, 1.0, 1.0], [0.2, 0.13, 0.1, 0.92]);
        ui.outlined(TITLE, w * 0.5, r.y - 20.0, 14.0, WHITE, INK, 0.5, &format!("Rappel…  {:.1} s", c.recall));
    }
    if !c.alive && view.winner.is_none() {
        let r = Rect::new(w * 0.5 - 250.0, h * 0.28, 500.0, 92.0);
        ui.shadow(r, 20.0, 16.0, 0.45);
        ui.rrect(r, 20.0, [0.16, 0.1, 0.08, 0.9], RED, 2.5, 0.0);
        ui.icon(Rect::new(r.x + 18.0, r.y + 16.0, 60.0, 60.0), IC_SKULL, WHITE, 0.0);
        ui.title(r.x + 94.0, r.y + 22.0, 24.0, [1.0, 0.5, 0.42, 1.0], &format!("Réapparition dans {:.0} s", c.respawn.max(0.0)));
        ui.text(r.x + 94.0, r.y + 58.0, 13.0, PAPER, "La boutique reste ouverte pendant ce temps (touche P).");
    }

    if st.shop_open {
        draw_shop(ui, view, st, acts, &mut tip);
    }
    if st.score && !modal {
        draw_score(ui, view);
    } else if let Some(t) = &tip {
        draw_tip(ui, t);
    }

    // ---- Fenêtres modales
    if modal {
        ui.mouse = saved.0;
        ui.lclick = saved.1;
        ui.rclick = saved.2;
        ui.hot = true;
        ui.rect(Rect::new(0.0, 0.0, w, h), [0.1, 0.06, 0.04, 0.5]);
        if view.winner.is_some() {
            draw_gameover(ui, view, acts);
        } else if st.settings {
            draw_settings(ui, cfg, acts);
        } else {
            draw_pause(ui, acts);
        }
        ui.lclick = false;
        ui.rclick = false;
    }
    range_ring
}

// ---------------------------------------------------------------- boutique

fn seal(ui: &mut Ui, r: Rect, kanji: &str) {
    ui.rrect(r, r.w * 0.18, RED, [0.55, 0.12, 0.08, 1.0], 2.0, 0.1);
    ui.text_in(TITLE, r, r.h * 0.6 / kanji.chars().count().max(1).min(2) as f32 * if kanji.chars().count() > 1 { 1.5 } else { 1.0 }, WHITE, kanji);
}

pub const SHOP_PER_PAGE: usize = 32;

/// Objets affichés par un onglet de la boutique, classe filtrée comprise.
pub fn shop_list(def: u8, tab: u8, class: u8) -> Vec<u8> {
    if tab == 0 {
        return recommended(def);
    }
    let tier = [0u8, 1, 2, 3, 4, 5][(tab as usize - 1).min(5)];
    let mut v: Vec<u8> = (0..ITEMS.len() as u8).filter(|&i| ITEMS[i as usize].tier == tier && (class == 0 || ITEMS[i as usize].class == class - 1)).collect();
    if tier == 5 && class == 0 {
        v.insert(0, POTION_ID);
    }
    v.sort_by(|a, b| item_price(*a).partial_cmp(&item_price(*b)).unwrap_or(std::cmp::Ordering::Equal));
    v
}

fn item_price(id: u8) -> f32 {
    if id == POTION_ID {
        POTION_COST
    } else {
        ITEMS[id as usize].cost
    }
}

fn draw_shop(ui: &mut Ui, view: &View, st: &HudState, acts: &mut Vec<Act>, tip: &mut Option<Tip>) {
    let (w, h) = (ui.w, ui.h);
    let c = view.me();
    let r = Rect::new((w - 960.0) * 0.5, ((h - 560.0) * 0.5 - 56.0).max(50.0), 960.0, 560.0);
    ui.panel(r, 24.0);
    seal(ui, Rect::new(r.x + 18.0, r.y + 12.0, 42.0, 42.0), "店");
    ui.title(r.x + 72.0, r.y + 17.0, 24.0, INK, "Boutique");
    ui.text(r.x + 74.0, r.y + 43.0, 10.5, INK_SOFT, &format!("Marchand du sanctuaire  ·  {} objets", ITEMS.len() + 1));
    let open = can_shop(view);
    let gp = Rect::new(r.x + r.w - 214.0, r.y + 14.0, 150.0, 34.0);
    ui.rrect(gp, 17.0, GOLD, INK, 2.5, 0.14);
    ui.icon(Rect::new(gp.x + 4.0, gp.y + 1.0, 32.0, 32.0), IC_GOLD, WHITE, 0.0);
    ui.label(TITLE, gp.x + 44.0, gp.y + 10.0, 17.0, INK, 0.0, &format!("{:.0}", c.gold));
    if ui.button(Rect::new(r.x + r.w - 54.0, r.y + 14.0, 36.0, 34.0), "×", 20.0, 0, true) {
        acts.push(Act::ToggleShop);
    }

    // Onglets par palier
    let tabs = ["Conseillés", "Départ", "Base", "Interméd.", "Légendaires", "Bottes", "Consom."];
    for (i, name) in tabs.iter().enumerate() {
        let tr = Rect::new(r.x + 20.0 + i as f32 * 80.0, r.y + 64.0, 76.0, 28.0);
        let sel = st.shop_tab as usize == i;
        let hov = ui.hover(tr);
        ui.rrect(tr, 10.0, if sel { RED } else if hov { WHITE } else { PAPER_D }, INK, 2.0, 0.08);
        ui.text_in(BODY, tr, 11.0, if sel { WHITE } else { INK }, name);
        if ui.clicked(tr) {
            acts.push(Act::ShopTab(i as u8));
        }
    }
    // Filtre par classe
    if st.shop_tab > 0 {
        for i in 0..7usize {
            let name = if i == 0 { "Tous" } else { CLASS_NAMES[i - 1] };
            let cr = Rect::new(r.x + 20.0 + i as f32 * 80.0, r.y + 98.0, 76.0, 22.0);
            let sel = st.shop_class as usize == i;
            let hov = ui.hover(cr);
            ui.rrect(cr, 11.0, if sel { WOOD } else if hov { WHITE } else { PAPER }, [0.55, 0.42, 0.32, 1.0], 1.5, 0.05);
            ui.text_in(BODY, cr, 10.0, if sel { PAPER } else { INK_SOFT }, name);
            if ui.clicked(cr) {
                acts.push(Act::ShopClass(i as u8));
            }
        }
    } else {
        ui.text(r.x + 24.0, r.y + 104.0, 11.0, INK_SOFT, &format!("Équipement type de {} et tous ses composants, du plus cher au moins cher.", cdef(c.def).name));
    }

    // Grille
    let list = shop_list(c.def, st.shop_tab, st.shop_class);
    let pages = ((list.len() + SHOP_PER_PAGE - 1) / SHOP_PER_PAGE).max(1);
    let page = st.shop_page.min(pages - 1);
    let build = cdef(c.def).build;
    for (k, &id) in list.iter().skip(page * SHOP_PER_PAGE).take(SHOP_PER_PAGE).enumerate() {
        let ir = Rect::new(r.x + 24.0 + (k % 8) as f32 * 68.0, r.y + 134.0 + (k / 8) as f32 * 86.0, 58.0, 58.0);
        let (_, icon, col) = item_info(id);
        let cost = item_cost(&c.items, id);
        let afford = c.gold >= cost && open;
        let sel = st.shop_sel == id;
        let hov = ui.hover(ir);
        if sel {
            ui.rrect(ir.grow(4.0), 16.0, GOLD, GOLD_D, 2.0, 0.0);
        }
        tile(ui, ir, icon, col, if afford { 0.0 } else { 0.3 }, if hov { RED } else { INK });
        ui.rrect(Rect::new(ir.x + 8.0, ir.y + ir.h - 6.0, ir.w - 16.0, 5.0), 2.5, tier_color(id), INK, 1.0, 0.0);
        if id != POTION_ID && build.contains(&id) {
            let s = Rect::new(ir.x + ir.w - 14.0, ir.y - 5.0, 19.0, 19.0);
            ui.rrect(s, 9.5, RED, INK, 1.5, 0.0);
            ui.text_in(BODY, s, 10.0, WHITE, "★");
        }
        if id != POTION_ID && c.items.contains(&id) {
            ui.rrect(Rect::new(ir.x - 4.0, ir.y - 5.0, 19.0, 19.0), 9.5, JADE, INK, 1.5, 0.0);
        }
        ui.label(TITLE, ir.cx(), ir.y + ir.h + 7.0, 11.0, if afford { GOLD_D } else { INK_SOFT }, 0.5, &format!("{:.0}", cost));
        if ui.rclicked(ir) {
            acts.push(Act::Buy(id));
        } else if ui.clicked(ir) {
            acts.push(if sel { Act::Buy(id) } else { Act::ShopSelect(id) });
        }
        if hov && !sel {
            *tip = Some(item_tip(&c.items, id, false));
        }
    }
    if list.is_empty() {
        ui.text(r.x + 24.0, r.y + 150.0, 12.0, INK_SOFT, "Aucun objet de cette classe dans ce palier.");
    }
    // Pages
    let py = r.y + r.h - 40.0;
    if pages > 1 {
        if ui.button(Rect::new(r.x + 24.0, py, 30.0, 26.0), "‹", 15.0, 0, page > 0) {
            acts.push(Act::ShopPage(-1));
        }
        ui.label(TITLE, r.x + 98.0, py + 8.0, 12.0, INK, 0.5, &format!("page {} / {}", page + 1, pages));
        if ui.button(Rect::new(r.x + 142.0, py, 30.0, 26.0), "›", 15.0, 0, page + 1 < pages) {
            acts.push(Act::ShopPage(1));
        }
    }
    ui.text(r.x + 190.0, py + 2.0, 10.0, INK_SOFT, "Clic : choisir  ·  double clic ou clic droit : acheter  ·  molette : pages");
    ui.text(r.x + 190.0, py + 16.0, 10.0, INK_SOFT, "Clic droit sur l'inventaire : vendre  ·  ★ équipement type");

    // Fiche de l'objet choisi
    let dp = Rect::new(r.x + 578.0, r.y + 64.0, 364.0, 480.0);
    ui.rrect(dp, 18.0, PAPER_D, [0.6, 0.48, 0.36, 1.0], 2.0, 0.04);
    let id = st.shop_sel;
    let (name, icon, col) = item_info(id);
    tile(ui, Rect::new(dp.x + 16.0, dp.y + 16.0, 68.0, 68.0), icon, col, 0.0, INK);
    let lines = Ui::wrap(TITLE, name, 16.0, dp.w - 112.0);
    for (i, l) in lines.iter().enumerate() {
        ui.title(dp.x + 98.0, dp.y + 18.0 + i as f32 * 20.0, 16.0, INK, l);
    }
    let cost = item_cost(&c.items, id);
    let mut hy = dp.y + 20.0 + lines.len() as f32 * 20.0;
    if id != POTION_ID {
        let d = &ITEMS[id as usize];
        ui.text(dp.x + 98.0, hy, 10.5, INK_SOFT, &format!("{} · {}", TIER_NAMES[d.tier as usize], CLASS_NAMES[d.class as usize]));
        hy += 16.0;
    }
    ui.icon(Rect::new(dp.x + 96.0, hy - 3.0, 22.0, 22.0), IC_GOLD, WHITE, 0.0);
    ui.label(TITLE, dp.x + 122.0, hy + 2.0, 14.0, GOLD_D, 0.0, &format!("{:.0}", cost));
    if id != POTION_ID && cost < ITEMS[id as usize].cost {
        ui.text(dp.x + 122.0 + crate::font::width(TITLE, &format!("{:.0}", cost), 14.0) + 8.0, hy + 4.0, 10.0, INK_SOFT, &format!("au lieu de {:.0}", ITEMS[id as usize].cost));
    }
    let mut ly = dp.y + 100.0;
    let (stat_lines, fx_lines): (Vec<String>, Vec<String>) = if id == POTION_ID {
        (vec!["Rend 150 PV en 15 secondes".into(), "5 potions au maximum".into(), "Touche 1 pour la boire".into()], Vec::new())
    } else {
        let d = &ITEMS[id as usize];
        (d.stats.lines(), d.fx.iter().map(|f| f.0.describe(f.1)).collect())
    };
    for l in &stat_lines {
        ui.rrect(Rect::new(dp.x + 18.0, ly + 2.0, 6.0, 6.0), 3.0, RED, NONE, 0.0, 0.0);
        ui.text(dp.x + 32.0, ly, 12.0, INK, l);
        ly += 17.0;
    }
    for l in &fx_lines {
        ly += 4.0;
        let fr_h = Ui::wrap(BODY, l, 11.5, dp.w - 52.0).len() as f32 * 11.5 * 1.4;
        ui.rrect(Rect::new(dp.x + 14.0, ly - 5.0, dp.w - 28.0, fr_h + 8.0), 8.0, mix(PAPER, GOLD, 0.25), [0.7, 0.55, 0.3, 1.0], 1.2, 0.0);
        ui.text_wrap(dp.x + 24.0, ly, 11.5, INK, l, dp.w - 52.0);
        ly += fr_h + 8.0;
    }
    if id != POTION_ID && !ITEMS[id as usize].from.is_empty() {
        let d = &ITEMS[id as usize];
        ly += 8.0;
        ui.title(dp.x + 18.0, ly, 11.5, WOOD, "Recette");
        ly += 18.0;
        let mut owned: Vec<u8> = c.items.clone();
        for (k, &f) in d.from.iter().enumerate() {
            let cr = Rect::new(dp.x + 18.0 + k as f32 * 54.0, ly, 42.0, 42.0);
            let have = owned.iter().position(|&o| o == f).map(|p| owned.remove(p)).is_some();
            let (_, fi, fc) = item_info(f);
            tile(ui, cr, fi, fc, 0.0, if have { JADE } else { INK });
            if ui.hover(cr) {
                *tip = Some(item_tip(&c.items, f, false));
            }
            if ui.clicked(cr) {
                acts.push(Act::ShopSelect(f));
            }
            ui.label(BODY, cr.cx(), cr.y + cr.h + 5.0, 9.5, if have { JADE } else { INK_SOFT }, 0.5, &if have { "possédé".to_string() } else { format!("{:.0}", ITEMS[f as usize].cost) });
        }
        ui.text(dp.x + 18.0 + d.from.len() as f32 * 54.0 + 6.0, ly + 14.0, 10.0, INK_SOFT, "cliquez un composant pour le voir");
    }
    let bb = Rect::new(dp.x + 16.0, dp.y + dp.h - 58.0, dp.w - 32.0, 44.0);
    if !open {
        ui.text(dp.x + 18.0, bb.y - 18.0, 10.5, RED, "Retournez à la fontaine (touche B) pour acheter.");
    }
    if ui.button(bb, if c.gold >= cost { "ACHETER" } else { "OR INSUFFISANT" }, 16.0, 1, open && c.gold >= cost) {
        acts.push(Act::Buy(id));
    }
}

// ---------------------------------------------------------------- tableau des scores

fn draw_score(ui: &mut Ui, view: &View) {
    let (w, h) = (ui.w, ui.h);
    let n = view.champs.len() as f32;
    let r = Rect::new((w - 780.0) * 0.5, ((h - (112.0 + n * 44.0)) * 0.5 - 40.0).max(56.0), 780.0, 112.0 + n * 44.0);
    ui.panel(r, 24.0);
    seal(ui, Rect::new(r.x + 18.0, r.y + 14.0, 42.0, 42.0), "戦績");
    ui.title(r.x + 72.0, r.y + 22.0, 24.0, INK, "Tableau des scores");
    ui.text_r(r.x + r.w - 22.0, r.y + 28.0, 12.0, INK_SOFT, &format!("{}  ·  {}", view.map.name, fmt_time(view.time)));
    let cols = [(292.0, "Niv."), (352.0, "É / M"), (420.0, "Sbires")];
    for (x, t) in cols {
        ui.label(BODY, r.x + x, r.y + 70.0, 11.0, INK_SOFT, 0.5, t);
    }
    ui.text(r.x + 470.0, r.y + 70.0, 11.0, INK_SOFT, "Objets");
    let mut y = r.y + 88.0;
    for team in 0..2u8 {
        for (k, ch) in view.champs.iter().enumerate().filter(|(_, c)| c.team == team) {
            let d = cdef(ch.def);
            let row = Rect::new(r.x + 14.0, y, r.w - 28.0, 40.0);
            ui.rrect(row, 12.0, if k == view.slot { mix(PAPER_D, GOLD, 0.35) } else { PAPER_D }, mix(team_c(team), INK, 0.25), 2.0, 0.04);
            ui.portrait(row.x + 22.0, row.cy(), 16.0, ch.def as usize, mix(rgb(d.color, 1.0), WHITE, 0.45), mix(team_c(team), INK, 0.2), if ch.alive { 0.0 } else { 1.0 });
            ui.title(row.x + 46.0, row.y + 8.0, 14.0, mix(team_c(team), INK, 0.35), d.name);
            ui.text(row.x + 46.0, row.y + 26.0, 10.0, INK_SOFT, &if ch.bot { format!("{} · ordinateur", d.title) } else { d.title.to_string() });
            ui.label(TITLE, r.x + 292.0, row.y + 14.0, 15.0, INK, 0.5, &ch.level.to_string());
            ui.label(TITLE, r.x + 352.0, row.y + 14.0, 15.0, INK, 0.5, &format!("{} / {}", ch.kills, ch.deaths));
            ui.label(TITLE, r.x + 420.0, row.y + 14.0, 15.0, INK, 0.5, &ch.cs.to_string());
            for i in 0..6 {
                let ir = Rect::new(r.x + 470.0 + i as f32 * 34.0, row.y + 5.0, 30.0, 30.0);
                match ch.items.get(i) {
                    Some(&it) => {
                        let (_, icon, col) = item_info(it);
                        tile(ui, ir, icon, col, 0.0, INK);
                    }
                    None => empty_slot(ui, ir),
                }
            }
            if !ch.alive {
                ui.text_r(row.x + row.w - 12.0, row.y + 15.0, 11.0, RED, &format!("{:.0} s", ch.respawn.max(0.0)));
            }
            y += 44.0;
        }
        y += 8.0;
    }
}

// ---------------------------------------------------------------- pause, paramètres, fin

fn draw_pause(ui: &mut Ui, acts: &mut Vec<Act>) {
    let (w, h) = (ui.w, ui.h);
    let r = Rect::new(w * 0.5 - 180.0, h * 0.5 - 220.0, 360.0, 420.0);
    ui.panel(r, 26.0);
    seal(ui, Rect::new(r.cx() - 24.0, r.y + 18.0, 48.0, 48.0), "止");
    ui.title_c(r.cx(), r.y + 80.0, 26.0, INK, "Menu");
    ui.text_c(r.cx(), r.y + 110.0, 11.0, INK_SOFT, "La partie continue pendant ce temps.");
    let b = |i: usize| Rect::new(r.x + 40.0, r.y + 138.0 + i as f32 * 56.0, r.w - 80.0, 46.0);
    if ui.button(b(0), "REPRENDRE", 16.0, 1, true) {
        acts.push(Act::Pause(false));
    }
    if ui.button(b(1), "Paramètres", 15.0, 0, true) {
        acts.push(Act::Settings(true));
    }
    if ui.button(b(2), "Retour au menu principal", 15.0, 0, true) {
        acts.push(Act::ToMenu);
    }
    if ui.button(b(3), "Quitter le jeu", 15.0, 0, true) {
        acts.push(Act::Quit);
    }
    ui.text_c(r.cx(), r.y + r.h - 44.0, 10.5, INK_SOFT, "P boutique · B rappel · 4 balise · Y caméra · A attaque · S stop");
    ui.text_c(r.cx(), r.y + r.h - 26.0, 10.5, INK_SOFT, "2 et 3 objets actifs · Tab scores · Espace recentrer · Échap menu");
}

pub fn draw_settings(ui: &mut Ui, cfg: &mut Settings, acts: &mut Vec<Act>) {
    let (w, h) = (ui.w, ui.h);
    let r = Rect::new(w * 0.5 - 290.0, (h * 0.5 - 352.0).max(4.0), 580.0, 698.0);
    ui.panel(r, 26.0);
    seal(ui, Rect::new(r.x + 20.0, r.y + 16.0, 46.0, 46.0), "設定");
    ui.title(r.x + 80.0, r.y + 26.0, 26.0, INK, "Paramètres");
    let mut y = r.y + 84.0;
    let ui_scale = cfg.ui_scale;
    let pan = cfg.pan;
    for (i, (name, desc, val)) in cfg.toggles().into_iter().enumerate() {
        if i == 0 || i == 1 || i == 4 {
            ui.title(r.x + 26.0, y, 12.0, WOOD, ["Affichage", "Graphismes", "", "", "Jeu", ""][i]);
            y += 22.0;
        }
        let row = Rect::new(r.x + 20.0, y, r.w - 40.0, 46.0);
        ui.rrect(row, 12.0, PAPER_D, [0.6, 0.48, 0.36, 1.0], 1.5, 0.03);
        ui.text(row.x + 16.0, row.y + 9.0, 14.0, INK, name);
        ui.text(row.x + 16.0, row.y + 29.0, 10.5, INK_SOFT, desc);
        if ui.toggle(Rect::new(row.x + row.w - 70.0, row.y + 9.0, 56.0, 28.0), *val) {
            acts.push(Act::Toggle(i));
        }
        y += 52.0;
    }
    let render = cfg.render;
    for (k, (name, txt)) in [("Taille de l'interface", format!("{:.0} %", UI_SCALES[ui_scale] * 100.0)), ("Défilement de la caméra", format!("{:.0} %", PAN_SPEEDS[pan] * 100.0)), ("Résolution du rendu 3D (plus bas = plus fluide)", format!("{:.0} %", RENDER_SCALES[render] * 100.0))].into_iter().enumerate() {
        let row = Rect::new(r.x + 20.0, y, r.w - 40.0, 40.0);
        ui.rrect(row, 12.0, PAPER_D, [0.6, 0.48, 0.36, 1.0], 1.5, 0.03);
        ui.text(row.x + 16.0, row.y + 14.0, 13.0, INK, name);
        if ui.button(Rect::new(row.x + row.w - 152.0, row.y + 6.0, 30.0, 28.0), "–", 16.0, 0, true) {
            acts.push(Act::Step(k as u8, -1));
        }
        ui.label(TITLE, row.x + row.w - 83.0, row.y + 14.0, 14.0, INK, 0.5, &txt);
        if ui.button(Rect::new(row.x + row.w - 44.0, row.y + 6.0, 30.0, 28.0), "+", 16.0, 0, true) {
            acts.push(Act::Step(k as u8, 1));
        }
        y += 46.0;
    }
    if ui.button(Rect::new(r.cx() - 110.0, r.y + r.h - 62.0, 220.0, 44.0), "FERMER", 16.0, 1, true) {
        acts.push(Act::Settings(false));
    }
}

fn draw_gameover(ui: &mut Ui, view: &View, acts: &mut Vec<Act>) {
    let Some(win) = view.winner else { return };
    let (w, h) = (ui.w, ui.h);
    let won = win as usize == view.team;
    let r = Rect::new(w * 0.5 - 330.0, h * 0.5 - 190.0, 660.0, 340.0);
    ui.panel(r, 30.0);
    let col = if won { GOLD_D } else { RED };
    seal(ui, Rect::new(r.cx() - 46.0, r.y - 40.0, 92.0, 80.0), if won { "勝利" } else { "敗北" });
    ui.outlined(TITLE, r.cx(), r.y + 64.0, 64.0, if won { GOLD } else { [1.0, 0.45, 0.36, 1.0] }, INK, 0.5, if won { "VICTOIRE" } else { "DÉFAITE" });
    ui.text_c(r.cx(), r.y + 140.0, 13.0, INK_SOFT, if won { "Le nexus adverse est détruit. Bien joué !" } else { "Votre nexus est tombé. La prochaine sera la bonne." });
    let c = view.me();
    let cells = [("Durée", fmt_time(view.time)), ("Éliminations", c.kills.to_string()), ("Morts", c.deaths.to_string()), ("Sbires", c.cs.to_string()), ("Niveau", c.level.to_string())];
    for (i, (name, val)) in cells.iter().enumerate() {
        let cr = Rect::new(r.x + 30.0 + i as f32 * 122.0, r.y + 172.0, 112.0, 66.0);
        ui.rrect(cr, 14.0, PAPER_D, [0.6, 0.48, 0.36, 1.0], 2.0, 0.04);
        ui.title_c(cr.cx(), cr.y + 12.0, 22.0, col, val);
        ui.text_c(cr.cx(), cr.y + 44.0, 11.0, INK_SOFT, name);
    }
    if ui.button(Rect::new(r.cx() - 140.0, r.y + r.h - 76.0, 280.0, 50.0), "RETOUR AU MENU", 17.0, 1, true) {
        acts.push(Act::ToMenu);
    }
}

// ---------------------------------------------------------------- menu principal

pub fn draw_menu(ui: &mut Ui, selected: usize, sel_map: usize, addr: &str, status: &str, waiting: bool, settings: bool, cfg: &mut Settings, time: f32, acts: &mut Vec<Act>) {
    let (w, h) = (ui.w, ui.h);
    let saved = (ui.mouse, ui.lclick, ui.rclick);
    if settings || waiting {
        ui.mouse = Vec2::new(-9999.0, -9999.0);
        ui.lclick = false;
        ui.rclick = false;
    }
    ui.hot = true;
    ui.rect(Rect::new(0.0, 0.0, w, h), [0.99, 0.93, 0.8, 0.3]);
    let mid = h * 0.5 + 6.0;
    let mut tip: Option<Tip> = None;

    // Titre
    let ty = mid - 322.0;
    ui.outlined(TITLE, w * 0.5 - 30.0, ty, 62.0, RED, INK, 0.5, "EPICUBE MOBA");
    let tw = crate::font::width(TITLE, "EPICUBE MOBA", 62.0);
    seal(ui, Rect::new(w * 0.5 - 30.0 + tw * 0.5 + 14.0, ty - 4.0, 54.0, 54.0), "霜道");
    ui.outlined(BODY, w * 0.5, ty + 60.0, 14.0, WHITE, INK, 0.5, "Arène des esprits  ·  choisissez une carte et un champion");

    // Cartes
    for i in 0..MAP_COUNT {
        let m = shared::map::map(i as u8);
        let r = Rect::new(w * 0.5 - 393.0 + i as f32 * 266.0, mid - 226.0, 254.0, 52.0);
        let sel = i == sel_map;
        let hov = ui.hover(r);
        ui.shadow(r, 16.0, 8.0, 0.35);
        ui.rrect(r, 16.0, if sel { RED } else if hov { WHITE } else { PAPER }, INK, 2.5, 0.1);
        let badge = Rect::new(r.x + 8.0, r.y + 8.0, 36.0, 36.0);
        ui.rrect(badge, 18.0, if sel { PAPER } else { WOOD }, INK, 2.0, 0.1);
        ui.text_in(TITLE, badge, 12.0, if sel { RED } else { PAPER }, &format!("{}v{}", m.team_size, m.team_size));
        ui.title(r.x + 54.0, r.y + 12.0, 12.5, if sel { WHITE } else { INK }, m.name);
        ui.text(r.x + 54.0, r.y + 32.0, 10.5, if sel { [1.0, 0.9, 0.8, 1.0] } else { INK_SOFT }, &format!("{} contre {}", m.team_size, m.team_size));
        if ui.clicked(r) {
            acts.push(Act::Map(i));
        }
    }
    ui.outlined(BODY, w * 0.5, mid - 164.0, 12.0, WHITE, INK, 0.5, shared::map::map(sel_map as u8).desc);

    // Champions
    for (i, d) in CHAMPS.iter().enumerate() {
        let sel = i == selected;
        let lift = if sel { 8.0 + (time * 2.4).sin() * 2.0 } else { 0.0 };
        let r = Rect::new(w * 0.5 - 524.0 + i as f32 * 264.0, mid - 138.0 - lift, 256.0, 330.0);
        let hov = ui.hover(r);
        ui.shadow(r, 22.0, if sel { 20.0 } else { 12.0 }, 0.4);
        ui.rrect(r, 22.0, if hov && !sel { WHITE } else { PAPER }, if sel { RED } else { INK }, if sel { 4.5 } else { 2.5 }, 0.06);
        let col = rgb(d.color, 1.0);
        let head = Rect::new(r.x + 10.0, r.y + 10.0, r.w - 20.0, 96.0);
        ui.rrect(head, 14.0, mix(col, WHITE, 0.55), mix(col, INK, 0.5), 1.5, 0.18);
        ui.portrait(r.x + 62.0, r.y + 58.0, 44.0, i, mix(col, WHITE, 0.3), INK, 0.0);
        ui.title(r.x + 116.0, r.y + 30.0, 21.0, INK, d.name);
        ui.text(r.x + 116.0, r.y + 56.0, 11.0, mix(col, INK, 0.6), d.title);
        let role = Rect::new(r.x + 116.0, r.y + 74.0, 78.0, 20.0);
        ui.rrect(role, 10.0, if d.melee { RED } else { JADE }, INK, 1.5, 0.1);
        ui.text_in(BODY, role, 10.5, WHITE, if d.melee { "Mêlée" } else { "Distance" });
        let hh = ui.text_wrap(r.x + 16.0, r.y + 120.0, 11.5, INK, d.desc, r.w - 32.0);
        let ay = r.y + 130.0 + hh.max(64.0);
        for (k, a) in d.abilities.iter().enumerate() {
            let ar = Rect::new(r.x + 16.0 + k as f32 * 57.0, ay, 50.0, 50.0);
            tile(ui, ar, IC_ABILITY + i * 4 + k, a.color, 0.0, INK);
            key_badge(ui, ar, KEY_NAMES[k]);
            if ui.hover(ar) {
                tip = Some(Tip { title: a.name.to_string(), sub: format!("Sort {}", KEY_NAMES[k]), body: vec![a.desc.to_string()] });
            }
        }
        let sy = r.y + r.h - 44.0;
        for (k, (name, val)) in [("PV", d.hp), ("Attaque", d.ad), ("Armure", d.armor)].iter().enumerate() {
            let cx = r.x + 46.0 + k as f32 * 82.0;
            ui.title_c(cx, sy, 14.0, INK, &format!("{:.0}", val));
            ui.text_c(cx, sy + 19.0, 9.5, INK_SOFT, name);
        }
        if ui.clicked(r) {
            acts.push(Act::Champ(i));
        }
    }

    // Boutons
    let by = mid + 216.0;
    if ui.button(Rect::new(w * 0.5 - 150.0, by, 300.0, 58.0), "JOUER", 26.0, 1, true) {
        acts.push(Act::Play);
    }
    if ui.button(Rect::new(w * 0.5 - 340.0, by + 8.0, 170.0, 44.0), "Paramètres", 14.0, 0, true) {
        acts.push(Act::Settings(true));
    }
    if ui.button(Rect::new(w * 0.5 + 170.0, by + 8.0, 170.0, 44.0), "Quitter", 14.0, 0, true) {
        acts.push(Act::Quit);
    }
    ui.outlined(BODY, w * 0.5, by + 70.0, 11.0, WHITE, INK, 0.5, &format!("{}   ·   Entrée pour jouer, flèches pour choisir", if addr.is_empty() { "Partie seule contre des bots".to_string() } else { format!("Serveur : {}", addr) }));
    if !status.is_empty() {
        let sw = crate::font::width(BODY, status, 13.0);
        let sr = Rect::new(w * 0.5 - sw * 0.5 - 18.0, by + 88.0, sw + 36.0, 28.0);
        ui.rrect(sr, 14.0, RED, INK, 2.0, 0.1);
        ui.text_in(BODY, sr, 13.0, WHITE, status);
    }
    if let Some(t) = &tip {
        draw_tip(ui, t);
    }

    if settings || waiting {
        ui.mouse = saved.0;
        ui.lclick = saved.1;
        ui.rclick = saved.2;
        ui.rect(Rect::new(0.0, 0.0, w, h), [0.1, 0.06, 0.04, 0.5]);
        if settings {
            draw_settings(ui, cfg, acts);
        } else {
            let r = Rect::new(w * 0.5 - 230.0, h * 0.5 - 110.0, 460.0, 220.0);
            ui.panel(r, 26.0);
            for k in 0..3 {
                let ph = ((time * 3.0 - k as f32 * 0.6).sin() * 0.5 + 0.5) * 8.0;
                ui.rrect(Rect::new(r.cx() - 34.0 + k as f32 * 28.0, r.y + 34.0 - ph, 12.0, 12.0), 6.0, RED, INK, 1.5, 0.0);
            }
            ui.title_c(r.cx(), r.y + 66.0, 22.0, INK, "En attente des autres joueurs");
            ui.text_c(r.cx(), r.y + 100.0, 12.0, INK_SOFT, &if addr.is_empty() { "Partie locale contre des bots".to_string() } else { format!("Connecté à {}", addr) });
            if ui.button(Rect::new(r.cx() - 100.0, r.y + r.h - 66.0, 200.0, 44.0), "Annuler", 15.0, 0, true) {
                acts.push(Act::Cancel);
            }
        }
    }
}
