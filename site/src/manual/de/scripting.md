<!-- source: ee945e56ee17654829ccad89bf017dc4fdf1c1ee -->
# Skripte {#scripts}

[← Zurück zur README](../README.md)

Massif führt Skripte auf einer Karte aus: **die JavaScript-Skripte von WorldPainter
unverändert** und Skripte für **Massifs eigene API, in Lua**. Ein Skript wendet
Hunderte von Masken an, rechnet mit Höhen und Flüssen, prüft eine Karte vor dem
Export oder erstellt eine Karte aus dem Nichts – was man von Hand tut, nur wiederholt.

- [Ein Skript ausführen](#running-a-script)
- [WorldPainter-Skripte](#worldpainter-scripts)
- [Massifs eigene API, in Lua](#massifs-own-api-in-lua)
- [Beispiele](#examples)
- [Worauf ein Skript zugreifen darf](#what-a-script-may-touch)
- [Geschwindigkeit](#speed)
- [Wie Massif prüft, dass es WorldPainters Karte liefert](#how-massif-checks-it-gives-worldpainters-map)

Du kommst von WorldPainter? [Von WorldPainter-Skripten umsteigen](coming-from-worldpainter-scripts.md)
listet auf, was gleich ist, was sich unterscheidet und was Massif noch nicht kann.

## Ein Skript ausführen {#running-a-script}

**In Massif: Datei ▸ Run Script…** wählt ein Skript (`.lua` für Massifs eigene
API, `.js` für WorldPainters) und öffnet es in einem Dialog: sein Name und seine Beschreibung, die Parameter, die sein Deskriptor nennt (siehe
unten), und die Argumente, eines pro Zeile. **Run** führt es auf der offenen Karte aus,
im Hintergrund: Was es ausgibt, erscheint laufend im Dialog, Warnungen in
Grau, Fehler in Rot mit ihrer **Zeile und Spalte**; ein Balken zeigt den Fortschritt,
und **Stopp** hält es an. Das Skript arbeitet auf einer Kopie der Karte: Wenn es
fertig ist, kommt das, was es geändert hat, als **ein Rückgängig-Schritt** zurück (Bearbeiten ▸ Rückgängig
nimmt den ganzen Lauf zurück); ein Skript, das fehlschlägt oder angehalten wird, lässt die Karte
so, wie sie war. **Run again** liest die Datei neu ein, sodass du ein Skript
neben Massif bearbeiten und noch einmal ausführen kannst.

Die offene Karte ist die `world` eines WorldPainter-Skripts und die angezeigte Dimension seine
`dimension`, wie in WorldPainters Tools ▸ Run Script; in Lua ist es
`massif.map`.

**Auf der Kommandozeile:**

```bash
massif-cli script my-script.lua first-argument second-argument
```

Alles nach dem Skript sind seine Argumente (`arguments`, `argv`). Optionen
stehen vor dem Skript:

| Option | Was sie bewirkt |
|---|---|
| `--world <map>` | öffnet eine Karte (eine `.massif` oder eine WorldPainter-`.world`) als `world` des Skripts |
| `--out <map.massif>` | speichert diese Karte, sobald das Skript erfolgreich beendet ist |
| `--param name=value` | setzt einen Parameter aus dem Deskriptor des Skripts (die übrigen nehmen ihren Standardwert) |
| `--allow <folder>` | erlaubt dem Skript, auch Dateien in diesem Ordner zu verwenden |

Es gibt aus, was das Skript ausgibt, Warnungen und Fehler auf der Standardfehlerausgabe
mit der Zeile, und endet mit dem `exit(code)` des Skripts, 1 bei einem
Fehler, sonst 0.

### Der Deskriptor {#the-descriptor}

Ein Skript nennt seine Parameter in Kommentaren an seinem Anfang, wie die von
WorldPainter (`//` in JavaScript, `--` in Lua); der Run-Script-Dialog fragt nach ihnen:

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

Die Typen sind `string`, `integer`, `percentage`, `float`, `boolean` und `file`;
jeder Parameter kann eine `description` (beim Darüberfahren angezeigt), einen `displayName`,
einen `default` und `optional=true` haben. `script.hideCmdLineParams=true` blendet das
Argumentfeld aus.

## WorldPainter-Skripte {#worldpainter-scripts}

Ein WorldPainter-Skript läuft so, wie es ist: mit seinem `wp`-Objekt, seinen mit
`go()` abgeschlossenen Operationen und den Java-Objekten, die Skripte erreichen.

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

Was Massif von WorldPainters API hat:

| Aufruf | In Massif |
|---|---|
| `wp.getHeightMap().fromFile(f)[.selectRedChannel() …].go()` | PNG (jede Bittiefe, Paletten als ihre Indizes, wie Java sie liest), TIFF, BMP, JPEG |
| `wp.applyHeightMap(hm)`, `wp.applyLayer(l)`, `wp.applyTerrain(i)` mit `toWorld`, `applyToLayer`, `applyToTerrain`, `fromLevel(s)`, `fromColour`, `toLevel(s)`, `toTerrain`, `setAlways`/`setWhenHigher`/`setWhenLower`, `scale`, `shift`, `withFilter`, `applyToSurface`/`Nether`/`End` | alle, so wie WorldPainter sie abbildet |
| `wp.createFilter()` mit `aboveLevel`, `belowLevel`, `feather`, `aboveDegrees`, `belowDegrees`, `onlyOn…`/`exceptOn…` (Gelände, Ebene, `withValue`, `orHigher`, `orLower`, Biom, automatische Biome, Wasser, Land), `inSelection`, `outsideSelection` | alle außer `onlyOnAutoBiome(id)` und `exceptOnAutoBiome(id)` |
| `wp.getLayer()` `.withName(n)` (Frost, Lava, Void, Deciduous, Pine, Jungle, Swamp, Annotations, Biomes, Caverns, Chasms, Caves, die Bäume des Baumpakets), `.fromFile(f)` (eine `.layer`), `.fromWorld(w).withName(n)` | so, wie der Import einer `.world` sie erstellt |
| `wp.getTerrain().fromFile(f)`, `wp.installCustomTerrain(t).toWorld(w)[.inSlot(n)]` | eigene Gelände |
| `wp.createWorld().fromHeightMap(hm)` mit `scale`, `shift`, `fromLevels`, `toLevels`, `withWaterLevel`, `withMapFormat`, `withLowerBuildLimit`, `withUpperBuildLimit` | wie WorldPainters Importer |
| `wp.getWorld().fromFile(f)` | eine WorldPainter-`.world` oder eine `.massif` |
| `wp.saveWorld(w).toFile(f)` | schreibt eine `.massif` (neben den angegebenen Namen) |
| `wp.exportWorld(w)[.toDirectory(d)]` | exportiert nach Minecraft |
| `wp.getMapFormat()`, `wp.getBiomeId()`, `wp.version`, `wp.interrupted`, `wp.checkForInterrupt()` | ja |
| `world` und `dimension`: Höhen, Wasserstände, Gelände, Ebenenwerte, Neigung, Ausdehnung, Kacheln | die Aufrufe, die Skripte machen (`getHeightAt`, `setHeightAt`, `getWaterLevelAt`, `getTerrainAt`, `setLayerValueAt`, `getExtent`, `isTilePresent`…) |
| `org.pepsoft.worldpainter.Terrain`, `….layers.Annotations.INSTANCE` und die anderen Standardebenen, `Java.type(…)` davon | ja |
| `print`, `console.log`/`warn`/`error`, `arguments`, `argv`, `argc`, `params`, `scriptDir`, `exit(code)` | ja |

Alles andere meldet sich, wenn das Skript es aufruft – `wp.mergeWorld() is not
supported yet`, `dimension.getLayersAt() is not supported yet`, `The Java
class java.io.File is not supported yet` – und hält das Skript dort an, mit
seiner Zeile: Nie wird stillschweigend nichts getan.

Die Sprache ist modernes JavaScript (QuickJS), das WorldPainters
ältere Skripte (geschrieben für ECMAScript 5.1 von Nashorn) unverändert ausführt.

## Massifs eigene API, in Lua {#massifs-own-api-in-lua}

Skripte für Massif selbst werden in **Lua** geschrieben (Luau, das Lua von Roblox:
Lua 5.1 mit Typen, die du hinzufügen kannst, `--!strict` und ein paar weiteren Annehmlichkeiten).
Ein `.lua`-Skript läuft wie ein `.js`-Skript: Datei ▸ Run Script… oder
`massif-cli script my.lua arguments…`. Wo WorldPainters API Spalte
für Spalte vorgeht, liest und schreibt Massifs API ein **Rechteck von Spalten auf einmal**, ein
Raster, sodass ein Skript über eine ganze Karte nur wenige Aufrufe macht, nicht Millionen.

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

### Karten {#maps}

| | |
|---|---|
| `massif.map` | die in Massif geöffnete Karte (in Datei ▸ Run Script…), auf der Kommandozeile `nil`, außer `--world` gibt eine an |
| `massif.open(file)` | eine `.massif` oder eine importierte WorldPainter-`.world` |
| `massif.create{ width, depth, landform, seed, seaLevel, minY, maxY, … }` | eine neue Karte, wie Datei ▸ Neue Welt sie erstellt (`landform`: `"flat"`, `"plains"`, `"hills"`, `"mountains"`, `"islands"`) |
| `map.name`, `map.seed`, `map.sea_level` | lesen und setzen |
| `map.spawn` | wo Spieler erscheinen, `{ x, y, z }`: lesen und setzen (`map.spawn = { x = 0, y = 80, z = 0 }`) |
| `map:bounds()` | `x0, z0, x1, z1`: die Blöcke, die die Karte abdeckt, `x1` und `z1` hinter dem letzten |
| `map:tiles()` | für `x0, z0, x1, z1 in map:tiles()`: jede Kachel von 128 × 128 Blöcken |
| `map:dimension("nether")` | der Nether derselben Karte (oder `"end"`, `"surface"`) |
| `map:info()` | eine Tabelle: Name, Seed, Meeresspiegel, Spawn, Dimensionen und ihre Grenzen |
| `map:save(file)` | schreibt eine `.massif` |
| `map:export(folder, { version = "1.21.11" })` | exportiert nach Minecraft |

### Spalten, rechteckweise {#columns-by-rectangles}

`map:get(kind, x0, z0, x1, z1)` liefert ein **Raster** der Spalten des Rechtecks;
`map:set(kind, x0, z0, x1, z1, values)` schreibt eines zurück (ein Raster, eine Tabelle von
Zahlen oder eine einzige Zahl für alle). Ein Raster wird als `g[i]` gelesen und geschrieben (1 bis
`#g`, Zeile für Zeile, `x` zuerst) oder mit `g:at(x, z)` und `g:set(x, z, v)` in
den Koordinaten der Karte; `nil` ist eine Spalte, die die Karte nicht hat (und beim
Schreiben eine, die so bleiben soll, wie sie ist). `g.width`, `g.depth`, `g.x0`, `g.z0`; und
ohne Schleife im Skript `g:sum()`, `g:min()`, `g:max()`,
`g:count(v)`, `g:fill(v)`, `g:copy()`.

| Art | Werte |
|---|---|
| `"height"` | das y des obersten Blocks (auch mit Nachkommastellen) |
| `"water"` | das y des obersten Wasserblocks; `nil`, wo kein Wasser ist (schreibe `-math.huge`, um Wasser zu entfernen) |
| `"terrain"` | die Geländenummern der Karte: `map:terrain_id("Grass")`, `map:terrains()` |
| `"biome"` | Biomnummern (0: automatisch): `map:biome_id("plains")`, `map:biomes()` |
| `"cover"`, `"trees"`, `"understory"`, `"pockets"` | die Ebene dieses Slots (0: keine): `map:layer("Frost")` liefert `{ kind = "cover", id = … }`, `map:layers()` alle |
| `"annotations"` | 0 bis 15, die Farben von WorldPainter |
| `"sizes"` | die Baumgröße, 0 (beliebig) bis 4 |
| `"selection"` | 0 bis 255, nur lesbar |

`map:height(x, z)` und `map:set_height(x, z, h)` lesen und schreiben eine einzelne Spalte.

### Gelände, Bodenbewuchs und Objektebenen {#terrains-ground-covers-and-object-layers}

Ein Skript erstellt die eigenen Gelände und Ebenen der Karte, wie es die Panels Gelände und
Ebenen tun. Jedes wird an seinem Namen erkannt: Eines mit einem Namen, den die Karte schon hat, wird
neu definiert, seine Nummer bleibt erhalten, und was das Skript weglässt, bleibt, wie es war.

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

Blöcke werden mit ihren IDs benannt, wobei `minecraft:` angenommen wird, wenn keiner angegeben ist
(`"podzol"`, `"minecraft:snow[layers=2]"`, `"conquest:silt"`), allein (mit einer
Gewichtung von 1) oder als `{ block, weight }`. Eine Farbe ist `{ r, g, b }`.

`map:add_terrain{ … }` liefert die Nummer des Geländes, für `map:set("terrain",
…)`:

| | |
|---|---|
| `name` | sein Name (erforderlich) |
| `strata` | seine Schichten von der Oberfläche nach unten, jede `{ blocks = …, depth = n or { least, most }, mix = …, size = … }`; unter der letzten kommt der natürliche Stein |
| `mix` | `"grain"` (jeder Block für sich, standardmäßig), `"patches"` (Flecken von etwa `size` Blöcken, standardmäßig 4) oder `"beds"` (waagerechte Lagen, jeder Block so dick wie seine Gewichtung) |
| `group` | seine Kategorie im Gelände-Panel (standardmäßig `"Custom"`) |
| `color` | seine Farbe auf der Karte (standardmäßig die seines obersten Blocks) |

`map:add_cover{ … }` liefert `{ kind = "cover", id = … }`, für
`map:set("cover", …)`:

| | |
|---|---|
| `name`, `plants` | sein Name und seine Blöcke mit ihren Gewichtungen (für einen neuen beide erforderlich) |
| `density` | der Anteil der Spalten, auf denen etwas wächst, 0 bis 1 (0.5) |
| `height` | wie hoch er wächst, `{ least, most }` Blöcke (Zuckerrohr, Kaktus) |
| `soil_only` | nur auf Erdboden, wie Pflanzen ihn brauchen (true) |
| `underwater` | unter Wasser statt an der Luft (false) |
| `color` | seine Farbe auf der Karte |

`map:add_objects{ … }` liefert `{ kind = "trees", id = … }`, für
`map:set("trees", …)` oder `"understory"`:

| | |
|---|---|
| `name` | ihr Name (erforderlich) |
| `files` | ihre Objekte, gelesen aus `.schem`-, `.schematic`-, `.bp`-, `.litematic`- oder `.nbt`-Dateien, die das Skript verwenden darf; fehlt die Angabe, wird die Ebene dieses Namens neu eingestellt und behält ihre Objekte (auch die eines Baumpakets) |
| `density` | der Anteil der Stellen, an denen eines steht, 0 bis 1 |
| `spacing` | `"canopy"` (nach ihren Kronen, wie importierte Objekte) oder die Seitenlänge der Quadrate eines Rasters in Blöcken |
| `gap` | bei Abstand nach Kronen der kleinste Abstand zwischen zwei Stämmen |
| `rotate`, `mirror` | um eine zufällige Vierteldrehung gedreht, gespiegelt |
| `soil_only`, `underwater` | nur auf Erdboden; unter Wasser |
| `sink` | wie viele Blöcke tief sie im Boden stehen |
| `replace` | ihre Blöcke ersetzen den Boden, den sie erreichen |
| `understory` | eine Unterwuchsebene, die unter den Bäumen wächst |
| `color` | ihre Farbe auf der Karte |

### Masken aus Bildern {#masks-from-images}

`map:import_mask(file, options)` malt dort, wo ein Bild „an“ ist: das, was
WorldPainter-Skripte mit `applyHeightMap` tun, in Massifs eigenen Begriffen und genauso
schnell (600 Masken von 4096² auf einer 4096²-Karte in unter 3 Sekunden).

```lua
local map = massif.map
local x0, z0 = map:bounds()
map:import_mask("rock.png", { paint = "terrain", value = map:terrain_id("Rock"), x = x0, z = z0 })
map:import_mask("pines.png", { paint = "trees", value = map:layer("Pine").id, threshold = 0.25 })
map:import_mask("relief.png", { paint = "height", black = 40, white = 200 })
```

| Option | |
|---|---|
| `paint` | `"terrain"`, `"biome"`, `"cover"`, `"trees"`, `"understory"`, `"pockets"`, `"sizes"`, `"annotations"`, `"water"` oder `"height"` |
| `value` | was es malt: die Gelände-, Biom- oder Ebenennummer, die Anmerkungsfarbe (1 bis 15), den Wasserstand |
| `threshold` | ab wann ein Pixel „an“ ist: ab diesem Weißanteil (0 bis 1, standardmäßig 0.5) |
| `invert` | stattdessen die dunklen Pixel „an“ |
| `black`, `white` | für `"height"`: die Höhen, die Schwarz und Weiß ergeben, die Grautöne dazwischen |
| `x`, `z` | wo die linke obere Ecke des Bildes landet (standardmäßig 0, 0, wie bei WorldPainter) |
| `scale` | Blöcke pro Pixel (standardmäßig 1) |
| `channel` | `"red"`, `"green"` oder `"blue"` eines Farbbildes (standardmäßig der erste) |

Masken warten, bis die Karte gelesen oder gespeichert wird oder das Skript endet, und werden dann
parallel eingelesen, sodass Hunderte von ihnen nur Sekunden brauchen.

### Die ganze Karte {#the-whole-map}

`map:whole_map(name, settings)` führt einen der Durchgänge von Bearbeiten ▸ Ganze Karte aus:
`"erosion"`, `"thermalErosion"`, `"smooth"`, `"sharpen"`, `"terraces"`,
`"strata"`, `"lakes"`, `"rivers"`, `"scaleAndRaise"`, mit den Einstellungen
seines Dialogs nach Namen (`{ rain = 1.5 }`, `{ radius = 4 }`, `{ scale = 1.2,
shift = 10 }`); weggelassene behalten die des Dialogs. `map:select(x0, z0, x1,
z1)` wählt ein Rechteck aus (`map:select(nil)` keines).

### Der Lauf {#the-run}

`print(…)` schreibt in die Ausgabe des Dialogs; `massif.warn(…)` eine Warnung.
`massif.progress(fraction, label)` bewegt den Fortschrittsbalken;
`massif.cancelled()` sagt, ob Stopp gedrückt wurde (eine Schleife wird
ohnehin angehalten). `massif.args` sind die Argumente, `massif.params` die Parameter
des Deskriptors – in Lua mit `--` geschrieben:

```lua
-- script.name=Frost up high
-- script.param.above.type=integer
-- script.param.above.default=150
local above = massif.params.above
```

Lua-Skripte laufen in einer Sandbox: kein `io`, kein `os.execute`, kein `require` von
Dateien, die globale Umgebung schreibgeschützt; Dateien nur über Massif und
nur solche, auf die ein Skript zugreifen darf.

### Beispiele {#examples}

Sand entlang des Meeres, höchstens drei Blöcke darüber:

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

Wie viel der Karte über einer als Parameter angegebenen Höhe liegt:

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

Eine Karte, auf der Kommandozeile erstellt, erodiert, gespeichert und exportiert (`massif-cli script make.lua`):

```lua
local map = massif.create{ width = 2048, depth = 2048, landform = "mountains", seed = 42 }
map.name = "Eroded range"
map:whole_map("erosion", { rain = 1.5 })
map:whole_map("rivers", {})
map:save("eroded.massif")
map:export(".", { version = "1.21.11" })
```

Die mit einer Anmerkungsfarbe markierten Spalten werden zu Fels und die Markierung danach entfernt (die Farben sind von 1 bis 15 nummeriert, in der Reihenfolge von WorldPainters Liste):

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

## Worauf ein Skript zugreifen darf {#what-a-script-may-touch}

Ein Skript liest und schreibt nur:

- Dateien in seinem eigenen Ordner (und den Ordnern darunter);
- Dateien und Ordner, die es bekommt: einen im Dialog gewählten `file`-Parameter,
  einen auf der Kommandozeile als Argument angegebenen Pfad, einen mit
  `--allow` erlaubten Ordner und auf der Kommandozeile den Ordner, aus dem es gestartet wird;
- den `saves`-Ordner von Minecraft, um eine Karte dorthin zu exportieren.

Jeder andere Pfad wird mit einer Meldung abgelehnt, die sagt, wie man ihn erlaubt. Skripte
haben überhaupt keinen Netzwerkzugriff und können keine Programme starten.

## Geschwindigkeit {#speed}

Massif hebt die Abbildungen eines Skripts auf, bis die Karte gelesen oder gespeichert wird oder das Skript
endet, decodiert dann ihre Bilder parallel und wendet sie Kachel für Kachel
auf allen Kernen an, wobei die Kacheln übersprungen werden, auf die ein Bild nichts abbildet. Gemessen auf einer
4096 × 4096 großen Karte aus einer Höhenkarte, mit 600 Masken von 4096² Pixeln
auf Gelände, Wäldern auf dem Land, Frost in der Höhe und Anmerkungen:

| | Zeit | CPU |
|---|---|---|
| WorldPainter 2.27 | 5 min 55 s | 124 s |
| Massif, dasselbe WorldPainter-Skript | 8.0 s | 12.4 s |
| Massif, `map:import_mask` in Lua | 2.8 s | 8.6 s |

Die Karten des WorldPainter-Skripts sind gleich, Spalte für Spalte.

Die eigenen Schleifen eines Skripts über Spalten (`dimension.getHeightAt(x, y)` und
Ähnliches) kosten etwa eine Zehntelmikrosekunde pro Aufruf.

## Wie Massif prüft, dass es WorldPainters Karte liefert {#how-massif-checks-it-gives-worldpainters-map}

WorldPainters eigene Skripttests und Skripte, wie Kartenbauer sie
schreiben – mit Höhenrechnung gegrabene Flüsse, Prüfungen vor dem Export, sechzig Masken mit
Filtern –, wurden einmal in WorldPainter ausgeführt, und was seine Karten enthalten, wurde in
`crates/massif-script/tests/wp/expected` festgehalten: Spalten nach Gelände, Ebene, Biom,
Anmerkung, Wasser und Höhe. Die Tests führen dieselben Skripte in Massif aus und
vergleichen. Die Werkzeuge, mit denen sie erstellt wurden, liegen in `crates/massif-script/examples`
(`compare`, `masks`); [Von WorldPainter-Skripten umsteigen](coming-from-worldpainter-scripts.md)
listet die gefundenen Unterschiede auf.
