# Héberger une partie

## Seul contre des bots

Rien à faire : en lançant `epicube-moba` sans option, le jeu démarre lui-même `epicube-moba-server` (qui doit être dans le même dossier) sur un port libre de la machine, rejoint la partie, et arrête le serveur en revenant au menu ou en quittant. Toutes les autres places sont tenues par des bots.

## À plusieurs

Un joueur, ou une machine toujours allumée, lance le serveur :

```bash
./epicube-moba-server --players 2
```

Chaque joueur lance ensuite le jeu en lui donnant l'adresse du serveur :

```bash
./epicube-moba --addr 192.168.1.20:7777
```

- Le **premier joueur connecté choisit la carte** (celle sélectionnée dans son menu) ; les suivants rejoignent la même partie.
- Les joueurs sont répartis entre les deux équipes ; les **places libres sont tenues par des bots**.
- La partie commence quand le nombre de joueurs attendu est atteint. Un joueur qui se déconnecte est remplacé par un bot. Quand tous les joueurs sont partis, ou à la fin de la partie, le serveur attend de nouveaux joueurs.

Le serveur écoute en **TCP sur le port 7777**. Sur Internet, ouvrir ce port (redirection de port sur la box) vers la machine du serveur.

## Options du serveur

| Option | Rôle |
|---|---|
| `--port N` | port TCP d'écoute (7777 par défaut) |
| `--players N` | nombre de joueurs humains attendus avant de commencer (2 par défaut) |
| `--bot` | n'attendre qu'un joueur (équivaut à `--players 1`) |
| `--map N` | imposer la carte : 0 Pont des cerisiers (1 contre 1), 1 Vallée des deux sanctuaires (3 contre 3), 2 Val des trois voies (5 contre 5) |
| `--solo` | une seule partie pour un joueur, puis arrêt (utilisé par le jeu pour le mode solo) |
| `--test` | camps de la jungle tout de suite, brouillard de guerre levé (essais) |
| `--sim` | joue trois parties complètes entre bots, une par carte, aussi vite que possible, et affiche leur déroulement |

## Options du jeu

| Option | Rôle |
|---|---|
| `--addr hôte:port` | rejoindre ce serveur au lieu d'en lancer un |
| `--champ N` | champion présélectionné : 0 Kaelen, 1 Lyra, 2 Morvane, 3 Brakk |
| `--map N` | carte présélectionnée (mêmes numéros que le serveur) |
| `--render N` | résolution de rendu : 0 = 50 %, 1 = 60 %, 2 = 75 %, 3 = 85 %, 4 = 100 % |

Options de développement : `--shot fichier.png` (capture d'écran automatique, avec `--shot-after secondes`, `--shot-menu`, `--shot-ui shop|score|pause|settings`), `--cam x,z` et `--zoom z` (caméra de départ), `--export-assets dossier` (exporte les modèles générés en OBJ et les textures en PNG).

## Le réseau en bref

Le serveur fait autorité : il simule tout à 60 pas par seconde et envoie 30 instantanés par seconde. Chaque équipe ne reçoit que ce qu'elle voit (brouillard de guerre). Les messages sont encodés en binaire (bincode) sur TCP. Le détail est dans [ARCHITECTURE.md](ARCHITECTURE.md).
