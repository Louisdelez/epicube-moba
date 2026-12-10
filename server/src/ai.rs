//! IA des champions contrôlés par le serveur.
use crate::world::{Order, World, NONE};
use glam::Vec2;
use shared::defs::*;
use shared::proto::*;
use shared::*;

impl World {
    /// Vrai si se tenir en `p` expose à une tourelle ennemie sans couverture de sbires.
    fn tower_unsafe(&self, ci: usize, p: Vec2) -> bool {
        let team = self.champs[ci].team;
        if p.distance(self.fountain(1 - team)) < 10.0 {
            return true;
        }
        let me = self.champs[ci].unit;
        for tw in self.units[..self.map.structs.len()].iter() {
            if !tw.alive || tw.team == team || tw.kind != Kind::Tower {
                continue;
            }
            if p.distance(tw.pos) > TOWER_RANGE + 2.2 {
                continue;
            }
            if tw.target == Some(me) {
                return true;
            }
            let cover = self.units.iter().filter(|m| m.alive && m.team == team && m.is_minion() && m.pos.distance(tw.pos) < TOWER_RANGE + 1.0).count();
            if cover < 2 {
                return true;
            }
        }
        false
    }

    /// Position d'où `me` attaquerait `k`.
    fn stand_point(&self, me: usize, k: usize) -> Vec2 {
        let u = &self.units[me];
        let o = &self.units[k];
        if self.in_range(me, k, 0.0) {
            u.pos
        } else {
            o.pos + (u.pos - o.pos).normalize_or_zero() * (u.range + u.radius + o.radius - 0.3)
        }
    }

    fn next_item_cost(&self, ci: usize) -> f32 {
        let c = &self.champs[ci];
        match CHAMPS[c.def].build.iter().copied().find(|it| !c.items.contains(it)) {
            Some(it) => combine_cost(&c.items, it).0,
            None => f32::MAX,
        }
    }

    /// Achète l'objet, sinon le premier de ses composants manquants qu'il peut payer (à tous les niveaux).
    fn ai_buy_toward(&mut self, ci: usize, item: u8, depth: u32) -> bool {
        if self.cmd_buy(ci, item) {
            return true;
        }
        if depth >= 3 {
            return false;
        }
        let from = ITEMS[item as usize].from;
        for &comp in from {
            let need = from.iter().filter(|&&x| x == comp).count();
            let have = self.champs[ci].items.iter().filter(|&&x| x == comp).count();
            if have < need && self.ai_buy_toward(ci, comp, depth + 1) {
                return true;
            }
        }
        false
    }

    fn ai_shop(&mut self, ci: usize) {
        if !self.can_shop(ci) {
            return;
        }
        for _ in 0..8 {
            let c = &self.champs[ci];
            let Some(next) = CHAMPS[c.def].build.iter().copied().find(|it| !c.items.contains(it)) else {
                break;
            };
            // Inventaire plein de composants : ne pas en racheter d'autres.
            if c.items.len() >= 6 && combine_cost(&c.items, next).1.is_empty() {
                break;
            }
            if !self.ai_buy_toward(ci, next, 0) {
                break;
            }
        }
        if self.champs[ci].potions < 2 && self.time < 900.0 {
            self.cmd_buy(ci, POTION_ID);
        }
    }

    fn ai_cast(&mut self, ci: usize, foe: usize) {
        let me = self.champs[ci].unit;
        let pos = self.units[me].pos;
        let fpos = self.units[foe].pos;
        let d = pos.distance(fpos);
        let foe_hp = self.units[foe].hp / self.units[foe].max_hp;
        let my_range = self.units[me].range + self.units[me].radius;
        let mana_pct = self.units[me].mana / self.units[me].max_mana.max(1.0);
        let def = &CHAMPS[self.champs[ci].def];
        for slot in 0..4 {
            let a = &def.abilities[slot];
            let ult = slot == 3;
            let want = match a.cast {
                Cast::Skillshot { range, .. } => d < range * 0.85 && (!ult || foe_hp < 0.65),
                Cast::GroundAoe { range, radius, .. } => d < range + radius * 0.4 && (!ult || foe_hp < 0.65),
                Cast::SelfAoe { radius } => d < radius * 0.85,
                Cast::Dash { range, hit_radius, end_radius, .. } => (hit_radius > 0.0 || end_radius > 0.0) && d < range + 1.0 && d > 2.0 && foe_hp < 0.7 && !self.tower_unsafe(ci, fpos),
                Cast::Empower { .. } => d < my_range + 1.5,
                Cast::Buff { .. } => d < 6.5,
            };
            if want && (ult || mana_pct > 0.25) && self.cmd_cast(ci, slot, fpos) {
                break;
            }
        }
    }

    /// Avancée d'un point le long d'une voie, vue depuis l'équipe (0 = sa base).
    fn lane_adv(&self, team: u8, lane: usize, p: Vec2) -> f32 {
        let s = self.map.lane_progress(lane, p);
        if team == 0 {
            s
        } else {
            self.map.lane_len(lane) - s
        }
    }

    fn lane_pos(&self, team: u8, lane: usize, adv: f32) -> (Vec2, Vec2) {
        let s = if team == 0 { adv } else { self.map.lane_len(lane) - adv };
        self.map.lane_at(lane, s)
    }

    pub fn ai_think(&mut self, ci: usize) {
        // Points de compétence
        loop {
            let c = &self.champs[ci];
            if c.skill_points == 0 {
                break;
            }
            let order: [usize; 4] = if c.ranks[0] == 0 {
                [0, 2, 1, 3]
            } else if c.ranks[2] == 0 {
                [2, 1, 0, 3]
            } else if c.ranks[1] == 0 {
                [1, 0, 2, 3]
            } else {
                [3, 0, 2, 1]
            };
            let mut done = false;
            for s in order {
                if self.cmd_level(ci, s) {
                    done = true;
                    break;
                }
            }
            if !done {
                break;
            }
        }

        let me = self.champs[ci].unit;
        let team = self.champs[ci].team;
        if !self.units[me].alive {
            self.ai_shop(ci);
            return;
        }
        let home = self.units[me].home;
        let pos = self.units[me].pos;
        let lane = self.champs[ci].lane;
        let hp_pct = self.units[me].hp / self.units[me].max_hp;
        let mana_pct = self.units[me].mana / self.units[me].max_mana.max(1.0);
        let melee = CHAMPS[self.champs[ci].def].melee;
        let level = self.champs[ci].level;

        // Champion ennemi le plus proche
        let mut foe = NONE;
        let mut foe_dist = 999.0;
        for c in &self.champs {
            if c.team != team && self.units[c.unit].alive {
                let d = self.units[c.unit].pos.distance(pos);
                if d < foe_dist {
                    foe_dist = d;
                    foe = c.unit;
                }
            }
        }
        // Alliés et ennemis proches, pour juger un combat
        let allies_near = self.champs.iter().filter(|c| c.team == team && self.units[c.unit].alive && self.units[c.unit].pos.distance(pos) < 11.0).count();
        let foes_near = self.champs.iter().filter(|c| c.team != team && self.units[c.unit].alive && self.units[c.unit].pos.distance(pos) < 11.0).count();

        if pos.distance(home) < 7.0 {
            self.ai_shop(ci);
            let ai = &mut self.champs[ci].ai;
            ai.retreat = false;
            ai.shop_trip = false;
            ai.last_base = self.time;
            if hp_pct < 0.9 || mana_pct < 0.7 {
                self.champs[ci].order = Order::Hold;
                return;
            }
        }
        if hp_pct < 0.6 {
            self.cmd_potion(ci);
        }
        if hp_pct < 0.35 && foe_dist < 9.0 {
            self.cmd_summoner(ci, 1, pos);
        }
        if hp_pct < 0.15 && foe_dist < 6.0 {
            let away = pos + (home - pos).normalize_or_zero() * 5.0;
            self.cmd_summoner(ci, 0, away);
        }
        if hp_pct < 0.28 || (foes_near > allies_near + 1 && hp_pct < 0.6) {
            self.champs[ci].ai.retreat = true;
        }
        if !self.champs[ci].ai.retreat && self.time - self.champs[ci].ai.last_base > 90.0 && self.champs[ci].gold >= self.next_item_cost(ci) && foe_dist > 12.0 {
            self.champs[ci].ai.shop_trip = true;
        }
        if self.champs[ci].ai.retreat || self.champs[ci].ai.shop_trip {
            if self.champs[ci].ai.retreat && hp_pct > 0.75 {
                self.champs[ci].ai.retreat = false;
            }
            let threat = self.units.iter().any(|m| m.alive && m.team != team && ((m.is_minion() && m.pos.distance(pos) < 7.0) || (m.is_monster() && m.target == Some(me)) || (m.kind == Kind::Tower && m.pos.distance(pos) < TOWER_RANGE + 2.5)));
            if foe_dist > 13.0 && !threat {
                if self.champs[ci].recall <= 0.0 {
                    self.cmd_recall(ci);
                }
            } else {
                if foe_dist < 6.0 {
                    let def = &CHAMPS[self.champs[ci].def];
                    let away = pos + (home - pos).normalize_or_zero() * 8.0;
                    for slot in 0..4 {
                        if matches!(def.abilities[slot].cast, Cast::Dash { .. }) && self.cmd_cast(ci, slot, away) {
                            break;
                        }
                    }
                }
                self.cmd_order(ci, Order::Move(home));
            }
            return;
        }

        if self.tower_unsafe(ci, pos) {
            self.cmd_order(ci, Order::Move(home));
            return;
        }

        let range = self.units[me].range + self.units[me].radius;
        let ad = self.units[me].ad;

        // 1. Dernier coup sur un sbire
        let mut last_hit: Option<usize> = None;
        let mut bd = f32::MAX;
        for (k, o) in self.units.iter().enumerate() {
            if !o.alive || o.team == team || !o.is_minion() {
                continue;
            }
            let d = o.pos.distance(pos);
            if d < range + 5.0 && o.hp <= ad * 100.0 / (100.0 + o.armor) * 1.05 && d < bd && !self.tower_unsafe(ci, self.stand_point(me, k)) {
                bd = d;
                last_hit = Some(k);
            }
        }
        if let Some(k) = last_hit {
            self.cmd_order(ci, Order::Attack(k));
        }

        // 2. Combat contre un champion adverse
        if foe != NONE && self.can_hit(team, foe) {
            let foe_hp = self.units[foe].hp / self.units[foe].max_hp;
            let engage_r = if melee { 7.0 } else { range + 2.5 };
            let favorable = (hp_pct + 0.2 >= foe_hp || foe_hp < 0.3) && allies_near + 1 >= foes_near;
            if foe_dist < 11.0 && favorable {
                self.ai_cast(ci, foe);
            }
            if last_hit.is_none() && foe_dist < engage_r && favorable && !self.tower_unsafe(ci, self.stand_point(me, foe)) {
                self.cmd_order(ci, Order::Attack(foe));
                return;
            }
        }
        if last_hit.is_some() {
            return;
        }

        // 3. Autels : le bot de jungle va capturer un autel libre quand la voie est calme.
        if self.champs[ci].jungler && hp_pct > 0.5 && foe_dist > 9.0 {
            let target = self
                .altars
                .iter()
                .filter(|a| a.lock <= 0.0 && a.owner != team)
                .map(|a| a.pos)
                .min_by(|a, b| a.distance(pos).partial_cmp(&b.distance(pos)).unwrap_or(std::cmp::Ordering::Equal));
            if let Some(ap) = target {
                if ap.distance(pos) < 2.2 {
                    self.champs[ci].order = Order::Hold;
                } else {
                    self.cmd_order(ci, Order::Move(ap));
                }
                return;
            }
        }
        // Jungle : le bot de jungle nettoie les camps de son côté de la carte.
        if self.champs[ci].jungler && hp_pct > 0.45 {
            let enemy_home = self.fountain(1 - team);
            let mut best: Option<usize> = None;
            let mut bd = f32::MAX;
            for (k, o) in self.units.iter().enumerate() {
                let Kind::Monster(mk) = o.kind else { continue };
                if !o.alive || (mk == MonsterKind::Epic && level < 9) {
                    continue;
                }
                if o.home.distance(home) > o.home.distance(enemy_home) + 6.0 {
                    continue;
                }
                let d = o.pos.distance(pos) + if mk == MonsterKind::Small { 0.0 } else { 1.0 };
                if d < bd {
                    bd = d;
                    best = Some(k);
                }
            }
            if let Some(k) = best {
                self.cmd_order(ci, Order::Attack(k));
                return;
            }
        }
        // Un monstre nous attaque : on se défend.
        if let Some(k) = (0..self.units.len()).find(|&k| self.units[k].alive && self.units[k].is_monster() && self.units[k].target == Some(me)) {
            self.cmd_order(ci, Order::Attack(k));
            return;
        }

        // 4. Structures puis sbires à portée
        let mut best: Option<usize> = None;
        let mut bd = f32::MAX;
        for (k, o) in self.units.iter().enumerate() {
            if !o.alive || o.team == team || o.team == NEUTRAL || o.kind == Kind::Champion {
                continue;
            }
            let mut d = o.pos.distance(pos);
            let lim = if o.is_structure() { 14.0 } else { 10.0 };
            if d > lim || !self.targetable(k) {
                continue;
            }
            if o.is_structure() {
                d -= 3.0;
            }
            if d < bd && !self.tower_unsafe(ci, self.stand_point(me, k)) {
                bd = d;
                best = Some(k);
            }
        }
        if let Some(k) = best {
            self.cmd_order(ci, Order::Attack(k));
            return;
        }

        // 5. Placement derrière la vague alliée de sa voie
        let front = self.units.iter().filter(|m| m.alive && m.team == team && m.is_minion() && m.lane == lane).map(|m| self.lane_adv(team, lane, m.pos)).fold(f32::MIN, f32::max);
        // Repli par défaut : juste devant la tourelle alliée la plus avancée de la voie.
        let fallback = self.units[..self.map.structs.len()]
            .iter()
            .filter(|s| s.alive && s.team == team && s.kind == Kind::Tower && s.lane == lane)
            .map(|s| self.lane_adv(team, lane, s.pos) + 2.5)
            .fold(10.0, f32::max);
        let back = if melee { 1.0 } else { 3.5 };
        let mut adv = if front > f32::MIN { (front - back).max(fallback) } else { fallback };
        let side = ((ci % 3) as f32 - 1.0) * 1.6;
        let mut dest = pos;
        for _ in 0..40 {
            let (c, dir) = self.lane_pos(team, lane, adv);
            dest = c + dir.perp() * side;
            if !self.tower_unsafe(ci, dest) {
                break;
            }
            adv -= 1.0;
        }
        self.cmd_order(ci, Order::Move(self.map.clamp(dest, 0.5)));
    }
}
