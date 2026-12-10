# Installation

## Avec Epicube Hub

Le plus simple : installer [Epicube Hub](https://github.com/Louisdelez/epicube-hub/releases/latest), le lanceur des jeux Epicube, puis obtenir **Epicube MOBA** dans sa boutique. Le Hub installe le jeu, le lance et propose chaque nouvelle version ; les réglages (`parametres.cfg`) sont conservés lors des mises à jour.

## Avec une archive

Télécharger l'archive de son système sur la page [Releases](https://github.com/Louisdelez/epicube-moba/releases/latest), la décompresser où l'on veut, et lancer `epicube-moba`. Le dossier `assets` doit rester à côté du programme : il contient les modèles 3D.

### Windows 10 ou 11

1. Décompresser `epicube-moba-vX.Y.Z-windows-x86_64.zip`.
2. Double-cliquer sur `epicube-moba.exe`.
3. Le jeu n'est pas signé : si Windows affiche « Windows a protégé votre ordinateur », choisir *Informations complémentaires* puis *Exécuter quand même*.

Il faut un pilote graphique à jour. Le jeu utilise Vulkan, ou DirectX 12 si Vulkan n'est pas disponible.

### Linux

```bash
tar xzf epicube-moba-vX.Y.Z-linux-x86_64.tar.gz
cd epicube-moba-vX.Y.Z-linux-x86_64
./epicube-moba
```

Il faut un pilote compatible Vulkan (Mesa sur la plupart des distributions, ou le pilote propriétaire NVIDIA) et une session X11 ou Wayland.

### macOS 12 ou plus récent

Choisir l'archive `macos-arm64` pour un Mac à puce Apple, `macos-x86_64` pour un Mac Intel.

```bash
tar xzf epicube-moba-vX.Y.Z-macos-arm64.tar.gz
cd epicube-moba-vX.Y.Z-macos-arm64
xattr -dr com.apple.quarantine .
./epicube-moba
```

Le programme n'est pas signé : sans la commande `xattr`, macOS refuse de l'ouvrir (*Réglages Système › Confidentialité et sécurité › Ouvrir quand même* fonctionne aussi).

Le jeu utilise Vulkan si [MoltenVK](https://github.com/KhronosGroup/MoltenVK) est installé (par exemple `brew install molten-vk vulkan-loader`), sinon Metal directement. Les deux donnent le même rendu.

## Compiler depuis les sources

Il faut [Rust](https://rustup.rs), version stable récente.

```bash
git clone https://github.com/Louisdelez/epicube-moba.git
cd epicube-moba
cargo build --release
```

Le jeu et le serveur sont alors dans `target/release/` (`epicube-moba` et `epicube-moba-server`). Lancer le jeu depuis la racine du dépôt (`./target/release/epicube-moba` ou `cargo run --release -p epicube-moba`) pour qu'il trouve le dossier `assets`.

| Système | Prérequis en plus de Rust |
|---|---|
| Windows | les outils de compilation C++ de Visual Studio (proposés par l'installateur de Rust) |
| Debian, Ubuntu | `sudo apt install build-essential pkg-config libudev-dev libwayland-dev libxkbcommon-dev` |
| Fedora | `sudo dnf install gcc pkgconf-pkg-config systemd-devel wayland-devel libxkbcommon-devel` |
| Arch | `sudo pacman -S base-devel wayland libxkbcommon` |
| macOS | les outils en ligne de commande de Xcode (`xcode-select --install`) |

## Le rendu est lent ?

- Dans *Pause › Paramètres*, baisser la **résolution de rendu** (75 % par défaut, 50 % pour les machines modestes), puis couper les **ombres**, les **lueurs** et les **contours**.
- Sur un portable, brancher l'alimentation : quand la machine chauffe, le système réduit la vitesse du processeur et de la carte graphique.
- L'affichage des images par seconde (en haut à droite) se règle dans les mêmes paramètres.
