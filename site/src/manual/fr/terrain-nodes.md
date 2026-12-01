<!-- source: c12aa02b0e4ebe8e9f336a1353fca093dd02389d -->
# Nœuds des graphes de terrain {#terrain-graph-nodes}

<!-- Written by massif-terrain (format::catalog_markdown); do not edit by hand: `MASSIF_WRITE_DOCS=1 cargo test -p massif-terrain --test format` writes it again. -->

Tous les types de nœuds qu'un graphe de terrain de Massif peut utiliser, avec leurs entrées, leurs sorties, leurs réglages et un exemple. Le schéma JSON des graphes est `terrain-graph.schema.json`, à côté de ce fichier.

## Comment un graphe est construit {#how-a-graph-is-built}

- Un graphe est un objet JSON : `{ "format": "massif.terrain-graph", "version": 3, "terrain": { … }, "nodes": { … } }`. Seul `nodes` est requis ; `terrain` peut donner la taille du terrain, `size` (en blocs de côté, celle de la carte si elle est omise), sa graine `seed` et son niveau de la mer `sea_level`.
- Chaque nœud a un identifiant qui lui est propre (lettres, chiffres, `_` et `-`), par lequel les autres le désignent et qui ne change jamais, et un `type` tiré de ce catalogue. `name` est ce que l'éditeur affiche, libre à vous de le changer. Leur ordre n'a pas d'importance.
- Une entrée nomme ce qui l'alimente : le nom d'un nœud (sa première sortie), ou `name.output` pour une autre de ses sorties. Une entrée facultative omise vaut ce qu'indique le catalogue ; une entrée requise omise met le nœud en échec, ainsi que tout ce qui le suit.
- Les réglages omis prennent leur valeur par défaut ; un nombre hors de la plage d'un réglage y est ramené, avec un avertissement.
- Les positions (points, courbes) sont des fractions du côté du terrain, de 0 (ouest, nord) à 1 (est, sud). Les distances, largeurs et hauteurs sont en blocs, un bloc valant un mètre. Les hauteurs sont absolues : la mer se trouve au niveau de la mer du monde (62 sauf indication contraire de la carte), et Minecraft permet de construire de y −64 à 320. Une carte de 16k mesure 16384 blocs de côté.
- Un nœud `output.map`, la Sortie de carte, indique ce que la carte reçoit : sa hauteur, et si vous le souhaitez son eau, son albédo, ses terrains, ses biomes, sa température, son humidité, sa végétation, ses grottes, ses couches et n'importe quel masque (`mask.<name>`). Chaque entrée laissée vide conserve ce que la carte possède, comme l'indique le catalogue.
- Les connecteurs ont des types : hauteur (en blocs), masque (de 0 à 1), couleur, vecteur, terrain et biome. Une hauteur et un masque s'alimentent l'un l'autre tels quels ; une couleur alimente un nombre par sa luminosité, un nombre alimente une couleur sous forme de gris ; un terrain ou un biome n'alimente que son propre type.
- Un réglage marqué comme pilotable peut suivre un champ : connectez une hauteur ou un masque à l'entrée `@<setting>`, et chaque endroit prend la valeur que le champ y a.
- Les simulations (érosion, précipitations, humidité…) travaillent sur tout le terrain à la résolution des simulations ; les vues plus fines en reprennent le changement qu'elles ont apporté.
- Une graine omise est tirée de l'identifiant du nœud, de sorte que deux nœuds ne se répètent jamais ; `terrain.seed` les change toutes.
- Un composite est un nœud qui contient un graphe : `massif:<name>` (fourni avec Massif, comme `massif:mountain`) ou `project:<name>` (défini sous les `components` du document, chacun avec son `label`, ses `inputs`, ses `outputs`, ses réglages exposés `exposed` et ses `nodes` ; à l'intérieur, `in.<name>` désigne son entrée). Ses `params` sont les réglages qu'il expose. `"bypass": true` met un nœud hors circuit, ce qu'il alimente prenant alors sa première entrée.
- Les `frames` regroupent des nœuds sous un titre et une couleur (`#rrggbb`), et s'imbriquent (`parent`) ; elles ne changent jamais le terrain.
- `massif-cli terrain validate graph.json` indique ce qui ne va pas, chaque erreur avec son chemin (`nodes.hills.params.hieght`) et le nom qui était probablement voulu. `massif-cli terrain patch` modifie un graphe une étape à la fois : `add`, `set`, `link`, `unlink`, `remove`, `rename` (le nom affiché), `bypass`, `frame`, `unframe`, `group` (des nœuds dans un nouveau composite), `ungroup`, `expose`, `unexpose`, `inside` (des étapes à l'intérieur d'un composite), `port`, `unport`, `output`, `unoutput` (les entrées et sorties d'un composite), `fork` (une copie modifiable d'un composite fourni), ou un JSON Patch.

## Connecteurs {#sockets}

| Type | Transporte | Alimente |
|---|---|---|
| `height` | Les hauteurs du sol, en blocs. | `height`, `mask`, `color` |
| `mask` | Une valeur de 0 à 1 en chaque endroit : où se trouve quelque chose, et dans quelle mesure. | `height`, `mask`, `color` |
| `color` | Une couleur en chaque endroit. | `height`, `mask`, `color` |
| `vector` | Une direction et son intensité en chaque endroit : le vent, le sens d'écoulement de l'eau. | `vector` |
| `terrain` | Un terrain (le matériau des blocs) en chaque endroit. | `terrain` |
| `biome` | Un biome du jeu en chaque endroit. | `biome` |
| `layer` | Un calque peint du monde en chaque endroit (couverture du sol, objets, poches, grottes, annotations), et son intensité. | `layer` |
| `points` | L'emplacement des choses : des points avec une rotation, une échelle, un type et des nombres qui leur sont propres. | `points` |
| `splines` | Des lignes à travers le terrain : routes, rivières, murs, chacune avec une largeur et un type. | `splines` |
| `footprints` | Le sol qu'occupent les choses : des rectangles de colonnes, avec le côté vers lequel ils font face et leur entrée. | `footprints` |
| `instances` | Ce qui s'y dresse : un bâtiment d'un pack, une structure du jeu, un objet, chacun placé et orienté. | `instances` |
| `density` | Un champ dans le volume, négatif à l'intérieur de la matière : grottes, arches, surplombs. | `density` |

## Entrées {#inputs}

### Carte — `input.map` {#map--inputmap}

La carte telle qu'elle est : son sol, son eau, ses terrains et ses biomes, relus chaque fois que la carte change. Partez de la carte que vous avez peinte ou importée : faites-y passer l'érosion, mettez des rivières dans ses vallées, colorez-la d'après son relief, gardez ses terrains là où un masque le dit. Eau vaut 1 là où de l'eau recouvre le sol, Niveau donne la surface de l'eau. Les niveaux que le graphe écrit lui-même sont exclus.

Il lit la carte telle qu'elle est, et la suit quand elle change.

Sorties :

- `height` (hauteur) — La hauteur du sol.
- `water` (masque) — 1 là où de l'eau recouvre le sol.
- `level` (hauteur) — La surface de l'eau là où il y a de l'eau, celle du sol ailleurs.
- `terrain` (terrain) — Le terrain de chaque colonne.
- `biome` (biome) — Le biome de chaque colonne.
- `color` (couleur) — Les couleurs des terrains.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "map": { "type": "input.map" },
    "out": { "type": "output.map", "inputs": { "height": "map" } }
  }
}
```

### Carte de hauteurs — `input.heightmap` {#heightmap--inputheightmap}

Une image de carte de hauteurs transformée en relief : le noir à Bas, le blanc à Haut, posée sur un rectangle du terrain. Choisissez le fichier (PNG, TIFF, JPEG, BMP, OpenEXR ou un RAW carré d'échantillons 16 bits ; les gris 16 bits et les flottants EXR gardent leur précision, la plus basse valeur d'un EXR en noir et la plus haute en blanc), puis son emplacement : X, Z, Largeur et Profondeur en fractions du terrain, Rotation, et la manière dont sa forme s'adapte. En dehors, le relief vaut Bas (ou l'image se répète quand Répéter est activé) ; la sortie Masque indique où se trouve l'image, en s'estompant sur Fondu des bords, pour fondre plusieurs cartes de hauteurs entre elles ou une carte de hauteurs dans un relief généré.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Sorties :

- `height` (hauteur) — Le relief que donne l'image.
- `mask` (masque) — 1 là où se trouve l'image, s'estompant sur ses bords.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `file` | fichier | — | .png, .tif, .tiff, .jpg, .jpeg, .bmp, .raw, .r16, .exr | La carte de hauteurs : une image (les gris 16 bits gardent leur précision), un OpenEXR de flottants (sa plus basse valeur en noir, sa plus haute en blanc) ou un RAW carré d'échantillons 16 bits. |
| `low` | nombre | 40 | -2048 à 4096 blocs | La hauteur que représente le noir, en blocs. Habituellement de -64 à 320. |
| `high` | nombre | 200 | -2048 à 4096 blocs | La hauteur que représente le blanc, en blocs. Habituellement de -64 à 320. |
| `x` | nombre | 0 | -4 à 4 fraction du côté du terrain | Où se trouve le bord ouest de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de -0.5 à 1.5. |
| `z` | nombre | 0 | -4 à 4 fraction du côté du terrain | Où se trouve le bord nord de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de -0.5 à 1.5. |
| `width` | nombre | 1 | 0.001 à 16 fraction du côté du terrain | La largeur de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de 0.01 à 2. |
| `depth` | nombre | 1 | 0.001 à 16 fraction du côté du terrain | La profondeur (du nord au sud) de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de 0.01 à 2. |
| `rotation` | nombre | 0 | -180 à 180 degrés | De combien l'image est tournée autour de son milieu, en degrés. |
| `fit` | choix | `stretch` | `stretch`, `contain`, `cover` | Comment la forme de l'image s'accorde à celle du rectangle. `stretch` : l'image remplit le rectangle, étirée si sa forme diffère. `contain` : l'image entière dans le rectangle, sa forme conservée. `cover` : le rectangle rempli, la forme de l'image conservée, ses bords rognés. |
| `edge` | nombre | 0 | 0 à 16000 blocs | Sur quelle distance à l'intérieur de ses bords le masque de l'image s'estompe, en blocs. Habituellement de 0 à 1000. |
| `tile` | booléen | false |  | Répète l'image au-delà de son rectangle. |
| `invert` | booléen | false |  | Lit le blanc comme bas et le noir comme haut. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "heightmap": { "type": "input.heightmap", "params": { "file": "heightmap.png" } },
    "out": { "type": "output.map", "inputs": { "height": "heightmap" } }
  }
}
```

### Image — `input.image` {#image--inputimage}

Une image lue comme un masque (l'un de ses canaux, sur une plage) et comme des couleurs : une carte des températures ou des précipitations, un masque peint, une carte de couleurs satellite. Choisissez le fichier et son emplacement, comme pour une carte de hauteurs. Canal choisit laquelle de ses valeurs devient le masque, Bas et Haut les valeurs lues comme 0 et 1 (une carte des températures enregistrée de −30 à 45 °C se lit avec Bas à −30 et Haut à 45 pour donner un masque de température). La sortie Couleur donne ses couleurs, pour l'Albédo de la Sortie de carte.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Sorties :

- `mask` (masque) — Le canal lu, de 0 à 1.
- `color` (couleur) — Les couleurs de l'image.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `file` | fichier | — | .png, .tif, .tiff, .jpg, .jpeg, .bmp, .exr | L'image : une carte climatique, un masque peint, une carte de couleurs. |
| `channel` | choix | `luminance` | `luminance`, `red`, `green`, `blue`, `alpha` | Laquelle des valeurs de l'image forme le masque. `luminance` : la luminosité de l'image. `red` : le canal rouge. `green` : le canal vert. `blue` : le canal bleu. `alpha` : le canal alpha (opacité). |
| `low` | nombre | 0 | -1000 à 1000 | La valeur lue comme 0. Habituellement de 0 à 1. |
| `high` | nombre | 1 | -1000 à 1000 | La valeur lue comme 1. Habituellement de 0 à 1. |
| `invert` | booléen | false |  | Inverse le masque. |
| `x` | nombre | 0 | -4 à 4 fraction du côté du terrain | Où se trouve le bord ouest de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de -0.5 à 1.5. |
| `z` | nombre | 0 | -4 à 4 fraction du côté du terrain | Où se trouve le bord nord de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de -0.5 à 1.5. |
| `width` | nombre | 1 | 0.001 à 16 fraction du côté du terrain | La largeur de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de 0.01 à 2. |
| `depth` | nombre | 1 | 0.001 à 16 fraction du côté du terrain | La profondeur (du nord au sud) de l'image, en fraction du terrain. En fraction du côté du terrain. Habituellement de 0.01 à 2. |
| `rotation` | nombre | 0 | -180 à 180 degrés | De combien l'image est tournée autour de son milieu, en degrés. |
| `fit` | choix | `stretch` | `stretch`, `contain`, `cover` | Comment la forme de l'image s'accorde à celle du rectangle. `stretch` : l'image remplit le rectangle, étirée si sa forme diffère. `contain` : l'image entière dans le rectangle, sa forme conservée. `cover` : le rectangle rempli, la forme de l'image conservée, ses bords rognés. |
| `tile` | booléen | false |  | Répète l'image au-delà de son rectangle. |
| `outside` | nombre | 0 | 0 à 1 | La valeur du masque en dehors de l'image. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "image": { "type": "input.image", "params": { "file": "heightmap.png" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "image" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### World file (1.2) — `legacy.file_input` {#world-file-12--legacyfile_input}

Un monde importé (le .world de WorldPainter, le .massif de Massif) : sa surface, son eau et ses couleurs. Chemin est le fichier du monde ; Ajustement l'étire sur le terrain, ou le pose à ses propres blocs. Bas et Haut sont les hauteurs que représentent le noir et le blanc d'une carte de hauteurs (Carte de hauteurs les lit mieux).

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Sorties :

- `height` (hauteur) — La surface du monde.
- `water` (masque) — Là où se trouve de l'eau.
- `colour` (couleur) — La couleur de son sol.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `path` | fichier | — | .world, .massif, .png, .r16, .r32 | Le fichier. |
| `low` | nombre | 40 | -4096 à 4096 blocs | La hauteur que représente le noir. En blocs. |
| `high` | nombre | 220 | -4096 à 4096 blocs | La hauteur que représente le blanc. En blocs. |
| `fit` | booléen | true |  | Étiré sur le terrain, ou à ses propres blocs. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "file_input": { "type": "legacy.file_input", "params": { "path": "heightmap.png" } },
    "out": { "type": "output.map", "inputs": { "height": "file_input" } }
  }
}
```

## Primitives {#primitives}

### Constante — `pattern.constant` {#constant--patternconstant}

La même hauteur partout. Un sol plat à une seule hauteur : une base sur laquelle construire, ou un niveau à combiner avec un autre relief.

Sorties :

- `height` (hauteur) — La hauteur, partout.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `value` | nombre | 64 | -2048 à 4096 blocs | La hauteur du sol partout, en blocs. Habituellement de -64 à 320. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "constant": { "type": "pattern.constant" },
    "out": { "type": "output.map", "inputs": { "height": "constant" } }
  }
}
```

### Bruit — `noise.fbm` {#noise--noisefbm}

Un bruit fractal : du relief à toutes les échelles, de ses plus grandes formes jusqu'au détail fin. La base de la plupart des paysages. Échelle est la taille des plus grandes formes ; chaque octave ajoute un détail deux fois plus petit (lacunarité) et plus faible (rugosité). Vallonné donne des collines, Crêtes des lignes de crêtes montagneuses, Boursouflé des buttes arrondies. Hauteur est l'écart entre les points les plus bas et les plus hauts, Base la hauteur des plus bas.

Sorties :

- `height` (hauteur) — Le relief, de Base à Base + Hauteur.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `style` | choix | `fbm` | `fbm`, `ridged`, `billow` | Comment les octaves s'additionnent. `fbm` : octaves additionnées : collines et vallées douces. `ridged` : octaves repliées en crêtes vives, des arêtes plus fines se ramifiant là où les plus grossières sont hautes : des chaînes de montagnes. `billow` : octaves repliées dans l'autre sens : des buttes bouffies et arrondies, séparées par des plis. |
| `scale` | nombre | 1000 | 2 à 65536 blocs | La largeur des plus grandes formes, en blocs. Habituellement de 16 à 8000. |
| `height` | nombre | 200 | 0 à 4096 blocs | L'écart entre les points les plus bas et les plus hauts, en blocs. Habituellement de 0 à 1000. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 40 | -2048 à 4096 blocs | La hauteur des points les plus bas, en blocs. Habituellement de -64 à 320. Un champ connecté à l'entrée `@base` le pilote endroit par endroit. |
| `octaves` | entier | 8 | 1 à 16 | Les octaves additionnées : chacune ajoute un détail deux fois plus fin. |
| `roughness` | nombre | 0.5 | 0.05 à 0.95 | La force de chaque octave par rapport à la précédente : plus elle est haute, plus le relief est rugueux. |
| `lacunarity` | nombre | 2 | 1.2 à 4 | Combien chaque octave est plus fine que la précédente. |
| `offset_x` | nombre | 0 | -1000000 à 1000000 blocs | Décale le bruit vers l'est, en blocs. Habituellement de -10000 à 10000. |
| `offset_z` | nombre | 0 | -1000000 à 1000000 blocs | Décale le bruit vers le sud, en blocs. Habituellement de -10000 à 10000. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "fbm": { "type": "noise.fbm" },
    "out": { "type": "output.map", "inputs": { "height": "fbm" } }
  }
}
```

### Bruit érodé — `noise.eroded` {#eroded-noise--noiseeroded}

Un bruit fractal dont le détail fin s'efface sur les pentes et se rassemble sur les hauteurs : des flancs lisses, des vallées ramifiées, l'aspect d'un relief érodé sans le simuler. Chaque octave est affaiblie là où les plus grossières sont en pente (d'après Iñigo Quilez), si bien que les pentes restent lisses et que le détail reste sur les crêtes et dans les creux. Érosion en règle la force. Une base rapide pour des collines et de vieilles montagnes, ou un masque qui suit la structure du relief.

Sorties :

- `height` (hauteur) — Le relief, de Base à Base + Hauteur.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `scale` | nombre | 1200 | 2 à 65536 blocs | La largeur des plus grandes formes, en blocs. Habituellement de 16 à 8000. |
| `height` | nombre | 120 | 0 à 4096 blocs | L'écart entre les points les plus bas et les plus hauts, en blocs. Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 62 | -2048 à 4096 blocs | La hauteur des points les plus bas, en blocs. Habituellement de -64 à 320. Un champ connecté à l'entrée `@base` le pilote endroit par endroit. |
| `erosion` | nombre | 1.5 | 0 à 6 | La force avec laquelle les pentes lissent les octaves plus fines. |
| `roughness` | nombre | 0.5 | 0.05 à 0.95 | La force de chaque octave par rapport à la précédente. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "eroded": { "type": "noise.eroded" },
    "out": { "type": "output.map", "inputs": { "height": "eroded" } }
  }
}
```

### Cellules — `noise.cells` {#cells--noisecells}

Un bruit cellulaire (Voronoï) : des points répartis à raison d'un par cellule, et une valeur qui dépend de la place d'un échantillon parmi eux — des cuvettes, des coussins, des crêtes le long des bords, ou une mosaïque. Échelle est l'écartement des points, Dispersion la distance dont ils s'écartent d'une grille. Distance creuse des cuvettes rondes autour des points, Bords des crêtes entre les cellules (boue séchée, roche craquelée), Cellules une mosaïque de pièces plates (terrasses, champs). Hauteur et Base placent le résultat en blocs ; pour un masque, 1 et 0.

Sorties :

- `height` (hauteur) — Les cellules, de Base à Base + Hauteur.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `mode` | choix | `edges` | `f1`, `f2`, `edges`, `cells` | La valeur que prend un échantillon. `f1` : la distance au point le plus proche : des cuvettes rondes autour de chaque point, haut entre eux. `f2` : la distance au deuxième point le plus proche : des cellules douces, comme des coussins. `edges` : la distance au bord entre deux cellules : des crêtes le long des bords (des fissures une fois inversé). `cells` : une valeur par cellule : une mosaïque de pièces plates. |
| `scale` | nombre | 300 | 2 à 65536 blocs | L'écartement des points, en blocs. Habituellement de 8 à 4000. |
| `jitter` | nombre | 0.9 | 0 à 1 | La distance dont les points s'écartent d'une grille. |
| `height` | nombre | 1 | -4096 à 4096 blocs | L'écart entre la plus basse et la plus haute valeur (1 pour un masque). En blocs. Habituellement de 0 à 200. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 0 | -2048 à 4096 blocs | La plus basse valeur (0 pour un masque). En blocs. Habituellement de -64 à 320. Un champ connecté à l'entrée `@base` le pilote endroit par endroit. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "cells": { "type": "noise.cells" },
    "out": { "type": "output.map", "inputs": { "height": "cells" } }
  }
}
```

### Dégradé — `pattern.gradient` {#gradient--patterngradient}

Une valeur qui monte d'un point à un autre, en ligne droite ou autour du premier : incliner un relief, estomper un masque vers une côte, soulever un dôme. Placez les deux extrémités dans la vue : la valeur vaut 0 au premier point et 1 au second (Radial : 0 au premier, 1 à la distance du second), façonnée par le Profil ; Hauteur et Base la placent en blocs. Multipliez un relief par lui pour le faire disparaître progressivement, ou ajoutez-le pour incliner le terrain vers la mer.

Sorties :

- `value` (masque) — De Base au premier point à Base + Hauteur au second.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `kind` | choix | `linear` | `linear`, `radial` | En ligne droite, ou autour du premier point. `linear` : du premier point au second, en ligne droite. `radial` : à partir du premier point, atteignant 1 à la distance du second. |
| `ends` | points | aucun | jusqu'à 2 ; chacun `x`, `z` | Où la valeur vaut 0, puis où elle vaut 1, placés dans la vue. |
| `profile` | profil | `[[0.0,0.0],[1.0,1.0]]` |  | Comment la valeur monte du premier point (à gauche) au second (à droite). |
| `height` | nombre | 1 | -4096 à 4096 blocs | La valeur au second point, au-dessus de Base (1 pour un masque). En blocs. Habituellement de -200 à 200. |
| `base` | nombre | 0 | -2048 à 4096 blocs | La valeur au premier point (0 pour un masque). En blocs. Habituellement de -64 à 320. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "gradient": { "type": "pattern.gradient", "params": { "ends": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.value": "gradient" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Forme — `pattern.shape` {#shape--patternshape}

Une forme géométrique sous forme de masque : un disque, un carré, un polygone ou une étoile, au bord aussi doux que vous le voulez. Placez son centre dans la vue ; Rayon est sa taille, Douceur la distance sur laquelle son bord s'estompe (0 : net), Angle la fait tourner. Servez-vous-en pour garder quelque chose dans une zone, pour surélever une plateforme, pour creuser un creux en forme de cratère.

Sorties :

- `mask` (masque) — 1 à l'intérieur de la forme, 0 à l'extérieur.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `shape` | choix | `circle` | `circle`, `square`, `polygon`, `star` | La forme. `circle` : un disque. `square` : un carré, tourné selon Angle. `polygon` : un polygone régulier dont Côtés donne le nombre de côtés. `star` : une étoile dont Côtés donne le nombre de branches. |
| `center` | points | aucun | jusqu'à 1 ; chacun `x`, `z` | Où se trouve le centre de la forme, placé dans la vue. |
| `radius` | nombre | 1000 | 1 à 65536 blocs | Jusqu'où la forme s'étend depuis son centre, en blocs. Habituellement de 10 à 8000. |
| `softness` | nombre | 200 | 0 à 16000 blocs | Sur quelle distance le bord s'estompe, en blocs. Habituellement de 0 à 2000. |
| `sides` | entier | 6 | 3 à 32 | Le nombre de côtés (ou de branches) d'un polygone (ou d'une étoile). |
| `angle` | nombre | 0 | -180 à 180 degrés | De combien la forme est tournée, en degrés. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "shape" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "shape": { "type": "pattern.shape", "params": { "center": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Rocks (1.2) — `legacy.rocks` {#rocks-12--legacyrocks}

Un détail rocheux autour de 0, à ajouter à un relief. Échelle est la taille des rochers, Hauteur leur hauteur, Netteté va des blocs arrondis (0) aux escarpements acérés (1). Ajoutez-le à un relief avec Mélange.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Sorties :

- `out` (hauteur) — Les rochers, autour de 0.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `scale` | nombre | 90 | 2 à 8000 blocs | La taille des rochers. En blocs. |
| `height` | nombre | 12 | 0 à 1000 blocs | Leur hauteur. En blocs. |
| `sharpness` | nombre | 0.6 | 0 à 1 | Des blocs arrondis (0) aux escarpements acérés (1). |
| `seed` | entier | 10 | 0 à 4294967295 | Une autre graine les place autrement. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rocks" } },
    "rocks": { "type": "legacy.rocks" }
  }
}
```

## Formes {#shapes}

### Montagne — `mountain.single` {#mountain--mountainsingle}

Une montagne au milieu du terrain, un sommet avec des arêtes qui descendent le long de ses flancs : légère, rapide, et une base pour l'érosion. Échelle est la largeur de la montagne à son pied, Hauteur l'altitude de son sommet ; Style lui donne son caractère et Bulk sa masse. Elle se dresse au milieu du terrain et monte depuis 0 : déplacez-la, tournez-la et copiez-la avec Transformer, placez-en plusieurs côte à côte avec Combiner (Max), et donnez-lui ses vallées avec l'érosion. Reduce details laisse de côté le relief le plus fin, pour un aperçu plus rapide ou pour que l'érosion le crée.

Sorties :

- `height` (hauteur) — La montagne, à partir de 0 à son pied.
- `mask` (masque) — 1 sur la montagne, s'estompant jusqu'à 0 à son pied.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `scale` | nombre | 1500 | 32 à 65536 blocs | La largeur de la montagne à son pied, en blocs. Habituellement de 128 à 8000. |
| `height` | nombre | 240 | 0 à 4096 blocs | L'altitude de son sommet, en blocs. Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `style` | choix | `basic` | `basic`, `eroded`, `old`, `alpine`, `strata` | Le caractère de la montagne. `basic` : un sommet d'où descendent des arêtes. `eroded` : des ravines entre les arêtes, comme l'eau les creuserait. `old` : usée : un sommet arrondi et de larges épaulements. `alpine` : des crêtes vives et des faces abruptes autour d'un sommet pointu. `strata` : posée en couches de roche : des corniches le long de ses flancs. |
| `bulk` | choix | `medium` | `low`, `medium`, `high` | Sa masse, d'un pic élancé à un massif imposant. `low` : un pic élancé : les flancs plongent depuis le sommet. `medium` : entre les deux. `high` : une montagne massive : haute jusqu'à ses bords. |
| `reduce_details` | booléen | false |  | Laisse de côté le relief le plus fin : plus rapide, et plus lisse pour que l'érosion y travaille. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "single" } },
    "single": { "type": "mountain.single" }
  }
}
```

### Montagnes alpines — `mountain.alpine` {#alpine-mountains--mountainalpine}

Des montagnes jeunes et acérées : des sommets pyramidaux, des arêtes en lame de couteau et des vallées profondes, comme les Alpes ou l'Himalaya. Des montagnes sur une zone : des sommets espacés d'environ Espacement des pics, reliés par des arêtes, des vallées entre eux, et sur leurs pentes un relief de la taille réglée par Taille du détail. Connectez un masque à Zone pour indiquer où elles se dressent (une zone peinte, les terres d'une côte), ou laissez Couverture les répartir. Hauteur est l'altitude des sommets au-dessus de Base ; le Profil façonne le massif de ses bords à son cœur. Faites passer l'érosion après elles pour des vallées creusées par l'eau.

Entrées :

- `area` (masque, facultatif) — Où se dressent les montagnes, de 0 à 1 (là où l'indique Couverture, si rien n'est connecté).

Sorties :

- `height` (hauteur) — Les montagnes au-dessus de Base.
- `mask` (masque) — 1 sur les montagnes, s'estompant jusqu'à 0 à leur pied.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `height` | nombre | 220 | 0 à 4096 blocs | De combien les sommets s'élèvent au-dessus de Base, en blocs (un monde Minecraft s'arrête à 320 sauf si un pack de données le relève). Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol au pied des montagnes, en blocs (0 pour les ajouter à un autre relief). Habituellement de -64 à 320. |
| `peak_spacing` | nombre | 500 | 64 à 16000 blocs | L'écartement des sommets, en blocs. Habituellement de 200 à 4000. |
| `coverage` | nombre | 0.55 | 0 à 1 | La part du terrain que couvrent les montagnes quand Zone n'est pas connectée. |
| `profile` | profil | `[[0.0,0.0],[0.3,0.08],[0.65,0.5],[1.0,1.0]]` |  | La forme des flancs, du pied (à gauche) à la crête (à droite). |
| `sharpness` | nombre | 0.8 | 0 à 1 | 0 donne des crêtes arrondies et des vallées douces, 1 des arêtes en lame de couteau. |
| `roughness` | nombre | 0.55 | 0 à 1 | La quantité de petit relief que portent les pentes. |
| `detail` | nombre | 160 | 16 à 8000 blocs | La taille du plus grand relief sur les pentes (arêtes, ravines), en blocs. Habituellement de 32 à 2000. |
| `warp` | nombre | 0.35 | 0 à 1 | Combien les lignes des montagnes s'écartent de la ligne droite. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "alpine": { "type": "mountain.alpine" },
    "out": { "type": "output.map", "inputs": { "height": "alpine" } }
  }
}
```

### Montagnes arrondies — `mountain.rounded` {#rounded-mountains--mountainrounded}

Des montagnes anciennes et usées : des sommets arrondis, de larges épaulements et des vallées douces, comme les Appalaches ou les Vosges. Des montagnes sur une zone : des sommets espacés d'environ Espacement des pics, reliés par des arêtes, des vallées entre eux, et sur leurs pentes un relief de la taille réglée par Taille du détail. Connectez un masque à Zone pour indiquer où elles se dressent (une zone peinte, les terres d'une côte), ou laissez Couverture les répartir. Hauteur est l'altitude des sommets au-dessus de Base ; le Profil façonne le massif de ses bords à son cœur. Faites passer l'érosion après elles pour des vallées creusées par l'eau.

Entrées :

- `area` (masque, facultatif) — Où se dressent les montagnes, de 0 à 1 (là où l'indique Couverture, si rien n'est connecté).

Sorties :

- `height` (hauteur) — Les montagnes au-dessus de Base.
- `mask` (masque) — 1 sur les montagnes, s'estompant jusqu'à 0 à leur pied.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `height` | nombre | 120 | 0 à 4096 blocs | De combien les sommets s'élèvent au-dessus de Base, en blocs (un monde Minecraft s'arrête à 320 sauf si un pack de données le relève). Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol au pied des montagnes, en blocs (0 pour les ajouter à un autre relief). Habituellement de -64 à 320. |
| `peak_spacing` | nombre | 800 | 64 à 16000 blocs | L'écartement des sommets, en blocs. Habituellement de 200 à 6000. |
| `coverage` | nombre | 0.6 | 0 à 1 | La part du terrain que couvrent les montagnes quand Zone n'est pas connectée. |
| `profile` | profil | `[[0.0,0.0],[0.3,0.3],[0.7,0.82],[1.0,1.0]]` |  | La forme des flancs, du pied (à gauche) à la crête (à droite). |
| `sharpness` | nombre | 0.12 | 0 à 1 | 0 donne des crêtes arrondies et des vallées douces, 1 des arêtes en lame de couteau. |
| `roughness` | nombre | 0.4 | 0 à 1 | La quantité de petit relief que portent les pentes. |
| `detail` | nombre | 260 | 16 à 8000 blocs | La taille du plus grand relief sur les pentes (arêtes, ravines), en blocs. Habituellement de 32 à 2000. |
| `warp` | nombre | 0.35 | 0 à 1 | Combien les lignes des montagnes s'écartent de la ligne droite. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rounded" } },
    "rounded": { "type": "mountain.rounded" }
  }
}
```

### Chaîne de montagnes — `mountain.range` {#mountain-range--mountainrange}

Une chaîne de montagnes le long d'une ligne tracée sur le terrain : une crête de sommets et de cols, avec des arêtes latérales qui descendent jusqu'à son pied. Tracez l'Arête dorsale dans la vue : la crête la suit, des sommets espacés d'environ Espacement des pics avec des cols entre eux (Cols : leur profondeur), et des arêtes latérales (Contreforts) descendent les flancs tous les Espacement des contreforts, des vallées entre elles. Largeur est la largeur de la chaîne d'un pied à l'autre ; chaque point de l'Arête dorsale peut la rendre plus haute ou plus large à cet endroit. Asymétrie rend un côté plus raide (positif : la gauche, dans le sens où court l'Arête dorsale). Combinez-la avec une côte ou une plaine avec Max, ou Ajouter avec Base à 0.

Sorties :

- `height` (hauteur) — La chaîne au-dessus de Base.
- `mask` (masque) — 1 sur les montagnes, s'estompant jusqu'à 0 à leur pied.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `spine` | courbe | aucune | chacun `x`, `z`, `height`, `width` | La ligne que suit la crête, tracée dans la vue ; chaque point peut rendre la chaîne plus haute ou plus large à cet endroit. |
| `height` | nombre | 230 | 0 à 4096 blocs | De combien les sommets s'élèvent au-dessus de Base, en blocs (un monde Minecraft s'arrête à 320 sauf si un pack de données le relève). Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol au pied des montagnes, en blocs (0 pour les ajouter à un autre relief). Habituellement de -64 à 320. |
| `width` | nombre | 1800 | 64 à 32000 blocs | La largeur de la chaîne d'un pied à l'autre, en blocs. Habituellement de 300 à 10000. |
| `profile` | profil | `[[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]` |  | La forme des flancs, du pied (à gauche) à la crête (à droite). |
| `peak_spacing` | nombre | 450 | 32 à 16000 blocs | L'écartement des sommets le long de la crête, en blocs. Habituellement de 100 à 4000. |
| `saddles` | nombre | 0.45 | 0 à 1 | De combien la crête s'abaisse entre les sommets. |
| `spurs` | nombre | 0.6 | 0 à 1 | La force avec laquelle les arêtes latérales descendent les flancs, des vallées entre elles. |
| `spur_spacing` | nombre | 260 | 32 à 8000 blocs | L'écartement des arêtes latérales, en blocs. Habituellement de 100 à 2000. |
| `asymmetry` | nombre | 0 | -1 à 1 | Rend un flanc plus large et plus doux, l'autre plus raide : une valeur positive élargit la gauche, dans le sens où court l'Arête dorsale. |
| `sharpness` | nombre | 0.75 | 0 à 1 | 0 donne des crêtes arrondies et des vallées douces, 1 des arêtes en lame de couteau. |
| `roughness` | nombre | 0.5 | 0 à 1 | La quantité de petit relief que portent les pentes. |
| `detail` | nombre | 150 | 16 à 8000 blocs | La taille du plus grand relief sur les pentes (arêtes, ravines), en blocs. Habituellement de 32 à 2000. |
| `warp` | nombre | 0.35 | 0 à 1 | Combien les lignes des montagnes s'écartent de la ligne droite. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "range" } },
    "range": { "type": "mountain.range", "params": { "spine": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Pics — `mountain.peaks` {#peaks--mountainpeaks}

Des sommets placés à la main, chacun avec sa hauteur et son étendue : des cornes d'où descendent des arêtes depuis le sommet. Placez les pics dans la vue ; chacun a sa propre hauteur et son propre rayon. Arêtes est le nombre d'arêtes principales qui descendent de chaque sommet (3 ou 4 pour une corne comme le Cervin), Force des arêtes la profondeur à laquelle les faces entre elles sont entaillées. Là où des pics se rencontrent, le plus haut l'emporte, avec un col entre eux. Ajoutez-les à une chaîne ou à un massif pour la montagne que tout le monde doit reconnaître.

Sorties :

- `height` (hauteur) — Les pics au-dessus de Base.
- `mask` (masque) — 1 sur les montagnes, s'estompant jusqu'à 0 à leur pied.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `peaks` | points | aucun | jusqu'à 64 ; chacun `x`, `z`, `height`, `radius` | Les sommets, placés dans la vue, chacun avec sa hauteur et son rayon. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol au pied des montagnes, en blocs (0 pour les ajouter à un autre relief). Habituellement de -64 à 320. |
| `profile` | profil | `[[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]` |  | La forme des flancs, du pied (à gauche) à la crête (à droite). |
| `aretes` | entier | 4 | 2 à 8 | Le nombre d'arêtes principales qui descendent de chaque sommet. |
| `arete_strength` | nombre | 0.7 | 0 à 1 | La profondeur à laquelle les faces entre les arêtes sont creusées : 0 un cône rond, 1 des arêtes vives au-dessus de cirques profonds. |
| `sharpness` | nombre | 0.8 | 0 à 1 | 0 donne des crêtes arrondies et des vallées douces, 1 des arêtes en lame de couteau. |
| `roughness` | nombre | 0.5 | 0 à 1 | La quantité de petit relief que portent les pentes. |
| `detail` | nombre | 120 | 16 à 8000 blocs | La taille du plus grand relief sur les pentes (arêtes, ravines), en blocs. Habituellement de 32 à 2000. |
| `warp` | nombre | 0.35 | 0 à 1 | Combien les lignes des montagnes s'écartent de la ligne droite. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "peaks" } },
    "peaks": { "type": "mountain.peaks", "params": { "peaks": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Volcan — `mountain.volcano` {#volcano--mountainvolcano}

Des volcans placés à la main : des stratovolcans escarpés, de larges volcans boucliers, des caldeiras ou des cônes de scories, avec un cratère, des ravines le long de leurs flancs et des cônes plus petits sur ceux-ci. Placez chaque volcan dans la vue avec sa hauteur et son rayon. Le type fixe son profil ; Cratère est la largeur du cratère en fraction du rayon (celle d'une caldeira est plus grande), Profondeur du cratère la distance de son fond sous le rebord. Ravines sont les chenaux que d'anciennes coulées ont creusés le long des flancs ; Cônes y ajoute des bouches plus petites. Sur une île, prenez le Max avec le fond marin.

Sorties :

- `height` (hauteur) — Les volcans au-dessus de Base.
- `mask` (masque) — 1 sur le relief, 0 autour.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `volcanoes` | points | aucun | jusqu'à 16 ; chacun `x`, `z`, `height`, `radius` | Les volcans, placés dans la vue, chacun avec sa hauteur et son rayon. |
| `kind` | choix | `strato` | `strato`, `shield`, `caldera`, `cinder` | Le type de volcan : son profil et son cratère. `strato` : escarpé et concave, un petit cratère au sommet : le Fuji, l'Etna. `shield` : large et doux, son sommet un vaste dôme percé d'un puits : le Mauna Loa. `caldera` : un volcan dont le sommet s'est effondré : un cratère large à fond plat cerclé de falaises : Crater Lake. `cinder` : un petit cône aux flancs droits avec un cratère profond. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol autour, en blocs (0 pour l'ajouter à un autre relief). Habituellement de -64 à 320. |
| `crater` | nombre | 0.1 | 0 à 0.6 | La largeur du cratère, en fraction du rayon (celle d'une caldeira vaut au moins 0.3). |
| `crater_depth` | nombre | 35 | 0 à 1024 blocs | La distance du fond du cratère sous le rebord, en blocs. Habituellement de 0 à 200. |
| `gullies` | nombre | 0.5 | 0 à 1 | La profondeur à laquelle les chenaux entaillent les flancs. |
| `gully_count` | entier | 14 | 3 à 96 | Le nombre de chenaux qui descendent chaque volcan. |
| `cones` | entier | 3 | 0 à 16 | Le nombre de cônes plus petits sur les flancs de chaque volcan. |
| `roughness` | nombre | 0.4 | 0 à 1 | La quantité de petit relief qu'il porte. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "volcano" } },
    "volcano": { "type": "mountain.volcano", "params": { "volcanoes": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Mesas et buttes — `plateau.mesa` {#mesas-and-buttes--plateaumesa}

Des plateaux tabulaires entaillés de falaises : des mesas, des buttes isolées, des parois en gradins formées par les couches de roche, des éboulis à leur pied. Couverture est la part du sol laissée en hauteur, Échelle la taille des mesas : les petites se dressent seules en buttes. Falaise règle l'aplomb de leurs parois, Couches le nombre de gradins qu'y forment les couches de roche, Éboulis la distance sur laquelle les éboulis s'étalent à leur pied. Dissection entaille les plateaux de canyons. Connectez un masque à Zone pour indiquer où ils s'élèvent.

Entrées :

- `area` (masque, facultatif) — Où s'élèvent les plateaux, de 0 à 1 (Couverture les répartit si rien n'est connecté).

Sorties :

- `height` (hauteur) — Les plateaux au-dessus de Base.
- `mask` (masque) — 1 sur le relief, 0 autour.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `height` | nombre | 60 | 0 à 2048 blocs | De combien les sommets s'élèvent au-dessus de Base, en blocs. Habituellement de 0 à 200. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol autour, en blocs (0 pour l'ajouter à un autre relief). Habituellement de -64 à 320. |
| `scale` | nombre | 900 | 32 à 32000 blocs | La taille des mesas, en blocs. Habituellement de 100 à 4000. |
| `coverage` | nombre | 0.45 | 0 à 1 | La part du sol laissée en hauteur. |
| `cliff` | nombre | 0.85 | 0 à 1 | L'aplomb des parois. |
| `layers` | entier | 3 | 0 à 16 | Le nombre de gradins que forment les couches de roche dans les parois. |
| `talus` | nombre | 0.5 | 0 à 1 | La distance sur laquelle les éboulis s'étalent au pied des parois. |
| `dissection` | nombre | 0.35 | 0 à 1 | Combien les canyons entaillent les plateaux. |
| `roughness` | nombre | 0.4 | 0 à 1 | La quantité de petit relief qu'il porte. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "mesa": { "type": "plateau.mesa" },
    "out": { "type": "output.map", "inputs": { "height": "mesa" } }
  }
}
```

### Canyon — `valley.canyon` {#canyon--valleycanyon}

Un canyon creusé dans le relief : le long d'une ligne tracée sur le terrain, ou un réseau de canyons qui serpentent à travers lui, avec un fond plat et des parois en gradins. Tracez le Tracé dans la vue pour un seul canyon (chaque point peut le rendre plus profond ou plus large à cet endroit), ou laissez-le vide pour un réseau de canyons, espacés de Échelle, qui serpentent à travers le terrain avec des canyons latéraux (Branches). Largeur est la largeur du canyon au rebord, Fond la part de celle-ci qui forme un fond plat, Paliers le nombre de corniches que les couches de roche forment dans ses parois. Alimentez-le avec un plateau (un nœud Mesas et buttes, une Constante) par Hauteur.

Entrées :

- `height` (hauteur, facultatif) — Le relief à creuser (un sol à Base si rien n'est connecté).

Sorties :

- `height` (hauteur) — Le relief avec le canyon creusé dedans.
- `mask` (masque) — 1 au fond du canyon, s'estompant en remontant ses parois.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `path` | courbe | aucune | chacun `x`, `z`, `depth`, `width` | Le tracé du canyon, dessiné dans la vue ; un réseau s'il n'est pas tracé. |
| `depth` | nombre | 55 | 0 à 2048 blocs | La profondeur du canyon, en blocs. Habituellement de 0 à 200. Un champ connecté à l'entrée `@depth` le pilote endroit par endroit. |
| `width` | nombre | 260 | 4 à 16000 blocs | La largeur du canyon à son rebord, en blocs. Habituellement de 10 à 2000. |
| `floor` | nombre | 0.22 | 0 à 0.95 | La part de la largeur qui forme un fond plat. |
| `steps` | entier | 3 | 0 à 16 | Le nombre de corniches que forment les parois. |
| `meander` | nombre | 0.4 | 0 à 1 | Combien le canyon serpente. |
| `scale` | nombre | 1600 | 64 à 32000 blocs | L'écartement des canyons d'un réseau, en blocs. Habituellement de 200 à 8000. |
| `branches` | nombre | 0.4 | 0 à 1 | La quantité de canyons latéraux d'un réseau. |
| `base` | nombre | 140 | -2048 à 4096 blocs | La hauteur du sol creusé quand Hauteur n'est pas connectée, en blocs. Habituellement de -64 à 320. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "canyon": { "type": "valley.canyon", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } },
    "out": { "type": "output.map", "inputs": { "height": "canyon" } }
  }
}
```

### Vallée glaciaire — `valley.glacial` {#glacial-valley--valleyglacial}

Une vallée en U creusée par un glacier, le long d'une ligne tracée sur le terrain : un large fond plat qui descend doucement entre des parois abruptes. Tracez le Tracé dans la vue (chaque point peut la rendre plus large à cet endroit). Hauteur du fond est la hauteur de son fond plat au début du tracé, Chute de combien il est plus bas à la fin ; Largeur est la largeur de la vallée d'un rebord à l'autre, Fond la part de celle-ci qui est plate, Raideur l'aplomb de ses parois. Creusez-la dans des montagnes par Hauteur pour une vallée comme Yosemite ou Lauterbrunnen ; un fond sous le niveau de la mer donne un fjord.

Entrées :

- `height` (hauteur, facultatif) — Le relief à creuser (un sol à Base si rien n'est connecté).

Sorties :

- `height` (hauteur) — Le relief avec la vallée creusée.
- `mask` (masque) — 1 sur le fond de la vallée, s'estompant en remontant ses parois.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `path` | courbe | aucune | chacun `x`, `z`, `width` | Le tracé de la vallée, dessiné dans la vue. |
| `floor_height` | nombre | 75 | -2048 à 4096 blocs | La hauteur du fond plat de la vallée au début du tracé, en blocs. Habituellement de -64 à 320. Un champ connecté à l'entrée `@floor_height` le pilote endroit par endroit. |
| `drop` | nombre | 20 | -2048 à 2048 blocs | De combien le fond est plus bas à la fin du tracé qu'à son début, en blocs. Habituellement de -50 à 150. |
| `width` | nombre | 700 | 16 à 16000 blocs | La largeur de la vallée d'un rebord à l'autre, en blocs. Habituellement de 50 à 4000. |
| `floor` | nombre | 0.35 | 0 à 0.95 | La part de la largeur qui forme un fond plat. |
| `steepness` | nombre | 0.75 | 0 à 1 | L'aplomb des parois. |
| `meander` | nombre | 0.2 | 0 à 1 | Combien la vallée serpente. |
| `base` | nombre | 140 | -2048 à 4096 blocs | La hauteur du sol creusé quand Hauteur n'est pas connectée, en blocs. Habituellement de -64 à 320. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "glacial": { "type": "valley.glacial", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } },
    "out": { "type": "output.map", "inputs": { "height": "glacial" } }
  }
}
```

### Faille — `fault.scarp` {#fault--faultscarp}

Une faille le long d'une ligne tracée sur le terrain : le sol soulevé d'un côté, un escarpement entre les deux. Tracez la ligne de la faille dans la vue. Rejet est de combien le côté gauche (dans le sens où court la ligne) est plus haut ; un rejet négatif soulève le côté droit. Largeur est la largeur de l'escarpement, Déchiqueté à quel point sa face est accidentée. Alimentez-la par Hauteur avec le relief à briser.

Entrées :

- `height` (hauteur, facultatif) — Le relief à creuser (un sol à Base si rien n'est connecté).

Sorties :

- `height` (hauteur) — Le relief avec la faille.
- `mask` (masque) — 1 sur la face de l'escarpement.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `path` | courbe | aucune | chacun `x`, `z` | La ligne de la faille, tracée dans la vue. |
| `throw` | nombre | 30 | -1024 à 1024 blocs | De combien le côté gauche est plus haut, en blocs (négatif : le côté droit). Habituellement de -100 à 100. Un champ connecté à l'entrée `@throw` le pilote endroit par endroit. |
| `width` | nombre | 40 | 1 à 4000 blocs | La largeur de l'escarpement, en blocs. Habituellement de 2 à 300. |
| `ragged` | nombre | 0.4 | 0 à 1 | À quel point la face et la ligne de l'escarpement sont accidentées. |
| `base` | nombre | 140 | -2048 à 4096 blocs | La hauteur du sol creusé quand Hauteur n'est pas connectée, en blocs. Habituellement de -64 à 320. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "scarp" } },
    "scarp": { "type": "fault.scarp", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Dunes — `land.dunes` {#dunes--landdunes}

Du sable façonné par le vent : des crêtes transversales, des cordons linéaires, des barkhanes en croissant ou des dunes en étoile, couvertes de rides. Direction est le sens vers lequel souffle le vent (0 est, 90 sud) ; Longueur d'onde l'écartement des crêtes ; Hauteur leur hauteur. Irrégularité brise et courbe les crêtes. Connectez un masque à Sable pour indiquer où il y a du sable (les dunes s'estompent là où il y en a moins). Rides ajoute les petites vagues du vent là où les échantillons sont assez fins pour les retenir.

Entrées :

- `sand` (masque, facultatif) — Où il y a du sable, de 0 à 1 (partout si rien n'est connecté).

Sorties :

- `height` (hauteur) — Les dunes au-dessus de Base.
- `mask` (masque) — 1 sur le relief, 0 autour.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `kind` | choix | `transverse` | `transverse`, `linear`, `barchan`, `star` | Le type de dunes. `transverse` : de longues crêtes en travers du vent, une pente douce à la montée et une raide à la descente : des mers de sable. `linear` : de longs cordons dans le sens du vent (des sifs), des crêtes vives entre des couloirs. `barchan` : des croissants éparpillés sur un sol dur, leurs cornes pointant sous le vent. `star` : des pyramides de sable aux bras partant dans trois directions, là où le vent tourne. |
| `direction` | nombre | 20 | -180 à 180 degrés | Le sens vers lequel souffle le vent, en degrés depuis l'est (90 : sud). |
| `wavelength` | nombre | 140 | 8 à 8000 blocs | L'écartement des crêtes, en blocs. Habituellement de 20 à 800. |
| `height` | nombre | 14 | 0 à 512 blocs | La hauteur des dunes, en blocs. Habituellement de 0 à 60. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol autour, en blocs (0 pour l'ajouter à un autre relief). Habituellement de -64 à 320. |
| `irregularity` | nombre | 0.5 | 0 à 1 | Combien les crêtes se courbent, se brisent et varient. |
| `ripples` | nombre | 0.3 | 0 à 1 | La force des petites vagues du vent. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "dunes": { "type": "land.dunes" },
    "out": { "type": "output.map", "inputs": { "height": "dunes" } }
  }
}
```

### Karst — `land.karst` {#karst--landkarst}

Du calcaire dissous par l'eau : des tours abruptes sur une plaine, des cônes serrés autour de creux, ou une plaine criblée de dolines. Espacement est l'écartement des tours, des cônes ou des dolines, Hauteur la hauteur des tours (ou la profondeur des dolines). Raideur rend les parois des tours verticales. Couverture est la part des endroits qui en accueillent une. Posez-le sur une côte pour un karst noyé comme la baie d'Along.

Sorties :

- `height` (hauteur) — Le karst au-dessus de Base.
- `mask` (masque) — 1 sur le relief, 0 autour.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `kind` | choix | `towers` | `towers`, `cockpit`, `sinkholes` | Le type de karst. `towers` : des piliers de calcaire abrupts dressés sur une plaine : Guilin, la baie d'Along. `cockpit` : des collines coniques serrées autour de creux en étoile : le Cockpit Country de la Jamaïque. `sinkholes` : une plaine criblée de creux ronds là où la roche s'est dissoute en dessous. |
| `spacing` | nombre | 160 | 8 à 8000 blocs | L'écartement des tours, des cônes ou des dolines, en blocs. Habituellement de 30 à 1000. |
| `height` | nombre | 70 | 0 à 1024 blocs | La hauteur des tours (la profondeur des dolines), en blocs. Habituellement de 0 à 200. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol autour, en blocs (0 pour l'ajouter à un autre relief). Habituellement de -64 à 320. |
| `steepness` | nombre | 0.85 | 0 à 1 | L'aplomb des parois des tours. |
| `coverage` | nombre | 0.6 | 0 à 1 | La part des endroits qui accueillent une tour, un cône ou une doline. |
| `roughness` | nombre | 0.4 | 0 à 1 | La quantité de petit relief qu'il porte. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "karst": { "type": "land.karst" },
    "out": { "type": "output.map", "inputs": { "height": "karst" } }
  }
}
```

### Cratères — `crater.field` {#craters--craterfield}

Des cratères d'impact : une cuvette au rebord surélevé entourée de ses éjectas, un piton central dans les grands ; placés à la main ou éparpillés, beaucoup de petits et peu de grands. Placez des cratères dans la vue (chacun avec son rayon et sa profondeur) ou laissez Nombre les éparpiller, de Plus petite à Plus grande. Connectez un relief à Hauteur pour les y creuser ; sinon ils reposent sur un sol à Base. Les grands cratères (au-delà de Taille des pics) reçoivent un piton central et un fond plat.

Entrées :

- `height` (hauteur, facultatif) — Le relief où les creuser (un sol à Base si rien n'est connecté).

Sorties :

- `height` (hauteur) — Le relief avec ses cratères.
- `mask` (masque) — 1 sur le relief, 0 autour.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `craters` | points | aucun | jusqu'à 64 ; chacun `x`, `z`, `radius`, `depth` | Des cratères placés à la main, chacun avec son rayon et sa profondeur. |
| `count` | entier | 30 | 0 à 2000 | Le nombre de cratères éparpillés. |
| `smallest` | nombre | 20 | 4 à 8000 blocs | Le rayon des plus petits cratères éparpillés, en blocs. Habituellement de 4 à 400. |
| `largest` | nombre | 400 | 4 à 16000 blocs | Le rayon des plus grands cratères éparpillés, en blocs. Habituellement de 20 à 3000. |
| `depth_ratio` | nombre | 0.18 | 0 à 1 | La profondeur des cratères éparpillés, en fraction de leur rayon. |
| `rim` | nombre | 0.35 | 0 à 1 | La hauteur du rebord, en fraction de la profondeur. |
| `peak_size` | nombre | 250 | 8 à 16000 blocs | Les cratères plus larges que cette valeur reçoivent un piton central et un fond plat, en blocs. |
| `base` | nombre | 70 | -2048 à 4096 blocs | La hauteur du sol autour, en blocs (0 pour l'ajouter à un autre relief). Habituellement de -64 à 320. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "field": { "type": "crater.field", "params": { "craters": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "field" } }
  }
}
```

### Île — `coast.island` {#island--coastisland}

Une île qui sort de la mer : une côte découpée, une plage, un plateau peu profond tout autour, des terres qui s'élèvent vers l'intérieur. Placez son centre dans la vue. Rayon est sa taille, Hauteur l'altitude de son milieu au-dessus de la mer, Rugosité de la côte le découpage du rivage. Plateau continental et Profondeur façonnent la mer autour. Posez-y des montagnes avec Max (ou Ajouter avec leur Base à 0) à travers son masque Terre.

Sorties :

- `height` (hauteur) — L'île et le fond marin autour.
- `land` (masque) — 1 sur la terre, 0 en mer, adouci le long du rivage.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `center` | points | aucun | jusqu'à 1 ; chacun `x`, `z` | Où se trouve le milieu de l'île, placé dans la vue. |
| `radius` | nombre | 1400 | 16 à 32000 blocs | Jusqu'où l'île s'étend depuis son milieu, en blocs. Habituellement de 100 à 8000. |
| `height` | nombre | 70 | 0 à 4096 blocs | De combien le milieu de l'île s'élève au-dessus de la mer, en blocs. Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `elongation` | nombre | 0.3 | 0 à 0.9 | De combien l'île est plus longue que large. |
| `angle` | nombre | 30 | -180 à 180 degrés | Dans quel sens court sa longueur, en degrés depuis l'est. |
| `profile` | profil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | La forme des terres du rivage (à gauche) au milieu (à droite). |
| `beach` | nombre | 40 | 0 à 2000 blocs | La largeur du rivage bas et plat, en blocs. Habituellement de 0 à 300. |
| `shelf` | nombre | 400 | 0 à 16000 blocs | Jusqu'où la mer peu profonde s'étend depuis le rivage, en blocs. Habituellement de 0 à 3000. |
| `depth` | nombre | 40 | 0 à 1024 blocs | La profondeur de la mer au bord du plateau, en blocs (elle continue de s'enfoncer au-delà). Habituellement de 0 à 200. |
| `roughness` | nombre | 0.5 | 0 à 1 | Le découpage de la côte : caps et baies, petits et grands. |
| `outline_scale` | nombre | 600 | 16 à 16000 blocs | La taille des plus grands caps et baies, en blocs. Habituellement de 50 à 4000. |
| `hills` | nombre | 0.35 | 0 à 1 | La quantité de relief vallonné que portent les terres. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "island": { "type": "coast.island", "params": { "center": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "island" } }
  }
}
```

### Archipel — `coast.archipelago` {#archipelago--coastarchipelago}

Des îles éparpillées dans la mer, beaucoup de petites et quelques grandes, sur tout le terrain ou le long d'une ligne. Nombre îles sont éparpillées sur le terrain, ou le long de la Chaîne quand elle est tracée (un arc d'îles), leurs tailles comprises entre Plus petite et Plus grande (la plupart petites). Placez des îles à la main dans Îles pour régler chacune vous-même ; elles s'ajoutent aux autres. Plateau continental et Profondeur façonnent la mer autour d'elles, si bien que des îles proches partagent leurs hauts-fonds.

Sorties :

- `height` (hauteur) — Les îles et le fond marin autour.
- `land` (masque) — 1 sur la terre, 0 en mer, adouci le long du rivage.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `count` | entier | 14 | 0 à 400 | Le nombre d'îles éparpillées. |
| `smallest` | nombre | 70 | 16 à 16000 blocs | Le rayon des plus petites îles, en blocs. Habituellement de 32 à 2000. |
| `largest` | nombre | 700 | 16 à 32000 blocs | Le rayon des plus grandes îles, en blocs. Habituellement de 100 à 6000. |
| `height` | nombre | 60 | 0 à 4096 blocs | De combien les plus grandes îles s'élèvent au-dessus de la mer, en blocs (les plus petites moins). Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `chain` | courbe | aucune | chacun `x`, `z` | Une ligne le long de laquelle les îles se rassemblent (un arc d'îles) ; sur tout le terrain si elle n'est pas tracée. |
| `spread` | nombre | 1500 | 0 à 32000 blocs | Jusqu'où les îles s'écartent de la Chaîne, en blocs. Habituellement de 0 à 6000. |
| `islands` | points | aucun | jusqu'à 128 ; chacun `x`, `z`, `radius`, `height` | Des îles placées à la main, en plus des îles éparpillées. |
| `profile` | profil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | La forme des terres du rivage (à gauche) au milieu (à droite). |
| `beach` | nombre | 40 | 0 à 2000 blocs | La largeur du rivage bas et plat, en blocs. Habituellement de 0 à 300. |
| `shelf` | nombre | 400 | 0 à 16000 blocs | Jusqu'où la mer peu profonde s'étend depuis le rivage, en blocs. Habituellement de 0 à 3000. |
| `depth` | nombre | 40 | 0 à 1024 blocs | La profondeur de la mer au bord du plateau, en blocs (elle continue de s'enfoncer au-delà). Habituellement de 0 à 200. |
| `roughness` | nombre | 0.5 | 0 à 1 | Le découpage de la côte : caps et baies, petits et grands. |
| `hills` | nombre | 0.35 | 0 à 1 | La quantité de relief vallonné que portent les terres. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "archipelago": { "type": "coast.archipelago", "params": { "chain": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }], "islands": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "archipelago" } }
  }
}
```

### Côte — `coast.coastline` {#coastline--coastcoastline}

Terre et mer à travers le terrain : continents et mers, une côte découpée de caps et de baies, des plages, un plateau continental, des fjords si vous le souhaitez. Terre est la part du terrain au-dessus de la mer, Échelle la taille des masses de terre. Tracez un Contour pour indiquer où court la côte (une ligne fermée : la terre à l'intérieur), ou connectez un masque à Forme (une carte des terres importée ou peinte) ; sinon le bruit décide. Intérieur des terres est la distance sur laquelle la terre monte jusqu'à Hauteur. Fjords entaille la côte de longs bras de mer profonds. La sortie Terre est le masque à travers lequel poser montagnes, forêts et plages.

Entrées :

- `shape` (masque, facultatif) — Où se trouve la terre, de 0 à 1 (le bruit ou le Contour décident si rien n'est connecté).

Sorties :

- `height` (hauteur) — La terre et le fond marin.
- `land` (masque) — 1 sur la terre, 0 en mer, adouci le long du rivage.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `land` | nombre | 0.5 | 0 à 1 | La part du terrain qui est de la terre, quand le bruit décide. |
| `scale` | nombre | 5000 | 64 à 65536 blocs | La taille des masses de terre, en blocs. Habituellement de 500 à 20000. |
| `height` | nombre | 80 | 0 à 4096 blocs | De combien la terre s'élève vers l'intérieur, en blocs au-dessus de la mer. Habituellement de 0 à 600. Un champ connecté à l'entrée `@height` le pilote endroit par endroit. |
| `inland` | nombre | 1500 | 16 à 32000 blocs | À quelle distance du rivage la terre atteint sa hauteur, en blocs. Habituellement de 100 à 8000. |
| `outline` | zone | aucune | chacun `x`, `z` | La côte, tracée dans la vue comme une ligne fermée : la terre à l'intérieur. |
| `profile` | profil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | La forme des terres du rivage (à gauche) jusqu'à Intérieur des terres (à droite). |
| `beach` | nombre | 40 | 0 à 2000 blocs | La largeur du rivage bas et plat, en blocs. Habituellement de 0 à 300. |
| `shelf` | nombre | 400 | 0 à 16000 blocs | Jusqu'où la mer peu profonde s'étend depuis le rivage, en blocs. Habituellement de 0 à 3000. |
| `depth` | nombre | 40 | 0 à 1024 blocs | La profondeur de la mer au bord du plateau, en blocs (elle continue de s'enfoncer au-delà). Habituellement de 0 à 200. |
| `fjords` | nombre | 0 | 0 à 1 | Le nombre de longs bras de mer profonds entaillés dans la côte. |
| `fjord_size` | nombre | 350 | 16 à 8000 blocs | L'écartement des fjords, en blocs. Habituellement de 50 à 2000. |
| `roughness` | nombre | 0.5 | 0 à 1 | Le découpage de la côte : caps et baies, petits et grands. |
| `hills` | nombre | 0.35 | 0 à 1 | La quantité de relief vallonné que portent les terres. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle est tirée du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "coastline": { "type": "coast.coastline", "params": { "outline": [{ "x": 0.5, "z": 0.25 }, { "x": 0.74, "z": 0.42 }, { "x": 0.65, "z": 0.7 }, { "x": 0.35, "z": 0.7 }, { "x": 0.26, "z": 0.42 }] } },
    "out": { "type": "output.map", "inputs": { "height": "coastline" } }
  }
}
```

### Floating islands (1.2) — `legacy.floating_islands` {#floating-islands-12--legacyfloating_islands}

Des îles de roche flottant dans les airs : un dessus vallonné sur des flancs à pic, au-dessus d'un dessous qui pend jusqu'à une pointe. Altitude est la hauteur de leurs milieux et Étalement combien elle varie ; Taille le rayon de la plus grande ; Couverture combien des endroits où une île pourrait flotter en ont une ; Profondeur jusqu'où pend le dessous, en multiple du rayon. Dessus et Dessous alimentent une couche de la Sortie de carte.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Sorties :

- `top` (hauteur) — Le dessus des îles (le dessous là où il n'y en a pas).
- `bottom` (hauteur) — Leur dessous.
- `islands` (masque) — Là où elles se trouvent.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `altitude` | nombre | 230 | -64 à 4096 blocs | La hauteur de leurs milieux. En blocs. |
| `spread` | nombre | 25 | 0 à 1000 blocs | Combien leur altitude varie. En blocs. |
| `size` | nombre | 70 | 4 à 4000 blocs | Le rayon de la plus grande. En blocs. |
| `coverage` | nombre | 0.5 | 0 à 1 | Combien des endroits où une île pourrait flotter en ont une. |
| `depth` | nombre | 1.3 | 0 à 10 | Jusqu'où pend le dessous, en multiple du rayon. |
| `seed` | entier | 11 | 0 à 4294967295 | Une autre graine les place autrement. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "floating_islands": { "type": "legacy.floating_islands" },
    "out": { "type": "output.map", "inputs": { "height": "floating_islands" } }
  }
}
```

### Tectonic plates (1.2) — `legacy.tectonic` {#tectonic-plates-12--legacytectonic}

Un relief issu de plaques tectoniques : continents et océans, des montagnes là où les plaques entrent en collision, des rifts là où elles s'écartent. Plaques sont les plaques de la 1.2, en JSON. Relief est la hauteur des plus hautes chaînes, Largeur la largeur des ceintures le long des frontières, Rugosité combien les frontières serpentent, Mer le niveau de la mer sous lequel se trouvent les océans.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Sorties :

- `height` (hauteur) — Le relief.
- `ranges` (masque) — Là où les plaques entrent en collision.
- `faults` (masque) — Là où elles s'écartent.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `plates` | texte | `[]` |  | Les plaques, telles que la 1.2 les a écrites (JSON). |
| `relief` | nombre | 170 | 0 à 4096 blocs | La hauteur des plus hautes chaînes. En blocs. |
| `width` | nombre | 260 | 1 à 20000 blocs | La largeur des ceintures le long des frontières. En blocs. |
| `roughness` | nombre | 0.6 | 0 à 1 | Combien les frontières serpentent. |
| `sea` | nombre | 63 | -64 à 320 blocs | Le niveau de la mer sous lequel se trouvent les océans. En blocs. |
| `seed` | entier | 7 | 0 à 4294967295 | Une autre graine fait varier les frontières. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "tectonic" } },
    "tectonic": { "type": "legacy.tectonic" }
  }
}
```

## Ajuster {#adjust}

### Niveaux — `adjust.levels` {#levels--adjustlevels}

Fait correspondre une plage de hauteurs à une autre, le long d'une courbe. Ce qui se trouve entre Entrée basse et Entrée haute est réparti entre Sortie basse et Sortie haute ; ce qui se trouve en dehors est maintenu aux extrémités. Gamma infléchit le passage de l'un à l'autre : au-dessus de 1, il soulève les terres basses (sommets arrondis, vallées larges), en dessous de 1, il les aplanit (des plaines sous des pics acérés). Fonctionne aussi sur les masques, avec des valeurs de 0 à 1.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `in_low` | nombre | 0 | -4096 à 4096 blocs | La hauteur prise comme bas de la plage. En blocs. Habituellement de -64 à 512. |
| `in_high` | nombre | 256 | -4096 à 4096 blocs | La hauteur prise comme haut de la plage. En blocs. Habituellement de -64 à 512. |
| `out_low` | nombre | 0 | -4096 à 4096 blocs | Où va le bas de la plage. En blocs. Habituellement de -64 à 512. |
| `out_high` | nombre | 256 | -4096 à 4096 blocs | Où va le haut de la plage. En blocs. Habituellement de -64 à 512. |
| `gamma` | nombre | 1 | 0.05 à 20 | Au-dessus de 1, soulève le milieu de la plage ; en dessous de 1, l'abaisse. Habituellement de 0.2 à 5. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "levels": { "type": "adjust.levels", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "levels" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Courbe — `adjust.curve` {#curve--adjustcurve}

Remodèle un relief le long d'une courbe tracée de ses valeurs basses à ses valeurs hautes : aplanir les vallées, aiguiser les pics, soulever un plateau. Les valeurs d'Entrée basse à Entrée haute passent par la Courbe (à gauche : Entrée basse, à droite : Entrée haute ; en bas : Sortie basse, en haut : Sortie haute). Une courbe qui s'affaisse sous la diagonale aplanit les terres basses et raidit les sommets ; une courbe bombée au-dessus arrondit les sommets et soulève les plaines. Fonctionne aussi sur les masques, avec des valeurs de 0 à 1.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `curve` | profil | `[[0.0,0.0],[0.5,0.35],[1.0,1.0]]` |  | Comment les valeurs sont remodelées, d'Entrée basse (à gauche) à Entrée haute (à droite). |
| `in_low` | nombre | 62 | -4096 à 4096 blocs | La valeur à gauche de la courbe. En blocs. Habituellement de -64 à 320. |
| `in_high` | nombre | 300 | -4096 à 4096 blocs | La valeur à droite de la courbe. En blocs. Habituellement de -64 à 320. |
| `out_low` | nombre | 62 | -4096 à 4096 blocs | Ce que représente le bas de la courbe. En blocs. Habituellement de -64 à 320. |
| `out_high` | nombre | 300 | -4096 à 4096 blocs | Ce que représente le haut de la courbe. En blocs. Habituellement de -64 à 320. |
| `range` | choix | `given` | `given`, `own` | Si la courbe va d'Entrée basse à Entrée haute, ou sur la propre plage de l'entrée (ses extrémités représentent alors les points le plus bas et le plus haut de l'entrée). `given` : entre les hauteurs réglées. `own` : du point le plus bas de l'entrée à son point le plus haut, mesurés sur tout le terrain. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "curve": { "type": "adjust.curve", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "curve" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Terrasses — `adjust.terrace` {#terraces--adjustterrace}

Des marches taillées dans un relief entre deux hauteurs : des replats reliés par des contremarches, comme en forment les bancs rocheux ou les rizières en terrasses. Paliers est le nombre de replats entre Bas et Haut ; Netteté, la raideur des contremarches (0 une pente douce, 1 un mur). En dehors de Bas et Haut, le relief reste tel quel.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `steps` | entier | 8 | 1 à 256 | Le nombre de replats entre Bas et Haut. |
| `sharpness` | nombre | 0.7 | 0 à 1 | La raideur des contremarches. |
| `low` | nombre | 62 | -4096 à 4096 blocs | Où commencent les marches, en blocs. Généralement -64 à 320. |
| `high` | nombre | 300 | -4096 à 4096 blocs | Où elles s'arrêtent, en blocs. Généralement -64 à 320. |
| `strength` | nombre | 1 | 0 à 1 | Dans quelle mesure les marches remplacent la pente : 0 laisse le relief tel quel. |
| `range` | choix | `given` | `given`, `own` | Si les marches vont de Bas à Haut, ou du point le plus bas de l'entrée à son point le plus haut. `given` : entre les hauteurs choisies. `own` : du point le plus bas de l'entrée à son point le plus haut, mesurés sur tout le terrain. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "terrace" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "terrace": { "type": "adjust.terrace", "inputs": { "in": "relief" } }
  }
}
```

### Strates — `adjust.stratify` {#strata--adjuststratify}

Des couches de roche d'épaisseur inégale taillées dans un relief : des corniches sur les pentes, comme en laisse l'altération des roches sédimentaires. Couches est le nombre de bancs, d'épaisseurs variables, en lesquels l'étendue du relief est découpée ; Force, la planéité de leurs corniches ; Inclinaison penche les bancs à travers le terrain, d'ouest en est. Travaille sur l'étendue propre de l'entrée.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `layers` | entier | 14 | 1 à 200 | Le nombre de bancs en lesquels l'étendue est découpée. |
| `strength` | nombre | 0.7 | 0 à 1 | La planéité de leurs corniches. |
| `tilt` | nombre | 6 | -60 à 60 degrés | L'inclinaison des bancs, d'ouest en est. En degrés. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "stratify" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "stratify": { "type": "adjust.stratify", "inputs": { "in": "relief" } }
  }
}
```

### Borner — `adjust.clamp` {#clamp--adjustclamp}

Un relief maintenu entre deux hauteurs : rien sous Min, rien au-dessus de Max. Coupe les sommets à Max (des plateaux plats, le chapeau d'une mesa) et comble les creux jusqu'à Min (un fond marin, le fond plat d'une vallée).

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `min` | nombre | -64 | -4096 à 4096 blocs | Le point le plus bas du relief, en blocs. Généralement -64 à 320. |
| `max` | nombre | 320 | -4096 à 4096 blocs | Son point le plus haut, en blocs. Généralement -64 à 320. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "clamp": { "type": "adjust.clamp", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "clamp" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Replier — `adjust.fold` {#fold--adjustfold}

Renvoie vers le bas, en miroir, ce qui dépasse un niveau : des arêtes repliées en crêtes et en creux. Tout ce qui se trouve au-dessus de Niveau est reflété en dessous, comme si le relief était plié à cet endroit : une colline douce devient un anneau d'arêtes, un bruit devient des crêtes vives. Force mélange le pli avec le relief d'origine.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `level` | nombre | 120 | -4096 à 4096 blocs | Où le relief est plié, en blocs. Généralement -64 à 320. |
| `strength` | nombre | 1 | 0 à 1 | La part du pli retenue. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "fold": { "type": "adjust.fold", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "fold" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Inverser — `adjust.invert` {#invert--adjustinvert}

Retourne un relief à l'intérieur de sa propre étendue : son point le plus haut là où était son point le plus bas. Les vallées deviennent des arêtes et les sommets des fosses, entre les mêmes hauteurs minimale et maximale, mesurées sur tout le terrain. Pour un masque, Inverser dans Masques donne 1 − le masque.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "invert": { "type": "adjust.invert", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "invert" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Normaliser — `adjust.normalize` {#normalize--adjustnormalize}

Étire un relief pour que son point le plus bas se trouve à Bas et son point le plus haut à Haut. Mesure tout le relief, puis ramène ses points le plus bas et le plus haut à Bas et Haut : un relief de n'importe quelle étendue devient un relief aux hauteurs connues, ou un masque de 0 à 1. Les hauteurs sont mesurées à la résolution de la simulation, si bien que les sommets les plus fins peuvent atteindre les extrémités un peu tôt ; ils y sont alors maintenus.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `low` | nombre | 0 | -4096 à 4096 blocs | Où va le point le plus bas (0 pour un masque). En blocs. Généralement -64 à 512. |
| `high` | nombre | 1 | -4096 à 4096 blocs | Où va le point le plus haut (1 pour un masque). En blocs. Généralement -64 à 512. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "normalize": { "type": "adjust.normalize", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "normalize" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Flou — `adjust.blur` {#blur--adjustblur}

Adoucit un relief : les détails plus petits que Rayon disparaissent, les grandes formes restent. Un flou gaussien large de Rayon blocs. Les flous larges sont calculés à un niveau de détail plus grossier puis ramenés à pleine netteté, si bien qu'un flou de mille blocs coûte aussi peu qu'un flou de dix. Servez-vous-en pour adoucir un bruit avant de l'utiliser comme masque, pour arrondir des terrasses, ou pour tirer de vastes soulèvements de formes détaillées.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `radius` | nombre | 32 | 0 à 8192 blocs | La portée du lissage, en blocs. Généralement 1 à 512. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "blur": { "type": "adjust.blur", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "blur" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Accentuer — `adjust.sharpen` {#sharpen--adjustsharpen}

Fait ressortir les détails d'un relief : ce qui dépasse de son voisinage s'élève, ce qui est en dessous s'enfonce. Le relief moins son flou sur Rayon, multiplié par Quantité, lui est rajouté : les crêtes et les ravines d'environ Rayon de large ressortent davantage. De fortes quantités donnent au relief un air sculpté.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `radius` | nombre | 24 | 1 à 1024 blocs | La taille des détails mis en valeur, en blocs. Généralement 2 à 256. |
| `amount` | nombre | 0.8 | 0 à 8 | À quel point ils ressortent. Généralement 0 à 3. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "sharpen" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sharpen": { "type": "adjust.sharpen", "inputs": { "in": "relief" } }
  }
}
```

### Distorsion — `adjust.warp` {#warp--adjustwarp}

Déplace un relief selon un bruit : les lignes droites serpentent, les formes rondes se tordent, tout paraît moins artificiel. Chaque endroit prend la hauteur trouvée jusqu'à Quantité blocs plus loin, dans une direction qui varie en douceur sur Échelle. De petites quantités ôtent leur régularité aux formes ; de grandes les font tourbillonner comme de la roche sous pression.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `amount` | nombre | 60 | 0 à 4096 blocs | La distance du déplacement, en blocs. Généralement 0 à 600. |
| `scale` | nombre | 400 | 4 à 65536 blocs | La taille des déplacements, en blocs. Généralement 32 à 4000. |
| `octaves` | entier | 3 | 1 à 8 | La quantité de détours plus fins dans les déplacements. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "warp" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "warp": { "type": "adjust.warp", "inputs": { "in": "relief" } }
  }
}
```

### Transformer — `adjust.transform@2` {#transform--adjusttransform2}

Déplace, tourne, met à l'échelle et déforme un relief sur le terrain, en plein détail. Une Échelle supérieure à 1 agrandit le relief autour du milieu du terrain, Étirement le rend plus large d'est en ouest que du nord au sud ; Rotate le tourne, en degrés dans le sens horaire ; Offset east et Offset south le déplacent, en fractions du terrain. Deform le déplace selon un bruit doux de la taille de Deform size, pour qu'une forme faite une seule fois paraisse moins artificielle. Placez une Montagne, un Volcan ou un Cratère, puis transformez-en des copies avec Transformer et rassemblez-les avec Combiner.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `offset_x` | nombre | 0 | -1 à 1 fraction du côté du terrain | La distance du déplacement vers l'est, en fraction du terrain. |
| `offset_z` | nombre | 0 | -1 à 1 fraction du côté du terrain | La distance du déplacement vers le sud, en fraction du terrain. |
| `rotate` | nombre | 0 | -360 à 360 degrés | L'angle de rotation, dans le sens horaire. En degrés. |
| `scale` | nombre | 1 | 0.05 à 20 | De combien le relief est agrandi. Généralement 0.25 à 4. |
| `stretch` | nombre | 1 | 0.1 à 10 | De combien il est plus large d'est en ouest que du nord au sud, avant la rotation. Généralement 0.25 à 4. |
| `deform` | nombre | 0 | 0 à 2048 blocs | La distance à laquelle le relief est déplacé çà et là, en blocs. Généralement 0 à 400. |
| `deform_size` | nombre | 600 | 16 à 65536 blocs | La taille des déplacements, en blocs. Généralement 64 à 4000. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "transform" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "transform": { "type": "adjust.transform@2", "inputs": { "in": "relief" } }
  }
}
```

### Tourbillon — `adjust.swirl` {#swirl--adjustswirl}

Tord un relief autour d'un point, au maximum au centre, plus du tout à Rayon. Angle est la rotation du centre, en degrés ; Rayon, la portée de la torsion, en fraction du terrain ; X et Z, la position de son centre. Calculé sur tout le terrain à la résolution des simulations.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `in` (hauteur) — Le relief (ou le masque) à ajuster.

Sorties :

- `out` (hauteur) — Le relief ajusté.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `angle` | nombre | 120 | -1080 à 1080 degrés | La rotation du centre. En degrés. |
| `radius` | nombre | 0.5 | 0.01 à 2 fraction du côté du terrain | La portée de la torsion, en fraction du terrain. |
| `x` | nombre | 0.5 | -1 à 2 fraction du côté du terrain | La position de son centre, d'ouest en est. En fraction du côté du terrain. |
| `z` | nombre | 0.5 | -1 à 2 fraction du côté du terrain | La position de son centre, du nord au sud. En fraction du côté du terrain. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "swirl" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "swirl": { "type": "adjust.swirl", "inputs": { "in": "relief" } }
  }
}
```

### Overhang (1.2) — `legacy.overhang` {#overhang-12--legacyoverhang}

Des rebords qui avancent depuis le haut des falaises au-dessus du vide : une dalle de roche, donnée par son dessus et son dessous. Portée est la distance à laquelle les rebords avancent, Épaisseur leur épaisseur à leur départ de la falaise, Chute le plus petit dénivelé qui forme une falaise, Variation l'irrégularité de leur avancée le long de celle-ci. Dessus et Dessous alimentent une couche de la Sortie de carte.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `in` (hauteur) — Le relief sur lequel il travaille.

Sorties :

- `top` (hauteur) — Le dessus des rebords (le dessous là où il n'y en a pas).
- `bottom` (hauteur) — Leur face inférieure.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `reach` | nombre | 10 | 0 à 200 blocs | La distance à laquelle les rebords avancent. En blocs. |
| `thickness` | nombre | 8 | 1 à 200 blocs | L'épaisseur d'un rebord à son départ de la falaise. En blocs. |
| `drop` | nombre | 24 | 1 à 400 blocs | Le plus petit dénivelé qui forme une falaise. En blocs. |
| `variation` | nombre | 0.6 | 0 à 1 | L'irrégularité de l'avancée des rebords le long des falaises. |
| `seed` | entier | 12 | 0 à 4294967295 | Une autre graine les fait varier autrement. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "overhang" } },
    "overhang": { "type": "legacy.overhang", "inputs": { "in": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Simuler {#simulate}

### Érosion — `erosion.stream@3` {#erosion--erosionstream3}

Les rivières creusent des vallées qui se ramifient jusque dans chaque pente et laissent entre elles des arêtes vives ; les pentes fluent et glissent, et ce que l'eau emporte se dépose au fond des vallées et en cônes à leur pied. L'érosion qui donne aux montagnes leur air de montagnes, calculée du grossier au fin sur tout le terrain, les grandes vallées serpentant comme le font les rivières : l'eau se rassemble en rivières qui creusent leur lit par puissance fluviale (plus il y a d'eau et plus c'est raide, plus c'est profond), emportent ce qu'elles creusent et le déposent là où elles ralentissent, tandis que les pentes entre elles fluent et glissent jusqu'à l'angle d'éboulis. Utilisez-la après les formes et les bruits : Durée est le temps pendant lequel le terrain s'est érodé, Downcutting la part de creusement vertical des rivières plutôt que d'usure du terrain en largeur, Erosion scale la taille des plus petites vallées, Sediment removal la part de ce qui est creusé qui quitte le terrain au lieu de combler les vallées, Rock softness la facilité avec laquelle la roche cède. Hardness garde une partie de la roche debout ; Précipitations donne plus d'eau là où elle tombe. Les masques Écoulement, Usure et Dépôt servent à colorer les rivières, les ravines et les alluvions.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief à éroder.
- `hardness` (masque, facultatif) — La roche qui résiste : 1 s'use vingt fois plus lentement que 0. Laissé vide : de la roche tendre partout.
- `rainfall` (masque, facultatif) — La quantité de pluie qui tombe à chaque endroit : une carte des précipitations, une ombre pluviométrique. Laissé vide : la même pluie partout.

Sorties :

- `height` (hauteur) — Le relief érodé.
- `flow` (masque) — Là où l'eau coule : 1 dans les plus grandes rivières, s'estompant vers les plus petits ruisselets.
- `wear` (masque) — Là où l'eau a usé le sol, le plus là où elle a le plus creusé : lits de rivières, ravines.
- `deposition` (masque) — Là où ce qui a été usé s'est déposé : cônes, fonds de vallées, deltas.
- `sediment` (masque) — La quantité de sédiments que l'eau transporte à la fin : rivières boueuses, lits de gravier.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `duration` | nombre | 1 | 0 à 20 | Le temps pendant lequel le terrain s'est érodé : plus long, les vallées sont plus profondes et remontent plus loin dans les terres. Généralement 0 à 4. |
| `downcutting` | nombre | 0.35 | 0 à 1 | La part de creusement vertical des grandes rivières plutôt que de recul des pentes : élevée, des vallées profondes et étroites et des arêtes vives ; faible, des vallées larges et des collines arrondies. |
| `scale` | nombre | 64 | 4 à 4096 blocs | La largeur des plus petites vallées et rivières : en dessous, le sol ne fait que fluer et glisser. Plus large, le calcul est aussi plus grossier, et plus rapide. En blocs. Généralement 8 à 512. |
| `removal` | nombre | 0.2 | 0 à 1 | La part de ce que creusent les rivières qui quitte le terrain : 0 comble les fonds de vallées et étale des cônes ; 1 emporte tout. |
| `softness` | nombre | 0.5 | 0 à 1 | La facilité avec laquelle la roche cède à l'eau et flue. |
| `base` | nombre | -64 | -64 à 512 blocs | La hauteur sous laquelle l'eau est partie : rien n'est creusé en dessous (la mer, si elle est plus haute). En blocs. |
| `talus` | nombre | 42 | 10 à 80 degrés | La pente la plus raide où les versants tiennent : plus faible, des vallées plus larges et des arêtes plus rondes. En degrés. |
| `steps` | entier | 24 | 4 à 400 | Les pas à chaque niveau de la simulation : plus, un résultat plus fin, plus lent. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "stream" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "stream": { "type": "erosion.stream@3", "inputs": { "height": "relief" } }
  }
}
```

### Micro-érosion — `erosion.micro` {#micro-erosion--erosionmicro}

De fins ruisselets et ravines entaillent chaque pente, côte à côte et ramifiés, leurs débris déposés au pied des pentes : la dernière texture d'un relief érodé. Donne à un relief érodé sa texture fine : sur chaque pente, la pluie se rassemble en ruisselets espacés de quelques blocs qui descendent tout droit, se rejoignent et creusent des ravines, tandis que ce qu'ils usent se dépose là où la pente s'adoucit. Il laisse les grandes vallées telles quelles : utilisez-le donc après Érosion (ou sur tout relief déjà façonné). Échelle est l'espacement des ravines ; Force, leur profondeur ; Débris, la part de ce qu'elles creusent qui reste au pied des pentes au lieu de descendre les rivières. Hardness garde une partie de la roche lisse ; Masque indique où il agit.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief à texturer, déjà érodé.
- `hardness` (masque, facultatif) — La roche qui résiste : 1 s'use vingt fois plus lentement que 0. Laissé vide : de la roche tendre partout.
- `mask` (masque, facultatif) — Là où les ravines sont creusées : 0 nulle part. Laissé vide : partout.

Sorties :

- `height` (hauteur) — Le relief avec ses ravines.
- `flow` (masque) — Là où l'eau coule : 1 dans les plus grandes rivières, s'estompant vers les plus petits ruisselets.
- `wear` (masque) — Là où les ruisselets et les ravines ont creusé, le plus dans les plus profondes.
- `deposition` (masque) — Là où ce qu'ils ont creusé s'est déposé : pieds de pentes, creux.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `strength` | nombre | 1 | 0 à 10 | La profondeur des ravines. Généralement 0 à 3. |
| `scale` | nombre | 16 | 2 à 256 blocs | L'espacement des ravines, et la largeur de la plus petite : en dessous de deux fois l'échantillon de la simulation, c'est celle-ci. En blocs. Généralement 4 à 64. |
| `debris` | nombre | 0.5 | 0 à 1 | La part de ce que creusent les ravines qui se dépose au pied des pentes : 0 emporte tout. |
| `talus` | nombre | 50 | 10 à 80 degrés | La pente la plus raide où tiennent les parois des ravines : plus faible, des ravines plus larges et plus douces. En degrés. |
| `steps` | entier | 12 | 1 à 100 | Les pas de la simulation : plus, des ravines plus reliées et ramifiées, plus lent. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "micro": { "type": "erosion.micro", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "micro" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Éboulement — `erosion.rockslide` {#rock-slide--erosionrockslide}

Les parois raides perdent de la roche le long de leurs couloirs et restent nues et vives au-dessus de tabliers et de cônes d'éboulis à l'angle de repos. Ce que le gel et la gravité font aux montagnes : les pentes plus raides que l'Angle des falaises sont de la roche nue qui s'effrite, davantage dans les creux des parois (les couloirs) que sur leurs nervures. La roche tombe tant que le sol est plus raide que l'angle d'éboulis, puis s'amasse au pied des parois en tabliers et en cônes qui se tiennent à cet angle, enfouissant le pied des falaises. Quantité est la quantité de roche que perdent les parois, en blocs de recul ; Portée, la distance jusqu'à laquelle l'éboulis peut s'étaler. Utilisez-le après Érosion et Micro-érosion ; colorez les masques Éboulis et Roche en gravier et en pierre.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief dont les parois s'effritent.
- `hardness` (masque, facultatif) — La roche qui tient : 1 ne perd rien. Laissé vide : la même roche partout.

Sorties :

- `height` (hauteur) — Le relief, ses parois reculées au-dessus de leurs éboulis.
- `scree` (masque) — Là où se trouve l'éboulis, selon son épaisseur (une moitié pour un bloc et demi).
- `rock` (masque) — Les parois nues plus raides que l'Angle des falaises.
- `wear` (masque) — Là où les parois ont perdu le plus de roche.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `amount` | nombre | 6 | 0 à 200 blocs | La quantité de roche que perdent les parois les plus raides, en blocs de recul. Généralement 0 à 32. |
| `angle` | nombre | 40 | 15 à 85 degrés | Les pentes plus raides que cela sont de la roche nue qui s'effrite. En degrés. |
| `talus` | nombre | 32 | 10 à 80 degrés | L'angle de repos auquel se tient l'éboulis : plus faible, des tabliers plus larges. En degrés. |
| `chutes` | nombre | 0.6 | 0 à 1 | De combien les creux des parois perdent plus que leurs nervures : plus élevé, des couloirs plus profonds entre des nervures plus vives. |
| `removal` | nombre | 0.8 | 0 à 1 | La part de la roche tombée dans une rivière ou un ruisseau que celui-ci emporte : 0 laisse des cônes dans le lit des vallées. |
| `reach` | nombre | 160 | 8 à 2048 blocs | La distance jusqu'à laquelle l'éboulis peut s'étaler depuis les parois : plus loin, plus lent. En blocs. Généralement 32 à 512. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rockslide" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "rockslide": { "type": "erosion.rockslide", "inputs": { "height": "relief" } }
  }
}
```

### Vallées glaciaires — `ice.valleys` {#glacial-valleys--icevalleys}

Les vallées qui ont drainé assez de glace sont raclées en auges en U : fonds larges, parois raides, éperons tronqués et vallées latérales laissées suspendues. Transforme les vallées en V creusées par les rivières en auges telles qu'en laissent les glaciers, d'un coup plutôt qu'en simulant la glace (Glaciers le fait, lentement) : chaque vallée qui draine au moins Plus petit glacier est abaissée de Profondeur blocs pour la plus grande, moins pour les plus petites, et élargie en U autour de son axe, sur Largeur blocs pour la plus grande. Là où des auges se rencontrent, la plus basse l'emporte : les éperons entre elles sont tronqués, les vallées latérales restent suspendues au-dessus de la vallée principale et les fonds s'étendent de niveau, à travers les creux et sous la mer, en fjords. Limite des neiges réserve la glace aux vallées hautes ; Neige, s'il est branché, indique où la glace s'accumule. Utilisez-le après Érosion, avant Micro-érosion et Éboulement.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief dont la glace racle les vallées, déjà érodé par les rivières.
- `snow` (masque, facultatif) — Là où la neige s'accumule en glace : les vallées drainent plus de glace là où il y en a plus. Laissé vide : la même neige partout.

Sorties :

- `height` (hauteur) — Le relief, ses vallées raclées en auges.
- `ice` (masque) — Là où la glace a raclé, le plus au fond des auges.
- `wear` (masque) — Là où l'eau a usé le sol, le plus là où elle a le plus creusé : lits de rivières, ravines.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `depth` | nombre | 40 | 0 à 1000 blocs | La profondeur à laquelle la plus grande auge est raclée sous le lit de la rivière ; les plus petites moins, laissées suspendues. En blocs. Généralement 0 à 160. |
| `width` | nombre | 160 | 8 à 8192 blocs | La largeur du fond de la plus grande auge ; les plus petites sont plus étroites. En blocs. Généralement 16 à 1000. |
| `smallest` | nombre | 400 | 8 à 8192 blocs | Le côté de la plus petite surface qui doit se drainer vers une vallée pour que la glace la remplisse : plus élevé, moins d'auges, seulement les grandes vallées. En blocs. Généralement 64 à 2048. |
| `shape` | nombre | 0.5 | 0 à 1 | 0 des auges arrondies ; 1 des fonds plats rejoignant leurs parois à angle vif. |
| `walls` | nombre | 40 | 10 à 80 degrés | La raideur des parois des auges au-dessus de leur fond. En degrés. |
| `ela` | nombre | -64 | -64 à 2000 blocs | Les vallées sous cette hauteur contiennent de moins en moins de glace : -64, toutes les vallées. En blocs. Généralement -64 à 320. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "valleys" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "valleys": { "type": "ice.valleys", "inputs": { "height": "relief" } }
  }
}
```

### Particle erosion — `erosion.particle` {#particle-erosion--erosionparticle}

Des gouttes de pluie dévalent les pentes, creusant ravines et ruisselets là où elles accélèrent et déposant de la terre là où elles ralentissent. Le détail fin de l'érosion : chaque goutte de pluie descend la pente, ramasse de la terre là où elle prend de la vitesse et la lâche là où elle ralentit, dans les creux et au pied des pentes. Utilisez-la après Stream erosion, ou seule sur des collines et des falaises, pour des ravines, des ruisselets, des cônes d'éboulis et des fonds de vallées adoucis. Plus de Pluie creuse plus profond ; Capacité est la quantité qu'une goutte transporte ; Rayon, la largeur sur laquelle elle use le sol.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief à éroder.
- `hardness` (masque, facultatif) — La roche qui résiste : 1 s'use vingt fois plus lentement que 0. Laissé vide : de la roche tendre partout.
- `rainfall` (masque, facultatif) — La quantité de pluie qui tombe à chaque endroit : une carte des précipitations, une ombre pluviométrique. Laissé vide : la même pluie partout.

Sorties :

- `height` (hauteur) — Le relief érodé.
- `flow` (masque) — Là où l'eau coule : 1 dans les plus grandes rivières, s'estompant vers les plus petits ruisselets.
- `wear` (masque) — Là où l'eau a usé le sol, le plus là où elle a le plus creusé : lits de rivières, ravines.
- `deposition` (masque) — Là où ce qui a été usé s'est déposé : cônes, fonds de vallées, deltas.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `rain` | nombre | 1 | 0.05 à 16 | Les gouttes de pluie par échantillon de la simulation : plus, des ravines plus profondes, plus lent. Généralement 0.1 à 4. |
| `erosion` | nombre | 0.3 | 0 à 1 | La vitesse à laquelle une goutte ramasse de la terre là où elle peut en transporter plus. |
| `deposition` | nombre | 0.3 | 0 à 1 | La vitesse à laquelle une goutte dépose ce qu'elle transporte au-delà de sa capacité. |
| `capacity` | nombre | 4 | 0 à 32 | La quantité de terre qu'une goutte rapide sur une pente raide peut transporter. Généralement 0.5 à 16. |
| `evaporation` | nombre | 0.02 | 0 à 0.5 | La part de son eau qu'une goutte perd à chaque pas : plus élevée, des ravines plus courtes. |
| `radius` | nombre | 6 | 1 à 64 blocs | La largeur sur laquelle une goutte use le sol autour d'elle. En blocs. |
| `inertia` | nombre | 0.05 | 0 à 0.95 | À quel point une goutte garde sa direction plutôt que de tourner vers le bas de la pente : plus élevée, des ravines plus droites et plus longues. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "particle" } },
    "particle": { "type": "erosion.particle", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Érosion thermique — `erosion.thermal` {#thermal-erosion--erosionthermal}

La roche meuble glisse le long des pentes plus raides que son angle de repos et s'amasse à leur pied en éboulis. Fait reculer les falaises et remplit le pied des pentes d'éboulis, comme le font le gel et la gravité : ce qui est plus raide que l'Angle d'éboulis cède de la matière à ses voisins plus bas jusqu'à être stable. Plus d'itérations se rapprochent de cet angle ; Force est la quantité qui se déplace à chacune ; Hardness garde debout les falaises de roche dure tandis que les bancs tendres s'effritent. La sortie Éboulis indique où la matière s'est déposée : éboulis, gravier, gravats.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief à user.
- `hardness` (masque, facultatif) — La roche qui tient : 1 ne s'effrite jamais, 0 s'effrite comme l'indique Force. Laissé vide : la même roche partout.

Sorties :

- `height` (hauteur) — Le relief usé.
- `talus` (masque) — Là où la matière s'est déposée, selon la quantité (1 pour 2 blocs et plus).

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `angle` | nombre | 35 | 5 à 80 degrés | La pente la plus raide sur laquelle la matière meuble tient. En degrés. |
| `iterations` | entier | 50 | 1 à 1000 | Le nombre de fois où la matière glisse : plus, plus près de l'angle d'éboulis. |
| `strength` | nombre | 0.5 | 0.01 à 1 | La part de ce qui est trop raide qui se déplace à chaque itération. |
| `strata` | nombre | 0 | 0 à 128 blocs | L'épaisseur des bancs de roche : les bancs durs restent debout en falaises tandis que les tendres entre eux reculent en replats, un escalier de terrasses. 0 : une seule roche partout. En blocs. Généralement 0 à 32. |
| `strata_hardness` | nombre | 0.85 | 0 à 1 | À quel point les bancs durs résistent : 1 ne s'effrite jamais. |
| `strata_share` | nombre | 0.4 | 0.05 à 0.95 | La part de roche dure dans chaque paire de bancs : plus, des falaises plus hautes et des replats plus étroits. |
| `strata_warp` | nombre | 0.3 | 0 à 2 | L'ondulation des bancs vers le haut et vers le bas à travers le terrain, en bancs. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "thermal" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "thermal": { "type": "erosion.thermal", "inputs": { "height": "relief" } }
  }
}
```

### Sédiments — `sediment.deposit` {#sediment--sedimentdeposit}

La roche meuble et la terre perdues par les pentes raides descendent avec l'eau et se déposent là où elle ralentit : cônes au pied des montagnes, vallées et bassins comblés, deltas à la mer. Dépose ce que perdent les montagnes, sans rien creuser : les pentes raides de Source fournissent Quantité blocs de matière sur la durée, l'eau l'emporte le long de ses chemins et la lâche là où ils s'aplanissent, étalant des cônes alluviaux au débouché des vallées, des fonds plats dans les vallées et les bassins, et des deltas là où les rivières rejoignent la mer. Utilisez-le après Stream erosion, ou sur n'importe quel massif, pour adoucir son pied jusque dans les plaines.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief qui perd et accumule.
- `source` (masque, facultatif) — D'où vient la matière meuble (toujours uniquement de ses pentes raides). Laissé vide : toutes les pentes raides.

Sorties :

- `height` (hauteur) — Le relief avec ses sédiments déposés.
- `deposition` (masque) — Là où ce qui a été usé s'est déposé : cônes, fonds de vallées, deltas.
- `wear` (masque) — D'où vient la matière.
- `sediment` (masque) — La quantité de sédiments que l'eau transporte à la fin : rivières boueuses, lits de gravier.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `amount` | nombre | 6 | 0 à 200 blocs | Les blocs de matière que perdent les pentes les plus raides sur la durée. Généralement 0 à 40. |
| `deposition` | nombre | 0.7 | 0 à 1 | La facilité avec laquelle l'eau lâche ce qu'elle transporte : plus élevée, des cônes plus courts et plus raides ; plus faible, de la matière emportée loin dans les vallées et jusqu'à la mer. |
| `iterations` | entier | 150 | 10 à 2000 | Les pas à chaque niveau de la simulation : plus, des cônes qui s'étalent plus loin. |
| `creep` | nombre | 0.05 | 0 à 1 | À quel point le sol meuble flue et s'adoucit. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "deposit": { "type": "sediment.deposit", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "deposit" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Glaciers — `ice.glacier` {#glaciers--iceglacier}

La glace s'accumule au-dessus de la limite des neiges, descend les vallées et les racle en U, avec des cirques à leur tête, des fjords sous la mer et des moraines à leur extrémité. La neige au-dessus de la ligne d'équilibre (ELA) se change en glace, qui s'écoule vers le bas et fond sous cette ligne. Là où elle glisse, elle use son lit : les vallées fluviales en V deviennent de larges auges en U, leur tête des cirques en forme de fauteuil, les vallées latérales restent suspendues, et les vallées que la glace a portées sous la mer deviennent des fjords. Des moraines se déposent le long de ses bords et là où elle s'arrête. Abaissez la ligne ou augmentez Accumulation pour des glaciers plus grands ; Force est la profondeur à laquelle ils creusent.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief que la glace recouvre.
- `snow` (masque, facultatif) — Là où la neige tombe (une carte de neige ou de précipitations) : 0, aucune glace ne se forme. Laissé vide : la même neige partout.

Sorties :

- `height` (hauteur) — Le relief raclé par la glace, ses moraines déposées.
- `ice` (masque) — Là où se trouve la glace à la fin, selon son épaisseur (1 pour 30 blocs et plus).
- `wear` (masque) — Là où l'eau a usé le sol, le plus là où elle a le plus creusé : lits de rivières, ravines.
- `deposition` (masque) — Là où la glace a déposé ses moraines, le long de ses bords et là où elle s'arrête.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `ela` | nombre | 170 | -64 à 320 blocs | La ligne d'équilibre : au-dessus, la neige s'accumule en glace ; en dessous, la glace fond. En blocs. Généralement 60 à 300. |
| `accumulation` | nombre | 1 | 0 à 10 | La vitesse à laquelle la glace s'accumule au-dessus de la ligne et fond en dessous : plus élevée, des glaciers plus épais qui descendent plus bas. Généralement 0 à 4. |
| `strength` | nombre | 1 | 0 à 10 | La profondeur à laquelle la glace racle son lit. Généralement 0 à 4. |
| `iterations` | entier | 800 | 10 à 10000 | Les pas de la simulation : plus, une ère glaciaire plus ancienne, des auges plus profondes. |
| `moraines` | nombre | 3 | 0 à 32 blocs | La hauteur des crêtes de débris le long des bords de la glace. En blocs. |
| `flow` | nombre | 1 | 0 à 10 | La facilité avec laquelle la glace s'écoule et glisse : plus élevée, des glaciers plus minces et plus rapides. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "glacier": { "type": "ice.glacier", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "glacier" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Vent — `wind.erosion` {#wind--winderosion}

Le vent souffle le sable meuble en dunes, en crêtes là où le sable abonde et en croissants là où il est rare, et use la roche nue qui lui fait face. Étale Sable blocs de sable meuble (là où le masque Sable l'indique) et laisse le vent le travailler : il soulève le sable à découvert, le porte d'un bond sous le vent et le dépose à l'abri de chaque élévation, si bien que les dunes grandissent avec un dos en pente douce face au vent et un front d'avalanche raide de l'autre côté. Beaucoup de sable donne des cordons transversaux ; peu donne des barkhanes. Abrasion use la roche exposée au vent en arêtes profilées (yardangs). Branchez un vecteur de vent (le nœud Vent de Climat) pour que le vent tourne au-dessus du terrain.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le sol sous le sable.
- `sand` (masque, facultatif) — Là où se trouve le sable meuble au départ. Laissé vide : du sable partout.
- `wind` (vecteur, facultatif) — La direction du vent à chaque endroit. Laissé vide : le réglage Direction partout.

Sorties :

- `height` (hauteur) — Le sol avec ses dunes.
- `sand` (masque) — L'épaisseur du sable (1 pour 8 blocs et plus).
- `wear` (masque) — Là où l'eau a usé le sol, le plus là où elle a le plus creusé : lits de rivières, ravines.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `direction` | nombre | 0 | 0 à 360 degrés | Vers où souffle le vent : 0° l'est, 90° le sud. En degrés. |
| `sand_depth` | nombre | 6 | 0 à 64 blocs | Les blocs de sable meuble à souffler : beaucoup, des cordons transversaux ; peu, des croissants. Généralement 0 à 24. |
| `hop` | nombre | 12 | 1 à 128 blocs | La distance parcourue par un grain en un bond : plus longue, des dunes plus grandes et plus espacées. En blocs. Généralement 4 à 48. |
| `iterations` | entier | 400 | 10 à 10000 | Les pas de la simulation : plus, des dunes plus grandes et plus régulières. |
| `strength` | nombre | 1 | 0 à 5 | La quantité de sable que le vent soulève à chaque pas. |
| `abrasion` | nombre | 0 | 0 à 5 | La vitesse à laquelle le sable soufflé use la roche nue exposée au vent. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "erosion": { "type": "wind.erosion", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "erosion" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Écoulement — `water.flow` {#flow--waterflow}

Là où ruisselle la pluie, sous forme de masque : clair dans les rivières, s'estompant vers chaque ruisselet. Suit la pluie le long du relief, à travers creux et plats jusqu'à la mer ou au bord du terrain, et mesure la surface de terrain qui se draine par chaque endroit. Servez-vous-en pour peindre des lits de rivières, des fonds de vallées humides et des ravines, ou pour piloter la végétation. Small streams montre davantage les ruisselets à côté des rivières.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief sur lequel l'eau coule.
- `rainfall` (masque, facultatif) — La quantité de pluie qui tombe à chaque endroit : une carte des précipitations, une ombre pluviométrique. Laissé vide : la même pluie partout.

Sorties :

- `flow` (masque) — Là où l'eau coule : 1 dans les plus grandes rivières, s'estompant vers les plus petits ruisselets.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `spread` | nombre | 0.5 | 0 à 1 | À quel point les petits cours d'eau apparaissent à côté des grandes rivières. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "flow": { "type": "water.flow", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.flow": "flow" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Rivières — `water.rivers` {#rivers--waterrivers}

Des rivières là où se draine assez de terrain, leur lit et leurs berges creusés dans le relief, plus larges et plus profondes vers l'aval, avec des lacs dans les creux profonds. Suit la pluie jusqu'à la mer ou au bord du terrain et trace une rivière partout où se draine assez de terrain : un filet à sa source, plus large et plus profond à mesure que l'eau la rejoint. Son eau ne fait que descendre, entaillant le rebord des creux peu profonds et remplissant de lacs les creux profonds. Seuil règle le nombre de rivières ; Largeur et Profondeur, celles de la plus grande ; Berges, la douceur de la pente du terrain qui descend vers elles. L'eau déjà présente sur la carte (branchée sur Eau) est conservée, et les rivières s'arrêtent là où elles l'atteignent.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief sur lequel coulent les rivières.
- `water` (hauteur, facultatif) — L'eau déjà présente (les rivières et lacs d'une carte) : conservée, et les rivières s'y terminent. Laissé vide : pas encore d'eau.

Sorties :

- `height` (hauteur) — Le relief avec le lit et les berges des rivières creusés.
- `rivers` (masque) — 1 dans le lit des rivières, s'estompant sur leurs berges.
- `water` (hauteur) — La surface de l'eau là où il y en a, en blocs ; bien sous le sol ailleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `threshold` | nombre | 0.55 | 0 à 1 | La surface de terrain qui doit se drainer vers un endroit pour qu'une rivière y coule : plus élevé, des rivières moins nombreuses et plus grandes. |
| `width` | nombre | 14 | 1 à 256 blocs | La largeur de la plus grande rivière ; les plus petites en font le quart. En blocs. Généralement 2 à 64. |
| `depth` | nombre | 5 | 0.5 à 64 blocs | La profondeur de la plus grande rivière. En blocs. Généralement 1 à 16. |
| `banks` | nombre | 1 | 0 à 8 | La distance sur laquelle les berges descendent vers l'eau, en largeurs de rivière. Généralement 0 à 4. |
| `meander` | nombre | 0.5 | 0 à 3 | L'amplitude des méandres des rivières autour du chemin de l'eau, en largeurs de rivière : 0 le suit tout droit. Généralement 0 à 1.5. |
| `lakes` | nombre | 0.5 | 0 à 1 | Quels creux contiennent des lacs au lieu d'être entaillés : 0 aucun, 1 tout creux d'un bloc de profondeur. |
| `sea` | nombre | 62 | -64 à 320 blocs | Les rivières s'arrêtent là où le sol passe en dessous. En blocs. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rivers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "rivers": { "type": "water.rivers", "inputs": { "height": "relief" } }
  }
}
```

### Lacs — `water.lakes` {#lakes--waterlakes}

Chaque creux se remplit jusqu'à son point de débordement : d'eau, ou de terre. Trouve chaque creux du relief, là où la pluie s'accumulerait, et le remplit jusqu'au niveau où il déborde. Quantité 0 en fait des lacs ; 1 les comble de terre, comme le feraient des sédiments, en adoucissant le terrain ; entre les deux, un peu des deux. Ce qui se trouve sous le niveau de la mer appartient à la mer, pas à un lac.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief dont les creux se remplissent.

Sorties :

- `height` (hauteur) — Le relief, ses creux comblés de terre autant que l'indique Quantité.
- `lakes` (masque) — Là où se trouvent les lacs, selon leur profondeur (1 pour un bloc et demi et plus).
- `water` (hauteur) — La surface de l'eau là où il y en a, en blocs ; bien sous le sol ailleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `amount` | nombre | 0 | 0 à 1 | La part de chaque creux comblée de terre plutôt que d'eau : 0, des lacs ; 1, un sol plat. |
| `sea` | nombre | 62 | -64 à 320 blocs | En dessous, les creux appartiennent à la mer : les creux s'y déversent. En blocs. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "lakes": { "type": "water.lakes", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "lakes" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Mer — `water.sea` {#sea--watersea}

La mer jusqu'à un niveau, là où le bord du terrain la laisse entrer, et le rivage autour. Inonde le relief jusqu'à Niveau depuis le bord du terrain : un terrain bas derrière un terrain plus haut reste sec, sauf si Connected est désactivé. Son masque Rivage suit la côte, une bande de hauteur autour du niveau, pour les plages et le pied des falaises.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief que la mer inonde.

Sorties :

- `height` (hauteur) — Le relief, tel quel.
- `water` (hauteur) — La surface de l'eau là où il y en a, en blocs ; bien sous le sol ailleurs.
- `shore` (masque) — Une bande le long de la côte, de Rivage blocs de hauteur de part et d'autre du niveau.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `level` | nombre | 62 | -64 à 320 blocs | La surface de la mer. En blocs. |
| `shore` | nombre | 4 | 0.5 à 64 blocs | Le nombre de blocs de hauteur de part et d'autre du niveau qu'occupe le rivage. Généralement 0.5 à 16. |
| `connected` | booléen | true |  | Seulement là où la mer entre depuis le bord du terrain ; désactivé, tout endroit sous le niveau est de la mer. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "sea" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sea": { "type": "water.sea", "inputs": { "height": "relief" } }
  }
}
```

### Erosion (1.2) — `legacy.erosion` {#erosion-12--legacyerosion}

L'eau qui dévale les pentes emporte la terre des hauteurs vers les vallées : ravines, pentes adoucies, cônes alluviaux. Pluie est le nombre de gouttes qui tombent sur chaque échantillon ; Érosion et Dépôt, la quantité de terre qu'une goutte prend et laisse ; Capacité, la quantité qu'elle peut transporter ; Évaporation, la vitesse à laquelle elle s'assèche ; Rayon, le pinceau avec lequel une goutte use le sol, en blocs.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `in` (hauteur) — Le relief sur lequel il travaille.

Sorties :

- `height` (hauteur) — Le relief usé.
- `flow` (masque) — Là où l'eau a coulé.
- `deposits` (masque) — Là où la terre s'est déposée.
- `wear` (masque) — Là où la terre a été prise.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `rain` | nombre | 1 | 0 à 20 | Les gouttes sur chaque échantillon. |
| `erosion` | nombre | 0.3 | 0 à 1 | La quantité de terre qu'une goutte prend. |
| `deposition` | nombre | 0.3 | 0 à 1 | La quantité de terre qu'une goutte laisse. |
| `capacity` | nombre | 4 | 0 à 64 | La quantité de terre qu'une goutte peut transporter. |
| `evaporation` | nombre | 0.02 | 0 à 0.5 | La vitesse à laquelle une goutte s'assèche. |
| `radius` | nombre | 6 | 1 à 64 blocs | Le pinceau avec lequel une goutte use le sol. En blocs. |
| `seed` | entier | 5 | 0 à 4294967295 | Une autre graine fait tomber la pluie autrement. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "erosion": { "type": "legacy.erosion", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "erosion" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Rivers (1.2) — `legacy.rivers` {#rivers-12--legacyrivers}

Des rivières tracées là où coule l'eau de tout le terrain, plus larges et plus profondes vers l'aval, creusées dans leurs vallées, avec des lacs dans les creux qu'elles traversent. Seuil est la surface de terrain qui doit se drainer vers un endroit pour qu'une rivière y coule (plus élevé : des rivières moins nombreuses et plus grandes) ; Profondeur et Largeur, celles de la plus grande ; Mer, le niveau où les rivières s'arrêtent ; Berges, la distance sur laquelle les berges descendent, en largeurs de rivière ; Lacs, quels creux contiennent des lacs.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `in` (hauteur) — Le relief sur lequel il travaille.
- `water_level` (hauteur, facultatif) — L'eau déjà présente (les rivières d'un autre nœud).

Sorties :

- `height` (hauteur) — Le relief avec les rivières creusées.
- `rivers` (masque) — Là où elles coulent.
- `water` (hauteur) — Le niveau de l'eau.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `threshold` | nombre | 0.55 | 0 à 1 | La surface de terrain qui doit se drainer vers un endroit pour qu'une rivière y coule. |
| `depth` | nombre | 5 | 0 à 100 blocs | La profondeur de la plus grande rivière. En blocs. |
| `width` | nombre | 14 | 1 à 400 blocs | La largeur de la plus grande rivière. En blocs. |
| `sea` | nombre | 63 | -10000 à 320 blocs | Le niveau de la mer, où les rivières s'arrêtent (−10000 : pas de mer). En blocs. |
| `banks` | nombre | 1 | 0 à 10 | La distance sur laquelle les berges descendent vers l'eau, en largeurs de rivière. |
| `lakes` | nombre | 0.5 | 0 à 1 | Quels creux traversés par les rivières contiennent des lacs. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rivers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "rivers": { "type": "legacy.rivers", "inputs": { "in": "relief" } }
  }
}
```

### Lakes (1.2) — `legacy.lakes` {#lakes-12--legacylakes}

Les creux que l'eau remplirait, remplis : des lacs et des fonds de vallées plats. Quantité va de rien (0) à tous les creux pleins (1) ; Mer est le niveau sous lequel un creux appartient à la mer, et non à un lac.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `in` (hauteur) — Le relief sur lequel il travaille.

Sorties :

- `height` (hauteur) — Le relief.
- `lakes` (masque) — Là où se trouvent les lacs.
- `water` (hauteur) — Le niveau des lacs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `amount` | nombre | 1 | 0 à 1 | De rien à tous les creux pleins. |
| `sea` | nombre | 63 | -10000 à 320 blocs | Le niveau de la mer (−10000 : pas de mer). En blocs. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "lakes": { "type": "legacy.lakes", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "lakes" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Sea (1.2) — `legacy.sea` {#sea-12--legacysea}

Un niveau de la mer : là où le sol est sous l'eau, et son rivage. Niveau est la hauteur de la mer ; Rivage, la largeur du rivage, en blocs de hauteur autour d'elle.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `in` (hauteur) — Le relief sur lequel il travaille.

Sorties :

- `height` (hauteur) — Le relief.
- `water` (masque) — Là où se trouve la mer.
- `shore` (masque) — Son rivage.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `level` | nombre | 62 | -64 à 320 blocs | La hauteur de la mer. En blocs. |
| `shore` | nombre | 4 | 0 à 100 blocs | La largeur du rivage, en blocs de hauteur. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "sea" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sea": { "type": "legacy.sea", "inputs": { "in": "relief" } }
  }
}
```

### Flow (1.2) — `legacy.flow` {#flow-12--legacyflow}

Là où l'eau du terrain coule et se rassemble. Étalement est la mesure dans laquelle les petits ruisselets apparaissent à côté des grandes rivières.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `in` (hauteur) — Le relief sur lequel il travaille.

Sorties :

- `mask` (masque) — Là où l'eau coule, 1 dans les plus grandes rivières.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `spread` | nombre | 0.5 | 0 à 1 | À quel point les petits ruisselets apparaissent à côté des grandes rivières. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "flow": { "type": "legacy.flow", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "flow" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Climat {#climate}

### Température — `climate.temperature` {#temperature--climatetemperature}

La chaleur de chaque endroit : plus chaud vers un côté du terrain, plus froid avec l'altitude, plus doux près de la mer. Vers est le côté chaud (90 pour le sud, comme dans l'hémisphère nord) ; la température va de Froid sur le côté opposé à Chaud sur celui-ci. Gradient thermique retire des degrés tous les 100 blocs au-dessus de la mer, pour que les sommets gèlent ; Modération marine rapproche la mer d'une douce température de 12 °C. Variation ajoute des zones plus chaudes et plus froides à grande échelle. Alimentez-en Biomes, et la Température de la Sortie de carte.

Entrées :

- `height` (hauteur, facultatif) — Le relief (plat au niveau de la mer s'il n'est pas branché).

Sorties :

- `temperature` (masque) — 0 pour −30 °C, 1 pour +45 °C.
- `celsius` (hauteur) — La température en °C.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `toward` | nombre | 90 | -360 à 360 degrés | Le côté chaud, en degrés (0 l'est, 90 le sud). |
| `warm` | nombre | 28 | -30 à 45 °C | La température au bord chaud, en °C. Un champ branché sur l'entrée `@warm` la pilote endroit par endroit. |
| `cold` | nombre | -8 | -30 à 45 °C | La température au bord froid, en °C. Un champ branché sur l'entrée `@cold` la pilote endroit par endroit. |
| `lapse` | nombre | 5 | 0 à 30 °C | Le nombre de degrés en moins tous les 100 blocs au-dessus de la mer. En °C. |
| `sea_moderation` | nombre | 0.3 | 0 à 1 | À quel point la mer rapproche la température d'une douce valeur de 12 °C. |
| `variation` | nombre | 2 | 0 à 20 °C | De combien les zones plus chaudes et plus froides à grande échelle la font varier, en °C. |
| `variation_scale` | nombre | 3000 | 32 à 65536 blocs | La taille de ces zones, en blocs. Généralement 200 à 10000. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "temperature": "temperature" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "temperature": { "type": "climate.temperature" }
  }
}
```

### Vent — `climate.wind` {#wind--climatewind}

Le vent dominant sur le terrain, dévié autour des hauteurs. Direction est l'endroit vers lequel souffle le vent (0 l'est, 90 le sud) : les vents d'ouest d'Europe soufflent vers l'est. Déviation est la mesure dans laquelle le relief le dévie au lieu de le laisser monter. La sortie est une direction et une force en chaque endroit, pour les dunes, la pluie et l'érosion éolienne.

Entrées :

- `height` (hauteur, facultatif) — Le relief (plat au niveau de la mer s'il n'est pas branché).

Sorties :

- `wind` (vecteur) — Vers où souffle le vent, et avec quelle force.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `direction` | nombre | 0 | -360 à 360 degrés | Vers où souffle le vent, en degrés (0 l'est, 90 le sud). |
| `strength` | nombre | 1 | 0 à 10 | Sa force. |
| `deflection` | nombre | 0.5 | 0 à 1 | À quel point le relief le dévie. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "wind": { "type": "climate.wind" }
  }
}
```

### Précipitations — `climate.rainfall` {#rainfall--climaterainfall}

Là où tombe la pluie : l'air emporte l'humidité de la mer sous le vent et la perd en s'élevant, si bien que les pentes exposées au vent sont humides et les terres derrière les montagnes sèches. Direction est l'endroit vers lequel souffle le vent. Humidité apportée est l'humidité de l'air qui arrive ; Orographique, la quantité de pluie que perd l'air qui s'élève (élevé : de profondes ombres pluviométriques derrière les chaînes) ; Remplir, la vitesse à laquelle l'air se recharge en humidité au-dessus de la mer ; Assèchement, la vitesse à laquelle il se vide de sa pluie au-dessus des terres plates. Calculé sur tout le terrain à la résolution des simulations ; le résultat va de 0 (le plus sec) à 1 (le plus humide).

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief que l'air traverse.

Sorties :

- `rain` (masque) — La quantité de pluie qui tombe, de 0 à 1.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `direction` | nombre | 0 | -360 à 360 degrés | Vers où souffle le vent, en degrés (0 l'est, 90 le sud). |
| `moisture` | nombre | 1 | 0 à 4 | L'humidité de l'air qui arrive. |
| `orographic` | nombre | 1 | 0 à 10 | La quantité de pluie que perd l'air qui s'élève. |
| `refill` | nombre | 0.5 | 0 à 10 | La vitesse à laquelle l'air se recharge en humidité au-dessus de la mer. |
| `drying` | nombre | 0.5 | 0 à 10 | La vitesse à laquelle il se vide de sa pluie au-dessus des terres plates. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.rain": "rainfall" } },
    "rainfall": { "type": "climate.rainfall", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Humidité — `climate.humidity` {#humidity--climatehumidity}

L'humidité de chaque endroit : humide près de la mer, de plus en plus sec vers l'intérieur, plus humide là où tombe la pluie. Intérieur des terres est la distance de la mer jusqu'à laquelle l'air reste humide. Branchez Précipitations pour des ombres pluviométriques et des versants au vent humides ; Poids de la pluie est le poids de la pluie face à la proximité de la mer. Variation ajoute des zones à grande échelle ; Irrégularité laisse la bande humide côtière s'élargir et se rétrécir le long de la côte, pour que les forêts ne suivent pas le rivage sur une largeur constante. Alimentez-en Biomes, et l'Humidité de la Sortie de carte.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief : ce qui est sous le niveau de la mer est de la mer.
- `rainfall` (masque, facultatif) — La quantité de pluie qui tombe (seule la proximité de la mer compte s'il n'est pas branché).

Sorties :

- `humidity` (masque) — De 0 (sec) à 1 (humide).

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `inland` | nombre | 1500 | 1 à 65536 blocs | La distance de la mer jusqu'à laquelle l'air reste humide, en blocs. Généralement 100 à 8000. |
| `rain_weight` | nombre | 0.6 | 0 à 1 | Le poids des précipitations face à la proximité de la mer. |
| `variation` | nombre | 0.1 | 0 à 1 | De combien les zones à grande échelle la font varier. |
| `irregularity` | nombre | 0.5 | 0 à 1 | À quel point la bande humide côtière s'élargit et se rétrécit le long de la côte au lieu de garder une largeur constante. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "humidity": { "type": "climate.humidity", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "humidity": "humidity" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Biomes — `climate.biomes` {#biomes--climatebiomes}

Les biomes du jeu d'après le climat : les océans selon leur chaleur, les plages, les rivières, les pics et les prairies selon l'altitude, et sur la terre ferme un tableau de la température en fonction de l'humidité. Branchez Température et Humidité (et Hauteur, Eau pour les océans, les plages, les rivières et les pics). Au-delà de Pics blocs au-dessus de la mer se trouvent des pics gelés, déchiquetés ou pierreux, avec des prairies et des bosquets juste en dessous ; à moins de Plage blocs du niveau de la mer, des plages. Sur la terre ferme : plaines enneigées et taïga dans le froid, plaines et forêts dans le tempéré, savane et marais dans le chaud, désert, badlands et jungle dans le très chaud. La sortie Biome va vers la Sortie de carte ; la sortie Couleur les montre comme le font les cartes.

Entrées :

- `temperature` (masque) — La température, telle que la donne un nœud Température.
- `humidity` (masque) — L'humidité, de 0 à 1.
- `height` (hauteur, facultatif) — Le relief, pour les océans, les plages et les pics (de la terre partout s'il n'est pas branché).
- `water` (hauteur, facultatif) — La surface de l'eau, pour les rivières et les lacs.

Sorties :

- `biome` (biome) — Le biome de chaque endroit.
- `color` (couleur) — La couleur de chaque biome, telle que la montrent les cartes.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `peaks` | nombre | 170 | 0 à 4096 blocs | La hauteur au-dessus de la mer où commencent les pics, en blocs. Généralement 0 à 300. |
| `beach` | nombre | 3 | 0 à 64 blocs | La hauteur au-dessus de la mer jusqu'à laquelle montent les plages, en blocs. |
| `wiggle` | nombre | 0.5 | 0 à 1 | À quel point les frontières entre biomes serpentent au lieu de suivre les lignes douces du climat. |
| `wiggle_scale` | nombre | 300 | 16 à 16000 blocs | La taille des détours des frontières, en blocs. Généralement 50 à 2000. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "biomes": { "type": "climate.biomes", "inputs": { "humidity": "slopes", "temperature": "slopes" } },
    "out": { "type": "output.map", "inputs": { "biome": "biomes", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

## Masques {#masks}

### Hauteur — `mask.height` {#height--maskheight}

Là où le sol se trouve entre deux hauteurs : 1 de De à À, s'estompant sur Douceur de part et d'autre. Sélectionne des tranches d'altitude : les sommets enneigés (De haut, À au sommet), les terres basses au bord de la mer, une bande de forêt. Les hauteurs sont en blocs, comme celles du relief ; Douceur estompe les bords pour que ce qui est peint au travers se mélange.

Entrées :

- `height` (hauteur) — Le relief à mesurer.

Sorties :

- `mask` (masque) — 1 entre De et À.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `from` | nombre | 90 | -2048 à 4096 blocs | Le bas de la bande, en blocs. Généralement -64 à 320. |
| `to` | nombre | 200 | -2048 à 4096 blocs | Le haut de la bande, en blocs. Généralement -64 à 320. |
| `softness` | nombre | 10 | 0 à 1024 blocs | La distance sur laquelle les bords s'estompent, en blocs. Généralement 0 à 60. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "height": { "type": "mask.height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "height" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Pente — `mask.slope` {#slope--maskslope}

Là où le sol est raide : 0 sous De degrés, 1 au-dessus de À, une transition douce entre les deux (et retour à 0 au-dessus de Haut, s'il est réglé). Sélectionne les pentes selon leur raideur : les falaises pour la roche, le terrain doux pour l'herbe et la neige (inversé). Haut ne garde qu'une bande de pentes (les éboulis entre 30° et 40°, par exemple). La pente est mesurée entre échantillons voisins, si bien qu'un aperçu grossier montre des pentes un peu plus douces que la génération finale.

Entrées :

- `height` (hauteur) — Le relief à mesurer.

Sorties :

- `mask` (masque) — 1 là où c'est raide.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `from` | nombre | 25 | 0 à 90 degrés | Les pentes plus douces que cela valent 0. En degrés. |
| `to` | nombre | 45 | 0 à 90 degrés | Les pentes plus raides que cela valent 1. En degrés. |
| `upper` | nombre | 90 | 0 à 90 degrés | Les pentes plus raides que cela valent de nouveau 0 (90 : aucune). En degrés. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "slope" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slope": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Courbure — `mask.curvature` {#curvature--maskcurvature}

Là où le sol se bombe en arêtes ou se creuse en vallées, à l'échelle demandée. Compare le relief avec son propre lissage sur Échelle blocs : plus haut que son voisinage, c'est une arête ; plus bas, un creux. Une petite échelle trouve les ravines et les crêtes, une grande les vallées et les éperons. Sensibilité indique à partir de quel léger bombement ou creux on atteint 1. Les arêtes reçoivent la roche et le vent, les creux la terre, l'eau et les congères.

Entrées :

- `height` (hauteur) — Le relief à mesurer.

Sorties :

- `mask` (masque) — 1 sur les arêtes ou dans les creux, selon le mode.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `mode` | choix | `convex` | `convex`, `concave`, `both` | Arêtes, creux, ou les deux. `convex` : là où le sol se bombe : crêtes, arêtes, rebords de falaises. `concave` : là où le sol se creuse : vallées, ravines, pieds de pentes. `both` : 0.5 sur un sol régulier, vers 1 dans les creux et vers 0 sur les arêtes. |
| `scale` | nombre | 32 | 2 à 8192 blocs | La taille des arêtes et des creux recherchés, en blocs. Généralement 4 à 512. |
| `sensitivity` | nombre | 0.5 | 0 à 1 | À partir de quel léger bombement ou creux on atteint 1. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "curvature": { "type": "mask.curvature", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "curvature" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Exposition — `mask.facing` {#facing--maskfacing}

Là où les pentes font face à une direction : 1 sur les pentes tournées vers elle, s'estompant dans un écart d'Étalement degrés, 0 sur un sol plat. Direction est l'endroit vers lequel regardent les pentes (0 l'est, 90 le sud, 180 l'ouest, 270 le nord). Dans l'hémisphère nord, les pentes exposées au nord gardent la neige et la mousse, celles exposées au sud sont sèches et ensoleillées ; les pentes face au vent dominant reçoivent sa pluie. Un sol plus plat que Pente min n'est tourné vers aucune direction.

Entrées :

- `height` (hauteur) — Le relief à mesurer.

Sorties :

- `mask` (masque) — 1 sur les pentes tournées vers Direction.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `direction` | nombre | 270 | -360 à 360 degrés | Vers où regardent les pentes, en degrés (0 l'est, 90 le sud, 270 le nord). |
| `spread` | nombre | 90 | 1 à 180 degrés | L'écart à Direction jusqu'auquel une pente compte encore, en degrés. |
| `min_slope` | nombre | 5 | 0 à 45 degrés | Un sol plus plat que cela n'est tourné vers aucune direction. En degrés. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "facing": { "type": "mask.facing", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "facing" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Ensoleillement — `mask.exposure` {#sunlight--maskexposure}

La quantité de lumière que le sol reçoit d'un soleil placé à une direction et une hauteur données : 1 face à lui, 0 tourné à l'opposé. Azimut est la position du soleil (0 l'est, 90 le sud, 180 l'ouest), Altitude sa hauteur au-dessus de l'horizon. Un sol plat reçoit le sinus de l'élévation. Les pentes ensoleillées s'assèchent et perdent leur neige en premier ; les pentes ombragées gardent la mousse, la glace et les forêts qui aiment le froid.

Entrées :

- `height` (hauteur) — Le relief à mesurer.

Sorties :

- `mask` (masque) — La part de plein soleil.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `azimuth` | nombre | 90 | -360 à 360 degrés | La position du soleil, en degrés (0 l'est, 90 le sud). |
| `elevation` | nombre | 35 | 0 à 90 degrés | La hauteur du soleil au-dessus de l'horizon, en degrés. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "exposure": { "type": "mask.exposure", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "exposure" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Ouverture — `mask.occlusion` {#openness--maskocclusion}

À quel point le sol est ouvert sur le ciel : 1 sur les sommets et les plaines, moins dans les gorges, les ravines et au pied des falaises. Regarde autour de chaque endroit dans Directions directions jusqu'à Rayon blocs, et relève à quelle hauteur monte l'horizon. Les vallées étroites, les crevasses et le pied des parois sont sombres ; c'est dans ce sombre que se maintiennent la mousse, les plantes d'ombre et la vieille neige. Les grands rayons sont calculés à un niveau plus grossier.

Entrées :

- `height` (hauteur) — Le relief à mesurer.

Sorties :

- `mask` (masque) — 1 ouvert sur le ciel, moins là où l'horizon monte.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `radius` | nombre | 64 | 2 à 4096 blocs | La distance autour de chaque endroit sur laquelle l'horizon est recherché, en blocs. Généralement 4 à 512. |
| `directions` | entier | 8 | 4 à 32 | Le nombre de directions examinées. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "occlusion": { "type": "mask.occlusion", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "occlusion" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Neige — `mask.snow` {#snow--masksnow}

Là où la neige tient : au-dessus d'une limite des neiges, plus bas sur les pentes tournées vers le nord et dans les creux où elle s'accumule, jamais sur les pentes trop raides pour la retenir. Ligne est la hauteur au-dessus de laquelle la neige tient en terrain découvert, Douceur la progressivité de son apparition. Biais nord abaisse la limite sur les pentes exposées au nord (le versant à l'ombre), Congères remplit les creux, Morcellement effiloche le bord en plaques. Pente max laisse les falaises à nu. Profondeur, au-dessus de 0, élève aussi la sortie Hauteur de l'épaisseur de la neige.

Entrées :

- `height` (hauteur) — Le relief à mesurer.

Sorties :

- `mask` (masque) — 1 sous la neige.
- `height` (hauteur) — Le relief avec l'épaisseur de neige par-dessus.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `line` | nombre | 180 | -2048 à 4096 blocs | La hauteur au-dessus de laquelle la neige tient en terrain découvert, en blocs. Généralement -64 à 320. Un champ connecté à l'entrée `@line` la pilote lieu par lieu. |
| `softness` | nombre | 20 | 0 à 512 blocs | La progressivité avec laquelle la neige apparaît autour de la limite, en blocs. Généralement 0 à 100. |
| `max_slope` | nombre | 40 | 0 à 90 degrés | Les pentes plus raides que cette valeur restent à nu. En degrés. |
| `north_bias` | nombre | 20 | 0 à 512 blocs | De combien la limite descend sur les pentes exposées au nord, en blocs. Généralement 0 à 100. |
| `drift` | nombre | 0.5 | 0 à 1 | La quantité de neige qui s'accumule dans les creux. |
| `breakup` | nombre | 0.3 | 0 à 1 | À quel point le bord de la neige s'effiloche en plaques. |
| `depth` | nombre | 0 | 0 à 64 blocs | L'épaisseur de la neige sur la sortie Hauteur, en blocs. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "snow" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "snow": { "type": "mask.snow", "inputs": { "height": "relief" } }
  }
}
```

### Humidité du sol — `mask.wetness` {#wetness--maskwetness}

Là où le sol reste humide : là où beaucoup d'eau se rassemble et où c'est plat (avec un masque d'Écoulement), ou dans les creux plats. Avec un masque d'Écoulement issu de l'érosion connecté, c'est l'indice topographique d'humidité : plus il passe d'eau en un lieu et plus il est plat, plus il est humide. Sans lui, ce sont les creux plats d'Échelle blocs qui comptent comme humides. Le sol humide accueille mousse, boue, roseaux, marais et forêt dense.

Entrées :

- `height` (hauteur) — Le relief à mesurer.
- `flow` (masque, facultatif) — La quantité d'eau qui passe en chaque lieu, issue de l'érosion (ce sont les creux qui décident s'il n'est pas connecté).

Sorties :

- `mask` (masque) — 1 là où le sol reste humide.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `scale` | nombre | 32 | 2 à 512 blocs | La taille des creux qui comptent, en blocs (sans Écoulement). Généralement 4 à 256. |
| `sensitivity` | nombre | 0.5 | 0 à 1 | Le peu d'eau ou de creusement qui suffit pour compter comme humide. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "wetness" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "wetness": { "type": "mask.wetness", "inputs": { "height": "relief" } }
  }
}
```

### Distance — `mask.distance` {#distance--maskdistance}

La distance de chaque lieu à un masque : 1 sur le masque, décroissant jusqu'à 0 à Portée blocs de distance, ainsi que la distance elle-même en blocs. Donnez-lui là où se trouve quelque chose — la mer, des rivières, une route, une zone peinte — et obtenez une bande autour : des plages et des roseaux au bord de l'eau, une marge le long d'une falaise, des forêts qui s'éclaircissent en s'éloignant des rivières. Seuil indique où le masque compte comme présent. Calculé sur tout le terrain à la résolution des simulations.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `mask` (masque) — Le masque à traiter.

Sorties :

- `mask` (masque) — 1 sur le masque, 0 à Portée blocs de lui.
- `distance` (hauteur) — La distance au masque, en blocs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `threshold` | nombre | 0.5 | 0 à 1 | Où le masque compte comme présent. |
| `reach` | nombre | 200 | 1 à 65536 blocs | La distance au masque à laquelle la première sortie tombe à 0, en blocs. Généralement 4 à 2000. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "distance": { "type": "mask.distance", "inputs": { "mask": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "distance" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Seuil — `mask.threshold` {#threshold--maskthreshold}

Un masque rendu net : 1 au-dessus de À, 0 en dessous, avec une transition sur Douceur. Transforme un masque doux (ou n'importe quel champ) en masque franc. Douceur à 0 donne un bord dur ; un peu de douceur évite l'effet d'escalier.

Entrées :

- `mask` (masque) — Le masque à traiter.

Sorties :

- `mask` (masque) — 1 au-dessus de À.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `at` | nombre | 0.5 | -4096 à 4096 | La valeur à laquelle le masque passe de 0 à 1. Généralement 0 à 1. |
| `softness` | nombre | 0.05 | 0 à 4096 | La largeur de la transition. Généralement 0 à 0.5. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "threshold" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } },
    "threshold": { "type": "mask.threshold", "inputs": { "mask": "slopes" } }
  }
}
```

### Inverser — `mask.invert` {#invert--maskinvert}

Un masque retourné : 1 là où il valait 0, 0 là où il valait 1. Partout où le masque n'est pas : le terrain doux d'un masque de pente, le terrain découvert d'un masque de forêt, la terre d'un masque de mer.

Entrées :

- `mask` (masque) — Le masque à traiter.

Sorties :

- `mask` (masque) — 1 − le masque.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "invert": { "type": "mask.invert", "inputs": { "mask": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "invert" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Grossir ou réduire — `mask.expand` {#grow-or-shrink--maskexpand}

Un masque agrandi vers l'extérieur de Rayon blocs, ou rétréci vers l'intérieur avec un rayon négatif. Agrandissez un masque de rivière jusqu'à ses berges, une route jusqu'à ses bas-côtés ; rétrécissez un masque de terre pour l'écarter du rivage, une forêt pour l'écarter de sa lisière. Les grands rayons sont calculés à un niveau plus grossier et reviennent lisses.

Entrées :

- `mask` (masque) — Le masque à traiter.

Sorties :

- `mask` (masque) — Le masque agrandi ou rétréci.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `radius` | nombre | 8 | -4096 à 4096 blocs | De combien le masque s'agrandit, en blocs (négatif : il rétrécit). Généralement -128 à 128. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "expand": { "type": "mask.expand", "inputs": { "mask": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "expand" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

## Couleurs {#colours}

### SatMap — `color.satmap` {#satmap--colorsatmap}

Colore le sol comme le font les images satellite des montagnes : selon la hauteur et la pente, plus sombre dans les ravines et là où l'eau coule, des sédiments dans les vallées, à partir d'une palette. Connectez le relief à Hauteur ; connectez aussi les masques Écoulement, Usure et Dépôt d'un nœud Érosion ou Micro-érosion, ainsi qu'Éboulis et Roche d'un Éboulement, pour des couleurs qui suivent ses ravines, ses cônes, ses éboulis et ses parois. La palette donne les couleurs du sol selon la hauteur (terre, herbe, neige) et celles de la roche : les pentes plus raides que Roche dès prennent celles de la roche, avec un bord effiloché par Variation. Les creux et les chemins de l'eau s'assombrissent vers la couleur des ravines, les crêtes s'éclaircissent (Creux, Écoulement), le sol usé laisse voir la roche (Usure), les dépôts prennent la couleur des sédiments (Dépôt), les éboulis une roche brisée plus pâle (Éboulis) et les parois nues celles de la roche (Falaises). Détail assombrit et éclaircit les plus fines rigoles et nervures ; Tons donne à la roche des strates et du grain, et aux couleurs des plaques plus chaudes et plus froides. Auto répartit la palette du point le plus bas au point le plus haut du relief. Personnalisé utilise les dégradés et les couleurs de Custom palette : partez d'une palette qui vous plaît et modifiez-les. Branchez-le sur l'entrée Albédo de la Sortie de carte : les blocs les plus proches des couleurs sont choisis quand Terrain est laissé vide. La sortie Roche est un masque des endroits où la roche apparaît, pour Couches de terrain.

Entrées :

- `height` (hauteur) — Le relief à colorer.
- `flow` (masque, facultatif) — Là où l'eau coule (l'Écoulement d'un nœud Érosion) : assombri vers la couleur des ravines.
- `wear` (masque, facultatif) — Là où le sol a été usé (l'Usure d'un nœud Érosion) : la roche apparaît.
- `deposition` (masque, facultatif) — Là où les sédiments se sont déposés (le Dépôt d'un nœud Érosion) : la couleur des sédiments.
- `scree` (masque, facultatif) — Là où gisent les éboulis (l'Éboulis d'un Éboulement) : de la roche brisée, plus pâle que les parois.
- `cliffs` (masque, facultatif) — Les parois nues (la Roche d'un Éboulement) : les couleurs de la roche, quelle que soit la pente.

Sorties :

- `color` (couleur) — Les couleurs.
- `rock` (masque) — 1 là où les couleurs de la roche apparaissent.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `palette` | choix | `alpine` | `alpine`, `olive`, `ochre`, `desert`, `badlands`, `highlands`, `tundra`, `volcanic`, `stone`, `tropical`, `custom` | Les couleurs, d'après des images satellite de vrais massifs, ou Personnalisé. `alpine` : vallées vertes, prairies olive et brunes, roche grise, neige sur les sommets. `olive` : herbe olive sur les pentes douces, roche grise sur les raides. `ochre` : sol ocre et sec, roche brun foncé dans les ravines et sur les falaises. `desert` : sable pâle sur les replats, roche rouge sur les pentes. `badlands` : bandes de roche rouge, orange et crème selon la hauteur. `highlands` : collines vertes, landes olive, escarpements gris. `tundra` : mousse olive, pierre grise, neige. `volcanic` : basalte noir et cendres, pentes couleur rouille. `stone` : pierre grise nue, plus sombre dans les ravines. `tropical` : sable blanc, verts profonds, roche sombre. `custom` : les dégradés et les couleurs sous Custom palette. |
| `auto` | booléen | true |  | Répartir la palette du point le plus bas au point le plus haut du relief. |
| `low` | nombre | 62 | -4096 à 4096 blocs | La hauteur qui prend les premières couleurs de la palette, quand Auto est désactivé. En blocs. Généralement -64 à 320. |
| `high` | nombre | 300 | -4096 à 4096 blocs | La hauteur qui prend ses dernières couleurs, quand Auto est désactivé. En blocs. Généralement -64 à 320. |
| `shift` | nombre | 0 | -1 à 1 | Déplace toutes les couleurs vers le haut (négatif) ou vers le bas des pentes : neige plus bas, herbe plus haut. |
| `rock_from` | nombre | 32 | 0 à 90 degrés | La pente à partir de laquelle la roche commence à apparaître. En degrés. |
| `rock_to` | nombre | 48 | 0 à 90 degrés | La pente à partir de laquelle seule la roche apparaît. En degrés. |
| `cavity` | nombre | 0.8 | 0 à 2 | À quel point les creux s'assombrissent et les crêtes s'éclaircissent. |
| `cavity_size` | nombre | 10 | 1 à 64 blocs | La taille des creux et des crêtes mesurés. En blocs. |
| `detail` | nombre | 0.6 | 0 à 2 | À quel point les creux et crêtes les plus fins, larges d'un bloc ou deux, s'assombrissent et s'éclaircissent : chaque rigole et chaque nervure. |
| `flow_strength` | nombre | 0.6 | 0 à 1 | La noirceur des chemins de l'eau, d'après l'entrée Écoulement. |
| `wear_strength` | nombre | 0.5 | 0 à 1 | À quel point le sol usé laisse voir la roche, d'après l'entrée Usure. |
| `deposition_strength` | nombre | 0.7 | 0 à 1 | À quel point les dépôts prennent la couleur des sédiments, d'après l'entrée Dépôt. |
| `scree_strength` | nombre | 0.7 | 0 à 1 | À quel point les éboulis prennent leur couleur plus pâle, d'après l'entrée Éboulis. |
| `variation` | nombre | 0.4 | 0 à 1 | À quel point les couleurs et le bord de la roche varient d'un endroit à l'autre. |
| `variation_size` | nombre | 96 | 8 à 1024 blocs | La taille des plaques sur lesquelles les couleurs varient. En blocs. |
| `tones` | nombre | 0.5 | 0 à 1 | Le nombre de tons que prennent la roche et le sol : strates à travers les parois, grain fin, plaques plus chaudes et plus froides. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |
| `ground` | dégradé | `[{"at":0.0,"color":"#4a5a2c"},{"at":0.3,"color":"#66693a"},{"at":0.55,"color":"#7a7158"},{"at":0.74,"color":"#8b8780"},{"at":0.82,"color":"#dfe3e7"},{"at":1.0,"color":"#f4f6f8"}]` |  | Les couleurs du sol selon la hauteur, quand Palette vaut Personnalisé. |
| `rock` | dégradé | `[{"at":0.0,"color":"#5c5850"},{"at":0.5,"color":"#74716a"},{"at":0.8,"color":"#8a8883"},{"at":1.0,"color":"#b4b7bb"}]` |  | Les couleurs de la roche selon la hauteur, quand Palette vaut Personnalisé. |
| `sediment` | couleur | `#8b8170` |  | La couleur des dépôts, quand Palette vaut Personnalisé. |
| `gully` | couleur | `#36332e` |  | La couleur vers laquelle s'assombrissent les creux et les chemins de l'eau, quand Palette vaut Personnalisé. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "albedo": "satmap", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "satmap": { "type": "color.satmap", "inputs": { "height": "relief" } }
  }
}
```

### Rampe de couleurs — `color.ramp` {#colour-ramp--colorramp}

Colore le sol selon sa hauteur, d'une couleur à Bas à une autre à Haut. La coloration la plus simple : une couleur pour le terrain bas et une pour le terrain haut, fondues entre les deux. Branchez-le sur l'entrée Albédo de la Sortie de carte, ou mélangez-en plusieurs à travers des masques.

Entrées :

- `height` (hauteur) — Le relief à colorer.

Sorties :

- `color` (couleur) — Les couleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `low` | nombre | 60 | -2048 à 4096 blocs | La hauteur qui prend la couleur basse. En blocs. Généralement -64 à 320. |
| `high` | nombre | 250 | -2048 à 4096 blocs | La hauteur qui prend la couleur haute. En blocs. Généralement -64 à 320. |
| `color_low` | couleur | `#5c7a3a` |  | La couleur du terrain bas. |
| `color_high` | couleur | `#e8e8ea` |  | La couleur du terrain haut. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "albedo": "ramp", "height": "relief" } },
    "ramp": { "type": "color.ramp", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Dégradé — `color.gradient` {#gradient--colorgradient}

Des couleurs tirées d'une valeur — une hauteur, un masque — rapportée de Bas à Haut sur un dégradé : un dégradé tiré de la nature, ou l'un des vôtres. L'entrée, de Bas à Haut, choisit une couleur le long du dégradé (Auto prend les valeurs les plus basse et la plus haute de l'entrée elle-même). Les préréglages donnent des dégradés tirés de la nature ; Personnalisé utilise les arrêts de Dégradé. Donnez-lui une hauteur pour des bandes d'altitude, un masque de pente pour de la roche sur les terrains raides, un bruit de strates pour des badlands. Variation fait légèrement varier les couleurs pour que les grandes surfaces ne paraissent pas plates.

Entrées :

- `in` (hauteur) — La valeur qui choisit la couleur : une hauteur ou un masque.

Sorties :

- `color` (couleur) — Les couleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `preset` | choix | `alpine` | `custom`, `alpine`, `desert`, `tropical`, `tundra`, `volcanic`, `badlands` | Un dégradé tiré de la nature, ou Personnalisé. `custom` : les arrêts de Dégradé. `alpine` : prairie, forêt, roche brune et grise, neige. `desert` : du sable pâle à la roche rouge. `tropical` : sable blanc, verts de jungle, roche sombre. `tundra` : mousse olive, pierre grise, neige. `volcanic` : cendres noires et basalte, pentes couleur rouille. `badlands` : bandes de roche rouge, orange et crème. |
| `gradient` | dégradé | `[{"at":0.0,"color":"#3d5a2a"},{"at":0.5,"color":"#7d7259"},{"at":1.0,"color":"#f2f5f7"}]` |  | Les arrêts, quand Préréglage vaut Personnalisé. |
| `low` | nombre | 62 | -4096 à 4096 blocs | La valeur qui prend la première couleur du dégradé. En blocs. Généralement -64 à 320. |
| `high` | nombre | 300 | -4096 à 4096 blocs | La valeur qui prend sa dernière couleur. En blocs. Généralement -64 à 320. |
| `auto` | booléen | false |  | Prendre les valeurs la plus basse et la plus haute de l'entrée elle-même comme Bas et Haut. |
| `reverse` | booléen | false |  | Parcourir le dégradé dans l'autre sens. |
| `variation` | nombre | 0.05 | 0 à 1 | À quel point les couleurs varient. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "gradient": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "gradient", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Couleur unie — `color.solid` {#solid-colour--colorsolid}

Une seule couleur partout. Une couleur à mélanger à travers un masque : blanc neige là où le masque de neige l'indique, roche grise sur les falaises.

Sorties :

- `color` (couleur) — Les couleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `color` | couleur | `#7f7f7f` |  | La couleur. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "albedo": "solid", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "solid": { "type": "color.solid" }
  }
}
```

### Mélanger les couleurs — `color.mix@2` {#mix-colours--colormix2}

Des colorations combinées à travers des masques : B posée sur A, C sur les deux, et ainsi de suite, chacune là où son masque vaut 1, selon un mode. Le moyen de mettre la couleur de la roche sur les falaises (un masque de pente), puis la neige sur les sommets (un masque de neige), puis le sable sur les plages, en un seul nœud : connectez les colorations à A, B et aux suivantes, une nouvelle entrée vide apparaissant dès que la dernière est connectée, et à chaque entrée après A son masque. Chacune prend le Mode du nœud, sauf si elle a le sien ; Force atténue toutes les entrées après A.
- `in.<name>` (couleur, facultatif) — Les couleurs mélangées, dans l'ordre des lettres.
- `mask.<name>` (masque, facultatif) — Là où l'entrée de même lettre est mélangée (partout si non connecté).

Sorties :

- `color` (couleur) — Les couleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `mode` | choix | `mix` | `mix`, `multiply`, `screen`, `overlay` | Comment chaque entrée se combine avec celles au-dessus d'elle, sauf si elle a son propre mode. `mix` : B sur A à travers le masque. `multiply` : A assombrie par B : ombres, sol mouillé. `screen` : A éclaircie par B : poussière, givre. `overlay` : B renforce le contraste de A : teinter en gardant le détail. |
| `strength` | nombre | 1 | 0 à 1 | La part prise de chaque entrée après A : 0 laisse A. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "colours": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "mix": { "type": "color.mix@2", "inputs": { "in.1": "colours", "in.2": "colours", "mask.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "albedo": "mix", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Ajuster les couleurs — `color.adjust` {#adjust-colours--coloradjust}

Des couleurs décalées en teinte, rendues plus ou moins vives, plus claires ou plus sombres, avec plus ou moins de contraste. Teinte fait tourner chaque couleur sur le cercle chromatique ; Saturation à 0 donne des gris, à 2 double la vivacité ; Luminosité et Contraste comme dans un logiciel de retouche photo.

Entrées :

- `color` (couleur) — Les couleurs à ajuster.

Sorties :

- `color` (couleur) — Les couleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `hue` | nombre | 0 | -180 à 180 degrés | De combien chaque couleur tourne sur le cercle chromatique. En degrés. |
| `saturation` | nombre | 1 | 0 à 3 | La vivacité : 0 gris, 1 inchangé. |
| `brightness` | nombre | 1 | 0 à 3 | La clarté : 1 inchangé. |
| `contrast` | nombre | 1 | 0 à 3 | À quel point les couleurs s'écartent du gris moyen : 1 inchangé. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "adjust": { "type": "color.adjust", "inputs": { "color": "colours" } },
    "colours": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "adjust", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Couches de terrain — `terrain.layers@2` {#terrain-layers--terrainlayers2}

Le terrain (matériau des blocs) de chaque lieu, à partir de masques : un terrain de base, et des couches posées par-dessus là où leurs masques l'indiquent, autant qu'il en faut. Base est le terrain partout (ou Dessous, s'il est connecté) ; chaque couche pose son terrain là où son masque dépasse Seuil, les couches suivantes par-dessus les précédentes (roche sur les pentes, puis gravier sur les éboulis, puis sable sur les plages, puis neige). Connectez un masque à la dernière Couche, vide, et une nouvelle apparaît ; choisissez le terrain de chaque couche dans les réglages du nœud. Tramage effiloche les bords pour que les terrains se mélangent bloc par bloc. Les terrains sont nommés comme dans la liste des terrains du monde (Grass, Rock, Gravel, Sand, Snow…). Branchez-le sur l'entrée Terrain de la Sortie de carte.

Entrées :

- `under` (terrain, facultatif) — Les terrains là où aucune couche n'est posée (ceux de la carte elle-même, via une entrée Carte). Laissé vide : Base partout.
- `layer.<name>` (masque, facultatif) — Là où se trouve le terrain de cette couche, dans l'ordre des numéros.

Sorties :

- `terrain` (terrain) — Le terrain de chaque lieu.
- `color` (couleur) — La couleur de chaque terrain, pour les aperçus.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `base` | texte | `Grass` |  | Le terrain partout où aucune couche ne recouvre. |
| `threshold` | nombre | 0.5 | 0 à 1 | Le niveau où le masque d'une couche pose son terrain. |
| `dither` | nombre | 0.3 | 0 à 1 | À quel point les bords s'effilochent, bloc par bloc. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "layers": { "type": "terrain.layers@2", "inputs": { "layer.1": "slopes", "layer.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "terrain": "layers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Choisir un terrain — `terrain.select` {#select-terrain--terrainselect}

Un masque des endroits où se trouve un terrain : 1 là où le terrain est celui nommé. Extrait un terrain d'une carte de terrains (issue de Couches de terrain, ou celle de la carte elle-même via une entrée Carte), pour ne mettre des plantes que sur l'herbe, pour surélever la neige là où il y a de la neige.

Entrées :

- `terrain` (terrain) — Les terrains.

Sorties :

- `mask` (masque) — 1 là où le terrain est Nom.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `name` | texte | `Grass` |  | Le terrain choisi, par son nom. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "select" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "select": { "type": "terrain.select", "inputs": { "terrain": "terrains" } },
    "terrains": { "type": "terrain.layers" }
  }
}
```

### Auto colour (1.2) — `legacy.auto_color` {#auto-colour-12--legacyauto_color}

Des couleurs naturelles tirées du seul relief : vallées, prairies, roche sur les pentes raides, neige sur les sommets. Palette donne les couleurs du pays ; Limite des neiges l'altitude où commence la neige, en blocs ; Rock slope la pente où la roche apparaît, en degrés.

Une simulation : elle travaille sur tout le terrain à la résolution des simulations.

Entrées :

- `height` (hauteur) — Le relief à colorer.

Sorties :

- `colour` (couleur) — Ses couleurs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `palette` | choix | `temperate` | `temperate`, `alpine`, `desert`, `arctic`, `volcanic`, `tropical`, `lunar`, `martian` | Les couleurs du pays. `temperate` : prairies, forêts, roche grise, neige. `alpine` : alpages, éboulis, neige. `desert` : sable et roche rouge. `arctic` : toundra, glace, neige. `volcanic` : cendres et basalte. `tropical` : jungle et roche sombre. `lunar` : les gris de la lune. `martian` : poussière et roche couleur rouille. |
| `snow_line` | nombre | 200 | -64 à 4096 blocs | L'altitude où commence la neige. En blocs. |
| `rock_slope` | nombre | 38 | 0 à 90 degrés | La pente où la roche apparaît. En degrés. |
| `seed` | entier | 1 | 0 à 4294967295 | Une autre graine fait varier les couleurs. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "auto_color": { "type": "legacy.auto_color", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "auto_color", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Combiner {#combine}

### Combiner — `combine.layers` {#combine--combinelayers}

Combine un nombre quelconque de reliefs ou de masques en un seul selon un mode, chaque entrée à travers son propre masque. Connectez les reliefs à In 1, In 2 et aux suivantes : une nouvelle entrée vide apparaît dès que la dernière est connectée. In 1 est la base ; chaque entrée suivante se combine selon le mode avec ce qui est au-dessus d'elle, autant que l'indiquent son masque (partout si son masque n'est pas connecté) et Force. Un masque Constante donne à une entrée son propre poids. Max place les reliefs côte à côte, Ajouter les élève sur une plaine, Mélange avec des masques insère un paysage dans un autre.
- `in.<name>` (hauteur, facultatif) — Un relief ou un masque combiné, dans l'ordre des numéros.
- `mask.<name>` (masque, facultatif) — Où l'entrée de même numéro est combinée, et dans quelle mesure (partout si non connecté).

Sorties :

- `height` (hauteur) — Les entrées combinées.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `mode` | choix | `max` | `blend`, `add`, `subtract`, `max`, `min`, `multiply`, `average`, `difference`, `screen`, `overlay`, `power` | Comment chaque entrée se combine avec celles qui la précèdent. `blend` : chaque entrée posée sur les précédentes, à travers son masque : là où le masque vaut 1, l'entrée. `add` : chaque entrée élevée au-dessus des précédentes. `subtract` : chaque entrée creusée dans les précédentes. `max` : la plus haute des entrées : des reliefs côte à côte. `min` : la plus basse des entrées : un relief rogné par les autres. `multiply` : les entrées multipliées : des masques qui se découpent les uns les autres. `average` : la moyenne des entrées, chacune pondérée par son masque. `difference` : l'écart entre chaque entrée et les précédentes. `screen` : 1 − (1 − A)(1 − B), pour les masques : l'un quelconque d'entre eux. `overlay` : pour les masques : chaque entrée renforce le contraste des précédentes. `power` : pour les masques : les précédentes élevées à la puissance de chaque entrée, ce qui les assombrit là où elle est haute. |
| `strength` | nombre | 1 | 0 à 1 | La part prise de chaque entrée après la première : 0 laisse In 1. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "layers": { "type": "combine.layers", "inputs": { "in.1": "relief", "in.2": "relief", "mask.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "layers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Mélange — `combine.blend@2` {#blend--combineblend2}

Combine des reliefs, A, B, C et les suivants, selon un mode, chacun à travers son propre masque s'il en a un. Connectez les reliefs à A, B et aux suivantes : une nouvelle entrée vide apparaît dès que la dernière est connectée. A est la base ; chaque entrée suivante se combine avec ce qui est au-dessus d'elle selon son mode (le Mode du nœud, sauf si l'entrée a le sien), autant que l'indiquent son masque (partout si non connecté) et Force. Ajouter élève des montagnes sur une plaine, Max place des reliefs côte à côte, Remplacer avec un masque insère un paysage dans un autre.
- `in.<name>` (hauteur, facultatif) — Un relief combiné, dans l'ordre des lettres.
- `mask.<name>` (masque, facultatif) — Où l'entrée de même lettre est combinée, et dans quelle mesure (partout si non connecté).

Sorties :

- `height` (hauteur) — Les entrées combinées.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `mode` | choix | `add` | `add`, `subtract`, `multiply`, `max`, `min`, `average`, `difference`, `screen`, `overlay`, `replace` | Comment chaque entrée se combine avec celles au-dessus d'elle, sauf si elle a son propre mode. `add` : A + B : B élevé au-dessus de A. `subtract` : A − B : B creusé dans A. `multiply` : A × B : avec un masque, A là où le masque vaut 1 et 0 là où il vaut 0. `max` : le plus haut de A et B : deux reliefs côte à côte. `min` : le plus bas de A et B : un relief rogné par un autre. `average` : à mi-chemin entre A et B. `difference` : l'écart entre A et B. `screen` : 1 − (1 − A)(1 − B), pour les masques : l'un ou l'autre. `overlay` : pour les masques : B renforce le contraste de A. `replace` : B : avec un masque, B là où le masque vaut 1 et A ailleurs. |
| `strength` | nombre | 1 | 0 à 1 | La part prise de chaque entrée après A : 0 laisse A. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "blend": { "type": "combine.blend@2", "inputs": { "in.1": "relief", "in.2": "relief", "mask.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "blend" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

## Géométrie {#geometry}

### Disperser — `points.scatter` {#scatter--pointsscatter}

Des points répartis sur le terrain, aussi nombreux que le demande un masque de densité, jamais plus proches qu'un espacement donné. Au plus un point dans chaque carré d'Espacement blocs de côté, à un endroit qui lui est propre à l'intérieur : conservé là où un tirage aléatoire tombe sous la densité locale. Arbres, rochers, ruines ou endroits où des villages peuvent naître : donnez-lui le masque des endroits où ils peuvent se trouver, et le relief pour la hauteur des points.

Il produit de la géométrie sur tout le terrain d'un coup, en lisant les reliefs et les masques à la résolution des simulations.

Entrées :

- `density` (masque, facultatif) — La probabilité d'un point en chaque lieu, de 0 à 1. Laissé vide : 1 partout.
- `height` (hauteur, facultatif) — Le relief sur lequel reposent les points : leur hauteur. Laissé vide : le niveau de la mer.

Sorties :

- `points` (points) — Les points, chacun posé sur le relief, tourné au hasard.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `spacing` | nombre | 64 | 2 à 16384 blocs | La taille des carrés dans lesquels les points sont tirés : deux points ne sont jamais beaucoup plus proches que sa moitié. En blocs. Généralement 4 à 1024. |
| `jitter` | nombre | 0.8 | 0 à 1 | À quel point un point s'écarte dans son carré : 0 les aligne sur une grille. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "scatter": { "type": "points.scatter" }
  }
}
```

### Points to mask — `points.mask` {#points-to-mask--pointsmask}

Un masque de disques autour de points : 1 à moins de Rayon de l'un d'eux, décroissant jusqu'à 0 sur Douceur. Là où se trouvent des points, sous forme de masque : tenir la forêt à l'écart des emplacements d'un village, élever un tertre sous chaque ruine, peindre le sol autour de chaque arbre.

Entrées :

- `points` (points) — Les points.

Sorties :

- `mask` (masque) — 1 près des points.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `radius` | nombre | 8 | 0 à 4096 blocs | La distance autour de chaque point sur laquelle le masque vaut 1, en blocs (multipliée par l'échelle du point). Généralement 0 à 128. |
| `softness` | nombre | 4 | 0 à 4096 blocs | La distance au-delà de Rayon sur laquelle il décroît jusqu'à 0, en blocs. Généralement 0 à 64. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "mask": { "type": "points.mask", "inputs": { "points": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "mask" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Village site — `village.site` {#village-site--villagesite}

L'emplacement des places d'un village : sur les terres plates et sèches de la zone, une par quartier. La première étape d'un village. Les places se trouvent là où le terrain est le plus plat et le plus sec près du milieu de la zone, autant que le demande Flat ground ; un village de plus de quarante maisons reçoit davantage de quartiers, chacun autour de sa propre place. Maisons, Densité et Étalement fixent jusqu'où s'étend le village, ce que les routes suivent.

Il produit de la géométrie sur tout le terrain d'un coup, en lisant les reliefs et les masques à la résolution des simulations.

Entrées :

- `height` (hauteur, facultatif) — Le relief sur lequel se trouve le village. Laissé vide : le niveau de la mer.
- `area` (masque, facultatif) — Là où le village peut aller : au-dessus d'une moitié. Au plus 4096 × 4096 blocs. Laissé vide : tout le terrain.

Sorties :

- `squares` (points) — Les places, les premiers éléments du village.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `houses` | entier | 18 | 3 à 120 | Le nombre de maisons (sans compter puits, étals, moulins et tours) : le village s'étend aussi loin qu'il le faut pour les contenir. |
| `density` | nombre | 0.6 | 0.2 à 1 | D'aéré (0.2) à serré (1) : à quel point les parcelles se suivent de près le long des routes. |
| `spread` | nombre | 0.5 | 0 à 1 | D'un hameau compact (0) à un village étiré le long de ses routes (1). |
| `flat` | nombre | 0.7 | 0 à 1 | À quel point les places préfèrent un terrain plat au milieu de la zone. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "site": { "type": "village.site" }
  }
}
```

### Village roads — `village.roads` {#village-roads--villageroads}

Les routes d'un village : des routes principales qui suivent le terrain entre ses places et vers l'extérieur, et des routes secondaires qui en partent. Les routes principales trouvent leur chemin entre les places et vers le bord de la zone, en choisissant les pentes douces et les terres sèches ; les routes secondaires s'en détachent toutes les quelques dizaines de blocs, plus longues à mesure qu'Étalement augmente. Type désigne les blocs dans lesquels elles sont posées quand la carte est appliquée ; Largeur la largeur des routes principales (0 : celle du pack).

Il produit de la géométrie sur tout le terrain d'un coup, en lisant les reliefs et les masques à la résolution des simulations.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Entrées :

- `height` (hauteur, facultatif) — Le relief sur lequel se trouve le village. Laissé vide : le niveau de la mer.
- `area` (masque, facultatif) — Là où le village peut aller : au-dessus d'une moitié. Au plus 4096 × 4096 blocs. Laissé vide : tout le terrain.
- `squares` (points) — Les places, issues de Village site.

Sorties :

- `roads` (splines) — Les routes : principales, secondaires, et les places.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `pack` | texte | `` |  | Le dossier du pack de village : ses schematics par type (house/, church/, farm/…) et son village.json. |
| `road` | choix | `theme` | `theme`, `dirt`, `premium`, `stone`, `planks` | Les blocs dans lesquels les routes sont posées. `theme` : les blocs que le village.json du pack donne à ses routes. `dirt` : chemin de terre et un peu de terre stérile. `premium` : chemin de terre et gravier, terre stérile sur les bords. `stone` : pierre taillée, andésite et briques de pierre, dalles là où elles montent. `planks` : planches de sapin et de chêne. |
| `spread` | nombre | 0.5 | 0 à 1 | D'un hameau compact (0) à un village étiré le long de ses routes (1). |
| `width` | entier | 0 | 0 à 9 | La largeur des routes principales en blocs ; 0 garde celle du pack. |
| `theme` | texte | `` |  | Quel thème du pack, s'il en a plusieurs : le premier si laissé vide. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "roads": "roads" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "roads": { "type": "village.roads", "inputs": { "squares": "places" } }
  }
}
```

### Village walls — `village.walls` {#village-walls--villagewalls}

Ce qui fait le tour d'un village, trois blocs à l'intérieur de sa zone : une barrière, une haie, un muret ou des remparts avec des tours, une porte là où passe une route principale. Le tracé de l'enceinte suit le contour de la zone ; les routes secondaires s'arrêtent avant, les routes principales passent par ses portes (la sortie Routes donne les routes ainsi coupées). Avec Enceinte désactivé, il ne trace aucune enceinte et laisse passer les routes telles quelles.

Il produit de la géométrie sur tout le terrain d'un coup, en lisant les reliefs et les masques à la résolution des simulations.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Entrées :

- `height` (hauteur, facultatif) — Le relief sur lequel se trouve le village. Laissé vide : le niveau de la mer.
- `area` (masque, facultatif) — Là où le village peut aller : au-dessus d'une moitié. Au plus 4096 × 4096 blocs. Laissé vide : tout le terrain.
- `roads` (splines) — Les routes, issues de Village roads (ou de Village walls).
- `squares` (points, facultatif) — Les places, issues de Village site : l'enceinte fait le tour de l'étendue du village autour d'elles. Laissé vide : le tour de toute la zone.
- `buildings` (instances, facultatif) — Les bâtiments, issus de Village buildings : l'enceinte en fait le tour, à huit blocs de distance.
- `fields` (emprises, facultatif) — Les champs, gardés eux aussi à l'intérieur de l'enceinte.

Sorties :

- `walls` (splines) — Le tracé de l'enceinte, fermé.
- `towers` (points) — Ses angles, ses tours et ses portes.
- `roads` (splines) — Les routes, les secondaires coupées à l'enceinte, et les tracés de l'enceinte : ce que prend l'entrée Routes de la Sortie de carte.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `on` | booléen | true |  | Si le village a une enceinte. |
| `style` | choix | `wooden-fence` | `wooden-fence`, `spruce-fence`, `post-and-rail`, `hedge`, `flowering-hedge`, `low-stone-wall`, `dry-stone-wall`, `stone-and-fence`, `palisade`, `ramparts` | Ce qui en fait le tour. `wooden-fence` : une barrière en chêne, un poteau de chêne de temps en temps, certains avec une lanterne. `spruce-fence` : une barrière en sapin sur des poteaux de sapin. `post-and-rail` : des lisses de bouleau entre des poteaux écorcés. `hedge` : une haie de feuilles de chêne haute de deux blocs, une arche au-dessus de ses portes. `flowering-hedge` : une haie d'azalée, fleurie par endroits. `low-stone-wall` : un muret de pierre taillée haut d'un bloc, moussu par endroits. `dry-stone-wall` : des pierres empilées sur un ou deux de haut. `stone-and-fence` : une assise de pierre taillée surmontée d'une barrière. `palisade` : des bûches de sapin de trois ou quatre de haut, une poutre au-dessus de ses portes. `ramparts` : les remparts du thème : créneaux, tours aux angles et le long des murs. |
| `pack` | texte | `` |  | Le dossier du pack de village : ses schematics par type (house/, church/, farm/…) et son village.json. |
| `theme` | texte | `` |  | Quel thème du pack, s'il en a plusieurs : le premier si laissé vide. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } },
    "walls": { "type": "village.walls", "inputs": { "roads": "streets" } }
  }
}
```

### Village plots — `village.plots` {#village-plots--villageplots}

Des parcelles des deux côtés des routes d'un village, chacune de la taille du bâtiment qu'elle souhaite, avec sa porte sur la route. Une parcelle tous les 9 à 15 blocs le long de chaque route, moins quand Densité baisse ; les plus proches des places d'abord. Leurs tailles penchent vers le petit ou le grand selon Small ↔ large, et sont un peu plus grandes loin des places.

Il produit de la géométrie sur tout le terrain d'un coup, en lisant les reliefs et les masques à la résolution des simulations.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Entrées :

- `squares` (points) — Les places, issues de Village site.
- `roads` (splines) — Les routes, issues de Village roads (ou de Village walls).

Sorties :

- `plots` (emprises) — Les parcelles : pour chacune sa porte, son orientation, sa classe de taille.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `density` | nombre | 0.6 | 0.2 à 1 | D'aéré (0.2) à serré (1) : à quel point les parcelles se suivent de près le long des routes. |
| `size_bias` | nombre | 0 | -1 à 1 | Des petites maisons (−1) aux grandes maisons et aux manoirs (+1). |
| `pack` | texte | `` |  | Le dossier du pack de village : ses schematics par type (house/, church/, farm/…) et son village.json. |
| `theme` | texte | `` |  | Quel thème du pack, s'il en a plusieurs : le premier si laissé vide. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "plots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

### Village buildings — `village.buildings` {#village-buildings--villagebuildings}

Un bâtiment du pack sur chaque parcelle qui a la place, sa porte sur la route : des maisons, l'église près de la place, des fermes avec leurs champs vers le bord. Chaque parcelle tire un type selon les parts et les règles du pack (l'église et les puits près de la place, les forges et les tavernes près du marché, les fermes et les tours vers le bord, les manoirs sur les hauteurs), puis une schematic de la taille que souhaite la parcelle, tournée face à la route ; une plus petite quand la place manque. Les fermes gardent un champ derrière elles, aussi souvent que le demande Champs. Il s'arrête à Maisons maisons.

Il produit de la géométrie sur tout le terrain d'un coup, en lisant les reliefs et les masques à la résolution des simulations.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Entrées :

- `height` (hauteur, facultatif) — Le relief sur lequel se trouve le village. Laissé vide : le niveau de la mer.
- `area` (masque, facultatif) — Là où le village peut aller : au-dessus d'une moitié. Au plus 4096 × 4096 blocs. Laissé vide : tout le terrain.
- `squares` (points) — Les places, issues de Village site.
- `roads` (splines) — Les routes, issues de Village roads (ou de Village walls).
- `walls` (splines, facultatif) — Le tracé de l'enceinte, issu de Village walls : laissé dégagé.
- `plots` (emprises) — Les parcelles, issues de Village plots.

Sorties :

- `buildings` (instances) — Les bâtiments : les schematics du pack placées et tournées.
- `fields` (emprises) — Les champs des fermes, chacun avec sa culture.
- `roads` (splines) — Les routes, les secondaires coupées après leur dernier bâtiment (aucune porte ne donne sur le reste).

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `pack` | texte | `` |  | Le dossier du pack de village : ses schematics par type (house/, church/, farm/…) et son village.json. |
| `houses` | entier | 18 | 3 à 120 | Le nombre de maisons (sans compter puits, étals, moulins et tours) : le village s'étend aussi loin qu'il le faut pour les contenir. |
| `size_bias` | nombre | 0 | -1 à 1 | Des petites maisons (−1) aux grandes maisons et aux manoirs (+1). |
| `fields` | nombre | 1 | 0 à 1 | La part des fermes qui gardent un champ. |
| `mill` | choix | `auto` | `auto`, `wind`, `water`, `none` | Le moulin du village. `auto` : un moulin à eau quand l'eau est proche et que le pack en a un, sinon un moulin à vent. `wind` : un moulin à vent, vers le bord. `water` : un moulin à eau au bord de l'eau. `none` : pas de moulin. |
| `max_slope` | entier | 10 | 1 à 32 | La dénivelée maximale du terrain d'une parcelle d'un bout à l'autre, en blocs. |
| `margin` | entier | 1 | 0 à 8 | Le nombre minimal de blocs laissés libres autour de chaque bâtiment. |
| `theme` | texte | `` |  | Quel thème du pack, s'il en a plusieurs : le premier si laissé vide. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "buildings": { "type": "village.buildings", "inputs": { "plots": "lots", "roads": "streets", "squares": "places" } },
    "lots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "structures": "buildings" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

### Village props — `village.props` {#village-props--villageprops}

Le mobilier d'un village : des étals de marché autour de la place, des lampadaires et des bancs le long des routes, du foin et des charrettes près des fermes, des barrières autour des champs. Le mobilier du pack lui-même (ses dossiers props/ et market/) quand il en a, celui, simple, de Massif sinon ; Props fixe la quantité, les étals du marché restant quoi qu'il indique. Everything rassemble les bâtiments et le mobilier, pour la carte.

Il produit de la géométrie sur tout le terrain d'un coup, en lisant les reliefs et les masques à la résolution des simulations.

Il lit les fichiers que nomment ses réglages, et les suit quand ils changent.

Entrées :

- `height` (hauteur, facultatif) — Le relief sur lequel se trouve le village. Laissé vide : le niveau de la mer.
- `area` (masque, facultatif) — Là où le village peut aller : au-dessus d'une moitié. Au plus 4096 × 4096 blocs. Laissé vide : tout le terrain.
- `squares` (points) — Les places, issues de Village site.
- `roads` (splines) — Les routes, issues de Village roads (ou de Village walls).
- `walls` (splines, facultatif) — Le tracé de l'enceinte, issu de Village walls : laissé dégagé.
- `buildings` (instances) — Les bâtiments, issus de Village buildings.
- `fields` (emprises, facultatif) — Les champs, issus de Village buildings.

Sorties :

- `props` (instances) — Le mobilier.
- `all` (instances) — Les bâtiments, le mobilier et les champs : ce que prend l'entrée Structures de la Sortie de carte.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `pack` | texte | `` |  | Le dossier du pack de village : ses schematics par type (house/, church/, farm/…) et son village.json. |
| `props` | nombre | 0.5 | 0 à 1 | La quantité de mobilier : aucun (0) à beaucoup (1). |
| `theme` | texte | `` |  | Quel thème du pack, s'il en a plusieurs : le premier si laissé vide. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "houses": { "type": "village.buildings", "inputs": { "height": "relief", "plots": "lots", "roads": "streets", "squares": "places" } },
    "lots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "structures": "props" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "props": { "type": "village.props", "inputs": { "buildings": "houses", "roads": "streets", "squares": "places" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

### Village ground — `village.ground` {#village-ground--villageground}

Le relief nivelé sous les bâtiments et les champs d'un village, et un masque de ce qu'occupe le village. Le sol de chaque bâtiment est creusé ou rehaussé jusqu'à son plancher, puis rejoint le terrain en pente sur quatre blocs ; celui de chaque champ jusqu'à son propre niveau. Le masque vaut 1 sous les bâtiments, les champs et les routes : servez-vous-en pour tenir la forêt et les filons de minerai à l'écart du village.

Entrées :

- `height` (hauteur, facultatif) — Le relief. Laissé vide : le niveau de la mer.
- `buildings` (instances) — Les bâtiments (et le mobilier), issus du village.
- `fields` (emprises, facultatif) — Les champs.
- `roads` (splines, facultatif) — Les routes.

Sorties :

- `height` (hauteur) — Le relief nivelé sous le village.
- `mask` (masque) — 1 là où se trouve le village.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "ground": { "type": "village.ground", "inputs": { "buildings": "houses" } },
    "houses": { "type": "village.buildings", "inputs": { "height": "relief", "plots": "lots", "roads": "streets", "squares": "places" } },
    "lots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "ground" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

## Volumes {#volumes}

### Relief to volume — `volume.from_height` {#relief-to-volume--volumefrom_height}

Le sol d'un relief sous forme de volume : de la matière sous ses hauteurs, de l'air au-dessus. Le point de départ des volumes : on y creuse des grottes, on y ajoute des arches et des surplombs, et Volume to relief en relit le dessus. Sa valeur est la hauteur au-dessus du sol en blocs, négative en dessous.

Entrées :

- `height` (hauteur) — Le relief.

Sorties :

- `volume` (densité) — Négatif sous le sol, la hauteur au-dessus ailleurs.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "from_height": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "from_height" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Sphere — `volume.sphere` {#sphere--volumesphere}

Une boule, ou une autour de chaque point : une salle à creuser, un rocher à ajouter. Une boule de Rayon blocs en un lieu du terrain et à une hauteur ; si des points sont donnés, une sur chacun à la place (son rayon multiplié par l'échelle du point, Profondeur blocs sous lui) : des cavités là où Disperser les a placées. Sa valeur est la distance à sa surface, négative à l'intérieur.

Entrées :

- `points` (points, facultatif) — Là où sont les boules. Laissé vide : une seule boule, à l'endroit fixé par les réglages.

Sorties :

- `volume` (densité) — Négatif à l'intérieur des boules.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `x` | nombre | 0.5 | -1 à 2 fraction du côté du terrain | Sa position d'ouest en est sur le terrain. En fraction du côté du terrain. Généralement 0 à 1. |
| `z` | nombre | 0.5 | -1 à 2 fraction du côté du terrain | Sa position du nord au sud sur le terrain. En fraction du côté du terrain. Généralement 0 à 1. |
| `y` | nombre | 20 | -2048 à 4096 blocs | La hauteur de son centre, en blocs. Généralement -64 à 320. |
| `radius` | nombre | 16 | 0 à 4096 blocs | En blocs. Généralement 0 à 128. |
| `squash` | nombre | 1 | 0.1 à 4 | Sa hauteur par rapport à sa largeur : en dessous de 1, une salle aplatie. |
| `depth` | nombre | 0 | 0 à 4096 blocs | Si des points sont donnés, la profondeur sous eux des centres des boules. En blocs. Généralement 0 à 256. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "sphere" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sphere": { "type": "volume.sphere" }
  }
}
```

### Box — `volume.box` {#box--volumebox}

Une boîte aux arêtes arrondies : une pièce, une galerie, un bloc de roche. Une boîte de Largeur × Hauteur × Longueur blocs en un lieu du terrain et à une hauteur, tournée autour de la verticale et arrondie sur ses arêtes. Sa valeur est la distance à sa surface, négative à l'intérieur.

Sorties :

- `volume` (densité) — Négatif à l'intérieur de la boîte.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `x` | nombre | 0.5 | -1 à 2 fraction du côté du terrain | La position de son centre d'ouest en est sur le terrain. En fraction du côté du terrain. Généralement 0 à 1. |
| `z` | nombre | 0.5 | -1 à 2 fraction du côté du terrain | La position de son centre du nord au sud sur le terrain. En fraction du côté du terrain. Généralement 0 à 1. |
| `y` | nombre | 20 | -2048 à 4096 blocs | La hauteur de son centre, en blocs. Généralement -64 à 320. |
| `width` | nombre | 32 | 0 à 4096 blocs | D'ouest en est, en blocs. Généralement 0 à 256. |
| `height` | nombre | 16 | 0 à 4096 blocs | De bas en haut, en blocs. Généralement 0 à 256. |
| `length` | nombre | 32 | 0 à 4096 blocs | Du nord au sud, en blocs. Généralement 0 à 256. |
| `turn` | nombre | 0 | -180 à 180 degrés | La rotation autour de la verticale. En degrés. |
| `rounding` | nombre | 2 | 0 à 4096 blocs | Le rayon de ses arêtes arrondies. En blocs. Généralement 0 à 32. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "box": { "type": "volume.box" },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "box" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Tube — `volume.tube` {#tube--volumetube}

Un tunnel le long de lignes : une grotte qui suit un tracé dessiné, un tunnel de lave, une mine. Un tunnel rond de Rayon blocs le long de chaque ligne (sa largeur, quand Rayon vaut 0), Profondeur blocs sous les points de la ligne, plus large ou plus étroit sur sa longueur selon Variation. Dessinez le tracé, ou donnez les splines d'une rivière ou d'une route sous lesquelles creuser. Sa valeur est la distance à la paroi du tunnel, négative à l'intérieur.

Entrées :

- `splines` (splines, facultatif) — Les lignes à suivre. Laissé vide : la ligne dessinée dans Tracé.

Sorties :

- `volume` (densité) — Négatif à l'intérieur des tunnels.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `path` | courbe | none | each `x`, `z` | La ligne que suit le tunnel, quand aucune spline n'est donnée (x et z sur le terrain). |
| `y` | nombre | 20 | -2048 à 4096 blocs | La hauteur du tracé dessiné. En blocs. Généralement -64 à 320. |
| `radius` | nombre | 4 | 0 à 4096 blocs | En blocs ; 0 : la moitié de la largeur de chaque ligne. Généralement 0 à 32. |
| `depth` | nombre | 0 | 0 à 4096 blocs | La profondeur sous les points des lignes à laquelle passe le tunnel. En blocs. Généralement 0 à 256. |
| `variation` | nombre | 0.3 | 0 à 1 | À quel point il s'élargit et se rétrécit sur sa longueur. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "tube" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "tube": { "type": "volume.tube", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Noise volume — `volume.noise` {#noise-volume--volumenoise}

Des masses de bruit 3D occupant une part de l'espace : des poches, de la roche spongieuse, des îles flottantes. Un bruit de gradient 3D à trois octaves, coupé pour que le volume occupe Part de l'espace, en masses d'environ Échelle blocs de large (plus plates à mesure que Squash baisse). Limitez-le à une bande de hauteurs ou à un masque avec Limit volume, creusez-le dans le sol ou ajoutez-le au-dessus.

Sorties :

- `volume` (densité) — Négatif à l'intérieur des masses, à peu près en blocs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `share` | nombre | 0.2 | 0 à 1 | La part de l'espace qu'occupent les masses. |
| `scale` | nombre | 48 | 0 à 4096 blocs | La taille approximative d'une masse, en blocs. Généralement 0 à 256. |
| `squash` | nombre | 0.6 | 0.1 à 4 | Leur hauteur par rapport à leur largeur. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "noise": { "type": "volume.noise" },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "noise" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Cave noise — `volume.caves` {#cave-noise--volumecaves}

Les grottes en bruit du jeu sous forme de volume — cavités à piliers, tunnels sinueux, nouilles — entre deux hauteurs, là où un masque l'indique. Le bruit dans lequel le jeu creuse ses grottes depuis la 1.18, sous forme de volume à façonner davantage : cavités « fromage » à piliers, tunnels « spaghetti » et « nouilles », chacun avec sa densité et sa taille, s'estompant vers Le plus bas et Le plus haut et là où le masque baisse. Contrairement à une Cave layer, il n'a ni toit, ni aquifères, ni décoration : combinez-le avec d'autres volumes (gardez-le sous un relief avec Combiner ▸ Intersection, creusez-le le long d'une bande de strates avec un masque), puis creusez-le via l'entrée Volume carve de la Sortie de carte.

Entrées :

- `mask` (masque, facultatif) — Là où vont les grottes, de 0 à 1. Laissé vide : 1 partout.

Sorties :

- `volume` (densité) — Négatif dans les grottes, à peu près en blocs.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `cheese` | nombre | 0.5 | 0 à 1 | La part de la roche qu'occupent les cavités. |
| `spaghetti` | nombre | 0.5 | 0 à 1 | Le nombre de tunnels sinueux. |
| `noodles` | nombre | 0.3 | 0 à 1 | Le nombre de tunnels étroits. |
| `low` | nombre | -56 | -2048 à 4096 blocs | La hauteur la plus basse qu'atteignent les grottes. En blocs. Généralement -64 à 320. |
| `high` | nombre | 48 | -2048 à 4096 blocs | La hauteur la plus haute qu'elles atteignent. En blocs. Généralement -64 à 320. |
| `size` | nombre | 1 | 0.5 à 2 | Leur taille (1 : comme le jeu les creuse). |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "caves": { "type": "volume.caves" },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "caves" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Combine volumes — `volume.combine@2` {#combine-volumes--volumecombine2}

Des volumes réunis en un seul : leur union, l'un privé des autres, ou ce qu'ils ont en commun, avec une jointure adoucie si on le demande. Les opérations booléennes des solides, sur autant de volumes qu'il en faut : connectez-les à A, B et aux suivantes, une nouvelle entrée vide apparaissant dès que la dernière est connectée. Chaque entrée après A se combine avec ce qui est au-dessus d'elle selon l'Opération du nœud, ou la sienne : Union réunit des grottes en un seul réseau ; Soustraire découpe (une grotte dans le sol, une ouverture dans un mur) ; Intersection ne garde que ce qu'ils ont en commun. Smoothness arrondit là où ils se rejoignent, sur autant de blocs.
- `in.<name>` (densité, facultatif) — Un volume, dans l'ordre des lettres.

Sorties :

- `volume` (densité) — Les volumes combinés.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `op` | choix | `union` | `union`, `subtract`, `intersect` | Comment chaque entrée se combine avec celles au-dessus d'elle, sauf si elle a sa propre opération. `union` : les deux : ce qui est dans l'un ou l'autre. `subtract` : A sans B : B découpé dans A. `intersect` : seulement ce qui est dans les deux. |
| `smooth` | nombre | 0 | 0 à 4096 blocs | Le nombre de blocs sur lesquels les jointures sont arrondies. Généralement 0 à 32. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "combine": { "type": "volume.combine@2", "inputs": { "in.1": "ground", "in.2": "ground" } },
    "ground": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "combine" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Shape volume — `volume.shape` {#shape-volume--volumeshape}

Un volume agrandi ou rétréci, et rendu rugueux : des parois rocheuses qui ne sont pas lisses. Grow repousse la surface vers l'extérieur d'autant de blocs (négatif : vers l'intérieur) ; Rugosité la déplace vers l'extérieur et l'intérieur jusqu'à autant de blocs avec un bruit 3D à l'échelle de Roughness scale, pour que les salles et les tunnels creusés prennent les parois irrégulières des vraies grottes.

Entrées :

- `volume` (densité) — Le volume.

Sorties :

- `volume` (densité) — Agrandi et rendu rugueux.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `grow` | nombre | 0 | -64 à 64 blocs | Le nombre de blocs dont la surface se déplace vers l'extérieur (vers l'intérieur si négatif). |
| `roughness` | nombre | 2 | 0 à 4096 blocs | De combien le bruit déplace la surface, en blocs. Généralement 0 à 16. |
| `scale` | nombre | 8 | 0 à 4096 blocs | La taille des bosses, en blocs. Généralement 0 à 64. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "ground": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "shape" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "shape": { "type": "volume.shape", "inputs": { "volume": "ground" } }
  }
}
```

### Limit volume — `volume.limit` {#limit-volume--volumelimit}

Un volume gardé entre deux hauteurs, ou sous le sol, et là où un masque l'indique. Garde un volume entre Le plus bas et Le plus haut et là où le masque dépasse une moitié, en l'estompant sur Fondu blocs ; avec Sous le sol et un relief, aussi à au moins Couverture blocs sous sa surface, pour que les grottes ne la percent jamais.

Entrées :

- `volume` (densité) — Le volume.
- `mask` (masque, facultatif) — Là où il est gardé. Laissé vide : partout.
- `height` (hauteur, facultatif) — Le relief, pour Sous le sol. Laissé vide : aucun.

Sorties :

- `volume` (densité) — Le volume, gardé là où demandé.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `low` | nombre | -64 | -2048 à 4096 blocs | La hauteur la plus basse qu'il atteint. En blocs. Généralement -64 à 320. |
| `high` | nombre | 320 | -2048 à 4096 blocs | La hauteur la plus haute qu'il atteint. En blocs. Généralement -64 à 320. |
| `fade` | nombre | 4 | 0 à 4096 blocs | Le nombre de blocs sur lesquels il s'amincit à ses limites. Généralement 0 à 32. |
| `under` | booléen | true |  | Le garde sous le relief donné. |
| `cover` | nombre | 4 | 0 à 4096 blocs | Le nombre de blocs de sol gardés au-dessus de lui, sous le relief. Généralement 0 à 64. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "ground": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "limit": { "type": "volume.limit", "inputs": { "volume": "ground" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "limit" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Cave layer — `caves.layer` {#cave-layer--caveslayer}

Des grottes comme le jeu les creuse depuis la 1.18 — cavités, tunnels, nouilles, ravins, eau et lave — là où un masque l'indique. L'un des calques de grottes de la carte, produit par le graphe : ses réglages sont ceux de l'outil Grottes, et le masque indique où vont ses grottes (elles se raréfient là où il baisse). Connectez-le à l'entrée Grottes de la Sortie de carte ; Appliquer ajoute ou met à jour le calque, marqué comme celui du graphe, et la carte le creuse comme elle creuse les grottes peintes : aquifères isolés, lave sous le fond de lave, biomes de grottes et décoration à l'export. Plusieurs calques passent par Merge cave layers.

Entrées :

- `mask` (masque, facultatif) — Là où vont les grottes, de 0 à 1. Laissé vide : 1 partout.

Sorties :

- `layer` (couche) — Le calque de grottes, et la part de chaque lieu qu'il occupe.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `amount` | nombre | 1 | 0 à 1 | La part de la zone masquée que prend le calque : plus bas, ses grottes sont moins nombreuses et plus éparses. Un champ connecté à l'entrée `@amount` le pilote lieu par lieu. |
| `cheese` | booléen | true |  | De grandes cavités où se dressent des piliers de roche (les grottes « fromage » du jeu). |
| `cheese_density` | nombre | 0.5 | 0 à 1 | La part de la roche qu'occupent les cavités. |
| `spaghetti` | booléen | true |  | De longs tunnels sinueux (les grottes « spaghetti » du jeu). |
| `spaghetti_density` | nombre | 0.5 | 0 à 1 | Le nombre de tunnels. |
| `noodles` | booléen | true |  | Des tunnels étroits, en grand nombre. |
| `noodles_density` | nombre | 0.5 | 0 à 1 | Le nombre de nouilles. |
| `ravines` | booléen | true |  | De longues entailles profondes et étroites. |
| `ravines_density` | nombre | 0.3 | 0 à 1 | Le nombre de ravins. |
| `low` | nombre | -56 | -2048 à 4096 blocs | La hauteur la plus basse qu'atteignent les grottes, en blocs. Généralement -64 à 320. |
| `high` | nombre | 319 | -2048 à 4096 blocs | La hauteur la plus haute qu'atteignent tunnels et nouilles ; le toit les garde sous le sol. En blocs. Généralement -64 à 320. |
| `chambers_high` | nombre | 54 | -2048 à 4096 blocs | La hauteur la plus haute qu'atteignent cavités et ravins : sous le niveau de la mer, comme dans le jeu. En blocs. Généralement -64 à 320. |
| `roof` | entier | 6 | 0 à 64 | Le nombre de blocs de roche gardés au-dessus des grottes sous la surface du sol, sauf aux entrées. |
| `openings` | nombre | 0.15 | 0 à 1 | La part du terrain où les grottes peuvent s'ouvrir sur le ciel. |
| `cheese_size` | nombre | 1 | 0.5 à 2 | La taille des cavités (1 : comme le jeu les creuse). |
| `spaghetti_size` | nombre | 1 | 0.5 à 2 | La largeur et la longueur des tunnels. |
| `noodles_size` | nombre | 1 | 0.5 à 2 | La largeur des nouilles. |
| `ravines_size` | nombre | 1 | 0.5 à 2 | La longueur et la profondeur des ravins. |
| `aquifers` | booléen | true |  | Des lacs d'eau et de lave à leurs propres niveaux, isolés les uns des autres par des parois de roche comme le jeu les isole. |
| `aquifer_density` | nombre | 0.35 | 0 à 1 | La part des zones de la roche contenant de l'eau ou de la lave. |
| `aquifer_size` | nombre | 1 | 0.5 à 2 | La taille d'une zone d'un même niveau (1 : 48 blocs de large, 24 de haut). |
| `water_high` | nombre | 56 | -2048 à 4096 blocs | Le niveau le plus haut jusqu'auquel un aquifère se remplit. En blocs. Généralement -64 à 320. |
| `lava` | nombre | 0.35 | 0 à 1 | La part des zones inondées sous Lave sous qui contiennent de la lave plutôt que de l'eau. |
| `lava_under` | nombre | 0 | -2048 à 4096 blocs | Des lacs de lave seulement sous cette hauteur. En blocs. Généralement -64 à 320. |
| `lava_floor` | booléen | true |  | Les grottes sous la hauteur de Fond de lave sont pleines de lave, quelle que soit leur zone (la lave du jeu sous y −54). |
| `lava_floor_y` | nombre | -54 | -2048 à 4096 blocs | Le dessus du fond de lave. En blocs. Généralement -64 à 320. |
| `seed` | graine | — | 0 à 4294967295 | Une autre graine donne une autre variante des mêmes réglages. Omise, elle vient du nom du nœud. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "layer": { "type": "caves.layer" },
    "out": { "type": "output.map", "inputs": { "caves": "layer", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Cave biome — `caves.biome` {#cave-biome--cavesbiome}

Un biome de grotte — grottes luxuriantes, grottes de spéléothèmes ou abîmes — entre deux hauteurs, là où un masque l'indique. Peint un biome de grotte dans la roche entre « Le plus bas » et « Le plus haut », là où le masque l'indique, comme le fait l'outil Cave biome : les grottes qui s'y trouvent en reçoivent la décoration à l'export (mousse et lianes, spéléothèmes, sculk). Reliez-le à l'entrée Cave biomes de la sortie de carte ; plusieurs passent par Merge cave layers. Appliquer ajoute le biome là où le graphe le donne et laisse le reste des biomes de grotte de la carte tels quels.

Entrées :

- `mask` (masque, facultatif) — Là où va le biome, de 0 à 1. Laissé vide : 1 partout.

Sorties :

- `layer` (couche) — Le biome, et la part de chaque endroit qu'il occupe.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `biome` | choix | `lush` | `lush`, `dripstone`, `deep_dark` | Le biome de grotte. `lush` : mousse, azalées, lianes des grottes avec baies lumineuses, foliole au-dessus de mares d'argile, fleurs sporifères. `dripstone` : blocs de spéléothème, stalactites et stalagmites. `deep_dark` : sculk, capteurs, hurleurs et catalyseurs (Minecraft 1.19 et suivants). |
| `low` | nombre | -64 | -2048 à 4096 blocs | La hauteur la plus basse qu'il remplit, en blocs. En général de -64 à 320. |
| `high` | nombre | 40 | -2048 à 4096 blocs | La hauteur la plus haute qu'il remplit, en blocs. En général de -64 à 320. |
| `amount` | nombre | 1 | 0 à 1 | La part de la zone masquée qui le reçoit. Un champ relié à l'entrée `@amount` le pilote endroit par endroit. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "biome": { "type": "caves.biome" },
    "out": { "type": "output.map", "inputs": { "cave_biomes": "biome", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Merge cave layers — `caves.merge@2` {#merge-cave-layers--cavesmerge2}

Des couches de grottes (ou des biomes de grotte) réunies en une seule : chaque endroit prend la plus forte, ou, pour les biomes de grotte, toutes à leurs propres hauteurs. Pour une carte avec plusieurs sortes de grottes (des tunnels peu profonds partout, de grandes salles profondes sous les montagnes) ou plusieurs biomes de grotte : reliez-les à A, B et ainsi de suite, une nouvelle entrée vide apparaissant dès que la dernière est reliée, et alimentez les entrées Grottes ou Cave biomes de la sortie de carte. Une colonne contient une seule couche de grottes ; avec Les deux, des biomes de grotte à des hauteurs différentes s'empilent dans une colonne.
- `in.<name>` (couche, facultatif) — Une couche de grottes ou un biome de grotte, tous de la même sorte.

Sorties :

- `layer` (couche) — La plus forte à chaque endroit.

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `mode` | choix | `stronger` | `stronger`, `both` | Comment se fusionnent des couches données au même endroit. `stronger` : chaque endroit prend la plus forte des deux, B là où elles sont égales : pour les couches de grottes, et pour les biomes de grotte aux mêmes hauteurs. `both` : biomes de grotte seulement : là où les deux sont donnés, les deux sont peints, chacun entre ses propres hauteurs (les abîmes en bas, les grottes luxuriantes au-dessus). |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "caves": { "type": "caves.layer" },
    "merge": { "type": "caves.merge@2", "inputs": { "in.1": "caves", "in.2": "caves" } },
    "out": { "type": "output.map", "inputs": { "caves": "merge", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Sorties {#outputs}

### Sortie de carte — `output.map` {#map-output--outputmap}

Ce que le graphe donne à la carte : son sol, son eau, sa surface, son climat, sa vie, son sous-sol et ses masques, chaque entrée étant facultative. Le nœud final du graphe, comme une sortie de matériau dans Blender : un seul nœud avec une entrée pour chaque chose que la carte peut recevoir. Ne reliez que ce que le graphe produit ; une entrée laissée vide garde ce que la carte a déjà (ou prend la valeur par défaut qu'elle affiche). Un graphe peut garder plusieurs sorties de carte pour comparer des variantes : celle marquée Active est utilisée.

Entrées :

- `height` (hauteur, facultatif) — La hauteur du sol, en blocs. Laissé vide : le sol de la carte tel quel.
- `water` (hauteur, facultatif) — La surface des rivières et des lacs, en blocs : là où elle est au-dessus du sol, l'eau remplit jusqu'à elle. Laissé vide : aucune, seulement la mer du monde.
- `albedo` (couleur, facultatif) — La couleur du sol : les blocs les plus proches sont choisis quand Terrain est laissé vide. Laissé vide : aucune.
- `terrain` (terrain, facultatif) — Le terrain (le matériau en blocs) de chaque colonne. Laissé vide : d'après Albédo s'il est donné, sinon les terrains de la carte.
- `biome` (biome, facultatif) — Le biome du jeu de chaque colonne. Laissé vide : d'après Température et Humidité si elles sont données, sinon les biomes de la carte.
- `temperature` (masque, facultatif) — La température du climat : 0 vaut −30 °C, 1 vaut +45 °C. Laissé vide : aucune.
- `humidity` (masque, facultatif) — L'humidité du climat, de 0 à 1. Laissé vide : aucune.
- `level.1.top` (hauteur, facultatif) — Le dessus d'un niveau de roche au-dessus du sol (un niveau Plein à part entière) : îles flottantes, surplombs, arches. Laissé vide : aucun.
- `level.1.bottom` (hauteur, facultatif) — Le dessous de ce niveau : là où il est au-dessus du sol, le vide s'étend entre les deux. Laissé vide : aucun.
- `level.1.color` (couleur, facultatif) — La couleur de la roche de ce niveau : les blocs les plus proches sont choisis, dans la palette d'Albédo. Laissé vide : la couleur de la roche.
- `level.2.top` (hauteur, facultatif) — Le dessus d'un niveau de roche au-dessus du sol (un niveau Plein à part entière) : îles flottantes, surplombs, arches. Laissé vide : aucun.
- `level.2.bottom` (hauteur, facultatif) — Le dessous de ce niveau : là où il est au-dessus du sol, le vide s'étend entre les deux. Laissé vide : aucun.
- `level.2.color` (couleur, facultatif) — La couleur de la roche de ce niveau : les blocs les plus proches sont choisis, dans la palette d'Albédo. Laissé vide : la couleur de la roche.
- `level.3.top` (hauteur, facultatif) — Le dessus d'un niveau de roche au-dessus du sol (un niveau Plein à part entière) : îles flottantes, surplombs, arches. Laissé vide : aucun.
- `level.3.bottom` (hauteur, facultatif) — Le dessous de ce niveau : là où il est au-dessus du sol, le vide s'étend entre les deux. Laissé vide : aucun.
- `level.3.color` (couleur, facultatif) — La couleur de la roche de ce niveau : les blocs les plus proches sont choisis, dans la palette d'Albédo. Laissé vide : la couleur de la roche.
- `level.4.top` (hauteur, facultatif) — Le dessus d'un niveau de roche au-dessus du sol (un niveau Plein à part entière) : îles flottantes, surplombs, arches. Laissé vide : aucun.
- `level.4.bottom` (hauteur, facultatif) — Le dessous de ce niveau : là où il est au-dessus du sol, le vide s'étend entre les deux. Laissé vide : aucun.
- `level.4.color` (couleur, facultatif) — La couleur de la roche de ce niveau : les blocs les plus proches sont choisis, dans la palette d'Albédo. Laissé vide : la couleur de la roche.
- `cover` (couche, facultatif) — Le calque de couverture du sol de chaque colonne (herbe, fleurs, mousse…), par son numéro parmi les couvertures du monde, et son intensité. Laissé vide : celui de la carte.
- `objects` (couche, facultatif) — Le calque d'objets de chaque colonne (arbres, rochers…), et sa densité. Laissé vide : celui de la carte.
- `understory` (couche, facultatif) — Le calque de sous-bois de chaque colonne (buissons, fougères…), et sa densité. Laissé vide : celui de la carte.
- `pockets` (couche, facultatif) — Le calque de poches de chaque colonne (minerais, argile, gravier dans la roche), et son intensité. Laissé vide : celui de la carte.
- `caves` (couche, facultatif) — Les grottes de chaque colonne, issues de nœuds Cave Layer : son premier plan est la clé des réglages d'un nœud Cave Layer (pas un numéro parmi les calques de la carte), son second la part de la zone que la couche occupe. Appliquer fait de la couche de chaque nœud l'un des calques de la carte, marqué comme venant du graphe. Laissé vide : celles de la carte.
- `cave_biomes` (couche, facultatif) — Des biomes de grotte (grottes luxuriantes, grottes de spéléothèmes, abîmes) entre leurs hauteurs, issus de nœuds Cave Biome : son premier plan est la clé des réglages d'un nœud Cave Biome (ou de deux fusionnés avec Les deux), son second la part de la zone qui les reçoit. Laissé vide : ceux de la carte.
- `annotations` (couche, facultatif) — La couleur d'annotation de chaque colonne. Laissé vide : celle de la carte.
- `structures` (instances, facultatif) — Bâtiments, villages et structures du jeu à placer, chacun construit sur le sol généré ; une nouvelle application remplace ceux que le graphe a placés, jamais ceux placés à la main. Laissé vide : aucun.
- `roads` (splines, facultatif) — Routes et chemins posés le long de leurs lignes, avec leur largeur et leur type. Laissé vide : aucun.
- `volume.carve` (densité, facultatif) — Un volume creusé dans le sol : là où sa valeur (à peu près la distance à sa surface, en blocs) est négative, de l'air, écrit dans les blocs sculptés de la carte. Laissé vide : aucun.
- `volume.add` (densité, facultatif) — Un volume de roche ajouté : là où sa valeur (à peu près la distance à sa surface, en blocs) est négative, de la roche du terrain de la colonne (arches, surplombs, roche flottante), écrite dans les blocs sculptés de la carte. Laissé vide : aucun.
- `mask.flow` (masque, facultatif) — Là où l'eau ruisselle, écrit dans la carte comme le masque « flow ». Laissé vide : aucun.
- `mask.wear` (masque, facultatif) — Là où le sol a été usé, écrit comme le masque « wear ». Laissé vide : aucun.
- `mask.deposition` (masque, facultatif) — Là où les sédiments se sont déposés, écrit comme le masque « deposition ». Laissé vide : aucun.
- `mask.snow` (masque, facultatif) — Là où la neige tient, écrit comme le masque « snow ». Laissé vide : aucun.
- `mask.<name>` (masque, facultatif) — Tout autre masque, écrit dans la carte sous son nom (mask.moss écrit « moss »).

| Réglage | Type | Défaut | Plage | Effet |
|---|---|---|---|---|
| `active` | booléen | true |  | Si la carte reçoit cette sortie, quand le graphe en a plusieurs. |
| `albedo_palette` | choix | `natural` | `natural`, `rock`, `desert`, `snowy`, `every` | Les blocs en lesquels se changent Albédo et les couleurs des niveaux. `natural` : terres, pierre, sable, neige : les blocs d'un paysage naturel. `rock` : pierres seulement. `desert` : sables, grès, terres cuites. `snowy` : neige, glace, pierre pâle. `every` : tous les blocs pleins du jeu. |
| `paint_biomes` | booléen | false |  | Peint le sol selon les biomes : du sable dans les déserts, de la neige dans la toundra. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "colours": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "colours", "height": "relief", "mask.rock": "slopes" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```
