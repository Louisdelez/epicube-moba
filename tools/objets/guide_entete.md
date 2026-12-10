# Guide d'illustration des objets de Epicube MOBA

Ce guide sert à produire une **véritable illustration peinte** pour chacun des objets de la boutique : une image détaillée, dans un style japonais cartoon proche du manga et de l'animation, et non un pictogramme.

Il s'adresse à un illustrateur comme à un outil de génération d'images. Il contient la direction artistique commune (§ 1 à 6), puis une consigne complète et prête à l'emploi pour chaque objet (§ 8).

Les consignes sont générées à partir de `tools/objets/catalogue.txt` par `python3 tools/objets/generer.py` : pour changer un motif, modifiez le catalogue puis relancez la commande.

## 1. L'image attendue

Chaque image est une **icône d'objet peinte**, du type de celles qu'on trouve dans les boutiques des jeux d'arène : un carré entièrement peint, l'objet en gros plan qui remplit presque tout le cadre, mis en valeur par un fond simple et lumineux. La différence est le style : ici tout est japonais, cartoon, manga et animation.

- **Un seul objet, en gros plan.** Il occupe 85 à 90 % du carré, entier, sans être coupé par les bords.
- **Composition en diagonale.** Les objets longs (sabres, arcs, bâtons, flèches) vont du coin bas-gauche au coin haut-droit ; les objets compacts (gemmes, casques, bols) sont vus de trois quarts, légèrement de dessus.
- **Fond simple, jamais un décor.** Un halo ou un dégradé de la couleur de la classe, plus sombre sur les bords et plus clair derrière l'objet, avec au plus un motif japonais discret en filigrane (vague, nuage, rayons, tomoe).
- **Éclairage de pièce précieuse.** Lumière principale chaude en haut à gauche, liseré de lumière vive sur le bord opposé, reflets nets sur le métal et la laque.
- **Rien d'autre.** Aucun personnage, aucune main, aucun texte, aucun chiffre, aucun cadre ni bordure.
- **Lisible en tout petit.** L'icône est affichée entre 36 et 68 pixels : silhouette franche, peu de détails fins, fort contraste entre l'objet et le fond.

## 2. Style

- **Illustration peinte de style animation japonaise** : cel-shading doux à deux ou trois valeurs, avec un contour encré fin et régulier, brun foncé plutôt que noir.
- **Couleurs chaudes, lumineuses et saturées.** Pas de palette sombre ni réaliste : l'ensemble doit être accueillant, proche d'un dessin animé.
- **Formes rondes et proportions légèrement exagérées** : lames larges, gemmes généreuses, nœuds et pompons bien visibles.
- **Matières lisibles en quelques touches** : acier à reflet net, bois à veines simples, laque brillante, papier légèrement translucide, tissu à grands plis.
- **Lumière chaude venant du haut à gauche**, avec un liseré clair sur le bord opposé pour détacher l'objet du fond.
- **Petits effets magiques** quand l'objet en a (flammes, givre, éclairs, volutes) : stylisés, en aplats lumineux, jamais photoréalistes.
- **Niveau de détail** : riche sur l'objet, quasi nul sur le fond.

Références de registre : artwork d'objet de jeu d'aventure en animation japonaise, estampe modernisée, livre illustré pour la jeunesse. Ne citez ni artiste, ni studio, ni jeu existant dans vos consignes, et ne reprenez l'illustration d'aucun objet d'un autre jeu.

## 3. Format technique

| Élément | Valeur |
|---|---|
| Format | carré, 1024 × 1024 pixels au minimum |
| Fichier | PNG (ou JPEG de haute qualité), sans transparence |
| Cadrage | objet en gros plan, centré, marge d'environ 5 à 8 % sur chaque bord |
| Fond | halo ou dégradé peint, plein cadre, plus clair derrière l'objet, sans bordure |
| Nom de fichier | celui indiqué pour chaque objet, par exemple `objet_133_a_maree.png` |
| Dossier | `assets/ui/objets/` |

Le jeu arrondit lui-même les angles et ajoute le liseré de palier : ne dessinez ni cadre ni coins arrondis.

## 4. Couleurs par classe

La couleur du fond indique la classe de l'objet : on doit pouvoir reconnaître la famille d'un objet avant même d'en distinguer le dessin.

| Classe | Fond (halo) | Motif discret en filigrane |
|---|---|---|
| Combattant | rouge vermillon vers brun rouge | rayons de soleil levant |
| Tireur | jaune doré vers ocre | traits de vent |
| Assassin | violet vers indigo nuit | croissant de lune et brume |
| Mage | bleu vers lavande | étoiles et volutes |
| Défenseur | vert jade vers vert sapin | écailles ou tomoe |
| Soutien | turquoise vers bleu canard | pétales de cerisier |

L'objet lui-même garde ses couleurs naturelles (acier, bois, laque, or, papier) ; il reprend la couleur de la classe par un accent : tresse, gemme, ruban ou lueur.

## 5. Richesse selon le palier

| Palier | Traitement |
|---|---|
| Départ | objet modeste et usé, matériaux simples, charme artisanal |
| Base | objet neuf mais sans ornement, un seul matériau dominant |
| Intermédiaire | ornements visibles : tresse, gravure, cordon, garde travaillée |
| Légendaire | pièce d'exception : accents d'or, élément spectaculaire, aura lumineuse discrète, quelques pétales ou étincelles en suspension |
| Bottes | la paire entière, de trois quarts, l'une légèrement devant l'autre |
| Consommable | nourriture ou boisson appétissante, vapeur ou reflets, présentation soignée |

## 6. Vocabulaire visuel japonais

Armes : katana, wakizashi, tantō, nodachi, naginata, yari, kanabō, kusarigama, kunai, shuriken, arc yumi, flèches à empennage de grue.
Armures : kabuto, menpō, cuirasse dō à lacets, épaulières sode, mailles kusari.
Objets sacrés : ofuda, omamori, magatama, corde shimenawa et ses papiers en zigzag, baguette gohei, perles juzu, torii, lanternes de pierre et de papier, encensoirs.
Vie quotidienne : éventails, gourdes de saké, bols à thé, sandales waraji et geta, pinceaux, rouleaux, grelots.
Créatures, toujours suggérées par un détail et jamais montrées en entier : kitsune, tanuki, kappa, tengu, oni, yūrei, dragon, grue, carpe koï.
Motifs décoratifs : vague, nuage, fleur de cerisier, feuille d'érable, tomoe, soleil rouge.

## 7. Mode d'emploi des consignes

Chaque consigne du § 8 est autonome : elle reprend le style, le sujet, les effets visuels liés aux pouvoirs de l'objet, le fond et le cadrage. Elle peut être donnée telle quelle à un illustrateur ou collée dans un outil de génération d'images.

Pour garder une collection homogène :

1. Produisez d'abord une dizaine d'objets de classes différentes et validez le style.
2. Gardez ensuite ces images comme références de style pour toutes les suivantes.
3. Traitez les objets par classe, pour conserver des couleurs cohérentes.
4. Vérifiez chaque image réduite à 64 pixels avant de la retenir.

Contrôle avant de retenir une image : un seul objet, entier, en gros plan ; pas de texte ni de personnage ; fond de la couleur de la classe, simple et plus clair derrière l'objet ; pas de cadre ; nom de fichier exact.

## 8. Consignes par objet
