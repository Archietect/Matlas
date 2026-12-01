<!-- source: b019e67dd3bd6e8e9b02253624e7115fd9d7c2bd -->
# Calques {#layers}

Tout ce qui est peint sur le terrain dans Massif est un **calque** : le terrain, le
biome, les plantes, le givre et la lave, les arbres et les objets, les tailles d'arbres, les
poches dans la roche, et les annotations. Tous les calques fonctionnent de la même façon :

- choisissez-le dans le panneau **Calques**, et peignez-le avec n'importe quel pinceau (les formes,
  vos propres pinceaux, le pinceau en dégradé pour les terrains) et les filtres du pinceau
  (seulement sur l'herbe, une tranche de hauteur, une pente…) ;
- voyez-le sur la carte et dans la vue 3D, ou masquez-le avec son **œil** ;
- **verrouillez**-le, pour qu'aucun pinceau ne peigne par-dessus ses blocs ni ne l'efface ;
- ouvrez ses **réglages** dans une boîte de dialogue, **dupliquez**-le, **supprimez**-le, ou
  déplacez-le vers le haut ou le bas de sa section ;
- enregistrez-le avec la carte, partagez-le dans un pack, importez-le de WorldPainter,
  et exportez-le.

Un **calque combiné** en peint plusieurs à la fois (voir plus bas).

## Genres et emplacements {#kinds-and-slots}

Un bloc contient **un calque de chaque emplacement**. Peindre un autre calque du
même emplacement sur un bloc prend la place de celui qui s'y trouve, si bien que deux terrains,
deux plantes ou deux essences d'arbres ne s'empilent jamais sur un bloc.

| Genre | Ce qu'il peint | Emplacement |
|---|---|---|
| Terrain | Les blocs du sol : un terrain, un mélange par bruit, un dégradé | Sol |
| Biome | Le biome | Biome |
| Plantes | Herbe, fleurs, tous les blocs qui poussent sur le sol | Couverture |
| Frost, Lave | De la neige sur la terre et de la glace sur l'eau ; l'eau changée en lave | Couverture |
| Arbres et objets | Arbres, rochers, ruines, issus de schematics ou des packs | Arbres |
| Sous-étage | Buissons, noisetiers, houx qui poussent sous les arbres | Sous les arbres |
| Poches souterraines | Gravier, argile, la pierre d'un mod : des amas d'autres blocs dans la roche | Souterrain |
| Tailles d'arbres | Où poussent les buissons, les petits, moyens ou grands arbres | Taille |
| Annotations | Des marques en couleur (les quinze de WorldPainter et celles propres à la carte), peintes ou tracées en courbes, pour planifier la carte | Notes |

L'emplacement **Arbres** est le « base tree » de WorldPainter et l'emplacement **Couverture** sa
« base plant », tels que l'équipe de Conquest Reforged les utilise : un bloc en a un de
chaque. L'emplacement **Sous les arbres** se trouve à côté de l'emplacement Arbres : un calque de sous-étage
pousse sous la canopée du calque d'arbres du bloc, dans l'air que laissent ses
arbres, jamais à travers un tronc ou un houppier. Frost et Lave partagent
l'emplacement Couverture avec les plantes : une mare gelée ne porte pas de fleurs. L'emplacement
**Souterrain** se trouve dans la roche, sous les strates du terrain du
sol : un calque de poches ne rencontre jamais les blocs du sol, sa couverture ni ses
arbres.

Une carte importée de WorldPainter garde à la place ce que WorldPainter permet :
**plusieurs calques d'un même emplacement sur un bloc**, chacun avec sa propre intensité
(trois couverts du sol, une forêt à 50 % et des buissons à 15 %). Ses couverts
se superposent comme WorldPainter les pose (les couverts du sol personnalisés sur
le sol, les plantes par-dessus, le givre et la lave sur le tout) et
l'export fait pousser chacun à son tour ; chacun de ses calques d'arbres y dresse ses arbres
éclaircis selon son intensité. Le panneau Infos les liste tous. En effacer un
avec le bouton droit retire celui-là seul (la couverture en dessous réapparaît) ;
peindre un calque de l'emplacement sur le bloc prend la place de
tous, puisqu'un emplacement en contient un. Une carte sans de tels blocs est enregistrée comme
avant.

L'eau elle-même n'est pas un calque : Inonder, l'outil Rivière et le pinceau Eau
la façonnent. Les niveaux et la sculpture 3D ne sont pas non plus des calques : ils façonnent
le terrain sur lequel reposent les calques.

## Masques {#masks}

Un **masque** est un calque que d'autres calques lisent. **Tailles d'arbres** marque où
poussent les buissons, les petits, moyens et grands arbres, ou des tailles à vous ; un calque d'arbres
peint par-dessus prend ses objets de la taille marquée : peignez
d'abord les tailles, puis un seul pinceau d'essence sur le tout. Les masques ne sont jamais
exportés, et les annotations non plus.

### Tailles d'arbres {#tree-sizes}

Chaque carte a quatre tailles, Buissons, Petits, Moyens et Grands arbres ; les réglages de l'outil
Tailles d'arbres ajoutent des tailles à vous (Tiny, Forest, Open-grown…),
les renomment, les recolorent, et suppriment les vôtres (là où une taille supprimée était peinte,
n'importe quelle taille se dresse). Chaque objet d'un calque a sa taille : réglée à la main dans la
liste d'objets du calque (**Taille d'arbre**), ou **Auto**, devinée d'après sa hauteur
parmi les autres objets du calque laissés sur Auto (le quart le plus bas en buissons,
puis petits, moyens et grands arbres). Là où un calque n'a pas d'objet de la
taille marquée, c'est la taille la plus proche qu'il possède qui se dresse.

Un calque peut être espacé **par canopée** (c'est le cas des nouveaux calques d'objets importés)
ou **sur une grille**. Sur une grille, au plus un objet se dresse dans chaque
carré de l'espacement du calque, quelle que soit sa taille, comme WorldPainter les
place : un espacement assez large pour des houppiers amples laisse les arbres étroits loin
les uns des autres. **Par canopée**, chaque objet a le rayon de son houppier : mesuré
à partir de ses feuilles (jusqu'où, depuis le milieu des feuilles, s'étendent les colonnes
contenant des feuilles, le dixième le plus éloigné étant écarté, pour qu'une branche isolée ou
le tronc ne comptent pas ; un objet sans feuilles est mesuré sur tous ses
blocs), ou réglé à la main dans la liste d'objets (**Étage**). Deux voisins
se dressent au moins aussi loin l'un de l'autre que la somme de leurs rayons, si bien qu'à pleine densité
leurs houppiers se touchent sans se chevaucher, arbres étroits et larges mélangés, et
jamais plus près que l'**Écart minimal** du calque entre les troncs. Les houppiers les plus larges
sont placés en premier et les étroits remplissent ce qu'ils laissent, comme
sous une vraie canopée. Mesuré sur une forêt d'arbres étroits (rayon 1–2) et larges
(5–6) à pleine densité : 61 % du terrain sous un houppier et aucune
clairière de plus de 4,4 blocs de large, contre 32 % et 10,2 blocs sur une grille
de 14. Il en va de même à travers les bords des tuiles, d'après ce qui est peint sur
le sol à cet endroit.

Chaque calque a une **densité de chaque taille**, une part de sa densité : 40 %
de buissons, 100 % de grands arbres… Par canopée, la densité éclaircit les arbres qui
se dressent, laissant des clairières plutôt que de la place pour d'autres. Les houppiers sont des cercles
pour l'instant ; des formes irrégulières pourront venir plus tard.

**Édition ▸ Import de masque…** peint n'importe lequel d'entre eux depuis une image, comme l'Import
mask de WorldPainter : les annotations (pour chaque pixel la plus proche des 15 couleurs, ou une seule
couleur là où l'image est allumée), un calque de n'importe quel emplacement (un couvert du sol, des arbres,
le sous-étage, des poches, une taille d'arbre), un terrain, un biome, l'eau ou la
hauteur. Un pixel gris est une intensité : allumé à partir d'un seuil, ou une part des
colonnes peintes, dispersées. Avec **Remplacer**, **Ajouter**, **Max** et **Min**,
il se combine avec ce qui est peint ; les calques verrouillés gardent leurs colonnes. **Fichier ▸
Exporter une région…** écrit chaque terrain et calque d'une partie de la carte sous forme
d'une telle image, pour la retravailler ailleurs et la réimporter à sa place. Voir Import de masque dans
le guide.

## Calques combinés {#combined-layers}

Un **calque combiné** est un pinceau de plusieurs calques, comme les calques combinés
de WorldPainter : un calque de chaque emplacement qu'il nomme (un terrain, un biome, un
couvert du sol, un calque d'arbres, un calque de sous-étage, une taille d'arbre, un calque
de poches), chacun sur sa **part** des colonnes peintes. Il n'a pas d'emplacement
ni de blocs à lui : un coup de pinceau écrit chacun de ses calques dans son
emplacement, comme le fait l'outil propre à ce calque (verrous compris), en une seule étape à annuler ;
un bloc contient donc toujours un calque de chaque emplacement, et modifier un calque combiné
change ce qu'il peindra ensuite, pas ce qu'il a déjà peint. Une part est tirée
une fois pour toutes : repeindre sur les mêmes blocs peint les mêmes
colonnes. Le bouton droit efface ce qu'il peint : les emplacements qu'il nomme
vidés, le biome remis en automatique, et le terrain rétabli comme le rétablit le bouton droit
de Peindre le terrain. Ses poches vont dans la roche du
sol, quel que soit le niveau modifié. Un calque combiné de WorldPainter arrive
comme un seul calque combiné, ses calques à leurs facteurs.

### Plus tard : objets un bloc plus haut {#later-objects-one-block-up}

Les arbres de Conquest Reforged sont faits pour se dresser un bloc au-dessus du sol, afin
qu'un calque (mousse, racines, un couvert du sol à lui) puisse être peint sous
eux. Les règles propres d'un objet peuvent déjà le rehausser (**Rehaussé de** 1) ; un
réglage valable pour tout le calque, ou un préréglage Conquest qui rehausse ses arbres et laisse un
couvert pousser dessous, est remis à plus tard.

## Ordre, visibilité et verrou {#order-visibility-and-lock}

Le panneau liste d'abord les calques combinés, puis les calques par emplacement, dans
l'ordre où l'export les pose : mélanges de terrains (le sol), couverts
du sol, arbres et objets, sous les arbres, poches souterraines ; puis
les tailles d'arbres et les annotations. Les biomes se peignent depuis
le panneau Biome. Au sein d'une section, l'ordre vous appartient : faites glisser un calque sur
un autre de sa liste, et relâchez-le sur la moitié supérieure de cette ligne pour le placer
au-dessus, sur sa moitié inférieure pour le placer en dessous (une ligne de la couleur d'accent montre
où il ira) ; ou utilisez **Monter** et **Décaler vers le bas** dans son menu. Chaque déplacement
est une étape à annuler, enregistrée avec la carte. Comme un bloc contient un calque de chaque
emplacement, l'ordre change la liste, pas le monde : l'export est le même.

L'**œil** masque un calque sur la carte et dans la vue 3D, pour voir ce qui se trouve
dessous ; l'export l'écrit quand même. Le **verrou** (une ligne le montre à droite
quand on la pointe ; il est aussi dans son menu) protège les blocs d'un couvert du sol, d'un
calque d'arbres ou d'un calque de poches : les pinceaux ne peignent pas d'autre calque de son emplacement
dessus et ne les effacent pas, jusqu'à ce qu'il soit déverrouillé. Les terrains sont protégés comme
WorldPainter les protège, par les filtres du pinceau (**Sauf sur** un terrain).

## Palettes {#palettes}

Les **palettes** rangent les calques comme le font les palettes de WorldPainter : des groupes nommés
de calques de tout genre, affichés en haut du panneau Calques, chacun se repliant
sous son titre. **Nouvelle palette** en crée une ; un calque en rejoint une quand on le
fait glisser dessus, ou par son menu (▸ **Palette**), et il est alors listé dedans
plutôt que dans sa section, sans que ce qu'il est et fait change : son emplacement,
son ordre dans l'export, son verrou et son œil. Glissé sur le titre d'une section,
ou par ▸ Palette ▸ **Retour dans sa section**, il y retourne. Le menu d'une palette
la renomme, la monte ou la descend, ou la supprime : ses calques retournent dans
leurs sections, aucun n'est retiré. Dans une palette, un calque glissé sur
un autre de son genre va au-dessus ou en dessous de celui-ci, comme dans une section ; glissé sur
un calque d'une autre palette, il rejoint cette palette à cet endroit. Les palettes
sont une façon de lister les calques, pas de les peindre : elles ne changent jamais les
blocs de la carte.

L'**œil** d'une palette, à gauche de son titre, masque ou affiche tous ses calques
d'un coup sur la carte et dans les vues 3D, couverts du sol et calques
d'objets confondus, comme le fait l'œil propre à chaque calque (l'export n'est jamais modifié).
Quand certains de ses calques sont masqués et d'autres affichés, c'est un demi-œil, et
un clic les affiche tous. **Alt-clic** sur l'œil, ou ▸ **N'afficher que cette
palette** dans son menu, affiche cette palette seule, comme le
solo de WorldPainter : tous les autres calques de couvert et d'objets sont masqués ; une nouvelle fois, et les calques sont
affichés comme ils l'étaient.

Un calque seul a aussi son **solo** : **Alt-clic** sur son œil, ou ▸ **Solo**
dans son menu, et c'est le seul calque de couvert ou d'objets dessiné sur la carte et
dans les vues 3D (le terrain est toujours dessiné) ; un calque combiné montre le
couvert et les arbres qu'il peint. Son œil prend la couleur d'accent, et l'en-tête de la
carte affiche **Solo : son nom**. Un nouvel Alt-clic sur l'œil, ▸ **Afficher tous les
calques**, ou la pastille dans l'en-tête de la carte, et chaque calque est affiché ou
masqué exactement comme avant le solo. La carte garde un solo quand elle est enregistrée,
avec la visibilité à laquelle revenir.

La carte enregistre ses palettes et quel calque est dans laquelle ; un mélange de terrains,
conservé avec les réglages de l'application plutôt qu'avec la carte, garde aussi sa palette.
Un monde WorldPainter ou un fichier `.layer` apporte chaque calque personnalisé dans la
palette où WorldPainter l'avait rangé, à sa place dans celle-ci ; une palette
masquée dans WorldPainter reste masquée, et une palette en solo reste seule.

Vos propres **pinceaux** ont leurs propres palettes : les groupes du
panneau Pinceaux, chacun un dossier du dossier de pinceaux de Massif. Ils se replient,
se renomment et se suppriment (leurs pinceaux vont dans Pinceaux perso), et un pinceau passe
dans un autre quand on l'y fait glisser ou par son menu.

## Réglages {#settings}

Les réglages d'un couvert du sol ou d'un calque d'arbres s'ouvrent dans une boîte de dialogue à eux
(**Réglages…** dans son menu), et dans Réglages de l'outil pendant qu'on le peint : son
nom et sa couleur (celle d'un couvert du sol avec l'opacité qu'il montre sur la carte),
et ce dont son genre a besoin : les plantes d'un calque de plantes, sa densité
et ce qu'il fait à l'eau (Frost, Lave) ; les objets d'un calque d'arbres et
leurs tailles et canopées, l'espacement (par canopée ou sur une grille), la densité et la densité de chaque taille, la rotation et l'emplacement (Base ou Sous-étage) ; les
blocs d'un calque de poches, sa part de la roche, sa taille et ses hauteurs ; le calque
de chaque emplacement d'un calque combiné et sa part. Un double-clic renomme un calque.
Chaque section a son bouton pour en ajouter un : Nouveau combiné, Nouveau mélange, Nouveau
couvert, Importer des objets…, Nouvelles poches.

## États de bloc d'un couvert du sol {#block-states-of-a-ground-cover}

Les blocs d'un couvert du sol (**Pousse**) se modifient avec leurs états, comme le
sélecteur de blocs de WorldPainter : un clic sur une ligne, ou un bloc tout juste ajouté avec
**Ajouter un bloc**, affiche sous la liste chaque propriété de son bloc
(`layers`, `facing`, `half`, `waterlogged`, `age`…) avec les valeurs qu'elle
accepte, lues dans les fichiers d'états du jeu et des mods (blocs KubeJS
compris) ou dans une liste de blocs faite pour WorldPainter. Deux ou trois valeurs
donnent un contrôle segmenté, davantage une liste ; **Par défaut** omet la propriété,
et le jeu lui donne la sienne. L'état ainsi obtenu est écrit dessous
(`conquest:muddy_autumnal_forest_floor_layer[layers=8,waterlogged=true]`),
et chaque ligne indique ses propriétés après son nom. **Au hasard**, à côté d'une
propriété qu'un couvert peut faire varier (`facing`, `rotation`, `age`, `axis`, pétales et
cornichons de mer), le fait pousser dans tous les sens : une ligne pour chaque valeur, le poids de la ligne
réparti entre elles.

## Réglages des objets {#object-settings}

Un calque d'arbres ou d'objets liste ses objets un par ligne, comme la boîte de dialogue
de calque d'objets de WorldPainter : un clic en choisit un, **Maj+clic** ou
**Maj+↑/↓** une suite, **⌘/Ctrl+clic** en ajoute ou en retire un,
**⌘/Ctrl+A** tous. Les réglages sous la liste sont ceux des
objets choisis : une modification s'applique à chacun, et un réglage qu'ils ne partagent pas
affiche *mixte*. Un objet que deux calques partagent est copié avant que l'un d'eux
le modifie, pour que l'autre le garde tel qu'il était.

La fenêtre propre d'un calque d'arbres ou d'objets (**Réglages…** dans son menu) est large,
pour des calques de centaines de schematics : à gauche, la haute liste de ses
objets, avec une recherche (par nom ou fichier) et un tri (**Importé**,
**Nom**, **Hauteur**, **Fréquence**), chaque ligne avec son image, ses
mesures, sa taille d'arbre et sa part du calque ; **Ajouter des objets…** au-dessus.
À droite, les réglages du calque, et sous eux ceux des
objets choisis, avec **Take out of the layer**. La sélection fonctionne comme plus haut,
dans l'ordre affiché. Chaque volet défile indépendamment ; faites glisser le coin de la
fenêtre pour l'agrandir ou la rétrécir, et elle se rouvre à cette taille.

Les tailles à vous se créent là où on s'en sert : **Nouvelle taille…** à la fin
de la liste **Taille d'arbre** d'un objet en ajoute une et la donne aux objets
choisis, et **Nouvelle taille** sous **Densité de chaque taille** en ajoute une à la
carte. Renommez-les, et peignez-les, avec l'outil Tailles d'arbres.

Chaque objet a sa **fréquence** par rapport aux autres et son **origine**,
le bloc de l'objet posé à l'emplacement, sur le sol. Avec **Règles propres**, il
a tous les attributs de la boîte de dialogue d'objet de WorldPainter, à la place de la rotation,
du miroir, de Sous l'eau et de Remplacer le sol de son calque (Seulement sur la terre et Enfoncement
du calque s'appliquent toujours) :

| Réglage | Ce qu'il fait |
|---|---|
| Tourné, En miroir | Au hasard, ou toujours comme réglé |
| Hauteur, Rehaussé de, Varié de | Sur le sol ou à une hauteur fixe ; d'autant de blocs plus haut ; jusqu'à autant plus haut ou plus bas, au hasard |
| Sur la terre, Sous l'eau, Sur l'eau, Sous la lave, Sur la lave | Où il peut se dresser : sur le sol sec, au fond ou à la surface de l'eau et de la lave |
| Sur l'air | À une hauteur fixe au-dessus du sol, il flotte au lieu d'être omis |
| Heurte le fond | Posé sur l'eau, ses blocs sous l'eau s'arrêtent au fond |
| Prolonge ses fondations | Ses blocs les plus bas se prolongent jusqu'au sol là où il flotterait |
| Heurte | Au-dessus du sol, il ne prend la place que de l'air (Tous), de l'air, de l'eau et des plantes (Plein), ou de n'importe quoi (Aucun) |
| Remplace sous terre | Tous ses blocs dans le sol le remplacent, ses blocs pleins, ou aucun (ils ne font que remplir l'air) |
| Feuilles | Telles quelles, rendues périssables, ou jamais |
| Immergés | Selon l'eau dans laquelle il se trouve, ou comme l'objet les a |
| Relie clôtures et vitres | Ses clôtures, vitres, barreaux et murets se relient à leurs voisins en lui |
| Placé comme de l'air | Un de ses blocs écrit comme de l'air : un creux dans le sol |

La carte et la vue 3D montrent où se dresse chaque objet, tourné et rehaussé
comme le disent ses règles ; les règles de ses blocs (collisions, feuilles, liaisons, air) relèvent de
l'export. Les objets sans règles propres s'exportent octet pour octet comme avant.

## Enregistrement, packs, WorldPainter et export {#saving-packs-worldpainter-and-export}

- La carte enregistre chaque calque, ses réglages et ce qui est peint, ainsi que ses
  calques combinés.
- Un pack (`.massifpack`) transporte des terrains, des calques de plantes et des calques d'arbres avec
  leurs réglages et leur emplacement, pour les partager ; ce qui est peint reste dans la carte.
- Un `.world` de WorldPainter fait entrer ses calques comme calques de Massif : voir le tableau dans
  le guide (Calques ▸ Les calques de WorldPainter dans Massif).
- Un `.layer` de WorldPainter (un calque personnalisé exporté depuis son menu) entre
  aussi comme calques de Massif, à titre expérimental : voir plus bas.
- L'export écrit le sol, puis le biome, les poches dans la roche
  sous les strates du sol, la couverture, les arbres et enfin le sous-étage,
  chaque bloc contenant un calque de chaque emplacement.

## Fichiers de calques WorldPainter (expérimental) {#worldpainter-layer-files-experimental}

**Importer un calque WorldPainter…**, en haut du panneau Calques, lit des
fichiers `.layer`, plusieurs à la fois ; les déposer sur la fenêtre fait de même.
Chacun devient des calques de la carte, selon la même correspondance que pour un `.world`, et le
premier créé est choisi pour peindre. Un rapport dit ce que chacun est devenu et
ce qui n'a pas été repris.

| `.layer` de WorldPainter | Dans Massif |
|---|---|
| Calque de plantes | Un couvert du sol des mêmes plantes, dans les mêmes parts, sur des blocs valides seulement s'il le demandait |
| Calque d'objets personnalisés (Bo2, schematics, structures) | Un calque d'objets de ses objets, lus depuis le fichier, avec leur décalage, fréquence, densité et grille, et chaque attribut de chaque objet comme ses règles propres (voir Réglages des objets) ; les arbres du pack d'arbres de WorldPainter, ceux du pack lui-même |
| Calque de couvert du sol | Posé sur le terrain : un couvert du sol de ses blocs, aussi haut qu'il est épais. Prenant la place du dessus du terrain : un terrain de ses blocs, sur cette profondeur (dans un `.world`, un couvert du sol sur le sol abaissé d'autant) |
| Calque de poches souterraines | Des poches souterraines des mêmes blocs, aussi fréquentes et aussi grandes, entre les mêmes hauteurs |
| Calque combiné | Un calque combiné : son terrain (un terrain personnalisé tiré du matériau écrit avec lui), son biome, et le premier calque de chaque emplacement qu'il contient, à son facteur ; les autres qu'il contient deviennent des calques à part entière |
| Calques de tunnels et flottants | Non repris : Massif creuse et élève le terrain avec Creuser et les niveaux pleins |
| Calques d'annotations personnalisés | Non repris depuis un fichier `.layer` ; un `.world` les fait entrer comme calques d'annotations, superposés, dans leurs palettes |

Non repris non plus, et signalé dans le rapport : les entités des objets
d'un calque d'objets personnalisés (un objet fait seulement d'air ou d'entités est
vide) et l'ancienne forme de leur Replace with air ; la forme du bord et le bruit
d'un couvert du sol ; la terre labourée sous les cultures. Un
calque de la carte n'est jamais modifié : un calque portant le nom d'un calque du fichier
mais avec d'autres réglages reste tel quel, celui du fichier devenant un calque à part
(« Meadow 2 ») ; un calque de plantes importé deux fois donne un seul couvert du sol.

## Pour les développeurs {#for-developers}

- Chaque emplacement est un plan de la tuile : `terrain`, `biome`, `cover`, `objects`
  (Arbres), `understory` (Sous les arbres), `pockets` (Souterrain), `sizes`
  (Taille) et `annotations` (Notes) ; un plan contient 0 pour aucun, ou le
  numéro du calque dans le registre (`TerrainId`, `BiomeId`,
  `Registry::covers`, `Registry::object_layers`, `Registry::pockets` ; pour les
  annotations de 1 à 15, les couleurs de WorldPainter, puis celles propres à la carte dans
  `Registry::annotations`, jusqu'à 255, chacune avec son opacité). Les calques
  d'annotations (les couleurs propres à la carte avec un nom) se chevauchent, ils ne sont donc pas dans
  le plan mais dans les calques empilés de la colonne (`Tile::stacked`, entrées de
  `layer_stack::Kind::Note`) ; `Tile::notes` donne toutes les annotations d'une
  colonne, celle du plan en premier. Un plan n'est écrit que là où il contient
  quelque chose, si bien que les cartes qui n'en ont pas sont inchangées, et une version qui ne
  connaît pas un plan le garde tel qu'elle l'a lu.
- Chaque emplacement est peint par `ops::paint_plane` : le pinceau, sa touche, les
  filtres et la sélection s'appliquent à tous. `History::locks`
  (`registry::Locks::of`, réglé par l'outil avant qu'il peigne) contient les
  couverts, calques d'objets et calques de poches verrouillés ; `paint_plane` saute une colonne dont
  le calque dans ce plan est verrouillé, en peignant comme en effaçant.
- `order` (couverts, calques d'objets, calques de poches) est la place d'un calque dans sa section du
  panneau ; `locked` son verrou ; `hidden` son œil. Aucun d'eux ne change
  l'export.
- Les blocs d'un calque de poches sont ceux du registre (`BlockId`), comme ceux d'un terrain.
  `pockets::Pockets` dit quel bloc d'une colonne appartient à une poche, le même
  pour l'export, la vérification de survie et la coupe de la fenêtre Minerais
  (`ores::rock_at` prend les poches de la colonne), afin qu'ils concordent bloc
  pour bloc, minerais compris.
- `objects::tile_placements` dresse d'abord les objets de l'emplacement Arbres et ensuite ceux de
  l'emplacement Sous les arbres, avec l'objet de la taille que demande le plan Taille
  (`ObjectLayerDef::pick`) ; l'export ne pose les blocs du sous-étage
  que dans l'air, l'eau et les plantes.
- Les packs transportent `CoverDef` (avec `frost` et `lava`), `TerrainDef` et
  `ObjectLayerDef` (avec `understory`).
- `massif_legacy::layer_file::read_layer_file` lit un `.layer` (gzip, puis
  un flux Java d'un seul `CustomLayer`) avec le `Converter` de l'import
  d'un `.world` dans une copie du registre de la carte, restaure tout calque de la
  carte que la conversion a remplacé par son nom, et renvoie ce qui a été créé
  (`Made`) et omis (`LeftOut`). Échantillons : `crates/massif-legacy/tests/data/layers`,
  écrits par `tools/wp-layers/MakeLayers.java` avec les classes de WorldPainter ;
  `MASSIF_WP_LAYERS=<folder>` en lit d'autres (objets tiers).
- Un calque combiné (`combined::CombinedDef`, dans `Registry::combined`)
  contient des `Component`, un de chaque `Part`, avec le numéro du calque dans son
  emplacement et sa part. `CombinedDef::to_paint` les lit par rapport au
  registre (un calque supprimé omis, un calque d'arbres dans l'emplacement où il se trouve
  désormais) et `ops::paint_parts` les peint à travers `paint_plane`, la
  part étant un masque des colonnes tiré d'une graine de la partie.

## Étapes {#steps}

1. **Des emplacements pour les arbres, les tailles et le reste des calques de WorldPainter**
   (livré) : les emplacements Arbres et Sous les arbres, le masque Taille et son
   outil, les quatre tailles de chaque sorte d'arbre des packs ; grottes, tunnels,
   couverts du sol personnalisés et calques combinés depuis un `.world`.
2. **Un seul panneau Calques et le verrou** : les sections par emplacement (mélanges
   de terrains, couverts du sol, arbres et objets, sous les arbres, tailles d'arbres,
   annotations), chaque ligne avec son œil et son verrou, un menu avec
   Réglages…, Peindre, Renommer, Dupliquer, Monter et descendre, Verrouiller, Masquer et
   Retirer, et une boîte de dialogue avec les réglages d'un couvert ou d'un calque d'arbres ;
   les pinceaux sautent les blocs d'un calque verrouillé (livré).
3. **Poches souterraines** : l'emplacement Souterrain et son outil, des calques de poches
   de n'importe quels blocs avec leur part de la roche, leur taille et leurs hauteurs
   (`PocketDef::block_at`, les mêmes blocs pour l'export et chaque décompte),
   et les poches souterraines de WorldPainter depuis un `.world`.
4. **Calques combinés** : un calque qui en peint plusieurs à la fois (un
   terrain, un biome, un couvert, un calque d'arbres, des poches), chacun sur sa propre
   part, avec un éditeur à lui ; les calques combinés de WorldPainter
   en deviennent un.
