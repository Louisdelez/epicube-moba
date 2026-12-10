#!/bin/bash
# Lance un serveur pour plusieurs joueurs (port 7777).
#   ./serveur_multijoueur.sh              -> attend 2 joueurs
#   ./serveur_multijoueur.sh --players 6  -> attend 6 joueurs (3 contre 3 complet)
# Le premier joueur connecté choisit la carte ; les places libres sont tenues par des bots.
# Chaque joueur lance ensuite :  epicube-moba --addr ADRESSE_DU_SERVEUR:7777
cd "$(dirname "$0")"
cargo build --release || exit 1
./target/release/epicube-moba-server "$@"
