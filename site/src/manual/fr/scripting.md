<!-- source: ee945e56ee17654829ccad89bf017dc4fdf1c1ee -->
# Scripts {#scripts}

[← Retour au README](../README.md)

Massif exécute des scripts sur une carte : **les scripts JavaScript de WorldPainter tels
quels**, et des scripts écrits pour **l'API propre de Massif, en Lua**. Un script applique
des centaines de masques, fait des calculs sur les hauteurs et les rivières, vérifie une carte avant qu'elle
soit exportée, ou crée une carte à partir de rien : ce qu'on fait à la main, répété.

- [Exécuter un script](#running-a-script)
- [Scripts WorldPainter](#worldpainter-scripts)
- [L'API propre de Massif, en Lua](#massifs-own-api-in-lua)
- [Exemples](#examples)
- [Ce qu'un script peut toucher](#what-a-script-may-touch)
- [Vitesse](#speed)
- [Comment Massif vérifie qu'il donne la carte de WorldPainter](#how-massif-checks-it-gives-worldpainters-map)

Vous venez de WorldPainter ? [Venir des scripts WorldPainter](coming-from-worldpainter-scripts.md)
liste ce qui est pareil, ce qui diffère et ce que Massif ne fait pas encore.

## Exécuter un script {#running-a-script}

**Dans Massif : Fichier ▸ Exécuter un script…** choisit un script (`.lua` pour l'API propre de
Massif, `.js` pour celle de WorldPainter) et l'ouvre dans une boîte de dialogue : son nom et sa description, les paramètres que nomme son descripteur (voir
plus bas), et les arguments, un par ligne. **Exécuter** l'exécute sur la carte ouverte, en
arrière-plan : ce qu'il affiche apparaît dans la boîte de dialogue au fur et à mesure, les avertissements en
gris, les erreurs en rouge avec leur **ligne et colonne** ; une barre montre où il en
est, et **Arrêter** l'arrête. Le script travaille sur une copie de la carte : quand il
a fini, ce qu'il a changé revient en **une seule étape à annuler** (Édition ▸ Annuler
défait toute l'exécution) ; un script qui échoue ou qu'on arrête laisse la carte
telle qu'elle était. **Relancer** relit le fichier, si bien qu'on peut modifier un script
à côté de Massif et le relancer.

La carte ouverte est le `world` d'un script WorldPainter, et la dimension affichée sa
`dimension`, comme dans Tools ▸ Run Script de WorldPainter ; en Lua, c'est
`massif.map`.

**En ligne de commande :**

```bash
massif-cli script my-script.lua first-argument second-argument
```

Tout ce qui suit le script constitue ses arguments (`arguments`, `argv`). Les options
viennent avant le script :

| Option | Ce qu'elle fait |
|---|---|
| `--world <map>` | ouvre une carte (un `.massif`, ou un `.world` de WorldPainter) comme `world` du script |
| `--out <map.massif>` | enregistre cette carte une fois le script terminé sans erreur |
| `--param name=value` | règle un paramètre du descripteur du script (les autres prennent leur valeur par défaut) |
| `--allow <folder>` | permet aussi au script d'utiliser les fichiers de ce dossier |

Elle affiche ce qu'affiche le script, les avertissements et les erreurs sur la sortie
d'erreur standard avec la ligne, et se termine avec le `exit(code)` du script, 1 en cas
d'erreur, 0 sinon.

### Le descripteur {#the-descriptor}

Un script nomme ses paramètres dans des commentaires en tête, comme ceux de
WorldPainter (`//` en JavaScript, `--` en Lua) ; la boîte de dialogue Exécuter un script les demande :

```js
// script.name=Frost up high
// script.description=Frost over the land above a height.
// script.param.above.type=integer
// script.param.above.default=120
// script.param.above.description=Lowest height with frost
// script.param.mask.type=file
// script.param.mask.optional=true
// script.hideCmdLineParams=true
var high = wp.createFilter().aboveLevel(params['above']).go();
```

Les types sont `string`, `integer`, `percentage`, `float`, `boolean` et `file` ;
chaque paramètre peut avoir une `description` (affichée au survol), un `displayName`,
un `default` et `optional=true`. `script.hideCmdLineParams=true` masque la
zone des arguments.

## Scripts WorldPainter {#worldpainter-scripts}

Un script WorldPainter s'exécute tel quel : son objet `wp`, ses opérations terminées
par `go()`, et les objets Java auxquels les scripts accèdent.

```js
var heightMap = wp.getHeightMap().fromFile('heightmap.png').go();
var world = wp.createWorld().fromHeightMap(heightMap).go();
var frost = wp.getLayer().withName('Frost').go();
wp.applyHeightMap(heightMap)
    .toWorld(world)
    .applyToLayer(frost)
    .fromLevels(0, 119).toLevel(0)
    .fromLevels(120, 255).toLevel(1)
    .go();
var river = wp.getLayer().fromFile('River.layer').go();
var mask = wp.getHeightMap().fromFile('rivermask.png').go();
wp.applyHeightMap(mask).toWorld(world).applyToLayer(river).fromLevels(1, 255).toLevel(1).go();
wp.saveWorld(world).toFile('output.world').go();
```

Ce que Massif a de l'API de WorldPainter :

| Appel | Dans Massif |
|---|---|
| `wp.getHeightMap().fromFile(f)[.selectRedChannel() …].go()` | PNG (toute profondeur de bits, palettes lues comme leurs indices, comme Java les lit), TIFF, BMP, JPEG |
| `wp.applyHeightMap(hm)`, `wp.applyLayer(l)`, `wp.applyTerrain(i)` avec `toWorld`, `applyToLayer`, `applyToTerrain`, `fromLevel(s)`, `fromColour`, `toLevel(s)`, `toTerrain`, `setAlways`/`setWhenHigher`/`setWhenLower`, `scale`, `shift`, `withFilter`, `applyToSurface`/`Nether`/`End` | tous, comme WorldPainter les applique |
| `wp.createFilter()` avec `aboveLevel`, `belowLevel`, `feather`, `aboveDegrees`, `belowDegrees`, `onlyOn…`/`exceptOn…` (terrain, calque, `withValue`, `orHigher`, `orLower`, biome, biomes automatiques, eau, terre), `inSelection`, `outsideSelection` | tous sauf `onlyOnAutoBiome(id)` et `exceptOnAutoBiome(id)` |
| `wp.getLayer()` `.withName(n)` (Frost, Lava, Void, Deciduous, Pine, Jungle, Swamp, Annotations, Biomes, Caverns, Chasms, Caves, les arbres du pack d'arbres), `.fromFile(f)` (un `.layer`), `.fromWorld(w).withName(n)` | tels que l'import d'un `.world` les crée |
| `wp.getTerrain().fromFile(f)`, `wp.installCustomTerrain(t).toWorld(w)[.inSlot(n)]` | terrains personnalisés |
| `wp.createWorld().fromHeightMap(hm)` avec `scale`, `shift`, `fromLevels`, `toLevels`, `withWaterLevel`, `withMapFormat`, `withLowerBuildLimit`, `withUpperBuildLimit` | comme l'importateur de WorldPainter |
| `wp.getWorld().fromFile(f)` | un `.world` de WorldPainter ou un `.massif` |
| `wp.saveWorld(w).toFile(f)` | écrit un `.massif` (à côté du nom donné) |
| `wp.exportWorld(w)[.toDirectory(d)]` | exporte vers Minecraft |
| `wp.getMapFormat()`, `wp.getBiomeId()`, `wp.version`, `wp.interrupted`, `wp.checkForInterrupt()` | oui |
| `world` et `dimension` : hauteurs, niveaux d'eau, terrains, valeurs des calques, pente, étendue, tuiles | les appels que font les scripts (`getHeightAt`, `setHeightAt`, `getWaterLevelAt`, `getTerrainAt`, `setLayerValueAt`, `getExtent`, `isTilePresent`…) |
| `org.pepsoft.worldpainter.Terrain`, `….layers.Annotations.INSTANCE` et les autres calques standard, `Java.type(…)` de ceux-ci | oui |
| `print`, `console.log`/`warn`/`error`, `arguments`, `argv`, `argc`, `params`, `scriptDir`, `exit(code)` | oui |

Tout le reste le signale quand le script l'appelle (`wp.mergeWorld() is not
supported yet`, `dimension.getLayersAt() is not supported yet`, `The Java
class java.io.File is not supported yet`) et arrête le script à cet endroit, avec
sa ligne : jamais rien d'omis en silence.

Le langage est du JavaScript moderne (QuickJS), qui exécute sans modification les
scripts plus anciens de WorldPainter (écrits pour l'ECMAScript 5.1 de Nashorn).

## L'API propre de Massif, en Lua {#massifs-own-api-in-lua}

Les scripts pour Massif lui-même s'écrivent en **Lua** (Luau, le Lua de Roblox :
Lua 5.1 avec des types facultatifs, `--!strict`, et quelques commodités en plus).
Un script `.lua` s'exécute comme un `.js` : Fichier ▸ Exécuter un script…, ou
`massif-cli script my.lua arguments…`. Là où l'API de WorldPainter procède colonne
par colonne, celle de Massif lit et écrit un **rectangle de colonnes d'un coup**, une
grille, si bien qu'un script sur toute une carte fait quelques appels, pas des millions.

```lua
-- Frost over the high land of the open map.
local map = massif.map
local frost = map:layer("Frost")
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    local cover = map:get("cover", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] and h[i] > 150 then
            cover[i] = frost.id
        end
    end
    map:set("cover", x0, z0, x1, z1, cover)
    if massif.cancelled() then return end
end
```

### Cartes {#maps}

| | |
|---|---|
| `massif.map` | la carte ouverte dans Massif (dans Fichier ▸ Exécuter un script…), `nil` en ligne de commande sauf si `--world` en donne une |
| `massif.open(file)` | un `.massif`, ou un `.world` de WorldPainter importé |
| `massif.create{ width, depth, landform, seed, seaLevel, minY, maxY, … }` | une nouvelle carte, comme la crée Fichier ▸ Nouveau monde (`landform` : `"flat"`, `"plains"`, `"hills"`, `"mountains"`, `"islands"`) |
| `map.name`, `map.seed`, `map.sea_level` | en lecture et en écriture |
| `map.spawn` | où les joueurs apparaissent, `{ x, y, z }` : en lecture et en écriture (`map.spawn = { x = 0, y = 80, z = 0 }`) |
| `map:bounds()` | `x0, z0, x1, z1` : les blocs que couvre la carte, `x1` et `z1` juste après le dernier |
| `map:tiles()` | pour `x0, z0, x1, z1 in map:tiles()` : chaque tuile de 128 × 128 blocs |
| `map:dimension("nether")` | le Nether de la même carte (ou `"end"`, `"surface"`) |
| `map:info()` | une table : nom, graine, niveau de la mer, point d'apparition, dimensions et leurs limites |
| `map:save(file)` | écrit un `.massif` |
| `map:export(folder, { version = "1.21.11" })` | exporte vers Minecraft |

### Colonnes, par rectangles {#columns-by-rectangles}

`map:get(kind, x0, z0, x1, z1)` donne une **grille** des colonnes du rectangle ;
`map:set(kind, x0, z0, x1, z1, values)` en réécrit une (une grille, une table de
nombres, ou un seul nombre pour toutes). Une grille se lit et s'écrit en `g[i]` (de 1 à
`#g`, ligne après ligne, `x` d'abord), ou `g:at(x, z)` et `g:set(x, z, v)` dans
les coordonnées de la carte ; `nil` est une colonne que la carte n'a pas (et, en
écriture, une colonne à laisser telle quelle). `g.width`, `g.depth`, `g.x0`, `g.z0` ; et,
sans boucle dans le script, `g:sum()`, `g:min()`, `g:max()`,
`g:count(v)`, `g:fill(v)`, `g:copy()`.

| Genre | Valeurs |
|---|---|
| `"height"` | le y du bloc du dessus (fractions comprises) |
| `"water"` | le y du bloc d'eau du dessus ; `nil` là où il n'y a pas d'eau (écrivez `-math.huge` pour retirer l'eau) |
| `"terrain"` | les numéros de terrain de la carte : `map:terrain_id("Grass")`, `map:terrains()` |
| `"biome"` | les numéros de biome (0 : automatique) : `map:biome_id("plains")`, `map:biomes()` |
| `"cover"`, `"trees"`, `"understory"`, `"pockets"` | le calque de cet emplacement (0 : aucun) : `map:layer("Frost")` donne `{ kind = "cover", id = … }`, `map:layers()` tous |
| `"annotations"` | de 0 à 15, les couleurs de WorldPainter |
| `"sizes"` | la taille d'arbre, de 0 (n'importe laquelle) à 4 |
| `"selection"` | de 0 à 255, en lecture seule |

`map:height(x, z)` et `map:set_height(x, z, h)` lisent et écrivent une seule colonne.

### Terrains, couverts du sol et calques d'objets {#terrains-ground-covers-and-object-layers}

Un script crée les terrains et calques propres à la carte, comme le font les panneaux
Terrain et Calques. Chacun est désigné par son nom : un nom que la carte possède déjà est
redéfini, son numéro conservé, et ce que le script omet reste tel qu'il était.

```lua
local map = massif.map
local floor = map:add_terrain{ name = "Forest floor", group = "Forest", strata = {
    { blocks = { "podzol", { "grass_block", 3 }, "coarse_dirt" }, depth = 1, mix = "patches", size = 6 },
    { blocks = { "dirt" }, depth = { 3, 5 } },
} }
local meadow = map:add_cover{ name = "Meadow", plants = { { "short_grass", 8 }, { "poppy", 1 } }, density = 0.6 }
local oaks = map:add_objects{ name = "Oaks", files = { "trees/oak1.schem", "trees/oak2.schem" }, density = 0.5 }
map:add_objects{ name = "Pine", spacing = 9, density = 0.8 }   -- retunes the map's Pine
local x0, z0, x1, z1 = map:bounds()
map:set("terrain", x0, z0, x1, z1, floor)
map:set("cover", x0, z0, x1, z1, meadow.id)
map:set("trees", x0, z0, x1, z1, oaks.id)
```

Les blocs sont désignés par leur identifiant, `minecraft:` étant pris quand aucun n'est donné
(`"podzol"`, `"minecraft:snow[layers=2]"`, `"conquest:silt"`), seuls (un
poids de 1) ou sous la forme `{ block, weight }`. Une couleur s'écrit `{ r, g, b }`.

`map:add_terrain{ … }` donne le numéro du terrain, pour `map:set("terrain",
…)` :

| | |
|---|---|
| `name` | son nom (obligatoire) |
| `strata` | ses couches de la surface vers le bas, chacune `{ blocks = …, depth = n or { least, most }, mix = …, size = … }` ; sous la dernière vient la pierre naturelle |
| `mix` | `"grain"` (chaque bloc seul, par défaut), `"patches"` (taches d'environ `size` blocs, 4 par défaut) ou `"beds"` (lits horizontaux, chaque bloc aussi épais que son poids) |
| `group` | sa catégorie dans le panneau Terrain (`"Custom"` par défaut) |
| `color` | sa couleur sur la carte (celle de son bloc du dessus par défaut) |

`map:add_cover{ … }` donne `{ kind = "cover", id = … }`, pour
`map:set("cover", …)` :

| | |
|---|---|
| `name`, `plants` | son nom et ses blocs avec leurs poids (tous deux obligatoires pour un nouveau) |
| `density` | la part des colonnes où quelque chose pousse, de 0 à 1 (0,5) |
| `height` | la hauteur de pousse, `{ least, most }` blocs (canne à sucre, cactus) |
| `soil_only` | seulement sur la terre, comme il le faut aux plantes (true) |
| `underwater` | sous l'eau plutôt qu'à l'air libre (false) |
| `color` | sa couleur sur la carte |

`map:add_objects{ … }` donne `{ kind = "trees", id = … }`, pour
`map:set("trees", …)` ou `"understory"` :

| | |
|---|---|
| `name` | son nom (obligatoire) |
| `files` | ses objets, lus depuis des fichiers `.schem`, `.schematic`, `.bp`, `.litematic` ou `.nbt` que le script peut utiliser ; s'il est omis, le calque de ce nom est réglé à nouveau et garde ses objets (ceux d'un pack d'arbres aussi) |
| `density` | la part des emplacements où il s'en dresse un, de 0 à 1 |
| `spacing` | `"canopy"` (selon leur houppier, comme les objets importés) ou le côté des carrés d'une grille en blocs |
| `gap` | espacés selon leur canopée, la distance minimale entre deux troncs |
| `rotate`, `mirror` | tournés d'un quart de tour au hasard, en miroir |
| `soil_only`, `underwater` | seulement sur la terre ; sous l'eau |
| `sink` | de combien de blocs ils s'enfoncent dans le sol |
| `replace` | leurs blocs remplacent le sol qu'ils atteignent |
| `understory` | un calque de sous-étage, qui pousse sous les arbres |
| `color` | sa couleur sur la carte |

### Masques depuis des images {#masks-from-images}

`map:import_mask(file, options)` peint là où une image est allumée : ce que font
les scripts WorldPainter avec `applyHeightMap`, dans les termes propres à Massif, et aussi
vite (600 masques de 4096² sur une carte de 4096² en moins de 3 secondes).

```lua
local map = massif.map
local x0, z0 = map:bounds()
map:import_mask("rock.png", { paint = "terrain", value = map:terrain_id("Rock"), x = x0, z = z0 })
map:import_mask("pines.png", { paint = "trees", value = map:layer("Pine").id, threshold = 0.25 })
map:import_mask("relief.png", { paint = "height", black = 40, white = 200 })
```

| Option | |
|---|---|
| `paint` | `"terrain"`, `"biome"`, `"cover"`, `"trees"`, `"understory"`, `"pockets"`, `"sizes"`, `"annotations"`, `"water"` ou `"height"` |
| `value` | ce qu'il peint : le numéro du terrain, du biome ou du calque, la couleur d'annotation (de 1 à 15), le niveau de l'eau |
| `threshold` | à partir de quand un pixel est allumé : à partir de cette part de blanc (de 0 à 1, 0,5 par défaut) |
| `invert` | les pixels sombres allumés à la place |
| `black`, `white` | pour `"height"` : les hauteurs que donnent le noir et le blanc, les gris entre les deux |
| `x`, `z` | où tombe le coin supérieur gauche de l'image (0, 0 par défaut, comme dans WorldPainter) |
| `scale` | blocs par pixel (1 par défaut) |
| `channel` | `"red"`, `"green"` ou `"blue"` d'une image en couleur (son premier par défaut) |

Les masques attendent que la carte soit lue, enregistrée ou que le script se termine, puis sont lus
en parallèle, si bien que des centaines d'entre eux prennent quelques secondes.

### Toute la carte {#the-whole-map}

`map:whole_map(name, settings)` exécute l'une des passes d'Édition ▸ Toute la carte :
`"erosion"`, `"thermalErosion"`, `"smooth"`, `"sharpen"`, `"terraces"`,
`"strata"`, `"lakes"`, `"rivers"`, `"scaleAndRaise"`, avec les réglages de
sa boîte de dialogue par leur nom (`{ rain = 1.5 }`, `{ radius = 4 }`, `{ scale = 1.2,
shift = 10 }`) ; ceux qui sont omis gardent ceux de la boîte de dialogue. `map:select(x0, z0, x1,
z1)` sélectionne un rectangle (`map:select(nil)` aucun).

### L'exécution {#the-run}

`print(…)` écrit dans la sortie de la boîte de dialogue ; `massif.warn(…)` un avertissement.
`massif.progress(fraction, label)` fait avancer la barre de progression ;
`massif.cancelled()` dit si Arrêter a été pressé (une boucle est arrêtée
de toute façon). `massif.args` sont les arguments, `massif.params` les paramètres
du descripteur, écrit avec `--` en Lua :

```lua
-- script.name=Frost up high
-- script.param.above.type=integer
-- script.param.above.default=150
local above = massif.params.above
```

Les scripts Lua s'exécutent dans un bac à sable : pas d'`io`, pas d'`os.execute`, pas de `require` de
fichiers, l'environnement global en lecture seule ; les fichiers seulement à travers Massif, et
seulement ceux qu'un script peut toucher.

### Exemples {#examples}

Du sable le long de la mer, jusqu'à trois blocs au-dessus au plus :

```lua
local map = massif.map
local sand = map:terrain_id("Sand")
local sea = map.sea_level
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    local t = map:get("terrain", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] and h[i] >= sea - 2 and h[i] <= sea + 3 then t[i] = sand end
    end
    map:set("terrain", x0, z0, x1, z1, t)
end
```

Quelle part de la carte se trouve au-dessus d'une hauteur, donnée en paramètre :

```lua
-- script.name=Land above
-- script.param.above.type=integer
-- script.param.above.default=200
local map, above = massif.map, massif.params.above
local high, all = 0, 0
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] then
            all += 1
            if h[i] > above then high += 1 end
        end
    end
end
print(string.format("%.1f %% of the land is above y %d", 100 * high / all, above))
```

Une carte créée, érodée, enregistrée et exportée en ligne de commande (`massif-cli script make.lua`) :

```lua
local map = massif.create{ width = 2048, depth = 2048, landform = "mountains", seed = 42 }
map.name = "Eroded range"
map:whole_map("erosion", { rain = 1.5 })
map:whole_map("rivers", {})
map:save("eroded.massif")
map:export(".", { version = "1.21.11" })
```

Les colonnes marquées d'une couleur d'annotation changées en roche, puis la marque effacée (les couleurs sont numérotées de 1 à 15, dans l'ordre de la liste de WorldPainter) :

```lua
local map = massif.map
local rock = map:terrain_id("Rock")
local MARK = 1
for x0, z0, x1, z1 in map:tiles() do
    local a = map:get("annotations", x0, z0, x1, z1)
    local t = map:get("terrain", x0, z0, x1, z1)
    local changed = false
    for i = 1, #a do
        if a[i] == MARK then t[i] = rock; a[i] = 0; changed = true end
    end
    if changed then
        map:set("terrain", x0, z0, x1, z1, t)
        map:set("annotations", x0, z0, x1, z1, a)
    end
end
```

## Ce qu'un script peut toucher {#what-a-script-may-touch}

Un script ne lit et n'écrit que :

- les fichiers de son propre dossier (et des dossiers qu'il contient) ;
- les fichiers et dossiers qu'on lui donne : un paramètre `file` choisi dans la boîte de dialogue,
  un chemin donné en argument en ligne de commande, un dossier autorisé avec
  `--allow`, et, en ligne de commande, le dossier depuis lequel il est lancé ;
- le dossier `saves` de Minecraft, pour y exporter une carte.

Tout autre chemin est refusé avec un message qui dit comment l'autoriser. Les scripts
n'ont aucun accès au réseau et ne peuvent pas lancer de programmes.

## Vitesse {#speed}

Massif garde les applications d'un script jusqu'à ce que la carte soit lue, enregistrée ou que le script
se termine, puis décode leurs images en parallèle et les applique tuile par tuile
sur tous les cœurs, en sautant les tuiles sur lesquelles une image n'applique rien. Mesuré sur une
carte de 4096 × 4096 faite à partir d'une carte des hauteurs, avec 600 masques de 4096² pixels
vers des terrains, des forêts sur la terre, du givre en altitude et des annotations :

| | Temps | CPU |
|---|---|---|
| WorldPainter 2.27 | 5 min 55 s | 124 s |
| Massif, le même script WorldPainter | 8,0 s | 12,4 s |
| Massif, `map:import_mask` en Lua | 2,8 s | 8,6 s |

Les cartes du script WorldPainter sont identiques, colonne par colonne.

Les propres boucles d'un script sur les colonnes (`dimension.getHeightAt(x, y)` et
consorts) coûtent environ un dixième de microseconde par appel.

## Comment Massif vérifie qu'il donne la carte de WorldPainter {#how-massif-checks-it-gives-worldpainters-map}

Les propres tests de scripts de WorldPainter, et des scripts écrits comme les créateurs de cartes les
écrivent (rivières creusées par calcul de hauteurs, vérifications avant l'export, soixante masques avec
filtres), ont été exécutés une fois dans WorldPainter, et le contenu de ses cartes conservé dans
`crates/massif-script/tests/wp/expected` : les colonnes par terrain, calque, biome,
annotation, eau et hauteur. Les tests exécutent les mêmes scripts dans Massif et
comparent. Les outils qui les ont produits se trouvent dans `crates/massif-script/examples`
(`compare`, `masks`) ; [Venir des scripts WorldPainter](coming-from-worldpainter-scripts.md)
liste les différences trouvées.
