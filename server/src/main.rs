//! Serveur Epicube MOBA : simulation autoritaire et réseau TCP.
mod ai;
mod world;

use shared::defs::*;
use shared::map::{self, MAP_COUNT};
use shared::proto::*;
use std::io::Write;
use std::net::{Shutdown, TcpListener};
use std::sync::mpsc;
use std::thread;
use std::time::{Duration, Instant};
use world::World;

fn main() {
    let args: Vec<String> = std::env::args().collect();
    let has = |f: &str| args.iter().any(|a| a == f);
    let val = |f: &str| args.iter().position(|a| a == f).and_then(|i| args.get(i + 1)).cloned();

    if has("--sim") {
        run_sim(val("--map").and_then(|m| m.parse().ok()));
        return;
    }
    let port: u16 = val("--port").and_then(|p| p.parse().ok()).unwrap_or(DEFAULT_PORT);
    // Nombre de joueurs humains attendus ; les autres places sont tenues par des bots.
    let players: usize = if has("--bot") { 1 } else { val("--players").and_then(|p| p.parse().ok()).unwrap_or(2) };
    let forced_map: Option<u8> = val("--map").and_then(|m| m.parse().ok()).filter(|&m| (m as usize) < MAP_COUNT);
    let listener = TcpListener::bind(("0.0.0.0", port)).unwrap_or_else(|e| {
        eprintln!("Impossible d'ouvrir le port {} : {}", port, e);
        std::process::exit(1);
    });
    println!("Serveur Epicube MOBA en écoute sur le port {} ({} joueur(s) attendu(s), bots pour les autres places)", port, players);
    let mut seed = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).map(|d| d.subsec_nanos()).unwrap_or(12345);
    if has("--solo") {
        // Serveur lancé par le jeu pour une partie seule : il s'arrête à la fin de la partie, et
        // aussi si personne ne s'y connecte (le jeu a été fermé entre-temps).
        thread::spawn(|| {
            thread::sleep(Duration::from_secs(30));
            if !CONNECTED.load(std::sync::atomic::Ordering::Relaxed) {
                std::process::exit(0);
            }
        });
        run_match(&listener, 1, forced_map, seed, false);
        return;
    }
    loop {
        seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
        run_match(&listener, players.max(1), forced_map, seed, has("--test"));
        println!("Partie terminée. En attente de nouveaux joueurs...");
    }
}

/// Un joueur s'est connecté au moins une fois (mode --solo).
static CONNECTED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

fn run_match(listener: &TcpListener, players: usize, forced_map: Option<u8>, seed: u32, test: bool) {
    let (in_tx, in_rx) = mpsc::channel::<(usize, Option<ClientMsg>)>();
    let mut conns: Vec<mpsc::Sender<Vec<u8>>> = Vec::new();
    let mut conn_team: Vec<u8> = Vec::new();
    let mut human: Vec<(usize, u8)> = Vec::new(); // (place, champion)
    let mut map_id = forced_map.unwrap_or(0);
    let mut needed = players;

    while conns.len() < needed {
        let (mut stream, addr) = match listener.accept() {
            Ok(x) => x,
            Err(_) => continue,
        };
        let _ = stream.set_nodelay(true);
        let _ = stream.set_read_timeout(Some(Duration::from_secs(10)));
        let (champ, wanted) = match read_msg::<_, ClientMsg>(&mut stream) {
            Ok(ClientMsg::Join { champ, map }) => (champ.min(CHAMPS.len() as u8 - 1), map),
            _ => continue,
        };
        let _ = stream.set_read_timeout(None);
        CONNECTED.store(true, std::sync::atomic::Ordering::Relaxed);
        // Le premier joueur choisit la carte (sauf si le serveur l'impose).
        if conns.is_empty() {
            if forced_map.is_none() {
                map_id = wanted.min(MAP_COUNT as u8 - 1);
            }
            needed = players.min(map::map(map_id).team_size * 2);
            println!("Carte : {}", map::map(map_id).name);
        }
        let n = map::map(map_id).team_size;
        let j = conns.len();
        let slot = (j % 2) * n + j / 2;
        let Ok(mut wstream) = stream.try_clone() else { continue };
        if write_msg(&mut wstream, &ServerMsg::Welcome { slot: slot as u8, map: map_id }).is_err() {
            continue;
        }
        let (tx, rx) = mpsc::channel::<Vec<u8>>();
        thread::spawn(move || {
            for buf in rx {
                if wstream.write_all(&buf).is_err() {
                    break;
                }
            }
            let _ = wstream.shutdown(Shutdown::Both);
        });
        let itx = in_tx.clone();
        thread::spawn(move || loop {
            match read_msg::<_, ClientMsg>(&mut stream) {
                Ok(m) => {
                    if itx.send((slot, Some(m))).is_err() {
                        break;
                    }
                }
                Err(_) => {
                    let _ = itx.send((slot, None));
                    break;
                }
            }
        });
        human.push((slot, champ));
        conns.push(tx);
        conn_team.push((slot / n) as u8);
        println!("Joueur {} connecté depuis {} ({}, équipe {})", j + 1, addr, CHAMPS[champ as usize].name, shared::TEAM_NAMES[slot / n]);
    }

    let n = map::map(map_id).team_size;
    let mut defs: Vec<usize> = (0..n * 2).map(|s| ((s as u32 * 7 + seed % 4 + (s / n) as u32) % CHAMPS.len() as u32) as usize).collect();
    let mut ai = vec![true; n * 2];
    for &(slot, champ) in &human {
        defs[slot] = champ as usize;
        ai[slot] = false;
    }
    let mut world = World::new(map_id, &defs, &ai, seed);
    if test {
        // Mode de test : tous les camps apparaissent tout de suite et le brouillard de guerre est levé.
        for c in world.camps.iter_mut() {
            c.timer = 1.0;
        }
    }
    let start = encode(&ServerMsg::Start { map: map_id, champs: defs.iter().map(|&d| d as u8).collect() });
    for c in &conns {
        let _ = c.send(start.clone());
    }
    println!("La partie commence ! ({} contre {}, {} bot(s))", n, n, n * 2 - human.len());

    let tick = Duration::from_secs_f64(1.0 / 60.0);
    let mut next = Instant::now();
    let mut end_ticks = 0u32;
    let mut left = 0usize;
    'game: loop {
        while let Ok((slot, m)) = in_rx.try_recv() {
            match m {
                Some(ClientMsg::Ping(id)) => {
                    // Réponse immédiate au seul joueur qui a demandé
                    if let Some(k) = human.iter().position(|h| h.0 == slot) {
                        let _ = conns[k].send(encode(&ServerMsg::Pong(id)));
                    }
                }
                Some(m) => world.handle(slot, m),
                None => {
                    println!("Un joueur s'est déconnecté : un bot prend sa place.");
                    world.champs[slot].is_ai = true;
                    left += 1;
                    if left >= human.len() {
                        break 'game;
                    }
                }
            }
        }
        world.step();
        if world.tick % 2 == 0 {
            // Un instantané par équipe : chacune ne reçoit que ce qu'elle voit.
            let events = std::mem::take(&mut world.events);
            let mut cache: [Option<Vec<u8>>; 2] = [None, None];
            for (c, &team) in conns.iter().zip(&conn_team) {
                let t = (team as usize).min(1);
                let bytes = cache[t].get_or_insert_with(|| encode(&ServerMsg::Snap(world.snapshot_for(if test { None } else { Some(team) }, &events))));
                let _ = c.send(bytes.clone());
            }
        }
        if world.winner.is_some() {
            end_ticks += 1;
            if end_ticks > 60 * 12 {
                break;
            }
        }
        next += tick;
        let now = Instant::now();
        if next > now {
            thread::sleep(next - now);
        } else if now - next > Duration::from_millis(250) {
            next = now;
        }
    }
}

/// Parties bot contre bot sans réseau, pour vérifier la simulation.
fn run_sim(only: Option<u8>) {
    for map_id in 0..MAP_COUNT as u8 {
        if only.map_or(false, |m| m != map_id) {
            continue;
        }
        let m = map::map(map_id);
        let n = m.team_size;
        let defs: Vec<usize> = (0..n * 2).map(|s| (s * 3 + s / n) % CHAMPS.len()).collect();
        let ai = vec![true; n * 2];
        let mut w = World::new(map_id, &defs, &ai, 0xC0FFEE + map_id as u32);
        println!("=== {} ({} contre {}) ===", m.name, n, n);
        let start = Instant::now();
        let mut next_report = 300.0;
        let mut peak = 0usize;
        while w.winner.is_none() && w.time < 3600.0 {
            w.step();
            w.events.clear();
            peak = peak.max(w.units.iter().filter(|u| u.alive).count());
            if w.time >= next_report {
                next_report += 300.0;
                report(&w);
            }
        }
        report(&w);
        let real = start.elapsed().as_secs_f32();
        match w.winner {
            Some(t) => println!("--> Victoire {} à {:.0} min", shared::TEAM_NAMES[t as usize], w.time / 60.0),
            None => println!("--> Pas de vainqueur après 60 min"),
        }
        println!("    {:.1} s de calcul ({:.0}x le temps réel), {} unités vivantes au maximum, {} emplacements\n", real, w.time / real.max(0.001), peak, w.units.len());
    }
}

fn report(w: &World) {
    println!("[{:>2.0} min]", w.time / 60.0);
    for t in 0..2u8 {
        let cs: Vec<String> = w
            .team_champs(t)
            .map(|ci| {
                let c = &w.champs[ci];
                format!("{} n{} {}/{} cs{} obj{}", &CHAMPS[c.def].name[..3], c.level, c.kills, c.deaths, c.cs, c.items.len())
            })
            .collect();
        let st: Vec<String> = w.units[..w.map.structs.len()].iter().filter(|u| u.team == t).map(|u| if u.alive { "o".to_string() } else { "x".to_string() }).collect();
        println!("   {:<5} [{}]  {}", shared::TEAM_NAMES[t as usize], st.join(""), cs.join(" | "));
    }
}
