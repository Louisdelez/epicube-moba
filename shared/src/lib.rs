//! Code partagé entre le client et le serveur : données de jeu, carte, protocole.
pub mod defs;
pub mod items;
pub mod map;
pub mod proto;

/// Portée des tourelles (hors rayons).
pub const TOWER_RANGE: f32 = 7.75;
/// Demi-longueur de la carte sur l'axe X.
pub const MAP_HALF_LEN: f32 = 62.0;
/// Limite entre la voie et les bases.
pub const BASE_X: f32 = 40.0;
pub const LANE_HALF_W: f32 = 7.0;
pub const BASE_HALF_W: f32 = 11.0;
/// Distance à la fontaine permettant d'acheter.
pub const SHOP_RANGE: f32 = 9.0;

/// Direction de l'équipe vers l'ennemi (+1 pour bleu, -1 pour rouge).
pub fn team_dir(team: u8) -> f32 {
    if team == 0 {
        1.0
    } else {
        -1.0
    }
}

pub fn half_width(x: f32) -> f32 {
    if x.abs() > BASE_X {
        BASE_HALF_W
    } else {
        LANE_HALF_W
    }
}

/// XP nécessaire pour passer du niveau `level` au suivant.
pub fn xp_need(level: u32) -> f32 {
    180.0 + 100.0 * level as f32
}

pub const TEAM_NAMES: [&str; 2] = ["Bleu", "Rouge"];
pub const NEUTRAL: u8 = 2;
