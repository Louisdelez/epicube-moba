# Epicube MOBA

Arène de combat en équipe (**MOBA**) écrite en **Rust**, dans un univers japonais de dessin animé : yōkai dans la jungle, sanctuaires, torii et cerisiers. Deux équipes s'affrontent sur des voies gardées par des tourelles, gagnent de l'or et de l'expérience, achètent des objets et détruisent le nexus de la base adverse. Le rendu passe par **wgpu sur Vulkan**, avec un serveur qui fait autorité et un client séparés. Le jeu tourne sur **Windows, Linux et macOS**, seul contre des bots ou à plusieurs.

![Combat sur le Val des trois voies](docs/images/partie.jpg)

| | |
|---|---|
| ![Le menu : carte et champion](docs/images/menu.jpg) | ![La boutique et ses objets illustrés](docs/images/boutique.jpg) |

## Ce qu'il y a dans le jeu

- **Trois cartes** : le **Pont des cerisiers** (1 contre 1, une voie), la **Vallée des deux sanctuaires** (3 contre 3, deux voies et une jungle) et le **Val des trois voies** (5 contre 5, trois voies, une rivière et une grande jungle).
- **Quatre champions** dessinés à la main, chacun avec quatre compétences (Q, W, E, R) qui montent en rang : **Kaelen** (combattant), **Lyra** (tireuse), **Morvane** (mage) et **Brakk** (tank). Deux sorts d'invocateur pour tous : *Saut* et *Soin*.
- **Des vagues de sbires**, des **tourelles**, des **inhibiteurs** qui renforcent les sbires adverses une fois détruits, et un **nexus** à abattre pour gagner.
- **Une jungle de yōkai** : kitsune, tanuki, kappa, lanternes et oni, et trois grands esprits (le Daitengu, Ryūjin et Raijin) qui donnent une bénédiction à toute l'équipe.
- **249 objets** sur le modèle des grands MOBA : objets de départ, de base, intermédiaires et légendaires, bottes et consommables, dans six familles (combattant, tireur, assassin, mage, défenseur, soutien). Les objets se **fabriquent** à partir de composants moins chers, déduits du prix. Une quarantaine d'effets (vol de vie, brûlure, lame enchantée, blessures graves, bouclier de survie…) et dix-huit objets à effet actif. Chaque objet a son illustration peinte.
- **Le brouillard de guerre** : le serveur n'envoie à chaque équipe que ce qu'elle voit. Des **balises de vision** se posent dans une septième case d'inventaire.
- **Des bots** qui suivent les voies, farment, achètent leurs objets composant par composant, combattent et reculent quand ils sont en danger.
- **Une interface complète** : barre de sorts avec recharges, inventaire, boutique avec onglets et recettes, tableau des scores, mini-carte, pause, paramètres (plein écran, ombres, lueurs, contours, résolution de rendu, taille de l'interface).
- **Un style manga** : modèles sculptés sous Blender, contours encrés, cel-shading, icônes et portraits dessinés en 2D.

## Télécharger

### Avec Epicube Hub (le plus simple)

Epicube MOBA est disponible dans [Epicube Hub](https://epicube.ch), le lanceur des jeux Epicube : il l'installe, le lance et le met à jour tout seul à chaque nouvelle version. Le lanceur se télécharge sur la page de [ses releases](https://github.com/Louisdelez/epicube-hub/releases/latest).

### Archives

Les versions prêtes à l'emploi sont sur la page [Releases](../../releases) : une archive par système, qui contient le jeu (`epicube-moba`), son serveur (`epicube-moba-server`) et le dossier `assets` des modèles 3D.

| Système | Archive | Ce qu'il faut |
|---|---|---|
| Windows 10 ou 11 | `windows-x86_64.zip` | un pilote graphique récent (Vulkan, sinon DirectX 12) |
| Linux | `linux-x86_64.tar.gz` | un pilote compatible Vulkan |
| macOS 12 ou plus, puce Apple | `macos-arm64.tar.gz` | rien : Vulkan si MoltenVK est installé, sinon Metal |
| macOS 12 ou plus, Intel | `macos-x86_64.tar.gz` | idem |

Le détail, système par système, est dans [docs/INSTALLATION.md](docs/INSTALLATION.md).

## Jouer

**Seul** : lancer `epicube-moba`, choisir une carte et un champion, puis **Jouer**. Le jeu démarre lui-même un serveur sur la machine, remplit les autres places avec des bots, et l'arrête en quittant.

**À plusieurs** : un joueur lance le serveur (`epicube-moba-server --players N`), les autres le rejoignent avec `epicube-moba --addr adresse-du-serveur:7777`. Voir [docs/SERVEUR.md](docs/SERVEUR.md).

| Touche | Action |
|---|---|
| Clic droit | se déplacer, ou attaquer la cible survolée |
| Q / W / E / R | compétences (Ctrl + touche : monter la compétence d'un rang) |
| D / F | sorts d'invocateur : *Saut*, *Soin* |
| A | attaque-déplacement vers le curseur |
| S | s'arrêter |
| 1 | potion de soin |
| 2 / 3 | effets actifs des objets |
| 4 | poser une balise de vision |
| B | rentrer à la base (7 s) |
| P | boutique |
| Tab | tableau des scores (maintenu) |
| Y / Espace | verrouiller la caméra / la recentrer sur son champion |
| Échap | fermer la fenêtre ouverte, puis pause |

Les règles, les champions, les cartes et la jungle sont détaillés dans [docs/JOUER.md](docs/JOUER.md) ; les objets et la fabrication dans [docs/OBJETS.md](docs/OBJETS.md).

## Compiler depuis les sources

Il faut [Rust](https://rustup.rs) (version stable récente).

```bash
git clone https://github.com/Louisdelez/epicube-moba.git
cd epicube-moba
cargo build --release
```

Les deux programmes sont alors dans `target/release/`. Sous Linux, installer d'abord les en-têtes de l'affichage (voir [docs/INSTALLATION.md](docs/INSTALLATION.md)).

```bash
cargo run --release -p epicube-moba                           # le jeu (avec son serveur et ses bots)
cargo run --release -p epicube-moba-server -- --players 2     # un serveur pour deux joueurs
cargo run --release -p epicube-moba-server -- --sim           # trois parties entre bots, en accéléré
```

## Documentation

| Document | Contenu |
|---|---|
| [docs/INSTALLATION.md](docs/INSTALLATION.md) | prérequis et compilation pour Windows, Linux et macOS |
| [docs/JOUER.md](docs/JOUER.md) | règles, commandes, champions, cartes, jungle, vision, interface |
| [docs/OBJETS.md](docs/OBJETS.md) | boutique, paliers, familles, fabrication, effets et objets actifs |
| [docs/SERVEUR.md](docs/SERVEUR.md) | héberger une partie, ports, options du serveur et du jeu |
| [docs/ARCHITECTURE.md](docs/ARCHITECTURE.md) | organisation du code, simulation, réseau, rendu, interface, bots |
| [docs/OUTILS.md](docs/OUTILS.md) | fabrication des modèles, des icônes, des objets et de leurs illustrations |
| [CHANGELOG.md](CHANGELOG.md) | ce qui change d'une version à l'autre |
| [CREDITS.md](CREDITS.md) | bibliothèques, police et outils utilisés |

## Licence

Le code est sous licence [MIT](LICENSE). La police M PLUS Rounded 1c est sous licence SIL Open Font License 1.1 (voir [assets/polices/LICENCE.txt](assets/polices/LICENCE.txt)).

Epicube MOBA est un projet indépendant. Il reprend le genre et les grandes règles de l'arène de combat en équipe, mais ses noms, ses cartes, ses champions, ses compétences, ses objets et ses visuels sont originaux. Il n'est affilié à aucun éditeur de jeux vidéo ni approuvé par l'un d'eux.
