# Architecture

Epicube MOBA est un espace de travail Cargo de trois paquets, environ 12 500 lignes de Rust :

| Dossier | Paquet | Rôle |
|---|---|---|
| `shared/` | `epicube-moba-shared` (bibliothèque `shared`) | données du jeu, cartes, objets et protocole réseau, communs au jeu et au serveur |
| `server/` | `epicube-moba-server` | simulation autoritaire, bots, réseau |
| `client/` | `epicube-moba` | fenêtre, entrées, rendu 3D, interface |

## `shared` : les règles et les données

| Fichier | Contenu |
|---|---|
| `defs.rs` | champions (statistiques, compétences et leurs rangs), sorts d'invocateur, statistiques et effets des objets (`ItemStats`, `IFx`), prix d'une recette (`combine_cost`) |
| `items.rs` | les 249 objets, **générés** depuis `tools/objets/catalogue.txt` : ne pas modifier à la main |
| `map.rs` | les trois cartes : zones praticables (union de capsules, cercles et rectangles), voies, structures, camps, fontaines, et la navigation (grille et A*) |
| `proto.rs` | messages `ClientMsg` et `ServerMsg`, instantanés (`Snapshot`, `ChampSnap`, `UnitSnap`, `WardSnap`), constantes (port, balises, potions) |
| `lib.rs` | constantes de jeu communes (portées, noms des équipes) |

## `server` : la partie

- **`main.rs`** accepte les connexions TCP, lance une partie (`run_match`) quand assez de joueurs sont là et tourne à **60 pas par seconde**. Une file `mpsc` reçoit les messages de chaque connexion (un fil par joueur) ; un instantané part toutes les deux étapes, **calculé une fois par équipe** avec seulement ce que cette équipe voit. `--sim` joue des parties entre bots sans réseau ni attente.
- **`world.rs`** contient tout l'état et les règles : unités (champions, sbires, monstres, structures), projectiles, zones, recharges, or et expérience, vagues, camps, inhibiteurs, boutique, objets et leurs effets, balises, vision, conditions de victoire. Toutes les sources de dégâts passent par `damage()`, qui applique armures, pénétrations, boucliers et effets d'objets.
- **`ai.rs`** fait jouer les bots : suivre sa voie derrière ses sbires, attaquer à portée, lancer ses compétences, reculer en cas de danger ou de PV bas, rentrer à la base, acheter son équipement composant par composant (`ai_buy_toward`).

## `client` : le jeu

| Fichier | Contenu |
|---|---|
| `main.rs` | fenêtre (winit), boucle principale, entrées clavier et souris, caméra, lancement du serveur local en solo (`LocalServer`), options de ligne de commande |
| `view.rs` | connexion au serveur (`Net`, un fil de lecture), état reçu, lissage des positions entre deux instantanés, effets locaux |
| `scene.rs` | construction de la scène à chaque image : décor statique, unités, animations, particules, lumières, sources de vision |
| `gfx.rs` | rendu wgpu : ombres, scène HDR avec MSAA ×4, contours encrés, bloom, composition, puis interface ; résolution de rendu réglable |
| `mesh.rs` | modèles générés par le code, remplacés au lancement par les modèles Blender (`assets/modeles_blender/*.fmsh`) s'ils sont présents |
| `texgen.rs` | textures du sol générées (dalles, herbe, roche) avec cartes de normales |
| `ui.rs` | interface immédiate : rectangles arrondis, ombres portées, textes, icônes, illustrations d'objets, boutons, barres, recharges |
| `hud.rs` | tous les écrans : menu, interface de jeu, boutique, tableau des scores, pause, paramètres, fin de partie |
| `font.rs` | atlas de la police (fontdue), deux graisses, mipmaps |
| `settings.rs` | les paramètres et leur fichier `parametres.cfg` |

### Le rendu

Le programme demande d'abord **Vulkan**, puis l'interface native du système (DirectX 12, Metal) si Vulkan n'est pas disponible. Sous macOS, il se relance avec le chemin du chargeur Vulkan de Homebrew quand il est installé.

Passes, dans l'ordre : carte d'ombres 2048², scène en couleurs HDR avec MSAA ×4, détection des contours, bloom, composition (tons, contours, mise à l'échelle), puis interface à la résolution de l'écran. La scène peut être calculée à 50–100 % de la résolution ; l'interface reste nette.

L'interface tient en un seul pipeline : chaque sommet porte un mode (couleur, texte, icône, rectangle arrondi avec bordure, ombre douce, recharge circulaire, anneau, illustration d'objet), et le fragment shader dessine la forme par champ de distance. Trois textures : l'atlas de la police, l'atlas des icônes dessinées (`assets/ui/icones.png`) et l'atlas des illustrations d'objets (`assets/ui/objets.png`). Ces fichiers et la police sont intégrés au programme à la compilation.

## Fichiers du jeu à l'exécution

Seuls les modèles Blender sont lus à l'exécution, dans `assets/modeles_blender` à côté du programme (ou dans le dossier courant pendant le développement). Sans eux, le jeu utilise ses modèles générés. Les réglages sont écrits dans `parametres.cfg`, au même endroit.

## Vérifier

```bash
cargo build --release
cargo run --release -p epicube-moba-server -- --sim     # trois parties entre bots
./target/release/epicube-moba --shot essai.png --shot-after 30
```

La simulation affiche toutes les 5 minutes le niveau, l'or, les éliminations et les structures restantes, puis le vainqueur ; une partie dure environ 20 à 25 minutes de jeu.
