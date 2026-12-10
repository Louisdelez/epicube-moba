# Les objets

Epicube MOBA compte **249 objets**, tous au nom et à l'illustration de style japonais. Ils s'achètent à la boutique (**P**), seulement près de la fontaine de sa base, sauf la consultation qui est possible partout.

## Paliers

| Palier | Nombre | Rôle | Prix |
|---|---|---|---|
| Départ | 12 | un objet pour commencer la partie, souvent avec un effet de voie | 350 à 450 |
| Base | 37 | une seule statistique, la brique des recettes | 250 à 1 300 |
| Intermédiaire | 52 | deux statistiques et parfois un effet, fabriqué à partir de deux objets de base | 800 à 1 725 |
| Légendaire | 128 | l'objet complet : plusieurs statistiques et un effet unique | 2 100 à 3 550 |
| Bottes | 14 | la vitesse de déplacement, toutes construites depuis les *Sandales waraji* | 300 à 1 350 |
| Consommable | 6 | potions, élixirs, recharges de balises : utilisés dès l'achat | 75 à 500 |

## Familles

Chaque objet appartient à une famille, reconnaissable à la couleur du fond de son illustration :

| Famille | Couleur | Pour qui |
|---|---|---|
| Combattant | rouge vermillon | attaque, PV, accélération |
| Tireur | jaune doré | vitesse d'attaque, critique, vol de vie |
| Assassin | violet | attaque, létalité, déplacement |
| Mage | bleu lavande | puissance, mana, pénétration magique |
| Défenseur | vert jade | PV, armure, résistance magique |
| Soutien | turquoise | soins, boucliers, mana, vision |

## Fabrication

Comme dans les grands MOBA, un objet coûteux se **fabrique** à partir d'objets moins chers :

- un objet **intermédiaire** = deux objets de base + un supplément ;
- un objet **légendaire** = deux objets (de base ou intermédiaires) + un supplément.

Les composants déjà possédés sont **déduits du prix**, à tous les niveaux de la recette, puis **consommés** à l'achat : ils libèrent leur case. Exemple, la *Lame de la marée* (2 800) :

```
Lame de la marée (2 800)
├── Fourreau d'iaijutsu (1 300)
│   ├── Pierre à affûter (650)
│   ├── Magatama d'azur (350)
│   └── + 300
├── Obi renforcé (900)
└── + 600
```

Avec le *Fourreau* en poche, la *Lame* ne coûte plus que 1 500 ; avec la seule *Pierre à affûter*, 2 150.

On peut ainsi acheter son objet morceau par morceau à chaque retour à la base, et profiter tout de suite des statistiques de chaque composant.

## La boutique

- **Onglets** : *Conseillés* (l'équipement type de son champion et tous ses composants), *Départ*, *Base*, *Interméd.*, *Légendaires*, *Bottes*, *Consom.*
- **Filtres** par famille, et 32 objets par page (molette ou flèches du bas de la boutique pour changer de page).
- **Fiche de l'objet** : statistiques, effets, recette (un clic sur un composant ouvre sa fiche), prix tenant compte de ce qu'on possède.
- **Acheter** : bouton de la fiche, double clic ou clic droit sur l'objet. **Vendre** : clic droit sur l'objet dans l'inventaire.
- L'étoile marque les objets de l'équipement conseillé.

L'inventaire a **six cases**. La potion et la balise ont leurs propres cases.

## Statistiques

Attaque, puissance, PV, mana, armure, résistance magique, vitesse d'attaque, chances de coup critique, vol de vie, accélération des compétences, vitesse de déplacement, régénération des PV et du mana, létalité, pénétration d'armure, pénétration magique (fixe et en pourcentage), omnivampirisme et ténacité.

## Effets

Les objets ajoutent une quarantaine d'effets. Quand on possède plusieurs objets au même effet, seule la valeur la plus forte compte. Quelques exemples :

| Effet | Ce qu'il fait |
|---|---|
| Lame enchantée | après un sort, la prochaine attaque inflige des dégâts bonus |
| Brûlure | les sorts brûlent un pourcentage des PV max de la cible en 3 s |
| Blessures graves | réduit les soins de la cible |
| Givre | les sorts ralentissent |
| Épines | renvoie une partie des dégâts des attaques reçues |
| Dernier rempart | un bouclier quand les PV passent sous 30 % |
| Renaissance | à la mort, revient avec la moitié des PV |
| Coup de grâce | achève les champions sous un seuil de PV |
| Tueur de géants | dégâts bonus contre les cibles qui ont plus de PV max |
| Frénésie | chaque attaque augmente la vitesse d'attaque, jusqu'à 6 fois |
| Trophées | de la puissance ou de l'attaque à chaque élimination |
| Aura | armure et résistance magique pour soi et les alliés proches |
| Rente, Prime | de l'or en plus avec le temps, ou à chaque sbire et monstre tué |

La fiche de chaque objet en donne la description complète et les valeurs exactes.

## Objets à effet actif

Dix-huit objets ont un effet à déclencher : **2** pour le premier objet actif de l'inventaire, **3** pour le second. Une icône de recharge apparaît sur la case.

| Effet actif | Ce qu'il fait | Recharge |
|---|---|---|
| Stase | invulnérable mais immobile un court instant | 120 s |
| Purification | retire ralentissements, étourdissements, brûlures et blessures | 90 s |
| Offrande | soigne soi-même et les alliés proches | 90 s |
| Course | un élan de vitesse pendant 4 s | 60 s |
| Bond | un bond vers le curseur | 60 s |
| Rempart | un bouclier pendant 4 s | 60 s |
| Bourrasque | des dégâts magiques en zone au point visé | 60 s |
| Onde | ralentit les ennemis proches pendant 2 s | 60 s |
| Fureur | vitesse d'attaque et de déplacement pendant 5 s | 60 s |

## Pour les créateurs

Tous les objets sont décrits dans un seul fichier, [`tools/objets/catalogue.txt`](../tools/objets/catalogue.txt), qui génère le code et le guide d'illustration. Voir [OUTILS.md](OUTILS.md).
