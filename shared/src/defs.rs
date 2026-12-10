//! Données de jeu : champions, sorts et objets.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum OnHit {
    None,
    /// (pourcentage, durée)
    Slow(f32, f32),
    Stun(f32),
    /// Attire la cible vers le lanceur.
    Pull,
}

#[derive(Clone, Copy)]
pub struct Dmg {
    pub base: [f32; 5],
    pub ad: f32,
    pub ap: f32,
    pub magic: bool,
}

#[derive(Clone, Copy)]
pub enum Cast {
    Skillshot { range: f32, speed: f32, width: f32, pierce: bool, champ_only: bool },
    GroundAoe { range: f32, radius: f32, delay: f32 },
    SelfAoe { radius: f32 },
    Dash { range: f32, speed: f32, hit_radius: f32, end_radius: f32 },
    Empower { duration: f32 },
    Buff { duration: f32, as_pct: [f32; 5], armor: [f32; 5], ms_pct: f32, shield: [f32; 5], shield_hp: f32, regen: [f32; 5] },
}

pub struct AbilityDef {
    pub name: &'static str,
    pub desc: &'static str,
    pub cast: Cast,
    pub dmg: Dmg,
    pub on_hit: OnHit,
    pub cd: [f32; 5],
    pub cost: [f32; 5],
    pub max_rank: u8,
    pub color: [f32; 3],
}

impl AbilityDef {
    /// Portée indicative (pour l'affichage et l'IA).
    pub fn range(&self) -> f32 {
        match self.cast {
            Cast::Skillshot { range, .. } => range,
            Cast::GroundAoe { range, .. } => range,
            Cast::SelfAoe { radius } => radius,
            Cast::Dash { range, .. } => range,
            Cast::Empower { .. } | Cast::Buff { .. } => 0.0,
        }
    }
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Model {
    Sword,
    Bow,
    Staff,
    Shield,
}

pub struct ChampDef {
    pub name: &'static str,
    pub title: &'static str,
    pub desc: &'static str,
    pub color: [f32; 3],
    pub model: Model,
    pub melee: bool,
    pub hp: f32,
    pub hp_g: f32,
    pub mana: f32,
    pub mana_g: f32,
    pub ad: f32,
    pub ad_g: f32,
    pub armor: f32,
    pub armor_g: f32,
    pub mr: f32,
    pub mr_g: f32,
    pub atk_speed: f32,
    /// Bonus de vitesse d'attaque par niveau (fraction).
    pub as_g: f32,
    pub range: f32,
    pub ms: f32,
    pub hp_regen: f32,
    pub mana_regen: f32,
    pub abilities: [AbilityDef; 4],
    /// Ordre d'achat conseillé (utilisé par l'IA).
    pub build: &'static [u8],
}

const Z5: [f32; 5] = [0.0; 5];
const NO_DMG: Dmg = Dmg { base: Z5, ad: 0.0, ap: 0.0, magic: false };

pub const KEY_NAMES: [&str; 4] = ["Q", "W", "E", "R"];
pub const SUMMONER_NAMES: [&str; 2] = ["Saut", "Soin"];
pub const SUMMONER_DESC: [&str; 2] = [
    "Vous téléporte sur une courte distance vers le curseur.",
    "Rend des PV et accélère brièvement.",
];
pub const SUMMONER_CD: [f32; 2] = [150.0, 150.0];
pub const BLINK_RANGE: f32 = 4.5;
pub const RECALL_TIME: f32 = 7.0;

pub static CHAMPS: [ChampDef; 4] = [
    ChampDef {
        name: "Kaelen",
        title: "Lame boréale",
        desc: "Combattant de mêlée. Fonce sur sa cible, encaisse grâce à son bouclier et étourdit autour de lui.",
        color: [0.35, 0.75, 0.95],
        model: Model::Sword,
        melee: true,
        hp: 640.0,
        hp_g: 100.0,
        mana: 300.0,
        mana_g: 40.0,
        ad: 64.0,
        ad_g: 3.5,
        armor: 34.0,
        armor_g: 4.2,
        mr: 32.0,
        mr_g: 1.8,
        atk_speed: 0.66,
        as_g: 0.028,
        range: 1.25,
        ms: 3.45,
        hp_regen: 1.6,
        mana_regen: 1.6,
        abilities: [
            AbilityDef {
                name: "Frappe givrante",
                desc: "La prochaine attaque inflige des dégâts bonus et ralentit la cible.",
                cast: Cast::Empower { duration: 5.0 },
                dmg: Dmg { base: [25.0, 45.0, 65.0, 85.0, 105.0], ad: 0.4, ap: 0.0, magic: false },
                on_hit: OnHit::Slow(0.35, 1.5),
                cd: [7.0, 6.5, 6.0, 5.5, 5.0],
                cost: [30.0; 5],
                max_rank: 5,
                color: [0.5, 0.85, 1.0],
            },
            AbilityDef {
                name: "Égide de glace",
                desc: "Gagne un bouclier et de la vitesse pendant 3 s.",
                cast: Cast::Buff { duration: 3.0, as_pct: Z5, armor: Z5, ms_pct: 0.15, shield: [70.0, 105.0, 140.0, 175.0, 210.0], shield_hp: 0.08, regen: Z5 },
                dmg: NO_DMG,
                on_hit: OnHit::None,
                cd: [14.0, 13.0, 12.0, 11.0, 10.0],
                cost: [50.0; 5],
                max_rank: 5,
                color: [0.7, 0.9, 1.0],
            },
            AbilityDef {
                name: "Charge",
                desc: "Fonce vers le curseur et blesse les ennemis traversés.",
                cast: Cast::Dash { range: 5.5, speed: 16.0, hit_radius: 1.4, end_radius: 0.0 },
                dmg: Dmg { base: [60.0, 90.0, 120.0, 150.0, 180.0], ad: 0.6, ap: 0.0, magic: false },
                on_hit: OnHit::None,
                cd: [12.0, 11.0, 10.0, 9.0, 8.0],
                cost: [45.0; 5],
                max_rank: 5,
                color: [0.4, 0.7, 1.0],
            },
            AbilityDef {
                name: "Jugement polaire",
                desc: "Explosion de glace autour de vous : gros dégâts et étourdissement de 1 s.",
                cast: Cast::SelfAoe { radius: 4.2 },
                dmg: Dmg { base: [150.0, 250.0, 350.0, 350.0, 350.0], ad: 1.0, ap: 0.0, magic: false },
                on_hit: OnHit::Stun(1.0),
                cd: [90.0, 75.0, 60.0, 60.0, 60.0],
                cost: [100.0; 5],
                max_rank: 3,
                color: [0.6, 0.9, 1.0],
            },
        ],
        build: &[B_SAMOURAI, A_NAGINATA, A_BUVEUSE, D_FER, A_YOKOZUNA, A_SHOGUN],
    },
    ChampDef {
        name: "Lyra",
        title: "Archère des cimes",
        desc: "Tireuse à distance. Dégâts soutenus, roulade pour se replacer et flèche géante qui étourdit.",
        color: [0.95, 0.8, 0.35],
        model: Model::Bow,
        melee: false,
        hp: 590.0,
        hp_g: 95.0,
        mana: 320.0,
        mana_g: 40.0,
        ad: 60.0,
        ad_g: 3.0,
        armor: 26.0,
        armor_g: 4.0,
        mr: 30.0,
        mr_g: 1.3,
        atk_speed: 0.66,
        as_g: 0.033,
        range: 5.25,
        ms: 3.3,
        hp_regen: 1.1,
        mana_regen: 1.6,
        abilities: [
            AbilityDef {
                name: "Flèche perçante",
                desc: "Tire une flèche qui traverse tous les ennemis sur sa trajectoire.",
                cast: Cast::Skillshot { range: 10.5, speed: 20.0, width: 1.2, pierce: true, champ_only: false },
                dmg: Dmg { base: [50.0, 85.0, 120.0, 155.0, 190.0], ad: 0.9, ap: 0.0, magic: false },
                on_hit: OnHit::None,
                cd: [8.0, 7.5, 7.0, 6.5, 6.0],
                cost: [50.0; 5],
                max_rank: 5,
                color: [1.0, 0.9, 0.5],
            },
            AbilityDef {
                name: "Cadence",
                desc: "Augmente fortement la vitesse d'attaque pendant 5 s.",
                cast: Cast::Buff { duration: 5.0, as_pct: [0.3, 0.4, 0.5, 0.6, 0.7], armor: Z5, ms_pct: 0.1, shield: Z5, shield_hp: 0.0, regen: Z5 },
                dmg: NO_DMG,
                on_hit: OnHit::None,
                cd: [16.0, 15.0, 14.0, 13.0, 12.0],
                cost: [40.0; 5],
                max_rank: 5,
                color: [1.0, 0.7, 0.3],
            },
            AbilityDef {
                name: "Roulade",
                desc: "Roule rapidement vers le curseur.",
                cast: Cast::Dash { range: 4.0, speed: 18.0, hit_radius: 0.0, end_radius: 0.0 },
                dmg: NO_DMG,
                on_hit: OnHit::None,
                cd: [14.0, 12.5, 11.0, 9.5, 8.0],
                cost: [40.0; 5],
                max_rank: 5,
                color: [0.9, 0.9, 0.7],
            },
            AbilityDef {
                name: "Flèche cométaire",
                desc: "Flèche à très longue portée : étourdit 1,5 s le premier champion touché.",
                cast: Cast::Skillshot { range: 24.0, speed: 24.0, width: 2.0, pierce: false, champ_only: true },
                dmg: Dmg { base: [200.0, 325.0, 450.0, 450.0, 450.0], ad: 1.0, ap: 0.0, magic: true },
                on_hit: OnHit::Stun(1.5),
                cd: [80.0, 70.0, 60.0, 60.0, 60.0],
                cost: [100.0; 5],
                max_rank: 3,
                color: [1.0, 0.95, 0.7],
            },
        ],
        build: &[B_ARCHER, T_ARCHER, T_LUNE, T_ECARLATE, T_BRISE, T_PHENIX],
    },
    ChampDef {
        name: "Morvane",
        title: "Tisseuse d'ombre",
        desc: "Mage à distance. Sorts de zone puissants, entrave et ultime dévastateur, mais fragile.",
        color: [0.7, 0.4, 0.95],
        model: Model::Staff,
        melee: false,
        hp: 560.0,
        hp_g: 92.0,
        mana: 420.0,
        mana_g: 35.0,
        ad: 53.0,
        ad_g: 3.0,
        armor: 21.0,
        armor_g: 4.0,
        mr: 30.0,
        mr_g: 1.3,
        atk_speed: 0.63,
        as_g: 0.015,
        range: 5.0,
        ms: 3.3,
        hp_regen: 1.1,
        mana_regen: 2.4,
        abilities: [
            AbilityDef {
                name: "Orbe d'ombre",
                desc: "Projette un orbe qui blesse le premier ennemi touché.",
                cast: Cast::Skillshot { range: 9.5, speed: 17.0, width: 1.3, pierce: false, champ_only: false },
                dmg: Dmg { base: [80.0, 120.0, 160.0, 200.0, 240.0], ad: 0.0, ap: 0.7, magic: true },
                on_hit: OnHit::None,
                cd: [6.0, 5.5, 5.0, 4.5, 4.0],
                cost: [50.0, 55.0, 60.0, 65.0, 70.0],
                max_rank: 5,
                color: [0.75, 0.4, 1.0],
            },
            AbilityDef {
                name: "Zone du néant",
                desc: "Après un court délai, une zone explose : dégâts et ralentissement.",
                cast: Cast::GroundAoe { range: 8.5, radius: 2.6, delay: 0.65 },
                dmg: Dmg { base: [70.0, 110.0, 150.0, 190.0, 230.0], ad: 0.0, ap: 0.6, magic: true },
                on_hit: OnHit::Slow(0.4, 1.5),
                cd: [10.0, 9.5, 9.0, 8.5, 8.0],
                cost: [70.0, 75.0, 80.0, 85.0, 90.0],
                max_rank: 5,
                color: [0.55, 0.3, 0.95],
            },
            AbilityDef {
                name: "Lien entravant",
                desc: "Projectile qui immobilise le premier ennemi touché.",
                cast: Cast::Skillshot { range: 9.0, speed: 15.0, width: 1.3, pierce: false, champ_only: false },
                dmg: Dmg { base: [60.0, 90.0, 120.0, 150.0, 180.0], ad: 0.0, ap: 0.4, magic: true },
                on_hit: OnHit::Stun(1.2),
                cd: [13.0, 12.0, 11.0, 10.0, 9.0],
                cost: [70.0; 5],
                max_rank: 5,
                color: [0.95, 0.4, 0.9],
            },
            AbilityDef {
                name: "Cataclysme",
                desc: "Invoque une énorme explosion sur la zone visée après 1 s.",
                cast: Cast::GroundAoe { range: 7.5, radius: 4.0, delay: 1.0 },
                dmg: Dmg { base: [250.0, 400.0, 550.0, 550.0, 550.0], ad: 0.0, ap: 0.9, magic: true },
                on_hit: OnHit::None,
                cd: [100.0, 85.0, 70.0, 70.0, 70.0],
                cost: [100.0; 5],
                max_rank: 3,
                color: [0.85, 0.3, 1.0],
            },
        ],
        build: &[B_SORCIER, M_MAREE, M_ONMYOJI, M_VIDE, M_FOLLETS, M_YUKIONNA],
    },
    ChampDef {
        name: "Brakk",
        title: "Rempart de pierre",
        desc: "Tank de mêlée. Très résistant, attire ses ennemis au grappin et bondit pour les étourdir.",
        color: [0.85, 0.55, 0.3],
        model: Model::Shield,
        melee: true,
        hp: 680.0,
        hp_g: 110.0,
        mana: 280.0,
        mana_g: 40.0,
        ad: 60.0,
        ad_g: 3.2,
        armor: 38.0,
        armor_g: 4.5,
        mr: 32.0,
        mr_g: 2.0,
        atk_speed: 0.63,
        as_g: 0.02,
        range: 1.25,
        ms: 3.4,
        hp_regen: 1.9,
        mana_regen: 1.5,
        abilities: [
            AbilityDef {
                name: "Onde de choc",
                desc: "Frappe le sol : blesse et ralentit les ennemis autour de vous.",
                cast: Cast::SelfAoe { radius: 3.0 },
                dmg: Dmg { base: [60.0, 95.0, 130.0, 165.0, 200.0], ad: 0.5, ap: 0.0, magic: true },
                on_hit: OnHit::Slow(0.4, 2.0),
                cd: [8.0, 7.5, 7.0, 6.5, 6.0],
                cost: [40.0; 5],
                max_rank: 5,
                color: [1.0, 0.7, 0.4],
            },
            AbilityDef {
                name: "Peau de pierre",
                desc: "Gagne de l'armure, de la résistance magique et régénère des PV pendant 5 s.",
                cast: Cast::Buff { duration: 5.0, as_pct: Z5, armor: [20.0, 30.0, 40.0, 50.0, 60.0], ms_pct: 0.0, shield: Z5, shield_hp: 0.0, regen: [12.0, 18.0, 24.0, 30.0, 36.0] },
                dmg: NO_DMG,
                on_hit: OnHit::None,
                cd: [16.0, 15.0, 14.0, 13.0, 12.0],
                cost: [50.0; 5],
                max_rank: 5,
                color: [0.8, 0.7, 0.5],
            },
            AbilityDef {
                name: "Grappin",
                desc: "Lance un grappin qui attire à vous le premier ennemi touché.",
                cast: Cast::Skillshot { range: 9.0, speed: 18.0, width: 1.4, pierce: false, champ_only: false },
                dmg: Dmg { base: [70.0, 110.0, 150.0, 190.0, 230.0], ad: 0.3, ap: 0.0, magic: true },
                on_hit: OnHit::Pull,
                cd: [16.0, 15.0, 14.0, 13.0, 12.0],
                cost: [70.0; 5],
                max_rank: 5,
                color: [0.9, 0.8, 0.6],
            },
            AbilityDef {
                name: "Séisme",
                desc: "Bondit vers le curseur : dégâts de zone et étourdissement de 1,25 s à l'atterrissage.",
                cast: Cast::Dash { range: 6.5, speed: 17.0, hit_radius: 0.0, end_radius: 3.5 },
                dmg: Dmg { base: [150.0, 250.0, 350.0, 350.0, 350.0], ad: 0.6, ap: 0.0, magic: true },
                on_hit: OnHit::Stun(1.25),
                cd: [100.0, 85.0, 70.0, 70.0, 70.0],
                cost: [100.0; 5],
                max_rank: 3,
                color: [1.0, 0.6, 0.3],
            },
        ],
        build: &[B_GETA, D_VOLCAN, D_FER, D_MOINE, D_GENBU, A_FUJI],
    },
];

pub use crate::items::*;

#[derive(Clone, Copy, Debug)]
pub struct ItemStats {
    pub ad: f32,
    pub ap: f32,
    pub hp: f32,
    pub mana: f32,
    pub armor: f32,
    pub mr: f32,
    pub as_pct: f32,
    pub crit: f32,
    pub lifesteal: f32,
    pub haste: f32,
    pub ms: f32,
    pub regen: f32,
    /// Régénération de mana par seconde.
    pub mregen: f32,
    /// Létalité : armure ignorée (valeur fixe).
    pub leth: f32,
    /// Pénétration d'armure (fraction).
    pub apen: f32,
    /// Pénétration magique (valeur fixe, puis fraction).
    pub mpen: f32,
    pub mpen_pct: f32,
    /// Omnivampirisme : soin sur tous les dégâts infligés.
    pub omni: f32,
    /// Ténacité : réduit la durée des ralentissements et étourdissements.
    pub tenacity: f32,
}

pub const ZS: ItemStats = ItemStats { ad: 0.0, ap: 0.0, hp: 0.0, mana: 0.0, armor: 0.0, mr: 0.0, as_pct: 0.0, crit: 0.0, lifesteal: 0.0, haste: 0.0, ms: 0.0, regen: 0.0, mregen: 0.0, leth: 0.0, apen: 0.0, mpen: 0.0, mpen_pct: 0.0, omni: 0.0, tenacity: 0.0 };

impl ItemStats {
    pub fn add(&mut self, o: &ItemStats) {
        self.ad += o.ad;
        self.ap += o.ap;
        self.hp += o.hp;
        self.mana += o.mana;
        self.armor += o.armor;
        self.mr += o.mr;
        self.as_pct += o.as_pct;
        self.crit += o.crit;
        self.lifesteal += o.lifesteal;
        self.haste += o.haste;
        self.ms += o.ms;
        self.regen += o.regen;
        self.mregen += o.mregen;
        self.leth += o.leth;
        self.apen += o.apen;
        self.mpen += o.mpen;
        self.mpen_pct += o.mpen_pct;
        self.omni += o.omni;
        self.tenacity += o.tenacity;
    }

    /// Une ligne par statistique.
    pub fn lines(&self) -> Vec<String> {
        let mut v: Vec<String> = Vec::new();
        let mut p = |val: f32, label: &str, pct: bool| {
            if val != 0.0 {
                if pct {
                    v.push(format!("+{:.0} % {}", val * 100.0, label));
                } else if val.fract() != 0.0 {
                    v.push(format!("+{:.1} {}", val, label));
                } else {
                    v.push(format!("+{:.0} {}", val, label));
                }
            }
        };
        p(self.ad, "attaque", false);
        p(self.ap, "puissance", false);
        p(self.hp, "PV", false);
        p(self.mana, "mana", false);
        p(self.armor, "armure", false);
        p(self.mr, "résistance magique", false);
        p(self.as_pct, "vitesse d'attaque", true);
        p(self.crit, "critique", true);
        p(self.lifesteal, "vol de vie", true);
        p(self.omni, "omnivampirisme", true);
        p(self.haste, "accélération", false);
        p(self.ms * 100.0, "vitesse", false);
        p(self.regen, "PV par seconde", false);
        p(self.mregen, "mana par seconde", false);
        p(self.leth, "létalité", false);
        p(self.apen, "pénétration d'armure", true);
        p(self.mpen, "pénétration magique", false);
        p(self.mpen_pct, "pénétration magique", true);
        p(self.tenacity, "ténacité", true);
        v
    }

    pub fn describe(&self) -> String {
        self.lines().join(", ")
    }
}

/// Effets d'objet. Deux objets portant le même effet ne se cumulent pas : le plus fort s'applique.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
#[repr(u8)]
pub enum IFx {
    OnHit,
    OnHitHp,
    Spellblade,
    Burn,
    Chill,
    Frost,
    Wound,
    Thorns,
    Lifeline,
    Revive,
    Execute,
    Giant,
    Rage,
    Energize,
    Swift,
    Trophy,
    TrophyAd,
    ManaAp,
    ManaAd,
    HpAd,
    Amp,
    CritPower,
    Aura,
    Scorch,
    Income,
    Bounty,
    ManaFlow,
    Guard,
    Momentum,
    Hunter,
    Siege,
    Heal,
    Mana,
    ElixAd,
    ElixAp,
    ElixHp,
    WardRefill,
    ActStasis,
    ActCleanse,
    ActHaste,
    ActDash,
    ActShield,
    ActHeal,
    ActNuke,
    ActSlow,
    ActFury,
}

pub const FX_COUNT: usize = IFx::ActFury as usize + 1;
pub const FIRST_ACTIVE: usize = IFx::ActStasis as usize;
pub const ACTIVE_COUNT: usize = FX_COUNT - FIRST_ACTIVE;
/// Durée des élixirs, en secondes.
pub const ELIXIR_TIME: f32 = 180.0;
pub const TIER_NAMES: [&str; 6] = ["Départ", "Base", "Intermédiaire", "Légendaire", "Bottes", "Consommable"];
pub const CLASS_NAMES: [&str; 6] = ["Combattant", "Tireur", "Assassin", "Mage", "Défenseur", "Soutien"];

impl IFx {
    pub fn is_active(self) -> bool {
        self as usize >= FIRST_ACTIVE
    }

    /// Recharge de l'effet actif, en secondes.
    pub fn cooldown(self) -> f32 {
        match self {
            IFx::ActStasis => 120.0,
            IFx::ActCleanse | IFx::ActHeal => 90.0,
            _ => 60.0,
        }
    }

    pub fn describe(self, v: f32) -> String {
        let p = v * 100.0;
        match self {
            IFx::OnHit => format!("Attaques : +{:.0} dégâts magiques.", v),
            IFx::OnHitHp => format!("Attaques : +{:.0} % des PV actuels de la cible en dégâts physiques (60 au plus hors champions).", p),
            IFx::Spellblade => format!("Lame enchantée : après un sort, la prochaine attaque inflige +{:.0} % de votre attaque (1,5 s).", p),
            IFx::Burn => format!("Brûlure : vos sorts brûlent {:.0} % des PV max de la cible en 3 s.", p),
            IFx::Chill => format!("Attaques : ralentissent de {:.0} % pendant 1 s.", p),
            IFx::Frost => format!("Givre : vos sorts ralentissent de {:.0} % pendant 1 s.", p),
            IFx::Wound => "Blessure : vos dégâts réduisent de 40 % les soins de la cible pendant 3 s.".to_string(),
            IFx::Thorns => format!("Épines : quand on vous attaque, renvoie {:.0} dégâts magiques et applique Blessure.", v),
            IFx::Lifeline => format!("Dernier rempart : sous 30 % de PV, bouclier de {:.0} pendant 4 s (90 s).", v),
            IFx::Revive => "Renaissance : à la mort, revient avec 50 % des PV (300 s).".to_string(),
            IFx::Execute => format!("Coup de grâce : achève les champions sous {:.0} % de PV.", p),
            IFx::Giant => format!("Tueur de géants : +{:.0} % de dégâts aux cibles ayant plus de PV max que vous.", p),
            IFx::Rage => format!("Frénésie : chaque attaque donne +{:.0} % de vitesse d'attaque, jusqu'à 6 fois.", p),
            IFx::Energize => format!("Décharge : toutes les 3 attaques, +{:.0} dégâts magiques.", v),
            IFx::Swift => format!("Élan : toucher un ennemi donne +{:.0} % de vitesse pendant 2 s.", p),
            IFx::Trophy => format!("Trophées : +{:.0} puissance par élimination (10 au plus, moitié perdue à la mort).", v),
            IFx::TrophyAd => format!("Trophées : +{:.0} attaque par élimination (10 au plus, moitié perdue à la mort).", v),
            IFx::ManaAp => format!("Puissance accrue de {:.0} % de votre mana max.", p),
            IFx::ManaAd => format!("Attaque accrue de {:.0} % de votre mana max.", p),
            IFx::HpAd => format!("Attaque accrue de {:.1} % de vos PV max.", p),
            IFx::Amp => format!("Puissance totale augmentée de {:.0} %.", p),
            IFx::CritPower => format!("+{:.0} % de dégâts critiques.", p),
            IFx::Aura => format!("Aura : vous et les alliés proches gagnez +{:.0} armure et résistance magique.", v),
            IFx::Scorch => format!("Brasier : {:.0} dégâts magiques par seconde aux ennemis proches.", v),
            IFx::Income => format!("Rente : +{:.0} or toutes les 10 s.", v),
            IFx::Bounty => format!("Prime : +{:.0} or par sbire ou monstre tué.", v),
            IFx::ManaFlow => format!("Source : toucher un ennemi rend {:.0} mana.", v),
            IFx::Guard => format!("Garde : réduit de {:.0} les dégâts des sbires et des monstres.", v),
            IFx::Momentum => format!("Hors combat : +{:.0} vitesse.", p),
            IFx::Hunter => format!("Chasseur : +{:.0} % de dégâts aux monstres.", p),
            IFx::Siege => format!("Siège : +{:.0} % de dégâts aux structures.", p),
            IFx::Heal => format!("Rend {:.0} PV immédiatement.", v),
            IFx::Mana => format!("Rend {:.0} mana immédiatement.", v),
            IFx::ElixAd => format!("Élixir : +{:.0} attaque pendant 3 minutes.", v),
            IFx::ElixAp => format!("Élixir : +{:.0} puissance pendant 3 minutes.", v),
            IFx::ElixHp => format!("Élixir : +{:.0} PV max pendant 3 minutes.", v),
            IFx::WardRefill => "Ajoute une balise de vision à votre réserve.".to_string(),
            IFx::ActStasis => format!("Actif — Stase : invulnérable mais immobile pendant {:.1} s (120 s).", v),
            IFx::ActCleanse => "Actif — Purification : retire ralentissements, étourdissements, brûlures et blessures (90 s).".to_string(),
            IFx::ActHaste => format!("Actif — Course : +{:.0} % de vitesse pendant 4 s (60 s).", p),
            IFx::ActDash => format!("Actif — Bond : bondit de {:.0} m vers le curseur (60 s).", v),
            IFx::ActShield => format!("Actif — Rempart : bouclier de {:.0} pendant 4 s (60 s).", v),
            IFx::ActHeal => format!("Actif — Offrande : soigne de {:.0} PV vous et les alliés proches (90 s).", v),
            IFx::ActNuke => format!("Actif — Bourrasque : {:.0} (+30 % puissance) dégâts magiques en zone au point visé (60 s).", v),
            IFx::ActSlow => format!("Actif — Onde : ralentit de {:.0} % les ennemis proches pendant 2 s (60 s).", p),
            IFx::ActFury => format!("Actif — Fureur : +{:.0} % de vitesse d'attaque et +15 % de vitesse pendant 5 s (60 s).", p),
        }
    }
}

pub struct ItemDef {
    pub name: &'static str,
    pub cost: f32,
    pub from: &'static [u8],
    pub stats: ItemStats,
    pub color: [f32; 3],
    /// 0 départ, 1 base, 2 intermédiaire, 3 légendaire, 4 bottes, 5 consommable.
    pub tier: u8,
    /// 0 combattant, 1 tireur, 2 assassin, 3 mage, 4 défenseur, 5 soutien.
    pub class: u8,
    /// Case de l'atlas d'icônes.
    pub icon: u8,
    pub fx: &'static [(IFx, f32)],
}

impl ItemDef {
    pub fn consumable(&self) -> bool {
        self.tier == 5
    }

    /// Effet actif de l'objet, s'il en a un.
    pub fn active(&self) -> Option<(IFx, f32)> {
        self.fx.iter().copied().find(|f| f.0.is_active())
    }

    /// Lignes de description : statistiques puis effets.
    pub fn lines(&self) -> Vec<String> {
        let mut v = self.stats.lines();
        v.extend(self.fx.iter().map(|f| f.0.describe(f.1)));
        v
    }
}

/// Effets apportés par un inventaire : la plus forte valeur de chaque effet.
pub fn item_fx(items: &[u8]) -> [f32; FX_COUNT] {
    let mut fx = [0.0f32; FX_COUNT];
    for &it in items {
        if let Some(d) = ITEMS.get(it as usize) {
            for &(k, v) in d.fx {
                fx[k as usize] = fx[k as usize].max(v);
            }
        }
    }
    fx
}

fn combine_into(items: &[u8], item: u8, used: &mut Vec<usize>, cost: &mut f32) {
    for &comp in ITEMS[item as usize].from {
        if let Some(pos) = (0..items.len()).find(|&k| items[k] == comp && !used.contains(&k)) {
            used.push(pos);
            *cost -= ITEMS[comp as usize].cost;
        } else {
            // Composant absent : ses propres composants possédés comptent aussi.
            combine_into(items, comp, used, cost);
        }
    }
}

/// Prix d'un objet compte tenu des composants déjà possédés (à tous les niveaux de la recette),
/// et emplacements d'inventaire consommés.
pub fn combine_cost(items: &[u8], item: u8) -> (f32, Vec<usize>) {
    let mut cost = ITEMS[item as usize].cost;
    let mut used: Vec<usize> = Vec::new();
    combine_into(items, item, &mut used, &mut cost);
    (cost, used)
}
