# Outils de fabrication

Tout ce que le jeu affiche est produit par des scripts du dossier `tools/`, rejouables.

## Modèles 3D (Blender)

`tools/blender/creer_modeles.py` sculpte les champions, leurs armes, les sbires, les yōkai, les grands esprits, les tourelles, les torii, les lanternes, les rochers, les sapins et les bambous, en style cartoon, avec l'occlusion ambiante cuite dans les couleurs de sommets.

```bash
/Applications/Blender.app/Contents/MacOS/Blender -b --python tools/blender/creer_modeles.py -- assets/modeles_blender
```

Chaque modèle donne un `.blend` (à retoucher à la main) et un `.fmsh`, le format binaire lu par le jeu : `"FMSH"`, nombre de sommets, nombre d'indices, puis les sommets (position, normale, couleur : 9 nombres à virgule) et les indices.

## Icônes et portraits (VectorCraft)

`tools/artcraft/dessiner_icones.py` dessine en vectoriel, avec l'outil en ligne de commande de VectorCraft (suite ArtCraft), les 48 icônes de l'interface (compétences, sorts, potion, balise, pictogrammes) et les 4 portraits manga des champions.

```bash
python3 tools/artcraft/dessiner_icones.py assets/ui/dessins          # tout
python3 tools/artcraft/dessiner_icones.py assets/ui/dessins 3 17     # seulement les icônes 3 et 17
sh tools/artcraft/assembler_atlas.sh                                  # assets/ui/icones.png
```

## Objets

Tous les objets sont décrits dans **un seul fichier**, `tools/objets/catalogue.txt`, une ligne par objet :

```
clé | Nom | palier famille icône | composants | supplément | statistiques | effets | motif
```

- **palier** : 0 départ, 1 base, 2 intermédiaire, 3 légendaire, 4 bottes, 5 consommable ;
- **famille** : A combattant, T tireur, S assassin, M mage, D défenseur, U soutien ;
- **composants** : clés d'objets définis plus haut, séparés par `+`, ou `-` s'il n'y en a pas ;
- **supplément** : prix ajouté à celui des composants ;
- **statistiques** : `ad35 hp350 haste15`… ; **effets** : `Spellblade:.7 ActHeal:150`… ;
- **motif** : ce que montre l'illustration.

```bash
python3 tools/objets/generer.py
```

Le script vérifie le catalogue (clés uniques, composants connus, effets valides), écrit `shared/src/items.rs` et le guide `assets/ui/GUIDE_ILLUSTRATION_OBJETS.md`.

## Illustrations des objets

Le guide [`assets/ui/GUIDE_ILLUSTRATION_OBJETS.md`](../assets/ui/GUIDE_ILLUSTRATION_OBJETS.md) donne la direction artistique (icône peinte, gros plan, fond de la couleur de la famille, cel-shading d'animation japonaise) et une consigne complète par objet, avec son nom de fichier `objet_NNN_clé.png`.

Une fois les images prêtes (carrées, 1024 px ou plus), les assembler dans l'atlas du jeu :

```bash
sh tools/objets/assembler_atlas.sh dossier/des/illustrations
cargo build --release
```

Le script réduit chaque image à 128 px, les range dans `assets/ui/objets.png` (16 × 16 cases) et écrit `assets/ui/objets_presents.in`, la liste des objets illustrés. Un objet sans illustration garde son pictogramme.

Il faut [ImageMagick](https://imagemagick.org) pour les deux scripts d'assemblage.
