#!/bin/sh
# Assemble l'atlas de l'interface (2048 x 2048) à partir des dessins VectorCraft :
# 8 colonnes x 6 lignes d'icônes de 256 px, puis 4 portraits de 512 px.
set -e
R="${1:-assets/ui/dessins}"
O="${2:-assets/ui/icones.png}"
T="$R/tmp"
mkdir -p "$T"
rows=""
for r in 0 1 2 3 4 5; do
  set --
  for c in 0 1 2 3 4 5 6 7; do
    set -- "$@" "$R/$(printf 'icone_%02d.png' $((r * 8 + c)))"
  done
  magick "$@" -background none +append +repage "$T/ligne_$r.png"
  rows="$rows $T/ligne_$r.png"
done
magick "$R"/portrait_*.png -background none +append +repage "$T/bas.png"
magick $rows "$T/bas.png" -background none -append +repage -depth 8 "PNG32:$O"
magick "$O" -background '#f1e4c6' -flatten -resize 1024x1024 "$R/apercu.jpg"
rm -rf "$T"
