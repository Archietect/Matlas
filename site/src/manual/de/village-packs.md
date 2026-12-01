<!-- source: 58c048805bc3f0cbc233e4ce1395ba32edda3b8e -->
# Dorfpakete {#village-packs}

Der **Dorfpinsel** füllt eine Auswahl mit einem Dorf: Gebäude eines Themas,
Straßen, die dem Land folgen und sie verbinden, Requisiten entlang der
Straßen, Felder bei den Bauernhöfen und eine Umfriedung, wenn du willst. Er
funktioniert ganz ohne Paket – seine eingebauten Themen sind die eigenen Dörfer
des Spiels (Flachland, Wüste, Savanne, Taiga, Verschneit), aus deinem Spiel
gelesen – und mit Paketen, die Baumeister erstellen: Ordnern mit Schematics
und einem kleinen Manifest.

Diese Seite richtet sich an die Baumeister, die Pakete erstellen.

## Ein Paket ist ein Ordner {#a-pack-is-a-folder}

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

Ein Paket kann auch mehrere Themen enthalten, jedes ein Ordner aus
Typ-Ordnern (`Medieval Towns/Countryside/house/…`,
`Medieval Towns/Winter/house/…`), wobei die `village.json` des Pakets für
alle gilt und die eigene eines Themas für dieses Thema.

Ein Schematic kann ein Sponge-`.schem`, ein MCEdit-`.schematic`, die `.nbt`
eines Konstruktionsblocks, ein Litematica-`.litematic` oder ein Axiom-`.bp`
sein. Ein Typ ist ein beliebiger Ordnername: Der Pinsel kennt `house`,
`manor`, `church`, `forge`, `watchtower`, `tavern`, `farm`, `stable`, `mill`,
`well`, `market`, `props` und `walls` und nimmt jeden anderen (eine `bakery`,
eine `guild_hall`) als eigenen Typ, gesetzt wie ein Haus, sofern das Manifest
nichts anderes sagt. Beliebig viele Varianten pro Typ funktionieren; eine
reicht für den Anfang.

## Größen {#sizes}

Die Größe eines Gebäudes wird aus seiner Grundfläche gelesen, aus ihrer
längeren Seite:

| Klasse | Längere Seite | Übliche Typen |
|---|---|---|
| small | bis 11 Blöcke | kleine Häuser |
| medium | 12 bis 16 | mittlere Häuser, Tavernen, Schmieden |
| large | 17 bis 24 | Herrenhäuser, Bauernhäuser, Scheunen |
| huge | über 24 | eine Kirche bis 24 × 40, eine Burg |

Die Einstellung **Häuser** des Pinsels (kleiner ↔ größer) und *Small ↔ large*
des Village Generator verschieben das Dorf zwischen diesen Klassen: Richtung
klein zieht er meist kleine Häuser, Richtung groß mehr mittlere und große und
mehr Herrenhäuser. Grundstücke weit vom Platz fallen etwas größer aus.
`sizes` im Manifest ändert die Grenzen.

Die **Paketprüfung** vergleicht jedes Schematic mit den Größen, die die Liste
der Flachland-Bauten jedem Typ gibt (ein Wachturm 5 × 5 bis 9 × 9, ein Brunnen
oder ein Stand 3 × 3 bis 5 × 5, eine Taverne 12 × 12 bis 18 × 18…), und sagt
es, wenn eines außerhalb liegt; das Gebäude wird trotzdem so verwendet, wie
es ist.

## Konventionen für die Schematics {#conventions-for-the-schematics}

- **Der Eingang zeigt nach Süden** (+Z, in Massif zum unteren Rand der Karte).
  Der Pinsel dreht jedes Gebäude so, dass sein Eingang zur Straße zeigt, an
  der es steht. Setze die Tür – die untere Hälfte einer Tür oder ein Zauntor –
  in die Südwand, auf Fußbodenhöhe. Ein Gebäude, dessen Eingang auf einer
  anderen Seite liegt, sagt das im Manifest (`"entrance": "east"`, für seinen
  Typ oder für eine Datei).
- **Fundament: 3 bis 4 Schichten** unter dem Fußboden, aus Stein, Bruchstein
  oder Ähnlichem. Die Tür steht auf dem Fußboden, also sind die Schichten
  unter der Tür das Fundament: Der Pinsel versenkt sie im Boden und ebnet den
  Boden um das Gebäude auf seinen Fußboden ein; an einem Hang zeigen sie sich
  als Terrassenmauer. Requisiten stehen auf dem Boden und haben keins.
- **Strukturleere rund um** das Gebäude, keine Luft: Das Land scheint durch
  sie hindurch. Luft höhlt aus: Verwende sie nur innerhalb der Räume.
- **Keine losen Entitäten**: Dorfbewohner und Tiere gehören ins Manifest
  (`"villagers"`), nicht ins Schematic.
- Truhen können ihren Inhalt behalten oder eine Beutetabelle nennen (das Spiel
  füllt sie beim ersten Öffnen). Schilder, Banner und Rahmen bleiben erhalten.
- Halte jedes Gebäude innerhalb von 48 × 48 Blöcken; eine Burg darf größer
  sein und wird dann dort gesetzt, wo das Land Platz für sie hat.

## Das Manifest {#the-manifest}

`village.json` im Ordner des Pakets (für alle seine Themen) oder im Ordner
eines Themas (für dieses Thema) sagt, was der Pinsel nicht erraten kann. Jedes
Feld ist optional.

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

| Feld | Was es angibt |
|---|---|
| `sizes` | Die Grenzen der Größenklassen (oben). |
| `types.<type>.share` | Sein Anteil an den Gebäuden: 0.55 macht etwa 55 % davon zu Häusern. |
| `types.<type>.max` | Höchstens so viele in einem Viertel (eine Kirche, ein Brunnen). |
| `types.<type>.centre` | Nahe der Mitte seines Viertels gesetzt. |
| `types.<type>.edge` | Zum Rand des Dorfs hin gesetzt (Bauernhöfe, Wachtürme, Mühlen). |
| `types.<type>.near` | Nahe einem Gebäude dieses Typs gesetzt (eine Schmiede nahe dem Markt). Ignoriert, wenn das Paket keinen solchen Typ hat. |
| `types.<type>.prefer` | `"high_ground"`: auf den höchsten Grundstücken (ein Herrenhaus). |
| `types.<type>.field` | Jedes hat ein Feld hinter sich, von der Straße abgewandt: seine Seitenlänge von und bis, in Blöcken, und die Feldfrüchte, aus denen gezogen wird (`wheat`, `carrots`, `potatoes`, `beetroots`). |
| `types.<type>.entrance` | Die Seite, auf der der Eingang seiner Schematics liegt, wenn nicht Süden. |
| `types.<type>.files.<file>` | `entrance`, `weight` (wie oft es vorkommt, standardmäßig 1) und, bei einer Mühle, `water` eines einzelnen Schematics. |
| `props.along_roads` | Die entlang der Straßen gesetzten Requisiten, die erste am häufigsten (Laternenpfähle). |
| `props.near` | Die neben den Gebäuden eines Typs gesetzten Requisiten. |
| `roads.main`, `roads.side` | Die Blöcke der Haupt- und Nebenstraßen mit ihren Gewichten, die Blöcke ihrer Ränder (`edges`), falls abweichend, und ihre Breite. Standard: der Trampelpfad des Spiels, 3 und 2 breit. |
| `foundation` | Die Schichten unter dem Fußboden eines Gebäudes ohne gefundene Tür, wenn nicht 3. |
| `villagers` | Dorfbewohner pro Haus (0 für keine). |
| `walls` | Eine Umfriedung ohne eigene Teile: ihre Höhe, ihr Block, ein Turm alle so viele Blöcke. |

## Märkte, Requisiten und Felder {#markets-props-and-fields}

- **Marktstände** (`market/`) stehen rund um den Platz jedes Viertels, ihm
  zugewandt, bis zum `max` des Typs (standardmäßig 4). Gib `market` einen
  `share`, damit sie stattdessen wie Häuser entlang der Straßen gesetzt werden.
- **Requisiten** (`props/`) werden nach ihrer Datei benannt, ohne die Zahl nach
  dem letzten `_`: `lamppost_1` und `lamppost_2` sind beide Laternenpfähle.
  Fehlt eine Requisite eines Namens, baut Massif selbst eine einfache (einen
  Laternenpfahl aus Zaun und Laterne, eine Bank aus Treppen, Heuballen, einen
  Karren). Die Einstellung **Props** legt fest, wie viele: keine, ein paar,
  viele.
- **Felder** sind Ackerboden mit einer Reihe Wasser alle neun, bepflanzt und
  (wenn Requisiten an sind) eingezäunt, mit einem Tor zum Bauernhof.

## Mühlen {#mills}

Eine Mühle (`mill/`) steht zum Rand des Dorfs hin, höchstens eine. Ein
Schematic mit `water` (oder mit *water* im Namen: `watermill.schem`) steht
höchstens zehn Blöcke vom Wasser entfernt; die anderen sind Windmühlen. Die
Einstellung *Mill* des Village Generator wählt eine: auto (eine Wassermühle,
wenn Wasser in der Nähe ist, sonst eine Windmühle), wind, water oder none.

## Umfriedung {#walls}

Mit **Umfriedung** auf **Wehrmauern** bekommt das Dorf eine Mauer ringsum,
innerhalb seines Rands: Ecktürme, wo sie abknickt, ein Turm alle `towers`
Blöcke entlang ihr, ein Tor, wo immer eine Straße sie kreuzt. Sie folgt dem
Land. Die anderen Stile (Zäune, Hecken, niedrige Mauern, eine Palisade) sind
Massifs eigene, aus den Blöcken des Spiels, und nehmen nichts aus dem Paket.

Die Mauer selbst besteht aus dem Block des Manifests (Steinziegel, sofern es
nichts anderes sagt), mit Zinnen. Ihre Türme und Tore kommen aus dem Ordner
`walls/` des Themas, wenn es sie hat:

- `tower.schem` – ein Turm, seine Mitte auf der Linie der Mauer.
- `gate.schem` – ein Tor, durch das die Straße von Norden nach Süden führt.

Ohne sie gibt es Türme aus dem Block der Mauer, fünf Blöcke breit, mit einem
Boden oben und einer Leiter hinauf, und Tore, die ein Bogen über der Straße
sind.

## Straßen {#roads}

Die Einstellung **Wege** des Pinsels legt die eigenen Straßenblöcke des Pakets
(*Theme's*) oder einen von vier Stilen: Trampelpfad, Kies (Trampelpfad und
Kies, grobe Erde an den Rändern), Stein (Bruchstein, Andesit, Steinziegel,
Stufen, wo die Straße einen Block steigt) oder Bretter. Über schmales Wasser
führen Straßen auf Brettern.

## Ein Paket prüfen {#checking-a-pack}

Wenn ein Paket zum Pinsel hinzugefügt wird, liest Massif es und listet unter
**Hinweise zu den Paketen** Datei für Datei auf, was daran nicht stimmt:

- ein Gebäude ohne Tür auf seiner Eingangsseite (sein Eingang wird dann in die
  Mitte dieser Seite gelegt);
- eine Tür auf der untersten Schicht: kein Fundament;
- ein Gebäude, das weit größer oder kleiner ist, als sein Typ üblicherweise ist;
- in einem Schematic gespeicherte Entitäten;
- Luft um ein Gebäude, wo Strukturleere hingehört;
- derselbe Bau zweimal gespeichert;
- ein Typ, den das Manifest nennt, ohne Ordner;
- eine Datei oder ein Manifest, das sich nicht lesen lässt (ausgelassen).

`massif-cli village-check <pack>` gibt dasselbe aus, mit dem, was Massif von
jedem Typ gelesen hat (wie viele Varianten jeder Größe). `massif-cli
village-test-pack <dir>` schreibt ein Flachland-Paket aus schlichten Kästen in
den obigen Größen, um den Pinsel auszuprobieren, bevor die echten Bauten
fertig sind.

## Größen von Dörfern {#sizes-of-villages}

Der Pinsel bemisst das Dorf nach der Auswahl: etwa 100 × 100 Blöcke ergeben
einen Weiler aus einer Handvoll Gebäuden um einen Brunnen; 300 × 300 ein Dorf
um seinen Platz; 1000 × 1000 eine Stadt aus mehreren Vierteln, jedes um seinen
eigenen Platz, verbunden durch Hauptstraßen.
