//! État du jeu côté client : réseau, lissage des positions, effets locaux.
use glam::{Vec2, Vec3};
use shared::map::MapDef;
use shared::proto::*;
use std::collections::HashMap;
use std::io;
use std::net::{TcpStream, ToSocketAddrs};
use std::sync::mpsc;
use std::thread;
use std::time::Duration;

pub struct Net {
    stream: TcpStream,
    pub rx: mpsc::Receiver<Option<ServerMsg>>,
}

impl Net {
    pub fn connect(addr: &str, champ: u8, map: u8) -> io::Result<Net> {
        let sock = addr.to_socket_addrs()?.next().ok_or_else(|| io::Error::new(io::ErrorKind::NotFound, "adresse invalide"))?;
        let mut stream = TcpStream::connect_timeout(&sock, Duration::from_secs(3))?;
        stream.set_nodelay(true)?;
        write_msg(&mut stream, &ClientMsg::Join { champ, map })?;
        let mut reader = stream.try_clone()?;
        let (tx, rx) = mpsc::channel();
        thread::spawn(move || loop {
            match read_msg::<_, ServerMsg>(&mut reader) {
                Ok(m) => {
                    if tx.send(Some(m)).is_err() {
                        break;
                    }
                }
                Err(_) => {
                    let _ = tx.send(None);
                    break;
                }
            }
        });
        Ok(Net { stream, rx })
    }

    pub fn send(&mut self, msg: &ClientMsg) {
        let _ = write_msg(&mut self.stream, msg);
    }
}

pub struct UnitV {
    pub s: UnitSnap,
    pub pos: Vec2,
    pub facing: f32,
    pub walk: f32,
    pub flash: f32,
}

impl UnitV {
    pub fn alive(&self) -> bool {
        self.s.flags & F_ALIVE != 0
    }
    pub fn has(&self, flag: u8) -> bool {
        self.s.flags & flag != 0
    }
}

pub struct ProjV {
    pub s: ProjSnap,
    pub pos: Vec2,
}

pub struct FxV {
    pub kind: FxKind,
    pub a: Vec2,
    pub b: Vec2,
    pub radius: f32,
    pub color: [f32; 3],
    pub t: f32,
    pub dur: f32,
}

pub struct TextV {
    pub pos: Vec2,
    pub text: String,
    pub color: [f32; 3],
    pub big: bool,
    pub t: f32,
}

pub struct Particle {
    pub pos: Vec3,
    pub vel: Vec3,
    pub life: f32,
    pub max: f32,
    pub color: [f32; 3],
    pub size: f32,
    pub gravity: f32,
}

pub struct View {
    pub particles: Vec<Particle>,
    seed: u32,
    trail_t: f32,
    step_t: f32,
    pub team: usize,
    pub slot: usize,
    pub map: &'static MapDef,
    pub altars: Vec<AltarSnap>,
    pub wards: Vec<WardSnap>,
    pub camp_timers: Vec<(u8, f32)>,
    empty: ChampSnap,
    pub units: HashMap<u32, UnitV>,
    pub champs: Vec<ChampSnap>,
    pub projs: HashMap<u32, ProjV>,
    pub zones: Vec<ZoneSnap>,
    pub fx: Vec<FxV>,
    pub texts: Vec<TextV>,
    pub feed: Vec<(String, f32)>,
    pub time: f32,
    pub winner: Option<u8>,
    pub inhib_respawn: Vec<(u8, u8, f32)>,
    pub ready: bool,
}

fn angle_lerp(a: f32, b: f32, t: f32) -> f32 {
    let mut d = (b - a) % std::f32::consts::TAU;
    if d > std::f32::consts::PI {
        d -= std::f32::consts::TAU;
    } else if d < -std::f32::consts::PI {
        d += std::f32::consts::TAU;
    }
    a + d * t
}

impl View {
    pub fn new(slot: usize, map_id: u8) -> View {
        let map = shared::map::map(map_id);
        let team = slot / map.team_size;
        View {
            particles: Vec::new(),
            seed: 0x1234567,
            trail_t: 0.0,
            step_t: 0.0,
            team,
            slot,
            map,
            altars: Vec::new(),
            wards: Vec::new(),
            camp_timers: Vec::new(),
            empty: ChampSnap::default(),
            units: HashMap::new(),
            champs: Vec::new(),
            projs: HashMap::new(),
            zones: Vec::new(),
            fx: Vec::new(),
            texts: Vec::new(),
            feed: Vec::new(),
            time: 0.0,
            winner: None,
            inhib_respawn: Vec::new(),
            ready: false,
        }
    }

    fn rnd(&mut self) -> f32 {
        self.seed = self.seed.wrapping_mul(1664525).wrapping_add(1013904223);
        (self.seed >> 8) as f32 / 16_777_216.0
    }

    /// Gerbe de particules partant d'un point.
    fn burst(&mut self, at: Vec3, n: usize, speed: f32, up: f32, color: [f32; 3], size: f32, life: f32, gravity: f32) {
        if self.particles.len() > 900 {
            return;
        }
        for _ in 0..n {
            let a = self.rnd() * std::f32::consts::TAU;
            let sp = speed * (0.4 + 0.6 * self.rnd());
            let vel = Vec3::new(a.cos() * sp, up * (0.5 + self.rnd()), a.sin() * sp);
            let l = life * (0.6 + 0.4 * self.rnd());
            let sz = size * (0.7 + 0.6 * self.rnd());
            self.particles.push(Particle { pos: at, vel, life: l, max: l, color, size: sz, gravity });
        }
    }

    pub fn me(&self) -> &ChampSnap {
        self.champs.get(self.slot).unwrap_or(&self.empty)
    }

    pub fn my_unit(&self) -> Option<&UnitV> {
        self.units.get(&self.me().unit)
    }

    pub fn apply(&mut self, snap: Snapshot) {
        let mut seen: Vec<u32> = Vec::with_capacity(snap.units.len());
        let mut hits: Vec<(Vec3, bool)> = Vec::new();
        for s in snap.units {
            seen.push(s.id);
            let p = Vec2::new(s.x, s.z);
            match self.units.get_mut(&s.id) {
                Some(u) => {
                    if s.hp < u.s.hp - 0.5 {
                        u.flash = 0.15;
                        hits.push((Vec3::new(u.pos.x, if s.kind.is_structure() { 2.5 } else { 1.0 }, u.pos.y), s.kind == Kind::Champion));
                    }
                    if u.pos.distance(p) > 4.0 {
                        u.pos = p;
                    }
                    u.s = s;
                }
                None => {
                    let facing = s.facing;
                    self.units.insert(s.id, UnitV { s, pos: p, facing, walk: 0.0, flash: 0.0 });
                }
            }
        }
        // Sbires disparus : petit nuage aux couleurs de leur équipe
        let dead: Vec<(Vec3, u8)> = self.units.values().filter(|u| !seen.contains(&u.s.id) && u.s.flags & F_ALIVE != 0 && !u.s.kind.is_structure() && u.s.kind != Kind::Champion && u.s.hp < u.s.max_hp * 0.35).map(|u| (Vec3::new(u.pos.x, 0.8, u.pos.y), u.s.team)).collect();
        for (p, team) in dead {
            let c = match team {
                0 => [0.35, 0.65, 1.0],
                1 => [1.0, 0.4, 0.3],
                _ => [0.6, 1.0, 0.7],
            };
            self.burst(p, 12, 2.2, 2.6, c, 0.13, 0.7, 6.0);
        }
        for (p, champ) in hits {
            self.burst(p, if champ { 5 } else { 3 }, 2.0, 1.8, [1.0, 0.9, 0.6], 0.07, 0.35, 7.0);
        }
        self.units.retain(|id, _| seen.contains(id));

        let mut seen: Vec<u32> = Vec::with_capacity(snap.projs.len());
        for s in snap.projs {
            seen.push(s.id);
            let p = Vec2::new(s.x, s.z);
            match self.projs.get_mut(&s.id) {
                Some(pv) => pv.s = s,
                None => {
                    self.projs.insert(s.id, ProjV { s, pos: p });
                }
            }
        }
        self.projs.retain(|id, _| seen.contains(id));

        self.zones = snap.zones;
        self.champs = snap.champs;
        self.time = snap.time;
        self.winner = snap.winner;
        self.inhib_respawn = snap.inhib_respawn;
        self.altars = snap.altars;
        self.wards = snap.wards;
        self.camp_timers = snap.camp_timers;
        if let Some(c) = self.champs.get(self.slot) {
            self.team = c.team as usize;
        }
        self.ready = true;
        for e in snap.events {
            match e {
                Event::Fx { kind, x, z, x2, z2, radius, color, dur } => {
                    match kind {
                        FxKind::Burst => self.burst(Vec3::new(x, 0.4, z), (radius * 6.0).clamp(6.0, 26.0) as usize, radius * 2.2, 3.5, color, 0.11, 0.8, 7.0),
                        FxKind::Blink => {
                            self.burst(Vec3::new(x, 0.3, z), 12, 0.8, 3.5, color, 0.09, 0.7, -1.0);
                            self.burst(Vec3::new(x2, 0.3, z2), 12, 0.8, 3.5, color, 0.09, 0.7, -1.0);
                        }
                        FxKind::Ring => self.burst(Vec3::new(x, 0.2, z), 8, radius * 1.2, 2.2, color, 0.07, 0.6, -0.5),
                        FxKind::Beam => {}
                    }
                    self.fx.push(FxV { kind, a: Vec2::new(x, z), b: Vec2::new(x2, z2), radius, color, t: 0.0, dur: dur.max(0.05) });
                }
                Event::Text { x, z, text, color, big } => {
                    let jitter = ((self.texts.len() * 37 % 11) as f32 - 5.0) * 0.08;
                    self.texts.push(TextV { pos: Vec2::new(x + jitter, z), text, color, big, t: 0.0 });
                }
                Event::Feed(s) => {
                    self.feed.push((s, 6.0));
                    if self.feed.len() > 5 {
                        self.feed.remove(0);
                    }
                }
            }
        }
    }

    pub fn update(&mut self, dt: f32) {
        let k = 1.0 - (-dt * 20.0).exp();
        for u in self.units.values_mut() {
            let target = Vec2::new(u.s.x, u.s.z);
            u.pos += (target - u.pos) * k;
            u.facing = angle_lerp(u.facing, u.s.facing, 1.0 - (-dt * 14.0).exp());
            if u.s.flags & F_MOVING != 0 {
                u.walk += dt;
            }
            u.flash = (u.flash - dt).max(0.0);
        }
        for p in self.projs.values_mut() {
            let target = Vec2::new(p.s.x, p.s.z);
            p.pos += (target - p.pos) * (1.0 - (-dt * 30.0).exp());
        }
        // Traînées des projectiles
        self.trail_t -= dt;
        if self.trail_t <= 0.0 {
            self.trail_t = 0.035;
            let trails: Vec<(Vec3, [f32; 3], f32)> = self.projs.values().map(|p| (Vec3::new(p.pos.x, 1.2, p.pos.y), p.s.color, p.s.size)).collect();
            for (p, c, sz) in trails {
                let j = Vec3::new(self.rnd() - 0.5, self.rnd() - 0.5, self.rnd() - 0.5) * 0.25;
                self.particles.push(Particle { pos: p + j, vel: j * 2.0, life: 0.4, max: 0.4, color: c, size: sz * 0.6, gravity: 0.0 });
            }
        }
        // Neige soulevée par les pas des champions
        self.step_t -= dt;
        if self.step_t <= 0.0 {
            self.step_t = 0.16;
            let steps: Vec<Vec3> = self.units.values().filter(|u| u.s.kind == Kind::Champion && u.s.flags & F_MOVING != 0 && u.s.flags & F_ALIVE != 0).map(|u| Vec3::new(u.pos.x, 0.1, u.pos.y)).collect();
            for p in steps {
                self.burst(p, 2, 0.6, 0.9, [0.7, 0.8, 1.0], 0.1, 0.5, 2.0);
            }
        }
        for pt in self.particles.iter_mut() {
            pt.life -= dt;
            pt.vel.y -= pt.gravity * dt;
            pt.pos += pt.vel * dt;
            if pt.pos.y < 0.05 && pt.gravity > 0.0 {
                pt.pos.y = 0.05;
                pt.vel *= 0.3;
            }
        }
        self.particles.retain(|p| p.life > 0.0);
        for f in self.fx.iter_mut() {
            f.t += dt;
        }
        self.fx.retain(|f| f.t < f.dur);
        for t in self.texts.iter_mut() {
            t.t += dt;
        }
        self.texts.retain(|t| t.t < 1.1);
        for f in self.feed.iter_mut() {
            f.1 -= dt;
        }
        self.feed.retain(|f| f.1 > 0.0);
    }
}
