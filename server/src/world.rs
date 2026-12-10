//! Simulation autoritaire du jeu (toutes cartes, équipes de 1 à 5 champions).
use glam::Vec2;
use shared::defs::*;
use shared::map::{self, MapDef, NO_LANE};
use shared::proto::*;
use shared::*;
use std::collections::VecDeque;

pub const DT: f32 = 1.0 / 60.0;
pub const WAVE_INTERVAL: f32 = 25.0;
pub const XP_RANGE: f32 = 16.0;
pub const INHIB_RESPAWN: f32 = 240.0;
pub const NONE: usize = usize::MAX;
const FX_ONHIT: usize = IFx::OnHit as usize;
const FX_ONHITHP: usize = IFx::OnHitHp as usize;
const FX_SPELLBLADE: usize = IFx::Spellblade as usize;
const FX_BURN: usize = IFx::Burn as usize;
const FX_CHILL: usize = IFx::Chill as usize;
const FX_FROST: usize = IFx::Frost as usize;
const FX_WOUND: usize = IFx::Wound as usize;
const FX_THORNS: usize = IFx::Thorns as usize;
const FX_LIFELINE: usize = IFx::Lifeline as usize;
const FX_REVIVE: usize = IFx::Revive as usize;
const FX_EXECUTE: usize = IFx::Execute as usize;
const FX_GIANT: usize = IFx::Giant as usize;
const FX_RAGE: usize = IFx::Rage as usize;
const FX_ENERGIZE: usize = IFx::Energize as usize;
const FX_SWIFT: usize = IFx::Swift as usize;
const FX_TROPHY: usize = IFx::Trophy as usize;
const FX_TROPHYAD: usize = IFx::TrophyAd as usize;
const FX_MANAAP: usize = IFx::ManaAp as usize;
const FX_MANAAD: usize = IFx::ManaAd as usize;
const FX_HPAD: usize = IFx::HpAd as usize;
const FX_AMP: usize = IFx::Amp as usize;
const FX_CRITPOWER: usize = IFx::CritPower as usize;
const FX_AURA: usize = IFx::Aura as usize;
const FX_SCORCH: usize = IFx::Scorch as usize;
const FX_INCOME: usize = IFx::Income as usize;
const FX_BOUNTY: usize = IFx::Bounty as usize;
const FX_MANAFLOW: usize = IFx::ManaFlow as usize;
const FX_GUARD: usize = IFx::Guard as usize;
const FX_MOMENTUM: usize = IFx::Momentum as usize;
const FX_HUNTER: usize = IFx::Hunter as usize;
const FX_SIEGE: usize = IFx::Siege as usize;


const BLUE: [f32; 3] = [0.35, 0.65, 1.0];
const RED: [f32; 3] = [1.0, 0.4, 0.3];
const WILD: [f32; 3] = [0.6, 1.0, 0.6];

fn team_color(team: u8) -> [f32; 3] {
    match team {
        0 => BLUE,
        1 => RED,
        _ => WILD,
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum DType {
    Phys,
    Magic,
    True,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Order {
    None,
    Hold,
    Move(Vec2),
    Attack(usize),
    AttackMove(Vec2),
}

pub struct Rng(pub u32);

impl Rng {
    pub fn f(&mut self) -> f32 {
        let mut x = self.0;
        x ^= x << 13;
        x ^= x >> 17;
        x ^= x << 5;
        self.0 = x;
        (x >> 8) as f32 / 16_777_216.0
    }
    pub fn range(&mut self, a: f32, b: f32) -> f32 {
        a + (b - a) * self.f()
    }
}

pub struct Unit {
    pub kind: Kind,
    pub team: u8,
    pub pos: Vec2,
    pub radius: f32,
    pub alive: bool,
    pub hp: f32,
    pub max_hp: f32,
    pub mana: f32,
    pub max_mana: f32,
    pub ad: f32,
    pub ap: f32,
    pub armor: f32,
    pub mr: f32,
    pub atk_speed: f32,
    pub range: f32,
    pub move_speed: f32,
    pub crit: f32,
    pub lifesteal: f32,
    pub haste: f32,
    pub ranged: bool,
    pub facing: f32,
    pub moving: bool,
    pub target: Option<usize>,
    pub attack_cd: f32,
    pub windup_t: f32,
    pub windup_total: f32,
    pub windup_tgt: usize,
    pub stun: f32,
    pub slow_t: f32,
    pub slow_pct: f32,
    pub shield: f32,
    pub shield_t: f32,
    pub leth: f32,
    pub apen: f32,
    pub mpen: f32,
    pub mpen_pct: f32,
    pub omni: f32,
    pub tenacity: f32,
    /// Blessure : soins reçus réduits.
    pub wound_t: f32,
    pub burn_t: f32,
    pub burn_dps: f32,
    pub burn_src: usize,
    /// Stase : invulnérable et immobile.
    pub stasis_t: f32,
    /// Dernier instant de combat (dégâts infligés ou subis).
    pub combat_t: f32,
    /// Index du champion (NONE sinon).
    pub ci: usize,
    pub lane: usize,
    pub lane_off: f32,
    pub home: Vec2,
    pub aggro_t: f32,
    pub heat: f32,
    pub prereq_all: Vec<usize>,
    pub prereq_any: Vec<usize>,
    pub gold: f32,
    pub xp: f32,
    /// Dernier champion à avoir blessé cette unité.
    pub last_champ: usize,
    pub last_champ_t: f32,
    /// Variété du monstre (yōkai affiché, grand esprit).
    pub variant: u8,
}

impl Unit {
    fn base(kind: Kind, team: u8, pos: Vec2, radius: f32, hp: f32) -> Unit {
        Unit {
            kind,
            team,
            pos,
            radius,
            alive: true,
            hp,
            max_hp: hp,
            mana: 0.0,
            max_mana: 0.0,
            ad: 0.0,
            ap: 0.0,
            armor: 0.0,
            mr: 0.0,
            atk_speed: 1.0,
            range: 0.0,
            move_speed: 0.0,
            crit: 0.0,
            lifesteal: 0.0,
            haste: 0.0,
            ranged: false,
            facing: 0.0,
            moving: false,
            target: None,
            attack_cd: 0.0,
            windup_t: 0.0,
            windup_total: 0.0,
            windup_tgt: 0,
            stun: 0.0,
            slow_t: 0.0,
            slow_pct: 0.0,
            shield: 0.0,
            shield_t: 0.0,
            leth: 0.0,
            apen: 0.0,
            mpen: 0.0,
            mpen_pct: 0.0,
            omni: 0.0,
            tenacity: 0.0,
            wound_t: 0.0,
            burn_t: 0.0,
            burn_dps: 0.0,
            burn_src: NONE,
            stasis_t: 0.0,
            combat_t: -100.0,
            ci: NONE,
            lane: NO_LANE,
            lane_off: 0.0,
            home: pos,
            aggro_t: 0.0,
            heat: 0.0,
            prereq_all: Vec::new(),
            prereq_any: Vec::new(),
            gold: 0.0,
            xp: 0.0,
            last_champ: NONE,
            last_champ_t: -100.0,
            variant: 0,
        }
    }

    pub fn is_structure(&self) -> bool {
        self.kind.is_structure()
    }
    pub fn is_minion(&self) -> bool {
        matches!(self.kind, Kind::Minion(_))
    }
    pub fn is_monster(&self) -> bool {
        matches!(self.kind, Kind::Monster(_))
    }
}

pub struct Buff {
    pub t: f32,
    pub as_pct: f32,
    pub armor: f32,
    pub ms_pct: f32,
    pub regen: f32,
}

pub struct Empower {
    pub t: f32,
    pub amount: f32,
    pub on_hit: OnHit,
}

pub struct Dash {
    pub to: Vec2,
    pub speed: f32,
    pub hit_radius: f32,
    pub end_radius: f32,
    pub amount: f32,
    pub dtype: DType,
    pub on_hit: OnHit,
    pub hit: Vec<usize>,
    pub color: [f32; 3],
}

#[derive(Default)]
pub struct AiState {
    pub think_t: f32,
    pub retreat: bool,
    pub shop_trip: bool,
    pub last_base: f32,
}

pub struct Champ {
    pub unit: usize,
    pub team: u8,
    pub def: usize,
    pub level: u32,
    pub xp: f32,
    pub gold: f32,
    pub items: Vec<u8>,
    pub potions: u32,
    pub potion_t: f32,
    pub wards: u8,
    pub ward_cd: f32,
    /// Effets d'objets actifs (plus forte valeur de chaque effet).
    pub ifx: [f32; FX_COUNT],
    pub act_cd: [f32; ACTIVE_COUNT],
    pub blade_ready: bool,
    pub blade_cd: f32,
    pub lifeline_cd: f32,
    pub revive_cd: f32,
    pub rage: u8,
    pub rage_t: f32,
    pub energ: u8,
    pub swift_t: f32,
    pub trophy: u8,
    pub income_t: f32,
    /// Élixirs en cours : (valeur, temps restant) pour l'attaque, la puissance et les PV.
    pub elix: [(f32, f32); 3],
    pub ranks: [u8; 4],
    pub cds: [f32; 4],
    pub skill_points: u32,
    pub sum_cds: [f32; 2],
    pub kills: u32,
    pub deaths: u32,
    pub cs: u32,
    pub respawn: f32,
    pub order: Order,
    pub recall: f32,
    pub dash: Option<Dash>,
    pub empower: Option<Empower>,
    pub buffs: Vec<Buff>,
    pub path: Vec<Vec2>,
    pub path_dest: Vec2,
    pub repath_t: f32,
    pub is_ai: bool,
    pub ai: AiState,
    /// Voie attribuée (bots).
    pub lane: usize,
    pub jungler: bool,
}

pub enum ProjKind {
    Homing { target: usize },
    Line { left: f32, width: f32, pierce: bool, champ_only: bool, hit: Vec<usize> },
}

pub struct Projectile {
    pub id: u32,
    pub kind: ProjKind,
    pub pos: Vec2,
    pub dir: Vec2,
    pub speed: f32,
    pub source: usize,
    pub team: u8,
    pub amount: f32,
    pub dtype: DType,
    pub on_hit: OnHit,
    pub crit: bool,
    pub color: [f32; 3],
    pub size: f32,
}

pub struct Zone {
    pub pos: Vec2,
    pub radius: f32,
    pub delay: f32,
    pub total: f32,
    pub team: u8,
    pub source: usize,
    pub amount: f32,
    pub dtype: DType,
    pub on_hit: OnHit,
    pub color: [f32; 3],
}

pub struct CampState {
    pub units: Vec<usize>,
    pub timer: f32,
}

pub struct Altar {
    pub pos: Vec2,
    pub owner: u8,
    pub progress: f32,
    pub lock: f32,
}

/// Balise de vision posée par un champion.
pub struct Ward {
    pub pos: Vec2,
    pub team: u8,
    pub owner: usize,
    pub t: f32,
}

pub struct World {
    pub map: &'static MapDef,
    pub units: Vec<Unit>,
    pub champs: Vec<Champ>,
    pub projectiles: Vec<Projectile>,
    pub zones: Vec<Zone>,
    pub events: Vec<Event>,
    pub time: f32,
    pub tick: u32,
    pub wave_timer: f32,
    pub wave: u32,
    pub winner: Option<u8>,
    pub rng: Rng,
    /// (unité de l'inhibiteur, temps avant réapparition)
    pub inhibs: Vec<(usize, f32)>,
    pub camps: Vec<CampState>,
    pub altars: Vec<Altar>,
    pub wards: Vec<Ward>,
    /// Vrai pendant la résolution d'une attaque de base / d'un effet d'objet (évite les boucles).
    attacking: bool,
    proc: bool,
    graveyard: VecDeque<(usize, f32)>,
    laser_t: f32,
    next_proj: u32,
}

impl World {
    /// `defs` : champion de chaque place (équipe 0 puis équipe 1) ; `ai` : place tenue par un bot.
    pub fn new(map_id: u8, defs: &[usize], ai: &[bool], seed: u32) -> World {
        let map = map::map(map_id);
        let n = map.team_size;
        let mut units: Vec<Unit> = Vec::new();
        let mut inhibs = Vec::new();
        for (i, s) in map.structs.iter().enumerate() {
            let mut u = match s.kind {
                Kind::Tower => {
                    let mut u = Unit::base(Kind::Tower, s.team, s.pos, 1.2, s.hp);
                    u.ad = s.ad;
                    u.armor = 40.0;
                    u.mr = 40.0;
                    u.atk_speed = 0.83;
                    u.range = TOWER_RANGE;
                    u.ranged = true;
                    u.gold = 250.0;
                    u.xp = 150.0;
                    u
                }
                Kind::Inhibitor => {
                    let mut u = Unit::base(Kind::Inhibitor, s.team, s.pos, 1.7, s.hp);
                    u.armor = 20.0;
                    u.mr = 20.0;
                    u.gold = 100.0;
                    u.xp = 100.0;
                    inhibs.push((i, 0.0));
                    u
                }
                _ => {
                    let mut u = Unit::base(Kind::Nexus, s.team, s.pos, 2.6, s.hp);
                    u.armor = 20.0;
                    u.mr = 20.0;
                    u
                }
            };
            u.lane = s.lane;
            u.prereq_all = s.all.clone();
            u.prereq_any = s.any.clone();
            units.push(u);
        }
        // Rôles : la première place de chaque équipe est libre (joueur ou bot de jungle), les autres tiennent les voies.
        let roles: Vec<(usize, bool)> = match map.lanes.len() {
            1 => vec![(0, false)],
            2 => vec![(0, true), (0, false), (1, false)],
            _ => vec![(1, true), (1, false), (0, false), (2, false), (2, false)],
        };
        let mut champs = Vec::new();
        for slot in 0..n * 2 {
            let team = (slot / n) as u8;
            let k = slot % n;
            let def = defs.get(slot).copied().unwrap_or(slot % CHAMPS.len()).min(CHAMPS.len() - 1);
            let d = &CHAMPS[def];
            let a = k as f32 * 2.4 + 0.5;
            let spawn = map.clamp(map.fountains[team as usize] + Vec2::new(a.cos(), a.sin()) * if n > 1 { 2.2 } else { 0.0 }, 0.6);
            let mut u = Unit::base(Kind::Champion, team, spawn, 0.65, d.hp);
            u.ranged = !d.melee;
            u.max_mana = d.mana;
            u.mana = d.mana;
            u.ci = slot;
            u.home = spawn;
            let unit = units.len();
            units.push(u);
            let (lane, jungler) = roles[k.min(roles.len() - 1)];
            champs.push(Champ {
                unit,
                team,
                def,
                level: 1,
                xp: 0.0,
                gold: 500.0,
                items: Vec::new(),
                potions: 0,
                potion_t: 0.0,
                wards: 1,
                ward_cd: WARD_CD,
                ifx: [0.0; FX_COUNT],
                act_cd: [0.0; ACTIVE_COUNT],
                blade_ready: false,
                blade_cd: 0.0,
                lifeline_cd: 0.0,
                revive_cd: 0.0,
                rage: 0,
                rage_t: 0.0,
                energ: 0,
                swift_t: 0.0,
                trophy: 0,
                income_t: 0.0,
                elix: [(0.0, 0.0); 3],
                ranks: [0; 4],
                cds: [0.0; 4],
                skill_points: 1,
                sum_cds: [0.0; 2],
                kills: 0,
                deaths: 0,
                cs: 0,
                respawn: 0.0,
                order: Order::None,
                recall: 0.0,
                dash: None,
                empower: None,
                buffs: Vec::new(),
                path: Vec::new(),
                path_dest: spawn,
                repath_t: 0.0,
                is_ai: ai.get(slot).copied().unwrap_or(true),
                ai: AiState::default(),
                lane,
                jungler,
            });
        }
        let camps = map.camps.iter().map(|c| CampState { units: Vec::new(), timer: c.first }).collect();
        let mut w = World {
            map,
            units,
            champs,
            projectiles: Vec::new(),
            zones: Vec::new(),
            events: Vec::new(),
            time: 0.0,
            tick: 0,
            wave_timer: 12.0,
            wave: 0,
            winner: None,
            rng: Rng(seed | 1),
            inhibs,
            camps,
            wards: Vec::new(),
            attacking: false,
            proc: false,
            altars: map.altars.iter().map(|&pos| Altar { pos, owner: NEUTRAL, progress: 0.0, lock: 150.0 }).collect(),
            graveyard: VecDeque::new(),
            laser_t: 0.0,
            next_proj: 0,
        };
        for ci in 0..w.champs.len() {
            w.recompute(ci);
        }
        w
    }

    // ------------------------------------------------------------ requêtes

    pub fn targetable(&self, i: usize) -> bool {
        let u = &self.units[i];
        u.alive && u.stasis_t <= 0.0 && u.prereq_all.iter().all(|&p| !self.units[p].alive) && (u.prereq_any.is_empty() || u.prereq_any.iter().any(|&p| !self.units[p].alive))
    }

    pub fn can_hit(&self, team: u8, t: usize) -> bool {
        let u = &self.units[t];
        u.alive && u.team != team && self.targetable(t)
    }

    pub fn in_range(&self, i: usize, t: usize, slack: f32) -> bool {
        let a = &self.units[i];
        let b = &self.units[t];
        a.pos.distance(b.pos) <= a.range + a.radius + b.radius + slack
    }

    pub fn fountain(&self, team: u8) -> Vec2 {
        self.map.fountains[team as usize]
    }

    pub fn can_shop(&self, ci: usize) -> bool {
        let c = &self.champs[ci];
        let u = &self.units[c.unit];
        !u.alive || u.pos.distance(self.fountain(c.team)) < SHOP_RANGE
    }

    /// Champions vivants d'une équipe.
    pub fn team_champs(&self, team: u8) -> impl Iterator<Item = usize> + '_ {
        (0..self.champs.len()).filter(move |&ci| self.champs[ci].team == team)
    }

    fn acquire(&self, i: usize, range: f32) -> Option<usize> {
        let u = &self.units[i];
        let champ = u.kind == Kind::Champion;
        let mut best = None;
        let mut bd = f32::MAX;
        for (k, o) in self.units.iter().enumerate() {
            if !o.alive || o.team == u.team || o.team == NEUTRAL {
                continue;
            }
            let mut d = o.pos.distance(u.pos) - o.radius;
            if d > range || !self.targetable(k) {
                continue;
            }
            if !champ {
                match o.kind {
                    Kind::Champion => d += 2.5,
                    Kind::Tower | Kind::Inhibitor | Kind::Nexus => d += 1.5,
                    _ => {}
                }
            }
            if d < bd {
                bd = d;
                best = Some(k);
            }
        }
        best
    }

    /// Place une unité, en réutilisant l'emplacement d'une unité morte depuis longtemps.
    fn spawn(&mut self, u: Unit) -> usize {
        if let Some(&(idx, t)) = self.graveyard.front() {
            if self.time - t > 4.0 {
                self.graveyard.pop_front();
                self.units[idx] = u;
                return idx;
            }
        }
        self.units.push(u);
        self.units.len() - 1
    }

    // ------------------------------------------------------------ commandes

    pub fn handle(&mut self, ci: usize, msg: ClientMsg) {
        if ci >= self.champs.len() {
            return;
        }
        let ok = |x: f32, z: f32| x.is_finite() && z.is_finite();
        match msg {
            ClientMsg::Join { .. } => {}
            ClientMsg::Move { x, z } if ok(x, z) => self.cmd_order(ci, Order::Move(self.map.clamp(Vec2::new(x, z), 0.5))),
            ClientMsg::AttackMove { x, z } if ok(x, z) => self.cmd_order(ci, Order::AttackMove(self.map.clamp(Vec2::new(x, z), 0.5))),
            ClientMsg::Attack { id } => {
                let id = id as usize;
                if id < self.units.len() && self.can_hit(self.champs[ci].team, id) {
                    self.cmd_order(ci, Order::Attack(id));
                }
            }
            ClientMsg::Stop => self.cmd_order(ci, Order::Hold),
            ClientMsg::Ward { x, z } if ok(x, z) => self.cmd_ward(ci, Vec2::new(x, z)),
            ClientMsg::UseItem { slot, x, z } if ok(x, z) => {
                self.cmd_item(ci, slot as usize, Vec2::new(x, z));
            }
            ClientMsg::Cast { slot, x, z } if ok(x, z) && slot < 4 => {
                self.cmd_cast(ci, slot as usize, Vec2::new(x, z));
            }
            ClientMsg::Level { slot } if slot < 4 => {
                self.cmd_level(ci, slot as usize);
            }
            ClientMsg::Summoner { slot, x, z } if ok(x, z) && slot < 2 => {
                self.cmd_summoner(ci, slot as usize, Vec2::new(x, z));
            }
            ClientMsg::Recall => self.cmd_recall(ci),
            ClientMsg::Buy { item } => {
                self.cmd_buy(ci, item);
            }
            ClientMsg::Sell { slot } => self.cmd_sell(ci, slot as usize),
            ClientMsg::UsePotion => self.cmd_potion(ci),
            _ => {}
        }
    }

    pub fn cmd_order(&mut self, ci: usize, order: Order) {
        let c = &mut self.champs[ci];
        if !self.units[c.unit].alive {
            return;
        }
        if c.order != order {
            c.repath_t = 0.0;
        }
        c.order = order;
        c.recall = 0.0;
    }

    pub fn cmd_recall(&mut self, ci: usize) {
        let c = &mut self.champs[ci];
        if !self.units[c.unit].alive || c.dash.is_some() || self.units[c.unit].stun > 0.0 {
            return;
        }
        c.order = Order::Hold;
        c.recall = RECALL_TIME;
        self.units[c.unit].windup_t = 0.0;
    }

    pub fn cmd_level(&mut self, ci: usize, slot: usize) -> bool {
        let c = &mut self.champs[ci];
        if c.skill_points == 0 {
            return false;
        }
        let rank = c.ranks[slot] as u32;
        let max = if slot == 3 {
            (c.level >= 6) as u32 + (c.level >= 11) as u32 + (c.level >= 16) as u32
        } else {
            5.min((c.level + 1) / 2)
        };
        if rank >= max {
            return false;
        }
        c.ranks[slot] += 1;
        c.skill_points -= 1;
        true
    }

    /// Pose une balise de vision près du champion (portée limitée, sur le terrain praticable).
    pub fn cmd_ward(&mut self, ci: usize, aim: Vec2) {
        let (unit, team) = (self.champs[ci].unit, self.champs[ci].team);
        if self.champs[ci].wards == 0 || !self.units[unit].alive {
            return;
        }
        let from = self.units[unit].pos;
        let d = aim - from;
        let p = self.map.clamp(if d.length() > WARD_RANGE { from + d.normalize() * WARD_RANGE } else { aim }, 0.3);
        self.champs[ci].wards -= 1;
        // Au-delà de la limite, la plus ancienne balise du joueur disparaît.
        if self.wards.iter().filter(|w| w.owner == ci).count() >= WARD_LIMIT {
            if let Some(k) = self.wards.iter().position(|w| w.owner == ci) {
                self.wards.remove(k);
            }
        }
        self.wards.push(Ward { pos: p, team, owner: ci, t: WARD_LIFE });
    }

    /// Déclenche l'effet actif de l'objet d'un emplacement d'inventaire.
    pub fn cmd_item(&mut self, ci: usize, slot: usize, aim: Vec2) -> bool {
        let Some(&it) = self.champs[ci].items.get(slot) else { return false };
        let Some((kind, v)) = ITEMS[it as usize].active() else { return false };
        let k = kind as usize - FIRST_ACTIVE;
        let i = self.champs[ci].unit;
        let cleanse = kind == IFx::ActCleanse;
        if !self.units[i].alive || self.champs[ci].act_cd[k] > 0.0 || (self.units[i].stun > 0.0 && !cleanse) {
            return false;
        }
        let (pos, team, ap) = (self.units[i].pos, self.units[i].team, self.units[i].ap);
        match kind {
            IFx::ActStasis => {
                let u = &mut self.units[i];
                u.stasis_t = v;
                u.stun = u.stun.max(v);
                u.windup_t = 0.0;
                self.champs[ci].path.clear();
                self.champs[ci].order = Order::Hold;
                self.fx(FxKind::Ring, pos, pos, 1.6, [1.0, 0.85, 0.3], v);
            }
            IFx::ActCleanse => {
                let u = &mut self.units[i];
                u.stun = 0.0;
                u.slow_t = 0.0;
                u.burn_t = 0.0;
                u.wound_t = 0.0;
                self.fx(FxKind::Ring, pos, pos, 1.8, [0.8, 1.0, 1.0], 0.5);
            }
            IFx::ActHaste => {
                self.champs[ci].buffs.push(Buff { t: 4.0, as_pct: 0.0, armor: 0.0, ms_pct: v, regen: 0.0 });
                self.fx(FxKind::Ring, pos, pos, 1.6, [0.6, 1.0, 0.7], 0.5);
            }
            IFx::ActFury => {
                self.champs[ci].buffs.push(Buff { t: 5.0, as_pct: v, armor: 0.0, ms_pct: 0.15, regen: 0.0 });
                self.fx(FxKind::Ring, pos, pos, 1.6, [1.0, 0.5, 0.3], 0.5);
            }
            IFx::ActDash => {
                let d = aim - pos;
                let len = d.length();
                if len < 0.01 {
                    return false;
                }
                let np = self.map.clamp(pos + d / len * len.min(v), 0.5);
                self.units[i].pos = np;
                self.units[i].windup_t = 0.0;
                self.champs[ci].dash = None;
                self.champs[ci].path.clear();
                self.fx(FxKind::Blink, pos, np, 1.0, [0.8, 0.7, 1.0], 0.4);
            }
            IFx::ActShield => {
                let u = &mut self.units[i];
                u.shield = u.shield.max(v);
                u.shield_t = 4.0;
                self.fx(FxKind::Ring, pos, pos, 1.6, [0.9, 0.95, 1.0], 0.5);
            }
            IFx::ActHeal => {
                for k2 in 0..self.units.len() {
                    let u = &mut self.units[k2];
                    if u.alive && u.team == team && u.kind == Kind::Champion && u.pos.distance(pos) <= 6.0 {
                        let amount = if u.wound_t > 0.0 { v * 0.6 } else { v };
                        u.hp = (u.hp + amount).min(u.max_hp);
                        let up = u.pos;
                        self.events.push(Event::Text { x: up.x, z: up.y, text: format!("+{:.0}", amount), color: [0.4, 1.0, 0.5], big: false });
                    }
                }
                self.fx(FxKind::Ring, pos, pos, 6.0, [0.4, 1.0, 0.5], 0.6);
            }
            IFx::ActNuke => {
                let d = aim - pos;
                let target = if d.length() > 7.0 { pos + d.normalize() * 7.0 } else { aim };
                self.fx(FxKind::Ring, target, target, 2.6, [0.6, 0.8, 1.0], 0.5);
                self.aoe(i, team, target, 2.6, v + 0.3 * ap, DType::Magic, OnHit::Slow(0.25, 1.0));
            }
            IFx::ActSlow => {
                self.fx(FxKind::Ring, pos, pos, 5.0, [0.7, 0.85, 1.0], 0.5);
                self.aoe(i, team, pos, 5.0, 1.0, DType::Magic, OnHit::Slow(v, 2.0));
            }
            _ => return false,
        }
        self.champs[ci].act_cd[k] = kind.cooldown();
        self.champs[ci].recall = 0.0;
        true
    }

    /// Effets d'objets déclenchés par une attaque de base d'un champion.
    fn item_on_hit(&mut self, src: usize, tgt: usize) {
        let ci = self.units[src].ci;
        if ci == NONE || !self.units[tgt].alive || self.units[tgt].is_structure() {
            return;
        }
        let fx = self.champs[ci].ifx;
        let champ_tgt = self.units[tgt].kind == Kind::Champion;
        self.proc = true;
        if fx[FX_ONHIT] > 0.0 {
            self.damage(Some(src), tgt, fx[FX_ONHIT], DType::Magic, false);
        }
        if fx[FX_ONHITHP] > 0.0 && self.units[tgt].alive {
            let mut d = self.units[tgt].hp * fx[FX_ONHITHP];
            if !champ_tgt {
                d = d.min(60.0);
            }
            self.damage(Some(src), tgt, d, DType::Phys, false);
        }
        if fx[FX_ENERGIZE] > 0.0 {
            self.champs[ci].energ += 1;
            if self.champs[ci].energ >= 3 {
                self.champs[ci].energ = 0;
                if self.units[tgt].alive {
                    let (a, b) = (self.units[src].pos, self.units[tgt].pos);
                    self.fx(FxKind::Beam, a, b, 0.3, [1.0, 0.95, 0.4], 0.25);
                    self.damage(Some(src), tgt, fx[FX_ENERGIZE], DType::Magic, false);
                }
            }
        }
        self.proc = false;
        if fx[FX_CHILL] > 0.0 && self.units[tgt].alive {
            let u = &mut self.units[tgt];
            u.slow_pct = u.slow_pct.max(fx[FX_CHILL]);
            u.slow_t = u.slow_t.max(1.0 * (1.0 - u.tenacity));
        }
        let c = &mut self.champs[ci];
        if fx[FX_RAGE] > 0.0 {
            c.rage = (c.rage + 1).min(6);
            c.rage_t = 4.0;
        }
        if fx[FX_SWIFT] > 0.0 {
            c.swift_t = 2.0;
        }
        if fx[FX_MANAFLOW] > 0.0 {
            let u = &mut self.units[src];
            u.mana = (u.mana + fx[FX_MANAFLOW]).min(u.max_mana);
        }
    }

    pub fn cmd_potion(&mut self, ci: usize) {
        let c = &mut self.champs[ci];
        if c.potions > 0 && c.potion_t <= 0.0 && self.units[c.unit].alive {
            c.potions -= 1;
            c.potion_t = 15.0;
        }
    }

    pub fn cmd_buy(&mut self, ci: usize, item: u8) -> bool {
        if !self.can_shop(ci) {
            return false;
        }
        let c = &mut self.champs[ci];
        if item == POTION_ID {
            if c.gold >= POTION_COST && c.potions < 5 {
                c.gold -= POTION_COST;
                c.potions += 1;
                return true;
            }
            return false;
        }
        if item as usize >= ITEMS.len() {
            return false;
        }
        let def = &ITEMS[item as usize];
        if def.consumable() {
            // Consommé à l'achat : effet immédiat ou élixir de trois minutes.
            if c.gold < def.cost {
                return false;
            }
            let unit = c.unit;
            for &(k, v) in def.fx {
                match k {
                    IFx::Heal => {
                        let u = &mut self.units[unit];
                        if !u.alive || u.hp >= u.max_hp {
                            return false;
                        }
                        u.hp = (u.hp + v).min(u.max_hp);
                    }
                    IFx::Mana => {
                        let u = &mut self.units[unit];
                        if u.mana >= u.max_mana {
                            return false;
                        }
                        u.mana = (u.mana + v).min(u.max_mana);
                    }
                    IFx::ElixAd => c.elix[0] = (v, ELIXIR_TIME),
                    IFx::ElixAp => c.elix[1] = (v, ELIXIR_TIME),
                    IFx::ElixHp => c.elix[2] = (v, ELIXIR_TIME),
                    IFx::WardRefill => {
                        if c.wards >= WARD_MAX {
                            return false;
                        }
                        c.wards += 1;
                    }
                    _ => {}
                }
            }
            c.gold -= def.cost;
            return true;
        }
        let (cost, mut used) = combine_cost(&c.items, item);
        if c.gold < cost || c.items.len() - used.len() >= 6 {
            return false;
        }
        used.sort_unstable_by(|a, b| b.cmp(a));
        for k in used {
            c.items.remove(k);
        }
        c.items.push(item);
        c.gold -= cost;
        true
    }

    pub fn cmd_sell(&mut self, ci: usize, slot: usize) {
        if !self.can_shop(ci) {
            return;
        }
        let c = &mut self.champs[ci];
        if slot < c.items.len() {
            let it = c.items.remove(slot);
            c.gold += ITEMS[it as usize].cost * 0.7;
        }
    }

    pub fn cmd_summoner(&mut self, ci: usize, slot: usize, aim: Vec2) -> bool {
        let i = self.champs[ci].unit;
        if !self.units[i].alive || self.units[i].stun > 0.0 || self.champs[ci].sum_cds[slot] > 0.0 {
            return false;
        }
        let pos = self.units[i].pos;
        if slot == 0 {
            let d = aim - pos;
            let len = d.length();
            if len < 0.01 {
                return false;
            }
            let np = self.map.clamp(pos + d / len * len.min(BLINK_RANGE), 0.5);
            self.units[i].pos = np;
            self.units[i].windup_t = 0.0;
            self.champs[ci].dash = None;
            self.champs[ci].path.clear();
            self.fx(FxKind::Blink, pos, np, 1.2, [1.0, 0.95, 0.5], 0.4);
        } else {
            let heal = 80.0 + 20.0 * self.champs[ci].level as f32;
            let u = &mut self.units[i];
            u.hp = (u.hp + heal).min(u.max_hp);
            self.champs[ci].buffs.push(Buff { t: 1.5, as_pct: 0.0, armor: 0.0, ms_pct: 0.3, regen: 0.0 });
            self.fx(FxKind::Ring, pos, pos, 2.0, [0.4, 1.0, 0.5], 0.6);
            self.events.push(Event::Text { x: pos.x, z: pos.y, text: format!("+{:.0}", heal), color: [0.4, 1.0, 0.5], big: false });
        }
        self.champs[ci].sum_cds[slot] = SUMMONER_CD[slot];
        self.champs[ci].recall = 0.0;
        true
    }

    pub fn cmd_cast(&mut self, ci: usize, slot: usize, aim: Vec2) -> bool {
        let ok = self.cast_inner(ci, slot, aim);
        if ok {
            let c = &mut self.champs[ci];
            if c.ifx[FX_SPELLBLADE] > 0.0 && c.blade_cd <= 0.0 {
                c.blade_ready = true;
            }
        }
        ok
    }

    fn cast_inner(&mut self, ci: usize, slot: usize, aim: Vec2) -> bool {
        let c = &self.champs[ci];
        let i = c.unit;
        let u = &self.units[i];
        if !u.alive || u.stun > 0.0 || c.dash.is_some() {
            return false;
        }
        let rank = c.ranks[slot] as usize;
        if rank == 0 || c.cds[slot] > 0.0 {
            return false;
        }
        let def = &CHAMPS[c.def].abilities[slot];
        let r = rank - 1;
        let cost = def.cost[r];
        if u.mana < cost {
            return false;
        }
        let pos = u.pos;
        let team = c.team;
        let mut d = aim - pos;
        let mut dist = d.length();
        if dist < 0.01 {
            d = Vec2::new(u.facing.cos(), u.facing.sin());
            dist = 0.0;
        } else {
            d /= dist;
        }
        let amount = def.dmg.base[r] + def.dmg.ad * u.ad + def.dmg.ap * u.ap;
        let dtype = if def.dmg.magic { DType::Magic } else { DType::Phys };
        let cd = def.cd[r] * 100.0 / (100.0 + u.haste);
        let max_hp = u.max_hp;
        let on_hit = def.on_hit;
        let color = def.color;

        match def.cast {
            Cast::Skillshot { range, speed, width, pierce, champ_only } => {
                let id = self.next_proj;
                self.next_proj += 1;
                self.projectiles.push(Projectile {
                    id,
                    kind: ProjKind::Line { left: range, width, pierce, champ_only, hit: Vec::new() },
                    pos: pos + d * 0.6,
                    dir: d,
                    speed,
                    source: i,
                    team,
                    amount,
                    dtype,
                    on_hit,
                    crit: false,
                    color,
                    size: width * 0.5,
                });
            }
            Cast::GroundAoe { range, radius, delay } => {
                let p = pos + d * dist.min(range);
                self.zones.push(Zone { pos: p, radius, delay, total: delay, team, source: i, amount, dtype, on_hit, color });
            }
            Cast::SelfAoe { radius } => {
                self.zones.push(Zone { pos, radius, delay: 0.12, total: 0.12, team, source: i, amount, dtype, on_hit, color });
            }
            Cast::Dash { range, speed, hit_radius, end_radius } => {
                let to = self.map.clamp(pos + d * dist.clamp(1.0, range), 0.5);
                self.champs[ci].dash = Some(Dash { to, speed, hit_radius, end_radius, amount, dtype, on_hit, hit: Vec::new(), color });
                self.champs[ci].path.clear();
            }
            Cast::Empower { duration } => {
                self.champs[ci].empower = Some(Empower { t: duration, amount, on_hit });
                self.units[i].attack_cd = 0.0;
            }
            Cast::Buff { duration, as_pct, armor, ms_pct, shield, shield_hp, regen } => {
                self.champs[ci].buffs.push(Buff { t: duration, as_pct: as_pct[r], armor: armor[r], ms_pct, regen: regen[r] });
                if shield[r] > 0.0 {
                    let u = &mut self.units[i];
                    u.shield = shield[r] + shield_hp * max_hp;
                    u.shield_t = duration;
                }
                self.fx(FxKind::Ring, pos, pos, 1.6, color, 0.5);
            }
        }
        let u = &mut self.units[i];
        u.mana -= cost;
        u.windup_t = 0.0;
        if dist > 0.0 {
            u.facing = d.y.atan2(d.x);
        }
        let c = &mut self.champs[ci];
        c.cds[slot] = cd;
        c.recall = 0.0;
        true
    }

    // ------------------------------------------------------------ effets

    pub fn fx(&mut self, kind: FxKind, a: Vec2, b: Vec2, radius: f32, color: [f32; 3], dur: f32) {
        self.events.push(Event::Fx { kind, x: a.x, z: a.y, x2: b.x, z2: b.y, radius, color, dur });
    }

    fn feed(&mut self, s: String) {
        self.events.push(Event::Feed(s));
    }

    fn apply_on_hit(&mut self, src: usize, tgt: usize, on_hit: OnHit) {
        if !self.units[tgt].alive || self.units[tgt].is_structure() {
            return;
        }
        let spos = self.units[src].pos;
        let epic = self.units[tgt].kind == Kind::Monster(MonsterKind::Epic);
        let u = &mut self.units[tgt];
        match on_hit {
            OnHit::None => {}
            OnHit::Slow(pct, dur) => {
                u.slow_pct = u.slow_pct.max(pct);
                u.slow_t = u.slow_t.max(dur * (1.0 - u.tenacity));
            }
            OnHit::Stun(dur) => {
                if !epic {
                    u.stun = u.stun.max(dur * (1.0 - u.tenacity));
                    u.windup_t = 0.0;
                }
            }
            OnHit::Pull => {
                if !epic {
                    let d = (u.pos - spos).normalize_or_zero();
                    u.pos = spos + d * 1.6;
                    u.stun = u.stun.max(0.4);
                    u.windup_t = 0.0;
                }
            }
        }
    }

    fn call_aggro(&mut self, attacker: usize, defender_team: u8) {
        let apos = self.units[attacker].pos;
        for u in self.units.iter_mut() {
            if !u.alive || u.team != defender_team {
                continue;
            }
            let d = u.pos.distance(apos);
            match u.kind {
                Kind::Tower => {
                    if d <= TOWER_RANGE + u.radius + 0.65 && u.target != Some(attacker) {
                        u.target = Some(attacker);
                        u.heat = 0.0;
                    }
                }
                Kind::Minion(_) => {
                    if d <= 8.0 {
                        u.target = Some(attacker);
                        u.aggro_t = 2.5;
                    }
                }
                _ => {}
            }
        }
    }

    /// Inflige des dégâts et renvoie le total absorbé (bouclier compris).
    pub fn damage(&mut self, src: Option<usize>, tgt: usize, raw: f32, dtype: DType, crit: bool) -> f32 {
        if !self.units[tgt].alive || raw <= 0.0 || self.units[tgt].stasis_t > 0.0 {
            return 0.0;
        }
        let src_ci = src.map_or(NONE, |s| self.units[s].ci);
        let time = self.time;
        let mut raw = raw;
        // Pénétrations et bonus de dégâts de la source ; effets d'objets du champion source.
        let (mut leth, mut apen, mut mpen, mut mpen_pct) = (0.0, 0.0, 0.0, 0.0);
        let sfx = if src_ci != NONE { self.champs[src_ci].ifx } else { [0.0; FX_COUNT] };
        if let Some(s) = src {
            let su = &self.units[s];
            leth = su.leth;
            apen = su.apen;
            mpen = su.mpen;
            mpen_pct = su.mpen_pct;
            let tu = &self.units[tgt];
            if src_ci != NONE {
                if tu.max_hp > su.max_hp {
                    raw *= 1.0 + sfx[FX_GIANT];
                }
                if tu.is_monster() {
                    raw *= 1.0 + sfx[FX_HUNTER];
                }
                if tu.is_structure() {
                    raw *= 1.0 + sfx[FX_SIEGE];
                }
            } else if tu.ci != NONE && !su.is_structure() {
                // Garde : les coups des sbires et des monstres sont amortis.
                let g = self.champs[tu.ci].ifx[FX_GUARD];
                raw = (raw - g).max(raw * 0.3);
            }
        }
        let ability = src_ci != NONE && !self.attacking && !self.proc;
        let u = &mut self.units[tgt];
        let total = match dtype {
            DType::Phys => raw * 100.0 / (100.0 + (u.armor.max(0.0) * (1.0 - apen) - leth).max(0.0)),
            DType::Magic => raw * 100.0 / (100.0 + (u.mr.max(0.0) * (1.0 - mpen_pct) - mpen).max(0.0)),
            DType::True => raw,
        };
        u.combat_t = time;
        let mut amount = total;
        if u.shield > 0.0 {
            let a = u.shield.min(amount);
            u.shield -= a;
            amount -= a;
        }
        u.hp -= amount;
        if src_ci != NONE {
            u.last_champ = src_ci;
            u.last_champ_t = time;
        }
        if u.is_monster() && u.target.is_none() {
            u.target = src;
        }
        let pos = u.pos;
        let tgt_ci = u.ci;
        let tgt_team = u.team;
        let mut dead = u.hp <= 0.0;
        let champ_src = src_ci != NONE;
        if champ_src {
            // Effets d'objets de l'attaquant.
            let champ_tgt = tgt_ci != NONE;
            let u = &mut self.units[tgt];
            if sfx[FX_WOUND] > 0.0 {
                u.wound_t = 3.0;
            }
            if !dead && champ_tgt && sfx[FX_EXECUTE] > 0.0 && u.hp < u.max_hp * sfx[FX_EXECUTE] {
                u.hp = 0.0;
                dead = true;
                self.events.push(Event::Text { x: pos.x, z: pos.y, text: "Coup de grâce".to_string(), color: [1.0, 0.3, 0.25], big: true });
            }
            if ability && !dead {
                let u = &mut self.units[tgt];
                if sfx[FX_BURN] > 0.0 {
                    let mut dps = u.max_hp * sfx[FX_BURN] / 3.0;
                    if !champ_tgt {
                        dps = dps.min(40.0);
                    }
                    u.burn_t = 3.0;
                    u.burn_dps = u.burn_dps.max(dps);
                    u.burn_src = src.unwrap_or(NONE);
                }
                if sfx[FX_FROST] > 0.0 && !u.is_structure() {
                    u.slow_pct = u.slow_pct.max(sfx[FX_FROST]);
                    u.slow_t = u.slow_t.max(1.0 * (1.0 - u.tenacity));
                }
                if sfx[FX_SWIFT] > 0.0 {
                    self.champs[src_ci].swift_t = 2.0;
                }
            }
            if let Some(s) = src {
                let su = &mut self.units[s];
                su.combat_t = time;
                if su.alive && su.omni > 0.0 {
                    let k = if su.wound_t > 0.0 { 0.6 } else { 1.0 };
                    su.hp = (su.hp + total * su.omni * k).min(su.max_hp);
                }
            }
        }
        if tgt_ci != NONE {
            // Effets d'objets du défenseur.
            let tfx = self.champs[tgt_ci].ifx;
            if !dead && tfx[FX_LIFELINE] > 0.0 && self.champs[tgt_ci].lifeline_cd <= 0.0 && self.units[tgt].hp < self.units[tgt].max_hp * 0.3 {
                self.champs[tgt_ci].lifeline_cd = 90.0;
                let u = &mut self.units[tgt];
                u.shield = u.shield.max(tfx[FX_LIFELINE]);
                u.shield_t = 4.0;
                self.fx(FxKind::Ring, pos, pos, 1.6, [0.9, 0.95, 1.0], 0.5);
            }
            if dead && tfx[FX_REVIVE] > 0.0 && self.champs[tgt_ci].revive_cd <= 0.0 {
                self.champs[tgt_ci].revive_cd = 300.0;
                let u = &mut self.units[tgt];
                u.hp = u.max_hp * 0.5;
                u.stasis_t = 1.5;
                u.stun = u.stun.max(1.5);
                u.burn_t = 0.0;
                dead = false;
                self.fx(FxKind::Ring, pos, pos, 2.2, [1.0, 0.8, 0.3], 1.5);
                self.events.push(Event::Text { x: pos.x, z: pos.y, text: "Renaissance".to_string(), color: [1.0, 0.85, 0.3], big: true });
            }
            if self.attacking && !self.proc && tfx[FX_THORNS] > 0.0 {
                if let Some(s) = src.filter(|&s| self.units[s].alive && !self.units[s].is_structure()) {
                    self.proc = true;
                    let was = std::mem::replace(&mut self.attacking, false);
                    self.damage(Some(tgt), s, tfx[FX_THORNS], DType::Magic, false);
                    self.attacking = was;
                    self.proc = false;
                    self.units[s].wound_t = 3.0;
                }
            }
        }
        if dead && champ_src {
            if tgt_ci != NONE {
                let c = &mut self.champs[src_ci];
                c.trophy = (c.trophy + 1).min(10);
                self.champs[tgt_ci].trophy /= 2;
            } else if !self.units[tgt].is_structure() {
                self.champs[src_ci].gold += sfx[FX_BOUNTY];
            }
        }
        if (champ_src || tgt_ci != NONE) && total >= 1.0 {
            let color = if tgt_ci != NONE && !champ_src {
                [1.0, 0.35, 0.3]
            } else {
                match dtype {
                    DType::Phys => [1.0, 0.75, 0.35],
                    DType::Magic => [0.75, 0.55, 1.0],
                    DType::True => [1.0, 1.0, 1.0],
                }
            };
            self.events.push(Event::Text { x: pos.x, z: pos.y, text: format!("{:.0}", total), color, big: crit });
        }
        if tgt_ci != NONE {
            self.champs[tgt_ci].recall = 0.0;
            if champ_src {
                self.call_aggro(src.unwrap(), tgt_team);
            }
        }
        if dead {
            self.kill(src, tgt);
        }
        total
    }

    fn gain_xp(&mut self, ci: usize, xp: f32) {
        let c = &mut self.champs[ci];
        c.xp += xp;
        let mut leveled = false;
        while c.level < 18 && c.xp >= xp_need(c.level) {
            c.xp -= xp_need(c.level);
            c.level += 1;
            c.skill_points += 1;
            leveled = true;
        }
        if leveled {
            let p = self.units[c.unit].pos;
            self.fx(FxKind::Ring, p, p, 2.2, [1.0, 0.9, 0.4], 0.8);
        }
    }

    /// Partage l'XP entre les champions vivants de l'équipe proches de `pos`.
    fn share_xp(&mut self, team: u8, pos: Vec2, xp: f32) {
        let near: Vec<usize> = self.team_champs(team).filter(|&ci| self.units[self.champs[ci].unit].alive && self.units[self.champs[ci].unit].pos.distance(pos) <= XP_RANGE).collect();
        if near.is_empty() {
            return;
        }
        let each = if near.len() == 1 { xp } else { xp * 1.3 / near.len() as f32 };
        for ci in near {
            self.gain_xp(ci, each);
        }
    }

    fn kill(&mut self, src: Option<usize>, tgt: usize) {
        let time = self.time;
        let (kind, team, pos, gold, xp, tgt_ci, last_champ) = {
            let u = &mut self.units[tgt];
            u.alive = false;
            u.hp = 0.0;
            u.shield = 0.0;
            u.stun = 0.0;
            u.slow_t = 0.0;
            u.windup_t = 0.0;
            u.target = None;
            let lc = if time - u.last_champ_t < 10.0 { u.last_champ } else { NONE };
            (u.kind, u.team, u.pos, u.gold, u.xp, u.ci, lc)
        };
        // Champion crédité : l'auteur du coup, sinon le dernier champion à avoir touché la cible.
        let src_ci = src.map_or(NONE, |s| self.units[s].ci);
        let killer = if src_ci != NONE { src_ci } else { last_champ };
        let team_n = self.map.team_size;
        // Plus personne ne doit viser cette unité.
        for u in self.units.iter_mut() {
            if u.target == Some(tgt) {
                u.target = None;
            }
        }
        for c in self.champs.iter_mut() {
            if c.order == Order::Attack(tgt) {
                c.order = Order::None;
            }
        }
        match kind {
            Kind::Minion(_) => {
                self.graveyard.push_back((tgt, time));
                self.share_xp(1 - team, pos, xp);
                if src_ci != NONE {
                    self.champs[src_ci].gold += gold;
                    self.champs[src_ci].cs += 1;
                    self.events.push(Event::Text { x: pos.x, z: pos.y, text: format!("+{:.0}", gold), color: [1.0, 0.85, 0.2], big: false });
                }
            }
            Kind::Monster(mk) => {
                self.graveyard.push_back((tgt, time));
                if killer != NONE {
                    let kteam = self.champs[killer].team;
                    if mk == MonsterKind::Epic {
                        let variant = self.units[tgt].variant;
                        let (name, gold_each, xp_each) = match variant {
                            1 => ("Ryūjin, le dragon des eaux", 150.0, 250.0),
                            2 => ("Raijin, le démon du tonnerre", 260.0, 420.0),
                            _ => ("le Daitengu", 150.0, 250.0),
                        };
                        let list: Vec<usize> = self.team_champs(kteam).collect();
                        for ci in list {
                            self.champs[ci].gold += gold_each;
                            self.gain_xp(ci, xp_each);
                            // Bénédiction : Raijin donne une longue fureur, les autres un élan plus court.
                            let buff = match variant {
                                2 => Buff { t: 150.0, as_pct: 0.2, armor: 10.0, ms_pct: 0.08, regen: 8.0 },
                                1 => Buff { t: 90.0, as_pct: 0.0, armor: 0.0, ms_pct: 0.0, regen: 14.0 },
                                _ => Buff { t: 90.0, as_pct: 0.0, armor: 0.0, ms_pct: 0.12, regen: 4.0 },
                            };
                            self.champs[ci].buffs.push(buff);
                            let u = &mut self.units[self.champs[ci].unit];
                            if u.alive {
                                u.hp = (u.hp + u.max_hp * 0.3).min(u.max_hp);
                            }
                        }
                        self.fx(FxKind::Burst, pos, pos, 6.0, WILD, 1.2);
                        self.feed(format!("L'équipe {} a vaincu {} ! (+{:.0} or chacun et une bénédiction)", TEAM_NAMES[kteam as usize], name, gold_each));
                    } else {
                        self.champs[killer].gold += gold;
                        self.champs[killer].cs += 1;
                        self.share_xp(kteam, pos, xp);
                        self.events.push(Event::Text { x: pos.x, z: pos.y, text: format!("+{:.0}", gold), color: [1.0, 0.85, 0.2], big: false });
                    }
                }
            }
            Kind::Champion => {
                let level = self.champs[tgt_ci].level;
                {
                    let c = &mut self.champs[tgt_ci];
                    c.deaths += 1;
                    c.respawn = 6.0 + 2.2 * level as f32;
                    c.order = Order::None;
                    c.dash = None;
                    c.empower = None;
                    c.buffs.clear();
                    c.path.clear();
                    c.recall = 0.0;
                }
                self.fx(FxKind::Burst, pos, pos, 2.5, team_color(team), 0.8);
                let victim = CHAMPS[self.champs[tgt_ci].def].name;
                if killer != NONE && self.champs[killer].team != team {
                    self.champs[killer].kills += 1;
                    self.champs[killer].gold += 300.0;
                    let kteam = self.champs[killer].team;
                    self.share_xp(kteam, pos, 120.0 + 60.0 * level as f32);
                    self.gain_xp(killer, 30.0);
                    let name = CHAMPS[self.champs[killer].def].name;
                    self.feed(format!("{} ({}) a éliminé {} !", name, TEAM_NAMES[kteam as usize], victim));
                } else {
                    self.feed(format!("{} ({}) a été exécuté.", victim, TEAM_NAMES[team as usize]));
                }
            }
            Kind::Tower | Kind::Inhibitor => {
                let enemy = 1 - team;
                let share = if team_n == 1 { gold } else { gold * 0.5 };
                let list: Vec<usize> = self.team_champs(enemy).collect();
                for ci in list {
                    self.champs[ci].gold += share;
                }
                if killer != NONE && team_n > 1 {
                    self.champs[killer].gold += gold * 0.3;
                }
                self.share_xp(enemy, pos, xp);
                self.fx(FxKind::Burst, pos, pos, 4.0, [1.0, 0.7, 0.3], 1.0);
                if kind == Kind::Tower {
                    self.feed(format!("Une tourelle de l'équipe {} est détruite !", TEAM_NAMES[team as usize]));
                } else {
                    for inh in self.inhibs.iter_mut() {
                        if inh.0 == tgt {
                            inh.1 = INHIB_RESPAWN;
                        }
                    }
                    self.feed(format!("Un inhibiteur de l'équipe {} est détruit !", TEAM_NAMES[team as usize]));
                }
            }
            Kind::Nexus => {
                let enemy = 1 - team;
                self.winner = Some(enemy);
                self.fx(FxKind::Burst, pos, pos, 8.0, [1.0, 0.9, 0.6], 2.0);
                self.feed(format!("Victoire de l'équipe {} !", TEAM_NAMES[enemy as usize]));
            }
        }
    }

    fn aoe(&mut self, src: usize, team: u8, pos: Vec2, radius: f32, amount: f32, dtype: DType, on_hit: OnHit) {
        let targets: Vec<usize> = (0..self.units.len())
            .filter(|&k| {
                let o = &self.units[k];
                o.alive && o.team != team && !o.is_structure() && o.pos.distance(pos) <= radius + o.radius
            })
            .collect();
        for k in targets {
            self.damage(Some(src), k, amount, dtype, false);
            self.apply_on_hit(src, k, on_hit);
        }
    }

    // ------------------------------------------------------------ déplacement et attaques

    fn move_toward(&mut self, i: usize, dest: Vec2, dt: f32) -> bool {
        let pos = self.units[i].pos;
        let rad = self.units[i].radius;
        let mut d = dest - pos;
        let dist = d.length();
        // Contournement des structures situées sur le trajet.
        if dist > 0.05 {
            let dirv = d / dist;
            let mut best = f32::MAX;
            for si in 0..self.map.structs.len() {
                let s = &self.units[si];
                if !s.alive || (s.pos.x - pos.x).abs() > 8.0 || (s.pos.y - pos.y).abs() > 8.0 {
                    continue;
                }
                let min = s.radius + rad + 0.15;
                if s.pos.distance(dest) < min {
                    continue;
                }
                let rel = s.pos - pos;
                let ahead = rel.dot(dirv);
                let lateral = dirv.perp().dot(rel);
                if ahead > 0.0 && ahead < dist && ahead < min + 3.0 && lateral.abs() < min && ahead < best {
                    best = ahead;
                    let side = if lateral > 0.0 || (lateral == 0.0 && i % 2 == 0) { -1.0 } else { 1.0 };
                    d = s.pos + dirv.perp() * side * min * 1.15 - pos;
                }
            }
        }
        let u = &mut self.units[i];
        u.windup_t = 0.0;
        let slow = if u.slow_t > 0.0 { 1.0 - u.slow_pct } else { 1.0 };
        let step = u.move_speed * slow * dt;
        if dist <= step || dist < 0.02 {
            u.pos = dest;
            true
        } else {
            let dl = d.length().max(1e-4);
            u.pos += d / dl * step;
            u.facing = d.y.atan2(d.x);
            u.moving = true;
            false
        }
    }

    /// Déplacement d'un champion avec recherche de chemin ; renvoie vrai à l'arrivée.
    fn nav_move(&mut self, ci: usize, dest: Vec2, dt: f32) -> bool {
        let i = self.champs[ci].unit;
        let pos = self.units[i].pos;
        let map = self.map;
        {
            let c = &mut self.champs[ci];
            c.repath_t -= dt;
            let moved = c.path_dest.distance(dest) > 0.75;
            if c.path.is_empty() || (moved && c.repath_t <= 0.0) {
                c.path = map.find_path(pos, dest);
                c.path_dest = dest;
                c.repath_t = 0.35;
            } else if moved && c.path.len() == 1 && map.los(pos, dest, 0.45) {
                c.path[0] = dest;
                c.path_dest = dest;
            }
        }
        let wp = self.champs[ci].path[0];
        if self.move_toward(i, wp, dt) {
            self.champs[ci].path.remove(0);
        }
        self.champs[ci].path.is_empty()
    }

    fn attack_tick(&mut self, i: usize, tgt: usize, dt: f32) {
        let tp = self.units[tgt].pos;
        let u = &mut self.units[i];
        let d = tp - u.pos;
        if d.length_squared() > 1e-6 {
            u.facing = d.y.atan2(d.x);
        }
        if u.windup_t > 0.0 {
            if u.windup_tgt != tgt {
                u.windup_t = 0.0;
                u.attack_cd = 0.0;
            } else {
                u.windup_t -= dt;
                if u.windup_t <= 0.0 {
                    u.windup_t = 0.0;
                    self.fire(i, tgt);
                }
                return;
            }
        }
        if u.attack_cd <= 0.0 {
            let period = 1.0 / u.atk_speed.max(0.1);
            u.attack_cd = period;
            u.windup_total = (period * 0.25).clamp(0.08, 0.4);
            u.windup_t = u.windup_total;
            u.windup_tgt = tgt;
        }
    }

    fn fire(&mut self, i: usize, tgt: usize) {
        let (kind, team, pos, ad, crit_ch, ranged, heat, ci) = {
            let u = &self.units[i];
            (u.kind, u.team, u.pos, u.ad, u.crit, u.ranged, u.heat, u.ci)
        };
        let (tk, t_max) = (self.units[tgt].kind, self.units[tgt].max_hp);
        let mut amount = ad;
        let mut dtype = DType::Phys;
        let mut on_hit = OnHit::None;
        let mut crit = false;
        let mut speed = 18.0;
        let mut size = 0.22;
        let mut color = team_color(team);
        match kind {
            Kind::Champion => {
                let ap = self.units[i].ap;
                let c = &mut self.champs[ci];
                if c.blade_ready {
                    // Lame enchantée : coup renforcé après un sort.
                    c.blade_ready = false;
                    c.blade_cd = 1.5;
                    amount += (ad + 0.5 * ap) * c.ifx[FX_SPELLBLADE];
                }
                let crit_mult = 1.75 + c.ifx[FX_CRITPOWER];
                if self.rng.f() < crit_ch {
                    amount *= crit_mult;
                    crit = true;
                }
                let c = &mut self.champs[ci];
                if let Some(e) = c.empower.take() {
                    amount += e.amount;
                    on_hit = e.on_hit;
                }
                color = CHAMPS[c.def].color;
                size = 0.28;
            }
            Kind::Tower => {
                match tk {
                    Kind::Minion(m) => {
                        dtype = DType::True;
                        amount = t_max
                            * match m {
                                MinionKind::Melee => 0.45,
                                MinionKind::Caster => 0.7,
                                MinionKind::Siege => 0.14,
                                MinionKind::Super => 0.07,
                            };
                    }
                    Kind::Champion => {
                        amount = ad * (1.0 + heat);
                        self.units[i].heat = (heat + 0.4).min(1.2);
                    }
                    _ => {}
                }
                speed = 22.0;
                size = 0.45;
            }
            Kind::Minion(_) => {
                if tk.is_structure() {
                    amount *= 0.6;
                }
            }
            _ => {}
        }
        if ranged {
            let id = self.next_proj;
            self.next_proj += 1;
            self.projectiles.push(Projectile { id, kind: ProjKind::Homing { target: tgt }, pos, dir: Vec2::X, speed, source: i, team, amount, dtype, on_hit, crit, color, size });
        } else {
            self.attack_hit(i, tgt, amount, dtype, on_hit, crit);
        }
    }

    fn attack_hit(&mut self, src: usize, tgt: usize, amount: f32, dtype: DType, on_hit: OnHit, crit: bool) {
        self.attacking = true;
        let dealt = self.damage(Some(src), tgt, amount, dtype, crit);
        self.attacking = false;
        let u = &mut self.units[src];
        if u.alive && u.lifesteal > 0.0 {
            let k = if u.wound_t > 0.0 { 0.6 } else { 1.0 };
            u.hp = (u.hp + dealt * u.lifesteal * k).min(u.max_hp);
        }
        self.apply_on_hit(src, tgt, on_hit);
        self.item_on_hit(src, tgt);
    }

    fn engage(&mut self, i: usize, tgt: usize, dt: f32) {
        let u = &self.units[i];
        let slack = if u.windup_t > 0.0 && u.windup_tgt == tgt { 1.0 } else { 0.0 };
        if self.in_range(i, tgt, slack) {
            self.attack_tick(i, tgt, dt);
        } else {
            let tp = self.units[tgt].pos;
            if u.ci != NONE {
                let ci = u.ci;
                self.nav_move(ci, tp, dt);
            } else {
                self.move_toward(i, tp, dt);
            }
        }
    }

    // ------------------------------------------------------------ champions

    /// Recalcule les statistiques d'un champion ; renvoie (régén PV, régén mana).
    pub fn recompute(&mut self, ci: usize) -> (f32, f32) {
        let c = &self.champs[ci];
        let d = &CHAMPS[c.def];
        let l = (c.level - 1) as f32;
        let mut s = ZS;
        for &it in &c.items {
            s.add(&ITEMS[it as usize].stats);
        }
        let fx = item_fx(&c.items);
        let (mut b_as, mut b_armor, mut b_ms, mut b_regen) = (0.0, 0.0, 0.0, 0.0);
        for b in &c.buffs {
            b_as += b.as_pct;
            b_armor += b.armor;
            b_ms += b.ms_pct;
            b_regen += b.regen;
        }
        // Chaque autel tenu : +5 % de dégâts ; tous les autels : +6 % de vitesse en plus.
        let owned = self.altars.iter().filter(|a| a.owner == c.team).count();
        let alt_dmg = 1.0 + 0.05 * owned as f32;
        let alt_ms = if owned > 0 && owned == self.altars.len() { 0.06 } else { 0.0 };
        let potion = if c.potion_t > 0.0 { 10.0 } else { 0.0 };
        // Aura : la plus forte parmi les champions alliés proches (soi compris).
        let my_pos = self.units[c.unit].pos;
        let mut aura = fx[FX_AURA];
        for o in &self.champs {
            let ou = &self.units[o.unit];
            if o.team == c.team && ou.alive && ou.pos.distance(my_pos) <= 9.0 {
                aura = aura.max(o.ifx[FX_AURA]);
            }
        }
        let stacks = c.trophy as f32;
        let rage = c.rage as f32 * fx[FX_RAGE];
        let swift = if c.swift_t > 0.0 { fx[FX_SWIFT] } else { 0.0 };
        let elix = [c.elix[0].0 * (c.elix[0].1 > 0.0) as u8 as f32, c.elix[1].0 * (c.elix[1].1 > 0.0) as u8 as f32, c.elix[2].0 * (c.elix[2].1 > 0.0) as u8 as f32];
        let time = self.time;
        let u = &mut self.units[c.unit];
        let max_hp = d.hp + d.hp_g * l + s.hp + elix[2];
        let max_mana = d.mana + d.mana_g * l + s.mana;
        if max_hp > u.max_hp {
            u.hp += max_hp - u.max_hp;
        }
        if max_mana > u.max_mana {
            u.mana += max_mana - u.max_mana;
        }
        u.max_hp = max_hp;
        u.max_mana = max_mana;
        u.hp = u.hp.min(max_hp);
        u.mana = u.mana.min(max_mana);
        u.ad = (d.ad + d.ad_g * l + s.ad + elix[0] + stacks * fx[FX_TROPHYAD] + max_hp * fx[FX_HPAD] + max_mana * fx[FX_MANAAD]) * alt_dmg;
        u.ap = (s.ap + elix[1] + stacks * fx[FX_TROPHY] + max_mana * fx[FX_MANAAP]) * (1.0 + fx[FX_AMP]) * alt_dmg;
        u.armor = d.armor + d.armor_g * l + s.armor + b_armor + aura;
        u.mr = d.mr + d.mr_g * l + s.mr + b_armor + aura;
        u.atk_speed = (d.atk_speed * (1.0 + d.as_g * l + s.as_pct + b_as + rage)).min(2.5);
        u.range = d.range;
        let momentum = if time - u.combat_t > 5.0 { fx[FX_MOMENTUM] } else { 0.0 };
        u.move_speed = (d.ms + s.ms + momentum) * (1.0 + b_ms + alt_ms + swift);
        u.crit = s.crit.min(1.0);
        u.lifesteal = s.lifesteal;
        u.haste = s.haste;
        u.leth = s.leth;
        u.apen = s.apen.min(0.6);
        u.mpen = s.mpen;
        u.mpen_pct = s.mpen_pct.min(0.6);
        u.omni = s.omni;
        u.tenacity = s.tenacity.min(0.6);
        self.champs[ci].ifx = fx;
        (d.hp_regen + 0.12 * l + s.regen + b_regen + potion, d.mana_regen + 0.1 * l + s.mregen)
    }

    fn upkeep(&mut self, ci: usize, dt: f32) {
        let fountain = self.fountain(self.champs[ci].team);
        let c = &mut self.champs[ci];
        for cd in c.cds.iter_mut() {
            *cd = (*cd - dt).max(0.0);
        }
        for cd in c.sum_cds.iter_mut() {
            *cd = (*cd - dt).max(0.0);
        }
        c.buffs.retain_mut(|b| {
            b.t -= dt;
            b.t > 0.0
        });
        if let Some(e) = &mut c.empower {
            e.t -= dt;
            if e.t <= 0.0 {
                c.empower = None;
            }
        }
        c.potion_t = (c.potion_t - dt).max(0.0);
        if c.wards < WARD_MAX {
            c.ward_cd -= dt;
            if c.ward_cd <= 0.0 {
                c.wards += 1;
                c.ward_cd = WARD_CD;
            }
        }
        c.gold += 2.0 * dt;
        c.blade_cd = (c.blade_cd - dt).max(0.0);
        c.lifeline_cd = (c.lifeline_cd - dt).max(0.0);
        c.revive_cd = (c.revive_cd - dt).max(0.0);
        c.swift_t = (c.swift_t - dt).max(0.0);
        for cd in c.act_cd.iter_mut() {
            *cd = (*cd - dt).max(0.0);
        }
        for e in c.elix.iter_mut() {
            e.1 = (e.1 - dt).max(0.0);
        }
        if c.rage > 0 {
            c.rage_t -= dt;
            if c.rage_t <= 0.0 {
                c.rage = 0;
            }
        }
        if c.ifx[FX_INCOME] > 0.0 {
            c.income_t += dt;
            if c.income_t >= 10.0 {
                c.income_t -= 10.0;
                c.gold += c.ifx[FX_INCOME];
            }
        }
        let i = c.unit;
        if !self.units[i].alive {
            c.respawn -= dt;
            if c.respawn <= 0.0 {
                c.respawn = 0.0;
                c.order = Order::None;
                c.path.clear();
                let u = &mut self.units[i];
                u.alive = true;
                u.pos = u.home;
                u.hp = u.max_hp;
                u.mana = u.max_mana;
                u.attack_cd = 0.0;
            }
            return;
        }
        let (hp_regen, mana_regen) = self.recompute(ci);
        let u = &mut self.units[i];
        let mut hr = hp_regen;
        let mut mr = mana_regen;
        if u.pos.distance(fountain) < 6.5 {
            hr += u.max_hp * 0.15;
            mr += u.max_mana * 0.15;
        }
        if u.wound_t > 0.0 {
            hr *= 0.6;
        }
        u.hp = (u.hp + hr * dt).min(u.max_hp);
        u.mana = (u.mana + mr * dt).min(u.max_mana);
        // Brasier : brûle les ennemis proches.
        let scorch = self.champs[ci].ifx[FX_SCORCH];
        if scorch > 0.0 {
            let (pos, team) = (self.units[i].pos, self.units[i].team);
            let near: Vec<usize> = (0..self.units.len()).filter(|&k| self.units[k].alive && self.units[k].team != team && !self.units[k].is_structure() && self.units[k].pos.distance(pos) <= 3.2 + self.units[k].radius).collect();
            self.proc = true;
            for k in near {
                if self.targetable(k) {
                    self.damage(Some(i), k, scorch * dt, DType::Magic, false);
                }
            }
            self.proc = false;
        }
    }

    fn step_champion(&mut self, ci: usize, dt: f32) {
        let i = self.champs[ci].unit;
        let team = self.champs[ci].team;
        if !self.units[i].alive {
            return;
        }
        if self.units[i].stun > 0.0 {
            self.champs[ci].dash = None;
            self.units[i].windup_t = 0.0;
            return;
        }
        if let Some(mut d) = self.champs[ci].dash.take() {
            let pos = self.units[i].pos;
            let delta = d.to - pos;
            let dist = delta.length();
            let step = d.speed * dt;
            let done = dist <= step;
            let np = if done { d.to } else { pos + delta / dist * step };
            {
                let u = &mut self.units[i];
                u.pos = np;
                u.moving = true;
                u.windup_t = 0.0;
                if dist > 0.01 {
                    u.facing = delta.y.atan2(delta.x);
                }
            }
            if d.hit_radius > 0.0 {
                let targets: Vec<usize> = (0..self.units.len())
                    .filter(|&k| {
                        let o = &self.units[k];
                        o.alive && o.team != team && !o.is_structure() && !d.hit.contains(&k) && o.pos.distance(np) <= d.hit_radius + o.radius
                    })
                    .collect();
                for k in targets {
                    d.hit.push(k);
                    self.damage(Some(i), k, d.amount, d.dtype, false);
                    self.apply_on_hit(i, k, d.on_hit);
                }
            }
            if done {
                if d.end_radius > 0.0 {
                    self.aoe(i, team, np, d.end_radius, d.amount, d.dtype, d.on_hit);
                    self.fx(FxKind::Burst, np, np, d.end_radius, d.color, 0.5);
                }
                if matches!(self.champs[ci].order, Order::Move(_)) {
                    self.champs[ci].order = Order::None;
                }
            } else if self.units[i].alive {
                self.champs[ci].dash = Some(d);
            }
            return;
        }
        if self.champs[ci].recall > 0.0 {
            self.champs[ci].recall -= dt;
            if self.champs[ci].recall <= 0.0 {
                self.champs[ci].recall = 0.0;
                self.champs[ci].order = Order::None;
                self.champs[ci].path.clear();
                let from = self.units[i].pos;
                let to = self.units[i].home;
                self.units[i].pos = to;
                self.fx(FxKind::Blink, from, to, 1.5, [0.5, 0.8, 1.0], 0.6);
            }
            return;
        }
        match self.champs[ci].order {
            Order::Move(p) => {
                if self.nav_move(ci, p, dt) {
                    self.champs[ci].order = Order::None;
                }
            }
            Order::Attack(tg) => {
                if !self.can_hit(team, tg) {
                    self.champs[ci].order = Order::None;
                } else {
                    self.engage(i, tg, dt);
                }
            }
            Order::AttackMove(p) => {
                let r = self.units[i].range + self.units[i].radius + 2.5;
                if let Some(tg) = self.acquire(i, r) {
                    self.engage(i, tg, dt);
                } else if self.nav_move(ci, p, dt) {
                    self.champs[ci].order = Order::None;
                }
            }
            Order::None => {
                let r = self.units[i].range + self.units[i].radius;
                if let Some(tg) = self.acquire(i, r) {
                    self.attack_tick(i, tg, dt);
                } else {
                    self.units[i].windup_t = 0.0;
                }
            }
            Order::Hold => {
                self.units[i].windup_t = 0.0;
            }
        }
    }

    // ------------------------------------------------------------ sbires, monstres, tourelles

    fn spawn_wave(&mut self) {
        self.wave += 1;
        let w = self.wave as f32;
        let map = self.map;
        for lane in 0..map.lanes.len() {
            let len = map.lane_len(lane);
            for team in 0..2u8 {
                let mut list = vec![MinionKind::Melee, MinionKind::Melee, MinionKind::Melee, MinionKind::Caster, MinionKind::Caster, MinionKind::Caster];
                if self.wave % 3 == 0 {
                    list.insert(3, MinionKind::Siege);
                }
                // Super-sbire si l'inhibiteur ennemi de cette voie est détruit.
                let enemy_inhib_down = self.inhibs.iter().any(|&(u, _)| self.units[u].team != team && self.units[u].lane == lane && !self.units[u].alive);
                if enemy_inhib_down {
                    list.insert(0, MinionKind::Super);
                }
                for (k, mk) in list.iter().enumerate() {
                    let (hp, ad, range, asp, ranged, gold, xp, radius) = match mk {
                        MinionKind::Melee => (480.0 + 22.0 * w, 12.0 + 0.6 * w, 0.9, 1.25, false, 21.0, 60.0, 0.45),
                        MinionKind::Caster => (290.0 + 12.0 * w, 23.0 + 1.0 * w, 5.0, 0.67, true, 14.0, 30.0, 0.42),
                        MinionKind::Siege => (850.0 + 40.0 * w, 40.0 + 1.5 * w, 6.0, 1.0, true, 60.0, 93.0, 0.6),
                        MinionKind::Super => (1500.0 + 80.0 * w, 90.0 + 3.0 * w, 1.1, 0.85, false, 60.0, 97.0, 0.75),
                    };
                    let z_sign = if k % 2 == 0 { 1.0 } else { -1.0 };
                    let off = z_sign * self.rng.range(1.5, 2.5);
                    let back = 8.0 + k as f32 * 0.9;
                    let s = if team == 0 { back } else { len - back };
                    let (c, dir) = map.lane_at(lane, s);
                    let mut u = Unit::base(Kind::Minion(*mk), team, c + dir.perp() * off, radius, hp);
                    u.ad = ad;
                    u.range = range;
                    u.atk_speed = asp;
                    u.ranged = ranged;
                    u.gold = gold;
                    u.xp = xp;
                    u.move_speed = 3.25;
                    u.lane = lane;
                    u.lane_off = off;
                    if *mk == MinionKind::Super {
                        u.armor = 30.0;
                        u.mr = 30.0;
                    }
                    self.spawn(u);
                }
            }
        }
    }

    fn step_minion(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let mut tgt = self.units[i].target.filter(|&t| self.can_hit(team, t) && self.units[t].pos.distance(pos) < 11.0);
        let chasing_champ = tgt.map_or(false, |t| self.units[t].kind == Kind::Champion) && self.units[i].aggro_t <= 0.0;
        if tgt.is_none() || (chasing_champ && self.units[i].windup_t <= 0.0 && (self.tick as usize + i) % 30 == 0) {
            tgt = if (self.tick as usize + i) % 4 == 0 || chasing_champ { self.acquire(i, 7.5) } else { None };
        }
        self.units[i].target = tgt;
        match tgt {
            Some(t) => self.engage(i, t, dt),
            None => {
                let lane = self.units[i].lane;
                let off = self.units[i].lane_off;
                let s = self.map.lane_progress(lane, pos);
                let (c, dir) = self.map.lane_at(lane, s + 3.0 * team_dir(team));
                self.move_toward(i, c + dir.perp() * off, dt);
            }
        }
    }

    fn step_monster(&mut self, i: usize, dt: f32) {
        let pos = self.units[i].pos;
        let home = self.units[i].home;
        let tgt = self.units[i].target.filter(|&t| self.units[t].alive && self.units[t].pos.distance(home) < 9.5 && pos.distance(home) < 9.0);
        self.units[i].target = tgt;
        match tgt {
            Some(t) => self.engage(i, t, dt),
            None => {
                let u = &mut self.units[i];
                u.hp = (u.hp + u.max_hp * 0.12 * dt).min(u.max_hp);
                u.windup_t = 0.0;
                if pos.distance(home) > 0.2 {
                    self.move_toward(i, home, dt);
                }
            }
        }
    }

    fn step_camps(&mut self) {
        let map = self.map;
        let minutes = self.time / 60.0;
        for k in 0..self.camps.len() {
            if self.camps[k].units.iter().any(|&u| self.units[u].alive && self.units[u].is_monster() && self.units[u].home.distance(map.camps[k].pos) < 5.0) {
                continue;
            }
            self.camps[k].timer -= 0.5;
            if self.camps[k].timer > 0.0 {
                continue;
            }
            let def = &map.camps[k];
            self.camps[k].timer = def.respawn;
            let mut list = Vec::new();
            for &(mk, off) in &def.monsters {
                let scale = 1.0 + 0.04 * minutes;
                let (hp, ad, range, asp, gold, xp, radius, armor) = match mk {
                    MonsterKind::Small => (400.0, 15.0, 1.0, 1.0, 30.0, 75.0, 0.5, 0.0),
                    MonsterKind::Big => (1250.0, 38.0, 1.2, 0.8, 90.0, 200.0, 0.85, 10.0),
                    // Raijin (variété 2) est le plus puissant des grands esprits.
                    MonsterKind::Epic if def.variant == 2 => (8200.0, 135.0, 2.2, 0.75, 0.0, 0.0, 2.1, 40.0),
                    MonsterKind::Epic => (5200.0, 105.0, 2.0, 0.7, 0.0, 0.0, 1.8, 30.0),
                };
                let mut u = Unit::base(Kind::Monster(mk), NEUTRAL, def.pos + off, radius, hp * scale);
                u.ad = ad * scale;
                u.range = range;
                u.atk_speed = asp;
                u.gold = gold;
                u.xp = xp;
                u.armor = armor;
                u.mr = armor;
                u.variant = match mk {
                    MonsterKind::Small => def.variant % 3,
                    MonsterKind::Big => def.variant % 2,
                    MonsterKind::Epic => def.variant,
                };
                u.move_speed = 3.6;
                u.facing = std::f32::consts::FRAC_PI_2;
                list.push(self.spawn(u));
            }
            self.camps[k].units = list;
        }
    }

    fn step_altar(&mut self, dt: f32) {
        for k in 0..self.altars.len() {
            let pos = self.altars[k].pos;
            let mut present = [0u32; 2];
            for c in &self.champs {
                let u = &self.units[c.unit];
                if u.alive && u.pos.distance(pos) < 3.6 {
                    present[c.team as usize] += 1;
                }
            }
            let mut captured = None;
            let mut unlocked = false;
            {
                let a = &mut self.altars[k];
                if a.lock > 0.0 {
                    a.lock -= dt;
                    if a.lock <= 0.0 {
                        a.lock = 0.0;
                        unlocked = true;
                    }
                }
                if a.lock <= 0.0 {
                    let push = if present[0] > 0 && present[1] == 0 && a.owner != 0 {
                        -1.0
                    } else if present[1] > 0 && present[0] == 0 && a.owner != 1 {
                        1.0
                    } else {
                        0.0
                    };
                    if push != 0.0 {
                        a.progress += push * dt / 6.0;
                        if a.progress.abs() >= 1.0 {
                            a.owner = if a.progress < 0.0 { 0 } else { 1 };
                            a.progress = 0.0;
                            a.lock = 90.0;
                            captured = Some(a.owner);
                        }
                    } else if present[0] == 0 && present[1] == 0 {
                        a.progress -= a.progress.signum() * (dt / 8.0).min(a.progress.abs());
                    }
                }
            }
            let side = if pos.x < 0.0 { "ouest" } else { "est" };
            if unlocked && self.altars[k].owner == NEUTRAL && k == 0 {
                self.feed("Les autels sont déverrouillés : ils peuvent être capturés.".to_string());
            }
            if let Some(team) = captured {
                let list: Vec<usize> = self.team_champs(team).collect();
                for ci in list {
                    self.champs[ci].gold += 80.0;
                }
                self.fx(FxKind::Burst, pos, pos, 5.0, team_color(team), 1.0);
                self.feed(format!("L'équipe {} a capturé l'autel {} pour 90 s !", TEAM_NAMES[team as usize], side));
            }
        }
    }

    fn step_tower(&mut self, i: usize, dt: f32) {
        let team = self.units[i].team;
        let pos = self.units[i].pos;
        let reach = self.units[i].range + self.units[i].radius;
        let mut tgt = self.units[i].target.filter(|&t| self.can_hit(team, t) && self.units[t].pos.distance(pos) <= reach + self.units[t].radius);
        if tgt.is_none() {
            let mut best_m = None;
            let mut bd_m = f32::MAX;
            let mut best_c = None;
            for (k, o) in self.units.iter().enumerate() {
                if !o.alive || o.team == team || o.team == NEUTRAL || o.is_structure() {
                    continue;
                }
                let d = o.pos.distance(pos);
                if d > reach + o.radius {
                    continue;
                }
                if o.kind == Kind::Champion {
                    best_c = Some(k);
                } else if d < bd_m {
                    bd_m = d;
                    best_m = Some(k);
                }
            }
            tgt = best_m.or(best_c);
            self.units[i].heat = 0.0;
        }
        self.units[i].target = tgt;
        match tgt {
            Some(t) => self.attack_tick(i, t, dt),
            None => self.units[i].windup_t = 0.0,
        }
    }

    fn collide(&mut self) {
        let mobile: Vec<usize> = (0..self.units.len()).filter(|&k| self.units[k].alive && !self.units[k].is_structure()).collect();
        // Tri par abscisse : on ne compare que les unités voisines.
        let mut order = mobile.clone();
        order.sort_by(|&a, &b| self.units[a].pos.x.partial_cmp(&self.units[b].pos.x).unwrap_or(std::cmp::Ordering::Equal));
        for a in 0..order.len() {
            let i = order[a];
            for &j in order.iter().skip(a + 1) {
                if self.units[j].pos.x - self.units[i].pos.x > 2.2 {
                    break;
                }
                let d = self.units[j].pos - self.units[i].pos;
                let min = (self.units[i].radius + self.units[j].radius) * 0.85;
                let len = d.length();
                if len >= min || len < 1e-4 {
                    continue;
                }
                let (ci, cj) = (self.units[i].ci, self.units[j].ci);
                if (ci != NONE && self.champs[ci].dash.is_some()) || (cj != NONE && self.champs[cj].dash.is_some()) {
                    continue;
                }
                let push = d / len * (min - len);
                let (wi, wj) = if (ci != NONE) == (cj != NONE) { (0.5, 0.5) } else if ci != NONE { (0.2, 0.8) } else { (0.8, 0.2) };
                self.units[i].pos -= push * wi;
                self.units[j].pos += push * wj;
            }
        }
        let ns = self.map.structs.len();
        let structs: Vec<(Vec2, f32)> = self.units[..ns].iter().filter(|u| u.alive).map(|u| (u.pos, u.radius)).collect();
        let map = self.map;
        for &k in &mobile {
            let dashing = self.units[k].ci != NONE && self.champs[self.units[k].ci].dash.is_some();
            let u = &mut self.units[k];
            for &(sp, sr) in &structs {
                if (sp.x - u.pos.x).abs() > 4.0 || (sp.y - u.pos.y).abs() > 4.0 {
                    continue;
                }
                let d = u.pos - sp;
                let min = sr + u.radius;
                let len = d.length();
                if len < min {
                    let n = if len > 1e-4 { d / len } else { Vec2::Y };
                    u.pos = sp + n * min;
                }
            }
            if !dashing {
                u.pos = map.clamp(u.pos, 0.4);
            }
        }
    }

    fn step_projectiles(&mut self, dt: f32) {
        let mut projs = std::mem::take(&mut self.projectiles);
        let mut keep: Vec<Projectile> = Vec::with_capacity(projs.len());
        for mut p in projs.drain(..) {
            let mut alive = true;
            match &mut p.kind {
                ProjKind::Homing { target } => {
                    let t = *target;
                    if !self.units[t].alive {
                        alive = false;
                    } else {
                        let d = self.units[t].pos - p.pos;
                        let dist = d.length();
                        let step = p.speed * dt;
                        if dist <= step + self.units[t].radius * 0.5 {
                            alive = false;
                            if self.units[p.source].kind == Kind::Tower {
                                let tp = self.units[t].pos;
                                self.fx(FxKind::Burst, tp, tp, 0.9, p.color, 0.25);
                            }
                            self.attack_hit(p.source, t, p.amount, p.dtype, p.on_hit, p.crit);
                        } else {
                            p.dir = d / dist;
                            p.pos += p.dir * step;
                        }
                    }
                }
                ProjKind::Line { left, width, pierce, champ_only, hit } => {
                    let step = p.speed * dt;
                    p.pos += p.dir * step;
                    *left -= step;
                    let mut targets = Vec::new();
                    for (k, o) in self.units.iter().enumerate() {
                        if !o.alive || o.team == p.team || o.is_structure() || hit.contains(&k) {
                            continue;
                        }
                        if *champ_only && o.kind != Kind::Champion {
                            continue;
                        }
                        if o.pos.distance(p.pos) <= *width * 0.5 + o.radius {
                            targets.push(k);
                        }
                    }
                    for k in targets {
                        hit.push(k);
                        let tp = self.units[k].pos;
                        self.damage(Some(p.source), k, p.amount, p.dtype, false);
                        self.apply_on_hit(p.source, k, p.on_hit);
                        self.fx(FxKind::Burst, tp, tp, 0.9, p.color, 0.25);
                        if !*pierce {
                            alive = false;
                            break;
                        }
                    }
                    if *left <= 0.0 {
                        alive = false;
                    }
                }
            }
            if alive {
                keep.push(p);
            }
        }
        keep.append(&mut self.projectiles);
        self.projectiles = keep;
    }

    fn step_zones(&mut self, dt: f32) {
        let mut zones = std::mem::take(&mut self.zones);
        let mut keep = Vec::with_capacity(zones.len());
        for mut z in zones.drain(..) {
            z.delay -= dt;
            if z.delay <= 0.0 {
                self.aoe(z.source, z.team, z.pos, z.radius, z.amount, z.dtype, z.on_hit);
                self.fx(FxKind::Burst, z.pos, z.pos, z.radius, z.color, 0.45);
            } else {
                keep.push(z);
            }
        }
        keep.append(&mut self.zones);
        self.zones = keep;
    }

    fn fountain_laser(&mut self, dt: f32) {
        self.laser_t -= dt;
        if self.laser_t > 0.0 {
            return;
        }
        self.laser_t = 0.5;
        for team in 0..2u8 {
            let f = self.fountain(team);
            let targets: Vec<usize> = (0..self.units.len())
                .filter(|&k| {
                    let o = &self.units[k];
                    o.alive && o.team != team && !o.is_structure() && o.pos.distance(f) < 8.0
                })
                .collect();
            for k in targets {
                let tp = self.units[k].pos;
                self.fx(FxKind::Beam, f, tp, 0.3, team_color(team), 0.3);
                self.damage(None, k, 350.0, DType::True, false);
            }
        }
    }

    // ------------------------------------------------------------ boucle

    pub fn step(&mut self) {
        self.tick += 1;
        if self.winner.is_some() {
            return;
        }
        let dt = DT;
        self.time += dt;
        self.wave_timer -= dt;
        if self.wave_timer <= 0.0 {
            self.wave_timer = WAVE_INTERVAL;
            self.spawn_wave();
        }
        for k in 0..self.inhibs.len() {
            if self.inhibs[k].1 > 0.0 {
                self.inhibs[k].1 -= dt;
                if self.inhibs[k].1 <= 0.0 {
                    self.inhibs[k].1 = 0.0;
                    let u = &mut self.units[self.inhibs[k].0];
                    u.alive = true;
                    u.hp = u.max_hp;
                    let team = u.team;
                    self.feed(format!("Un inhibiteur de l'équipe {} est réapparu.", TEAM_NAMES[team as usize]));
                }
            }
        }
        if self.tick % 30 == 0 {
            self.step_camps();
        }
        self.step_altar(dt);
        for u in self.units.iter_mut() {
            u.moving = false;
            if !u.alive {
                continue;
            }
            u.attack_cd = (u.attack_cd - dt).max(0.0);
            u.stun = (u.stun - dt).max(0.0);
            if u.slow_t > 0.0 {
                u.slow_t -= dt;
                if u.slow_t <= 0.0 {
                    u.slow_pct = 0.0;
                }
            }
            if u.shield_t > 0.0 {
                u.shield_t -= dt;
                if u.shield_t <= 0.0 {
                    u.shield = 0.0;
                }
            }
            u.aggro_t = (u.aggro_t - dt).max(0.0);
        }
        let nc = self.champs.len();
        for ci in 0..nc {
            self.upkeep(ci, dt);
        }
        for ci in 0..nc {
            if self.champs[ci].is_ai {
                self.champs[ci].ai.think_t -= dt;
                if self.champs[ci].ai.think_t <= 0.0 {
                    self.champs[ci].ai.think_t = 0.2 + (ci as f32) * 0.003;
                    self.ai_think(ci);
                }
            }
        }
        for ci in 0..nc {
            self.step_champion(ci, dt);
        }
        for i in 0..self.units.len() {
            if !self.units[i].alive || self.units[i].stun > 0.0 {
                continue;
            }
            match self.units[i].kind {
                Kind::Minion(_) => self.step_minion(i, dt),
                Kind::Monster(_) => self.step_monster(i, dt),
                Kind::Tower => self.step_tower(i, dt),
                _ => {}
            }
        }
        for k in 0..self.units.len() {
            let u = &mut self.units[k];
            u.wound_t = (u.wound_t - dt).max(0.0);
            u.stasis_t = (u.stasis_t - dt).max(0.0);
            if u.burn_t > 0.0 {
                u.burn_t -= dt;
                let (dps, bs) = (u.burn_dps, u.burn_src);
                if u.burn_t <= 0.0 {
                    u.burn_dps = 0.0;
                }
                if u.alive {
                    self.proc = true;
                    self.damage(if bs != NONE && bs < self.units.len() { Some(bs) } else { None }, k, dps * dt, DType::Magic, false);
                    self.proc = false;
                }
            }
        }
        self.wards.retain_mut(|w| {
            w.t -= dt;
            w.t > 0.0
        });
        self.collide();
        self.step_projectiles(dt);
        self.step_zones(dt);
        self.fountain_laser(dt);
    }

    /// Observateurs d'une équipe : (position, rayon de vision, touffe d'herbes occupée).
    fn observers(&self, team: u8) -> Vec<(Vec2, f32, Option<usize>)> {
        self.units
            .iter()
            .filter(|u| u.alive && u.team == team)
            .map(|u| {
                let r = match u.kind {
                    Kind::Champion => 13.0,
                    Kind::Tower => 11.0,
                    Kind::Nexus | Kind::Inhibitor => 8.0,
                    _ => 9.0,
                };
                (u.pos, r, self.map.brush_at(u.pos))
            })
            .chain(self.wards.iter().filter(|w| w.team == team).map(|w| (w.pos, WARD_SIGHT, self.map.brush_at(w.pos))))
            .collect()
    }

    /// Un point (éventuellement dans une touffe d'herbes) est-il vu par ces observateurs ?
    fn seen(&self, obs: &[(Vec2, f32, Option<usize>)], p: Vec2, brush: Option<usize>) -> bool {
        obs.iter().any(|&(op, r, ob)| {
            let d = op.distance(p);
            if d > r {
                return false;
            }
            if brush.is_some() && ob != brush && d > 2.2 {
                return false;
            }
            d < 2.5 || self.map.sight(op, p)
        })
    }

    /// Construit l'instantané vu par une équipe (brouillard de guerre appliqué). `team` = None : tout voir.
    pub fn snapshot_for(&self, team: Option<u8>, events: &[Event]) -> Snapshot {
        let obs = team.map(|t| self.observers(t));
        let visible = |u: &Unit| match (&obs, team) {
            (Some(o), Some(t)) => u.team == t || u.is_structure() || self.seen(o, u.pos, self.map.brush_at(u.pos)),
            _ => true,
        };
        let point_seen = |p: Vec2| obs.as_ref().map_or(true, |o| self.seen(o, p, None));
        let mut units = Vec::with_capacity(160);
        for (i, u) in self.units.iter().enumerate() {
            if !u.alive && !u.is_structure() && u.kind != Kind::Champion {
                continue;
            }
            if u.alive && !visible(u) {
                continue;
            }
            let mut flags = 0u8;
            let mut def = u.variant;
            if u.alive {
                flags |= F_ALIVE;
            }
            if u.moving {
                flags |= F_MOVING;
            }
            if u.stun > 0.0 {
                flags |= F_STUN;
            }
            if self.targetable(i) {
                flags |= F_TARGETABLE;
            }
            if u.slow_t > 0.0 {
                flags |= F_SLOW;
            }
            if u.ci != NONE {
                let c = &self.champs[u.ci];
                def = c.def as u8;
                if c.recall > 0.0 {
                    flags |= F_RECALL;
                }
                if c.empower.is_some() {
                    flags |= F_EMPOWER;
                }
                if !c.buffs.is_empty() {
                    flags |= F_BUFF;
                }
            }
            units.push(UnitSnap {
                id: i as u32,
                kind: u.kind,
                team: u.team,
                def,
                x: u.pos.x,
                z: u.pos.y,
                facing: u.facing,
                hp: u.hp,
                max_hp: u.max_hp,
                shield: u.shield,
                flags,
                swing: if u.windup_t > 0.0 && u.windup_total > 0.0 { 1.0 - u.windup_t / u.windup_total } else { 0.0 },
                target: u.target.map_or(NO_TARGET, |t| t as u32),
            });
        }
        let champs = self
            .champs
            .iter()
            .map(|c| {
                let u = &self.units[c.unit];
                ChampSnap {
                    team: c.team,
                    bot: c.is_ai,
                    unit: c.unit as u32,
                    def: c.def as u8,
                    level: c.level,
                    xp: c.xp,
                    gold: c.gold,
                    items: c.items.clone(),
                    item_cds: c.items.iter().map(|&it| ITEMS[it as usize].active().map_or(0.0, |(k, _)| c.act_cd[k as usize - FIRST_ACTIVE])).collect(),
                    potions: c.potions,
                    potion_t: c.potion_t,
                    wards: c.wards,
                    ward_cd: c.ward_cd,
                    ranks: c.ranks,
                    cds: c.cds,
                    skill_points: c.skill_points,
                    sum_cds: c.sum_cds,
                    kills: c.kills,
                    deaths: c.deaths,
                    cs: c.cs,
                    respawn: c.respawn,
                    recall: c.recall,
                    alive: u.alive,
                    mana: u.mana,
                    max_mana: u.max_mana,
                    ad: u.ad,
                    ap: u.ap,
                    armor: u.armor,
                    mr: u.mr,
                    atk_speed: u.atk_speed,
                    move_speed: u.move_speed,
                    crit: u.crit,
                    haste: u.haste,
                    lifesteal: u.lifesteal,
                    range: u.range + u.radius,
                }
            })
            .collect();
        let projs = self
            .projectiles
            .iter()
            .filter(|p| point_seen(p.pos))
            .map(|p| ProjSnap { id: p.id, x: p.pos.x, z: p.pos.y, dx: p.dir.x, dz: p.dir.y, line: matches!(p.kind, ProjKind::Line { .. }), size: p.size, color: p.color })
            .collect();
        let zones = self
            .zones
            .iter()
            .map(|z| ZoneSnap { x: z.pos.x, z: z.pos.y, radius: z.radius, progress: 1.0 - (z.delay / z.total.max(0.01)).clamp(0.0, 1.0), team: z.team, color: z.color })
            .collect();
        let inhib_respawn = self
            .inhibs
            .iter()
            .filter(|i| i.1 > 0.0)
            .map(|&(u, t)| (self.units[u].team, self.units[u].lane.min(250) as u8, t))
            .collect();
        Snapshot {
            tick: self.tick,
            time: self.time,
            units,
            champs,
            projs,
            zones,
            events: events
                .iter()
                .filter(|e| match e {
                    Event::Fx { x, z, .. } | Event::Text { x, z, .. } => point_seen(Vec2::new(*x, *z)),
                    Event::Feed(_) => true,
                })
                .cloned()
                .collect(),
            winner: self.winner,
            inhib_respawn,
            wards: self.wards.iter().filter(|w| team.map_or(true, |t| t == w.team)).map(|w| WardSnap { x: w.pos.x, z: w.pos.y, team: w.team, left: w.t }).collect(),
            altars: self.altars.iter().map(|a| AltarSnap { x: a.pos.x, z: a.pos.y, owner: a.owner, progress: a.progress, lock: a.lock }).collect(),
            camp_timers: self
                .camps
                .iter()
                .enumerate()
                .filter(|(k, c)| !c.units.iter().any(|&u| self.units[u].alive && self.units[u].is_monster() && self.units[u].home.distance(self.map.camps[*k].pos) < 5.0))
                .map(|(k, c)| (k as u8, c.timer.max(0.0)))
                .collect(),
        }
    }
}
