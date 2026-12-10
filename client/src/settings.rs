//! Paramètres du joueur, enregistrés dans `parametres.cfg`.

pub const UI_SCALES: [f32; 5] = [0.8, 0.9, 1.0, 1.1, 1.25];
pub const PAN_SPEEDS: [f32; 5] = [0.5, 0.75, 1.0, 1.5, 2.0];
pub const RENDER_SCALES: [f32; 5] = [0.5, 0.6, 0.75, 0.85, 1.0];
const FILE: &str = "parametres.cfg";

#[derive(Clone)]
pub struct Settings {
    pub fullscreen: bool,
    pub shadows: bool,
    pub bloom: bool,
    pub outlines: bool,
    pub lock_cam: bool,
    pub show_fps: bool,
    pub ui_scale: usize,
    pub pan: usize,
    /// Résolution de rendu de la scène 3D (indice dans RENDER_SCALES).
    pub render: usize,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { fullscreen: false, shadows: true, bloom: true, outlines: true, lock_cam: true, show_fps: true, ui_scale: 2, pan: 2, render: 2 }
    }
}

impl Settings {
    pub fn load() -> Settings {
        let mut s = Settings::default();
        let Ok(txt) = std::fs::read_to_string(crate::base_dir().join(FILE)) else { return s };
        for line in txt.lines() {
            let Some((k, v)) = line.split_once('=') else { continue };
            let (k, v) = (k.trim(), v.trim());
            let b = v == "1" || v == "oui";
            let n = v.parse::<usize>().unwrap_or(2).min(4);
            match k {
                "plein_ecran" => s.fullscreen = b,
                "ombres" => s.shadows = b,
                "lueurs" => s.bloom = b,
                "contours" => s.outlines = b,
                "camera_verrouillee" => s.lock_cam = b,
                "afficher_fps" => s.show_fps = b,
                "taille_interface" => s.ui_scale = n,
                "defilement" => s.pan = n,
                "resolution_rendu" => s.render = n,
                _ => {}
            }
        }
        s
    }

    pub fn save(&self) {
        let b = |v: bool| if v { 1 } else { 0 };
        let txt = format!(
            "plein_ecran={}\nombres={}\nlueurs={}\ncontours={}\ncamera_verrouillee={}\nafficher_fps={}\ntaille_interface={}\ndefilement={}\nresolution_rendu={}\n",
            b(self.fullscreen),
            b(self.shadows),
            b(self.bloom),
            b(self.outlines),
            b(self.lock_cam),
            b(self.show_fps),
            self.ui_scale,
            self.pan,
            self.render
        );
        let _ = std::fs::write(crate::base_dir().join(FILE), txt);
    }

    /// Interrupteurs, dans l'ordre d'affichage.
    pub fn toggles(&mut self) -> [(&'static str, &'static str, &mut bool); 6] {
        [
            ("Plein écran", "Occupe tout l'écran, sans bordure.", &mut self.fullscreen),
            ("Ombres", "Ombres portées du soleil.", &mut self.shadows),
            ("Lueurs", "Halo autour des lumières et des sorts.", &mut self.bloom),
            ("Contours à l'encre", "Trait de dessin autour des personnages et du décor.", &mut self.outlines),
            ("Caméra verrouillée au départ", "La caméra suit votre champion (Y pour changer en jeu).", &mut self.lock_cam),
            ("Afficher FPS et ping", "Images par seconde et latence, en haut à droite.", &mut self.show_fps),
        ]
    }
}
