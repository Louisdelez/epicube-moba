//! Protocole réseau : messages binaires (bincode) préfixés par leur longueur.
use serde::{de::DeserializeOwned, Deserialize, Serialize};
use std::io::{self, Read, Write};

pub const DEFAULT_PORT: u16 = 7777;
pub const POTION_ID: u8 = 255;
pub const POTION_COST: f32 = 50.0;
/// Balises de vision : réserve maximale, recharge, durée, portée de pose, rayon de vision, nombre posé par joueur.
pub const WARD_MAX: u8 = 2;
pub const WARD_CD: f32 = 60.0;
pub const WARD_LIFE: f32 = 120.0;
pub const WARD_RANGE: f32 = 6.0;
pub const WARD_SIGHT: f32 = 9.0;
pub const WARD_LIMIT: usize = 3;
pub const NO_TARGET: u32 = u32::MAX;

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MinionKind {
    Melee,
    Caster,
    Siege,
    Super,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum MonsterKind {
    Small,
    Big,
    Epic,
}

#[derive(Serialize, Deserialize, Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Champion,
    Minion(MinionKind),
    Monster(MonsterKind),
    Tower,
    Inhibitor,
    Nexus,
}

impl Kind {
    pub fn is_structure(self) -> bool {
        matches!(self, Kind::Tower | Kind::Inhibitor | Kind::Nexus)
    }
}

pub const F_ALIVE: u8 = 1;
pub const F_MOVING: u8 = 2;
pub const F_STUN: u8 = 4;
pub const F_TARGETABLE: u8 = 8;
pub const F_SLOW: u8 = 16;
pub const F_RECALL: u8 = 32;
pub const F_EMPOWER: u8 = 64;
pub const F_BUFF: u8 = 128;

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct UnitSnap {
    pub id: u32,
    pub kind: Kind,
    pub team: u8,
    /// Index du champion dans CHAMPS (champions uniquement).
    pub def: u8,
    pub x: f32,
    pub z: f32,
    pub facing: f32,
    pub hp: f32,
    pub max_hp: f32,
    pub shield: f32,
    pub flags: u8,
    /// Progression de l'attaque en cours (0 = aucune).
    pub swing: f32,
    pub target: u32,
}

#[derive(Serialize, Deserialize, Clone, Debug, Default)]
pub struct ChampSnap {
    pub team: u8,
    pub bot: bool,
    pub unit: u32,
    pub def: u8,
    pub level: u32,
    pub xp: f32,
    pub gold: f32,
    pub items: Vec<u8>,
    /// Recharge restante de l'effet actif de chaque objet (0 : prêt ou sans actif).
    pub item_cds: Vec<f32>,
    pub potions: u32,
    pub potion_t: f32,
    /// Balises de vision en réserve et temps avant la prochaine.
    pub wards: u8,
    pub ward_cd: f32,
    pub ranks: [u8; 4],
    pub cds: [f32; 4],
    pub skill_points: u32,
    pub sum_cds: [f32; 2],
    pub kills: u32,
    pub deaths: u32,
    pub cs: u32,
    pub respawn: f32,
    pub recall: f32,
    pub alive: bool,
    pub mana: f32,
    pub max_mana: f32,
    pub ad: f32,
    pub ap: f32,
    pub armor: f32,
    pub mr: f32,
    pub atk_speed: f32,
    pub move_speed: f32,
    pub crit: f32,
    pub haste: f32,
    pub lifesteal: f32,
    pub range: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ProjSnap {
    pub id: u32,
    pub x: f32,
    pub z: f32,
    pub dx: f32,
    pub dz: f32,
    pub line: bool,
    pub size: f32,
    pub color: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ZoneSnap {
    pub x: f32,
    pub z: f32,
    pub radius: f32,
    pub progress: f32,
    pub team: u8,
    pub color: [f32; 3],
}

#[derive(Serialize, Deserialize, Clone, Copy, Debug, PartialEq)]
pub enum FxKind {
    Ring,
    Burst,
    Beam,
    Blink,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum Event {
    Fx { kind: FxKind, x: f32, z: f32, x2: f32, z2: f32, radius: f32, color: [f32; 3], dur: f32 },
    Text { x: f32, z: f32, text: String, color: [f32; 3], big: bool },
    Feed(String),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct Snapshot {
    pub tick: u32,
    pub time: f32,
    pub units: Vec<UnitSnap>,
    pub champs: Vec<ChampSnap>,
    pub projs: Vec<ProjSnap>,
    pub zones: Vec<ZoneSnap>,
    pub events: Vec<Event>,
    pub winner: Option<u8>,
    /// (équipe, voie, secondes restantes) pour chaque inhibiteur détruit.
    pub inhib_respawn: Vec<(u8, u8, f32)>,
    pub altars: Vec<AltarSnap>,
    /// (indice du camp, secondes avant réapparition) pour les camps vides.
    pub camp_timers: Vec<(u8, f32)>,
    /// Balises de vision de l'équipe.
    pub wards: Vec<WardSnap>,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct WardSnap {
    pub x: f32,
    pub z: f32,
    pub team: u8,
    /// Secondes restantes.
    pub left: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct AltarSnap {
    pub x: f32,
    pub z: f32,
    /// 0 ou 1 = équipe propriétaire, 2 = neutre.
    pub owner: u8,
    /// Capture en cours : -1 (équipe 0) à +1 (équipe 1).
    pub progress: f32,
    pub lock: f32,
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ClientMsg {
    Join { champ: u8, map: u8 },
    Move { x: f32, z: f32 },
    Attack { id: u32 },
    AttackMove { x: f32, z: f32 },
    Stop,
    Cast { slot: u8, x: f32, z: f32 },
    Level { slot: u8 },
    Summoner { slot: u8, x: f32, z: f32 },
    Recall,
    Buy { item: u8 },
    Sell { slot: u8 },
    UsePotion,
    /// Déclenche l'effet actif de l'objet d'un emplacement d'inventaire.
    UseItem { slot: u8, x: f32, z: f32 },
    /// Pose une balise de vision au point visé.
    Ward { x: f32, z: f32 },
    /// Mesure de latence : le serveur renvoie la même valeur.
    Ping(u32),
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub enum ServerMsg {
    Welcome { slot: u8, map: u8 },
    Start { map: u8, champs: Vec<u8> },
    Snap(Snapshot),
    Pong(u32),
}

/// Encode un message avec son préfixe de longueur.
pub fn encode<T: Serialize>(msg: &T) -> Vec<u8> {
    let data = bincode::serialize(msg).expect("sérialisation");
    let mut out = Vec::with_capacity(data.len() + 4);
    out.extend_from_slice(&(data.len() as u32).to_le_bytes());
    out.extend_from_slice(&data);
    out
}

pub fn write_msg<W: Write, T: Serialize>(w: &mut W, msg: &T) -> io::Result<()> {
    w.write_all(&encode(msg))
}

pub fn read_msg<R: Read, T: DeserializeOwned>(r: &mut R) -> io::Result<T> {
    let mut len = [0u8; 4];
    r.read_exact(&mut len)?;
    let len = u32::from_le_bytes(len) as usize;
    if len > 8 * 1024 * 1024 {
        return Err(io::Error::new(io::ErrorKind::InvalidData, "message trop grand"));
    }
    let mut buf = vec![0u8; len];
    r.read_exact(&mut buf)?;
    bincode::deserialize(&buf).map_err(|e| io::Error::new(io::ErrorKind::InvalidData, e))
}
