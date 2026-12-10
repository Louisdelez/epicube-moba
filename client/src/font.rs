//! Polices de l'interface : glyphes vectoriels rastérisés dans un atlas au démarrage.
use std::collections::HashMap;
use std::sync::OnceLock;

pub const ATLAS: usize = 2048;
pub const MIPS: usize = 4;
pub const BODY: usize = 0;
pub const TITLE: usize = 1;
const RASTER: [f32; 2] = [44.0, 76.0];
const PAD: usize = 6;

/// Glyphe : coordonnées de texture et métriques rapportées à une taille de 1.
#[derive(Clone, Copy)]
pub struct Glyph {
    pub uv: [f32; 4],
    pub off: [f32; 2],
    pub size: [f32; 2],
    pub adv: f32,
}

pub struct Fonts {
    /// Niveaux de mipmap (taille, pixels 8 bits).
    pub levels: Vec<(usize, Vec<u8>)>,
    pub glyphs: [HashMap<char, Glyph>; 2],
    /// Hauteur des capitales, pour une taille de 1.
    pub cap: [f32; 2],
}

fn build() -> Fonts {
    let data: [&[u8]; 2] = [include_bytes!("../../assets/polices/EpicubeMoba-Bold.ttf"), include_bytes!("../../assets/polices/EpicubeMoba-ExtraBold.ttf")];
    let mut chars: Vec<char> = (32u32..=126).chain(160..=255).filter_map(char::from_u32).collect();
    chars.extend("ŒœŒ–—‘’“”•…↑→★霜道店設定勝利敗北一時停止戦績桜神社".chars());
    let mut px = vec![0u8; ATLAS * ATLAS];
    let mut glyphs = [HashMap::new(), HashMap::new()];
    let mut cap = [0.72f32; 2];
    let (mut x, mut y, mut row_h) = (PAD, PAD, 0usize);
    for f in 0..2 {
        let font = fontdue::Font::from_bytes(data[f], fontdue::FontSettings::default()).expect("police");
        let size = RASTER[f];
        for &ch in &chars {
            if ch != ' ' && font.lookup_glyph_index(ch) == 0 {
                continue;
            }
            let (m, bitmap) = font.rasterize(ch, size);
            if x + m.width + PAD > ATLAS {
                x = PAD;
                y += row_h + PAD;
                row_h = 0;
            }
            if y + m.height + PAD > ATLAS {
                break;
            }
            for r in 0..m.height {
                px[(y + r) * ATLAS + x..(y + r) * ATLAS + x + m.width].copy_from_slice(&bitmap[r * m.width..(r + 1) * m.width]);
            }
            let a = ATLAS as f32;
            // Marge d'un pixel autour du glyphe pour le filtrage.
            glyphs[f].insert(
                ch,
                Glyph {
                    uv: [(x as f32 - 1.0) / a, (y as f32 - 1.0) / a, (x + m.width + 1) as f32 / a, (y + m.height + 1) as f32 / a],
                    off: [(m.xmin as f32 - 1.0) / size, -(m.ymin as f32 + m.height as f32 + 1.0) / size],
                    size: [(m.width as f32 + 2.0) / size, (m.height as f32 + 2.0) / size],
                    adv: m.advance_width / size,
                },
            );
            if ch == 'H' {
                cap[f] = m.height as f32 / size;
            }
            x += m.width + PAD;
            row_h = row_h.max(m.height);
        }
        x = PAD;
        y += row_h + PAD;
        row_h = 0;
    }
    let mut levels = vec![(ATLAS, px)];
    for _ in 1..MIPS {
        let (s, prev) = levels.last().unwrap();
        let h = s / 2;
        let mut next = vec![0u8; h * h];
        for yy in 0..h {
            for xx in 0..h {
                let g = |dx: usize, dy: usize| prev[(yy * 2 + dy) * s + xx * 2 + dx] as u32;
                next[yy * h + xx] = ((g(0, 0) + g(1, 0) + g(0, 1) + g(1, 1) + 2) / 4) as u8;
            }
        }
        levels.push((h, next));
    }
    Fonts { levels, glyphs, cap }
}

pub fn fonts() -> &'static Fonts {
    static F: OnceLock<Fonts> = OnceLock::new();
    F.get_or_init(build)
}

/// Largeur d'un texte à la taille donnée.
pub fn width(font: usize, txt: &str, size: f32) -> f32 {
    let f = fonts();
    txt.chars().map(|c| f.glyphs[font].get(&c).or_else(|| f.glyphs[font].get(&'?')).map_or(0.3, |g| g.adv)).sum::<f32>() * size
}
