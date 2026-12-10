//! Client Epicube MOBA : fenêtre, entrées, rendu.
// Sous Windows, pas de console noire à côté de la fenêtre du jeu (version publiée).
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]
mod font;
mod gfx;
mod hud;
mod mesh;
mod scene;
mod settings;
mod texgen;
mod ui;
mod view;

/// Dossier des fichiers du jeu : celui de l'exécutable dans une version publiée (il contient
/// `assets`), sinon le dossier courant (développement avec `cargo run`).
pub fn base_dir() -> std::path::PathBuf {
    if let Some(dir) = std::env::current_exe().ok().and_then(|e| e.parent().map(|p| p.to_path_buf())) {
        if dir.join("assets").is_dir() {
            return dir;
        }
    }
    std::path::PathBuf::from(".")
}

/// Serveur de partie lancé par le jeu lui-même pour jouer seul contre les bots.
struct LocalServer {
    child: std::process::Child,
    addr: String,
}

impl LocalServer {
    /// Démarre `epicube-moba-server` (installé à côté du jeu) sur un port libre.
    fn start() -> Option<LocalServer> {
        let exe = std::env::current_exe().ok()?;
        let bin = exe.parent()?.join(format!("epicube-moba-server{}", std::env::consts::EXE_SUFFIX));
        if !bin.is_file() {
            return None;
        }
        let port = std::net::TcpListener::bind("127.0.0.1:0").ok()?.local_addr().ok()?.port();
        let mut cmd = std::process::Command::new(bin);
        cmd.args(["--solo", "--port", &port.to_string()]).stdin(std::process::Stdio::null()).stdout(std::process::Stdio::null());
        #[cfg(windows)]
        {
            use std::os::windows::process::CommandExt;
            cmd.creation_flags(0x0800_0000); // CREATE_NO_WINDOW
        }
        let child = cmd.spawn().ok()?;
        Some(LocalServer { child, addr: format!("127.0.0.1:{}", port) })
    }
}

impl Drop for LocalServer {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

use glam::{Mat4, Vec2, Vec3};
use shared::proto::*;
use std::sync::Arc;
use std::time::Instant;
use view::{Net, View};
use winit::dpi::LogicalSize;
use winit::event::{ElementState, Event, MouseButton, MouseScrollDelta, WindowEvent};
use winit::event_loop::{ControlFlow, EventLoop};
use winit::keyboard::{Key, KeyCode, NamedKey, PhysicalKey};
use winit::platform::modifier_supplement::KeyEventExtModifierSupplement;
use winit::window::{Fullscreen, WindowBuilder};

#[derive(PartialEq)]
enum Screen {
    Select,
    Waiting,
    Playing,
}

struct App {
    screen: Screen,
    selected: usize,
    addr: String,
    /// Adresse donnée par --addr : on rejoint ce serveur au lieu d'en lancer un.
    remote: bool,
    local: Option<LocalServer>,
    status: String,
    net: Option<Net>,
    view: View,
    cam: Vec2,
    zoom: f32,
    locked: bool,
    mouse: Vec2,
    ctrl: bool,
    shop_open: bool,
    pan: [bool; 4],
    time: f32,
    vp: Mat4,
    hover: Option<u32>,
    range_ring: Option<f32>,
    sel_map: usize,
    fps: f32,
    fps_frames: u32,
    fps_t: f32,
    ping_ms: f32,
    ping_sent: Option<(u32, Instant)>,
    ping_t: f32,
    ping_id: u32,
    start_zoom: f32,
    start_cam: Option<Vec2>,
    cfg: settings::Settings,
    ward_aim: bool,
    pause: bool,
    settings_open: bool,
    score: bool,
    shop_sel: u8,
    shop_tab: u8,
    shop_class: u8,
    shop_page: usize,
    wheel_t: f32,
    lclick: bool,
    rclick: bool,
    ui_hot: bool,
    dpi: f32,
    t_cpu: f32,
    cur_map: u8,
    pending_static: Option<u8>,
    // Mode capture (tests)
    shot: Option<String>,
    shot_after: f32,
    shot_menu: bool,
    auto_t: f32,
    frames: u32,
}

impl App {
    fn send(&mut self, msg: ClientMsg) {
        if let Some(n) = &mut self.net {
            n.send(&msg);
        }
    }

    fn join(&mut self) {
        if self.screen != Screen::Select {
            return;
        }
        // Seul : le jeu lance son propre serveur, avec des bots aux autres places.
        let mut tries = 1;
        if !self.remote {
            self.local = None;
            if let Some(s) = LocalServer::start() {
                self.addr = s.addr.clone();
                self.local = Some(s);
                tries = 40;
            }
        }
        let mut res = Net::connect(&self.addr, self.selected as u8, self.sel_map as u8);
        while res.is_err() && tries > 1 {
            tries -= 1;
            std::thread::sleep(std::time::Duration::from_millis(100));
            res = Net::connect(&self.addr, self.selected as u8, self.sel_map as u8);
        }
        match res {
            Ok(n) => {
                self.net = Some(n);
                self.screen = Screen::Waiting;
                self.status.clear();
            }
            Err(e) => self.status = format!("Connexion impossible à {} ({})", self.addr, e.kind()),
        }
    }

    fn to_menu(&mut self, status: &str) {
        self.net = None;
        self.local = None;
        self.screen = Screen::Select;
        self.status = status.to_string();
        self.shop_open = false;
        self.ward_aim = false;
        self.pause = false;
        self.settings_open = false;
        self.score = false;
        self.view = View::new(0, 0);
        self.pending_static = Some(0);
    }

    fn poll_net(&mut self) {
        let mut msgs = Vec::new();
        if let Some(n) = &self.net {
            while let Ok(m) = n.rx.try_recv() {
                msgs.push(m);
            }
        }
        for m in msgs {
            match m {
                Some(ServerMsg::Welcome { slot, map }) => {
                    self.view = View::new(slot as usize, map);
                    self.pending_static = Some(map);
                }
                Some(ServerMsg::Start { .. }) => {
                    self.screen = Screen::Playing;
                    self.cam = self.view.map.fountains[self.view.team.min(1)];
                    self.locked = self.cfg.lock_cam;
                    self.zoom = self.start_zoom;
                    if let Some(c) = self.start_cam {
                        self.cam = c;
                        self.locked = false;
                    }
                }
                Some(ServerMsg::Snap(s)) => self.view.apply(s),
                Some(ServerMsg::Pong(id)) => {
                    if let Some((sent, at)) = self.ping_sent {
                        if sent == id {
                            let ms = at.elapsed().as_secs_f32() * 1000.0;
                            self.ping_ms = if self.ping_ms < 0.0 { ms } else { self.ping_ms * 0.6 + ms * 0.4 };
                            self.ping_sent = None;
                        }
                    }
                }
                None => {
                    if self.view.winner.is_some() {
                        self.net = None;
                    } else {
                        self.to_menu("Connexion au serveur perdue.");
                    }
                    break;
                }
            }
        }
    }

    fn camera(&self, aspect: f32) -> (Mat4, Vec3) {
        let t = Vec3::new(self.cam.x, 0.0, self.cam.y);
        let eye = t + Vec3::new(0.0, 19.0, 13.0) * self.zoom;
        let view = Mat4::look_at_rh(eye, t, Vec3::Y);
        let proj = Mat4::perspective_rh(38f32.to_radians(), aspect, 1.0, 400.0);
        (proj * view, eye)
    }

    /// Point du sol sous le curseur.
    fn pick(&self, w: f32, h: f32) -> Vec2 {
        let inv = self.vp.inverse();
        let nx = self.mouse.x / w * 2.0 - 1.0;
        let ny = 1.0 - self.mouse.y / h * 2.0;
        let a = inv.project_point3(Vec3::new(nx, ny, 0.0));
        let b = inv.project_point3(Vec3::new(nx, ny, 1.0));
        let d = b - a;
        if d.y.abs() < 1e-6 {
            return self.cam;
        }
        let t = -a.y / d.y;
        Vec2::new(a.x + d.x * t, a.z + d.z * t)
    }

    fn update(&mut self, dt: f32, w: f32, h: f32) {
        self.time += dt;
        self.frames += 1;
        // Images par seconde, moyennées sur une demi-seconde
        self.fps_frames += 1;
        self.fps_t += dt;
        if self.fps_t >= 0.5 {
            self.fps = self.fps_frames as f32 / self.fps_t;
            self.fps_frames = 0;
            self.fps_t = 0.0;
        }
        // Mesure de latence une fois par seconde
        self.ping_t -= dt;
        if self.ping_t <= 0.0 && self.net.is_some() {
            self.ping_t = 1.0;
            self.ping_id = self.ping_id.wrapping_add(1);
            self.ping_sent = Some((self.ping_id, Instant::now()));
            let id = self.ping_id;
            self.send(ClientMsg::Ping(id));
        }
        self.poll_net();
        if self.shot.is_some() && !self.shot_menu && self.screen == Screen::Select && self.frames == 5 {
            self.join();
        }
        match self.screen {
            Screen::Playing => {
                self.view.update(dt);
                if self.shot.is_some() {
                    self.auto_t -= dt;
                    if self.auto_t <= 0.0 {
                        self.auto_t = 1.0;
                        for s in 0..4 {
                            self.send(ClientMsg::Level { slot: s });
                        }
                        if let Some(p) = self.view.my_unit().map(|u| u.pos) {
                            self.send(ClientMsg::Ward { x: p.x + 3.0, z: p.y + 2.0 });
                        }
                        self.send(ClientMsg::AttackMove { x: 0.0, z: 1.0 });
                    }
                }
                let me = self.view.my_unit().map(|u| u.pos);
                if self.locked {
                    if let Some(p) = me {
                        self.cam += (p - self.cam) * (1.0 - (-dt * 12.0).exp());
                    }
                } else {
                    let sp = 28.0 * self.zoom * dt * settings::PAN_SPEEDS[self.cfg.pan];
                    // Curseur hors de la fenêtre : pas de défilement par les bords.
                    let m = if self.mouse.x < 0.0 || self.mouse.y < 0.0 { Vec2::new(w * 0.5, h * 0.5) } else { self.mouse };
                    if self.pan[0] || m.x < 4.0 {
                        self.cam.x -= sp;
                    }
                    if self.pan[1] || m.x > w - 4.0 {
                        self.cam.x += sp;
                    }
                    if self.pan[2] || m.y < 4.0 {
                        self.cam.y -= sp;
                    }
                    if self.pan[3] || m.y > h - 4.0 {
                        self.cam.y += sp;
                    }
                    self.cam = self.cam.clamp(self.view.map.min, self.view.map.max);
                }
                // Ennemi sous le curseur
                self.hover = None;
                if !self.ui_hot {
                    let p = self.pick(w, h);
                    let mut bd = f32::MAX;
                    for u in self.view.units.values() {
                        if !u.alive() || u.s.team as usize == self.view.team || !u.has(F_TARGETABLE) {
                            continue;
                        }
                        let d = u.pos.distance(p) - scene::u_radius(u.s.kind);
                        if d < 0.7 && d < bd {
                            bd = d;
                            self.hover = Some(u.s.id);
                        }
                    }
                }
            }
            _ => {
                self.cam = Vec2::new((self.time * 0.07).sin() * 38.0, 0.0);
                self.zoom = 1.25;
            }
        }
    }

    fn key(&mut self, key: Key, phys: PhysicalKey, pressed: bool, w: f32, h: f32) {
        let arrow = match &key {
            Key::Named(NamedKey::ArrowLeft) => Some(0),
            Key::Named(NamedKey::ArrowRight) => Some(1),
            Key::Named(NamedKey::ArrowUp) => Some(2),
            Key::Named(NamedKey::ArrowDown) => Some(3),
            _ => None,
        };
        if let Some(a) = arrow {
            self.pan[a] = pressed;
        }
        if key == Key::Named(NamedKey::Tab) && self.screen == Screen::Playing {
            self.score = pressed;
            return;
        }
        if !pressed {
            return;
        }
        match self.screen {
            Screen::Select if self.settings_open => {
                if key == Key::Named(NamedKey::Escape) {
                    self.settings_open = false;
                    self.cfg.save();
                }
            }
            Screen::Select => match key {
                Key::Named(NamedKey::ArrowLeft) => self.selected = (self.selected + 3) % 4,
                Key::Named(NamedKey::ArrowRight) => self.selected = (self.selected + 1) % 4,
                Key::Named(NamedKey::ArrowUp) | Key::Named(NamedKey::Tab) => self.sel_map = (self.sel_map + shared::map::MAP_COUNT - 1) % shared::map::MAP_COUNT,
                Key::Named(NamedKey::ArrowDown) => self.sel_map = (self.sel_map + 1) % shared::map::MAP_COUNT,
                Key::Named(NamedKey::Enter) => self.join(),
                _ => {}
            },
            Screen::Waiting => {
                if key == Key::Named(NamedKey::Escape) {
                    self.to_menu("");
                }
            }
            Screen::Playing => {
                if self.view.winner.is_some() {
                    if key == Key::Named(NamedKey::Enter) {
                        self.to_menu("");
                    }
                    return;
                }
                if key == Key::Named(NamedKey::Escape) {
                    if self.ward_aim {
                        self.ward_aim = false;
                    } else if self.settings_open {
                        self.settings_open = false;
                        self.cfg.save();
                    } else if self.shop_open {
                        self.shop_open = false;
                    } else {
                        self.pause = !self.pause;
                    }
                    return;
                }
                if self.pause {
                    return;
                }
                let aim = self.pick(w, h);
                if phys == PhysicalKey::Code(KeyCode::Digit4) {
                    self.send(ClientMsg::Ward { x: aim.x, z: aim.y });
                    self.ward_aim = false;
                    return;
                }
                for (nth, code) in [KeyCode::Digit2, KeyCode::Digit3].into_iter().enumerate() {
                    if phys == PhysicalKey::Code(code) {
                        // Objets à effet actif, dans l'ordre de l'inventaire.
                        let slot = self.view.me().items.iter().enumerate().filter(|(_, &it)| shared::defs::ITEMS.get(it as usize).map_or(false, |d| d.active().is_some())).map(|(k, _)| k).nth(nth);
                        if let Some(slot) = slot {
                            self.send(ClientMsg::UseItem { slot: slot as u8, x: aim.x, z: aim.y });
                        }
                        return;
                    }
                }
                if phys == PhysicalKey::Code(KeyCode::Digit1) {
                    self.send(ClientMsg::UsePotion);
                    return;
                }
                match key {
                    Key::Named(NamedKey::Space) => {
                        if let Some(u) = self.view.my_unit() {
                            self.cam = u.pos;
                        }
                    }
                    Key::Character(s) => {
                        let s = s.to_lowercase();
                        let slot = match s.as_str() {
                            "q" => Some(0u8),
                            "w" => Some(1),
                            "e" => Some(2),
                            "r" => Some(3),
                            _ => None,
                        };
                        if let Some(slot) = slot {
                            if self.ctrl {
                                self.send(ClientMsg::Level { slot });
                            } else {
                                self.send(ClientMsg::Cast { slot, x: aim.x, z: aim.y });
                            }
                            return;
                        }
                        match s.as_str() {
                            "d" => self.send(ClientMsg::Summoner { slot: 0, x: aim.x, z: aim.y }),
                            "f" => self.send(ClientMsg::Summoner { slot: 1, x: aim.x, z: aim.y }),
                            "b" => self.send(ClientMsg::Recall),
                            "s" => self.send(ClientMsg::Stop),
                            "a" => self.send(ClientMsg::AttackMove { x: aim.x, z: aim.y }),
                            "p" => self.shop_open = !self.shop_open,
                            "y" => self.locked = !self.locked,
                            _ => {}
                        }
                    }
                    _ => {}
                }
            }
        }
    }

    /// Clic droit dans le monde : attaque de la cible survolée ou déplacement.
    fn world_click(&mut self, w: f32, h: f32) {
        let p = self.pick(w, h);
        if let Some(id) = self.hover {
            self.send(ClientMsg::Attack { id });
            self.view.fx.push(view::FxV { kind: FxKind::Ring, a: p, b: p, radius: 0.9, color: [1.0, 0.3, 0.25], t: 0.0, dur: 0.35 });
        } else {
            self.send(ClientMsg::Move { x: p.x, z: p.y });
            self.view.fx.push(view::FxV { kind: FxKind::Ring, a: p, b: p, radius: 0.8, color: [0.4, 1.0, 0.5], t: 0.0, dur: 0.35 });
        }
    }
}

/// Sur macOS, le chargeur Vulkan installé par Homebrew n'est pas dans le chemin de
/// recherche par défaut : on relance le programme avec le bon chemin de bibliothèques.
#[cfg(target_os = "macos")]
fn ensure_vulkan_path() {
    use std::os::unix::process::CommandExt;
    if std::env::var_os("EPICUBE_MOBA_VK").is_some() {
        return;
    }
    let dirs: Vec<&str> = ["/usr/local/lib", "/opt/homebrew/lib"].into_iter().filter(|d| std::path::Path::new(d).join("libvulkan.dylib").exists()).collect();
    if dirs.is_empty() {
        return;
    }
    let mut path = dirs.join(":");
    if let Ok(old) = std::env::var("DYLD_FALLBACK_LIBRARY_PATH") {
        path = format!("{}:{}", old, path);
    }
    if let Ok(exe) = std::env::current_exe() {
        let _ = std::process::Command::new(exe).args(std::env::args_os().skip(1)).env("DYLD_FALLBACK_LIBRARY_PATH", path).env("EPICUBE_MOBA_VK", "1").exec();
    }
}

#[cfg(not(target_os = "macos"))]
fn ensure_vulkan_path() {}

fn main() {
    ensure_vulkan_path();
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let val = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();
    if has("--export-assets") {
        let dir = std::path::PathBuf::from(val("--export-assets").filter(|d| !d.starts_with("--")).unwrap_or_else(|| "assets".to_string()));
        mesh::export_obj(&dir.join("modeles")).expect("export des modèles");
        texgen::export(&dir.join("textures")).expect("export des textures");
        println!("Assets exportés dans {}", dir.display());
        return;
    }
    let addr = val("--addr").unwrap_or_else(|| format!("127.0.0.1:{}", DEFAULT_PORT));

    let event_loop = EventLoop::new().expect("boucle d'événements");
    event_loop.set_control_flow(ControlFlow::Poll);
    let window = Arc::new(
        WindowBuilder::new()
            .with_title("Epicube MOBA")
            .with_inner_size(LogicalSize::new(1440.0, 810.0))
            .with_min_inner_size(LogicalSize::new(1100.0, 680.0))
            .build(&event_loop)
            .expect("fenêtre"),
    );
    let mut gfx = gfx::Gfx::new(window.clone());
    let cfg = if has("--shot") { settings::Settings::default() } else { settings::Settings::load() };
    let dpi = gfx.scale;
    gfx.scale = dpi * settings::UI_SCALES[cfg.ui_scale];
    let mut cfg = cfg;
    if let Some(r) = val("--render").and_then(|v| v.parse::<usize>().ok()) {
        cfg.render = r.min(4);
    }
    gfx.set_render_scale(settings::RENDER_SCALES[cfg.render]);
    if cfg.fullscreen {
        window.set_fullscreen(Some(Fullscreen::Borderless(None)));
    }
    let shot_ui = val("--shot-ui").unwrap_or_default();
    let shot_shop: Vec<u8> = val("--shot-shop-view").map(|v| v.split(',').filter_map(|x| x.parse().ok()).collect()).unwrap_or_default();
    let mut app = App {
        screen: Screen::Select,
        selected: val("--champ").and_then(|c| c.parse().ok()).unwrap_or(0usize).min(3),
        remote: val("--addr").is_some(),
        local: None,
        addr,
        status: String::new(),
        net: None,
        view: View::new(0, 0),
        cam: Vec2::ZERO,
        zoom: 1.0,
        locked: true,
        mouse: val("--shot-mouse")
            .and_then(|c| {
                let mut it = c.split(',').filter_map(|v| v.parse::<f32>().ok());
                Some(Vec2::new(it.next()?, it.next()?))
            })
            .unwrap_or(Vec2::new(-100.0, -100.0)),
        ctrl: false,
        shop_open: has("--shot-shop") || shot_ui == "shop",
        pan: [false; 4],
        time: 0.0,
        vp: Mat4::IDENTITY,
        hover: None,
        range_ring: None,
        sel_map: val("--map").and_then(|c| c.parse().ok()).unwrap_or(0usize).min(shared::map::MAP_COUNT - 1),
        cfg,
        ward_aim: false,
        pause: shot_ui == "pause" || shot_ui == "settings",
        settings_open: shot_ui == "settings",
        score: shot_ui == "score",
        shop_sel: shot_shop.get(2).copied().unwrap_or(shared::defs::A_SHOGUN),
        shop_tab: shot_shop.first().copied().unwrap_or(0).min(6),
        shop_class: shot_shop.get(1).copied().unwrap_or(0).min(6),
        shop_page: 0,
        wheel_t: 0.0,
        lclick: false,
        rclick: false,
        ui_hot: false,
        dpi,
        t_cpu: 0.0,
        cur_map: 0,
        fps: 0.0,
        fps_frames: 0,
        fps_t: 0.0,
        ping_ms: -1.0,
        ping_sent: None,
        ping_t: 0.0,
        ping_id: 0,
        start_cam: val("--cam").and_then(|c| {
            let mut it = c.split(',').filter_map(|v| v.parse::<f32>().ok());
            Some(Vec2::new(it.next()?, it.next()?))
        }),
        start_zoom: val("--zoom").and_then(|c| c.parse().ok()).unwrap_or(0.95f32).clamp(0.3, 1.7),
        pending_static: Some(0),
        shot: val("--shot"),
        shot_after: val("--shot-after").and_then(|c| c.parse().ok()).unwrap_or(40.0),
        shot_menu: has("--shot-menu"),
        auto_t: 0.0,
        frames: 0,
    };
    let mut last = Instant::now();

    event_loop
        .run(move |event, elwt| match event {
            Event::WindowEvent { event, .. } => {
                let (w, h) = gfx.logical_size();
                match event {
                    WindowEvent::CloseRequested => {
                        app.local = None;
                        elwt.exit()
                    }
                    WindowEvent::Resized(s) => gfx.resize(s.width, s.height),
                    WindowEvent::ScaleFactorChanged { scale_factor, .. } => {
                        app.dpi = scale_factor as f32;
                        gfx.scale = app.dpi * settings::UI_SCALES[app.cfg.ui_scale];
                    }
                    WindowEvent::CursorMoved { position, .. } => app.mouse = Vec2::new(position.x as f32 / gfx.scale, position.y as f32 / gfx.scale),
                    WindowEvent::ModifiersChanged(m) => app.ctrl = m.state().control_key(),
                    WindowEvent::MouseInput { state: ElementState::Pressed, button, .. } => match button {
                        MouseButton::Left => app.lclick = true,
                        MouseButton::Right => app.rclick = true,
                        _ => {}
                    },
                    WindowEvent::MouseWheel { delta, .. } => {
                        let d = match delta {
                            MouseScrollDelta::LineDelta(_, y) => y,
                            MouseScrollDelta::PixelDelta(p) => p.y as f32 / 40.0,
                        };
                        if app.screen == Screen::Playing && app.shop_open && !app.pause {
                            // Molette dans la boutique : change de page.
                            let n = hud::shop_list(app.view.me().def, app.shop_tab, app.shop_class).len();
                            let pages = ((n + hud::SHOP_PER_PAGE - 1) / hud::SHOP_PER_PAGE).max(1);
                            if d.abs() > 0.2 && app.time - app.wheel_t > 0.18 {
                                app.wheel_t = app.time;
                                app.shop_page = (app.shop_page as i32 - d.signum() as i32).clamp(0, pages as i32 - 1) as usize;
                            }
                        } else if app.screen == Screen::Playing && !app.pause {
                            app.zoom = (app.zoom - d * 0.06).clamp(0.65, 1.7);
                        }
                    }
                    WindowEvent::KeyboardInput { event: ke, .. } => {
                        if !ke.repeat {
                            let key = ke.key_without_modifiers();
                            app.key(key, ke.physical_key, ke.state == ElementState::Pressed, w, h);
                        }
                    }
                    WindowEvent::RedrawRequested => {
                        let now = Instant::now();
                        let t_cpu0 = now;
                        let dt = (now - last).as_secs_f32().min(0.1);
                        last = now;
                        app.update(dt, w, h);
                        let (vp, eye) = app.camera(w / h.max(1.0));
                        app.vp = vp;
                        if let Some(m) = app.pending_static.take() {
                            gfx.set_static(&scene::build_static(shared::map::map(m)));
                            gfx.set_field(&scene::build_field(shared::map::map(m)));
                            app.cur_map = m;
                        }
                        let mut batch = gfx::Batch::default();
                        let mut ui = ui::Ui::new(w, h, app.mouse, app.lclick, app.rclick);
                        app.lclick = false;
                        app.rclick = false;
                        let mut acts: Vec<hud::Act> = Vec::new();
                        match app.screen {
                            Screen::Playing => {
                                scene::build_dynamic(&mut batch, &app.view, app.time, &scene::SceneOpts { hover: app.hover, range_ring: app.range_ring, cam: app.cam, duel: app.cur_map == 0 });
                                if app.view.ready {
                                    hud::draw_world(&mut ui, &app.view, &vp);
                                    let ping = if app.ping_ms < 0.0 { "-- ms".to_string() } else { format!("{:.0} ms", app.ping_ms) };
                                    let info = format!("{:.0} FPS  ·  {}  ·  {}", app.fps, ping, gfx.backend);
                                    let st = hud::HudState { shop_open: app.shop_open, shop_sel: app.shop_sel, shop_tab: app.shop_tab, shop_class: app.shop_class, shop_page: app.shop_page, pause: app.pause, settings: app.settings_open, score: app.score, info: &info, ward_aim: app.ward_aim };
                                    app.range_ring = hud::draw_hud(&mut ui, &app.view, &st, &mut app.cfg, &mut acts);
                                    if app.ward_aim {
                                        // Pose de balise : portée affichée, clic gauche pour poser, clic droit pour annuler.
                                        app.range_ring = Some(WARD_RANGE);
                                        if ui.rclick {
                                            app.ward_aim = false;
                                        } else if ui.lclick && !ui.hot {
                                            let p = app.pick(w, h);
                                            app.send(ClientMsg::Ward { x: p.x, z: p.y });
                                            app.ward_aim = false;
                                        }
                                    } else if ui.rclick && !ui.hot {
                                        app.world_click(w, h);
                                    }
                                }
                                app.ui_hot = ui.hot;
                            }
                            _ => {
                                scene::build_menu(&mut batch, app.cam, app.time);
                                hud::draw_menu(&mut ui, app.selected, app.sel_map, if app.remote { &app.addr } else { "" }, &app.status, app.screen == Screen::Waiting, app.settings_open, &mut app.cfg, app.time, &mut acts);
                            }
                        }
                        for a in acts {
                            match a {
                                hud::Act::Level(slot) => app.send(ClientMsg::Level { slot }),
                                hud::Act::ToggleShop => app.shop_open = !app.shop_open,
                                hud::Act::UsePotion => app.send(ClientMsg::UsePotion),
                                hud::Act::Ward => app.ward_aim = !app.ward_aim,
                                hud::Act::Buy(item) => app.send(ClientMsg::Buy { item }),
                                hud::Act::Sell(slot) => app.send(ClientMsg::Sell { slot }),
                                hud::Act::ShopSelect(i) => app.shop_sel = i,
                                hud::Act::ShopTab(t) => {
                                    app.shop_tab = t;
                                    app.shop_page = 0;
                                }
                                hud::Act::ShopClass(c) => {
                                    app.shop_class = c;
                                    app.shop_page = 0;
                                }
                                hud::Act::ShopPage(d) => {
                                    let n = hud::shop_list(app.view.me().def, app.shop_tab, app.shop_class).len();
                                    let pages = ((n + hud::SHOP_PER_PAGE - 1) / hud::SHOP_PER_PAGE).max(1);
                                    app.shop_page = (app.shop_page as i32 + d).clamp(0, pages as i32 - 1) as usize;
                                }
                                hud::Act::UseItem(slot) => {
                                    let p = app.pick(w, h);
                                    app.send(ClientMsg::UseItem { slot, x: p.x, z: p.y });
                                }
                                hud::Act::Champ(i) => app.selected = i,
                                hud::Act::Map(i) => app.sel_map = i,
                                hud::Act::Play => app.join(),
                                hud::Act::Cancel | hud::Act::ToMenu => app.to_menu(""),
                                hud::Act::Settings(open) => {
                                    app.settings_open = open;
                                    app.cfg.save();
                                }
                                hud::Act::Pause(p) => {
                                    app.pause = p;
                                    app.settings_open = false;
                                }
                                hud::Act::Toggle(i) => {
                                    if let Some(t) = app.cfg.toggles().into_iter().nth(i) {
                                        *t.2 = !*t.2;
                                    }
                                    window.set_fullscreen(if app.cfg.fullscreen { Some(Fullscreen::Borderless(None)) } else { None });
                                    app.cfg.save();
                                }
                                hud::Act::Step(k, d) => {
                                    let v = match k {
                                        0 => &mut app.cfg.ui_scale,
                                        1 => &mut app.cfg.pan,
                                        _ => &mut app.cfg.render,
                                    };
                                    *v = (*v as i32 + d).clamp(0, 4) as usize;
                                    gfx.scale = app.dpi * settings::UI_SCALES[app.cfg.ui_scale];
                                    gfx.set_render_scale(settings::RENDER_SCALES[app.cfg.render]);
                                    app.cfg.save();
                                }
                                hud::Act::Quit => {
                                    app.local = None;
                                    elwt.exit()
                                }
                            }
                        }
                        let fp = gfx::FrameParams { view_proj: vp, eye, target: Vec3::new(app.cam.x, 0.0, app.cam.y), time: app.time, duel: app.cur_map == 0, field: scene::field_rect(shared::map::map(app.cur_map)), shadows: app.cfg.shadows, bloom: app.cfg.bloom, outlines: app.cfg.outlines };
                        let capture = match &app.shot {
                            Some(p) if (app.shot_menu && app.frames > 30) || (app.screen == Screen::Playing && app.view.time >= app.shot_after) => Some(p.clone()),
                            _ => None,
                        };
                        app.t_cpu += t_cpu0.elapsed().as_secs_f32();
                        if capture.is_some() {
                            let n = gfx.t_frames.max(1) as f32;
                            eprintln!("FPS {:.0} | UI {} sommets | par image : total {:.1} ms, attente écran {:.1} ms, envoi {:.1} ms, CPU jeu {:.1} ms", app.fps, ui.v.len(), app.time / app.frames.max(1) as f32 * 1000.0, gfx.t_acquire / n * 1000.0, gfx.t_submit / n * 1000.0, app.t_cpu / app.frames.max(1) as f32 * 1000.0);
                        }
                        let no_ui = std::env::var_os("EPICUBE_MOBA_NOUI").is_some();
                        gfx.render(&fp, &batch, if no_ui { &[] } else { &ui.v }, capture.as_deref());
                        if capture.is_some() {
                            elwt.exit();
                        }
                    }
                    _ => {}
                }
            }
            Event::AboutToWait => window.request_redraw(),
            _ => {}
        })
        .expect("exécution");
}
