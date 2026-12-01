<!-- source: 58c048805bc3f0cbc233e4ce1395ba32edda3b8e -->
# Packs de villages {#village-packs}

La **brosse de villages** remplit une sélection d'un village : des bâtiments d'un
thème, des routes qui suivent le terrain et les relient, des accessoires le long des routes,
des champs près des fermes, et une enceinte si vous le voulez. Elle fonctionne sans aucun
pack — ses thèmes intégrés sont les villages du jeu lui-même (plaines, désert,
savane, taïga, enneigé), lus dans votre jeu — et avec les packs que font les
bâtisseurs : des dossiers de schematics et un petit manifeste.

Cette page s'adresse aux bâtisseurs qui font des packs.

## Un pack est un dossier {#a-pack-is-a-folder}

```
Plains/                         the pack (here a pack of one theme)
  village.json                  its manifest (optional, see below)
  house/                        a type of building
    small_1.schem … small_8.schem
    medium_1.schem … medium_6.schem
  manor/                        large houses, farmhouses, manors
    farmhouse_1.schem
    manor_1.schem
  church/
    chapel.schem
    church.schem
  forge/
    blacksmith_1.schem
  tavern/
    inn_1.schem
  watchtower/
    tower_1.schem
  farm/                         barns: each may keep a field beside it
    barn_1.schem … barn_4.schem
  mill/
    windmill.schem
    watermill.schem             stands by water (see "Mills")
  well/
    well_1.schem
  market/                       stalls, set round the square
    stall_1.schem … stall_4.schem
  props/                        small things along the roads and by buildings
    lamppost_1.schem
    bench_1.schem
    hay_bales_1.schem
    cart_1.schem
  walls/                        the pieces of the walls (optional)
    tower.schem
    gate.schem
```

Un pack peut aussi contenir plusieurs thèmes, chacun un dossier de dossiers de types
(`Medieval Towns/Countryside/house/…`, `Medieval Towns/Winter/house/…`),
le `village.json` du pack s'appliquant à tous et celui d'un thème à ce
thème.

Une schematic peut être un `.schem` Sponge, un `.schematic` MCEdit, le `.nbt` d'un bloc
de structure, un `.litematic` Litematica ou un `.bp` Axiom. Un type est n'importe quel
nom de dossier : la brosse connaît `house`, `manor`, `church`, `forge`,
`watchtower`, `tavern`, `farm`, `stable`, `mill`, `well`, `market`,
`props` et `walls`, et prend tout autre nom (un `bakery`, un `guild_hall`) comme un
type à part, placé comme une maison sauf si le manifeste dit autre chose.
N'importe quel nombre de variantes par type fonctionne ; une seule suffit pour commencer.

## Tailles {#sizes}

La taille d'un bâtiment se lit sur son emprise, d'après son plus grand côté :

| Classe | Plus grand côté | Types habituels |
|---|---|---|
| small | jusqu'à 11 blocs | petites maisons |
| medium | 12 à 16 | maisons moyennes, tavernes, forges |
| large | 17 à 24 | manoirs, fermes, granges |
| huge | plus de 24 | une église jusqu'à 24 × 40, un château |

Le réglage **Maisons** de la brosse (plus petites ↔ plus grandes) et le *Small ↔ large*
du Village Generator déplacent le village entre ces classes : vers
small, elle tire surtout de petites maisons, vers large davantage de moyennes et de grandes
et davantage de manoirs. Les parcelles loin de la place penchent un peu vers le grand. Le
`sizes` du manifeste change les limites.

La **vérification du pack** compare chaque schematic aux tailles que la liste des
constructions Plains donne à chaque type (une tour de guet de 5 × 5 à 9 × 9, un puits ou un
étal de 3 × 3 à 5 × 5, une taverne de 12 × 12 à 18 × 18…) et le signale quand l'une est
en dehors ; le bâtiment est utilisé tel quel malgré tout.

## Conventions pour les schematics {#conventions-for-the-schematics}

- **L'entrée fait face au sud** (+Z, vers le bas de la carte dans
  Massif). La brosse tourne chaque bâtiment pour que son entrée fasse face à la
  route où il se dresse. Mettez la porte — la moitié inférieure d'une porte, ou un portillon —
  sur le mur sud, au niveau du plancher. Un bâtiment dont l'entrée est d'un
  autre côté l'indique dans le manifeste (`"entrance": "east"`, pour son type
  ou pour un seul fichier).
- **Fondations : 3 à 4 couches** sous le plancher, en pierre, pierre taillée ou
  autre matériau semblable. La porte repose sur le plancher, donc les couches sous la porte sont
  les fondations : la brosse les enfonce dans le sol et nivelle le
  sol autour du bâtiment à son plancher ; sur une pente, elles apparaissent comme un
  mur de terrasse. Les accessoires reposent sur le sol et n'en ont pas.
- **Des vides de structure autour** du bâtiment, pas de l'air : le terrain apparaît à
  travers eux. L'air creuse : ne l'utilisez qu'à l'intérieur des pièces.
- **Pas d'entités libres** : les villageois et les animaux vont dans le manifeste
  (`"villagers"`), pas dans la schematic.
- Les coffres peuvent garder leur contenu, ou nommer une table de butin (le jeu les remplit
  à leur première ouverture). Les panneaux, bannières et cadres sont conservés.
- Gardez chaque bâtiment dans 48 × 48 blocs ; un château peut être plus grand, et il est
  alors placé là où le terrain a la place de l'accueillir.

## Le manifeste {#the-manifest}

`village.json`, dans le dossier du pack (pour tous ses thèmes) ou dans le dossier
d'un thème (pour ce thème), dit ce que la brosse ne peut pas deviner. Chaque champ est
facultatif.

```json
{
  "name": "Plains",
  "author": "A builder",
  "description": "Half-timbered cottages, a chapel, a smithy.",
  "sizes": { "small": [7, 11], "medium": [11, 16], "large": [16, 24] },
  "types": {
    "house":      { "share": 0.55 },
    "manor":      { "share": 0.05, "max": 2, "prefer": "high_ground" },
    "church":     { "share": 0.04, "max": 1, "centre": true },
    "forge":      { "share": 0.05, "max": 2, "near": "market" },
    "tavern":     { "share": 0.04, "max": 1, "near": "market",
                    "files": { "inn_2.schem": { "entrance": "east", "weight": 2 } } },
    "watchtower": { "share": 0.03, "max": 2, "edge": true },
    "farm":       { "share": 0.12, "edge": true,
                    "field": { "size": [12, 24], "crops": ["wheat", "carrots", "potatoes"] } },
    "mill":       { "max": 1, "edge": true, "files": { "watermill.schem": { "water": true } } },
    "well":       { "max": 2, "centre": true },
    "market":     { "max": 4 }
  },
  "props": {
    "along_roads": ["lamppost", "bench"],
    "near": { "farm": ["hay_bales", "cart"], "market": ["cart"] }
  },
  "roads": {
    "main": { "width": 3, "blocks": { "minecraft:dirt_path": 4, "minecraft:coarse_dirt": 1 } },
    "side": { "width": 2, "blocks": { "minecraft:dirt_path": 3, "minecraft:grass_block": 1 },
              "edges": { "minecraft:coarse_dirt": 1 } }
  },
  "foundation": 3,
  "villagers": 1,
  "walls": { "height": 6, "block": "minecraft:stone_bricks", "towers": 40 }
}
```

| Champ | Ce qu'il indique |
|---|---|
| `sizes` | Les limites des classes de taille (ci-dessus). |
| `types.<type>.share` | Sa part des bâtiments : 0.55 fait d'environ 55 % d'entre eux des maisons. |
| `types.<type>.max` | Au plus ce nombre-là dans un quartier (une église, un puits). |
| `types.<type>.centre` | Placé près du milieu de son quartier. |
| `types.<type>.edge` | Placé vers la lisière du village (fermes, tours de guet, moulins). |
| `types.<type>.near` | Placé près d'un bâtiment de ce type (une forge près du marché). Ignoré quand le pack n'a pas ce type. |
| `types.<type>.prefer` | `"high_ground"` : sur les parcelles les plus hautes (un manoir). |
| `types.<type>.field` | Chacun garde un champ derrière lui, à l'écart de la route : son côté, de et à, en blocs, et les cultures tirées parmi (`wheat`, `carrots`, `potatoes`, `beetroots`). |
| `types.<type>.entrance` | Le côté où se trouve l'entrée de ses schematics, si ce n'est pas le sud. |
| `types.<type>.files.<file>` | Le `entrance`, le `weight` (sa fréquence d'apparition, 1 par défaut) et, pour un moulin, le `water` propres à une schematic. |
| `props.along_roads` | Les accessoires disposés le long des routes, le premier le plus souvent (les lampadaires). |
| `props.near` | Les accessoires disposés à côté des bâtiments d'un type. |
| `roads.main`, `roads.side` | Les blocs des routes principales et secondaires avec leurs poids, les blocs de leurs `edges` s'ils diffèrent, et leur largeur. Par défaut : le chemin de terre du jeu, larges de 3 et de 2. |
| `foundation` | Les couches sous le plancher d'un bâtiment où aucune porte n'a été trouvée, si ce n'est pas 3. |
| `villagers` | Villageois par maison (0 pour aucun). |
| `walls` | Une enceinte sans pièces propres : sa hauteur, son bloc, une tour tous les tant de blocs. |

## Marchés, accessoires et champs {#markets-props-and-fields}

- **Les étals du marché** (`market/`) se dressent autour de la place de chaque quartier, tournés
  vers elle, jusqu'au `max` du type (4 par défaut). Donnez un `share` à `market` pour
  qu'ils soient plutôt placés le long des rues comme des maisons.
- **Les accessoires** (`props/`) sont nommés d'après leur fichier, sans le nombre après le dernier
  `_` : `lamppost_1` et `lamppost_2` sont tous deux des lampadaires. Sans
  accessoire d'un nom donné, Massif en construit un simple à sa façon (un lampadaire de
  barrière et de lanterne, un banc d'escaliers, des bottes de foin, une charrette). Le réglage
  **Props** règle leur nombre : aucun, quelques-uns, beaucoup.
- **Les champs** sont des terres labourées avec une rangée d'eau toutes les neuf, plantées, et
  clôturées (quand les accessoires sont activés) avec un portillon vers la ferme.

## Moulins {#mills}

Un moulin (`mill/`) se dresse vers la lisière du village, un au plus. Une
schematic avec `water` (ou avec *water* dans son nom : `watermill.schem`)
se dresse à moins de dix blocs de l'eau ; les autres sont des moulins à vent. Le réglage
*Mill* du Village Generator en choisit un : auto (un moulin à eau quand il y a de l'eau
à proximité, sinon un moulin à vent), vent, eau, ou aucun.

## Enceinte {#walls}

Avec **Enceinte** réglée sur **Remparts**, le village reçoit un mur tout autour,
à l'intérieur de sa lisière : des tours d'angle là où il tourne, une tour tous les `towers` blocs
le long, une porte partout où une route le traverse. Il suit le terrain. Les autres
styles (clôtures, haies, murets, une palissade) sont propres à Massif, faits de blocs du
jeu, et ne prennent rien au pack.

Le mur lui-même est fait du bloc du manifeste (briques de pierre sauf indication
contraire), crénelé. Ses tours et ses portes viennent du dossier `walls/` du thème
quand il en a :

- `tower.schem` — une tour, son milieu sur la ligne du mur.
- `gate.schem` — une porte, la route la traversant du nord au sud.

Sans eux, des tours du bloc du mur, larges de cinq blocs, avec un plancher
au sommet et une échelle pour y monter, et des portes qui sont une arche au-dessus de la route.

## Routes {#roads}

Le réglage **Routes** de la brosse pose les blocs de route propres au pack (*Theme's*),
ou l'un de quatre styles : chemin de terre, gravier (chemin de terre et gravier, terre stérile
sur les bords), pierre (pierre taillée, andésite, briques de pierre, dalles là où la
route monte d'un bloc) ou planches. Sur une eau étroite, les routes passent sur des planches.

## Vérifier un pack {#checking-a-pack}

Quand un pack est ajouté à la brosse, Massif le lit et liste ce qui ne va pas
sous **remarques sur les packs**, fichier par fichier :

- un bâtiment sans porte du côté de son entrée (son entrée est alors placée
  au milieu de ce côté) ;
- une porte sur la couche la plus basse : pas de fondations ;
- un bâtiment bien plus grand ou plus petit que ce qu'est d'habitude son type ;
- des entités enregistrées dans une schematic ;
- de l'air autour d'un bâtiment là où il faudrait des vides de structure ;
- la même construction enregistrée deux fois ;
- un type que nomme le manifeste sans dossier correspondant ;
- un fichier ou un manifeste illisible (laissé de côté).

`massif-cli village-check <pack>` affiche la même chose, avec ce que Massif a lu
de chaque type (combien de variantes de chaque taille). `massif-cli
village-test-pack <dir>` écrit un pack Plains de simples boîtes aux tailles
ci-dessus, pour essayer la brosse avant que les vraies constructions soient prêtes.

## Tailles des villages {#sizes-of-villages}

La brosse dimensionne le village d'après la sélection : environ 100 × 100 blocs donne
un hameau d'une poignée de bâtiments autour d'un puits ; 300 × 300, un village autour de
sa place ; 1000 × 1000, une ville de plusieurs quartiers, chacun autour de sa propre
place, reliés par des routes principales.
