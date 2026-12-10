# Jouer à Epicube MOBA

## Le but

Deux équipes, **Bleu** et **Rouge**, partent chacune de leur base. Entre les deux, une ou plusieurs **voies** gardées par des **tourelles**. L'équipe qui détruit le **nexus** de l'autre gagne la partie.

Pour y arriver, on tue des sbires et des monstres pour gagner **de l'or** et **de l'expérience**, on monte ses compétences, on achète des objets à la boutique de sa base, et on pousse les voies avec ses sbires.

## Déroulement d'une partie

1. **Le menu** : choisir une carte (flèches haut et bas) et un champion (flèches gauche et droite), puis **Jouer** (Entrée).
2. **Le départ** : chaque champion apparaît sur la fontaine de sa base avec **500 pièces d'or**. Ouvrir la boutique (**P**) et acheter un objet de départ.
3. **Les vagues** : toutes les **25 secondes**, chaque base envoie une vague de sbires sur chaque voie : trois sbires de mêlée, trois mages, et un canon toutes les trois vagues.
4. **La phase de voie** : donner le coup de grâce aux sbires rapporte l'or ; tout ce qui meurt près de soi rapporte de l'expérience. On gagne aussi 2 pièces d'or par seconde.
5. **Les structures** : chaque voie a ses tourelles, puis un **inhibiteur**. Une fois l'inhibiteur adverse détruit, la voie envoie en plus un **super-sbire** à chaque vague ; l'inhibiteur réapparaît au bout de 4 minutes. Le **nexus** est au fond de la base.
6. **La victoire** : le nexus détruit, l'écran de fin affiche le résultat et le tableau des scores.

Une **tourelle** attaque d'abord les sbires à sa portée, mais vise aussitôt un champion qui frappe un champion allié sous sa protection. Entrer sous une tourelle adverse sans sbires devant soi est donc dangereux.

## Le champion

- **Niveaux** : de 1 à 18. Chaque niveau donne un point de compétence. L'ultime (R) se débloque aux niveaux 6, 11 et 16.
- **Monter une compétence** : cliquer sur le petit « + » au-dessus de la compétence, ou **Ctrl + Q/W/E/R**.
- **Mort** : on réapparaît à la fontaine après quelques secondes, d'autant plus longtemps que le niveau est élevé. Tuer un champion rapporte 300 pièces d'or.
- **Rappel** (**B**) : 7 secondes d'incantation sans bouger, puis retour à la base. La fontaine soigne vite.
- **Potions** (**1**) : 50 pièces d'or, à acheter dans la boutique.

## Commandes

| Touche | Action |
|---|---|
| Clic droit | se déplacer, ou attaquer la cible survolée |
| Q / W / E / R | lancer une compétence vers le curseur |
| Ctrl + Q / W / E / R | monter une compétence d'un rang |
| D | *Saut* : courte téléportation vers le curseur (recharge 150 s) |
| F | *Soin* : rend des PV et accélère brièvement (recharge 150 s) |
| A | attaque-déplacement : avance vers le curseur en attaquant ce qu'on croise |
| S | s'arrêter |
| 1 | boire une potion |
| 2 / 3 | utiliser le premier / le deuxième objet à effet actif de l'inventaire |
| 4 | poser une balise de vision au curseur |
| B | rentrer à la base |
| P | ouvrir ou fermer la boutique |
| Tab (maintenu) | tableau des scores |
| Y | verrouiller ou libérer la caméra |
| Espace | recentrer la caméra sur son champion |
| Molette | zoom ; dans la boutique, changer de page |
| Flèches, bords de l'écran | déplacer la caméra libre |
| Échap | annuler la visée d'une balise, fermer la boutique ou les paramètres, puis pause |

Les touches de compétence suivent les lettres du clavier : sur un clavier AZERTY, ce sont les touches marquées Q, W, E et R.

## Les champions

| Champion | Rôle | Q | W | E | R |
|---|---|---|---|---|---|
| **Kaelen**, Lame boréale | combattant de mêlée | *Frappe givrante* : attaque renforcée qui ralentit | *Égide de glace* : bouclier et vitesse | *Charge* : fonce vers le curseur | *Jugement polaire* : explosion qui étourdit autour de soi |
| **Lyra**, Archère des cimes | tireuse à distance | *Flèche perçante* : traverse tous les ennemis | *Cadence* : forte vitesse d'attaque | *Roulade* : roule vers le curseur | *Flèche cométaire* : très longue portée, étourdit le premier champion touché |
| **Morvane**, Tisseuse d'ombre | mage à distance | *Orbe d'ombre* : blesse le premier ennemi touché | *Zone du néant* : zone qui explose et ralentit | *Lien entravant* : immobilise | *Cataclysme* : énorme explosion différée |
| **Brakk**, Rempart de pierre | tank de mêlée | *Onde de choc* : blesse et ralentit autour de soi | *Peau de pierre* : armure, résistance et régénération | *Grappin* : attire le premier ennemi touché | *Séisme* : bond qui étourdit à l'atterrissage |

Le menu affiche, pour chaque champion, ses points de vie, son attaque et son armure ; une info-bulle détaille chaque compétence (dégâts, coût, recharge).

## Les cartes

| Carte | Format | Ce qu'il y a |
|---|---|---|
| **Pont des cerisiers** | 1 contre 1 | une seule voie sur un grand pont de bois, sans jungle |
| **Vallée des deux sanctuaires** | 3 contre 3 | deux voies, une jungle au centre, des autels et le Daitengu |
| **Val des trois voies** | 5 contre 5 | trois voies, une rivière, une grande jungle, Ryūjin et Raijin |

Les places qui ne sont pas tenues par des joueurs le sont par des bots.

## La jungle

Entre les voies vivent des **yōkai** : kitsune, tanuki, kappa, lanternes et oni. Les camps apparaissent après 35 secondes et reviennent une minute environ après avoir été vidés. Ils rapportent de l'or et de l'expérience.

Trois **grands esprits** apparaissent plus tard (à 4, 5 et 9 minutes) et reviennent 4 à 6 minutes après avoir été vaincus. L'équipe qui en abat un reçoit de l'or et de l'expérience pour chacun de ses champions, 30 % de ses PV, et une **bénédiction** :

| Esprit | Où | Bénédiction |
|---|---|---|
| **le Daitengu** | 3 contre 3 | vitesse de déplacement pendant 90 s |
| **Ryūjin**, le dragon des eaux | 5 contre 5 | forte régénération pendant 90 s |
| **Raijin**, le démon du tonnerre | 5 contre 5 | vitesse d'attaque, armure, vitesse et régénération pendant 150 s |

## La vision

Le **brouillard de guerre** cache tout ce que son équipe ne voit pas : un champion, un sbire, une tourelle ou une balise éclaire autour de lui. Le serveur n'envoie à chaque équipe que ce qu'elle voit, il n'y a donc rien à tricher.

Les **balises de vision** sont dans la septième case, à droite de l'inventaire : jusqu'à 2 charges (une charge revient toutes les 60 secondes), 3 balises posées au plus, 2 minutes de vie chacune. Touche **4** ou clic sur la case, puis clic à l'endroit voulu, à portée du champion.

## L'interface

- **En haut** : le score des éliminations et le chronomètre ; à gauche, les champions des deux équipes et leur état.
- **En bas** : le portrait et le niveau, les quatre compétences avec leur recharge, les sorts d'invocateur, la potion, l'inventaire de six cases, la balise, les PV et le mana, l'or.
- **À gauche** : les statistiques du champion (attaque, puissance, armure, résistance magique, vitesses, critique, accélération).
- **À droite** : la mini-carte, avec ce que voit son équipe.
- **Tab** : le tableau des scores (éliminations, morts, sbires, or, objets).
- **Échap** : la pause, avec les **paramètres** : plein écran, ombres, lueurs, contours, caméra verrouillée au départ, affichage des images par seconde, taille de l'interface, vitesse de la caméra et **résolution de rendu**. Les réglages sont enregistrés dans `parametres.cfg`, à côté du jeu.

Si le jeu ralentit, baisser la **résolution de rendu** (50 à 100 %) : seule la scène 3D est calculée en plus petit, l'interface reste nette.
