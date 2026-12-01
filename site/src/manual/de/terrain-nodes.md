<!-- source: c12aa02b0e4ebe8e9f336a1353fca093dd02389d -->
# Knoten der Geländegraphen {#terrain-graph-nodes}

<!-- Written by massif-terrain (format::catalog_markdown); do not edit by hand: `MASSIF_WRITE_DOCS=1 cargo test -p massif-terrain --test format` writes it again. -->

Jede Art von Knoten, die ein Geländegraph von Massif verwenden kann, mit ihren Eingängen, Ausgängen, Einstellungen und einem Beispiel. Das JSON-Schema der Graphen ist `terrain-graph.schema.json`, neben dieser Datei.

## Wie ein Graph aufgebaut ist {#how-a-graph-is-built}

- Ein Graph ist ein JSON-Objekt: `{ "format": "massif.terrain-graph", "version": 3, "terrain": { … }, "nodes": { … } }`. Nur `nodes` ist nötig; `terrain` kann die Größe des Terrains angeben, `size` (Blöcke pro Seite, ohne Angabe die der Karte), seinen Seed `seed` und seinen Meeresspiegel `sea_level`.
- Jeder Knoten hat eine eigene ID (Buchstaben, Ziffern, `_` und `-`), über die die anderen auf ihn verweisen und die sich nie ändert, und einen `type` aus diesem Katalog. `name` ist das, was der Editor anzeigt, und lässt sich frei ändern. Ihre Reihenfolge spielt keine Rolle.
- Ein Eingang nennt, was ihn speist: den Namen eines Knotens (seinen ersten Ausgang) oder `name.output` für einen anderen seiner Ausgänge. Ein weggelassener optionaler Eingang steht für das, was der Katalog angibt; ein weggelassener Pflichteingang lässt den Knoten scheitern, und alles, was auf ihn folgt.
- Weggelassene Einstellungen nehmen ihren Standardwert an; eine Zahl außerhalb des Bereichs einer Einstellung wird mit einer Warnung in ihn zurückgeholt.
- Positionen (Punkte, Kurven) sind Anteile der Seite des Terrains, von 0 (Westen, Norden) bis 1 (Osten, Süden). Abstände, Breiten und Höhen werden in Blöcken angegeben, ein Block ist ein Meter. Höhen sind absolut: Das Meer liegt auf dem Meeresspiegel der Welt (62, sofern die Karte nichts anderes sagt), und Minecraft baut von y −64 bis 320. Eine Karte von 16k misst 16384 Blöcke pro Seite.
- Ein `output.map`-Knoten, der Map Output, sagt, was die Karte bekommt: ihre Höhe und, wenn gewünscht, ihr Wasser, ihre Albedo, ihr Gelände, ihr Biom, ihre Temperatur, ihre Feuchte, ihre Vegetation, ihre Höhlen, Ebenen und jede beliebige Maske (`mask.<name>`). Jeder leer gelassene Eingang behält, was die Karte hat, wie es der Katalog angibt.
- Anschlüsse haben Typen: Höhe (Blöcke), Maske (0 bis 1), Farbe, Vektor, Gelände und Biom. Eine Höhe und eine Maske speisen einander, wie sie sind; eine Farbe speist eine Zahl über ihre Helligkeit, eine Zahl speist eine Farbe als Grau; ein Gelände oder ein Biom speist nur seinen eigenen Typ.
- Eine als steuerbar markierte Einstellung kann einem Feld folgen: Verbinde eine Höhe oder eine Maske mit dem Eingang `@<setting>`, und jede Stelle nimmt den Wert an, den das Feld dort hat.
- Simulationen (Erosion, Niederschlag, Feuchte…) arbeiten über das ganze Terrain in der Auflösung der Simulationen; feinere Ansichten davon übernehmen die Veränderung, die sie bewirkt haben.
- Ein weggelassener Seed wird aus der ID des Knotens abgeleitet, sodass zwei Knoten einander nie wiederholen; `terrain.seed` ändert sie alle.
- Ein Verbundknoten ist ein Knoten, der einen Graphen enthält: `massif:<name>` (mit Massif ausgeliefert, etwa `massif:mountain`) oder `project:<name>` (unter den `components` des Dokuments definiert, jeder mit seinem `label`, seinen `inputs`, `outputs`, freigegebenen Einstellungen `exposed` und `nodes`; im Inneren bezeichnet `in.<name>` seinen Eingang). Seine `params` sind die Einstellungen, die er freigibt. `"bypass": true` lässt einen Knoten aus; was er speist, nimmt dann seinen ersten Eingang.
- `frames` fassen Knoten unter einem Titel und einer Farbe (`#rrggbb`) zusammen und lassen sich verschachteln (`parent`); sie ändern das Terrain nie.
- `massif-cli terrain validate graph.json` sagt, was falsch ist, jeden Fehler mit seinem Pfad (`nodes.hills.params.hieght`) und dem Namen, der vermutlich gemeint war. `massif-cli terrain patch` ändert einen Graphen Schritt für Schritt: `add`, `set`, `link`, `unlink`, `remove`, `rename` (der angezeigte Name), `bypass`, `frame`, `unframe`, `group` (Knoten in einen neuen Verbundknoten), `ungroup`, `expose`, `unexpose`, `inside` (Schritte innerhalb eines Verbundknotens), `port`, `unport`, `output`, `unoutput` (die Eingänge und Ausgänge eines Verbundknotens), `fork` (eine bearbeitbare Kopie eines ausgelieferten Verbundknotens) oder ein JSON Patch.

## Anschlüsse {#sockets}

| Typ | Trägt | Speist |
|---|---|---|
| `height` | Höhen des Bodens, in Blöcken. | `height`, `mask`, `color` |
| `mask` | Einen Wert von 0 bis 1 an jeder Stelle: wo etwas ist, und wie viel. | `height`, `mask`, `color` |
| `color` | Eine Farbe an jeder Stelle. | `height`, `mask`, `color` |
| `vector` | Eine Richtung und ihre Stärke an jeder Stelle: Wind, die Richtung, in die Wasser fließt. | `vector` |
| `terrain` | Ein Gelände (das Blockmaterial) an jeder Stelle. | `terrain` |
| `biome` | Ein Biom des Spiels an jeder Stelle. | `biome` |
| `layer` | Eine gemalte Ebene der Welt an jeder Stelle (Bodenbedeckung, Objekte, Einschlüsse, Höhlen, Anmerkungen), und wie stark. | `layer` |
| `points` | Wo Dinge stehen: Punkte mit eigener Drehung, Skalierung, Sorte und eigenen Zahlen. | `points` |
| `splines` | Linien durch das Terrain: Straßen, Flüsse, Mauern, jede mit einer Breite und einer Sorte. | `splines` |
| `footprints` | Der Boden, den Dinge einnehmen: Rechtecke aus Säulen, mit der Seite, der sie zugewandt sind, und ihrem Eingang. | `footprints` |
| `instances` | Was dort steht: ein Gebäude aus einem Pack, eine Struktur des Spiels, ein Objekt, jeweils platziert und gedreht. | `instances` |
| `density` | Ein Feld über das Volumen, negativ im Inneren der Materie: Höhlen, Bögen, Überhänge. | `density` |

## Eingänge {#inputs}

### Karte — `input.map` {#map--inputmap}

Die Karte, wie sie ist: ihr Boden, ihr Wasser, ihre Gelände und Biome, neu gelesen, sobald sich die Karte ändert. Geh von der Karte aus, die du gemalt oder importiert hast: Lass Erosion über sie laufen, lege Flüsse in ihre Täler, färbe sie nach ihrem Relief, behalte ihre Gelände dort, wo eine Maske es sagt. Wasser ist 1, wo Wasser über dem Boden steht, Level die Wasseroberfläche. Die Ebenen, die der Graph selbst schreibt, bleiben außen vor.

Er liest die Karte, wie sie ist, und folgt ihr, wenn sie sich ändert.

Ausgänge:

- `height` (Höhe) — Die Höhe des Bodens.
- `water` (Maske) — 1, wo Wasser über dem Boden steht.
- `level` (Höhe) — Die Wasseroberfläche, wo Wasser ist, sonst die des Bodens.
- `terrain` (Gelände) — Das Gelände jeder Säule.
- `biome` (Biom) — Das Biom jeder Säule.
- `color` (Farbe) — Die Farben der Gelände.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "map": { "type": "input.map" },
    "out": { "type": "output.map", "inputs": { "height": "map" } }
  }
}
```

### Heightmap — `input.heightmap` {#heightmap--inputheightmap}

Ein Höhenkartenbild, in Relief verwandelt: Schwarz bei Niedrig, Weiß bei Hoch, über ein Rechteck des Terrains gelegt. Wähle die Datei (PNG, TIFF, JPEG, BMP, OpenEXR oder ein quadratisches RAW aus 16-Bit-Samples; 16-Bit-Grautöne und EXR-Gleitkommazahlen behalten ihre Genauigkeit, der niedrigste Wert eines EXR wird Schwarz und sein höchster Weiß), dann, wo sie liegt: X, Z, Breite und Tiefe als Anteile des Terrains, Drehung, und wie ihre Form eingepasst wird. Außerhalb ist das Relief Niedrig (oder das Bild wiederholt sich, wenn Tile an ist); der Ausgang Maske sagt, wo das Bild liegt, und blendet über Edge fade aus, um mehrere Höhenkarten oder eine Höhenkarte mit einem erzeugten Relief zu verschmelzen.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Ausgänge:

- `height` (Höhe) — Das Relief, das das Bild ergibt.
- `mask` (Maske) — 1, wo das Bild liegt, an seinen Rändern ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `file` | Datei | — | .png, .tif, .tiff, .jpg, .jpeg, .bmp, .raw, .r16, .exr | Die Höhenkarte: ein Bild (16-Bit-Grautöne behalten ihre Genauigkeit), ein OpenEXR aus Gleitkommazahlen (sein niedrigster Wert Schwarz, sein höchster Weiß) oder ein quadratisches RAW aus 16-Bit-Samples. |
| `low` | Zahl | 40 | -2048 bis 4096 Blöcke | Die Höhe, für die Schwarz steht, in Blöcken. Meist -64 bis 320. |
| `high` | Zahl | 200 | -2048 bis 4096 Blöcke | Die Höhe, für die Weiß steht, in Blöcken. Meist -64 bis 320. |
| `x` | Zahl | 0 | -4 bis 4 Anteil der Terrainseite | Wo der Westrand des Bildes liegt, als Anteil des Terrains. Als Anteil der Terrainseite. Meist -0.5 bis 1.5. |
| `z` | Zahl | 0 | -4 bis 4 Anteil der Terrainseite | Wo der Nordrand des Bildes liegt, als Anteil des Terrains. Als Anteil der Terrainseite. Meist -0.5 bis 1.5. |
| `width` | Zahl | 1 | 0.001 bis 16 Anteil der Terrainseite | Wie breit das Bild ist, als Anteil des Terrains. Als Anteil der Terrainseite. Meist 0.01 bis 2. |
| `depth` | Zahl | 1 | 0.001 bis 16 Anteil der Terrainseite | Wie tief (von Nord nach Süd) das Bild ist, als Anteil des Terrains. Als Anteil der Terrainseite. Meist 0.01 bis 2. |
| `rotation` | Zahl | 0 | -180 bis 180 Grad | Wie weit das Bild um seine Mitte gedreht ist, in Grad. |
| `fit` | Auswahl | `stretch` | `stretch`, `contain`, `cover` | Wie die Form des Bildes auf die des Rechtecks trifft. `stretch`: Das Bild füllt das Rechteck, gestreckt, wenn seine Form abweicht. `contain`: Das ganze Bild im Rechteck, seine Form bleibt erhalten. `cover`: Das Rechteck gefüllt, die Form des Bildes erhalten, seine Ränder abgeschnitten. |
| `edge` | Zahl | 0 | 0 bis 16000 Blöcke | Wie weit innerhalb seiner Ränder die Maske des Bildes ausblendet, in Blöcken. Meist 0 bis 1000. |
| `tile` | Wahrheitswert | false |  | Das Bild über sein Rechteck hinaus wiederholen. |
| `invert` | Wahrheitswert | false |  | Weiß als niedrig und Schwarz als hoch lesen. |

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

Ein Bild, als Maske gelesen (einer seiner Kanäle, über einen Bereich) und als Farben: eine Temperatur- oder Niederschlagskarte, eine gemalte Maske, eine Satelliten-Farbkarte. Wähle die Datei und wo sie liegt, wie bei einer Höhenkarte. Channel wählt, welcher seiner Werte zur Maske wird, Niedrig und Hoch die Werte, die als 0 und 1 gelesen werden (eine Temperaturkarte, die von −30 bis 45 °C gespeichert ist, wird mit Niedrig −30 und Hoch 45 zu einer Temperaturmaske). Der Ausgang Farbe liefert seine Farben, für die Albedo des Map Output.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Ausgänge:

- `mask` (Maske) — Der gelesene Kanal, von 0 bis 1.
- `color` (Farbe) — Die Farben des Bildes.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `file` | Datei | — | .png, .tif, .tiff, .jpg, .jpeg, .bmp, .exr | Das Bild: eine Klimakarte, eine gemalte Maske, eine Farbkarte. |
| `channel` | Auswahl | `luminance` | `luminance`, `red`, `green`, `blue`, `alpha` | Welcher der Werte des Bildes die Maske bildet. `luminance`: Die Helligkeit des Bildes. `red`: Der Rotkanal. `green`: Der Grünkanal. `blue`: Der Blaukanal. `alpha`: Der Alphakanal (Deckkraft). |
| `low` | Zahl | 0 | -1000 bis 1000 | Der Wert, der als 0 gelesen wird. Meist 0 bis 1. |
| `high` | Zahl | 1 | -1000 bis 1000 | Der Wert, der als 1 gelesen wird. Meist 0 bis 1. |
| `invert` | Wahrheitswert | false |  | Die Maske umkehren. |
| `x` | Zahl | 0 | -4 bis 4 Anteil der Terrainseite | Wo der Westrand des Bildes liegt, als Anteil des Terrains. Als Anteil der Terrainseite. Meist -0.5 bis 1.5. |
| `z` | Zahl | 0 | -4 bis 4 Anteil der Terrainseite | Wo der Nordrand des Bildes liegt, als Anteil des Terrains. Als Anteil der Terrainseite. Meist -0.5 bis 1.5. |
| `width` | Zahl | 1 | 0.001 bis 16 Anteil der Terrainseite | Wie breit das Bild ist, als Anteil des Terrains. Als Anteil der Terrainseite. Meist 0.01 bis 2. |
| `depth` | Zahl | 1 | 0.001 bis 16 Anteil der Terrainseite | Wie tief (von Nord nach Süd) das Bild ist, als Anteil des Terrains. Als Anteil der Terrainseite. Meist 0.01 bis 2. |
| `rotation` | Zahl | 0 | -180 bis 180 Grad | Wie weit das Bild um seine Mitte gedreht ist, in Grad. |
| `fit` | Auswahl | `stretch` | `stretch`, `contain`, `cover` | Wie die Form des Bildes auf die des Rechtecks trifft. `stretch`: Das Bild füllt das Rechteck, gestreckt, wenn seine Form abweicht. `contain`: Das ganze Bild im Rechteck, seine Form bleibt erhalten. `cover`: Das Rechteck gefüllt, die Form des Bildes erhalten, seine Ränder abgeschnitten. |
| `tile` | Wahrheitswert | false |  | Das Bild über sein Rechteck hinaus wiederholen. |
| `outside` | Zahl | 0 | 0 bis 1 | Der Wert der Maske außerhalb des Bildes. |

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

Eine eingebrachte Welt (die .world von WorldPainter, die .massif von Massif): ihre Oberfläche, ihr Wasser und ihre Farben. Path ist die Datei der Welt; Einpassen streckt sie über das Terrain oder legt sie in ihren eigenen Blöcken hin. Niedrig und Hoch sind die Höhen, für die Schwarz und Weiß einer Höhenkarte stehen (Heightmap liest diese besser).

Eine Simulation: Sie arbeitet über das ganze Terrain in der Auflösung der Simulationen.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Ausgänge:

- `height` (Höhe) — Die Oberfläche der Welt.
- `water` (Maske) — Wo Wasser steht.
- `colour` (Farbe) — Die Farbe ihres Bodens.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `path` | Datei | — | .world, .massif, .png, .r16, .r32 | Die Datei. |
| `low` | Zahl | 40 | -4096 bis 4096 Blöcke | Die Höhe, für die Schwarz steht. In Blöcken. |
| `high` | Zahl | 220 | -4096 bis 4096 Blöcke | Die Höhe, für die Weiß steht. In Blöcken. |
| `fit` | Wahrheitswert | true |  | Über das Terrain gestreckt oder in ihren eigenen Blöcken. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "file_input": { "type": "legacy.file_input", "params": { "path": "heightmap.png" } },
    "out": { "type": "output.map", "inputs": { "height": "file_input" } }
  }
}
```

## Grundformen {#primitives}

### Konstante — `pattern.constant` {#constant--patternconstant}

Überall dieselbe Höhe. Ein flacher Boden auf einer Höhe: ein Anfang, auf dem man aufbaut, oder eine Ebene, die man mit einem anderen Relief kombiniert.

Ausgänge:

- `height` (Höhe) — Die Höhe, überall.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `value` | Zahl | 64 | -2048 bis 4096 Blöcke | Die Höhe des Bodens überall, in Blöcken. Meist -64 bis 320. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "constant": { "type": "pattern.constant" },
    "out": { "type": "output.map", "inputs": { "height": "constant" } }
  }
}
```

### Rauschen — `noise.fbm` {#noise--noisefbm}

Fraktales Rauschen: Relief in jedem Maßstab, von den größten Formen bis zum feinen Detail. Die Grundlage der meisten Landschaften. Maßstab ist die Größe der größten Formen; jede Oktave fügt Detail hinzu, halb so groß (Lakunarität) und schwächer (Rauheit). Wellig ergibt Hügel, Gratig Bergkämme, Billowy runde Kuppen. Höhe ist der Abstand zwischen den tiefsten und den höchsten Punkten, Basis die Höhe der tiefsten.

Ausgänge:

- `height` (Höhe) — Das Relief, von Basis bis Basis + Höhe.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `style` | Auswahl | `fbm` | `fbm`, `ridged`, `billow` | Wie sich die Oktaven summieren. `fbm`: Oktaven addiert: sanfte Hügel und Täler. `ridged`: Oktaven zu scharfen Graten gefaltet, mit feineren Graten, die sich dort verzweigen, wo die gröberen hoch sind: Gebirgsketten. `billow`: Oktaven andersherum gefaltet: bauschige, runde Kuppen mit Falten dazwischen. |
| `scale` | Zahl | 1000 | 2 bis 65536 Blöcke | Blöcke quer über die größten Formen. Meist 16 bis 8000. |
| `height` | Zahl | 200 | 0 bis 4096 Blöcke | Wie weit die tiefsten und die höchsten Punkte auseinanderliegen, in Blöcken. Meist 0 bis 1000. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 40 | -2048 bis 4096 Blöcke | Die Höhe der tiefsten Punkte, in Blöcken. Meist -64 bis 320. Ein mit dem Eingang `@base` verbundenes Feld steuert sie Stelle für Stelle. |
| `octaves` | Ganzzahl | 8 | 1 bis 16 | Addierte Oktaven: Jede fügt doppelt so feines Detail hinzu. |
| `roughness` | Zahl | 0.5 | 0.05 bis 0.95 | Wie stark jede Oktave im Vergleich zur vorigen ist: höher heißt rauer. |
| `lacunarity` | Zahl | 2 | 1.2 bis 4 | Wie viel feiner jede Oktave als die vorige ist. |
| `offset_x` | Zahl | 0 | -1000000 bis 1000000 Blöcke | Verschiebt das Rauschen nach Osten, in Blöcken. Meist -10000 bis 10000. |
| `offset_z` | Zahl | 0 | -1000000 bis 1000000 Blöcke | Verschiebt das Rauschen nach Süden, in Blöcken. Meist -10000 bis 10000. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "fbm": { "type": "noise.fbm" },
    "out": { "type": "output.map", "inputs": { "height": "fbm" } }
  }
}
```

### Eroded noise — `noise.eroded` {#eroded-noise--noiseeroded}

Fraktales Rauschen, dessen feines Detail an Hängen verblasst und sich auf Höhen sammelt: glatte Flanken, verzweigte Täler, das Aussehen eines erodierten Reliefs, ohne es zu simulieren. Jede Oktave wird dort abgeschwächt, wo die gröberen geneigt sind (nach Iñigo Quilez), sodass Hänge glatt bleiben und das Detail auf Graten und in Mulden bleibt. Erosion gibt an, wie stark. Eine schnelle Grundlage für Hügel und alte Berge, oder eine Maske, die der Struktur des Reliefs folgt.

Ausgänge:

- `height` (Höhe) — Das Relief, von Basis bis Basis + Höhe.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `scale` | Zahl | 1200 | 2 bis 65536 Blöcke | Blöcke quer über die größten Formen. Meist 16 bis 8000. |
| `height` | Zahl | 120 | 0 bis 4096 Blöcke | Wie weit die tiefsten und die höchsten Punkte auseinanderliegen, in Blöcken. Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 62 | -2048 bis 4096 Blöcke | Die Höhe der tiefsten Punkte, in Blöcken. Meist -64 bis 320. Ein mit dem Eingang `@base` verbundenes Feld steuert sie Stelle für Stelle. |
| `erosion` | Zahl | 1.5 | 0 bis 6 | Wie stark Hänge die feineren Oktaven glätten. |
| `roughness` | Zahl | 0.5 | 0.05 bis 0.95 | Wie stark jede Oktave im Vergleich zur vorigen ist. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "eroded": { "type": "noise.eroded" },
    "out": { "type": "output.map", "inputs": { "height": "eroded" } }
  }
}
```

### Zellen — `noise.cells` {#cells--noisecells}

Zellrauschen (Voronoi): Punkte, einer pro Zelle verstreut, und ein Wert, der davon abhängt, wo eine Probe zwischen ihnen liegt — Gruben, Polster, Grate entlang der Ränder oder ein Mosaik. Maßstab ist der Abstand zwischen den Punkten, Streuung, wie weit sie von einem Raster abweichen. Abstand ergibt runde Gruben um die Punkte, Kanten Grate zwischen den Zellen (getrockneter Schlamm, rissiger Fels), Zellen ein Mosaik aus flachen Stücken (Terrassen, Felder). Höhe und Basis legen das Ergebnis in Blöcken fest; für eine Maske 1 und 0.

Ausgänge:

- `height` (Höhe) — Die Zellen, von Basis bis Basis + Höhe.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `mode` | Auswahl | `edges` | `f1`, `f2`, `edges`, `cells` | Welchen Wert eine Probe annimmt. `f1`: Abstand zum nächsten Punkt: runde Gruben um jeden Punkt, hoch dazwischen. `f2`: Abstand zum zweitnächsten Punkt: weiche, kissenartige Zellen. `edges`: Wie weit vom Rand zwischen zwei Zellen entfernt: Grate entlang der Ränder (Risse, wenn umgekehrt). `cells`: Ein Wert pro Zelle: ein Mosaik aus flachen Stücken. |
| `scale` | Zahl | 300 | 2 bis 65536 Blöcke | Wie weit die Punkte auseinanderliegen, in Blöcken. Meist 8 bis 4000. |
| `jitter` | Zahl | 0.9 | 0 bis 1 | Wie weit die Punkte von einem Raster abweichen. |
| `height` | Zahl | 1 | -4096 bis 4096 Blöcke | Wie weit der niedrigste und der höchste Wert auseinanderliegen (1 für eine Maske). In Blöcken. Meist 0 bis 200. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 0 | -2048 bis 4096 Blöcke | Der niedrigste Wert (0 für eine Maske). In Blöcken. Meist -64 bis 320. Ein mit dem Eingang `@base` verbundenes Feld steuert sie Stelle für Stelle. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "cells": { "type": "noise.cells" },
    "out": { "type": "output.map", "inputs": { "height": "cells" } }
  }
}
```

### Verlauf — `pattern.gradient` {#gradient--patterngradient}

Ein Wert, der von einem Punkt zu einem anderen ansteigt, geradlinig oder um den ersten herum: ein Relief kippen, eine Maske zu einer Küste hin ausblenden, eine Kuppel anheben. Setze die beiden Enden im Betrachter: Der Wert ist 0 am ersten und 1 am zweiten (Radial: 0 am ersten, 1 im Abstand des zweiten von ihm), geformt durch das Profile; Höhe und Basis legen ihn in Blöcken fest. Multipliziere ein Relief damit, um es auslaufen zu lassen, oder addiere es, um Land zum Meer hin zu neigen.

Ausgänge:

- `value` (Maske) — Von Basis am ersten Punkt bis Basis + Höhe am zweiten.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `kind` | Auswahl | `linear` | `linear`, `radial` | Geradlinig oder um den ersten Punkt herum. `linear`: Vom ersten Punkt zum zweiten, geradlinig. `radial`: Vom ersten Punkt nach außen, 1 erreichend im Abstand des zweiten. |
| `ends` | Punkte | keine | bis zu 2; jeweils `x`, `z` | Wo der Wert 0 ist, dann wo er 1 ist, im Betrachter gesetzt. |
| `profile` | Profil | `[[0.0,0.0],[1.0,1.0]]` |  | Wie der Wert vom ersten Punkt (links) zum zweiten (rechts) ansteigt. |
| `height` | Zahl | 1 | -4096 bis 4096 Blöcke | Der Wert am zweiten Punkt, über Basis (1 für eine Maske). In Blöcken. Meist -200 bis 200. |
| `base` | Zahl | 0 | -2048 bis 4096 Blöcke | Der Wert am ersten Punkt (0 für eine Maske). In Blöcken. Meist -64 bis 320. |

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

### Form — `pattern.shape` {#shape--patternshape}

Eine geometrische Form als Maske: eine Scheibe, ein Quadrat, ein Polygon oder ein Stern, ihr Rand so weich wie gewünscht. Setze ihre Mitte im Betrachter; Radius ist ihre Größe, Softness, wie weit ihr Rand ausblendet (0 scharf), Winkel dreht sie. Nutze sie, um etwas auf einen Bereich zu beschränken, eine Plattform anzuheben oder eine kraterartige Mulde auszuheben.

Ausgänge:

- `mask` (Maske) — 1 innerhalb der Form, 0 außerhalb.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `shape` | Auswahl | `circle` | `circle`, `square`, `polygon`, `star` | Die Form. `circle`: Eine Scheibe. `square`: Ein Quadrat, um Winkel gedreht. `polygon`: Ein regelmäßiges Polygon mit Sides Seiten. `star`: Ein Stern mit Sides Zacken. |
| `center` | Punkte | keine | bis zu 1; jeweils `x`, `z` | Wo die Mitte der Form liegt, im Betrachter gesetzt. |
| `radius` | Zahl | 1000 | 1 bis 65536 Blöcke | Wie weit die Form von ihrer Mitte reicht, in Blöcken. Meist 10 bis 8000. |
| `softness` | Zahl | 200 | 0 bis 16000 Blöcke | Wie weit der Rand ausblendet, in Blöcken. Meist 0 bis 2000. |
| `sides` | Ganzzahl | 6 | 3 bis 32 | Wie viele Seiten (oder Zacken) ein Polygon (oder ein Stern) hat. |
| `angle` | Zahl | 0 | -180 bis 180 Grad | Wie weit die Form gedreht ist, in Grad. |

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

### Felsen (1.2) — `legacy.rocks` {#rocks-12--legacyrocks}

Felsiges Detail um 0, das man zu einem Relief addiert. Maßstab ist die Größe der Felsen, Höhe, wie hoch sie aufragen, Schärfe reicht von runden Findlingen (0) bis zu scharfen Klippen (1). Addiere es mit Überblenden zu einem Relief.

Eine Simulation: Sie arbeitet über das ganze Terrain in der Auflösung der Simulationen.

Ausgänge:

- `out` (Höhe) — Die Felsen, um 0.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `scale` | Zahl | 90 | 2 bis 8000 Blöcke | Die Größe der Felsen. In Blöcken. |
| `height` | Zahl | 12 | 0 bis 1000 Blöcke | Wie hoch sie aufragen. In Blöcken. |
| `sharpness` | Zahl | 0.6 | 0 bis 1 | Von runden Findlingen (0) bis zu scharfen Klippen (1). |
| `seed` | Ganzzahl | 10 | 0 bis 4294967295 | Ein anderer Seed platziert sie anders. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rocks" } },
    "rocks": { "type": "legacy.rocks" }
  }
}
```

## Formen {#shapes}

### Berg — `mountain.single` {#mountain--mountainsingle}

Ein Berg in der Mitte des Terrains, ein Gipfel mit Graten, die seine Flanken hinablaufen: leicht, schnell und eine Grundlage für Erosion. Maßstab ist, wie breit der Berg an seinem Fuß ist, Höhe, wie hoch sein Gipfel aufragt; Stil gibt ihm seinen Charakter und Bulk, wie massig er ist. Er steht in der Mitte des Terrains und steigt von 0 an: Verschiebe, drehe und kopiere ihn mit Transformieren, setze mehrere nebeneinander mit Kombinieren (Max), und gib ihm seine Täler mit Erosion. Reduce details lässt das feinste Relief weg, für eine schnellere Vorschau oder damit die Erosion es erzeugt.

Ausgänge:

- `height` (Höhe) — Der Berg, ab 0 an seinem Fuß.
- `mask` (Maske) — 1 auf dem Berg, bis zu seinem Fuß auf 0 ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `scale` | Zahl | 1500 | 32 bis 65536 Blöcke | Wie breit der Berg an seinem Fuß ist, in Blöcken. Meist 128 bis 8000. |
| `height` | Zahl | 240 | 0 bis 4096 Blöcke | Wie hoch sein Gipfel aufragt, in Blöcken. Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `style` | Auswahl | `basic` | `basic`, `eroded`, `old`, `alpine`, `strata` | Der Charakter des Bergs. `basic`: Ein Gipfel, von dem Grate hinablaufen. `eroded`: Rinnen zwischen den Graten, wie Wasser sie auswaschen würde. `old`: Abgetragen: eine runde Kuppe und breite Schultern. `alpine`: Scharfe Grate und steile Wände um einen spitzen Gipfel. `strata`: In Gesteinsschichten gelegt: Absätze entlang seiner Flanken. |
| `bulk` | Auswahl | `medium` | `low`, `medium`, `high` | Wie massig er ist, von einem schlanken Gipfel bis zu einem breiten Massiv. `low`: Ein schlanker Gipfel: Die Flanken fallen vom Gipfel ab. `medium`: Dazwischen. `high`: Ein massiger Berg: hoch bis an seine Ränder. |
| `reduce_details` | Wahrheitswert | false |  | Lässt das feinste Relief weg: schneller und glatter, damit die Erosion darauf arbeiten kann. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "single" } },
    "single": { "type": "mountain.single" }
  }
}
```

### Alpine mountains — `mountain.alpine` {#alpine-mountains--mountainalpine}

Junge, scharfe Berge: pyramidenförmige Gipfel, messerscharfe Grate und tiefe Täler, wie die Alpen oder der Himalaya. Berge über einem Bereich: Gipfel, etwa Peak spacing voneinander entfernt, durch Grate verbunden, Täler dazwischen und das Relief der Größe Detail size auf ihren Hängen. Verbinde eine Maske mit Bereich, um zu sagen, wo sie stehen (ein gemalter Bereich, das Land einer Küstenlinie), oder lass Bedeckung sie verteilen. Höhe ist die Höhe der Gipfel über Basis; das Profile formt das Massiv von seinen Rändern bis zu seinem Herzen. Lass danach Erosion laufen, für Täler, die vom Wasser ausgegraben sind.

Eingänge:

- `area` (Maske, optional) — Wo die Berge stehen, von 0 bis 1 (wo Bedeckung es sagt, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Die Berge über Basis.
- `mask` (Maske) — 1 auf den Bergen, bis zu ihrem Fuß auf 0 ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `height` | Zahl | 220 | 0 bis 4096 Blöcke | Wie hoch die Gipfel über Basis aufragen, in Blöcken (eine Minecraft-Welt endet bei 320, sofern kein Datenpaket sie anhebt). Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens am Fuß der Berge, in Blöcken (0, um sie zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `peak_spacing` | Zahl | 500 | 64 bis 16000 Blöcke | Wie weit die Gipfel auseinanderstehen, in Blöcken. Meist 200 bis 4000. |
| `coverage` | Zahl | 0.55 | 0 bis 1 | Wie viel des Terrains die Berge bedecken, wenn Bereich nicht verbunden ist. |
| `profile` | Profil | `[[0.0,0.0],[0.3,0.08],[0.65,0.5],[1.0,1.0]]` |  | Die Form der Flanken, vom Fuß (links) bis zum Grat (rechts). |
| `sharpness` | Zahl | 0.8 | 0 bis 1 | 0 ergibt runde Grate und sanfte Täler, 1 messerscharfe Grate. |
| `roughness` | Zahl | 0.55 | 0 bis 1 | Wie viel kleines Relief die Hänge tragen. |
| `detail` | Zahl | 160 | 16 bis 8000 Blöcke | Die Größe des größten Reliefs auf den Hängen (Grate, Rinnen), in Blöcken. Meist 32 bis 2000. |
| `warp` | Zahl | 0.35 | 0 bis 1 | Wie weit die Linien der Berge von der Geraden abweichen. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "alpine": { "type": "mountain.alpine" },
    "out": { "type": "output.map", "inputs": { "height": "alpine" } }
  }
}
```

### Rounded mountains — `mountain.rounded` {#rounded-mountains--mountainrounded}

Alte, abgetragene Berge: runde Gipfel, breite Schultern und sanfte Täler, wie die Appalachen oder die Vogesen. Berge über einem Bereich: Gipfel, etwa Peak spacing voneinander entfernt, durch Grate verbunden, Täler dazwischen und das Relief der Größe Detail size auf ihren Hängen. Verbinde eine Maske mit Bereich, um zu sagen, wo sie stehen (ein gemalter Bereich, das Land einer Küstenlinie), oder lass Bedeckung sie verteilen. Höhe ist die Höhe der Gipfel über Basis; das Profile formt das Massiv von seinen Rändern bis zu seinem Herzen. Lass danach Erosion laufen, für Täler, die vom Wasser ausgegraben sind.

Eingänge:

- `area` (Maske, optional) — Wo die Berge stehen, von 0 bis 1 (wo Bedeckung es sagt, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Die Berge über Basis.
- `mask` (Maske) — 1 auf den Bergen, bis zu ihrem Fuß auf 0 ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `height` | Zahl | 120 | 0 bis 4096 Blöcke | Wie hoch die Gipfel über Basis aufragen, in Blöcken (eine Minecraft-Welt endet bei 320, sofern kein Datenpaket sie anhebt). Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens am Fuß der Berge, in Blöcken (0, um sie zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `peak_spacing` | Zahl | 800 | 64 bis 16000 Blöcke | Wie weit die Gipfel auseinanderstehen, in Blöcken. Meist 200 bis 6000. |
| `coverage` | Zahl | 0.6 | 0 bis 1 | Wie viel des Terrains die Berge bedecken, wenn Bereich nicht verbunden ist. |
| `profile` | Profil | `[[0.0,0.0],[0.3,0.3],[0.7,0.82],[1.0,1.0]]` |  | Die Form der Flanken, vom Fuß (links) bis zum Grat (rechts). |
| `sharpness` | Zahl | 0.12 | 0 bis 1 | 0 ergibt runde Grate und sanfte Täler, 1 messerscharfe Grate. |
| `roughness` | Zahl | 0.4 | 0 bis 1 | Wie viel kleines Relief die Hänge tragen. |
| `detail` | Zahl | 260 | 16 bis 8000 Blöcke | Die Größe des größten Reliefs auf den Hängen (Grate, Rinnen), in Blöcken. Meist 32 bis 2000. |
| `warp` | Zahl | 0.35 | 0 bis 1 | Wie weit die Linien der Berge von der Geraden abweichen. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rounded" } },
    "rounded": { "type": "mountain.rounded" }
  }
}
```

### Gebirge — `mountain.range` {#mountain-range--mountainrange}

Ein Gebirge entlang einer auf das Terrain gezeichneten Linie: ein Kamm aus Gipfeln und Sätteln, mit Seitengraten, die bis zu seinem Fuß hinablaufen. Zeichne die Spine im Betrachter: Der Kamm folgt ihr, Gipfel etwa Peak spacing voneinander entfernt mit Sätteln dazwischen (Saddles: wie tief), und Seitengrate (Spurs) laufen alle Spur spacing die Flanken hinab, mit Tälern dazwischen. Breite ist die Breite des Gebirges von Fuß zu Fuß; jeder Punkt der Spine kann es dort höher oder breiter machen. Asymmetry macht eine Seite steiler (positiv: die linke in Laufrichtung der Spine). Kombiniere es mit einer Küstenlinie oder einer Ebene über Max, oder Hinzufügen mit Basis 0.

Ausgänge:

- `height` (Höhe) — Das Gebirge über Basis.
- `mask` (Maske) — 1 auf den Bergen, bis zu ihrem Fuß auf 0 ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `spine` | Kurve | keine | jeweils `x`, `z`, `height`, `width` | Die Linie, der der Kamm folgt, im Betrachter gezeichnet; jeder Punkt kann das Gebirge dort höher oder breiter machen. |
| `height` | Zahl | 230 | 0 bis 4096 Blöcke | Wie hoch die Gipfel über Basis aufragen, in Blöcken (eine Minecraft-Welt endet bei 320, sofern kein Datenpaket sie anhebt). Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens am Fuß der Berge, in Blöcken (0, um sie zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `width` | Zahl | 1800 | 64 bis 32000 Blöcke | Wie breit das Gebirge von Fuß zu Fuß ist, in Blöcken. Meist 300 bis 10000. |
| `profile` | Profil | `[[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]` |  | Die Form der Flanken, vom Fuß (links) bis zum Kamm (rechts). |
| `peak_spacing` | Zahl | 450 | 32 bis 16000 Blöcke | Wie weit die Gipfel entlang des Kamms auseinanderstehen, in Blöcken. Meist 100 bis 4000. |
| `saddles` | Zahl | 0.45 | 0 bis 1 | Wie tief der Kamm zwischen den Gipfeln absinkt. |
| `spurs` | Zahl | 0.6 | 0 bis 1 | Wie stark Seitengrate die Flanken hinablaufen, mit Tälern dazwischen. |
| `spur_spacing` | Zahl | 260 | 32 bis 8000 Blöcke | Wie weit die Seitengrate auseinanderliegen, in Blöcken. Meist 100 bis 2000. |
| `asymmetry` | Zahl | 0 | -1 bis 1 | Macht eine Flanke breiter und sanfter, die andere steiler: positiv verbreitert die linke Seite in Laufrichtung der Spine. |
| `sharpness` | Zahl | 0.75 | 0 bis 1 | 0 ergibt runde Grate und sanfte Täler, 1 messerscharfe Grate. |
| `roughness` | Zahl | 0.5 | 0 bis 1 | Wie viel kleines Relief die Hänge tragen. |
| `detail` | Zahl | 150 | 16 bis 8000 Blöcke | Die Größe des größten Reliefs auf den Hängen (Grate, Rinnen), in Blöcken. Meist 32 bis 2000. |
| `warp` | Zahl | 0.35 | 0 bis 1 | Wie weit die Linien der Berge von der Geraden abweichen. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "range" } },
    "range": { "type": "mountain.range", "params": { "spine": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Gipfel — `mountain.peaks` {#peaks--mountainpeaks}

Von Hand gesetzte Gipfel, jeder mit eigener Höhe und Reichweite: Hörner mit Graten (Arêtes), die von der Spitze hinablaufen. Setze die Gipfel im Betrachter; jeder hat seine eigene Höhe und seinen eigenen Radius. Arêtes gibt an, wie viele Hauptgrate von jedem Gipfel hinablaufen (3 oder 4 für ein Horn wie das Matterhorn), Arête strength, wie tief die Wände zwischen ihnen eingeschnitten sind. Wo Gipfel aufeinandertreffen, gewinnt der höhere, mit einem Sattel dazwischen. Füge sie einem Gebirge oder einem Massiv hinzu, für den Berg, den jeder wiedererkennen soll.

Ausgänge:

- `height` (Höhe) — Die Gipfel über Basis.
- `mask` (Maske) — 1 auf den Bergen, bis zu ihrem Fuß auf 0 ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `peaks` | Punkte | keine | bis zu 64; jeweils `x`, `z`, `height`, `radius` | Die Gipfel, im Betrachter gesetzt, jeder mit seiner Höhe und seinem Radius. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens am Fuß der Berge, in Blöcken (0, um sie zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `profile` | Profil | `[[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]` |  | Die Form der Flanken, vom Fuß (links) bis zum Grat (rechts). |
| `aretes` | Ganzzahl | 4 | 2 bis 8 | Wie viele Hauptgrate von jedem Gipfel hinablaufen. |
| `arete_strength` | Zahl | 0.7 | 0 bis 1 | Wie tief die Wände zwischen den Graten ausgehöhlt sind: 0 ein runder Kegel, 1 scharfe Grate über tiefen Karen. |
| `sharpness` | Zahl | 0.8 | 0 bis 1 | 0 ergibt runde Grate und sanfte Täler, 1 messerscharfe Grate. |
| `roughness` | Zahl | 0.5 | 0 bis 1 | Wie viel kleines Relief die Hänge tragen. |
| `detail` | Zahl | 120 | 16 bis 8000 Blöcke | Die Größe des größten Reliefs auf den Hängen (Grate, Rinnen), in Blöcken. Meist 32 bis 2000. |
| `warp` | Zahl | 0.35 | 0 bis 1 | Wie weit die Linien der Berge von der Geraden abweichen. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "peaks" } },
    "peaks": { "type": "mountain.peaks", "params": { "peaks": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Vulkan — `mountain.volcano` {#volcano--mountainvolcano}

Von Hand gesetzte Vulkane: steile Schichtvulkane, breite Schildvulkane, Calderen oder Schlackenkegel, mit einem Krater, Rinnen an ihren Flanken und kleineren Kegeln darauf. Setze jeden Vulkan mit seiner Höhe und seinem Radius im Betrachter. Die Art legt sein Profil fest; Krater ist die Breite des Kraters als Anteil des Radius (die einer Caldera ist breiter), Kratertiefe, wie weit unter dem Rand sein Boden liegt. Rinnen sind die Kanäle, die alte Ströme in die Flanken geschnitten haben; Kegel fügt kleinere Schlote darauf hinzu. Auf einer Insel nimm das Max mit dem Meeresboden.

Ausgänge:

- `height` (Höhe) — Die Vulkane über Basis.
- `mask` (Maske) — 1 auf der Landform, 0 um sie herum.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `volcanoes` | Punkte | keine | bis zu 16; jeweils `x`, `z`, `height`, `radius` | Die Vulkane, im Betrachter gesetzt, jeder mit seiner Höhe und seinem Radius. |
| `kind` | Auswahl | `strato` | `strato`, `shield`, `caldera`, `cinder` | Die Art des Vulkans: sein Profil und sein Krater. `strato`: Steil und konkav, ein kleiner Krater an der Spitze: Fuji, Ätna. `shield`: Breit und sanft, seine Spitze eine weite Kuppel mit einer Grube: Mauna Loa. `caldera`: Ein Vulkan, dessen Spitze eingestürzt ist: ein weiter Krater mit flachem Boden, von Klippen umringt: Crater Lake. `cinder`: Ein kleiner Kegel mit geraden Seiten und einem tiefen Krater. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens ringsum, in Blöcken (0, um es zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `crater` | Zahl | 0.1 | 0 bis 0.6 | Wie breit der Krater ist, als Anteil des Radius (bei einer Caldera mindestens 0.3). |
| `crater_depth` | Zahl | 35 | 0 bis 1024 Blöcke | Wie weit unter dem Rand der Boden des Kraters liegt, in Blöcken. Meist 0 bis 200. |
| `gullies` | Zahl | 0.5 | 0 bis 1 | Wie tief Kanäle die Flanken einschneiden. |
| `gully_count` | Ganzzahl | 14 | 3 bis 96 | Wie viele Kanäle jeden Vulkan hinablaufen. |
| `cones` | Ganzzahl | 3 | 0 bis 16 | Wie viele kleinere Kegel auf den Flanken jedes Vulkans stehen. |
| `roughness` | Zahl | 0.4 | 0 bis 1 | Wie viel kleines Relief es trägt. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "volcano" } },
    "volcano": { "type": "mountain.volcano", "params": { "volcanoes": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Mesas and buttes — `plateau.mesa` {#mesas-and-buttes--plateaumesa}

Tafelländer mit flachen Kuppen, von Klippen zerschnitten: Mesas, einzeln stehende Buttes, gestufte Wände aus Gesteinsschichten, Schutt an ihrem Fuß. Bedeckung ist der Anteil des Bodens, der hoch bleibt, Maßstab die Größe der Mesas: Kleine stehen einzeln als Buttes. Cliff gibt an, wie senkrecht ihre Wände sind, Schichten, wie viele Stufen die Gesteinsbänke darin bilden, Talus, wie weit sich der Schutt an ihrem Fuß ausbreitet. Dissection schneidet Canyons in die Tafelländer. Verbinde eine Maske mit Bereich, um zu sagen, wo sie aufragen.

Eingänge:

- `area` (Maske, optional) — Wo die Tafelländer aufragen, von 0 bis 1 (Bedeckung verteilt sie, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Die Tafelländer über Basis.
- `mask` (Maske) — 1 auf der Landform, 0 um sie herum.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `height` | Zahl | 60 | 0 bis 2048 Blöcke | Wie hoch die Kuppen über Basis stehen, in Blöcken. Meist 0 bis 200. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens ringsum, in Blöcken (0, um es zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `scale` | Zahl | 900 | 32 bis 32000 Blöcke | Die Größe der Mesas, in Blöcken. Meist 100 bis 4000. |
| `coverage` | Zahl | 0.45 | 0 bis 1 | Der Anteil des Bodens, der hoch bleibt. |
| `cliff` | Zahl | 0.85 | 0 bis 1 | Wie senkrecht die Wände sind. |
| `layers` | Ganzzahl | 3 | 0 bis 16 | Wie viele Stufen die Gesteinsbänke in den Wänden bilden. |
| `talus` | Zahl | 0.5 | 0 bis 1 | Wie weit sich der Schutt am Fuß der Wände ausbreitet. |
| `dissection` | Zahl | 0.35 | 0 bis 1 | Wie stark Canyons in die Tafelländer schneiden. |
| `roughness` | Zahl | 0.4 | 0 bis 1 | Wie viel kleines Relief es trägt. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

Ein in das Relief geschnittener Canyon: entlang einer auf das Terrain gezeichneten Linie oder als ein Netz von Canyons, das sich darüber windet, mit flachem Boden und gestuften Wänden. Zeichne den Path im Betrachter für einen einzelnen Canyon (jeder Punkt kann ihn dort tiefer oder breiter machen), oder lass ihn leer für ein Netz von Canyons, Maßstab voneinander entfernt, die sich mit Seitencanyons (Branches) über das Terrain winden. Breite ist die Breite des Canyons an seinem Rand, Floor der Anteil davon, der flacher Grund ist, Stufen, wie viele Absätze die Gesteinsbänke in seinen Wänden bilden. Speise über Höhe ein Plateau ein (einen Knoten Mesas and buttes, eine Konstante).

Eingänge:

- `height` (Höhe, optional) — Das Relief, in das geschnitten wird (ein Boden auf Basis, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Das Relief mit dem hineingeschnittenen Canyon.
- `mask` (Maske) — 1 im Boden des Canyons, seine Wände hinauf ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `path` | Kurve | keine | jeweils `x`, `z`, `depth`, `width` | Der Verlauf des Canyons, im Betrachter gezeichnet; ein Netz, wenn nicht gezeichnet. |
| `depth` | Zahl | 55 | 0 bis 2048 Blöcke | Wie tief der Canyon ist, in Blöcken. Meist 0 bis 200. Ein mit dem Eingang `@depth` verbundenes Feld steuert sie Stelle für Stelle. |
| `width` | Zahl | 260 | 4 bis 16000 Blöcke | Wie breit der Canyon an seinem Rand ist, in Blöcken. Meist 10 bis 2000. |
| `floor` | Zahl | 0.22 | 0 bis 0.95 | Der Anteil der Breite, der flacher Boden ist. |
| `steps` | Ganzzahl | 3 | 0 bis 16 | Wie viele Absätze die Wände bilden. |
| `meander` | Zahl | 0.4 | 0 bis 1 | Wie stark sich der Canyon windet. |
| `scale` | Zahl | 1600 | 64 bis 32000 Blöcke | Wie weit die Canyons eines Netzes auseinanderliegen, in Blöcken. Meist 200 bis 8000. |
| `branches` | Zahl | 0.4 | 0 bis 1 | Wie viele Seitencanyons ein Netz hat. |
| `base` | Zahl | 140 | -2048 bis 4096 Blöcke | Die Höhe des Bodens, in den geschnitten wird, wenn Höhe nicht verbunden ist, in Blöcken. Meist -64 bis 320. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "canyon": { "type": "valley.canyon", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } },
    "out": { "type": "output.map", "inputs": { "height": "canyon" } }
  }
}
```

### Glacial valley — `valley.glacial` {#glacial-valley--valleyglacial}

Ein U-förmiges Tal, das ein Gletscher ausgeschürft hat, entlang einer auf das Terrain gezeichneten Linie: ein breiter, flacher Boden, der zwischen steilen Wänden sanft abfällt. Zeichne den Path im Betrachter (jeder Punkt kann es dort breiter machen). Floor height ist die Höhe seines flachen Bodens am Anfang des Pfads, Drop, wie viel tiefer er am Ende liegt; Breite ist die Breite des Tals von Rand zu Rand, Floor der Anteil davon, der flach ist, Steepness, wie senkrecht seine Wände sind. Schneide es über Höhe in Berge, für ein Tal wie Yosemite oder Lauterbrunnen; ein Boden unter dem Meeresspiegel ergibt einen Fjord.

Eingänge:

- `height` (Höhe, optional) — Das Relief, in das geschnitten wird (ein Boden auf Basis, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Das Relief mit dem ausgeschürften Tal.
- `mask` (Maske) — 1 auf dem Boden des Tals, seine Wände hinauf ausblendend.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `path` | Kurve | keine | jeweils `x`, `z`, `width` | Der Verlauf des Tals, im Betrachter gezeichnet. |
| `floor_height` | Zahl | 75 | -2048 bis 4096 Blöcke | Die Höhe des flachen Talbodens am Anfang des Pfads, in Blöcken. Meist -64 bis 320. Ein mit dem Eingang `@floor_height` verbundenes Feld steuert sie Stelle für Stelle. |
| `drop` | Zahl | 20 | -2048 bis 2048 Blöcke | Wie viel tiefer der Boden am Ende des Pfads liegt als an seinem Anfang, in Blöcken. Meist -50 bis 150. |
| `width` | Zahl | 700 | 16 bis 16000 Blöcke | Wie breit das Tal von Rand zu Rand ist, in Blöcken. Meist 50 bis 4000. |
| `floor` | Zahl | 0.35 | 0 bis 0.95 | Der Anteil der Breite, der flacher Boden ist. |
| `steepness` | Zahl | 0.75 | 0 bis 1 | Wie senkrecht die Wände sind. |
| `meander` | Zahl | 0.2 | 0 bis 1 | Wie stark sich das Tal windet. |
| `base` | Zahl | 140 | -2048 bis 4096 Blöcke | Die Höhe des Bodens, in den geschnitten wird, wenn Höhe nicht verbunden ist, in Blöcken. Meist -64 bis 320. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "glacial": { "type": "valley.glacial", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } },
    "out": { "type": "output.map", "inputs": { "height": "glacial" } }
  }
}
```

### Fault — `fault.scarp` {#fault--faultscarp}

Eine Verwerfung entlang einer auf das Terrain gezeichneten Linie: der Boden auf einer Seite angehoben, eine Bruchstufe zwischen beiden. Zeichne die Linie der Verwerfung im Betrachter. Throw gibt an, wie viel höher die linke Seite (in Laufrichtung der Linie) steht; ein negativer Throw hebt die rechte Seite an. Breite ist die Breite der Bruchstufe, Ragged, wie zerklüftet ihre Wand ist. Speise über Höhe das Relief ein, das gebrochen werden soll.

Eingänge:

- `height` (Höhe, optional) — Das Relief, in das geschnitten wird (ein Boden auf Basis, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Das Relief mit der Verwerfung.
- `mask` (Maske) — 1 auf der Wand der Bruchstufe.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `path` | Kurve | keine | jeweils `x`, `z` | Die Linie der Verwerfung, im Betrachter gezeichnet. |
| `throw` | Zahl | 30 | -1024 bis 1024 Blöcke | Wie viel höher die linke Seite steht, in Blöcken (negativ: die rechte Seite). Meist -100 bis 100. Ein mit dem Eingang `@throw` verbundenes Feld steuert sie Stelle für Stelle. |
| `width` | Zahl | 40 | 1 bis 4000 Blöcke | Wie breit die Bruchstufe ist, in Blöcken. Meist 2 bis 300. |
| `ragged` | Zahl | 0.4 | 0 bis 1 | Wie zerklüftet die Wand und die Linie der Bruchstufe sind. |
| `base` | Zahl | 140 | -2048 bis 4096 Blöcke | Die Höhe des Bodens, in den geschnitten wird, wenn Höhe nicht verbunden ist, in Blöcken. Meist -64 bis 320. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "scarp" } },
    "scarp": { "type": "fault.scarp", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Dünen — `land.dunes` {#dunes--landdunes}

Vom Wind geformter Sand: Querkämme, Längsdünen, sichelförmige Barchane oder Sterndünen, mit Rippeln darüber. Richtung gibt an, wohin der Wind weht (0 Osten, 90 Süden); Wavelength, wie weit die Kämme auseinanderliegen; Höhe, wie hoch sie aufragen. Irregularity bricht und biegt die Kämme. Verbinde eine Maske mit Sand, um zu sagen, wo Sand liegt (die Dünen werden schwächer, wo weniger ist). Ripples fügen die kleinen Wellen des Windes hinzu, wo die Samples fein genug sind, um sie zu tragen.

Eingänge:

- `sand` (Maske, optional) — Wo Sand liegt, von 0 bis 1 (überall, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Die Dünen über Basis.
- `mask` (Maske) — 1 auf der Landform, 0 um sie herum.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `kind` | Auswahl | `transverse` | `transverse`, `linear`, `barchan`, `star` | Die Art der Dünen. `transverse`: Lange Kämme quer zum Wind, ein sanfter Hang hinauf und ein steiler hinab: Sandmeere. `linear`: Lange Rücken entlang des Windes (Seifs), scharfe Kämme zwischen Gassen. `barchan`: Sicheln, auf hartem Boden verstreut, ihre Hörner zeigen in Windrichtung. `star`: Sandpyramiden mit Armen in drei Richtungen, wo der Wind dreht. |
| `direction` | Zahl | 20 | -180 bis 180 Grad | Wohin der Wind weht, in Grad ab Osten (90: Süden). |
| `wavelength` | Zahl | 140 | 8 bis 8000 Blöcke | Wie weit die Kämme auseinanderliegen, in Blöcken. Meist 20 bis 800. |
| `height` | Zahl | 14 | 0 bis 512 Blöcke | Wie hoch die Dünen aufragen, in Blöcken. Meist 0 bis 60. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens ringsum, in Blöcken (0, um es zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `irregularity` | Zahl | 0.5 | 0 bis 1 | Wie stark sich die Kämme biegen, brechen und variieren. |
| `ripples` | Zahl | 0.3 | 0 bis 1 | Wie stark die kleinen Wellen des Windes sind. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

Vom Wasser gelöster Kalkstein: steile Türme auf einer Ebene, dicht gedrängte Kegel um Mulden oder eine von Dolinen durchlöcherte Ebene. Abstand gibt an, wie weit die Türme, Kegel oder Dolinen auseinanderliegen, Höhe, wie hoch die Türme sind (oder wie tief die Dolinen). Steepness macht die Wände der Türme senkrecht. Bedeckung ist der Anteil der Stellen, die einen davon tragen. Lege ihn über eine Küstenlinie für einen ertrunkenen Karst wie die Halong-Bucht.

Ausgänge:

- `height` (Höhe) — Der Karst über Basis.
- `mask` (Maske) — 1 auf der Landform, 0 um sie herum.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `kind` | Auswahl | `towers` | `towers`, `cockpit`, `sinkholes` | Die Art des Karsts. `towers`: Steile Kalksteinpfeiler, die aus einer Ebene aufragen: Guilin, Halong-Bucht. `cockpit`: Dicht gedrängte Kegelhügel um sternförmige Mulden: das Cockpit Country auf Jamaika. `sinkholes`: Eine Ebene voller runder Mulden, wo sich das Gestein darunter gelöst hat. |
| `spacing` | Zahl | 160 | 8 bis 8000 Blöcke | Wie weit die Türme, Kegel oder Dolinen auseinanderliegen, in Blöcken. Meist 30 bis 1000. |
| `height` | Zahl | 70 | 0 bis 1024 Blöcke | Wie hoch die Türme sind (wie tief die Dolinen), in Blöcken. Meist 0 bis 200. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens ringsum, in Blöcken (0, um es zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `steepness` | Zahl | 0.85 | 0 bis 1 | Wie senkrecht die Wände der Türme sind. |
| `coverage` | Zahl | 0.6 | 0 bis 1 | Der Anteil der Stellen, die einen Turm, einen Kegel oder eine Doline tragen. |
| `roughness` | Zahl | 0.4 | 0 bis 1 | Wie viel kleines Relief es trägt. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "karst": { "type": "land.karst" },
    "out": { "type": "output.map", "inputs": { "height": "karst" } }
  }
}
```

### Krater — `crater.field` {#craters--craterfield}

Einschlagkrater: eine Schüssel mit erhöhtem Rand und ihrem Auswurf, in den großen ein Zentralberg; von Hand gesetzt oder verstreut, viele kleine und wenige große. Setze Krater im Betrachter (jeden mit seinem Radius und seiner Tiefe) oder lass Anzahl sie verstreuen, von Kleinste bis Größte. Verbinde ein Relief mit Höhe, um sie hineinzugraben; sonst liegen sie auf einem Boden auf Basis. Große Krater (über Gipfelgröße) bekommen einen Zentralberg und einen flachen Boden.

Eingänge:

- `height` (Höhe, optional) — Das Relief, in das sie gegraben werden (ein Boden auf Basis, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Das Relief mit seinen Kratern.
- `mask` (Maske) — 1 auf der Landform, 0 um sie herum.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `craters` | Punkte | keine | bis zu 64; jeweils `x`, `z`, `radius`, `depth` | Von Hand gesetzte Krater, jeder mit seinem Radius und seiner Tiefe. |
| `count` | Ganzzahl | 30 | 0 bis 2000 | Wie viele Krater verstreut werden. |
| `smallest` | Zahl | 20 | 4 bis 8000 Blöcke | Der Radius der kleinsten verstreuten Krater, in Blöcken. Meist 4 bis 400. |
| `largest` | Zahl | 400 | 4 bis 16000 Blöcke | Der Radius der größten verstreuten Krater, in Blöcken. Meist 20 bis 3000. |
| `depth_ratio` | Zahl | 0.18 | 0 bis 1 | Wie tief die verstreuten Krater sind, als Anteil ihres Radius. |
| `rim` | Zahl | 0.35 | 0 bis 1 | Wie hoch der Rand steht, als Anteil der Tiefe. |
| `peak_size` | Zahl | 250 | 8 bis 16000 Blöcke | Krater, die breiter sind, bekommen einen Zentralberg und einen flachen Boden, in Blöcken. |
| `base` | Zahl | 70 | -2048 bis 4096 Blöcke | Die Höhe des Bodens ringsum, in Blöcken (0, um es zu einem anderen Relief zu addieren). Meist -64 bis 320. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "field": { "type": "crater.field", "params": { "craters": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "field" } }
  }
}
```

### Insel — `coast.island` {#island--coastisland}

Eine Insel, die aus dem Meer aufsteigt: eine zerklüftete Küste, ein Strand, ein flacher Schelf ringsum, Land, das landeinwärts ansteigt. Setze ihre Mitte im Betrachter. Radius ist ihre Größe, Höhe, wie hoch ihre Mitte über das Meer aufragt, Coast roughness, wie zerklüftet das Ufer ist. Shelf und Tiefe formen das Meer ringsum. Setze über ihre Maske Land Berge darauf, mit Max (oder Hinzufügen mit ihrer Basis auf 0).

Ausgänge:

- `height` (Höhe) — Die Insel und der Meeresboden ringsum.
- `land` (Maske) — 1 an Land, 0 auf See, weich über das Ufer hinweg.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `center` | Punkte | keine | bis zu 1; jeweils `x`, `z` | Wo die Mitte der Insel liegt, im Betrachter gesetzt. |
| `radius` | Zahl | 1400 | 16 bis 32000 Blöcke | Wie weit die Insel von ihrer Mitte reicht, in Blöcken. Meist 100 bis 8000. |
| `height` | Zahl | 70 | 0 bis 4096 Blöcke | Wie hoch die Mitte der Insel über das Meer aufragt, in Blöcken. Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `elongation` | Zahl | 0.3 | 0 bis 0.9 | Wie viel länger als breit die Insel ist. |
| `angle` | Zahl | 30 | -180 bis 180 Grad | In welche Richtung ihre Länge verläuft, in Grad ab Osten. |
| `profile` | Profil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | Die Form des Landes vom Ufer (links) bis zur Mitte (rechts). |
| `beach` | Zahl | 40 | 0 bis 2000 Blöcke | Wie breit das niedrige, flache Ufer ist, in Blöcken. Meist 0 bis 300. |
| `shelf` | Zahl | 400 | 0 bis 16000 Blöcke | Wie weit das flache Meer vom Ufer reicht, in Blöcken. Meist 0 bis 3000. |
| `depth` | Zahl | 40 | 0 bis 1024 Blöcke | Wie tief das Meer am Rand des Schelfs ist, in Blöcken (dahinter sinkt es weiter ab). Meist 0 bis 200. |
| `roughness` | Zahl | 0.5 | 0 bis 1 | Wie zerklüftet die Küstenlinie ist: Kaps und Buchten, kleine und große. |
| `outline_scale` | Zahl | 600 | 16 bis 16000 Blöcke | Die Größe der größten Kaps und Buchten, in Blöcken. Meist 50 bis 4000. |
| `hills` | Zahl | 0.35 | 0 bis 1 | Wie viel welliges Relief das Land trägt. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

Verstreute Inseln im Meer, viele kleine und einige große, über das Terrain oder entlang einer Linie. Anzahl Inseln werden über das Terrain verstreut, oder entlang der Chain, wenn eine gezeichnet ist (ein Inselbogen), ihre Größen zwischen Kleinste und Größte (die meisten klein). Setze Inseln von Hand unter Inseln, um jede selbst festzulegen; sie kommen zusätzlich hinzu. Shelf und Tiefe formen das Meer um sie herum, sodass nahe Inseln ihre Untiefen teilen.

Ausgänge:

- `height` (Höhe) — Die Inseln und der Meeresboden um sie herum.
- `land` (Maske) — 1 an Land, 0 auf See, weich über das Ufer hinweg.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `count` | Ganzzahl | 14 | 0 bis 400 | Wie viele Inseln verstreut werden. |
| `smallest` | Zahl | 70 | 16 bis 16000 Blöcke | Der Radius der kleinsten Inseln, in Blöcken. Meist 32 bis 2000. |
| `largest` | Zahl | 700 | 16 bis 32000 Blöcke | Der Radius der größten Inseln, in Blöcken. Meist 100 bis 6000. |
| `height` | Zahl | 60 | 0 bis 4096 Blöcke | Wie hoch die größten Inseln über das Meer aufragen, in Blöcken (kleinere weniger). Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `chain` | Kurve | keine | jeweils `x`, `z` | Eine Linie, an der sich die Inseln sammeln (ein Inselbogen); über das ganze Terrain, wenn nicht gezeichnet. |
| `spread` | Zahl | 1500 | 0 bis 32000 Blöcke | Wie weit Inseln von der Chain abweichen, in Blöcken. Meist 0 bis 6000. |
| `islands` | Punkte | keine | bis zu 128; jeweils `x`, `z`, `radius`, `height` | Von Hand gesetzte Inseln, zusätzlich zu den verstreuten. |
| `profile` | Profil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | Die Form des Landes vom Ufer (links) bis zur Mitte (rechts). |
| `beach` | Zahl | 40 | 0 bis 2000 Blöcke | Wie breit das niedrige, flache Ufer ist, in Blöcken. Meist 0 bis 300. |
| `shelf` | Zahl | 400 | 0 bis 16000 Blöcke | Wie weit das flache Meer vom Ufer reicht, in Blöcken. Meist 0 bis 3000. |
| `depth` | Zahl | 40 | 0 bis 1024 Blöcke | Wie tief das Meer am Rand des Schelfs ist, in Blöcken (dahinter sinkt es weiter ab). Meist 0 bis 200. |
| `roughness` | Zahl | 0.5 | 0 bis 1 | Wie zerklüftet die Küstenlinie ist: Kaps und Buchten, kleine und große. |
| `hills` | Zahl | 0.35 | 0 bis 1 | Wie viel welliges Relief das Land trägt. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "archipelago": { "type": "coast.archipelago", "params": { "chain": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }], "islands": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "archipelago" } }
  }
}
```

### Coastline — `coast.coastline` {#coastline--coastcoastline}

Land und Meer über das Terrain: Kontinente und Meere, eine zerklüftete Küste mit Kaps und Buchten, Strände, ein Schelf, auf Wunsch Fjorde. Land ist der Anteil des Terrains über dem Meer, Maßstab die Größe der Landmassen. Zeichne einen Outline, um zu sagen, wo die Küste verläuft (eine geschlossene Linie: Land innen), oder verbinde eine Maske mit Form (eine importierte oder gemalte Landkarte); sonst entscheidet Rauschen. Inland gibt an, über welche Strecke das Land bis auf Höhe ansteigt. Fjords schneidet lange, tiefe Meeresarme in die Küste. Der Ausgang Land ist die Maske, über die man Berge, Wälder und Strände setzt.

Eingänge:

- `shape` (Maske, optional) — Wo das Land ist, von 0 bis 1 (Rauschen oder der Outline entscheiden, wenn nicht verbunden).

Ausgänge:

- `height` (Höhe) — Das Land und der Meeresboden.
- `land` (Maske) — 1 an Land, 0 auf See, weich über das Ufer hinweg.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `land` | Zahl | 0.5 | 0 bis 1 | Der Anteil des Terrains, der Land ist, wenn Rauschen entscheidet. |
| `scale` | Zahl | 5000 | 64 bis 65536 Blöcke | Die Größe der Landmassen, in Blöcken. Meist 500 bis 20000. |
| `height` | Zahl | 80 | 0 bis 4096 Blöcke | Wie hoch das Land landeinwärts ansteigt, in Blöcken über dem Meer. Meist 0 bis 600. Ein mit dem Eingang `@height` verbundenes Feld steuert sie Stelle für Stelle. |
| `inland` | Zahl | 1500 | 16 bis 32000 Blöcke | Wie weit vom Ufer das Land seine Höhe erreicht, in Blöcken. Meist 100 bis 8000. |
| `outline` | Fläche | keine | jeweils `x`, `z` | Die Küste, im Betrachter als geschlossene Linie gezeichnet: Land innen. |
| `profile` | Profil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | Die Form des Landes vom Ufer (links) bis Inland (rechts). |
| `beach` | Zahl | 40 | 0 bis 2000 Blöcke | Wie breit das niedrige, flache Ufer ist, in Blöcken. Meist 0 bis 300. |
| `shelf` | Zahl | 400 | 0 bis 16000 Blöcke | Wie weit das flache Meer vom Ufer reicht, in Blöcken. Meist 0 bis 3000. |
| `depth` | Zahl | 40 | 0 bis 1024 Blöcke | Wie tief das Meer am Rand des Schelfs ist, in Blöcken (dahinter sinkt es weiter ab). Meist 0 bis 200. |
| `fjords` | Zahl | 0 | 0 bis 1 | Wie viele lange, tiefe Meeresarme in die Küste geschnitten werden. |
| `fjord_size` | Zahl | 350 | 16 bis 8000 Blöcke | Wie weit die Fjorde auseinander verlaufen, in Blöcken. Meist 50 bis 2000. |
| `roughness` | Zahl | 0.5 | 0 bis 1 | Wie zerklüftet die Küstenlinie ist: Kaps und Buchten, kleine und große. |
| `hills` | Zahl | 0.35 | 0 bis 1 | Wie viel welliges Relief das Land trägt. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "coastline": { "type": "coast.coastline", "params": { "outline": [{ "x": 0.5, "z": 0.25 }, { "x": 0.74, "z": 0.42 }, { "x": 0.65, "z": 0.7 }, { "x": 0.35, "z": 0.7 }, { "x": 0.26, "z": 0.42 }] } },
    "out": { "type": "output.map", "inputs": { "height": "coastline" } }
  }
}
```

### Schwebende Inseln (1.2) — `legacy.floating_islands` {#floating-islands-12--legacyfloating_islands}

Felsinseln, die in der Luft schweben: eine wellige Oberseite auf senkrechten Seiten, über einer Unterseite, die spitz zuläuft. Höhe ist die Höhe ihrer Mitten und Streuung, wie stark sie schwankt; Größe der Radius der größten; Bedeckung, wie viele der Stellen, an denen eine schweben könnte, eine haben; Tiefe, wie weit die Unterseite herabhängt, als Vielfaches des Radius. Oberseite und Unterseite speisen eine Ebene des Map Output.

Eine Simulation: Sie arbeitet über das ganze Terrain in der Auflösung der Simulationen.

Ausgänge:

- `top` (Höhe) — Die Oberseite der Inseln (die Unterseite, wo keine ist).
- `bottom` (Höhe) — Ihre Unterseite.
- `islands` (Maske) — Wo sie sind.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `altitude` | Zahl | 230 | -64 bis 4096 Blöcke | Die Höhe ihrer Mitten. In Blöcken. |
| `spread` | Zahl | 25 | 0 bis 1000 Blöcke | Wie stark ihre Höhe schwankt. In Blöcken. |
| `size` | Zahl | 70 | 4 bis 4000 Blöcke | Der Radius der größten. In Blöcken. |
| `coverage` | Zahl | 0.5 | 0 bis 1 | Wie viele der Stellen, an denen eine schweben könnte, eine haben. |
| `depth` | Zahl | 1.3 | 0 bis 10 | Wie weit die Unterseite herabhängt, als Vielfaches des Radius. |
| `seed` | Ganzzahl | 11 | 0 bis 4294967295 | Ein anderer Seed platziert sie anders. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "floating_islands": { "type": "legacy.floating_islands" },
    "out": { "type": "output.map", "inputs": { "height": "floating_islands" } }
  }
}
```

### Tektonische Platten (1.2) — `legacy.tectonic` {#tectonic-plates-12--legacytectonic}

Relief aus tektonischen Platten: Kontinente und Ozeane, Gebirge, wo Platten zusammenstoßen, Gräben, wo sie auseinanderdriften. Platten sind die Platten aus 1.2, als JSON. Relief ist die Höhe der höchsten Gebirgszüge, Breite, wie breit die Gürtel entlang der Grenzen sind, Rauheit, wie stark sich die Grenzen winden, Meer der Meeresspiegel, unter dem die Ozeane liegen.

Eine Simulation: Sie arbeitet über das ganze Terrain in der Auflösung der Simulationen.

Ausgänge:

- `height` (Höhe) — Das Relief.
- `ranges` (Maske) — Wo Platten zusammenstoßen.
- `faults` (Maske) — Wo sie auseinanderdriften.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `plates` | Text | `[]` |  | Die Platten, wie 1.2 sie geschrieben hat (JSON). |
| `relief` | Zahl | 170 | 0 bis 4096 Blöcke | Die Höhe der höchsten Gebirgszüge. In Blöcken. |
| `width` | Zahl | 260 | 1 bis 20000 Blöcke | Wie breit die Gürtel entlang der Grenzen sind. In Blöcken. |
| `roughness` | Zahl | 0.6 | 0 bis 1 | Wie stark sich die Grenzen winden. |
| `sea` | Zahl | 63 | -64 bis 320 Blöcke | Der Meeresspiegel, unter dem die Ozeane liegen. In Blöcken. |
| `seed` | Ganzzahl | 7 | 0 bis 4294967295 | Ein anderer Seed verändert die Grenzen. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "tectonic" } },
    "tectonic": { "type": "legacy.tectonic" }
  }
}
```

## Anpassen {#adjust}

### Tonwerte — `adjust.levels` {#levels--adjustlevels}

Bildet einen Höhenbereich entlang einer Kurve auf einen anderen ab. Was zwischen In low und In high liegt, wird zwischen Out low und Out high verteilt; was außerhalb liegt, wird an den Enden gehalten. Gamma biegt den Verlauf dazwischen: über 1 hebt es den tiefen Boden an (runde Kuppen, weite Täler), unter 1 macht es ihn flacher (Ebenen unter scharfen Gipfeln). Funktioniert auch mit Masken, mit Werten von 0 bis 1.

Eingänge:

- `in` (Höhe) — Das anzupassende Relief (oder die Maske).

Ausgänge:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `in_low` | Zahl | 0 | -4096 bis 4096 Blöcke | Die Höhe, die als Untergrenze des Bereichs gilt. In Blöcken. Meist -64 bis 512. |
| `in_high` | Zahl | 256 | -4096 bis 4096 Blöcke | Die Höhe, die als Obergrenze des Bereichs gilt. In Blöcken. Meist -64 bis 512. |
| `out_low` | Zahl | 0 | -4096 bis 4096 Blöcke | Wohin die Untergrenze des Bereichs kommt. In Blöcken. Meist -64 bis 512. |
| `out_high` | Zahl | 256 | -4096 bis 4096 Blöcke | Wohin die Obergrenze des Bereichs kommt. In Blöcken. Meist -64 bis 512. |
| `gamma` | Zahl | 1 | 0.05 bis 20 | Über 1 hebt es die Mitte des Bereichs an, unter 1 senkt es sie. Meist 0.2 bis 5. |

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

### Kurve — `adjust.curve` {#curve--adjustcurve}

Formt ein Relief entlang einer Kurve um, die von seinen niedrigen zu seinen hohen Werten gezeichnet ist: die Täler abflachen, die Gipfel schärfen, ein Plateau anheben. Die Werte von In low bis In high laufen durch die Kurve (links: In low, rechts: In high; unten: Out low, oben: Out high). Eine Kurve, die unter der Diagonale durchhängt, flacht den tiefen Boden ab und macht die Gipfel steiler; eine, die sich darüber wölbt, rundet die Kuppen und hebt die Ebenen an. Funktioniert auch mit Masken, mit Werten von 0 bis 1.

Eingänge:

- `in` (Höhe) — Das anzupassende Relief (oder die Maske).

Ausgänge:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `curve` | Profil | `[[0.0,0.0],[0.5,0.35],[1.0,1.0]]` |  | Wie die Werte umgeformt werden, von In low (links) bis In high (rechts). |
| `in_low` | Zahl | 62 | -4096 bis 4096 Blöcke | Der Wert am linken Ende der Kurve. In Blöcken. Meist -64 bis 320. |
| `in_high` | Zahl | 300 | -4096 bis 4096 Blöcke | Der Wert am rechten Ende der Kurve. In Blöcken. Meist -64 bis 320. |
| `out_low` | Zahl | 62 | -4096 bis 4096 Blöcke | Wofür der untere Rand der Kurve steht. In Blöcken. Meist -64 bis 320. |
| `out_high` | Zahl | 300 | -4096 bis 4096 Blöcke | Wofür der obere Rand der Kurve steht. In Blöcken. Meist -64 bis 320. |
| `range` | Auswahl | `given` | `given`, `own` | Ob die Kurve von In low bis In high reicht oder über den eigenen Bereich des Eingangs (ihre Enden stehen dann für den tiefsten und den höchsten Punkt des Eingangs). `given`: Zwischen den eingestellten Höhen. `own`: Vom tiefsten Punkt des Eingangs bis zu seinem höchsten, über das ganze Terrain gemessen. |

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

### Terrassen — `adjust.terrace` {#terraces--adjustterrace}

Stufen, die zwischen zwei Höhen in ein Relief geschnitten werden: flache Absätze, verbunden durch Steilstufen, wie sie Gesteinsbänke oder Reisterrassen bilden. Stufen ist die Zahl der Absätze zwischen Niedrig und Hoch; Schärfe, wie abrupt die Steilstufen sind (0 eine sanfte Rampe, 1 eine Wand). Außerhalb von Niedrig und Hoch bleibt das Relief, wie es ist.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `steps` | Ganzzahl | 8 | 1 bis 256 | Wie viele Absätze zwischen Niedrig und Hoch liegen. |
| `sharpness` | Zahl | 0.7 | 0 bis 1 | Wie abrupt die Steilstufen sind. |
| `low` | Zahl | 62 | -4096 bis 4096 Blöcke | Wo die Stufen beginnen, in Blöcken. Meist -64 bis 320. |
| `high` | Zahl | 300 | -4096 bis 4096 Blöcke | Wo sie enden, in Blöcken. Meist -64 bis 320. |
| `strength` | Zahl | 1 | 0 bis 1 | Wie sehr die Stufen den Hang ersetzen: 0 lässt das Relief, wie es ist. |
| `range` | Auswahl | `given` | `given`, `own` | Ob die Stufen von Niedrig bis Hoch reichen oder vom tiefsten Punkt des Eingangs bis zu seinem höchsten. `given`: Zwischen den eingestellten Höhen. `own`: Vom tiefsten Punkt des Eingangs bis zu seinem höchsten, gemessen über das ganze Gelände. |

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

### Schichten — `adjust.stratify` {#strata--adjuststratify}

Gesteinsschichten ungleicher Dicke, in ein Relief geschnitten: Simse an den Hängen, wie sie verwitterndes Sedimentgestein bildet. Lagen ist die Zahl der Bänke, in die der Höhenbereich des Reliefs geschnitten wird, mit wechselnder Dicke; Stärke, wie flach ihre Simse sind; Neigung kippt die Bänke über das Gelände hinweg, von West nach Ost. Arbeitet über den eigenen Höhenbereich des Eingangs.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `layers` | Ganzzahl | 14 | 1 bis 200 | In wie viele Bänke der Höhenbereich geschnitten wird. |
| `strength` | Zahl | 0.7 | 0 bis 1 | Wie flach ihre Simse sind. |
| `tilt` | Zahl | 6 | -60 bis 60 Grad | Wie stark die Bänke geneigt sind, von West nach Ost. In Grad. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Begrenzen — `adjust.clamp` {#clamp--adjustclamp}

Ein Relief, zwischen zwei Höhen gehalten: nichts unter Min, nichts über Max. Schneidet die Spitzen bei Max ab (flache Plateaus, die Deckplatte eines Tafelbergs) und füllt die Tiefen bis Min auf (ein Meeresboden, ein flacher Talgrund).

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `min` | Zahl | -64 | -4096 bis 4096 Blöcke | Wie tief das Relief höchstens reicht, in Blöcken. Meist -64 bis 320. |
| `max` | Zahl | 320 | -4096 bis 4096 Blöcke | Wie hoch es höchstens reicht, in Blöcken. Meist -64 bis 320. |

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

### Falten — `adjust.fold` {#fold--adjustfold}

Spiegelt, was über eine Höhe hinausragt, wieder nach unten: Rücken, gefaltet zu Kämmen und Mulden. Alles über Niveau wird darunter gespiegelt, als würde das Relief dort gefaltet: Ein sanfter Hügel wird zu einem Ring aus Rücken, Rauschen wird zu scharfen Kämmen. Stärke mischt die Faltung mit dem Relief, wie es war.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `level` | Zahl | 120 | -4096 bis 4096 Blöcke | Wo das Relief gefaltet wird, in Blöcken. Meist -64 bis 320. |
| `strength` | Zahl | 1 | 0 bis 1 | Wie viel von der Faltung übernommen wird. |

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

### Umkehren — `adjust.invert` {#invert--adjustinvert}

Stellt ein Relief innerhalb seines eigenen Höhenbereichs auf den Kopf: sein höchster Punkt dort, wo sein tiefster war. Täler werden zu Rücken und Gipfel zu Gruben, zwischen denselben tiefsten und höchsten Höhen, gemessen über das ganze Gelände. Für eine Maske ist Umkehren unter Masken 1 − die Maske.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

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

### Normalisieren — `adjust.normalize` {#normalize--adjustnormalize}

Streckt ein Relief so, dass sein tiefster Punkt bei Niedrig und sein höchster bei Hoch liegt. Misst das ganze Relief und bildet dann seinen tiefsten und höchsten Punkt auf Niedrig und Hoch ab: Ein Relief beliebigen Höhenbereichs wird zu einem mit bekannten Höhen oder zu einer Maske von 0 bis 1. Die Höhen werden in der Auflösung der Simulation gemessen, sodass die feinsten Gipfel die Enden etwas früh erreichen können; sie werden dort gehalten.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `low` | Zahl | 0 | -4096 bis 4096 Blöcke | Wohin der tiefste Punkt kommt (0 für eine Maske). In Blöcken. Meist -64 bis 512. |
| `high` | Zahl | 1 | -4096 bis 4096 Blöcke | Wohin der höchste Punkt kommt (1 für eine Maske). In Blöcken. Meist -64 bis 512. |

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

### Weichzeichnen — `adjust.blur` {#blur--adjustblur}

Glättet ein Relief: Details kleiner als Radius verschwinden, die größeren Formen bleiben. Ein Gaußscher Weichzeichner, Radius Blöcke breit. Breite Weichzeichnungen werden auf einer gröberen Detailstufe berechnet und wieder scharf zurückgebracht, sodass ein Weichzeichnen über tausend Blöcke so wenig kostet wie eines über zehn. Nutze es, um Rauschen weicher zu machen, bevor du es als Maske verwendest, um Terrassen abzurunden oder um aus detaillierten Formen breite Hebungen zu machen.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `radius` | Zahl | 32 | 0 bis 8192 Blöcke | Wie weit die Glättung reicht, in Blöcken. Meist 1 bis 512. |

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

### Schärfen — `adjust.sharpen` {#sharpen--adjustsharpen}

Hebt die Details eines Reliefs hervor: Was über seine Umgebung ragt, steigt, was darunter liegt, sinkt. Das Relief minus seiner Weichzeichnung über Radius, mal Menge, wird wieder hinzugefügt: Kämme und Rinnen von etwa Radius Breite treten stärker hervor. Große Mengen lassen ein Relief wie gemeißelt aussehen.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `radius` | Zahl | 24 | 1 bis 1024 Blöcke | Die Größe der hervorgehobenen Details, in Blöcken. Meist 2 bis 256. |
| `amount` | Zahl | 0.8 | 0 bis 8 | Wie stark sie hervorgehoben werden. Meist 0 bis 3. |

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

### Verzerren — `adjust.warp` {#warp--adjustwarp}

Schiebt ein Relief mit einem Rauschen umher: Gerade Linien schlängeln sich, runde Formen verdrehen sich, alles wirkt weniger gemacht. Jede Stelle nimmt die Höhe an, die bis zu Menge Blöcke entfernt liegt, in einer Richtung, die sich über Maßstab sanft ändert. Kleine Mengen nehmen den Formen die Regelmäßigkeit; große verwirbeln sie wie Gestein unter Druck.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `amount` | Zahl | 60 | 0 bis 4096 Blöcke | Wie weit das Relief verschoben wird, in Blöcken. Meist 0 bis 600. |
| `scale` | Zahl | 400 | 4 bis 65536 Blöcke | Die Größe der Verschiebungen, in Blöcken. Meist 32 bis 4000. |
| `octaves` | Ganzzahl | 3 | 1 bis 8 | Wie viele feinere Wendungen die Verschiebungen haben. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Transformieren — `adjust.transform@2` {#transform--adjusttransform2}

Verschiebt, dreht, skaliert und verformt ein Relief über das Gelände, in voller Detailtiefe. Maßstab über 1 vergrößert das Relief um die Mitte des Geländes, Strecken macht es von Ost nach West breiter als von Nord nach Süd; Rotate dreht es, in Grad im Uhrzeigersinn; Versatz verschiebt es, als Anteil des Geländes. Deform schiebt es mit einem sanften Rauschen der Größe Deform size umher, sodass eine einmal gemachte Form weniger gemacht wirkt. Platziere einen Berg, Vulkan oder Krater, bearbeite dann Kopien davon mit Transformieren und füge sie mit Kombinieren zusammen.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `offset_x` | Zahl | 0 | -1 bis 1 Anteil der Geländeseite | Wie weit es nach Osten verschoben wird, als Anteil des Geländes. |
| `offset_z` | Zahl | 0 | -1 bis 1 Anteil der Geländeseite | Wie weit es nach Süden verschoben wird, als Anteil des Geländes. |
| `rotate` | Zahl | 0 | -360 bis 360 Grad | Wie weit es gedreht wird, im Uhrzeigersinn. In Grad. |
| `scale` | Zahl | 1 | 0.05 bis 20 | Wie viel größer das Relief gezeichnet wird. Meist 0.25 bis 4. |
| `stretch` | Zahl | 1 | 0.1 bis 10 | Wie viel breiter von Ost nach West als von Nord nach Süd, bevor es gedreht wird. Meist 0.25 bis 4. |
| `deform` | Zahl | 0 | 0 bis 2048 Blöcke | Wie weit das Relief umhergeschoben wird, in Blöcken. Meist 0 bis 400. |
| `deform_size` | Zahl | 600 | 16 bis 65536 Blöcke | Die Größe der Verschiebungen, in Blöcken. Meist 64 bis 4000. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Wirbel — `adjust.swirl` {#swirl--adjustswirl}

Verdreht ein Relief um einen Punkt, am stärksten in der Mitte, bei Radius gar nicht mehr. Winkel ist, wie weit sich die Mitte dreht, in Grad; Radius, wie weit die Verdrehung reicht, als Anteil des Geländes; X und Z, wo ihre Mitte liegt. Berechnet über das ganze Gelände in der Auflösung der Simulationen.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `in` (Höhe) — Das Relief (oder die Maske), das angepasst wird.

Ausgaben:

- `out` (Höhe) — Das angepasste Relief.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `angle` | Zahl | 120 | -1080 bis 1080 Grad | Wie weit sich die Mitte dreht. In Grad. |
| `radius` | Zahl | 0.5 | 0.01 bis 2 Anteil der Geländeseite | Wie weit die Verdrehung reicht, als Anteil des Geländes. |
| `x` | Zahl | 0.5 | -1 bis 2 Anteil der Geländeseite | Wo ihre Mitte liegt, von West nach Ost. Als Anteil der Geländeseite. |
| `z` | Zahl | 0.5 | -1 bis 2 Anteil der Geländeseite | Wo ihre Mitte liegt, von Nord nach Süd. Als Anteil der Geländeseite. |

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

Ränder, die oben an Klippen über die Leere darunter hinausragen: eine Felsplatte, als ihre Ober- und Unterseite. Reichweite ist, wie weit die Ränder hinausragen, Dicke, wie dick sie dort sind, wo sie die Klippe verlassen, Drop der kleinste Abfall, der eine Klippe ergibt, Variation, wie ungleichmäßig sie entlang der Klippe hinausragen. Top und Bottom speisen eine Ebene des Map Output.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `in` (Höhe) — Das Relief, auf dem er arbeitet.

Ausgaben:

- `top` (Höhe) — Die Oberseite der Ränder (die Unterseite, wo es keine gibt).
- `bottom` (Höhe) — Ihre Unterseite.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `reach` | Zahl | 10 | 0 bis 200 Blöcke | Wie weit die Ränder hinausragen. In Blöcken. |
| `thickness` | Zahl | 8 | 1 bis 200 Blöcke | Wie dick ein Rand dort ist, wo er die Klippe verlässt. In Blöcken. |
| `drop` | Zahl | 24 | 1 bis 400 Blöcke | Der kleinste Abfall, der eine Klippe ergibt. In Blöcken. |
| `variation` | Zahl | 0.6 | 0 bis 1 | Wie ungleichmäßig die Ränder entlang der Klippen hinausragen. |
| `seed` | Ganzzahl | 12 | 0 bis 4294967295 | Ein anderer Seed lässt sie anders variieren. |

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

## Simulieren {#simulate}

### Erosion — `erosion.stream@3` {#erosion--erosionstream3}

Flüsse schneiden Täler, die sich in jeden Hang hinauf verzweigen und scharfe Grate zwischen sich stehen lassen; die Hänge kriechen und rutschen, und was das Wasser mitführt, setzt sich auf Talböden und in Schwemmfächern an ihrem Fuß ab. Die Erosion, die Berge wie Berge aussehen lässt, grob bis fein über das ganze Gelände berechnet, die großen Täler gewunden wie Flüsse: Wasser sammelt sich zu Flüssen, die ihr Bett nach Strömungsleistung einschneiden (je mehr Wasser und je steiler, desto tiefer), mitnehmen, was sie abtragen, und es ablegen, wo sie langsamer werden, während die Hänge dazwischen kriechen und bis zum Schuttwinkel zurückrutschen. Nutze sie nach Formen und Rauschen: Duration ist, wie lange das Land erodiert ist, Downcutting, wie sehr die Flüsse in die Tiefe schneiden, statt das Land in die Breite abzutragen, Erosion scale die Größe der kleinsten Täler, Sediment removal, wie viel des Abgetragenen das Gelände verlässt, statt die Täler zu füllen, Rock softness, wie leicht das Gestein nachgibt. Hardness lässt manches Gestein stehen; Rainfall gibt mehr Wasser, wo er fällt. Die Masken Abfluss, Wear und Ablagerung färben Flüsse, Rinnen und Schwemmland.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das erodiert wird.
- `hardness` (Maske, optional) — Gestein, das widersteht: 1 wird zwanzigmal langsamer abgetragen als 0. Leer gelassen: überall weiches Gestein.
- `rainfall` (Maske, optional) — Wie viel Regen wo fällt: eine Niederschlagskarte, ein Regenschatten. Leer gelassen: überall gleich viel Regen.

Ausgaben:

- `height` (Höhe) — Das erodierte Relief.
- `flow` (Maske) — Wo Wasser fließt: 1 in den größten Flüssen, schwächer werdend bis hinauf zu den kleinsten Rinnsalen.
- `wear` (Maske) — Wo das Wasser den Boden abgetragen hat, am stärksten dort, wo es am tiefsten eingeschnitten hat: Flussbetten, Rinnen.
- `deposition` (Maske) — Wo das Abgetragene zur Ruhe kam: Schwemmfächer, Talböden, Deltas.
- `sediment` (Maske) — Wie viel Sediment das Wasser am Ende mitführt: schlammige Flüsse, Kiesbetten.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `duration` | Zahl | 1 | 0 bis 20 | Wie lange das Land erodiert ist: länger, tiefer eingeschnittene Täler, die weiter ins Land hinaufreichen. Meist 0 bis 4. |
| `downcutting` | Zahl | 0.35 | 0 bis 1 | Wie sehr die großen Flüsse in die Tiefe schneiden, statt dass die Hänge zurückweichen: hoch, tiefe enge Täler und scharfe Grate; niedrig, breite Täler und runde Hügel. |
| `scale` | Zahl | 64 | 4 bis 4096 Blöcke | Wie breit die kleinsten Täler und Flüsse sind: darunter kriecht und rutscht der Boden nur. Breiter rechnet auch gröber und schneller. In Blöcken. Meist 8 bis 512. |
| `removal` | Zahl | 0.2 | 0 bis 1 | Wie viel dessen, was die Flüsse abtragen, das Gelände verlässt: 0 füllt die Talböden und breitet Schwemmfächer aus; 1 trägt alles hinaus. |
| `softness` | Zahl | 0.5 | 0 bis 1 | Wie leicht das Gestein dem Wasser nachgibt und kriecht. |
| `base` | Zahl | -64 | -64 bis 512 Blöcke | Die Höhe, unter der das Wasser abgeflossen ist: darunter wird nichts eingeschnitten (das Meer, wenn es höher liegt). In Blöcken. |
| `talus` | Zahl | 42 | 10 bis 80 Grad | Wie steil die Hänge höchstens stehen: niedriger, breitere Täler und rundere Grate. In Grad. |
| `steps` | Ganzzahl | 24 | 4 bis 400 | Schritte auf jeder Stufe der Simulation: mehr, ein feineres Ergebnis, langsamer. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Mikroerosion — `erosion.micro` {#micro-erosion--erosionmicro}

Feine Rinnsale und Rinnen, in jeden Hang geschnitten, nebeneinander und verzweigt, ihr Schutt am Fuß der Hänge abgelegt: die letzte Textur eines erodierten Reliefs. Gibt einem erodierten Relief seine feine Textur: An jedem Hang sammelt sich der Regen zu Rinnsalen wenige Blöcke voneinander, die gerade hinablaufen, sich vereinen und Rinnen schneiden, während sich das Abgetragene dort absetzt, wo der Hang flacher wird. Die großen Täler lässt sie, wie sie sind; nutze sie also nach Erosion (oder auf jedem schon geformten Relief). Maßstab ist, wie weit die Rinnen auseinanderliegen; Stärke, wie tief sie schneiden; Schutt, wie viel des Abgetragenen am Fuß der Hänge bleibt, statt die Flüsse hinabzugehen. Hardness hält manches Gestein glatt; Maske sagt, wo sie wirkt.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das Textur erhält, bereits erodiert.
- `hardness` (Maske, optional) — Gestein, das widersteht: 1 wird zwanzigmal langsamer abgetragen als 0. Leer gelassen: überall weiches Gestein.
- `mask` (Maske, optional) — Wo die Rinnen geschnitten werden: 0 nirgends. Leer gelassen: überall.

Ausgaben:

- `height` (Höhe) — Das Relief mit seinen Rinnen.
- `flow` (Maske) — Wo Wasser fließt: 1 in den größten Flüssen, schwächer werdend bis hinauf zu den kleinsten Rinnsalen.
- `wear` (Maske) — Wo die Rinnsale und Rinnen geschnitten haben, am stärksten in den tiefsten.
- `deposition` (Maske) — Wo das Abgetragene zur Ruhe kam: am Fuß der Hänge, in Mulden.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `strength` | Zahl | 1 | 0 bis 10 | Wie tief die Rinnen schneiden. Meist 0 bis 3. |
| `scale` | Zahl | 16 | 2 bis 256 Blöcke | Wie weit die Rinnen auseinanderlaufen und wie breit die kleinste ist: unter dem Doppelten eines Simulationswerts ist es dieses. In Blöcken. Meist 4 bis 64. |
| `debris` | Zahl | 0.5 | 0 bis 1 | Wie viel dessen, was die Rinnen abtragen, sich am Fuß der Hänge absetzt: 0 trägt alles fort. |
| `talus` | Zahl | 50 | 10 bis 80 Grad | Wie steil die Wände der Rinnen höchstens stehen: niedriger, breitere und weichere Rinnen. In Grad. |
| `steps` | Ganzzahl | 12 | 1 bis 100 | Schritte der Simulation: mehr, stärker verbundene und verzweigte Rinnen, langsamer. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Felssturz — `erosion.rockslide` {#rock-slide--erosionrockslide}

Steile Wände werfen Gestein durch ihre Rinnen ab und bleiben kahl und scharf über Schürzen und Kegeln aus Geröll im Schüttwinkel. Was Frost und Schwerkraft mit Bergen machen: Hänge steiler als Wandwinkel sind kahler Fels, der abbröckelt, mehr durch die Mulden der Wände (Rinnen) als von ihren Rippen. Das Gestein fällt, solange der Boden steiler als der Schüttwinkel ist, und sammelt sich dann am Fuß der Wände zu Schürzen und Kegeln, die in diesem Winkel stehen und den Fuß der Klippen begraben. Menge ist, wie viel Gestein die Wände abwerfen, in Blöcken des Zurückweichens; Reichweite, wie weit sich das Geröll ausbreiten darf. Nutze es nach Erosion und Mikroerosion; färbe die Masken Geröll und Fels als Kies und Stein.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, dessen Wände abbröckeln.
- `hardness` (Maske, optional) — Gestein, das hält: 1 wirft nichts ab. Leer gelassen: überall dasselbe Gestein.

Ausgaben:

- `height` (Höhe) — Das Relief, seine Wände über ihrem Geröll zurückgewichen.
- `scree` (Maske) — Wo das Geröll liegt, nach seiner Tiefe (die Hälfte bei anderthalb Blöcken).
- `rock` (Maske) — Die kahlen Wände steiler als Wandwinkel.
- `wear` (Maske) — Wo die Wände am meisten Gestein abwarfen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `amount` | Zahl | 6 | 0 bis 200 Blöcke | Wie viel Gestein die steilsten Wände abwerfen, in Blöcken, um die sie zurückweichen. Meist 0 bis 32. |
| `angle` | Zahl | 40 | 15 bis 85 Grad | Hänge steiler als dieser sind kahler Fels, der abbröckelt. In Grad. |
| `talus` | Zahl | 32 | 10 bis 80 Grad | Der Schüttwinkel, in dem das Geröll steht: niedriger, breitere Schürzen. In Grad. |
| `chutes` | Zahl | 0.6 | 0 bis 1 | Wie viel mehr die Mulden der Wände abwerfen als ihre Rippen: höher, tiefere Rinnen zwischen schärferen Rippen. |
| `removal` | Zahl | 0.8 | 0 bis 1 | Wie viel des Gesteins, das in einen Fluss oder Bach fällt, dieser forträgt: 0 lässt Kegel in den Talbetten liegen. |
| `reach` | Zahl | 160 | 8 bis 2048 Blöcke | Wie weit sich das Geröll von den Wänden ausbreiten darf: weiter, langsamer. In Blöcken. Meist 32 bis 512. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Gletschertäler — `ice.valleys` {#glacial-valleys--icevalleys}

Die Täler, die genug Eis abführten, werden zu U-förmigen Trogtälern ausgeschürft: breite Böden, steile Wände, gekappte Sporne und hängende Seitentäler. Macht aus den V-förmigen Tälern, die Flüsse schneiden, die Trogtäler, die Gletscher hinterlassen, auf einmal, statt das Eis zu simulieren (das tut Gletscher, langsam): Jedes Tal, das mindestens Kleinster Gletscher entwässert, wird für das größte um Tiefe Blöcke abgesenkt, für die kleineren weniger, und um seine Achse zu einem U verbreitert, beim größten Breite Blöcke breit. Wo Trogtäler aufeinandertreffen, gewinnt das tiefste, sodass die Sporne dazwischen gekappt werden, Seitentäler über dem Haupttal hängen und die Böden gleichmäßig verlaufen, durch Mulden hindurch und unter dem Meer als Fjorde. Schneegrenze hält das Eis in den hohen Tälern; Schnee sagt, falls verbunden, wo sich Eis sammelt. Nutze es nach Erosion, vor Mikroerosion und Felssturz.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, dessen Täler das Eis ausschürft, bereits von Flüssen erodiert.
- `snow` (Maske, optional) — Wo sich Schnee zu Eis sammelt: Täler führen aus mehr davon mehr Eis ab. Leer gelassen: überall gleich viel Schnee.

Ausgaben:

- `height` (Höhe) — Das Relief, seine Täler zu Trogtälern ausgeschürft.
- `ice` (Maske) — Wo das Eis ausgeschürft hat, am stärksten auf den Böden der Trogtäler.
- `wear` (Maske) — Wo das Wasser den Boden abgetragen hat, am stärksten dort, wo es am tiefsten eingeschnitten hat: Flussbetten, Rinnen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `depth` | Zahl | 40 | 0 bis 1000 Blöcke | Wie tief das größte Trogtal unter das Flussbett ausgeschürft wird; kleinere weniger, sodass sie hängen bleiben. In Blöcken. Meist 0 bis 160. |
| `width` | Zahl | 160 | 8 bis 8192 Blöcke | Wie breit der Boden des größten Trogtals ist; kleinere schmaler. In Blöcken. Meist 16 bis 1000. |
| `smallest` | Zahl | 400 | 8 bis 8192 Blöcke | Die Seitenlänge der kleinsten Fläche, die in ein Tal entwässern muss, damit Eis es füllt: höher, weniger Trogtäler, nur die großen Täler. In Blöcken. Meist 64 bis 2048. |
| `shape` | Zahl | 0.5 | 0 bis 1 | 0 gerundete Trogtäler; 1 flache Böden, die scharf an ihre Wände stoßen. |
| `walls` | Zahl | 40 | 10 bis 80 Grad | Wie steil die Wände der Trogtäler von ihren Böden aufsteigen. In Grad. |
| `ela` | Zahl | -64 | -64 bis 2000 Blöcke | Täler darunter halten immer weniger Eis: -64, jedes Tal. In Blöcken. Meist -64 bis 320. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

Regentropfen laufen die Hänge hinab, tragen Rinnen und Rinnsale aus, wo sie schneller werden, und legen Erde ab, wo sie langsamer werden. Das feine Detail der Erosion: Jeder Regentropfen läuft bergab, nimmt Erde auf, wo er Fahrt aufnimmt, und lässt sie fallen, wo er langsamer wird, in Mulden und am Fuß der Hänge. Nutze es nach Stream erosion oder allein auf Hügeln und Klippen, für Rinnen, Rinnsale, Geröllfächer und weiche Talböden. Mehr Regen schneidet tiefer; Kapazität ist, wie viel ein Tropfen trägt; Radius, wie breit er abträgt.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das erodiert wird.
- `hardness` (Maske, optional) — Gestein, das widersteht: 1 wird zwanzigmal langsamer abgetragen als 0. Leer gelassen: überall weiches Gestein.
- `rainfall` (Maske, optional) — Wie viel Regen wo fällt: eine Niederschlagskarte, ein Regenschatten. Leer gelassen: überall gleich viel Regen.

Ausgaben:

- `height` (Höhe) — Das erodierte Relief.
- `flow` (Maske) — Wo Wasser fließt: 1 in den größten Flüssen, schwächer werdend bis hinauf zu den kleinsten Rinnsalen.
- `wear` (Maske) — Wo das Wasser den Boden abgetragen hat, am stärksten dort, wo es am tiefsten eingeschnitten hat: Flussbetten, Rinnen.
- `deposition` (Maske) — Wo das Abgetragene zur Ruhe kam: Schwemmfächer, Talböden, Deltas.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `rain` | Zahl | 1 | 0.05 bis 16 | Regentropfen je Wert der Simulation: mehr, tiefere Rinnen, langsamer. Meist 0.1 bis 4. |
| `erosion` | Zahl | 0.3 | 0 bis 1 | Wie schnell ein Tropfen Erde aufnimmt, wo er mehr tragen kann. |
| `deposition` | Zahl | 0.3 | 0 bis 1 | Wie schnell ein Tropfen ablegt, was er über sein Vermögen hinaus trägt. |
| `capacity` | Zahl | 4 | 0 bis 32 | Wie viel Erde ein schneller Tropfen an einem steilen Hang tragen kann. Meist 0.5 bis 16. |
| `evaporation` | Zahl | 0.02 | 0 bis 0.5 | Wie viel seines Wassers ein Tropfen bei jedem Schritt verliert: höher, kürzere Rinnen. |
| `radius` | Zahl | 6 | 1 bis 64 Blöcke | Wie breit ein Tropfen den Boden um sich herum abträgt. In Blöcken. |
| `inertia` | Zahl | 0.05 | 0 bis 0.95 | Wie sehr ein Tropfen seine Richtung beibehält, statt bergab abzubiegen: höher, geradere und längere Rinnen. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Thermische Erosion — `erosion.thermal` {#thermal-erosion--erosionthermal}

Loses Gestein rutscht Hänge hinab, die steiler als sein Schüttwinkel sind, und sammelt sich an ihrem Fuß als Geröll. Lässt Klippen zurückweichen und füllt den Fuß der Hänge mit Hangschutt, wie es Frost und Schwerkraft tun: Was steiler als Talus angle ist, gibt Material an die tieferen Nachbarn ab, bis es stabil ist. Mehr Durchläufe kommen diesem Winkel näher; Stärke ist, wie viel bei jeder bewegt wird; Hardness lässt Klippen aus hartem Gestein stehen, während weiche Bänke zerbröckeln. Der Ausgang Talus ist, wo Material zur Ruhe kam: Geröll, Kies, Schutt.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das abgetragen wird.
- `hardness` (Maske, optional) — Gestein, das hält: 1 zerbröckelt nie, 0 zerbröckelt, wie Stärke es sagt. Leer gelassen: überall dasselbe Gestein.

Ausgaben:

- `height` (Höhe) — Das abgetragene Relief.
- `talus` (Maske) — Wo Material zur Ruhe kam, nach seiner Menge (1 für 2 Blöcke und mehr).

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `angle` | Zahl | 35 | 5 bis 80 Grad | Der steilste Hang, an dem loses Material hält. In Grad. |
| `iterations` | Ganzzahl | 50 | 1 bis 1000 | Wie oft Material rutscht: mehr, näher am Schüttwinkel. |
| `strength` | Zahl | 0.5 | 0.01 bis 1 | Wie viel des zu Steilen bei jedem Durchlauf bewegt wird. |
| `strata` | Zahl | 0 | 0 bis 128 Blöcke | Die Dicke der Gesteinsbänke: Harte Bänke stehen als Klippen, während die weichen dazwischen zu Absätzen zurückbröckeln, eine Treppe aus Terrassen. 0: durchgehend ein Gestein. In Blöcken. Meist 0 bis 32. |
| `strata_hardness` | Zahl | 0.85 | 0 bis 1 | Wie sehr die harten Bänke widerstehen: 1 zerbröckelt nie. |
| `strata_share` | Zahl | 0.4 | 0.05 bis 0.95 | Wie viel jedes Bankpaars hartes Gestein ist: mehr, höhere Klippen und schmalere Absätze. |
| `strata_warp` | Zahl | 0.3 | 0 bis 2 | Wie weit die Bänke über das Land auf und ab wogen, in Bänken. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Sediment — `sediment.deposit` {#sediment--sedimentdeposit}

Loses Gestein und Erde, die steile Hänge abwerfen, laufen mit dem Wasser hinab und setzen sich ab, wo es langsamer wird: Schwemmfächer am Fuß der Berge, aufgefüllte Täler und Becken, Deltas am Meer. Legt ab, was die Berge abwerfen, ohne etwas einzuschneiden: Die steilen Hänge von Quelle geben über den Lauf Menge Blöcke Material ab, das Wasser trägt es seine Wege hinab und lässt es fallen, wo sie flacher werden, und breitet so Schwemmfächer an den Mündungen der Täler aus, flache Böden in Tälern und Becken und Deltas, wo Flüsse aufs Meer treffen. Nutze es nach Stream erosion oder an jedem Gebirge, um seinen Fuß sanft in die Ebenen übergehen zu lassen.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das abwirft und sammelt.
- `source` (Maske, optional) — Woher loses Material kommt (weiterhin nur von seinen steilen Hängen). Leer gelassen: jeder steile Hang.

Ausgaben:

- `height` (Höhe) — Das Relief mit seinem abgelagerten Sediment.
- `deposition` (Maske) — Wo das Abgetragene zur Ruhe kam: Schwemmfächer, Talböden, Deltas.
- `wear` (Maske) — Woher das Material kam.
- `sediment` (Maske) — Wie viel Sediment das Wasser am Ende mitführt: schlammige Flüsse, Kiesbetten.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `amount` | Zahl | 6 | 0 bis 200 Blöcke | Blöcke Material, die die steilsten Hänge über den Lauf abwerfen. Meist 0 bis 40. |
| `deposition` | Zahl | 0.7 | 0 bis 1 | Wie bereitwillig das Wasser fallen lässt, was es trägt: höher, kürzere und steilere Fächer; niedriger, Material weit die Täler hinab und ins Meer getragen. |
| `iterations` | Ganzzahl | 150 | 10 bis 2000 | Schritte auf jeder Stufe der Simulation: mehr, weiter ausgebreitete Fächer. |
| `creep` | Zahl | 0.05 | 0 bis 1 | Wie sehr der lose Boden kriecht und sich glättet. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Gletscher — `ice.glacier` {#glaciers--iceglacier}

Eis sammelt sich über der Schneegrenze, fließt die Täler hinab und schürft sie zu U-Formen aus, mit Karen an ihren Enden oben, Fjorden unter dem Meer und Moränen an ihren unteren Enden. Schnee über der Gleichgewichtslinie (ELA) wird zu Eis, das bergab fließt und unter der Linie schmilzt. Wo es gleitet, trägt es sein Bett ab: V-förmige Flusstäler werden zu breiten U-förmigen Trogtälern, ihre Talschlüsse zu sesselförmigen Karen, Seitentäler bleiben hängen, und Täler, die das Eis unter das Meer getragen hat, werden zu Fjorden. Moränen werden entlang seiner Ränder und dort abgelegt, wo es endet. Senke die Linie oder erhöhe Ansammlung für größere Gletscher; Stärke ist, wie tief sie schneiden.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das das Eis bedeckt.
- `snow` (Maske, optional) — Wo Schnee fällt (eine Schnee- oder Niederschlagskarte): bei 0 wächst kein Eis. Leer gelassen: überall gleich viel Schnee.

Ausgaben:

- `height` (Höhe) — Das Relief, vom Eis ausgeschürft, mit seinen abgelegten Moränen.
- `ice` (Maske) — Wo das Eis am Ende liegt, nach seiner Dicke (1 für 30 Blöcke und mehr).
- `wear` (Maske) — Wo das Wasser den Boden abgetragen hat, am stärksten dort, wo es am tiefsten eingeschnitten hat: Flussbetten, Rinnen.
- `deposition` (Maske) — Wo das Eis seine Moränen abgelegt hat, entlang seiner Ränder und dort, wo es endet.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `ela` | Zahl | 170 | -64 bis 320 Blöcke | Die Gleichgewichtslinie: Darüber sammelt sich Schnee zu Eis, darunter schmilzt das Eis. In Blöcken. Meist 60 bis 300. |
| `accumulation` | Zahl | 1 | 0 bis 10 | Wie schnell sich Eis über der Linie sammelt und darunter schmilzt: höher, dickere Gletscher, die weiter hinabreichen. Meist 0 bis 4. |
| `strength` | Zahl | 1 | 0 bis 10 | Wie tief das Eis sein Bett ausschürft. Meist 0 bis 4. |
| `iterations` | Ganzzahl | 800 | 10 bis 10000 | Schritte der Simulation: mehr, eine ältere Eiszeit, tiefere Trogtäler. |
| `moraines` | Zahl | 3 | 0 bis 32 Blöcke | Wie hoch die Schuttwälle entlang der Ränder des Eises stehen. In Blöcken. |
| `flow` | Zahl | 1 | 0 bis 10 | Wie bereitwillig das Eis fließt und gleitet: höher, dünnere und schnellere Gletscher. |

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

### Wind — `wind.erosion` {#wind--winderosion}

Der Wind weht losen Sand zu Dünen, zu Rücken, wo Sand reichlich ist, und zu Sicheln, wo er knapp ist, und trägt kahlen Fels ab, der ihm zugewandt ist. Verteilt Sand Blöcke losen Sand (wo die Maske Sand es sagt) und lässt den Wind ihn bearbeiten: Er hebt Sand im Freien an, trägt ihn einen Sprung windabwärts und lässt ihn im Windschatten jeder Erhebung fallen, sodass Dünen wachsen, mit sanften Rücken zum Wind und steilen Rutschhängen von ihm abgewandt. Viel Sand ergibt Querdünen; wenig ergibt Barchane. Abrasion schleift Fels, der dem Wind zugewandt ist, zu stromlinienförmigen Rücken (Yardangs). Verbinde einen Windvektor (den Wind von Klima), damit der Wind über das Land hinweg dreht.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Der Boden unter dem Sand.
- `sand` (Maske, optional) — Wo anfangs loser Sand liegt. Leer gelassen: überall Sand.
- `wind` (Vektor, optional) — Die Richtung des Windes an jeder Stelle. Leer gelassen: überall die Einstellung Richtung.

Ausgaben:

- `height` (Höhe) — Der Boden mit seinen Dünen.
- `sand` (Maske) — Wie tief der Sand liegt (1 für 8 Blöcke und mehr).
- `wear` (Maske) — Wo das Wasser den Boden abgetragen hat, am stärksten dort, wo es am tiefsten eingeschnitten hat: Flussbetten, Rinnen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `direction` | Zahl | 0 | 0 bis 360 Grad | Wohin der Wind weht: 0° Osten, 90° Süden. In Grad. |
| `sand_depth` | Zahl | 6 | 0 bis 64 Blöcke | Blöcke losen Sandes, die umhergeweht werden: viel, Querdünen; wenig, Sicheln. Meist 0 bis 24. |
| `hop` | Zahl | 12 | 1 bis 128 Blöcke | Wie weit ein Korn in einem Sprung fliegt: länger, größere Dünen in größerem Abstand. In Blöcken. Meist 4 bis 48. |
| `iterations` | Ganzzahl | 400 | 10 bis 10000 | Schritte der Simulation: mehr, größer und regelmäßiger gewachsene Dünen. |
| `strength` | Zahl | 1 | 0 bis 5 | Wie viel Sand der Wind bei jedem Schritt anhebt. |
| `abrasion` | Zahl | 0 | 0 bis 5 | Wie schnell verwehter Sand den kahlen Fels abschleift, der dem Wind zugewandt ist. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Abfluss — `water.flow` {#flow--waterflow}

Wohin der Regen abfließt, als Maske: hell in den Flüssen, schwächer werdend bis in jedes Rinnsal hinauf. Folgt dem Regen das Relief hinab, über Mulden und Ebenen bis zum Meer oder zum Rand des Geländes, und misst, wie viel Land durch jede Stelle entwässert. Nutze es, um Flussbetten, feuchte Talböden und Rinnen zu malen oder Vegetation zu steuern. Small streams zeigt mehr von den Rinnsalen neben den Flüssen.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, über das das Wasser fließt.
- `rainfall` (Maske, optional) — Wie viel Regen wo fällt: eine Niederschlagskarte, ein Regenschatten. Leer gelassen: überall gleich viel Regen.

Ausgaben:

- `flow` (Maske) — Wo Wasser fließt: 1 in den größten Flüssen, schwächer werdend bis hinauf zu den kleinsten Rinnsalen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `spread` | Zahl | 0.5 | 0 bis 1 | Wie sehr die kleinen Bäche neben den großen Flüssen sichtbar sind. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Flüsse — `water.rivers` {#rivers--waterrivers}

Flüsse, wo genug Land entwässert, ihre Betten und Ufer ins Relief gegraben, flussabwärts breiter und tiefer, mit Seen in tiefen Mulden. Folgt dem Regen bis zum Meer oder zum Rand des Geländes und legt überall dort einen Fluss, wo genug Land entwässert: ein Faden an seiner Quelle, breiter und tiefer, je mehr Wasser hinzukommt. Sein Wasser fließt nur abwärts, durchschneidet die Ränder flacher Mulden und füllt tiefe mit Seen. Schwelle legt fest, wie viele Flüsse es gibt; Breite und Tiefe die des größten; Ufer, wie sanft das Land zu ihnen abfällt. Wasser, das schon auf der Karte ist (an Wasser angeschlossen), bleibt erhalten, und Flüsse enden, wo sie es erreichen.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, über das die Flüsse laufen.
- `water` (Höhe, optional) — Schon vorhandenes Wasser (die Flüsse und Seen einer Karte): bleibt erhalten, und Flüsse enden darin. Leer gelassen: noch kein Wasser.

Ausgaben:

- `height` (Höhe) — Das Relief mit den gegrabenen Betten und Ufern der Flüsse.
- `rivers` (Maske) — 1 in den Flussbetten, über ihre Ufer auslaufend.
- `water` (Höhe) — Die Wasseroberfläche, wo Wasser ist, in Blöcken; anderswo weit unter dem Boden.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `threshold` | Zahl | 0.55 | 0 bis 1 | Wie viel Land in eine Stelle entwässern muss, damit dort ein Fluss fließt: höher, weniger und größere Flüsse. |
| `width` | Zahl | 14 | 1 bis 256 Blöcke | Die Breite des größten Flusses; die kleinsten sind ein Viertel davon. In Blöcken. Meist 2 bis 64. |
| `depth` | Zahl | 5 | 0.5 bis 64 Blöcke | Die Tiefe des größten Flusses. In Blöcken. Meist 1 bis 16. |
| `banks` | Zahl | 1 | 0 bis 8 | Wie weit die Ufer zum Wasser abfallen, in Flussbreiten. Meist 0 bis 4. |
| `meander` | Zahl | 0.5 | 0 bis 3 | Wie weit sich die Flüsse um den Weg des Wassers winden, in Flussbreiten: 0 folgt ihm gerade. Meist 0 bis 1.5. |
| `lakes` | Zahl | 0.5 | 0 bis 1 | Welche Mulden Seen halten, statt durchschnitten zu werden: 0 keine, 1 jede Mulde, die einen Block tief ist. |
| `sea` | Zahl | 62 | -64 bis 320 Blöcke | Flüsse enden, wo der Boden darunter abtaucht. In Blöcken. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Seen — `water.lakes` {#lakes--waterlakes}

Jede Mulde füllt sich bis dorthin, wo sie überläuft: mit Wasser oder mit Boden. Findet jede Mulde des Reliefs, wo sich Regen sammeln würde, und füllt sie bis zu der Höhe, auf der sie überläuft. Menge 0 macht Seen daraus; 1 füllt sie mit Boden, wie es Sediment täte, und glättet das Land; dazwischen beides. Was unter dem Meeresspiegel liegt, gehört zum Meer, nicht zu einem See.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, dessen Mulden sich füllen.

Ausgaben:

- `height` (Höhe) — Das Relief, seine Mulden so weit mit Boden gefüllt, wie Menge es sagt.
- `lakes` (Maske) — Wo die Seen sind, nach ihrer Tiefe (1 für anderthalb Blöcke und mehr).
- `water` (Höhe) — Die Wasseroberfläche, wo Wasser ist, in Blöcken; anderswo weit unter dem Boden.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `amount` | Zahl | 0 | 0 bis 1 | Wie viel jeder Mulde sich mit Boden statt mit Wasser füllt: 0, Seen; 1, flacher Boden. |
| `sea` | Zahl | 62 | -64 bis 320 Blöcke | Darunter gehören die Mulden zum Meer: Mulden laufen in es über. In Blöcken. |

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

### Meer — `water.sea` {#sea--watersea}

Das Meer bis zu einer Höhe, wo der Rand des Geländes es hereinlässt, und die Küste darum herum. Flutet das Relief vom Rand des Geländes aus bis Niveau: Tiefer Boden hinter höherem bleibt trocken, es sei denn, Connected ist aus. Seine Maske Ufer folgt der Küste, ein Höhenband um das Niveau, für Strände und den Fuß von Klippen.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das das Meer flutet.

Ausgaben:

- `height` (Höhe) — Das Relief, wie es ist.
- `water` (Höhe) — Die Wasseroberfläche, wo Wasser ist, in Blöcken; anderswo weit unter dem Boden.
- `shore` (Maske) — Ein Band entlang der Küste, Ufer Blöcke Höhe zu beiden Seiten des Niveaus.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `level` | Zahl | 62 | -64 bis 320 Blöcke | Die Oberfläche des Meeres. In Blöcken. |
| `shore` | Zahl | 4 | 0.5 bis 64 Blöcke | Wie viele Blöcke Höhe zu beiden Seiten des Niveaus die Küste einnimmt. Meist 0.5 bis 16. |
| `connected` | Wahrheitswert | true |  | Nur wo das Meer vom Rand des Geländes hereinkommt; aus, ist jede Stelle unter dem Niveau Meer. |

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

Wasser, das die Hänge hinabläuft, trägt Erde von den Höhen in die Täler: Rinnen, geglättete Hänge, Schwemmfächer. Regen ist, wie viele Tropfen auf jeden Wert fallen; Erosion und Ablagerung, wie viel Erde ein Tropfen aufnimmt und zurücklässt; Kapazität, wie viel er tragen kann; Evaporation, wie schnell er verdunstet; Radius der Pinsel, mit dem ein Tropfen abträgt, in Blöcken.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `in` (Höhe) — Das Relief, auf dem er arbeitet.

Ausgaben:

- `height` (Höhe) — Das abgetragene Relief.
- `flow` (Maske) — Wo Wasser floss.
- `deposits` (Maske) — Wo sich Erde absetzte.
- `wear` (Maske) — Wo Erde aufgenommen wurde.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `rain` | Zahl | 1 | 0 bis 20 | Tropfen auf jeden Wert. |
| `erosion` | Zahl | 0.3 | 0 bis 1 | Wie viel Erde ein Tropfen aufnimmt. |
| `deposition` | Zahl | 0.3 | 0 bis 1 | Wie viel Erde ein Tropfen zurücklässt. |
| `capacity` | Zahl | 4 | 0 bis 64 | Wie viel Erde ein Tropfen tragen kann. |
| `evaporation` | Zahl | 0.02 | 0 bis 0.5 | Wie schnell ein Tropfen verdunstet. |
| `radius` | Zahl | 6 | 1 bis 64 Blöcke | Der Pinsel, mit dem ein Tropfen abträgt. In Blöcken. |
| `seed` | Ganzzahl | 5 | 0 bis 4294967295 | Ein anderer Seed lässt den Regen anders fallen. |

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

Flüsse, dort gezogen, wo das Wasser des ganzen Geländes fließt, flussabwärts breiter und tiefer, in ihre Täler gegraben, mit Seen in den Mulden, die sie durchqueren. Schwelle ist, wie viel Land in eine Stelle entwässern muss, damit dort ein Fluss fließt (höher: weniger, größere Flüsse); Tiefe und Breite die des größten; Meer die Höhe, auf der Flüsse enden; Ufer, wie weit die Ufer abfallen, in Flussbreiten; Seen, welche Mulden Seen halten.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `in` (Höhe) — Das Relief, auf dem er arbeitet.
- `water_level` (Höhe, optional) — Schon vorhandenes Wasser (die Flüsse eines anderen Knotens).

Ausgaben:

- `height` (Höhe) — Das Relief mit den gegrabenen Flüssen.
- `rivers` (Maske) — Wo sie fließen.
- `water` (Höhe) — Die Höhe des Wassers.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `threshold` | Zahl | 0.55 | 0 bis 1 | Wie viel Land in eine Stelle entwässern muss, damit dort ein Fluss fließt. |
| `depth` | Zahl | 5 | 0 bis 100 Blöcke | Die Tiefe des größten Flusses. In Blöcken. |
| `width` | Zahl | 14 | 1 bis 400 Blöcke | Die Breite des größten Flusses. In Blöcken. |
| `sea` | Zahl | 63 | -10000 bis 320 Blöcke | Der Meeresspiegel, an dem Flüsse enden (−10000: kein Meer). In Blöcken. |
| `banks` | Zahl | 1 | 0 bis 10 | Wie weit die Ufer zum Wasser abfallen, in Flussbreiten. |
| `lakes` | Zahl | 0.5 | 0 bis 1 | Welche der Mulden, die die Flüsse durchqueren, Seen halten. |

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

Die Mulden, die Wasser füllen würde, gefüllt: Seen und flache Talböden. Menge reicht von nichts (0) bis jede Mulde voll (1); Meer ist die Höhe, unter der eine Mulde zum Meer gehört, nicht zu einem See.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `in` (Höhe) — Das Relief, auf dem er arbeitet.

Ausgaben:

- `height` (Höhe) — Das Relief.
- `lakes` (Maske) — Wo die Seen sind.
- `water` (Höhe) — Die Höhe der Seen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `amount` | Zahl | 1 | 0 bis 1 | Von nichts bis jede Mulde voll. |
| `sea` | Zahl | 63 | -10000 bis 320 Blöcke | Der Meeresspiegel (−10000: kein Meer). In Blöcken. |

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

Ein Meeresspiegel: wo der Boden unter Wasser liegt, und seine Küste. Niveau ist die Höhe des Meeres; Ufer, wie breit die Küste ist, in Blöcken Höhe um es herum.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `in` (Höhe) — Das Relief, auf dem er arbeitet.

Ausgaben:

- `height` (Höhe) — Das Relief.
- `water` (Maske) — Wo das Meer ist.
- `shore` (Maske) — Seine Küste.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `level` | Zahl | 62 | -64 bis 320 Blöcke | Die Höhe des Meeres. In Blöcken. |
| `shore` | Zahl | 4 | 0 bis 100 Blöcke | Wie breit die Küste ist, in Blöcken Höhe. |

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

Wo das Wasser des Geländes fließt und sich sammelt. Streuung ist, wie sehr kleine Rinnsale neben den großen Flüssen sichtbar sind.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `in` (Höhe) — Das Relief, auf dem er arbeitet.

Ausgaben:

- `mask` (Maske) — Wo Wasser fließt, 1 in den größten Flüssen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `spread` | Zahl | 0.5 | 0 bis 1 | Wie sehr kleine Rinnsale neben den großen Flüssen sichtbar sind. |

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

## Klima {#climate}

### Temperatur — `climate.temperature` {#temperature--climatetemperature}

Wie warm jede Stelle ist: wärmer zu einer Seite des Geländes hin, kälter mit der Höhe, milder am Meer. Toward ist die warme Seite (90 für den Süden, wie auf der Nordhalbkugel); die Temperatur reicht von Cold auf der fernen Seite bis Warm auf dieser. Lapse zieht für alle 100 Blöcke über dem Meer Grade ab, sodass Gipfel gefrieren; Sea moderation zieht das Meer zu milden 12 °C hin. Variation fügt langsame wärmere und kältere Flecken hinzu. Speise damit Biome und die Temperatur der Map Output.

Eingänge:

- `height` (Höhe, optional) — Das Relief (flach auf Meereshöhe, wenn nicht verbunden).

Ausgaben:

- `temperature` (Maske) — 0 für −30 °C, 1 für +45 °C.
- `celsius` (Höhe) — Die Temperatur in °C.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `toward` | Zahl | 90 | -360 bis 360 Grad | Die warme Seite, in Grad (0 Osten, 90 Süden). |
| `warm` | Zahl | 28 | -30 bis 45 °C | Die Temperatur am warmen Rand, in °C. Ein Feld, das am Eingang `@warm` angeschlossen ist, steuert sie Stelle für Stelle. |
| `cold` | Zahl | -8 | -30 bis 45 °C | Die Temperatur am kalten Rand, in °C. Ein Feld, das am Eingang `@cold` angeschlossen ist, steuert sie Stelle für Stelle. |
| `lapse` | Zahl | 5 | 0 bis 30 °C | Um wie viele Grad es je 100 Blöcke über dem Meer kälter wird. In °C. |
| `sea_moderation` | Zahl | 0.3 | 0 bis 1 | Wie sehr das Meer zu milden 12 °C hinzieht. |
| `variation` | Zahl | 2 | 0 bis 20 °C | Wie sehr langsame wärmere und kältere Flecken sie verändern, in °C. |
| `variation_scale` | Zahl | 3000 | 32 bis 65536 Blöcke | Die Größe dieser Flecken, in Blöcken. Meist 200 bis 10000. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Wind — `climate.wind` {#wind--climatewind}

Der vorherrschende Wind über dem Gelände, um hohes Gelände herumgelenkt. Richtung ist, wohin der Wind weht (0 Osten, 90 Süden): Die Westwinde Europas wehen nach Osten. Deflection ist, wie sehr das Relief ihn ablenkt, statt ihn aufsteigen zu lassen. Der Ausgang ist eine Richtung und eine Stärke an jeder Stelle, für Dünen, Regen und Winderosion.

Eingänge:

- `height` (Höhe, optional) — Das Relief (flach auf Meereshöhe, wenn nicht verbunden).

Ausgaben:

- `wind` (Vektor) — Wohin der Wind weht und wie stark.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `direction` | Zahl | 0 | -360 bis 360 Grad | Wohin der Wind weht, in Grad (0 Osten, 90 Süden). |
| `strength` | Zahl | 1 | 0 bis 10 | Wie stark er ist. |
| `deflection` | Zahl | 0.5 | 0 bis 1 | Wie sehr das Relief ihn ablenkt. |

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

### Rainfall — `climate.rainfall` {#rainfall--climaterainfall}

Wo Regen fällt: Luft trägt Feuchtigkeit vom Meer windabwärts und verliert sie beim Aufsteigen, sodass dem Wind zugewandte Hänge nass sind und das Land hinter Bergen trocken. Richtung ist, wohin der Wind weht. Moisture ist, wie feucht die Luft hereinkommt; Orographic, wie viel Regen aufsteigende Luft abgibt (hoch: tiefe Regenschatten hinter Gebirgen); Refill, wie schnell die Luft über dem Meer wieder Feuchtigkeit aufnimmt; Drying, wie schnell sie über flachem Land ausregnet. Berechnet über das ganze Gelände in der Auflösung der Simulationen; das Ergebnis reicht von 0 (am trockensten) bis 1 (am nassesten).

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief, das die Luft überquert.

Ausgaben:

- `rain` (Maske) — Wie viel Regen fällt, von 0 bis 1.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `direction` | Zahl | 0 | -360 bis 360 Grad | Wohin der Wind weht, in Grad (0 Osten, 90 Süden). |
| `moisture` | Zahl | 1 | 0 bis 4 | Wie feucht die Luft hereinkommt. |
| `orographic` | Zahl | 1 | 0 bis 10 | Wie viel Regen aufsteigende Luft abgibt. |
| `refill` | Zahl | 0.5 | 0 bis 10 | Wie schnell die Luft über dem Meer wieder Feuchtigkeit aufnimmt. |
| `drying` | Zahl | 0.5 | 0 bis 10 | Wie schnell sie über flachem Land ausregnet. |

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

### Feuchte — `climate.humidity` {#humidity--climatehumidity}

Wie feucht jede Stelle ist: feucht am Meer, trockener landeinwärts, nasser, wo Regen fällt. Inland ist, wie weit vom Meer die Luft feucht bleibt. Verbinde Rainfall für Regenschatten und nasse Luvhänge; Rain weight ist, wie viel er gegenüber der Nähe zum Meer zählt. Variation fügt langsame Flecken hinzu; Irregularity lässt das feuchte Band an der Küste entlang breiter und schmaler werden, sodass Wälder dem Ufer nicht in einer einzigen Breite folgen. Speise damit Biome und die Feuchte der Map Output.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (Höhe) — Das Relief: Was unter dem Meeresspiegel liegt, ist Meer.
- `rainfall` (Maske, optional) — Wie viel Regen fällt (allein die Nähe zum Meer, wenn nicht verbunden).

Ausgaben:

- `humidity` (Maske) — Von 0 (trocken) bis 1 (feucht).

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `inland` | Zahl | 1500 | 1 bis 65536 Blöcke | Wie weit vom Meer die Luft feucht bleibt, in Blöcken. Meist 100 bis 8000. |
| `rain_weight` | Zahl | 0.6 | 0 bis 1 | Wie viel der Niederschlag gegenüber der Nähe zum Meer zählt. |
| `variation` | Zahl | 0.1 | 0 bis 1 | Wie sehr langsame Flecken sie verändern. |
| `irregularity` | Zahl | 0.5 | 0 bis 1 | Wie sehr das feuchte Küstenband entlang der Küste breiter und schmaler wird, statt eine Breite zu halten. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

### Biome — `climate.biomes` {#biomes--climatebiomes}

Die Biome des Spiels aus dem Klima: Ozeane nach ihrer Wärme, Strände, Flüsse, Gipfel und Wiesen nach der Höhe, und an Land eine Tabelle aus Temperatur gegen Feuchte. Verbinde Temperatur und Feuchte (sowie Höhe und Wasser für Ozeane, Strände, Flüsse und Gipfel). Über Gipfel Blöcken über dem Meer liegen vereiste, zerklüftete oder steinige Gipfel, Wiesen und Haine knapp darunter; innerhalb von Strand Blöcken um den Meeresspiegel Strände. An Land: verschneite Ebenen und Taiga in der Kälte, Ebenen und Wälder im Milden, Savanne und Sumpf im Warmen, Wüste, Tafelberge und Dschungel in der Hitze. Der Ausgang Biom geht an die Map Output; der Ausgang Farbe zeigt sie, wie Karten es tun.

Eingänge:

- `temperature` (Maske) — Die Temperatur, wie ein Knoten Temperatur sie liefert.
- `humidity` (Maske) — Die Feuchte, von 0 bis 1.
- `height` (Höhe, optional) — Das Relief, für Ozeane, Strände und Gipfel (überall Land, wenn nicht verbunden).
- `water` (Höhe, optional) — Die Wasseroberfläche, für Flüsse und Seen.

Ausgaben:

- `biome` (Biom) — Das Biom jeder Stelle.
- `color` (Farbe) — Die Farbe jedes Bioms, wie Karten sie zeigen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `peaks` | Zahl | 170 | 0 bis 4096 Blöcke | Wie hoch über dem Meer die Gipfel beginnen, in Blöcken. Meist 0 bis 300. |
| `beach` | Zahl | 3 | 0 bis 64 Blöcke | Wie hoch über das Meer Strände reichen, in Blöcken. |
| `wiggle` | Zahl | 0.5 | 0 bis 1 | Wie sehr die Grenzen zwischen Biomen umherwandern, statt den glatten Linien des Klimas zu folgen. |
| `wiggle_scale` | Zahl | 300 | 16 bis 16000 Blöcke | Die Größe der Wanderungen der Grenzen, in Blöcken. Meist 50 bis 2000. |
| `seed` | Seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens abgeleitet. |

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

## Masken {#masks}

### Höhe — `mask.height` {#height--maskheight}

Wo der Boden zwischen zwei Höhen liegt: 1 von Von bis Bis, über Softness zu beiden Seiten auslaufend. Wählt Höhenbänder aus: die verschneiten Gipfel (Von hoch, Bis ganz oben), das tiefe Land am Meer, ein Waldgürtel. Höhen sind in Blöcken, wie die des Reliefs; Softness lässt die Ränder auslaufen, sodass sich mischt, was durch die Maske gemalt wird.

Eingänge:

- `height` (Höhe) — Das Relief, das gemessen wird.

Ausgaben:

- `mask` (Maske) — 1 zwischen Von und Bis.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `from` | Zahl | 90 | -2048 bis 4096 Blöcke | Die Unterkante des Bandes, in Blöcken. Meist -64 bis 320. |
| `to` | Zahl | 200 | -2048 bis 4096 Blöcke | Die Oberkante des Bandes, in Blöcken. Meist -64 bis 320. |
| `softness` | Zahl | 10 | 0 bis 1024 Blöcke | Wie weit die Ränder auslaufen, in Blöcken. Meist 0 bis 60. |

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

### Hang — `mask.slope` {#slope--maskslope}

Wo der Boden steil ist: 0 unter Von Grad, 1 über Bis, ein sanfter Übergang dazwischen (und wieder 0 über Upper, falls gesetzt). Wählt Hänge nach ihrer Steilheit aus: Klippen für Fels, sanften Boden für Gras und Schnee (umgekehrt). Upper behält nur ein Band von Hängen (Geröll zwischen 30° und 40° etwa). Die Neigung wird zwischen benachbarten Werten gemessen, sodass eine grobe Vorschau Hänge etwas sanfter zeigt als der endgültige Bau.

Eingänge:

- `height` (Höhe) — Das Relief, das gemessen wird.

Ausgaben:

- `mask` (Maske) — 1, wo es steil ist.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `from` | Zahl | 25 | 0 bis 90 Grad | Hänge, die sanfter sind als dieser, sind 0. In Grad. |
| `to` | Zahl | 45 | 0 bis 90 Grad | Hänge, die steiler sind als dieser, sind 1. In Grad. |
| `upper` | Zahl | 90 | 0 bis 90 Grad | Hänge, die steiler sind als dieser, sind wieder 0 (90: keine). In Grad. |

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

### Krümmung — `mask.curvature` {#curvature--maskcurvature}

Wo sich der Boden zu Rücken wölbt oder zu Tälern einsenkt, im gewünschten Maßstab. Vergleicht das Relief mit seiner eigenen Glättung über Maßstab Blöcke: höher als seine Umgebung ist ein Rücken, tiefer eine Mulde. Ein kleiner Maßstab findet Rinnen und Kämme, ein großer Täler und Sporne. Sensitivity sagt, wie schwach eine Wölbung oder Mulde sein darf, um 1 zu erreichen. Rücken nehmen Fels und Wind auf, Mulden Erde, Wasser und Schneeverwehungen.

Eingänge:

- `height` (Höhe) — Das Relief, das gemessen wird.

Ausgaben:

- `mask` (Maske) — 1 auf Rücken oder in Mulden, je nach Modus.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `mode` | Auswahl | `convex` | `convex`, `concave`, `both` | Rücken, Mulden oder beides. `convex`: Wo sich der Boden wölbt: Kämme, Rücken, die Kanten von Klippen. `concave`: Wo sich der Boden einsenkt: Täler, Rinnen, der Fuß von Hängen. `both`: 0.5 auf ebenem Boden, gegen 1 in Mulden und gegen 0 auf Rücken. |
| `scale` | Zahl | 32 | 2 bis 8192 Blöcke | Die Größe der gesuchten Rücken und Mulden, in Blöcken. Meist 4 bis 512. |
| `sensitivity` | Zahl | 0.5 | 0 bis 1 | Wie schwach eine Wölbung oder Mulde sein darf, um 1 zu erreichen. |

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

### Ausrichtung — `mask.facing` {#facing--maskfacing}

Wo Hänge in eine Richtung zeigen: 1 an Hängen, die ihr zugewandt sind, innerhalb von Streuung Grad auslaufend, 0 auf flachem Boden. Richtung ist, wohin die Hänge schauen (0 Osten, 90 Süden, 180 Westen, 270 Norden). Nordhänge halten auf der Nordhalbkugel Schnee und Moos, Südhänge sind trocken und sonnig; Hänge, die dem vorherrschenden Wind zugewandt sind, bekommen seinen Regen. Boden, der flacher als Min slope ist, zeigt nirgendwohin.

Eingänge:

- `height` (Höhe) — Das Relief, das gemessen wird.

Ausgaben:

- `mask` (Maske) — 1 an Hängen, die nach Richtung zeigen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `direction` | Zahl | 270 | -360 bis 360 Grad | Wohin die Hänge schauen, in Grad (0 Osten, 90 Süden, 270 Norden). |
| `spread` | Zahl | 90 | 1 bis 180 Grad | Wie weit von Richtung abweichend ein Hang noch zählt, in Grad. |
| `min_slope` | Zahl | 5 | 0 bis 45 Grad | Boden, der flacher ist als dieser, zeigt nirgendwohin. In Grad. |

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

### Sunlight — `mask.exposure` {#sunlight--maskexposure}

Wie viel Sonnenlicht der Boden von einer Sonne in gegebener Richtung und Höhe erhält: 1 ihr zugewandt, 0 abgewandt. Azimuth ist, wo die Sonne steht (0 Osten, 90 Süden, 180 Westen), Elevation, wie hoch über dem Horizont. Flacher Boden erhält den Sinus der Höhe. Sonnige Hänge trocknen aus und verlieren ihren Schnee zuerst; schattige halten Moos, Eis und Wälder, die die Kälte mögen.

Eingänge:

- `height` (Höhe) — Das Relief, das gemessen wird.

Ausgaben:

- `mask` (Maske) — Der Anteil vollen Sonnenlichts.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `azimuth` | Zahl | 90 | -360 bis 360 Grad | Wo die Sonne steht, in Grad (0 Osten, 90 Süden). |
| `elevation` | Zahl | 35 | 0 bis 90 Grad | Wie hoch die Sonne über dem Horizont steht, in Grad. |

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

### Openness — `mask.occlusion` {#openness--maskocclusion}

Wie offen zum Himmel der Boden ist: 1 auf Gipfeln und Ebenen, weniger in Schluchten, Rinnen und am Fuß von Klippen. Schaut sich um jede Stelle in Directions Richtungen bis zu Radius Blöcke weit um und ermittelt, wie hoch der Horizont aufsteigt. Enge Täler, Spalten und der Fuß von Wänden sind dunkel; im Dunkeln halten sich Moos, Schattenpflanzen und alter Schnee. Große Radien werden auf einer gröberen Stufe berechnet.

Eingänge:

- `height` (Höhe) — Das Relief, das gemessen wird.

Ausgaben:

- `mask` (Maske) — 1 offen zum Himmel, weniger, wo der Horizont aufsteigt.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `radius` | Zahl | 64 | 2 bis 4096 Blöcke | Wie weit um jede Stelle nach dem Horizont gesucht wird, in Blöcken. Meist 4 bis 512. |
| `directions` | Ganzzahl | 8 | 4 bis 32 | In wie viele Richtungen geschaut wird. |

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

### Schnee — `mask.snow` {#snow--masksnow}

Wo Schnee liegt: oberhalb einer Schneegrenze, tiefer auf nordseitigen Hängen und in Mulden, in die er geweht wird, nie auf Hängen, die zu steil sind, um ihn zu halten. Linie ist die Höhe, oberhalb derer auf offenem Gelände Schnee liegt, Softness, wie allmählich er einsetzt. North bias senkt die Grenze auf nordseitigen Hängen (der Schattenseite), Drift füllt Mulden, Breakup franst den Rand in Flecken aus. Max slope hält Klippen schneefrei. Tiefe hebt, wenn größer als 0, außerdem den Ausgang Höhe um die Schneetiefe an.

Eingänge:

- `height` (height) — Das Relief, das gemessen wird.

Ausgänge:

- `mask` (mask) — 1 unter Schnee.
- `height` (height) — Das Relief mit der Schneedecke darauf.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `line` | number | 180 | -2048 bis 4096 Blöcke | Die Höhe, oberhalb derer auf offenem Gelände Schnee liegt, in Blöcken. Meist -64 bis 320. Ein mit dem Eingang `@line` verbundenes Feld steuert sie von Ort zu Ort. |
| `softness` | number | 20 | 0 bis 512 Blöcke | Wie allmählich der Schnee um die Grenze herum einsetzt, in Blöcken. Meist 0 bis 100. |
| `max_slope` | number | 40 | 0 bis 90 Grad | Hänge, die steiler sind, bleiben schneefrei. In Grad. |
| `north_bias` | number | 20 | 0 bis 512 Blöcke | Um wie viel tiefer die Grenze auf nordseitigen Hängen liegt, in Blöcken. Meist 0 bis 100. |
| `drift` | number | 0.5 | 0 bis 1 | Wie viel Schnee sich in Mulden sammelt. |
| `breakup` | number | 0.3 | 0 bis 1 | Wie stark der Rand des Schnees in Flecken ausfranst. |
| `depth` | number | 0 | 0 bis 64 Blöcke | Wie tief der Schnee auf dem Ausgang Höhe ist, in Blöcken. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

### Wetness — `mask.wetness` {#wetness--maskwetness}

Wo der Boden feucht bleibt: wo viel Wasser zusammenkommt und es flach ist (mit einer Flow-Maske) oder in flachen Mulden. Ist eine Flow-Maske aus einer Erosion verbunden, ist dies der topografische Feuchteindex: Je mehr Wasser durch eine Stelle fließt und je flacher sie ist, desto feuchter. Ohne eine solche Maske gelten flache Mulden von Scale Blöcken als feucht. Feuchter Boden trägt Moos, Schlamm, Schilf, Sümpfe und dichten Wald.

Eingänge:

- `height` (height) — Das Relief, das gemessen wird.
- `flow` (mask, optional) — Wie viel Wasser durch jede Stelle fließt, aus einer Erosion (ohne Verbindung entscheiden die Mulden).

Ausgänge:

- `mask` (mask) — 1, wo der Boden feucht bleibt.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `scale` | number | 32 | 2 bis 512 Blöcke | Die Größe der Mulden, die zählen, in Blöcken (ohne Flow). Meist 4 bis 256. |
| `sensitivity` | number | 0.5 | 0 bis 1 | Wie wenig Wasser oder Vertiefung genügt, um als feucht zu gelten. |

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

### Abstand — `mask.distance` {#distance--maskdistance}

Wie weit jede Stelle von der Maske entfernt liegt: 1 auf der Maske, nach Reichweite Blöcken auf 0 abfallend, und der Abstand selbst in Blöcken. Gib ihm, wo etwas ist — das Meer, Flüsse, eine Straße, eine gemalte Fläche — und du bekommst einen Streifen darum herum: Strände und Schilf am Wasser, einen Saum entlang einer Klippe, Wälder, die sich von Flüssen weg lichten. Schwelle legt fest, ab wann die Maske als vorhanden gilt. Wird über das ganze Gelände in der Auflösung der Simulationen berechnet.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `mask` (mask) — Die Maske, mit der gearbeitet wird.

Ausgänge:

- `mask` (mask) — 1 auf der Maske, 0 in Reichweite Blöcken Entfernung.
- `distance` (height) — Der Abstand zur Maske, in Blöcken.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `threshold` | number | 0.5 | 0 bis 1 | Ab wann die Maske als vorhanden gilt. |
| `reach` | number | 200 | 1 bis 65536 Blöcke | Wie weit von der Maske entfernt der erste Ausgang auf 0 abfällt, in Blöcken. Meist 4 bis 2000. |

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

### Schwelle — `mask.threshold` {#threshold--maskthreshold}

Eine scharf gemachte Maske: 1 oberhalb von At, 0 darunter, über Softness hinweg. Macht aus einer weichen Maske (oder einem beliebigen Feld) eine klar begrenzte. Softness 0 ergibt eine harte Kante; ein wenig Weichheit verhindert Treppenstufen.

Eingänge:

- `mask` (mask) — Die Maske, mit der gearbeitet wird.

Ausgänge:

- `mask` (mask) — 1 oberhalb von At.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `at` | number | 0.5 | -4096 bis 4096 | Der Wert, bei dem die Maske von 0 auf 1 wechselt. Meist 0 bis 1. |
| `softness` | number | 0.05 | 0 bis 4096 | Wie breit der Übergang ist. Meist 0 bis 0.5. |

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

### Umkehren — `mask.invert` {#invert--maskinvert}

Eine umgedrehte Maske: 1, wo sie 0 war, 0, wo sie 1 war. Überall dort, wo die Maske nicht ist: sanftes Gelände aus einer Hangmaske, offenes Land aus einer Waldmaske, Land aus einer Meeresmaske.

Eingänge:

- `mask` (mask) — Die Maske, mit der gearbeitet wird.

Ausgänge:

- `mask` (mask) — 1 − die Maske.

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

### Grow or shrink — `mask.expand` {#grow-or-shrink--maskexpand}

Eine Maske, um Radius Blöcke nach außen gewachsen oder mit negativem Radius nach innen geschrumpft. Lass eine Flussmaske zu ihren Ufern wachsen, eine Straße zu ihren Randstreifen; schrumpfe eine Landmaske von der Küste weg, einen Wald von seinem Rand. Große Radien werden auf einer gröberen Stufe berechnet und kommen glatt zurück.

Eingänge:

- `mask` (mask) — Die Maske, mit der gearbeitet wird.

Ausgänge:

- `mask` (mask) — Die gewachsene oder geschrumpfte Maske.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `radius` | number | 8 | -4096 bis 4096 Blöcke | Wie weit die Maske wächst, in Blöcken (negativ: schrumpft). Meist -128 bis 128. |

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

## Farben {#colours}

### SatMap — `color.satmap` {#satmap--colorsatmap}

Färbt den Boden, wie Satellitenbilder von Gebirgen ihn zeigen: nach Höhe und Hangneigung, dunkler in Rinnen und wo Wasser fließt, Sediment in den Tälern, aus einer Palette. Verbinde das Relief mit Höhe; verbinde auch die Masken Flow, Wear und Ablagerung eines Erosion- oder Mikroerosion-Knotens sowie Geröll und Fels eines Felssturz-Knotens, damit die Farben seinen Rinnen, Schwemmkegeln, Schutthalden und Wänden folgen. Die Palette gibt die Farben des Bodens über die Höhe (Erde, Gras, Schnee) und die des Felsens vor: Hänge, die steiler als Fels ab sind, nehmen die Farben des Felsens an, durch Variation ausgefranst. Mulden und die Wege des Wassers dunkeln zur Rinnenfarbe hin ab, Grate hellen auf (Cavity, Flow), abgetragener Boden zeigt Fels (Wear), Ablagerungen nehmen die Farbe des Sediments an (Ablagerung), Schutt einen helleren gebrochenen Fels (Geröll) und nackte Wände die des Felsens (Klippen). Detail dunkelt und hellt die feinsten Rillen und Rippen ab bzw. auf; Tones gibt dem Fels Schichten und Körnung und den Farben wärmere und kühlere Flecken. Auto verteilt die Palette vom tiefsten bis zum höchsten Gelände des Reliefs. Eigene verwendet die Verläufe und Farben von Custom palette: Fang mit einer Palette an, die dir gefällt, und ändere sie. Speise damit den Albedo-Eingang des Map Output: Die Blöcke, die den Farben am nächsten kommen, werden gewählt, wenn Gelände leer bleibt. Der Ausgang Fels ist eine Maske, wo Fels zu sehen ist, für Terrain layers.

Eingänge:

- `height` (height) — Das Relief, das gefärbt wird.
- `flow` (mask, optional) — Wo Wasser fließt (der Flow-Ausgang eines Erosion-Knotens): zur Rinnenfarbe hin abgedunkelt.
- `wear` (mask, optional) — Wo der Boden abgetragen wurde (der Wear-Ausgang eines Erosion-Knotens): Fels kommt zum Vorschein.
- `deposition` (mask, optional) — Wo sich Sediment abgesetzt hat (der Ausgang Ablagerung eines Erosion-Knotens): die Sedimentfarbe.
- `scree` (mask, optional) — Wo Schutt liegt (der Ausgang Geröll eines Felssturz-Knotens): gebrochener Fels, heller als die Wände.
- `cliffs` (mask, optional) — Nackte Wände (der Ausgang Fels eines Felssturz-Knotens): die Farben des Felsens, unabhängig von der Hangneigung.

Ausgänge:

- `color` (color) — Die Farben.
- `rock` (mask) — 1, wo die Farben des Felsens zu sehen sind.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `palette` | choice | `alpine` | `alpine`, `olive`, `ochre`, `desert`, `badlands`, `highlands`, `tundra`, `volcanic`, `stone`, `tropical`, `custom` | Die Farben, nach Satellitenbildern echter Gebirge, oder Eigene. `alpine`: Grüne Täler, olivgrüne und braune Wiesen, grauer Fels, Schnee auf den Gipfeln. `olive`: Olivgrünes Gras auf sanften Hängen, grauer Fels auf steilen. `ochre`: Trockener ockerfarbener Boden, dunkelbrauner Fels in den Rinnen und an den Klippen. `desert`: Heller Sand auf den Ebenen, roter Fels an den Hängen. `badlands`: Bänder aus rotem, orangem und cremefarbenem Fels nach Höhe. `highlands`: Grüne Hügel, olivgrünes Moorland, graue Felszacken. `tundra`: Olivgrünes Moos, grauer Stein, Schnee. `volcanic`: Schwarzer Basalt und Asche, rostrote Hänge. `stone`: Nackter grauer Stein, dunkler in den Rinnen. `tropical`: Weißer Sand, tiefes Grün, dunkler Fels. `custom`: Die Verläufe und Farben unter Custom palette. |
| `auto` | boolean | true |  | Die Palette vom tiefsten bis zum höchsten Gelände des Reliefs verteilen. |
| `low` | number | 62 | -4096 bis 4096 Blöcke | Die Höhe, die die ersten Farben der Palette erhält, wenn Auto aus ist. In Blöcken. Meist -64 bis 320. |
| `high` | number | 300 | -4096 bis 4096 Blöcke | Die Höhe, die ihre letzten Farben erhält, wenn Auto aus ist. In Blöcken. Meist -64 bis 320. |
| `shift` | number | 0 | -1 bis 1 | Schiebt jede Farbe die Hänge hinauf (negativ) oder hinunter: Schnee tiefer, Gras höher. |
| `rock_from` | number | 32 | 0 bis 90 Grad | Die Hangneigung, ab der Fels zu sehen ist. In Grad. |
| `rock_to` | number | 48 | 0 bis 90 Grad | Die Hangneigung, ab der nur noch Fels zu sehen ist. In Grad. |
| `cavity` | number | 0.8 | 0 bis 2 | Wie stark Mulden abdunkeln und Grate aufhellen. |
| `cavity_size` | number | 10 | 1 bis 64 Blöcke | Die Größe der gemessenen Mulden und Grate. In Blöcken. |
| `detail` | number | 0.6 | 0 bis 2 | Wie stark die feinsten Mulden und Grate, ein oder zwei Blöcke breit, abdunkeln und aufhellen: jede Rille und jede Rippe. |
| `flow_strength` | number | 0.6 | 0 bis 1 | Wie dunkel die Wege des Wassers sind, aus dem Eingang Flow. |
| `wear_strength` | number | 0.5 | 0 bis 1 | Wie viel Fels abgetragener Boden zeigt, aus dem Eingang Wear. |
| `deposition_strength` | number | 0.7 | 0 bis 1 | Wie stark Ablagerungen die Sedimentfarbe annehmen, aus dem Eingang Ablagerung. |
| `scree_strength` | number | 0.7 | 0 bis 1 | Wie stark Schutt seine hellere Farbe annimmt, aus dem Eingang Geröll. |
| `variation` | number | 0.4 | 0 bis 1 | Wie stark die Farben und der Rand des Felsens von Ort zu Ort schwanken. |
| `variation_size` | number | 96 | 8 bis 1024 Blöcke | Die Größe der Flecken, in denen die Farben schwanken. In Blöcken. |
| `tones` | number | 0.5 | 0 bis 1 | Wie viele Töne Fels und Boden annehmen: Schichten quer über die Wände, eine feine Körnung, wärmere und kühlere Flecken. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |
| `ground` | gradient | `[{"at":0.0,"color":"#4a5a2c"},{"at":0.3,"color":"#66693a"},{"at":0.55,"color":"#7a7158"},{"at":0.74,"color":"#8b8780"},{"at":0.82,"color":"#dfe3e7"},{"at":1.0,"color":"#f4f6f8"}]` |  | Die Farben des Bodens über die Höhe, wenn Palette auf Eigene steht. |
| `rock` | gradient | `[{"at":0.0,"color":"#5c5850"},{"at":0.5,"color":"#74716a"},{"at":0.8,"color":"#8a8883"},{"at":1.0,"color":"#b4b7bb"}]` |  | Die Farben des Felsens über die Höhe, wenn Palette auf Eigene steht. |
| `sediment` | colour | `#8b8170` |  | Die Farbe der Ablagerungen, wenn Palette auf Eigene steht. |
| `gully` | colour | `#36332e` |  | Die Farbe, zu der Mulden und die Wege des Wassers hin abdunkeln, wenn Palette auf Eigene steht. |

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

### Colour ramp — `color.ramp` {#colour-ramp--colorramp}

Färbt den Boden nach seiner Höhe, von einer Farbe bei Niedrig bis zu einer anderen bei Hoch. Die einfachste Färbung: eine Farbe für das tiefe Gelände und eine für das hohe, dazwischen überblendet. Speise damit den Albedo-Eingang des Map Output oder mische mehrere über Masken.

Eingänge:

- `height` (height) — Das Relief, das gefärbt wird.

Ausgänge:

- `color` (color) — Die Farben.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `low` | number | 60 | -2048 bis 4096 Blöcke | Die Höhe, die die tiefe Farbe erhält. In Blöcken. Meist -64 bis 320. |
| `high` | number | 250 | -2048 bis 4096 Blöcke | Die Höhe, die die hohe Farbe erhält. In Blöcken. Meist -64 bis 320. |
| `color_low` | colour | `#5c7a3a` |  | Die Farbe des tiefen Geländes. |
| `color_high` | colour | `#e8e8ea` |  | Die Farbe des hohen Geländes. |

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

### Verlauf — `color.gradient` {#gradient--colorgradient}

Farben aus einem Wert — einer Höhe, einer Maske —, von Niedrig bis Hoch auf einen Verlauf abgebildet: einen aus der Natur oder einen eigenen. Der Eingang wählt von Niedrig bis Hoch eine Farbe entlang des Verlaufs (Auto nimmt den eigenen niedrigsten und höchsten Wert des Eingangs). Vorgaben liefern Verläufe aus der Natur; Eigene verwendet die Stützpunkte von Verlauf. Gib ihm eine Höhe für Höhenbänder, eine Hangmaske für Fels auf steilem Gelände, ein Strata-Rauschen für Badlands. Variation verwackelt die Farben ein wenig, damit große Flächen nicht flach wirken.

Eingänge:

- `in` (height) — Der Wert, der die Farbe wählt: eine Höhe oder eine Maske.

Ausgänge:

- `color` (color) — Die Farben.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `preset` | choice | `alpine` | `custom`, `alpine`, `desert`, `tropical`, `tundra`, `volcanic`, `badlands` | Ein Verlauf aus der Natur oder Eigene. `custom`: Die Stützpunkte von Verlauf. `alpine`: Wiese, Wald, brauner und grauer Fels, Schnee. `desert`: Heller Sand bis roter Fels. `tropical`: Weißer Sand, Dschungelgrün, dunkler Fels. `tundra`: Olivgrünes Moos, grauer Stein, Schnee. `volcanic`: Schwarze Asche und Basalt, rostrote Hänge. `badlands`: Bänder aus rotem, orangem und cremefarbenem Fels. |
| `gradient` | gradient | `[{"at":0.0,"color":"#3d5a2a"},{"at":0.5,"color":"#7d7259"},{"at":1.0,"color":"#f2f5f7"}]` |  | Die Stützpunkte, wenn Vorgabe auf Eigene steht. |
| `low` | number | 62 | -4096 bis 4096 Blöcke | Der Wert, der die erste Farbe des Verlaufs erhält. In Blöcken. Meist -64 bis 320. |
| `high` | number | 300 | -4096 bis 4096 Blöcke | Der Wert, der seine letzte Farbe erhält. In Blöcken. Meist -64 bis 320. |
| `auto` | boolean | false |  | Den eigenen niedrigsten und höchsten Wert des Eingangs als Niedrig und Hoch nehmen. |
| `reverse` | boolean | false |  | Den Verlauf in umgekehrter Richtung anwenden. |
| `variation` | number | 0.05 | 0 bis 1 | Wie stark die Farben verwackelt werden. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

### Volltonfarbe — `color.solid` {#solid-colour--colorsolid}

Eine Farbe überall. Eine Farbe zum Einmischen über eine Maske: Schneeweiß, wo die Schneemaske es sagt, grauer Fels an Klippen.

Ausgänge:

- `color` (color) — Die Farben.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `color` | colour | `#7f7f7f` |  | Die Farbe. |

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

### Farben mischen — `color.mix@2` {#mix-colours--colormix2}

Über Masken kombinierte Färbungen: B über A gelegt, C über beide und so weiter, jede dort, wo ihre Maske 1 ist, nach einem Modus. So legst du in einem einzigen Knoten Felsfarbe auf Klippen (eine Hangmaske), dann Schnee auf Gipfel (eine Schneemaske), dann Sand auf Strände: Verbinde die Färbungen mit A, B und so weiter — ein neuer leerer Eingang erscheint, sobald der letzte verbunden ist — und jeden Eingang nach A mit seiner Maske. Jeder nimmt den Modus des Knotens, sofern er keinen eigenen erhält; Stärke blendet jeden Eingang nach A aus.
- `in.<name>` (color, optional) — Eingemischte Farben, in der Reihenfolge der Buchstaben.
- `mask.<name>` (mask, optional) — Wo der Eingang mit demselben Buchstaben eingemischt wird (ohne Verbindung überall).

Ausgänge:

- `color` (color) — Die Farben.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `mode` | choice | `mix` | `mix`, `multiply`, `screen`, `overlay` | Wie sich jeder Eingang mit denen darüber verbindet, sofern er keinen eigenen Modus hat. `mix`: B über A durch die Maske. `multiply`: A durch B abgedunkelt: Schatten, nasser Boden. `screen`: A durch B aufgehellt: Staub, Reif. `overlay`: B verstärkt den Kontrast von A: Tönen, ohne Details zu verlieren. |
| `strength` | number | 1 | 0 bis 1 | Wie viel von jedem Eingang nach A übernommen wird: 0 lässt A. |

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

### Adjust colours — `color.adjust` {#adjust-colours--coloradjust}

Farben im Farbton gedreht, kräftiger oder blasser, heller oder dunkler, mit mehr oder weniger Kontrast. Farbton dreht jede Farbe um den Farbkreis; Sättigung 0 ergibt Grautöne, 2 verdoppelt die Leuchtkraft; Helligkeit und Kontrast wie in einem Bildbearbeitungsprogramm.

Eingänge:

- `color` (color) — Die anzupassenden Farben.

Ausgänge:

- `color` (color) — Die Farben.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `hue` | number | 0 | -180 bis 180 Grad | Wie weit jede Farbe um den Farbkreis gedreht wird. In Grad. |
| `saturation` | number | 1 | 0 bis 3 | Wie kräftig: 0 grau, 1 unverändert. |
| `brightness` | number | 1 | 0 bis 3 | Wie hell: 1 unverändert. |
| `contrast` | number | 1 | 0 bis 3 | Wie weit sich die Farben von mittlerem Grau entfernen: 1 unverändert. |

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

### Terrain layers — `terrain.layers@2` {#terrain-layers--terrainlayers2}

Das Gelände (Blockmaterial) jeder Stelle, aus Masken: ein Grundgelände und darüber gelegte Schichten, wo ihre Masken es sagen, so viele wie nötig. Basis ist das Gelände überall (oder Unten, wo verbunden); jede Schicht legt ihr Gelände dort, wo ihre Maske Schwelle überschreitet, spätere Schichten über frühere (Fels auf Hängen, dann Kies auf Schutt, dann Sand an Stränden, dann Schnee). Verbinde eine Maske mit der letzten, leeren Ebene, und eine neue erscheint; wähle das Gelände jeder Schicht in den Einstellungen des Knotens. Dither franst die Ränder aus, sodass sich die Gelände Block für Block mischen. Gelände werden so benannt wie in der Geländeliste der Welt (Gras, Fels, Kies, Sand, Schnee…). Speise damit den Gelände-Eingang des Map Output.

Eingänge:

- `under` (terrain, optional) — Die Gelände dort, wo keine Schicht liegt (das der Karte selbst, über einen Karte-Knoten). Leer gelassen: überall Basis.
- `layer.<name>` (mask, optional) — Wo das Gelände dieser Schicht liegt, in der Reihenfolge der Nummern.

Ausgänge:

- `terrain` (terrain) — Das Gelände jeder Stelle.
- `color` (color) — Die Farbe jedes Geländes, für Vorschauen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `base` | text | `Grass` |  | Das Gelände überall dort, wo keine Schicht es bedeckt. |
| `threshold` | number | 0.5 | 0 bis 1 | Ab wann die Maske einer Schicht ihr Gelände legt. |
| `dither` | number | 0.3 | 0 bis 1 | Wie stark die Ränder Block für Block ausfransen. |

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

### Select terrain — `terrain.select` {#select-terrain--terrainselect}

Eine Maske dafür, wo ein Gelände liegt: 1, wo das Gelände das genannte ist. Greift ein Gelände aus einer Geländekarte heraus (aus Terrain layers oder der Karte selbst über einen Karte-Knoten), um Pflanzen nur auf Gras zu setzen oder Schnee dort anzuheben, wo Schnee liegt.

Eingänge:

- `terrain` (terrain) — Die Gelände.

Ausgänge:

- `mask` (mask) — 1, wo das Gelände Name ist.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `name` | text | `Grass` |  | Das gewählte Gelände, nach seinem Namen. |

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

Natürliche Farben allein aus dem Relief: Täler, Wiesen, Fels an den steilen Hängen, Schnee auf den Gipfeln. Palette sind die Farben des Landes; Schneegrenze, wo der Schnee beginnt, in Blöcken; Rock slope die Hangneigung, ab der Fels zu sehen ist, in Grad.

Eine Simulation: Sie arbeitet über das ganze Gelände in der Auflösung der Simulationen.

Eingänge:

- `height` (height) — Das Relief, das gefärbt wird.

Ausgänge:

- `colour` (color) — Seine Farben.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `palette` | choice | `temperate` | `temperate`, `alpine`, `desert`, `arctic`, `volcanic`, `tropical`, `lunar`, `martian` | Die Farben des Landes. `temperate`: Wiesen, Wälder, grauer Fels, Schnee. `alpine`: Hochwiesen, Geröll, Schnee. `desert`: Sand und roter Fels. `arctic`: Tundra, Eis, Schnee. `volcanic`: Asche und Basalt. `tropical`: Dschungel und dunkler Fels. `lunar`: Die Grautöne des Mondes. `martian`: Rostroter Staub und Fels. |
| `snow_line` | number | 200 | -64 bis 4096 Blöcke | Wo der Schnee beginnt. In Blöcken. |
| `rock_slope` | number | 38 | 0 bis 90 Grad | Die Hangneigung, ab der Fels zu sehen ist. In Grad. |
| `seed` | integer | 1 | 0 bis 4294967295 | Ein anderer Seed verändert die Farben. |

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

## Kombinieren {#combine}

### Kombinieren — `combine.layers` {#combine--combinelayers}

Kombiniert beliebig viele Reliefs oder Masken nach einem Modus zu einem, jeden Eingang über seine eigene Maske. Verbinde die Reliefs mit In 1, In 2 und so weiter: Ein neuer leerer Eingang erscheint, sobald der letzte verbunden ist. In 1 ist die Basis; jeder Eingang danach verbindet sich nach dem Modus mit dem, was über ihm liegt, so stark, wie seine Maske (ohne verbundene Maske überall) und Stärke es sagen. Eine Konstante als Maske gibt einem Eingang ein eigenes Gewicht. Max setzt Landformen nebeneinander, Add hebt sie auf eine Ebene, Blend mit Masken fügt eine Landschaft in eine andere ein.
- `in.<name>` (height, optional) — Ein eingerechnetes Relief oder eine Maske, in der Reihenfolge der Nummern.
- `mask.<name>` (mask, optional) — Wo und wie stark der Eingang mit derselben Nummer eingerechnet wird (ohne Verbindung überall).

Ausgänge:

- `height` (height) — Die kombinierten Eingänge.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `mode` | choice | `max` | `blend`, `add`, `subtract`, `max`, `min`, `multiply`, `average`, `difference`, `screen`, `overlay`, `power` | Wie sich jeder Eingang mit denen davor verbindet. `blend`: Jeder Eingang über die vorherigen gelegt, durch seine Maske: Wo die Maske 1 ist, der Eingang. `add`: Jeder Eingang auf die vorherigen aufgesetzt. `subtract`: Jeder Eingang aus den vorherigen ausgehoben. `max`: Der höchste der Eingänge: Landformen nebeneinander. `min`: Der niedrigste der Eingänge: ein Relief, von den anderen beschnitten. `multiply`: Die Eingänge multipliziert: Masken, die sich gegenseitig beschneiden. `average`: Der Mittelwert der Eingänge, jeder nach seiner Maske gewichtet. `difference`: Wie weit jeder Eingang von den vorherigen entfernt liegt. `screen`: 1 − (1 − A)(1 − B), für Masken: irgendeine davon. `overlay`: Für Masken: Jeder Eingang verstärkt den Kontrast der vorherigen. `power`: Für Masken: die vorherigen hoch jeden Eingang genommen, was sie dort abdunkelt, wo er hoch ist. |
| `strength` | number | 1 | 0 bis 1 | Wie viel von jedem Eingang nach dem ersten übernommen wird: 0 lässt In 1. |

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

### Überblenden — `combine.blend@2` {#blend--combineblend2}

Kombiniert Reliefs, A, B, C und so weiter, nach einem Modus, jedes über seine eigene Maske, wo eine angegeben ist. Verbinde die Reliefs mit A, B und so weiter: Ein neuer leerer Eingang erscheint, sobald der letzte verbunden ist. A ist die Basis; jeder Eingang danach verbindet sich nach seinem Modus (dem Modus des Knotens, sofern der Eingang keinen eigenen erhält) mit dem, was über ihm liegt, so stark, wie seine Maske (ohne Verbindung überall) und Stärke es sagen. Add setzt Berge auf eine Ebene, Max setzt Landformen nebeneinander, Replace mit einer Maske setzt eine Landschaft in eine andere.
- `in.<name>` (height, optional) — Ein eingerechnetes Relief, in der Reihenfolge der Buchstaben.
- `mask.<name>` (mask, optional) — Wo und wie stark der Eingang mit demselben Buchstaben eingerechnet wird (ohne Verbindung überall).

Ausgänge:

- `height` (height) — Die kombinierten Eingänge.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `mode` | choice | `add` | `add`, `subtract`, `multiply`, `max`, `min`, `average`, `difference`, `screen`, `overlay`, `replace` | Wie sich jeder Eingang mit denen darüber verbindet, sofern er keinen eigenen Modus hat. `add`: A + B: B auf A aufgesetzt. `subtract`: A − B: B aus A ausgehoben. `multiply`: A × B: mit einer Maske A, wo die Maske 1 ist, und 0, wo sie 0 ist. `max`: Das höhere von A und B: zwei Landformen nebeneinander. `min`: Das niedrigere von A und B: ein Relief, von einem anderen beschnitten. `average`: Auf halbem Weg zwischen A und B. `difference`: Wie weit A und B auseinanderliegen. `screen`: 1 − (1 − A)(1 − B), für Masken: eine von beiden. `overlay`: Für Masken: B verstärkt den Kontrast von A. `replace`: B: mit einer Maske B, wo die Maske 1 ist, und sonst A. |
| `strength` | number | 1 | 0 bis 1 | Wie viel von jedem Eingang nach A übernommen wird: 0 lässt A. |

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

## Geometrie {#geometry}

### Verstreuen — `points.scatter` {#scatter--pointsscatter}

Über das Gelände verteilte Punkte, so viele, wie eine Dichtemaske verlangt, nie näher beieinander als ein Abstand. Höchstens ein Punkt in jedem Quadrat von Abstand Blöcken, an einer eigenen Stelle darin: behalten, wo ein Zufallswurf unter der dortigen Dichte liegt. Bäume, Felsen, Ruinen oder die Stellen, an denen Dörfer entstehen können: Gib ihm die Maske, wo sie stehen dürfen, und das Relief für die Höhen der Punkte.

Er erzeugt Geometrie über das ganze Gelände auf einmal und liest Reliefs und Masken in der Auflösung der Simulationen.

Eingänge:

- `density` (mask, optional) — Wie wahrscheinlich ein Punkt an jeder Stelle ist, von 0 bis 1. Leer gelassen: überall 1.
- `height` (height, optional) — Das Relief, auf dem die Punkte stehen: ihre Höhe. Leer gelassen: der Meeresspiegel.

Ausgänge:

- `points` (points) — Die Punkte, jeder auf dem Relief stehend, zufällig gedreht.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `spacing` | number | 64 | 2 bis 16384 Blöcke | Die Größe der Quadrate, in denen die Punkte gezogen werden: Keine zwei Punkte liegen viel näher als die Hälfte davon. In Blöcken. Meist 4 bis 1024. |
| `jitter` | number | 0.8 | 0 bis 1 | Wie weit ein Punkt innerhalb seines Quadrats wandert: 0 reiht sie auf einem Raster auf. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Eine Maske aus Scheiben um Punkte: 1 innerhalb von Radius um einen Punkt, über Softness auf 0 abfallend. Wo Punkte stehen, als Maske: Halte den Wald von den Stellen fern, die ein Dorf einnimmt, hebe unter jeder Ruine einen Hügel an, bemale den Boden um jeden Baum.

Eingänge:

- `points` (points) — Die Punkte.

Ausgänge:

- `mask` (mask) — 1 nahe den Punkten.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `radius` | number | 8 | 0 bis 4096 Blöcke | Wie weit um jeden Punkt die Maske 1 ist, in Blöcken (mal der Skalierung des Punkts). Meist 0 bis 128. |
| `softness` | number | 4 | 0 bis 4096 Blöcke | Wie weit jenseits von Radius sie auf 0 abfällt, in Blöcken. Meist 0 bis 64. |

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

Wo die Plätze eines Dorfes hinkommen: auf flaches, trockenes Land des Gebiets, einer für jedes Viertel. Die erste Stufe eines Dorfes. Die Plätze liegen dort, wo das Land nahe der Mitte des Gebiets am flachsten und trockensten ist, so sehr, wie Flat ground es verlangt; ein Dorf mit mehr als vierzig Häusern bekommt mehr Viertel, jedes um seinen eigenen Platz. Häuser, Dichte und Streuung legen fest, wie weit sich das Dorf erstreckt, und die Straßen folgen dem.

Er erzeugt Geometrie über das ganze Gelände auf einmal und liest Reliefs und Masken in der Auflösung der Simulationen.

Eingänge:

- `height` (height, optional) — Das Relief, auf dem das Dorf steht. Leer gelassen: der Meeresspiegel.
- `area` (mask, optional) — Wo das Dorf hin darf: über der Hälfte. Höchstens 4096 × 4096 Blöcke. Leer gelassen: das ganze Gelände.

Ausgänge:

- `squares` (points) — Die Plätze, das Erste des Dorfes.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `houses` | integer | 18 | 3 bis 120 | Wie viele Häuser (Brunnen, Stände, Mühlen und Türme nicht mitgezählt): Das Dorf erstreckt sich so weit, wie es braucht, um sie aufzunehmen. |
| `density` | number | 0.6 | 0.2 bis 1 | Von luftig (0.2) bis dicht (1): wie eng die Grundstücke entlang der Straßen aufeinander folgen. |
| `spread` | number | 0.5 | 0 bis 1 | Von einem kompakten Weiler (0) bis zu einem Dorf, das sich entlang seiner Straßen hinzieht (1). |
| `flat` | number | 0.7 | 0 bis 1 | Wie sehr die Plätze flaches Land der Mitte des Gebiets vorziehen. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Die Straßen eines Dorfes: Hauptstraßen, die dem Gelände zwischen seinen Plätzen und aus dem Dorf hinaus folgen, und davon abzweigende Nebenstraßen. Hauptstraßen suchen sich ihren Weg zwischen den Plätzen und zum Rand des Gebiets, über sanfte Hänge und trockenes Land; Nebenstraßen zweigen alle paar Dutzend Blöcke von ihnen ab, länger, je größer Streuung ist. Type sind die Blöcke, aus denen sie beim Anwenden auf die Karte gelegt werden; Breite die Breite der Hauptstraßen (0: die des Pakets).

Er erzeugt Geometrie über das ganze Gelände auf einmal und liest Reliefs und Masken in der Auflösung der Simulationen.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Eingänge:

- `height` (height, optional) — Das Relief, auf dem das Dorf steht. Leer gelassen: der Meeresspiegel.
- `area` (mask, optional) — Wo das Dorf hin darf: über der Hälfte. Höchstens 4096 × 4096 Blöcke. Leer gelassen: das ganze Gelände.
- `squares` (points) — Die Plätze, aus Village site.

Ausgänge:

- `roads` (splines) — Die Straßen: Haupt- und Nebenstraßen und die Plätze.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `pack` | text | `` |  | Der Ordner des Dorfpakets: seine Schematics nach Typ (house/, church/, farm/…) und seine village.json. |
| `road` | choice | `theme` | `theme`, `dirt`, `premium`, `stone`, `planks` | Die Blöcke, aus denen die Straßen gelegt werden. `theme`: Die Blöcke, die die village.json des Pakets seinen Straßen gibt. `dirt`: Trampelpfad und etwas grobe Erde. `premium`: Trampelpfad und Kies, grobe Erde an den Rändern. `stone`: Bruchstein, Andesit und Steinziegel, Stufen, wo sie ansteigen. `planks`: Fichten- und Eichenholzbretter. |
| `spread` | number | 0.5 | 0 bis 1 | Von einem kompakten Weiler (0) bis zu einem Dorf, das sich entlang seiner Straßen hinzieht (1). |
| `width` | integer | 0 | 0 bis 9 | Die Breite der Hauptstraßen in Blöcken; 0 behält die des Pakets. |
| `theme` | text | `` |  | Welches Thema des Pakets, wenn es mehrere hat: leer gelassen das erste. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Was ein Dorf umgibt, drei Blöcke innerhalb seines Gebiets: ein Zaun, eine Hecke, eine niedrige Mauer oder ein Wall mit Türmen, ein Tor, wo eine Hauptstraße hindurchführt. Die Linie der Umfriedung folgt dem Umriss des Gebiets; Nebenstraßen enden kurz davor, Hauptstraßen führen durch ihre Tore (Roads out sind die so gekürzten Straßen). Ist Umfriedung aus, zeichnet er keine Mauer und lässt die Straßen unverändert durch.

Er erzeugt Geometrie über das ganze Gelände auf einmal und liest Reliefs und Masken in der Auflösung der Simulationen.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Eingänge:

- `height` (height, optional) — Das Relief, auf dem das Dorf steht. Leer gelassen: der Meeresspiegel.
- `area` (mask, optional) — Wo das Dorf hin darf: über der Hälfte. Höchstens 4096 × 4096 Blöcke. Leer gelassen: das ganze Gelände.
- `roads` (splines) — Die Straßen, aus Village roads (oder Village walls).
- `squares` (points, optional) — Die Plätze, aus Village site: Die Mauern umschließen den Bereich des Dorfes um sie herum. Leer gelassen: um das ganze Gebiet.
- `buildings` (instances, optional) — Die Gebäude, aus Village buildings: Die Mauern umschließen sie mit acht Blöcken Abstand.
- `fields` (footprints, optional) — Die Felder, die ebenfalls innerhalb der Mauern bleiben.

Ausgänge:

- `walls` (splines) — Die Linie der Umfriedung, geschlossen.
- `towers` (points) — Ihre Ecken, Türme und Tore.
- `roads` (splines) — Die Straßen, Nebenstraßen an der Mauer gekürzt, und die Linien der Umfriedung: das, was der Wege-Eingang des Map Output aufnimmt.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `on` | boolean | true |  | Ob das Dorf eine Umfriedung hat. |
| `style` | choice | `wooden-fence` | `wooden-fence`, `spruce-fence`, `post-and-rail`, `hedge`, `flowering-hedge`, `low-stone-wall`, `dry-stone-wall`, `stone-and-fence`, `palisade`, `ramparts` | Was das Dorf umgibt. `wooden-fence`: Ein Eichenholzzaun, ab und zu ein Eichenpfosten, manche mit einer Laterne. `spruce-fence`: Ein Fichtenholzzaun auf Fichtenpfosten. `post-and-rail`: Birkenlatten zwischen entrindeten Pfosten. `hedge`: Eine zwei Blöcke hohe Hecke aus Eichenlaub, ein Bogen über ihren Toren. `flowering-hedge`: Eine Hecke aus Azaleen, hier und da blühend. `low-stone-wall`: Eine einen Block hohe Bruchsteinmauer, stellenweise bemoost. `dry-stone-wall`: Ein oder zwei Lagen hoch aufgeschichtete Steine. `stone-and-fence`: Eine Lage Bruchstein mit einem Zaun darauf. `palisade`: Drei oder vier Blöcke hohe Fichtenstämme, ein Balken über ihren Toren. `ramparts`: Der Wall des Themas: Zinnen, Türme an den Ecken und entlang der Mauer. |
| `pack` | text | `` |  | Der Ordner des Dorfpakets: seine Schematics nach Typ (house/, church/, farm/…) und seine village.json. |
| `theme` | text | `` |  | Welches Thema des Pakets, wenn es mehrere hat: leer gelassen das erste. |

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

Grundstücke zu beiden Seiten der Straßen eines Dorfes, jedes so groß wie das Gebäude, das es gern hätte, mit seiner Tür zur Straße. Ein Grundstück alle 9 bis 15 Blöcke entlang jeder Straße, weniger, je geringer Dichte ist; zuerst die näher an den Plätzen. Ihre Größen tendieren zu klein oder groß, wie Small ↔ large es verlangt, und fallen fern der Plätze etwas größer aus.

Er erzeugt Geometrie über das ganze Gelände auf einmal und liest Reliefs und Masken in der Auflösung der Simulationen.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Eingänge:

- `squares` (points) — Die Plätze, aus Village site.
- `roads` (splines) — Die Straßen, aus Village roads (oder Village walls).

Ausgänge:

- `plots` (footprints) — Die Grundstücke: jedes mit seiner Tür, seiner Ausrichtung und seiner Größenklasse.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `density` | number | 0.6 | 0.2 bis 1 | Von luftig (0.2) bis dicht (1): wie eng die Grundstücke entlang der Straßen aufeinander folgen. |
| `size_bias` | number | 0 | -1 bis 1 | Von kleinen Häusern (−1) bis zu großen Häusern und Herrenhäusern (+1). |
| `pack` | text | `` |  | Der Ordner des Dorfpakets: seine Schematics nach Typ (house/, church/, farm/…) und seine village.json. |
| `theme` | text | `` |  | Welches Thema des Pakets, wenn es mehrere hat: leer gelassen das erste. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Ein Gebäude des Pakets auf jedem Grundstück, das Platz dafür hat, mit der Tür zur Straße: Häuser, die Kirche am Platz, Bauernhöfe mit ihren Feldern zum Rand hin. Jedes Grundstück zieht einen Typ nach den Anteilen und Regeln des Pakets (die Kirche und Brunnen nahe dem Platz, Schmieden und Tavernen nahe dem Markt, Bauernhöfe und Türme zum Rand hin, Herrenhäuser auf den Anhöhen), dann eine Schematic in der Größe, die das Grundstück gern hätte, zur Straße gedreht; eine kleinere, wenn der Platz nicht reicht. Bauernhöfe behalten ein Feld hinter sich, so oft, wie Felder es verlangt. Er hört bei Häuser Häusern auf.

Er erzeugt Geometrie über das ganze Gelände auf einmal und liest Reliefs und Masken in der Auflösung der Simulationen.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Eingänge:

- `height` (height, optional) — Das Relief, auf dem das Dorf steht. Leer gelassen: der Meeresspiegel.
- `area` (mask, optional) — Wo das Dorf hin darf: über der Hälfte. Höchstens 4096 × 4096 Blöcke. Leer gelassen: das ganze Gelände.
- `squares` (points) — Die Plätze, aus Village site.
- `roads` (splines) — Die Straßen, aus Village roads (oder Village walls).
- `walls` (splines, optional) — Die Linie der Umfriedung, aus Village walls: wird freigehalten.
- `plots` (footprints) — Die Grundstücke, aus Village plots.

Ausgänge:

- `buildings` (instances) — Die Gebäude: die Schematics des Pakets, platziert und gedreht.
- `fields` (footprints) — Die Felder der Bauernhöfe, jedes mit seiner Feldfrucht.
- `roads` (splines) — Die Straßen, Nebenstraßen nach ihrem letzten Gebäude gekürzt (auf den Rest öffnet sich keine Tür).

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `pack` | text | `` |  | Der Ordner des Dorfpakets: seine Schematics nach Typ (house/, church/, farm/…) und seine village.json. |
| `houses` | integer | 18 | 3 bis 120 | Wie viele Häuser (Brunnen, Stände, Mühlen und Türme nicht mitgezählt): Das Dorf erstreckt sich so weit, wie es braucht, um sie aufzunehmen. |
| `size_bias` | number | 0 | -1 bis 1 | Von kleinen Häusern (−1) bis zu großen Häusern und Herrenhäusern (+1). |
| `fields` | number | 1 | 0 bis 1 | Der Anteil der Bauernhöfe, die ein Feld behalten. |
| `mill` | choice | `auto` | `auto`, `wind`, `water`, `none` | Welche Mühle das Dorf hat. `auto`: Eine Wassermühle, wenn Wasser in der Nähe ist und das Paket eine hat, sonst eine Windmühle. `wind`: Eine Windmühle, zum Rand hin. `water`: Eine Wassermühle am Wasser. `none`: Keine Mühle. |
| `max_slope` | integer | 10 | 1 bis 32 | Wie stark das Land eines Grundstücks über seine Fläche höchstens ansteigen darf, in Blöcken. |
| `margin` | integer | 1 | 0 bis 8 | Blöcke, die um jedes Gebäude mindestens frei bleiben. |
| `theme` | text | `` |  | Welches Thema des Pakets, wenn es mehrere hat: leer gelassen das erste. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Die Ausstattung eines Dorfes: Marktstände um den Platz, Laternenpfähle und Bänke entlang der Straßen, Heu und Karren bei den Bauernhöfen, Zäune um die Felder. Die eigene Ausstattung des Pakets (seine Ordner props/ und market/), wo es welche hat, sonst die einfache von Massif; Props legt fest, wie viel, wobei die Marktstände unabhängig davon stehen. Everything sind die Gebäude und die Ausstattung zusammen, für die Karte.

Er erzeugt Geometrie über das ganze Gelände auf einmal und liest Reliefs und Masken in der Auflösung der Simulationen.

Er liest die Dateien, die seine Einstellungen nennen, und folgt ihnen, wenn sie sich ändern.

Eingänge:

- `height` (height, optional) — Das Relief, auf dem das Dorf steht. Leer gelassen: der Meeresspiegel.
- `area` (mask, optional) — Wo das Dorf hin darf: über der Hälfte. Höchstens 4096 × 4096 Blöcke. Leer gelassen: das ganze Gelände.
- `squares` (points) — Die Plätze, aus Village site.
- `roads` (splines) — Die Straßen, aus Village roads (oder Village walls).
- `walls` (splines, optional) — Die Linie der Umfriedung, aus Village walls: wird freigehalten.
- `buildings` (instances) — Die Gebäude, aus Village buildings.
- `fields` (footprints, optional) — Die Felder, aus Village buildings.

Ausgänge:

- `props` (instances) — Die Ausstattung.
- `all` (instances) — Die Gebäude, die Ausstattung und die Felder: das, was der Bauwerke-Eingang des Map Output aufnimmt.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `pack` | text | `` |  | Der Ordner des Dorfpakets: seine Schematics nach Typ (house/, church/, farm/…) und seine village.json. |
| `props` | number | 0.5 | 0 bis 1 | Wie viel Ausstattung: keine (0) bis viel (1). |
| `theme` | text | `` |  | Welches Thema des Pakets, wenn es mehrere hat: leer gelassen das erste. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Das unter den Gebäuden und Feldern eines Dorfes eingeebnete Relief und eine Maske dessen, was das Dorf einnimmt. Der Boden jedes Gebäudes wird auf seinen Fußboden abgetragen oder aufgeschüttet und läuft über vier Blöcke zum Gelände hin aus; jedes Feld auf seine eigene Höhe. Die Maske ist 1 unter den Gebäuden, den Feldern und den Straßen: Halte damit den Wald und die Erzadern aus dem Dorf heraus.

Eingänge:

- `height` (height, optional) — Das Relief. Leer gelassen: der Meeresspiegel.
- `buildings` (instances) — Die Gebäude (und die Ausstattung), aus dem Dorf.
- `fields` (footprints, optional) — Die Felder.
- `roads` (splines, optional) — Die Straßen.

Ausgänge:

- `height` (height) — Das unter dem Dorf eingeebnete Relief.
- `mask` (mask) — 1, wo das Dorf steht.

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

## Volumen {#volumes}

### Relief to volume — `volume.from_height` {#relief-to-volume--volumefrom_height}

Der Boden eines Reliefs als Volumen: Materie unter seinen Höhen, Luft darüber. Hier beginnen Volumen: Höhlen werden aus ihm herausgeschnitten, Bögen und Überhänge hinzugefügt, und Volume to relief liest seine Oberseite wieder aus. Sein Wert ist die Höhe über dem Boden in Blöcken, darunter negativ.

Eingänge:

- `height` (height) — Das Relief.

Ausgänge:

- `volume` (density) — Negativ unter dem Boden, sonst die Höhe darüber.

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

Eine Kugel, oder eine um jeden Punkt: eine Halle zum Aushöhlen, ein Felsbrocken zum Hinzufügen. Eine Kugel von Radius Blöcken an einer Stelle des Geländes und in einer Höhe; mit Punkten stattdessen eine an jedem (ihr Radius mal der Skalierung des Punkts, Tiefe Blöcke darunter): Kammern dort, wo Verstreuen sie hingesetzt hat. Ihr Wert ist der Abstand zu ihrer Oberfläche, innen negativ.

Eingänge:

- `points` (points, optional) — Wo die Kugeln sind. Leer gelassen: eine Kugel an der Stelle aus den Einstellungen.

Ausgänge:

- `volume` (density) — Negativ innerhalb der Kugeln.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `x` | number | 0.5 | -1 bis 2 Anteil der Geländeseite | Wo sie liegt, von West nach Ost über das Gelände. Als Anteil der Geländeseite. Meist 0 bis 1. |
| `z` | number | 0.5 | -1 bis 2 Anteil der Geländeseite | Wo sie liegt, von Nord nach Süd über das Gelände. Als Anteil der Geländeseite. Meist 0 bis 1. |
| `y` | number | 20 | -2048 bis 4096 Blöcke | Die Höhe ihrer Mitte, in Blöcken. Meist -64 bis 320. |
| `radius` | number | 16 | 0 bis 4096 Blöcke | In Blöcken. Meist 0 bis 128. |
| `squash` | number | 1 | 0.1 bis 4 | Ihre Höhe im Verhältnis zu ihrer Breite: unter 1 eine flache Halle. |
| `depth` | number | 0 | 0 bis 4096 Blöcke | Mit Punkten: wie weit unter ihnen die Mitten der Kugeln liegen. In Blöcken. Meist 0 bis 256. |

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

Ein Quader mit abgerundeten Kanten: ein Raum, eine Galerie, ein Felsblock. Ein Quader von Breite × Höhe × Länge Blöcken an einer Stelle des Geländes und in einer Höhe, um die Senkrechte gedreht und an den Kanten abgerundet. Sein Wert ist der Abstand zu seiner Oberfläche, innen negativ.

Ausgänge:

- `volume` (density) — Negativ innerhalb des Quaders.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `x` | number | 0.5 | -1 bis 2 Anteil der Geländeseite | Wo seine Mitte liegt, von West nach Ost über das Gelände. Als Anteil der Geländeseite. Meist 0 bis 1. |
| `z` | number | 0.5 | -1 bis 2 Anteil der Geländeseite | Wo seine Mitte liegt, von Nord nach Süd über das Gelände. Als Anteil der Geländeseite. Meist 0 bis 1. |
| `y` | number | 20 | -2048 bis 4096 Blöcke | Die Höhe seiner Mitte, in Blöcken. Meist -64 bis 320. |
| `width` | number | 32 | 0 bis 4096 Blöcke | Von West nach Ost, in Blöcken. Meist 0 bis 256. |
| `height` | number | 16 | 0 bis 4096 Blöcke | Von unten nach oben, in Blöcken. Meist 0 bis 256. |
| `length` | number | 32 | 0 bis 4096 Blöcke | Von Nord nach Süd, in Blöcken. Meist 0 bis 256. |
| `turn` | number | 0 | -180 bis 180 Grad | Um die Senkrechte gedreht. In Grad. |
| `rounding` | number | 2 | 0 bis 4096 Blöcke | Der Radius seiner abgerundeten Kanten. In Blöcken. Meist 0 bis 32. |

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

Ein Tunnel entlang von Linien: eine Höhle, die einem gezeichneten Pfad folgt, eine Lavaröhre, ein Bergwerk. Ein runder Tunnel von Radius Blöcken entlang jeder Linie (ihre Breite, wenn Radius 0 ist), Tiefe Blöcke unter den Punkten der Linie, entlang seiner Länge durch Variation mal weiter, mal enger. Zeichne den Pfad oder gib die Splines eines Flusses oder einer Straße an, unter denen gegraben wird. Sein Wert ist der Abstand zur Tunnelwand, innen negativ.

Eingänge:

- `splines` (splines, optional) — Die Linien, denen gefolgt wird. Leer gelassen: die in Path gezeichnete Linie.

Ausgänge:

- `volume` (density) — Negativ innerhalb der Tunnel.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `path` | curve | none | each `x`, `z` | Die Linie, der der Tunnel folgt, wenn keine Splines angegeben sind (x und z über das Gelände). |
| `y` | number | 20 | -2048 bis 4096 Blöcke | Die Höhe des gezeichneten Pfads. In Blöcken. Meist -64 bis 320. |
| `radius` | number | 4 | 0 bis 4096 Blöcke | In Blöcken; 0: die halbe Breite jeder Linie. Meist 0 bis 32. |
| `depth` | number | 0 | 0 bis 4096 Blöcke | Wie weit unter den Punkten der Linien der Tunnel verläuft. In Blöcken. Meist 0 bis 256. |
| `variation` | number | 0.3 | 0 bis 1 | Wie stark er entlang seiner Länge weiter und enger wird. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Klumpen aus 3D-Rauschen, die einen Anteil des Raums einnehmen: Taschen, schwammartiger Fels, schwebende Inseln. 3D-Gradientenrauschen aus drei Oktaven, so zugeschnitten, dass das Volumen Anteil des Raums einnimmt, in Klumpen von etwa Maßstab Blöcken Durchmesser (flacher, je kleiner Squash ist). Beschränke es mit Limit volume auf ein Höhenband oder eine Maske, schneide es aus dem Boden heraus oder füge es darüber hinzu.

Ausgänge:

- `volume` (density) — Negativ innerhalb der Klumpen, ungefähr in Blöcken.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `share` | number | 0.2 | 0 bis 1 | Der Anteil des Raums, den die Klumpen einnehmen. |
| `scale` | number | 48 | 0 bis 4096 Blöcke | Etwa wie groß ein Klumpen ist, in Blöcken. Meist 0 bis 256. |
| `squash` | number | 0.6 | 0.1 bis 4 | Ihre Höhe im Verhältnis zu ihrer Breite. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Die Rauschhöhlen des Spiels als Volumen — Kammern mit Säulen, gewundene Tunnel, Nudelhöhlen — zwischen zwei Höhen, wo eine Maske es sagt. Das Rauschen, aus dem das Spiel seit 1.18 seine Höhlen gräbt, als Volumen zum Weiterformen: Käsehöhlen-Kammern mit Säulen, Spaghettitunnel und Nudelhöhlen, jede mit ihrer Dichte und Größe, zu Tiefste und Höchste Stelle hin und dort, wo die Maske abfällt, auslaufend. Anders als eine Höhlenschicht hat es keine Decke, keine Grundwasserleiter und keine Ausgestaltung: Kombiniere es mit anderen Volumen (halte es mit Kombinieren ▸ Schnittmenge unter einem Relief, schneide es mit einer Maske entlang eines Gesteinsbands heraus) und höhle es dann über den Eingang Volume carve des Map Output aus.

Eingänge:

- `mask` (mask, optional) — Wo die Höhlen hinkommen, von 0 bis 1. Leer gelassen: überall 1.

Ausgänge:

- `volume` (density) — Negativ in den Höhlen, ungefähr in Blöcken.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `cheese` | number | 0.5 | 0 bis 1 | Wie viel des Felsens die Kammern einnehmen. |
| `spaghetti` | number | 0.5 | 0 bis 1 | Wie viele gewundene Tunnel. |
| `noodles` | number | 0.3 | 0 bis 1 | Wie viele dünne Tunnel. |
| `low` | number | -56 | -2048 bis 4096 Blöcke | Die tiefste Höhe, die die Höhlen erreichen. In Blöcken. Meist -64 bis 320. |
| `high` | number | 48 | -2048 bis 4096 Blöcke | Die höchste Höhe, die sie erreichen. In Blöcken. Meist -64 bis 320. |
| `size` | number | 1 | 0.5 bis 2 | Wie groß sie sind (1: so, wie das Spiel sie gräbt). |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Volumen als eines: ihre Vereinigung, eines ohne die anderen oder ihre Gemeinsamkeit, auf Wunsch mit einer weichen Naht. Die Booleschen Operationen von Körpern, über so viele Volumen wie nötig: Verbinde sie mit A, B und so weiter — ein neuer leerer Eingang erscheint, sobald der letzte verbunden ist. Jeder Eingang nach A verbindet sich mit dem, was über ihm liegt, nach der Operation des Knotens oder einer eigenen: Union verbindet Höhlen zu einem Netz; Subtrahieren schneidet heraus (eine Höhle aus dem Boden, eine Türöffnung aus einer Wand); Schnittmenge behält nur, was sie gemeinsam haben. Smoothness rundet ihre Berührungsstellen über so viele Blöcke ab.
- `in.<name>` (density, optional) — Ein Volumen, in der Reihenfolge der Buchstaben.

Ausgänge:

- `volume` (density) — Die kombinierten Volumen.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `op` | choice | `union` | `union`, `subtract`, `intersect` | Wie sich jeder Eingang mit denen darüber verbindet, sofern er keine eigene Operation hat. `union`: Beide: was in einem von beiden liegt. `subtract`: A ohne B: B aus A herausgeschnitten. `intersect`: Nur, was in beiden liegt. |
| `smooth` | number | 0 | 0 bis 4096 Blöcke | Über wie viele Blöcke die Nähte abgerundet werden. Meist 0 bis 32. |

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

Ein vergrößertes oder verkleinertes und aufgerautes Volumen: Felswände, die nicht glatt sind. Grow schiebt die Oberfläche um so viele Blöcke nach außen (negativ: nach innen); Rauheit bewegt sie mit 3D-Rauschen von Roughness scale um bis zu so viele Blöcke nach innen und außen, sodass ausgehöhlte Hallen und Tunnel die unebenen Wände echter Höhlen bekommen.

Eingänge:

- `volume` (density) — Das Volumen.

Ausgänge:

- `volume` (density) — Vergrößert und aufgeraut.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `grow` | number | 0 | -64 bis 64 Blöcke | Blöcke, um die sich die Oberfläche nach außen bewegt (nach innen, wenn negativ). |
| `roughness` | number | 2 | 0 bis 4096 Blöcke | Wie weit das Rauschen die Oberfläche bewegt, in Blöcken. Meist 0 bis 16. |
| `scale` | number | 8 | 0 bis 4096 Blöcke | Wie groß die Unebenheiten sind, in Blöcken. Meist 0 bis 64. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Ein Volumen, zwischen zwei Höhen oder unter dem Boden gehalten, und dort, wo eine Maske es sagt. Hält ein Volumen zwischen Tiefste und Höchste Stelle und dort, wo die Maske über einhalb liegt, und lässt es über Übergang Blöcke auslaufen; mit Unter dem Boden und einem Relief außerdem mindestens Bedeckung Blöcke unter dessen Oberfläche, sodass Höhlen nie durchbrechen.

Eingänge:

- `volume` (density) — Das Volumen.
- `mask` (mask, optional) — Wo es behalten wird. Leer gelassen: überall.
- `height` (height, optional) — Das Relief, für Unter dem Boden. Leer gelassen: keines.

Ausgänge:

- `volume` (density) — Das Volumen, dort behalten, wo verlangt.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `low` | number | -64 | -2048 bis 4096 Blöcke | Die tiefste Höhe, die es erreicht. In Blöcken. Meist -64 bis 320. |
| `high` | number | 320 | -2048 bis 4096 Blöcke | Die höchste Höhe, die es erreicht. In Blöcken. Meist -64 bis 320. |
| `fade` | number | 4 | 0 bis 4096 Blöcke | Über wie viele Blöcke es an seinen Grenzen ausdünnt. Meist 0 bis 32. |
| `under` | boolean | true |  | Hält es unter dem angegebenen Relief. |
| `cover` | number | 4 | 0 bis 4096 Blöcke | Blöcke Boden, die über ihm unter dem Relief bleiben. Meist 0 bis 64. |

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

Höhlen, wie das Spiel sie seit 1.18 gräbt — Kammern, Tunnel, Nudelhöhlen, Schluchten, Wasser und Lava —, wo eine Maske es sagt. Eine der Höhlenschichten der Karte, vom Graphen erzeugt: Ihre Einstellungen sind die des Werkzeugs Höhlen, und die Maske sagt, wo ihre Höhlen hinkommen (sie dünnen aus, wo sie abfällt). Verbinde sie mit dem Höhlen-Eingang des Map Output; Anwenden fügt die Schicht hinzu oder aktualisiert sie, als die des Graphen markiert, und die Karte höhlt sie so aus wie gemalte Höhlen: abgedichtete Grundwasserleiter, Lava unter dem Lavaboden, Höhlenbiome und Ausgestaltung beim Export. Mehrere Schichten laufen über Merge cave layers.

Eingänge:

- `mask` (mask, optional) — Wo die Höhlen hinkommen, von 0 bis 1. Leer gelassen: überall 1.

Ausgänge:

- `layer` (layer) — Die Höhlenschicht und wie viel von jeder Stelle sie einnimmt.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `amount` | number | 1 | 0 bis 1 | Wie viel des maskierten Bereichs die Schicht einnimmt: niedriger, und ihre Höhlen werden weniger und lückenhafter. Ein mit dem Eingang `@amount` verbundenes Feld steuert ihn von Ort zu Ort. |
| `cheese` | boolean | true |  | Große Kammern mit darin stehenden Felssäulen (die Käsehöhlen des Spiels). |
| `cheese_density` | number | 0.5 | 0 bis 1 | Wie viel des Felsens die Kammern einnehmen. |
| `spaghetti` | boolean | true |  | Lange, gewundene Tunnel (die Spaghettihöhlen des Spiels). |
| `spaghetti_density` | number | 0.5 | 0 bis 1 | Wie viele Tunnel. |
| `noodles` | boolean | true |  | Dünne Tunnel, viele davon. |
| `noodles_density` | number | 0.5 | 0 bis 1 | Wie viele Nudelhöhlen. |
| `ravines` | boolean | true |  | Lange, tiefe, schmale Einschnitte. |
| `ravines_density` | number | 0.3 | 0 bis 1 | Wie viele Schluchten. |
| `low` | number | -56 | -2048 bis 4096 Blöcke | Die tiefste Höhe, die die Höhlen erreichen, in Blöcken. Meist -64 bis 320. |
| `high` | number | 319 | -2048 bis 4096 Blöcke | Die höchste Höhe, die Tunnel und Nudelhöhlen erreichen; die Decke hält sie unter dem Boden. In Blöcken. Meist -64 bis 320. |
| `chambers_high` | number | 54 | -2048 bis 4096 Blöcke | Die höchste Höhe, die Kammern und Schluchten erreichen: unter dem Meeresspiegel, wie im Spiel. In Blöcken. Meist -64 bis 320. |
| `roof` | integer | 6 | 0 bis 64 | Blöcke Fels, die über den Höhlen unter der Bodenoberfläche bleiben, außer an den Eingängen. |
| `openings` | number | 0.15 | 0 bis 1 | Der Anteil des Landes, wo sich Höhlen zum Himmel öffnen dürfen. |
| `cheese_size` | number | 1 | 0.5 bis 2 | Wie groß die Kammern sind (1: so, wie das Spiel sie gräbt). |
| `spaghetti_size` | number | 1 | 0.5 bis 2 | Wie breit und lang die Tunnel sind. |
| `noodles_size` | number | 1 | 0.5 bis 2 | Wie breit die Nudelhöhlen sind. |
| `ravines_size` | number | 1 | 0.5 bis 2 | Wie lang und tief die Schluchten sind. |
| `aquifers` | boolean | true |  | Wasser- und Lavaseen auf eigenen Pegeln, durch Felswände voneinander abgedichtet, wie das Spiel sie abdichtet. |
| `aquifer_density` | number | 0.35 | 0 bis 1 | Der Anteil der Felszonen, die Wasser oder Lava enthalten. |
| `aquifer_size` | number | 1 | 0.5 bis 2 | Wie groß eine Zone mit einem Pegel ist (1: 48 Blöcke breit, 24 hoch). |
| `water_high` | number | 56 | -2048 bis 4096 Blöcke | Der höchste Pegel, bis zu dem sich ein Grundwasserleiter füllt. In Blöcken. Meist -64 bis 320. |
| `lava` | number | 0.35 | 0 bis 1 | Der Anteil der gefluteten Zonen unterhalb von Lava unter, die Lava statt Wasser enthalten. |
| `lava_under` | number | 0 | -2048 bis 4096 Blöcke | Lavaseen nur unterhalb dieser Höhe. In Blöcken. Meist -64 bis 320. |
| `lava_floor` | boolean | true |  | Höhlen unterhalb von Lava floor height sind voller Lava, gleich welcher Zone (die Lava des Spiels unter y −54). |
| `lava_floor_y` | number | -54 | -2048 bis 4096 Blöcke | Die Oberseite des Lavabodens. In Blöcken. Meist -64 bis 320. |
| `seed` | seed | — | 0 bis 4294967295 | Ein anderer Seed ergibt eine andere Variante derselben Einstellungen. Fehlt er, wird er aus dem Namen des Knotens gebildet. |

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

Ein Höhlenbiom – üppige Höhlen, Tropfsteinhöhlen oder Tiefe Finsternis – zwischen zwei Höhen, dort wo eine Maske es vorgibt. Malt ein Höhlenbiom in den Fels zwischen Tiefste und Höchste Stelle, wo die Maske es vorgibt, so wie das Werkzeug Cave biome es malt: Die Höhlen dort erhalten beim Export seine Dekoration (Moos und Ranken, Tropfstein, Sculk). Verbinde es mit dem Eingang Cave biomes des Map Output; mehrere laufen über Merge cave layers. Anwenden fügt das Biom dort hinzu, wo der Graph es liefert, und lässt die übrigen Höhlenbiome der Karte, wie sie sind.

Eingänge:

- `mask` (Maske, optional) — Wo das Biom hinkommt, von 0 bis 1. Leer gelassen: überall 1.

Ausgänge:

- `layer` (Schicht) — Das Biom und wie viel es von jeder Stelle einnimmt.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `biome` | Auswahl | `lush` | `lush`, `dripstone`, `deep_dark` | Das Höhlenbiom. `lush`: Moos, Azaleen, Höhlenranken mit Leuchtbeeren, Tropfblätter über Tonbecken, Sporenblüten. `dripstone`: Tropfsteinblöcke, Stalaktiten und Stalagmiten. `deep_dark`: Sculk, Sculk-Sensoren, Sculk-Kreischer und Sculk-Katalysatoren (ab Minecraft 1.19). |
| `low` | Zahl | -64 | -2048 bis 4096 Blöcke | Die niedrigste Höhe, die es füllt, in Blöcken. Meist -64 bis 320. |
| `high` | Zahl | 40 | -2048 bis 4096 Blöcke | Die höchste Höhe, die es füllt, in Blöcken. Meist -64 bis 320. |
| `amount` | Zahl | 1 | 0 bis 1 | Wie viel der maskierten Fläche es einnimmt. Ein Feld, das mit dem Eingang `@amount` verbunden ist, steuert es Stelle für Stelle. |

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

Höhlenschichten (oder Höhlenbiome) als eine: Jede Stelle erhält die stärkste, oder, bei Höhlenbiomen, alle in ihren jeweiligen Höhen. Für eine Karte mit mehreren Arten von Höhlen (flache Tunnel überall, tiefe Kammern unter den Bergen) oder mehreren Höhlenbiomen: Verbinde sie mit A, B und so weiter – ein neuer leerer Eingang erscheint, sobald der letzte verbunden ist – und speise damit die Eingänge Höhlen oder Cave biomes des Map Output. Eine Spalte enthält eine Höhlenschicht; mit Both stapeln sich Höhlenbiome in verschiedenen Höhen in einer Spalte.
- `in.<name>` (Schicht, optional) — Eine Höhlenschicht oder ein Höhlenbiom, alle von derselben Art.

Ausgänge:

- `layer` (Schicht) — Die stärkste an jeder Stelle.

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `mode` | Auswahl | `stronger` | `stronger`, `both` | Wie Schichten, die an derselben Stelle vorliegen, zusammengeführt werden. `stronger`: Jede Stelle erhält die stärkere der beiden, B wo sie gleich sind: für Höhlenschichten und für Höhlenbiome in denselben Höhen. `both`: Nur Höhlenbiome: Wo beide vorliegen, werden beide gemalt, jedes zwischen seinen eigenen Höhen (Tiefe Finsternis weit unten, üppige Höhlen darüber). |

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

## Ausgaben {#outputs}

### Map output — `output.map` {#map-output--outputmap}

Was der Graph der Karte gibt: ihren Boden, ihr Wasser, ihre Oberfläche, ihr Klima, ihr Leben, ihren Untergrund und ihre Masken, jeder Eingang optional. Der letzte Knoten des Graphen, wie ein Material Output in Blender: ein Knoten mit einem Eingang für alles, was die Karte aufnehmen kann. Verbinde nur, was der Graph erzeugt; ein leer gelassener Eingang behält, was die Karte hat (oder nimmt den Standardwert, den er anzeigt). Ein Graph kann mehrere Map Outputs enthalten, um Varianten zu vergleichen: Verwendet wird der als Aktiv markierte.

Eingänge:

- `height` (Höhe, optional) — Die Höhe des Bodens, in Blöcken. Leer gelassen: der Boden der Karte, wie er ist.
- `water` (Höhe, optional) — Die Oberfläche von Flüssen und Seen, in Blöcken: Wo sie über dem Boden liegt, füllt Wasser bis zu ihr auf. Leer gelassen: keine, nur das Meer der Welt.
- `albedo` (Farbe, optional) — Die Farbe des Bodens: Die ihr nächsten Blöcke werden gewählt, wenn Gelände leer gelassen ist. Leer gelassen: keine.
- `terrain` (Terrain, optional) — Das Terrain (das Blockmaterial) jeder Spalte. Leer gelassen: aus Albedo, wenn es angegeben ist, sonst die Terrains der Karte.
- `biome` (Biom, optional) — Das Biom des Spiels für jede Spalte. Leer gelassen: aus Temperatur und Feuchte, wenn angegeben, sonst die Biome der Karte.
- `temperature` (Maske, optional) — Die Temperatur des Klimas: 0 ist −30 °C, 1 ist +45 °C. Leer gelassen: keine.
- `humidity` (Maske, optional) — Wie feucht das Klima ist, von 0 bis 1. Leer gelassen: keine.
- `level.1.top` (Höhe, optional) — Die Oberseite einer Felsebene über dem Boden (eine eigene Ebene vom Typ Massiv): schwebende Inseln, Überhänge, Bögen. Leer gelassen: keine.
- `level.1.bottom` (Höhe, optional) — Die Unterseite dieser Ebene: Wo sie über dem Boden liegt, ist dazwischen Leere. Leer gelassen: keine.
- `level.1.color` (Farbe, optional) — Die Farbe des Felses dieser Ebene: Die ihr nächsten Blöcke werden gewählt, aus der Albedo-Palette. Leer gelassen: die Farbe des Felses.
- `level.2.top` (Höhe, optional) — Die Oberseite einer Felsebene über dem Boden (eine eigene Ebene vom Typ Massiv): schwebende Inseln, Überhänge, Bögen. Leer gelassen: keine.
- `level.2.bottom` (Höhe, optional) — Die Unterseite dieser Ebene: Wo sie über dem Boden liegt, ist dazwischen Leere. Leer gelassen: keine.
- `level.2.color` (Farbe, optional) — Die Farbe des Felses dieser Ebene: Die ihr nächsten Blöcke werden gewählt, aus der Albedo-Palette. Leer gelassen: die Farbe des Felses.
- `level.3.top` (Höhe, optional) — Die Oberseite einer Felsebene über dem Boden (eine eigene Ebene vom Typ Massiv): schwebende Inseln, Überhänge, Bögen. Leer gelassen: keine.
- `level.3.bottom` (Höhe, optional) — Die Unterseite dieser Ebene: Wo sie über dem Boden liegt, ist dazwischen Leere. Leer gelassen: keine.
- `level.3.color` (Farbe, optional) — Die Farbe des Felses dieser Ebene: Die ihr nächsten Blöcke werden gewählt, aus der Albedo-Palette. Leer gelassen: die Farbe des Felses.
- `level.4.top` (Höhe, optional) — Die Oberseite einer Felsebene über dem Boden (eine eigene Ebene vom Typ Massiv): schwebende Inseln, Überhänge, Bögen. Leer gelassen: keine.
- `level.4.bottom` (Höhe, optional) — Die Unterseite dieser Ebene: Wo sie über dem Boden liegt, ist dazwischen Leere. Leer gelassen: keine.
- `level.4.color` (Farbe, optional) — Die Farbe des Felses dieser Ebene: Die ihr nächsten Blöcke werden gewählt, aus der Albedo-Palette. Leer gelassen: die Farbe des Felses.
- `cover` (Schicht, optional) — Die Bodendecken-Schicht jeder Spalte (Gras, Blumen, Moos…), über ihre Nummer unter den Bodendecken der Welt, und wie stark. Leer gelassen: die der Karte.
- `objects` (Schicht, optional) — Die Objektschicht jeder Spalte (Bäume, Felsen…), und wie dicht. Leer gelassen: die der Karte.
- `understory` (Schicht, optional) — Die Unterwuchs-Schicht jeder Spalte (Büsche, Farne…), und wie dicht. Leer gelassen: die der Karte.
- `pockets` (Schicht, optional) — Die Einschluss-Schicht jeder Spalte (Erze, Ton, Kies im Gestein), und wie stark. Leer gelassen: die der Karte.
- `caves` (Schicht, optional) — Die Höhlen jeder Spalte, aus Cave-Layer-Knoten: Ihre erste Ebene ist der Schlüssel der Einstellungen eines Cave-Layer-Knotens (keine Nummer unter den Schichten der Karte), ihre zweite, wie viel der Fläche die Schicht einnimmt. Anwenden macht die Schicht jedes Knotens zu einer der Karte, als die des Graphen markiert. Leer gelassen: die der Karte.
- `cave_biomes` (Schicht, optional) — Höhlenbiome (üppige Höhlen, Tropfsteinhöhlen, Tiefe Finsternis) zwischen ihren Höhen, aus Cave-Biome-Knoten: Ihre erste Ebene ist der Schlüssel der Einstellungen eines Cave-Biome-Knotens (oder zweier mit Both zusammengeführter), ihre zweite, wie viel der Fläche sie einnehmen. Leer gelassen: die der Karte.
- `annotations` (Schicht, optional) — Die Anmerkungsfarbe jeder Spalte. Leer gelassen: die der Karte.
- `structures` (Instanzen, optional) — Gebäude, Dörfer und die Strukturen des Spiels, die platziert werden, jeweils auf dem erzeugten Boden gebaut; ein erneutes Anwenden ersetzt die vom Graphen platzierten, nie die von Hand platzierten. Leer gelassen: keine.
- `roads` (Splines, optional) — Straßen und Wege, entlang ihrer Linien angelegt, mit ihrer Breite und Art. Leer gelassen: keine.
- `volume.carve` (Dichte, optional) — Ein aus dem Boden ausgeschnittenes Volumen: Wo sein Wert (ungefähr der Abstand zu seiner Oberfläche, in Blöcken) negativ ist, Luft, geschrieben in die geformten Blöcke der Karte. Leer gelassen: keine.
- `volume.add` (Dichte, optional) — Ein hinzugefügtes Felsvolumen: Wo sein Wert (ungefähr der Abstand zu seiner Oberfläche, in Blöcken) negativ ist, Fels aus dem Terrain der Spalte (Bögen, Überhänge, schwebender Fels), geschrieben in die geformten Blöcke der Karte. Leer gelassen: keine.
- `mask.flow` (Maske, optional) — Wo Wasser fließt, als Maske „flow“ in die Karte geschrieben. Leer gelassen: keine.
- `mask.wear` (Maske, optional) — Wo der Boden abgetragen wurde, als Maske „wear“ geschrieben. Leer gelassen: keine.
- `mask.deposition` (Maske, optional) — Wo sich Sediment abgelagert hat, als Maske „deposition“ geschrieben. Leer gelassen: keine.
- `mask.snow` (Maske, optional) — Wo Schnee liegt, als Maske „snow“ geschrieben. Leer gelassen: keine.
- `mask.<name>` (Maske, optional) — Jede andere Maske, unter ihrem Namen in die Karte geschrieben (mask.moss schreibt „moss“).

| Einstellung | Typ | Standard | Bereich | Wirkung |
|---|---|---|---|---|
| `active` | Wahrheitswert | true |  | Ob die Karte diese Ausgabe übernimmt, wenn der Graph mehrere hat. |
| `albedo_palette` | Auswahl | `natural` | `natural`, `rock`, `desert`, `snowy`, `every` | Die Blöcke, zu denen Albedo und die Farben der Ebenen werden. `natural`: Erden, Stein, Sand, Schnee: die Blöcke einer natürlichen Landschaft. `rock`: Nur Steine. `desert`: Sande, Sandsteine, Terrakotten. `snowy`: Schnee, Eis, heller Stein. `every`: Jeder volle Block des Spiels. |
| `paint_biomes` | Wahrheitswert | false |  | Malt den Boden passend zu den Biomen: Sand in den Wüsten, Schnee in der Tundra. |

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
