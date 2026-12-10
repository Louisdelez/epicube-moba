#!/bin/sh
# Assemble l'atlas des illustrations d'objets (2048 x 2048) :
# 16 colonnes x 16 lignes de vignettes de 128 px, rangées par numéro d'objet
# (objet_NNN_cle.png). Une illustration absente laisse sa case transparente :
# le jeu affiche alors le pictogramme de l'objet.
#   sh tools/objets/assembler_atlas.sh [dossier des illustrations] [atlas]
set -e
S="${1:-assets/ui/objets}"
O="${2:-assets/ui/objets.png}"
T="$(mktemp -d)"
n=0
i=0
P=""
while [ $i -lt 256 ]; do
  f=$(ls "$S"/objet_$(printf '%03d' $i)_*.png 2>/dev/null | head -1)
  if [ -n "$f" ]; then
    magick "$f" -alpha off -filter Lanczos -resize 128x128! -alpha on "PNG32:$T/$(printf '%03d' $i).png"
    n=$((n + 1))
    P="$P true,"
  else
    P="$P false,"
    magick -size 128x128 xc:none "PNG32:$T/$(printf '%03d' $i).png"
  fi
  i=$((i + 1))
done
r=0
rows=""
while [ $r -lt 16 ]; do
  set --
  c=0
  while [ $c -lt 16 ]; do
    set -- "$@" "$T/$(printf '%03d' $((r * 16 + c))).png"
    c=$((c + 1))
  done
  magick "$@" -background none +append +repage "$T/ligne_$(printf '%02d' $r).png"
  rows="$rows $T/ligne_$(printf '%02d' $r).png"
  r=$((r + 1))
done
magick $rows -background none -append +repage -depth 8 "PNG32:$O"
rm -rf "$T"
# Liste des cases remplies, lue par le client à la compilation.
echo "[$P]" > "$(dirname "$O")/objets_presents.in"
echo "$n illustrations assemblées dans $O"
