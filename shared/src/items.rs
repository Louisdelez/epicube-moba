//! Catalogue des objets — FICHIER GÉNÉRÉ par tools/objets/generer.py à partir de tools/objets/catalogue.txt.
//! Ne pas modifier à la main.
use crate::defs::{IFx, ItemDef, ItemStats, ZS};

pub const ITEM_COUNT: usize = 249;

pub const S_BOKKEN: u8 = 0;
pub const S_TESSEN: u8 = 1;
pub const S_TATE: u8 = 2;
pub const S_OMAMORI: u8 = 3;
pub const S_KAMA: u8 = 4;
pub const S_CHOCHIN: u8 = 5;
pub const S_SHAKUJO: u8 = 6;
pub const S_KISERU: u8 = 7;
pub const S_HACHIMAKI: u8 = 8;
pub const S_TANUKI: u8 = 9;
pub const S_KITSUNE: u8 = 10;
pub const S_KAPPA: u8 = 11;
pub const TANTO: u8 = 12;
pub const WAKIZASHI: u8 = 13;
pub const NODACHI: u8 = 14;
pub const SUTRA: u8 = 15;
pub const PERLE: u8 = 16;
pub const GEMME: u8 = 17;
pub const CORAIL: u8 = 18;
pub const OBI: u8 = 19;
pub const AZUR: u8 = 20;
pub const LARME: u8 = 21;
pub const BAMBOU: u8 = 22;
pub const KUSARI: u8 = 23;
pub const PRIERE: u8 = 24;
pub const MOINE: u8 = 25;
pub const KUNAI: u8 = 26;
pub const HANKYU: u8 = 27;
pub const GRUE: u8 = 28;
pub const GRELOT: u8 = 29;
pub const CALEBASSE: u8 = 30;
pub const CLEPSYDRE: u8 = 31;
pub const JUZU: u8 = 32;
pub const ENCENS: u8 = 33;
pub const DENT: u8 = 34;
pub const NOEUD: u8 = 35;
pub const OBSIDIENNE: u8 = 36;
pub const AIGUILLE: u8 = 37;
pub const DARD: u8 = 38;
pub const RUBAN: u8 = 39;
pub const SODE: u8 = 40;
pub const ECHARPE: u8 = 41;
pub const ENCRIER: u8 = 42;
pub const MASSETTE: u8 = 43;
pub const GRIFFE: u8 = 44;
pub const DARUMA: u8 = 45;
pub const FUDE: u8 = 46;
pub const AFFUTOIR: u8 = 47;
pub const GOURDE: u8 = 48;
pub const WARAJI: u8 = 49;
pub const B_GETA: u8 = 50;
pub const B_TABI: u8 = 51;
pub const B_VENT: u8 = 52;
pub const B_ERUDIT: u8 = 53;
pub const B_ARCHER: u8 = 54;
pub const B_SORCIER: u8 = 55;
pub const B_OMBRE: u8 = 56;
pub const B_COUREUR: u8 = 57;
pub const B_MARCHAND: u8 = 58;
pub const B_SAMOURAI: u8 = 59;
pub const B_BRUME: u8 = 60;
pub const B_TONNERRE: u8 = 61;
pub const B_GEANT: u8 = 62;
pub const C_MOCHI: u8 = 63;
pub const C_THE: u8 = 64;
pub const C_SAKE: u8 = 65;
pub const C_ENCENS: u8 = 66;
pub const C_BOUILLON: u8 = 67;
pub const C_LANTERNE: u8 = 68;
pub const E_DAISHO: u8 = 69;
pub const E_ONO: u8 = 70;
pub const E_FER: u8 = 71;
pub const E_SOIF: u8 = 72;
pub const E_KANABO: u8 = 73;
pub const E_MAILLET: u8 = 74;
pub const E_IAI: u8 = 75;
pub const E_CROCS: u8 = 76;
pub const E_LUTTEUR: u8 = 77;
pub const E_YUMI: u8 = 78;
pub const E_CARQUOIS: u8 = 79;
pub const E_YUGAKE: u8 = 80;
pub const E_FRELON: u8 = 81;
pub const E_BANDEAU: u8 = 82;
pub const E_FAUCON: u8 = 83;
pub const E_TAIKO: u8 = 84;
pub const E_BARBELEE: u8 = 85;
pub const E_SOIE: u8 = 86;
pub const E_SHINOBI: u8 = 87;
pub const E_CAPE: u8 = 88;
pub const E_KUSARIGAMA: u8 = 89;
pub const E_FUMEE: u8 = 90;
pub const E_FUGU: u8 = 91;
pub const E_NEKOTE: u8 = 92;
pub const E_MAKIBISHI: u8 = 93;
pub const E_MENPO: u8 = 94;
pub const E_GOHEI: u8 = 95;
pub const E_HAIKU: u8 = 96;
pub const E_MIROIR: u8 = 97;
pub const E_BRAISE: u8 = 98;
pub const E_GIVRE: u8 = 99;
pub const E_AMES: u8 = 100;
pub const E_PLUMES: u8 = 101;
pub const E_TALISMAN: u8 = 102;
pub const E_SABLIER: u8 = 103;
pub const E_BRUME: u8 = 104;
pub const E_CALICE_M: u8 = 105;
pub const E_DO: u8 = 106;
pub const E_KABUTO: u8 = 107;
pub const E_CHATAIGNE: u8 = 108;
pub const E_PELERIN: u8 = 109;
pub const E_YUREI: u8 = 110;
pub const E_SUMO: u8 = 111;
pub const E_BRASSARD: u8 = 112;
pub const E_PIERRE: u8 = 113;
pub const E_GANTELET: u8 = 114;
pub const E_EGIDE: u8 = 115;
pub const E_ECAILLE: u8 = 116;
pub const E_KAGURA: u8 = 117;
pub const E_NOBORI: u8 = 118;
pub const E_ENCENSOIR: u8 = 119;
pub const E_BOL: u8 = 120;
pub const A_SHOGUN: u8 = 121;
pub const A_NAGINATA: u8 = 122;
pub const A_ODACHI: u8 = 123;
pub const A_BUVEUSE: u8 = 124;
pub const A_BUCHERON: u8 = 125;
pub const A_IAITO: u8 = 126;
pub const A_TETSUBO: u8 = 127;
pub const A_LOUP: u8 = 128;
pub const A_YARI: u8 = 129;
pub const A_NEUF: u8 = 130;
pub const A_YOKOZUNA: u8 = 131;
pub const A_SISMIQUE: u8 = 132;
pub const A_MAREE: u8 = 133;
pub const A_FAUX: u8 = 134;
pub const A_DUELLISTE: u8 = 135;
pub const A_SERMENT: u8 = 136;
pub const A_PONT: u8 = 137;
pub const A_SOLEIL: u8 = 138;
pub const A_TEMPETE: u8 = 139;
pub const A_FUJI: u8 = 140;
pub const A_KUSANAGI: u8 = 141;
pub const A_TENGU: u8 = 142;
pub const T_ARCHER: u8 = 143;
pub const T_LUNE: u8 = 144;
pub const T_FRELON: u8 = 145;
pub const T_RAIJIN: u8 = 146;
pub const T_REPETITION: u8 = 147;
pub const T_PELERIN: u8 = 148;
pub const T_ECARLATE: u8 = 149;
pub const T_BRISE: u8 = 150;
pub const T_CHASSEUR: u8 = 151;
pub const T_EST: u8 = 152;
pub const T_PHENIX: u8 = 153;
pub const T_GEANTS: u8 = 154;
pub const T_GIVRE: u8 = 155;
pub const T_TANEGASHIMA: u8 = 156;
pub const T_HURLANT: u8 = 157;
pub const T_AUBE: u8 = 158;
pub const T_FUMA: u8 = 159;
pub const T_GRUES: u8 = 160;
pub const T_SANCTUAIRE: u8 = 161;
pub const T_KABURA: u8 = 162;
pub const T_CREPUSCULE: u8 = 163;
pub const S_MAITRE: u8 = 164;
pub const S_MINUIT: u8 = 165;
pub const S_CORBEAU: u8 = 166;
pub const S_CHAT: u8 = 167;
pub const S_SOUFFLE: u8 = 168;
pub const S_TENGU: u8 = 169;
pub const S_FUGU: u8 = 170;
pub const S_MENPO: u8 = 171;
pub const S_FAUCHEUR: u8 = 172;
pub const S_JOROGUMO: u8 = 173;
pub const S_ECLIPSE: u8 = 174;
pub const S_MUKADE: u8 = 175;
pub const S_TROIS: u8 = 176;
pub const S_SANS_NOM: u8 = 177;
pub const S_BRUME: u8 = 178;
pub const S_YUREI: u8 = 179;
pub const S_OROCHI: u8 = 180;
pub const S_VIDE: u8 = 181;
pub const S_TRAITRE: u8 = 182;
pub const S_TIGRE: u8 = 183;
pub const S_TETES: u8 = 184;
pub const M_ONMYOJI: u8 = 185;
pub const M_VIDE: u8 = 186;
pub const M_FOLLETS: u8 = 187;
pub const M_MAREE: u8 = 188;
pub const M_SABLIER: u8 = 189;
pub const M_TEMPETE: u8 = 190;
pub const M_HAIKUS: u8 = 191;
pub const M_GIVRE: u8 = 192;
pub const M_RAIJIN: u8 = 193;
pub const M_KITSUNE: u8 = 194;
pub const M_YUKIONNA: u8 = 195;
pub const M_RYUJIN: u8 = 196;
pub const M_ERRANTES: u8 = 197;
pub const M_CELESTE: u8 = 198;
pub const M_PHENIX: u8 = 199;
pub const M_AUTRE: u8 = 200;
pub const M_EXORCISTE: u8 = 201;
pub const M_STRATEGE: u8 = 202;
pub const M_EFFONDREMENT: u8 = 203;
pub const M_CONTEUR: u8 = 204;
pub const M_PASSAGE: u8 = 205;
pub const M_FLEAU: u8 = 206;
pub const D_FER: u8 = 207;
pub const D_CERF: u8 = 208;
pub const D_GENBU: u8 = 209;
pub const D_MOINE: u8 = 210;
pub const D_VOLCAN: u8 = 211;
pub const D_PIC: u8 = 212;
pub const D_SANCTUAIRE: u8 = 213;
pub const D_KOMAINU: u8 = 214;
pub const D_YOKOZUNA: u8 = 215;
pub const D_GASHADOKURO: u8 = 216;
pub const D_YUREI: u8 = 217;
pub const D_PHENIX: u8 = 218;
pub const D_MIROIR: u8 = 219;
pub const D_TAMBOUR: u8 = 220;
pub const D_PAVOIS: u8 = 221;
pub const D_KOI: u8 = 222;
pub const D_MONTAGNE: u8 = 223;
pub const D_SODE: u8 = 224;
pub const D_YAMABUSHI: u8 = 225;
pub const D_ENCLUME: u8 = 226;
pub const D_MARAIS: u8 = 227;
pub const D_JADE: u8 = 228;
pub const U_ANCETRES: u8 = 229;
pub const U_CLAN: u8 = 230;
pub const U_SERENITE: u8 = 231;
pub const U_KAGURA: u8 = 232;
pub const U_PASSEUR: u8 = 233;
pub const U_PORTES: u8 = 234;
pub const U_FURIN: u8 = 235;
pub const U_MARCHAND: u8 = 236;
pub const U_PRETEUR: u8 = 237;
pub const U_STRATEGE: u8 = 238;
pub const U_SHIMENAWA: u8 = 239;
pub const U_SIFFLET: u8 = 240;
pub const U_PURIFICATION: u8 = 241;
pub const U_GUNBAI: u8 = 242;
pub const U_PRESAGE: u8 = 243;
pub const U_BRASSEUR: u8 = 244;
pub const U_FESTIVAL: u8 = 245;
pub const U_TERU: u8 = 246;
pub const U_PECHEUR: u8 = 247;
pub const U_SOUHAITS: u8 = 248;

pub static ITEMS: [ItemDef; ITEM_COUNT] = [
    ItemDef { name: "Bokken d'apprenti", cost: 450.0, from: &[], stats: ItemStats { ad: 8.0, hp: 80.0, lifesteal: 0.03, ..ZS }, color: [0.9, 0.42, 0.28], tier: 0, class: 0, icon: 0, fx: &[] },
    ItemDef { name: "Éventail d'apprentie", cost: 400.0, from: &[], stats: ItemStats { ap: 15.0, hp: 70.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 0, class: 3, icon: 27, fx: &[(IFx::ManaFlow, 2.0)] },
    ItemDef { name: "Pavois de bambou", cost: 450.0, from: &[], stats: ItemStats { hp: 110.0, regen: 1.5, ..ZS }, color: [0.5, 0.78, 0.55], tier: 0, class: 4, icon: 22, fx: &[(IFx::Guard, 5.0)] },
    ItemDef { name: "Omamori du voyageur", cost: 400.0, from: &[], stats: ItemStats { hp: 60.0, mana: 120.0, regen: 1.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 0, class: 5, icon: 1, fx: &[] },
    ItemDef { name: "Faucille du moissonneur", cost: 450.0, from: &[], stats: ItemStats { ad: 6.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 0, class: 0, icon: 19, fx: &[(IFx::OnHit, 6.0), (IFx::Bounty, 1.0)] },
    ItemDef { name: "Lanterne du pèlerin", cost: 400.0, from: &[], stats: ItemStats { hp: 80.0, mregen: 1.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 0, class: 5, icon: 47, fx: &[(IFx::Income, 2.0)] },
    ItemDef { name: "Bâton de pèlerin", cost: 400.0, from: &[], stats: ItemStats { ap: 12.0, mregen: 1.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 0, class: 5, icon: 9, fx: &[(IFx::Income, 2.0)] },
    ItemDef { name: "Pipe du vieux sage", cost: 350.0, from: &[], stats: ItemStats { mana: 150.0, haste: 5.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 0, class: 3, icon: 15, fx: &[] },
    ItemDef { name: "Hachimaki du débutant", cost: 400.0, from: &[], stats: ItemStats { as_pct: 0.1, hp: 40.0, ..ZS }, color: [0.98, 0.78, 0.3], tier: 0, class: 1, icon: 23, fx: &[] },
    ItemDef { name: "Amulette du tanuki", cost: 450.0, from: &[], stats: ItemStats { regen: 2.0, hp: 60.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 0, class: 5, icon: 34, fx: &[(IFx::Hunter, 0.2)] },
    ItemDef { name: "Croc du kitsune", cost: 450.0, from: &[], stats: ItemStats { ad: 5.0, omni: 0.03, ..ZS }, color: [0.55, 0.4, 0.75], tier: 0, class: 2, icon: 5, fx: &[(IFx::Hunter, 0.2)] },
    ItemDef { name: "Carapace du kappa", cost: 450.0, from: &[], stats: ItemStats { hp: 100.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 0, class: 4, icon: 34, fx: &[(IFx::Hunter, 0.2)] },
    ItemDef { name: "Tantō", cost: 350.0, from: &[], stats: ItemStats { ad: 10.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 1, class: 0, icon: 5, fx: &[] },
    ItemDef { name: "Wakizashi", cost: 875.0, from: &[], stats: ItemStats { ad: 25.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 1, class: 0, icon: 0, fx: &[] },
    ItemDef { name: "Nodachi brut", cost: 1300.0, from: &[], stats: ItemStats { ad: 40.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 1, class: 0, icon: 11, fx: &[] },
    ItemDef { name: "Rouleau de sutra", cost: 400.0, from: &[], stats: ItemStats { ap: 20.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 1, fx: &[] },
    ItemDef { name: "Perle de marée", cost: 850.0, from: &[], stats: ItemStats { ap: 45.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 29, fx: &[] },
    ItemDef { name: "Gemme de foudre", cost: 1250.0, from: &[], stats: ItemStats { ap: 65.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 6, fx: &[] },
    ItemDef { name: "Magatama de corail", cost: 400.0, from: &[], stats: ItemStats { hp: 150.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 2, fx: &[] },
    ItemDef { name: "Obi renforcé", cost: 900.0, from: &[], stats: ItemStats { hp: 350.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 3, fx: &[] },
    ItemDef { name: "Magatama d'azur", cost: 350.0, from: &[], stats: ItemStats { mana: 250.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 6, fx: &[] },
    ItemDef { name: "Larme de la source", cost: 400.0, from: &[], stats: ItemStats { mana: 240.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 6, fx: &[(IFx::ManaFlow, 3.0)] },
    ItemDef { name: "Plastron de bambou", cost: 300.0, from: &[], stats: ItemStats { armor: 15.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 3, fx: &[] },
    ItemDef { name: "Cotte de mailles kusari", cost: 800.0, from: &[], stats: ItemStats { armor: 40.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 17, fx: &[] },
    ItemDef { name: "Voile de prière", cost: 400.0, from: &[], stats: ItemStats { mr: 25.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 4, fx: &[] },
    ItemDef { name: "Manteau du moine", cost: 800.0, from: &[], stats: ItemStats { mr: 45.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 4, fx: &[] },
    ItemDef { name: "Kunai", cost: 300.0, from: &[], stats: ItemStats { as_pct: 0.12, ..ZS }, color: [0.98, 0.78, 0.3], tier: 1, class: 1, icon: 5, fx: &[] },
    ItemDef { name: "Arc court hankyū", cost: 700.0, from: &[], stats: ItemStats { as_pct: 0.25, ..ZS }, color: [0.98, 0.78, 0.3], tier: 1, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Plume de grue", cost: 600.0, from: &[], stats: ItemStats { crit: 0.15, ..ZS }, color: [0.98, 0.78, 0.3], tier: 1, class: 1, icon: 25, fx: &[] },
    ItemDef { name: "Grelot du vent", cost: 400.0, from: &[], stats: ItemStats { ms: 0.08, ..ZS }, color: [0.4, 0.82, 0.8], tier: 1, class: 5, icon: 23, fx: &[] },
    ItemDef { name: "Calebasse de sang", cost: 900.0, from: &[], stats: ItemStats { ad: 15.0, lifesteal: 0.07, ..ZS }, color: [0.9, 0.42, 0.28], tier: 1, class: 0, icon: 20, fx: &[] },
    ItemDef { name: "Clepsydre de bambou", cost: 400.0, from: &[], stats: ItemStats { haste: 10.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 1, class: 5, icon: 45, fx: &[] },
    ItemDef { name: "Perles de prière juzu", cost: 300.0, from: &[], stats: ItemStats { regen: 2.5, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 31, fx: &[] },
    ItemDef { name: "Bâtonnets d'encens", cost: 250.0, from: &[], stats: ItemStats { mregen: 1.5, ..ZS }, color: [0.4, 0.82, 0.8], tier: 1, class: 5, icon: 15, fx: &[] },
    ItemDef { name: "Dent de loup", cost: 600.0, from: &[], stats: ItemStats { ad: 8.0, omni: 0.04, ..ZS }, color: [0.9, 0.42, 0.28], tier: 1, class: 0, icon: 5, fx: &[] },
    ItemDef { name: "Nœud de courage", cost: 500.0, from: &[], stats: ItemStats { hp: 60.0, tenacity: 0.15, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 31, fx: &[] },
    ItemDef { name: "Éclat d'obsidienne", cost: 650.0, from: &[], stats: ItemStats { ad: 10.0, leth: 6.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 1, class: 2, icon: 5, fx: &[] },
    ItemDef { name: "Aiguille d'acupuncture", cost: 650.0, from: &[], stats: ItemStats { ap: 15.0, mpen: 6.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 25, fx: &[] },
    ItemDef { name: "Dard de frelon", cost: 550.0, from: &[], stats: ItemStats { as_pct: 0.08, ..ZS }, color: [0.98, 0.78, 0.3], tier: 1, class: 1, icon: 25, fx: &[(IFx::OnHit, 12.0)] },
    ItemDef { name: "Ruban de vent", cost: 500.0, from: &[], stats: ItemStats { as_pct: 0.1, ms: 0.04, ..ZS }, color: [0.98, 0.78, 0.3], tier: 1, class: 1, icon: 23, fx: &[] },
    ItemDef { name: "Épaulière sode", cost: 650.0, from: &[], stats: ItemStats { hp: 120.0, armor: 12.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 22, fx: &[] },
    ItemDef { name: "Écharpe de moine", cost: 650.0, from: &[], stats: ItemStats { hp: 120.0, mr: 14.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 1, class: 4, icon: 4, fx: &[] },
    ItemDef { name: "Encrier de calligraphe", cost: 600.0, from: &[], stats: ItemStats { ap: 20.0, mana: 150.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 1, fx: &[] },
    ItemDef { name: "Massette de bois", cost: 700.0, from: &[], stats: ItemStats { ad: 12.0, hp: 120.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 1, class: 0, icon: 33, fx: &[] },
    ItemDef { name: "Griffe de chat", cost: 650.0, from: &[], stats: ItemStats { ad: 10.0, as_pct: 0.12, ..ZS }, color: [0.98, 0.78, 0.3], tier: 1, class: 1, icon: 5, fx: &[] },
    ItemDef { name: "Poupée daruma", cost: 700.0, from: &[], stats: ItemStats { ap: 20.0, hp: 120.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 2, fx: &[] },
    ItemDef { name: "Pinceau fude", cost: 650.0, from: &[], stats: ItemStats { ap: 15.0, haste: 8.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 1, class: 3, icon: 9, fx: &[] },
    ItemDef { name: "Pierre à affûter", cost: 650.0, from: &[], stats: ItemStats { ad: 12.0, haste: 8.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 1, class: 0, icon: 34, fx: &[] },
    ItemDef { name: "Gourde de saké", cost: 600.0, from: &[], stats: ItemStats { hp: 120.0, haste: 8.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 1, class: 5, icon: 20, fx: &[] },
    ItemDef { name: "Sandales waraji", cost: 300.0, from: &[], stats: ItemStats { ms: 0.25, ..ZS }, color: [0.4, 0.82, 0.8], tier: 4, class: 5, icon: 7, fx: &[] },
    ItemDef { name: "Geta ferrées", cost: 1100.0, from: &[WARAJI, BAMBOU], stats: ItemStats { ms: 0.45, armor: 20.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 4, class: 4, icon: 7, fx: &[(IFx::Guard, 6.0)] },
    ItemDef { name: "Tabi du moine", cost: 1150.0, from: &[WARAJI, PRIERE], stats: ItemStats { ms: 0.45, mr: 25.0, tenacity: 0.25, ..ZS }, color: [0.5, 0.78, 0.55], tier: 4, class: 4, icon: 7, fx: &[] },
    ItemDef { name: "Sandales du vent", cost: 1000.0, from: &[WARAJI, GRELOT], stats: ItemStats { ms: 0.6, ..ZS }, color: [0.4, 0.82, 0.8], tier: 4, class: 5, icon: 10, fx: &[] },
    ItemDef { name: "Zōri de l'érudit", cost: 1000.0, from: &[WARAJI, CLEPSYDRE], stats: ItemStats { ms: 0.45, haste: 15.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 4, class: 3, icon: 7, fx: &[] },
    ItemDef { name: "Jambières de l'archer", cost: 1100.0, from: &[WARAJI, KUNAI], stats: ItemStats { ms: 0.45, as_pct: 0.3, ..ZS }, color: [0.98, 0.78, 0.3], tier: 4, class: 1, icon: 7, fx: &[] },
    ItemDef { name: "Sandales du sorcier", cost: 1200.0, from: &[WARAJI, AIGUILLE], stats: ItemStats { ms: 0.45, mpen: 14.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 4, class: 3, icon: 7, fx: &[] },
    ItemDef { name: "Chaussons de l'ombre", cost: 1200.0, from: &[WARAJI, OBSIDIENNE], stats: ItemStats { ms: 0.45, leth: 9.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 4, class: 2, icon: 7, fx: &[] },
    ItemDef { name: "Sandales du messager", cost: 1100.0, from: &[WARAJI, RUBAN], stats: ItemStats { ms: 0.4, ..ZS }, color: [0.4, 0.82, 0.8], tier: 4, class: 5, icon: 10, fx: &[(IFx::Momentum, 0.5)] },
    ItemDef { name: "Sandales du marchand", cost: 1100.0, from: &[WARAJI, GOURDE], stats: ItemStats { ms: 0.45, hp: 100.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 4, class: 5, icon: 7, fx: &[(IFx::Income, 3.0)] },
    ItemDef { name: "Jambières du samouraï", cost: 1200.0, from: &[WARAJI, CORAIL], stats: ItemStats { ms: 0.45, hp: 250.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 4, class: 0, icon: 7, fx: &[] },
    ItemDef { name: "Sandales de brume", cost: 1000.0, from: &[WARAJI, JUZU], stats: ItemStats { ms: 0.45, regen: 4.0, mregen: 2.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 4, class: 5, icon: 7, fx: &[] },
    ItemDef { name: "Sandales du tonnerre", cost: 1150.0, from: &[WARAJI, DARD], stats: ItemStats { ms: 0.45, as_pct: 0.1, ..ZS }, color: [0.98, 0.78, 0.3], tier: 4, class: 1, icon: 10, fx: &[(IFx::Swift, 0.2)] },
    ItemDef { name: "Geta du géant", cost: 1350.0, from: &[WARAJI, SODE], stats: ItemStats { ms: 0.4, hp: 200.0, armor: 15.0, mr: 15.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 4, class: 4, icon: 7, fx: &[] },
    ItemDef { name: "Mochi revigorant", cost: 150.0, from: &[], stats: ItemStats { ..ZS }, color: [0.4, 0.82, 0.8], tier: 5, class: 5, icon: 38, fx: &[(IFx::Heal, 300.0)] },
    ItemDef { name: "Thé vert de la source", cost: 120.0, from: &[], stats: ItemStats { ..ZS }, color: [0.4, 0.82, 0.8], tier: 5, class: 5, icon: 20, fx: &[(IFx::Mana, 400.0)] },
    ItemDef { name: "Saké du guerrier", cost: 500.0, from: &[], stats: ItemStats { ..ZS }, color: [0.9, 0.42, 0.28], tier: 5, class: 0, icon: 20, fx: &[(IFx::ElixAd, 25.0)] },
    ItemDef { name: "Encens du sage", cost: 500.0, from: &[], stats: ItemStats { ..ZS }, color: [0.45, 0.6, 0.98], tier: 5, class: 3, icon: 15, fx: &[(IFx::ElixAp, 45.0)] },
    ItemDef { name: "Bouillon de fer", cost: 500.0, from: &[], stats: ItemStats { ..ZS }, color: [0.5, 0.78, 0.55], tier: 5, class: 4, icon: 34, fx: &[(IFx::ElixHp, 300.0)] },
    ItemDef { name: "Lanterne de rechange", cost: 75.0, from: &[], stats: ItemStats { ..ZS }, color: [0.4, 0.82, 0.8], tier: 5, class: 5, icon: 47, fx: &[(IFx::WardRefill, 1.0)] },
    ItemDef { name: "Lames jumelles daishō", cost: 1525.0, from: &[WAKIZASHI, TANTO], stats: ItemStats { ad: 38.0, haste: 10.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 42, fx: &[] },
    ItemDef { name: "Hache de bûcheron ono", cost: 1300.0, from: &[MASSETTE, TANTO], stats: ItemStats { ad: 25.0, hp: 200.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 19, fx: &[] },
    ItemDef { name: "Fer de naginata", cost: 1725.0, from: &[WAKIZASHI, AFFUTOIR], stats: ItemStats { ad: 35.0, haste: 12.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 0, fx: &[] },
    ItemDef { name: "Lame assoiffée", cost: 1500.0, from: &[CALEBASSE, TANTO], stats: ItemStats { ad: 28.0, lifesteal: 0.1, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 11, fx: &[] },
    ItemDef { name: "Masse kanabō", cost: 1600.0, from: &[MASSETTE, OBSIDIENNE], stats: ItemStats { ad: 25.0, hp: 150.0, apen: 0.1, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 33, fx: &[] },
    ItemDef { name: "Maillet de forge", cost: 1300.0, from: &[MASSETTE, CORAIL], stats: ItemStats { ad: 15.0, hp: 300.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 33, fx: &[] },
    ItemDef { name: "Fourreau d'iaijutsu", cost: 1300.0, from: &[AFFUTOIR, AZUR], stats: ItemStats { ad: 15.0, mana: 200.0, haste: 10.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 21, fx: &[(IFx::Spellblade, 0.6)] },
    ItemDef { name: "Collier de crocs", cost: 1200.0, from: &[DENT, TANTO], stats: ItemStats { ad: 22.0, omni: 0.07, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 31, fx: &[] },
    ItemDef { name: "Brassards du lutteur", cost: 1400.0, from: &[MASSETTE, NOEUD], stats: ItemStats { ad: 15.0, hp: 200.0, tenacity: 0.2, ..ZS }, color: [0.9, 0.42, 0.28], tier: 2, class: 0, icon: 22, fx: &[] },
    ItemDef { name: "Arc de chasse yumi", cost: 1250.0, from: &[HANKYU, KUNAI], stats: ItemStats { as_pct: 0.4, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Carquois de plumes de grue", cost: 1200.0, from: &[GRUE, TANTO], stats: ItemStats { ad: 15.0, crit: 0.2, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 26, fx: &[] },
    ItemDef { name: "Gant d'archer yugake", cost: 1100.0, from: &[GRUE, KUNAI], stats: ItemStats { as_pct: 0.15, crit: 0.18, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 26, fx: &[] },
    ItemDef { name: "Flèches de frelon", cost: 1100.0, from: &[DARD, KUNAI], stats: ItemStats { as_pct: 0.22, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 26, fx: &[(IFx::OnHit, 22.0)] },
    ItemDef { name: "Bandeau du vent", cost: 1100.0, from: &[RUBAN, GRELOT], stats: ItemStats { as_pct: 0.18, ms: 0.08, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 23, fx: &[] },
    ItemDef { name: "Serre de faucon", cost: 1500.0, from: &[GRIFFE, GRUE], stats: ItemStats { ad: 15.0, as_pct: 0.15, crit: 0.15, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 35, fx: &[] },
    ItemDef { name: "Petit tambour d'orage", cost: 1350.0, from: &[DARD, RUBAN], stats: ItemStats { as_pct: 0.2, ms: 0.04, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 37, fx: &[(IFx::Energize, 50.0)] },
    ItemDef { name: "Pointe barbelée", cost: 1000.0, from: &[TANTO, KUNAI], stats: ItemStats { ad: 12.0, as_pct: 0.15, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 25, fx: &[(IFx::Wound, 1.0)] },
    ItemDef { name: "Corde de soie rouge", cost: 1400.0, from: &[CALEBASSE, KUNAI], stats: ItemStats { ad: 18.0, as_pct: 0.15, lifesteal: 0.08, ..ZS }, color: [0.98, 0.78, 0.3], tier: 2, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Lame du shinobi", cost: 1250.0, from: &[OBSIDIENNE, TANTO], stats: ItemStats { ad: 25.0, leth: 10.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 5, fx: &[] },
    ItemDef { name: "Cape d'ombre", cost: 1300.0, from: &[OBSIDIENNE, PRIERE], stats: ItemStats { ad: 15.0, leth: 6.0, mr: 25.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 18, fx: &[] },
    ItemDef { name: "Kusarigama", cost: 1550.0, from: &[OBSIDIENNE, AFFUTOIR], stats: ItemStats { ad: 25.0, leth: 8.0, haste: 10.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 35, fx: &[] },
    ItemDef { name: "Bombe fumigène", cost: 1300.0, from: &[OBSIDIENNE, GRELOT], stats: ItemStats { ad: 15.0, leth: 8.0, ms: 0.06, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 29, fx: &[] },
    ItemDef { name: "Fiole de venin de fugu", cost: 1500.0, from: &[OBSIDIENNE, DENT], stats: ItemStats { ad: 20.0, leth: 6.0, omni: 0.05, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 20, fx: &[] },
    ItemDef { name: "Griffes neko-te", cost: 1500.0, from: &[GRIFFE, OBSIDIENNE], stats: ItemStats { ad: 22.0, as_pct: 0.12, leth: 7.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 35, fx: &[] },
    ItemDef { name: "Chausse-trappes makibishi", cost: 1300.0, from: &[OBSIDIENNE, CORAIL], stats: ItemStats { ad: 12.0, leth: 6.0, hp: 200.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 24, fx: &[(IFx::Chill, 0.2)] },
    ItemDef { name: "Demi-masque menpō", cost: 1400.0, from: &[AFFUTOIR, NOEUD], stats: ItemStats { ad: 15.0, hp: 60.0, haste: 10.0, tenacity: 0.2, ..ZS }, color: [0.55, 0.4, 0.75], tier: 2, class: 2, icon: 41, fx: &[] },
    ItemDef { name: "Baguette de saule gohei", cost: 1500.0, from: &[PERLE, SUTRA], stats: ItemStats { ap: 65.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 9, fx: &[] },
    ItemDef { name: "Recueil de haïkus", cost: 1300.0, from: &[FUDE, SUTRA], stats: ItemStats { ap: 40.0, haste: 15.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 1, fx: &[] },
    ItemDef { name: "Miroir de bronze", cost: 1200.0, from: &[ENCRIER, AZUR], stats: ItemStats { ap: 35.0, mana: 400.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 22, fx: &[] },
    ItemDef { name: "Braise de kitsune", cost: 1100.0, from: &[SUTRA, CORAIL], stats: ItemStats { ap: 30.0, hp: 200.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 28, fx: &[(IFx::Burn, 0.02)] },
    ItemDef { name: "Aiguilles de givre", cost: 1300.0, from: &[AIGUILLE, SUTRA], stats: ItemStats { ap: 40.0, mpen: 10.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 24, fx: &[] },
    ItemDef { name: "Lanterne aux âmes", cost: 1350.0, from: &[DARUMA, SUTRA], stats: ItemStats { ap: 40.0, hp: 200.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 47, fx: &[] },
    ItemDef { name: "Éventail de plumes", cost: 1050.0, from: &[SUTRA, GRELOT], stats: ItemStats { ap: 35.0, ms: 0.08, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 27, fx: &[] },
    ItemDef { name: "Talisman de foudre", cost: 1500.0, from: &[AIGUILLE, FUDE], stats: ItemStats { ap: 35.0, haste: 10.0, mpen: 6.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 37, fx: &[] },
    ItemDef { name: "Sablier figé", cost: 1050.0, from: &[SUTRA, BAMBOU], stats: ItemStats { ap: 30.0, armor: 20.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 45, fx: &[] },
    ItemDef { name: "Voile de brume", cost: 1100.0, from: &[SUTRA, PRIERE], stats: ItemStats { ap: 30.0, mr: 30.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 18, fx: &[] },
    ItemDef { name: "Calice de la source", cost: 1200.0, from: &[LARME, ENCRIER], stats: ItemStats { ap: 25.0, mana: 400.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 2, class: 3, icon: 20, fx: &[(IFx::ManaFlow, 4.0)] },
    ItemDef { name: "Cuirasse dō laquée", cost: 1300.0, from: &[KUSARI, BAMBOU], stats: ItemStats { armor: 55.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 17, fx: &[] },
    ItemDef { name: "Kabuto de fer", cost: 1300.0, from: &[SODE, CORAIL], stats: ItemStats { hp: 350.0, armor: 20.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 43, fx: &[] },
    ItemDef { name: "Gilet de bogues", cost: 800.0, from: &[BAMBOU, BAMBOU], stats: ItemStats { armor: 35.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 24, fx: &[(IFx::Thorns, 15.0)] },
    ItemDef { name: "Manteau de pèlerin", cost: 1400.0, from: &[MOINE, PRIERE], stats: ItemStats { mr: 60.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 4, fx: &[] },
    ItemDef { name: "Capuche de yūrei", cost: 1300.0, from: &[ECHARPE, CORAIL], stats: ItemStats { hp: 350.0, mr: 25.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 18, fx: &[] },
    ItemDef { name: "Ceinture du sumotori", cost: 1500.0, from: &[OBI, CORAIL], stats: ItemStats { hp: 550.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 3, fx: &[] },
    ItemDef { name: "Brassard du gardien", cost: 1200.0, from: &[SODE, JUZU], stats: ItemStats { hp: 200.0, armor: 20.0, regen: 3.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 22, fx: &[(IFx::Guard, 6.0)] },
    ItemDef { name: "Pierre de braise", cost: 1000.0, from: &[CORAIL, BAMBOU], stats: ItemStats { hp: 200.0, armor: 15.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 34, fx: &[(IFx::Scorch, 10.0)] },
    ItemDef { name: "Gantelet de givre", cost: 900.0, from: &[BAMBOU, AZUR], stats: ItemStats { armor: 25.0, mana: 250.0, haste: 10.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 21, fx: &[] },
    ItemDef { name: "Égide de papier consacré", cost: 1050.0, from: &[PRIERE, CORAIL], stats: ItemStats { hp: 200.0, mr: 25.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 22, fx: &[(IFx::Lifeline, 150.0)] },
    ItemDef { name: "Écaille de tortue", cost: 1300.0, from: &[KUSARI, JUZU], stats: ItemStats { armor: 45.0, regen: 4.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 2, class: 4, icon: 34, fx: &[] },
    ItemDef { name: "Grelots kagura", cost: 1100.0, from: &[ENCENS, GOURDE], stats: ItemStats { hp: 150.0, haste: 10.0, mregen: 2.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 2, class: 5, icon: 31, fx: &[(IFx::Income, 2.0)] },
    ItemDef { name: "Bannière nobori", cost: 1150.0, from: &[GOURDE, BAMBOU], stats: ItemStats { hp: 150.0, armor: 15.0, haste: 10.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 2, class: 5, icon: 46, fx: &[(IFx::Aura, 8.0)] },
    ItemDef { name: "Encensoir de bronze", cost: 900.0, from: &[ENCENS, SUTRA], stats: ItemStats { ap: 30.0, mregen: 2.5, haste: 5.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 2, class: 5, icon: 15, fx: &[] },
    ItemDef { name: "Bol à thé sacré", cost: 900.0, from: &[ENCENS, PRIERE], stats: ItemStats { mr: 30.0, mregen: 3.0, haste: 10.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 2, class: 5, icon: 20, fx: &[] },
    ItemDef { name: "Katana du shogun", cost: 3100.0, from: &[E_DAISHO, WAKIZASHI], stats: ItemStats { ad: 70.0, haste: 15.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 12, fx: &[(IFx::Giant, 0.1)] },
    ItemDef { name: "Naginata du dragon", cost: 3325.0, from: &[E_FER, OBI], stats: ItemStats { ad: 50.0, hp: 350.0, haste: 15.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 19, fx: &[(IFx::Chill, 0.2)] },
    ItemDef { name: "Ōdachi brise-rangs", cost: 3125.0, from: &[E_KANABO, WAKIZASHI], stats: ItemStats { ad: 55.0, hp: 200.0, apen: 0.3, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 11, fx: &[] },
    ItemDef { name: "Lame buveuse de sang", cost: 3175.0, from: &[E_SOIF, WAKIZASHI], stats: ItemStats { ad: 60.0, lifesteal: 0.15, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 11, fx: &[(IFx::Lifeline, 250.0)] },
    ItemDef { name: "Hache du bûcheron céleste", cost: 2650.0, from: &[E_ONO, AFFUTOIR], stats: ItemStats { ad: 45.0, hp: 400.0, haste: 15.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 19, fx: &[(IFx::Swift, 0.2)] },
    ItemDef { name: "Iaitō de l'éclair", cost: 2775.0, from: &[E_IAI, WAKIZASHI], stats: ItemStats { ad: 40.0, mana: 300.0, haste: 20.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 21, fx: &[(IFx::Spellblade, 1.0)] },
    ItemDef { name: "Tetsubō de l'oni", cost: 3100.0, from: &[E_MAILLET, NODACHI], stats: ItemStats { ad: 55.0, hp: 450.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 33, fx: &[(IFx::OnHitHp, 0.03)] },
    ItemDef { name: "Croc du loup blanc", cost: 2600.0, from: &[E_CROCS, MASSETTE], stats: ItemStats { ad: 45.0, hp: 250.0, omni: 0.1, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 5, fx: &[] },
    ItemDef { name: "Lance yari du capitaine", cost: 3075.0, from: &[E_FER, GRIFFE], stats: ItemStats { ad: 50.0, as_pct: 0.2, haste: 10.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 25, fx: &[(IFx::Siege, 0.2)] },
    ItemDef { name: "Sabre des neuf queues", cost: 3125.0, from: &[E_DAISHO, E_CROCS], stats: ItemStats { ad: 65.0, omni: 0.08, haste: 15.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 12, fx: &[(IFx::TrophyAd, 4.0)] },
    ItemDef { name: "Brassards du yokozuna", cost: 2900.0, from: &[E_LUTTEUR, OBI], stats: ItemStats { ad: 30.0, hp: 550.0, tenacity: 0.25, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 22, fx: &[(IFx::HpAd, 0.02)] },
    ItemDef { name: "Kanabō sismique", cost: 3400.0, from: &[E_MAILLET, E_KANABO], stats: ItemStats { ad: 45.0, hp: 400.0, apen: 0.15, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 36, fx: &[(IFx::ActSlow, 0.4)] },
    ItemDef { name: "Lame de la marée", cost: 2800.0, from: &[E_IAI, OBI], stats: ItemStats { ad: 35.0, hp: 350.0, mana: 300.0, haste: 15.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 21, fx: &[(IFx::Spellblade, 0.7), (IFx::ManaAd, 0.02)] },
    ItemDef { name: "Faux du moissonneur d'âmes", cost: 3300.0, from: &[E_SOIF, E_ONO], stats: ItemStats { ad: 55.0, hp: 250.0, lifesteal: 0.1, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 19, fx: &[(IFx::Execute, 0.05)] },
    ItemDef { name: "Wakizashi du duelliste", cost: 2775.0, from: &[E_DAISHO, GRIFFE], stats: ItemStats { ad: 55.0, as_pct: 0.2, haste: 10.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 42, fx: &[(IFx::Rage, 0.04)] },
    ItemDef { name: "Épée du serment brisé", cost: 3100.0, from: &[E_KANABO, CALEBASSE], stats: ItemStats { ad: 50.0, hp: 150.0, lifesteal: 0.08, apen: 0.15, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 0, fx: &[(IFx::Wound, 1.0)] },
    ItemDef { name: "Hallebarde du gardien du pont", cost: 2700.0, from: &[E_ONO, KUSARI], stats: ItemStats { ad: 35.0, hp: 350.0, armor: 40.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 19, fx: &[(IFx::Thorns, 20.0)] },
    ItemDef { name: "Lame du soleil levant", cost: 3525.0, from: &[E_FER, E_MAILLET], stats: ItemStats { ad: 55.0, hp: 350.0, haste: 15.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 12, fx: &[(IFx::Scorch, 15.0)] },
    ItemDef { name: "Glaive de la tempête", cost: 2925.0, from: &[E_FER, RUBAN], stats: ItemStats { ad: 50.0, as_pct: 0.15, ms: 0.06, haste: 10.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 0, fx: &[(IFx::Swift, 0.2)] },
    ItemDef { name: "Masse du mont Fuji", cost: 2900.0, from: &[E_MAILLET, OBI], stats: ItemStats { ad: 25.0, hp: 800.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 36, fx: &[(IFx::HpAd, 0.025)] },
    ItemDef { name: "Kusanagi, lame des herbes", cost: 3325.0, from: &[E_DAISHO, NODACHI], stats: ItemStats { ad: 85.0, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 12, fx: &[(IFx::Giant, 0.15)] },
    ItemDef { name: "Haches jumelles des tengu", cost: 2650.0, from: &[E_ONO, HANKYU], stats: ItemStats { ad: 40.0, hp: 250.0, as_pct: 0.3, ..ZS }, color: [0.9, 0.42, 0.28], tier: 3, class: 0, icon: 42, fx: &[(IFx::OnHit, 25.0)] },
    ItemDef { name: "Yumi du grand archer", cost: 2950.0, from: &[E_YUMI, E_CARQUOIS], stats: ItemStats { ad: 30.0, as_pct: 0.4, crit: 0.25, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Arc de la lune rousse", cost: 3000.0, from: &[E_CARQUOIS, NODACHI], stats: ItemStats { ad: 65.0, crit: 0.25, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[(IFx::CritPower, 0.25)] },
    ItemDef { name: "Arc du frelon géant", cost: 2400.0, from: &[E_FRELON, HANKYU], stats: ItemStats { as_pct: 0.55, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[(IFx::OnHit, 40.0)] },
    ItemDef { name: "Tambours du dieu tonnerre", cost: 2650.0, from: &[E_TAIKO, GRUE], stats: ItemStats { as_pct: 0.35, crit: 0.2, ms: 0.06, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 37, fx: &[(IFx::Energize, 90.0)] },
    ItemDef { name: "Ōyumi à répétition", cost: 3250.0, from: &[E_YUMI, E_FAUCON], stats: ItemStats { ad: 20.0, as_pct: 0.55, crit: 0.15, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 26, fx: &[(IFx::Rage, 0.05)] },
    ItemDef { name: "Flèches du faucon pèlerin", cost: 2975.0, from: &[E_FAUCON, WAKIZASHI], stats: ItemStats { ad: 45.0, as_pct: 0.2, crit: 0.2, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 28, fx: &[(IFx::Swift, 0.15)] },
    ItemDef { name: "Arc de soie écarlate", cost: 3100.0, from: &[E_SOIE, E_CARQUOIS], stats: ItemStats { ad: 40.0, as_pct: 0.15, crit: 0.2, lifesteal: 0.12, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Arc brise-armure", cost: 2550.0, from: &[E_CARQUOIS, OBSIDIENNE], stats: ItemStats { ad: 40.0, crit: 0.2, apen: 0.3, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Pointes du chasseur de démons", cost: 2700.0, from: &[E_BARBELEE, E_CARQUOIS], stats: ItemStats { ad: 35.0, as_pct: 0.15, crit: 0.2, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 25, fx: &[(IFx::Wound, 1.0), (IFx::Giant, 0.08)] },
    ItemDef { name: "Arc du vent d'est", cost: 2800.0, from: &[E_BANDEAU, E_YUGAKE], stats: ItemStats { as_pct: 0.4, crit: 0.2, ms: 0.1, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[(IFx::Momentum, 0.15)] },
    ItemDef { name: "Plume du phénix", cost: 2700.0, from: &[E_YUGAKE, CALEBASSE], stats: ItemStats { ad: 25.0, as_pct: 0.2, crit: 0.2, lifesteal: 0.08, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 28, fx: &[(IFx::Lifeline, 300.0)] },
    ItemDef { name: "Arc tueur de géants", cost: 2675.0, from: &[E_FRELON, WAKIZASHI], stats: ItemStats { ad: 35.0, as_pct: 0.3, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[(IFx::OnHitHp, 0.05)] },
    ItemDef { name: "Arc de givre", cost: 2450.0, from: &[E_YUMI, CORAIL], stats: ItemStats { as_pct: 0.4, hp: 200.0, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[(IFx::Chill, 0.25), (IFx::OnHit, 15.0)] },
    ItemDef { name: "Arquebuse tanegashima", cost: 2775.0, from: &[E_CARQUOIS, WAKIZASHI], stats: ItemStats { ad: 60.0, crit: 0.2, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 28, fx: &[(IFx::Execute, 0.06)] },
    ItemDef { name: "Shuriken du vent hurlant", cost: 2700.0, from: &[E_BANDEAU, E_FRELON], stats: ItemStats { as_pct: 0.45, ms: 0.08, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 24, fx: &[(IFx::Energize, 70.0)] },
    ItemDef { name: "Arc de l'aube", cost: 3150.0, from: &[E_FAUCON, E_YUMI], stats: ItemStats { ad: 25.0, as_pct: 0.6, crit: 0.15, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Lames tournoyantes fūma", cost: 2850.0, from: &[E_YUGAKE, E_TAIKO], stats: ItemStats { as_pct: 0.4, crit: 0.2, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 24, fx: &[(IFx::Swift, 0.2), (IFx::OnHit, 20.0)] },
    ItemDef { name: "Arc des mille grues", cost: 2800.0, from: &[E_CARQUOIS, E_YUGAKE], stats: ItemStats { ad: 20.0, as_pct: 0.15, crit: 0.4, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[] },
    ItemDef { name: "Arc du gardien du sanctuaire", cost: 2700.0, from: &[E_YUMI, SODE], stats: ItemStats { as_pct: 0.4, hp: 200.0, armor: 20.0, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[(IFx::ActShield, 300.0)] },
    ItemDef { name: "Flèche sifflante kabura-ya", cost: 2700.0, from: &[E_BARBELEE, E_BANDEAU], stats: ItemStats { ad: 15.0, as_pct: 0.35, ms: 0.08, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 25, fx: &[(IFx::Wound, 1.0), (IFx::Chill, 0.15)] },
    ItemDef { name: "Arc du crépuscule", cost: 3100.0, from: &[E_SOIE, E_FRELON], stats: ItemStats { ad: 20.0, as_pct: 0.4, lifesteal: 0.1, ..ZS }, color: [0.98, 0.78, 0.3], tier: 3, class: 1, icon: 13, fx: &[(IFx::OnHit, 30.0)] },
    ItemDef { name: "Lame du maître shinobi", cost: 2825.0, from: &[E_SHINOBI, WAKIZASHI], stats: ItemStats { ad: 60.0, leth: 18.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 5, fx: &[] },
    ItemDef { name: "Kusarigama de minuit", cost: 3200.0, from: &[E_KUSARIGAMA, E_SHINOBI], stats: ItemStats { ad: 55.0, leth: 16.0, haste: 15.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 35, fx: &[] },
    ItemDef { name: "Cape du corbeau", cost: 2950.0, from: &[E_CAPE, E_SHINOBI], stats: ItemStats { ad: 45.0, leth: 14.0, mr: 35.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 18, fx: &[(IFx::Lifeline, 250.0)] },
    ItemDef { name: "Griffes du chat fantôme", cost: 3075.0, from: &[E_NEKOTE, WAKIZASHI], stats: ItemStats { ad: 50.0, as_pct: 0.2, leth: 12.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 35, fx: &[(IFx::Swift, 0.2)] },
    ItemDef { name: "Dague du souffle coupé", cost: 2700.0, from: &[E_SHINOBI, AFFUTOIR], stats: ItemStats { ad: 50.0, leth: 15.0, haste: 15.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 5, fx: &[(IFx::Execute, 0.07)] },
    ItemDef { name: "Bombes fumigènes du tengu", cost: 2875.0, from: &[E_FUMEE, WAKIZASHI], stats: ItemStats { ad: 50.0, leth: 12.0, ms: 0.08, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 29, fx: &[(IFx::ActHaste, 0.3)] },
    ItemDef { name: "Venin de fugu concentré", cost: 3000.0, from: &[E_FUGU, E_BARBELEE], stats: ItemStats { ad: 45.0, as_pct: 0.15, leth: 10.0, omni: 0.06, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 20, fx: &[(IFx::Wound, 1.0)] },
    ItemDef { name: "Masque menpō du démon", cost: 3150.0, from: &[E_MENPO, E_SHINOBI], stats: ItemStats { ad: 45.0, hp: 100.0, leth: 12.0, haste: 15.0, tenacity: 0.2, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 41, fx: &[] },
    ItemDef { name: "Ombre du faucheur", cost: 3350.0, from: &[E_KUSARIGAMA, NODACHI], stats: ItemStats { ad: 70.0, leth: 12.0, haste: 10.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 19, fx: &[(IFx::Giant, 0.1)] },
    ItemDef { name: "Fil de la jorōgumo", cost: 3050.0, from: &[E_MAKIBISHI, E_SHINOBI], stats: ItemStats { ad: 45.0, hp: 250.0, leth: 14.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 31, fx: &[(IFx::Chill, 0.25)] },
    ItemDef { name: "Lame de l'éclipse", cost: 3000.0, from: &[E_CAPE, E_CROCS], stats: ItemStats { ad: 45.0, leth: 10.0, mr: 25.0, omni: 0.08, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 12, fx: &[] },
    ItemDef { name: "Dard du mukade", cost: 2850.0, from: &[E_FUGU, OBSIDIENNE], stats: ItemStats { ad: 45.0, leth: 16.0, omni: 0.06, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 25, fx: &[(IFx::OnHitHp, 0.03)] },
    ItemDef { name: "Shuriken à trois lames", cost: 3300.0, from: &[E_NEKOTE, E_FUMEE], stats: ItemStats { ad: 40.0, as_pct: 0.15, leth: 14.0, ms: 0.06, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 24, fx: &[(IFx::Energize, 60.0)] },
    ItemDef { name: "Sabre de l'assassin sans nom", cost: 3175.0, from: &[E_SHINOBI, E_DAISHO], stats: ItemStats { ad: 70.0, leth: 14.0, haste: 12.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 0, fx: &[(IFx::TrophyAd, 5.0)] },
    ItemDef { name: "Wakizashi de la brume", cost: 3200.0, from: &[E_FUMEE, E_MENPO], stats: ItemStats { ad: 35.0, leth: 10.0, ms: 0.08, haste: 15.0, tenacity: 0.2, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 0, fx: &[(IFx::Momentum, 0.2)] },
    ItemDef { name: "Lame fantôme du yūrei", cost: 2650.0, from: &[E_SHINOBI, HANKYU], stats: ItemStats { ad: 45.0, as_pct: 0.25, leth: 12.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 11, fx: &[(IFx::ActFury, 0.5)] },
    ItemDef { name: "Croc de l'orochi", cost: 3550.0, from: &[E_FUGU, E_KUSARIGAMA], stats: ItemStats { ad: 50.0, leth: 12.0, haste: 10.0, omni: 0.06, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 5, fx: &[(IFx::Burn, 0.02)] },
    ItemDef { name: "Lame du vide nocturne", cost: 3350.0, from: &[E_CAPE, E_KUSARIGAMA], stats: ItemStats { ad: 45.0, leth: 12.0, mr: 30.0, haste: 12.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 11, fx: &[(IFx::ActCleanse, 1.0)] },
    ItemDef { name: "Tantō du traître", cost: 2650.0, from: &[E_SHINOBI, GRUE], stats: ItemStats { ad: 45.0, leth: 12.0, crit: 0.2, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 5, fx: &[(IFx::CritPower, 0.15)] },
    ItemDef { name: "Griffes de l'ombre du tigre", cost: 3200.0, from: &[E_NEKOTE, E_CROCS], stats: ItemStats { ad: 45.0, as_pct: 0.15, leth: 10.0, omni: 0.09, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 35, fx: &[] },
    ItemDef { name: "Chaîne du preneur de têtes", cost: 3350.0, from: &[E_KUSARIGAMA, E_MAKIBISHI], stats: ItemStats { ad: 40.0, hp: 250.0, leth: 14.0, haste: 10.0, ..ZS }, color: [0.55, 0.4, 0.75], tier: 3, class: 2, icon: 31, fx: &[(IFx::ActDash, 4.0)] },
    ItemDef { name: "Coiffe du grand onmyōji", cost: 3350.0, from: &[E_GOHEI, GEMME], stats: ItemStats { ap: 130.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 14, fx: &[(IFx::Amp, 0.25)] },
    ItemDef { name: "Bâton du vide étoilé", cost: 3200.0, from: &[E_GIVRE, E_GOHEI], stats: ItemStats { ap: 85.0, mpen_pct: 0.35, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 15, fx: &[] },
    ItemDef { name: "Lanterne des feux follets", cost: 2950.0, from: &[E_BRAISE, E_AMES], stats: ItemStats { ap: 70.0, hp: 400.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 47, fx: &[(IFx::Burn, 0.04)] },
    ItemDef { name: "Orbe de la marée montante", cost: 2800.0, from: &[E_MIROIR, E_CALICE_M], stats: ItemStats { ap: 70.0, mana: 800.0, haste: 15.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 29, fx: &[(IFx::ManaAp, 0.03)] },
    ItemDef { name: "Sablier du temps suspendu", cost: 3050.0, from: &[E_SABLIER, E_GOHEI], stats: ItemStats { ap: 90.0, armor: 40.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 45, fx: &[(IFx::ActStasis, 2.5)] },
    ItemDef { name: "Éventail de la tempête", cost: 2600.0, from: &[E_PLUMES, PERLE], stats: ItemStats { ap: 85.0, ms: 0.1, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 27, fx: &[(IFx::ActNuke, 180.0)] },
    ItemDef { name: "Recueil des mille haïkus", cost: 2850.0, from: &[E_HAIKU, PERLE], stats: ItemStats { ap: 85.0, haste: 30.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 1, fx: &[] },
    ItemDef { name: "Sceptre de givre éternel", cost: 3250.0, from: &[E_AMES, E_GOHEI], stats: ItemStats { ap: 90.0, hp: 350.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 24, fx: &[(IFx::Frost, 0.25)] },
    ItemDef { name: "Talisman du dieu foudre", cost: 3050.0, from: &[E_TALISMAN, PERLE], stats: ItemStats { ap: 85.0, haste: 15.0, mpen: 10.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 37, fx: &[(IFx::Energize, 100.0)] },
    ItemDef { name: "Masque du kitsune blanc", cost: 2900.0, from: &[E_BRAISE, E_GIVRE], stats: ItemStats { ap: 75.0, hp: 250.0, mpen: 12.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 41, fx: &[(IFx::Wound, 1.0)] },
    ItemDef { name: "Voile de la dame des neiges", cost: 3100.0, from: &[E_BRUME, E_GOHEI], stats: ItemStats { ap: 85.0, mr: 45.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 18, fx: &[(IFx::Lifeline, 300.0)] },
    ItemDef { name: "Perle du dragon des mers", cost: 3050.0, from: &[E_MIROIR, GEMME], stats: ItemStats { ap: 110.0, mana: 500.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 29, fx: &[(IFx::Giant, 0.1)] },
    ItemDef { name: "Grimoire des âmes errantes", cost: 2600.0, from: &[E_HAIKU, SUTRA], stats: ItemStats { ap: 60.0, haste: 20.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 1, fx: &[(IFx::Trophy, 12.0)] },
    ItemDef { name: "Bâton du pèlerin céleste", cost: 3050.0, from: &[E_CALICE_M, E_AMES], stats: ItemStats { ap: 65.0, hp: 300.0, mana: 500.0, haste: 10.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 9, fx: &[(IFx::ManaAp, 0.02)] },
    ItemDef { name: "Braise du phénix", cost: 2900.0, from: &[E_BRAISE, E_HAIKU], stats: ItemStats { ap: 75.0, hp: 200.0, haste: 20.0, omni: 0.08, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 28, fx: &[] },
    ItemDef { name: "Miroir de l'autre monde", cost: 2800.0, from: &[E_MIROIR, E_BRUME], stats: ItemStats { ap: 70.0, mana: 400.0, mr: 35.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 22, fx: &[(IFx::ActCleanse, 1.0)] },
    ItemDef { name: "Lame-talisman de l'exorciste", cost: 3100.0, from: &[E_FRELON, E_GOHEI], stats: ItemStats { ap: 80.0, as_pct: 0.35, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 21, fx: &[(IFx::OnHit, 45.0)] },
    ItemDef { name: "Éventail de fer du stratège", cost: 2600.0, from: &[E_PLUMES, E_SABLIER], stats: ItemStats { ap: 70.0, armor: 30.0, ms: 0.08, haste: 10.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 27, fx: &[(IFx::ActShield, 250.0)] },
    ItemDef { name: "Sutra de l'effondrement", cost: 3150.0, from: &[E_GIVRE, GEMME], stats: ItemStats { ap: 105.0, mpen: 15.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 1, fx: &[(IFx::Execute, 0.05)] },
    ItemDef { name: "Lampe du conteur", cost: 3150.0, from: &[E_AMES, E_HAIKU], stats: ItemStats { ap: 70.0, hp: 250.0, haste: 20.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 47, fx: &[(IFx::Scorch, 18.0)] },
    ItemDef { name: "Clochette du passage", cost: 3050.0, from: &[E_PLUMES, E_TALISMAN], stats: ItemStats { ap: 75.0, ms: 0.1, haste: 15.0, mpen: 8.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 31, fx: &[(IFx::Swift, 0.2)] },
    ItemDef { name: "Fléau-encensoir du moine", cost: 3200.0, from: &[E_IAI, E_GOHEI], stats: ItemStats { ap: 80.0, mana: 300.0, haste: 15.0, ..ZS }, color: [0.45, 0.6, 0.98], tier: 3, class: 3, icon: 33, fx: &[(IFx::Spellblade, 0.8)] },
    ItemDef { name: "Armure du shogun de fer", cost: 3100.0, from: &[E_DO, E_KABUTO], stats: ItemStats { hp: 450.0, armor: 80.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 17, fx: &[] },
    ItemDef { name: "Kabuto aux bois de cerf", cost: 2800.0, from: &[E_KABUTO, OBI], stats: ItemStats { hp: 800.0, armor: 30.0, regen: 6.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 43, fx: &[] },
    ItemDef { name: "Carapace du genbu", cost: 2600.0, from: &[E_ECAILLE, E_CHATAIGNE], stats: ItemStats { hp: 200.0, armor: 90.0, regen: 5.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 34, fx: &[(IFx::Thorns, 35.0)] },
    ItemDef { name: "Manteau du grand moine", cost: 3200.0, from: &[E_PELERIN, E_YUREI], stats: ItemStats { hp: 450.0, mr: 75.0, regen: 5.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 4, fx: &[] },
    ItemDef { name: "Cœur de braise du volcan", cost: 2800.0, from: &[E_PIERRE, E_KABUTO], stats: ItemStats { hp: 500.0, armor: 45.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 16, fx: &[(IFx::Scorch, 25.0)] },
    ItemDef { name: "Gantelet du pic gelé", cost: 2600.0, from: &[E_GANTELET, E_DO], stats: ItemStats { armor: 75.0, mana: 400.0, haste: 20.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 21, fx: &[(IFx::Chill, 0.2)] },
    ItemDef { name: "Égide du sanctuaire", cost: 2950.0, from: &[E_EGIDE, E_PELERIN], stats: ItemStats { hp: 350.0, mr: 70.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 22, fx: &[(IFx::Lifeline, 400.0)] },
    ItemDef { name: "Masque du gardien komainu", cost: 3000.0, from: &[E_BRASSARD, E_KABUTO], stats: ItemStats { hp: 550.0, armor: 50.0, regen: 4.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 41, fx: &[(IFx::Guard, 12.0)] },
    ItemDef { name: "Ceinture du grand yokozuna", cost: 3000.0, from: &[E_SUMO, OBI], stats: ItemStats { hp: 1000.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 3, fx: &[(IFx::HpAd, 0.015)] },
    ItemDef { name: "Armure d'os du gashadokuro", cost: 2800.0, from: &[E_CHATAIGNE, E_SUMO], stats: ItemStats { hp: 600.0, armor: 45.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 17, fx: &[(IFx::Thorns, 30.0), (IFx::Wound, 1.0)] },
    ItemDef { name: "Capuche du yūrei errant", cost: 2850.0, from: &[E_YUREI, E_EGIDE], stats: ItemStats { hp: 500.0, mr: 55.0, tenacity: 0.2, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 18, fx: &[] },
    ItemDef { name: "Plume du phénix immortel", cost: 2875.0, from: &[E_DO, WAKIZASHI], stats: ItemStats { ad: 40.0, armor: 55.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 28, fx: &[(IFx::Revive, 1.0)] },
    ItemDef { name: "Bouclier-miroir de la kami", cost: 2800.0, from: &[E_PELERIN, E_GANTELET], stats: ItemStats { armor: 30.0, mr: 65.0, mana: 300.0, haste: 15.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 22, fx: &[(IFx::ActShield, 350.0)] },
    ItemDef { name: "Tambour de guerre du clan", cost: 2950.0, from: &[E_NOBORI, E_KABUTO], stats: ItemStats { hp: 500.0, armor: 40.0, haste: 15.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 37, fx: &[(IFx::Aura, 15.0)] },
    ItemDef { name: "Pavois du mur de bambou", cost: 3000.0, from: &[E_BRASSARD, E_ECAILLE], stats: ItemStats { hp: 250.0, armor: 80.0, regen: 6.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 22, fx: &[(IFx::Guard, 15.0)] },
    ItemDef { name: "Cuirasse d'écailles de koï", cost: 3000.0, from: &[E_YUREI, E_DO], stats: ItemStats { hp: 350.0, armor: 55.0, mr: 35.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 17, fx: &[] },
    ItemDef { name: "Pierre de la montagne sacrée", cost: 3300.0, from: &[E_SUMO, E_ECAILLE], stats: ItemStats { hp: 650.0, armor: 50.0, regen: 5.0, tenacity: 0.2, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 34, fx: &[] },
    ItemDef { name: "Sode du démon rouge", cost: 2700.0, from: &[E_KABUTO, MASSETTE], stats: ItemStats { ad: 25.0, hp: 500.0, armor: 30.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 22, fx: &[(IFx::HpAd, 0.02)] },
    ItemDef { name: "Manteau de neige du yamabushi", cost: 2700.0, from: &[E_PELERIN, GOURDE], stats: ItemStats { hp: 200.0, mr: 70.0, haste: 15.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 4, fx: &[(IFx::Momentum, 0.12)] },
    ItemDef { name: "Chaînes de l'enclume", cost: 2600.0, from: &[E_DO, E_CHATAIGNE], stats: ItemStats { armor: 100.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 31, fx: &[(IFx::ActSlow, 0.5)] },
    ItemDef { name: "Voile de l'esprit du marais", cost: 2900.0, from: &[E_YUREI, E_BRUME], stats: ItemStats { ap: 30.0, hp: 350.0, mr: 60.0, omni: 0.06, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 18, fx: &[] },
    ItemDef { name: "Gardien de jade", cost: 2750.0, from: &[E_EGIDE, E_BRASSARD], stats: ItemStats { hp: 450.0, armor: 25.0, mr: 30.0, regen: 4.0, ..ZS }, color: [0.5, 0.78, 0.55], tier: 3, class: 4, icon: 22, fx: &[(IFx::Guard, 10.0)] },
    ItemDef { name: "Encensoir des ancêtres", cost: 2500.0, from: &[E_ENCENSOIR, E_KAGURA], stats: ItemStats { ap: 45.0, hp: 200.0, haste: 15.0, mregen: 5.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 15, fx: &[(IFx::ActHeal, 200.0)] },
    ItemDef { name: "Bannière du clan uni", cost: 2750.0, from: &[E_NOBORI, E_KAGURA], stats: ItemStats { hp: 350.0, armor: 25.0, haste: 20.0, mregen: 2.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 46, fx: &[(IFx::Aura, 18.0)] },
    ItemDef { name: "Bol à thé de la sérénité", cost: 2300.0, from: &[E_BOL, E_ENCENSOIR], stats: ItemStats { ap: 40.0, mr: 40.0, haste: 20.0, mregen: 6.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 20, fx: &[(IFx::ActCleanse, 1.0)] },
    ItemDef { name: "Grelots de la danse kagura", cost: 2650.0, from: &[E_KAGURA, E_PLUMES], stats: ItemStats { ap: 45.0, hp: 200.0, ms: 0.1, haste: 15.0, mregen: 2.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 31, fx: &[(IFx::ActHaste, 0.25)] },
    ItemDef { name: "Lanterne du passeur", cost: 2900.0, from: &[E_KAGURA, E_KABUTO], stats: ItemStats { hp: 550.0, armor: 25.0, haste: 15.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 47, fx: &[(IFx::ActShield, 300.0)] },
    ItemDef { name: "Sceau du gardien des portes", cost: 2700.0, from: &[E_NOBORI, E_EGIDE], stats: ItemStats { hp: 400.0, armor: 20.0, mr: 30.0, haste: 10.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 44, fx: &[(IFx::Aura, 12.0)] },
    ItemDef { name: "Carillon du vent fūrin", cost: 2450.0, from: &[E_ENCENSOIR, E_PLUMES], stats: ItemStats { ap: 55.0, ms: 0.1, haste: 15.0, mregen: 4.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 31, fx: &[(IFx::Swift, 0.15)] },
    ItemDef { name: "Bourse du marchand ambulant", cost: 2100.0, from: &[E_KAGURA, CORAIL], stats: ItemStats { hp: 400.0, haste: 15.0, mregen: 2.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 39, fx: &[(IFx::Income, 4.0)] },
    ItemDef { name: "Balance du prêteur", cost: 2400.0, from: &[E_KAGURA, GOURDE], stats: ItemStats { hp: 300.0, haste: 20.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 39, fx: &[(IFx::Bounty, 3.0), (IFx::Income, 3.0)] },
    ItemDef { name: "Rouleau du stratège", cost: 2600.0, from: &[E_ENCENSOIR, E_HAIKU], stats: ItemStats { ap: 60.0, haste: 30.0, mregen: 4.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 1, fx: &[] },
    ItemDef { name: "Shimenawa de protection", cost: 3050.0, from: &[E_NOBORI, E_PELERIN], stats: ItemStats { hp: 250.0, armor: 20.0, mr: 60.0, haste: 10.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 31, fx: &[(IFx::Aura, 15.0)] },
    ItemDef { name: "Sifflet du montagnard", cost: 2300.0, from: &[E_KAGURA, RUBAN], stats: ItemStats { hp: 200.0, as_pct: 0.15, ms: 0.08, haste: 15.0, mregen: 2.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 23, fx: &[(IFx::ActFury, 0.4)] },
    ItemDef { name: "Clochette de purification", cost: 2500.0, from: &[E_BOL, E_KAGURA], stats: ItemStats { hp: 200.0, mr: 35.0, haste: 20.0, mregen: 6.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 31, fx: &[(IFx::ActHeal, 250.0)] },
    ItemDef { name: "Éventail de commandement gunbai", cost: 2725.0, from: &[E_NOBORI, WAKIZASHI], stats: ItemStats { ad: 30.0, hp: 250.0, armor: 20.0, haste: 15.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 27, fx: &[(IFx::Aura, 10.0), (IFx::Siege, 0.2)] },
    ItemDef { name: "Miroir du présage", cost: 2600.0, from: &[E_BOL, E_MIROIR], stats: ItemStats { ap: 45.0, mana: 400.0, mr: 30.0, haste: 15.0, mregen: 5.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 22, fx: &[(IFx::ManaFlow, 6.0)] },
    ItemDef { name: "Gourde du brasseur", cost: 2200.0, from: &[E_ENCENSOIR, GOURDE], stats: ItemStats { ap: 35.0, hp: 250.0, haste: 20.0, mregen: 4.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 20, fx: &[] },
    ItemDef { name: "Tambourin du festival", cost: 2700.0, from: &[E_KAGURA, E_BANDEAU], stats: ItemStats { hp: 200.0, as_pct: 0.2, ms: 0.1, haste: 15.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 37, fx: &[(IFx::Swift, 0.25)] },
    ItemDef { name: "Poupée teru-teru-bōzu", cost: 2500.0, from: &[E_ENCENSOIR, E_BRUME], stats: ItemStats { ap: 55.0, mr: 35.0, haste: 10.0, mregen: 4.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 18, fx: &[(IFx::Lifeline, 250.0)] },
    ItemDef { name: "Filet du pêcheur d'âmes", cost: 2950.0, from: &[E_NOBORI, E_MAKIBISHI], stats: ItemStats { ad: 15.0, hp: 400.0, armor: 20.0, leth: 6.0, haste: 10.0, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 31, fx: &[(IFx::Chill, 0.3)] },
    ItemDef { name: "Pierre à souhaits du temple", cost: 2450.0, from: &[E_BOL, E_EGIDE], stats: ItemStats { hp: 250.0, mr: 55.0, haste: 15.0, mregen: 4.0, tenacity: 0.2, ..ZS }, color: [0.4, 0.82, 0.8], tier: 3, class: 5, icon: 34, fx: &[(IFx::Guard, 8.0)] },
];
