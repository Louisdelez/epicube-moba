#!/bin/bash
# Compile puis lance le jeu. En solo, le jeu démarre lui-même son serveur avec des bots.
cd "$(dirname "$0")"
cargo build --release || exit 1
./target/release/epicube-moba "$@"
