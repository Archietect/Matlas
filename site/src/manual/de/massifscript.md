<!-- source: 6c409afa69bbf61cf70229a2fa14abe051e47727 -->
# MassifScript {#massifscript}

MassifScript ist der Geländegraph, als Text geschrieben. Ein Skript baut genau das, was der Editor des Geländegenerators baut – Knoten, Verbindungen, Einstellungen, Rahmen, Verbundknoten, freigegebene Einstellungen und die Eingänge des Map Output –, und das Ergebnis öffnet sich im Editor als gewöhnlicher Graph, den du von Hand verschieben, ändern und erweitern kannst. Jeder Graph lässt sich wieder als Skript schreiben.

Es ist nicht die Lua-Skriptsprache von **Datei ▸ Skript ausführen…** (siehe [scripting.md](scripting.md)), die auf die Karte wirkt. MassifScript beschreibt nur den Knotengraphen, der das Gelände erzeugt.

```text
project "Alpine Mountains" {
    seed = 4268;

    group "Base Terrain" {
        color = #347a52;
        base = FractalNoise(scale: 2600, height: 700, base: 40, octaves: 9);
        ridges = RidgedNoise(scale: 1400, height: 500, seed: 7);
        mountains = Add(base, ridges, strength: 0.8);
    }

    group "Geology" {
        eroded = StreamErosion(Warp(mountains));
    }

    slope = SlopeMask(eroded);
    output height = eroded;
    output mask.steep = slope;
}
```

## Im Editor {#in-the-editor}

Die Schaltfläche **Skript** oben rechts im Graphen (eine Seite mit `<>`) zeigt den Bereich **Skript** neben dem Graphen an (an seiner Stelle, wenn das Fenster schmal ist).

- Er beginnt mit dem Graphen als Skript geschrieben und folgt dem Graphen, solange du nichts darin getippt hast.
- Was du tippst, wird beim Tippen geprüft: Fehler werden rot unterstrichen, Warnungen grau, jeweils unter dem Text mit Zeile und Spalte aufgelistet.
- **Anwenden** erzeugt den Graphen aus dem Skript, als ein einziger Schritt zum Rückgängigmachen. Knoten, die schon da waren, behalten ihre Plätze; neue werden von links nach rechts angeordnet, jede Gruppe in einem eigenen Rahmen.
- **Graph → Skript** (der kreisförmige Pfeil) schreibt den Graphen, wie er jetzt ist, und ersetzt das Getippte.
- **Für KI kopieren** (die Funken) kopiert eine Anleitung, die du in einen beliebigen KI-Chat einfügen kannst (ChatGPT, Claude, Mistral…): was MassifScript ist, seine Grammatik, jeder Knoten mit seinen Eingängen, Ausgängen und Einstellungen, Beispiele und der gerade geöffnete Graph als Skript. Füge sie ein und sag dann, was du willst („eine alpine Bergkette um ein Gletschertal, mit Flüssen“); füge das Skript aus der Antwort in den Bereich ein und klicke auf Anwenden.
- Das Dateimenü des Bereichs öffnet und speichert `.mscript`-Dateien. Ein Skript, das andere importiert (`import "lib.mscript";`), liest sie aus demselben Ordner.

## Die Sprache {#the-language}

### Projekt und Gelände {#project-and-terrain}

Ein Skript ist ein einziges `project "Name" { … }`; Anweisungen können auch ohne es auf oberster Ebene stehen. Darin ist `seed = 4268;` der Seed des Geländes, `size = 8192;` seine Seitenlänge in Blöcken (die der Karte, wenn weggelassen) und `sea_level = 62;` sein Meeresspiegel.

Kommentare sind `// to the end of the line` und `/* between these */`.

### Knoten {#nodes}

```text
name = NodeType(input, other_input, setting: value, …);
```

- **Eingänge** kommen zuerst, in der Reihenfolge, in der der Katalog sie aufführt, oder über ihren Namen (`mask: m`).
- **Einstellungen** werden immer benannt. Weggelassene behalten ihre Standardwerte.
- **`name`** wird zur ID des Knotens. Andere Knoten nehmen ihn als Eingang: `eroded` (sein erster Ausgang) oder `eroded.flow` für einen anderen seiner Ausgänge.
- Ein Knoten kann in die Argumente eines anderen geschrieben werden: `forest = Blend(a, b, mask: InvertMask(slope));`. Er wird nach beiden benannt: `forest_invert_mask`.
- Eine Einstellung, die ein Feld steuern kann (im Katalog mit * markiert), nimmt einen Knoten: `FractalNoise(height: mountains_mask)`.
- Attribute nach dem Aufruf geben dem Knoten einen im Editor angezeigten Namen, eine Notiz, oder überbrücken ihn:

  ```text
  soft = Blur(hills) { name: "Soft hills"; note: "for the coast"; bypass: true; };
  ```

Jeder Knoten der Registry hat einen CamelCase-Namen, der aus dem aktuellen Katalog gebildet wird: `FractalNoise` (noise.fbm), `Erosion`, `SlopeMask`, `Levels`, `MountainRange`, `AlpineRange` (der Verbundknoten von Massif)…

Aliasse lesen sich wie die Wörter, die man gewöhnlich benutzt. Manche bringen eigene Einstellungen mit:

- `Multiply`, `Add`, `Max`… sind Blend in diesem Modus.
- `RidgedNoise` ist FractalNoise im Stil ridged.
- `Remap` ist Levels; `DomainWarp` ist Warp; `HydraulicErosion` und `StreamErosion` sind Erosion.

Ein Typ lässt sich immer über seine ID aufrufen (`noise.fbm(…)`, `"massif:mountain"(…)`), und ein Aufruf erzeugt die neueste Version eines Typs: Eine ältere Version wird mit `@` aufgerufen, etwa `Erosion@1(…)` (die Stream erosion aus 1.2) oder `Transform@1(…)`, und der Skriptbereich schreibt sie auch so.

### Werte {#values}

- **Zahlen**, mit Arithmetik: `+ - * / % ^`, Klammern, Vergleiche, `&& || !`, `c ? a : b`. Die Funktionen sind `min max abs sqrt floor ceil round pow clamp lerp sin cos tan exp ln` und `pi`.
- **Texte**: `"ridged"`, mit `+` verkettet.
- **Wahrheitswerte**: `true` und `false`.
- **Farben**: `#347a52`.
- **Listen** (`[1, 2, 3]`) und **Objekte** (`{ x: 0.3, z: 0.6 }`). Punkte und Kurven sind Listen von Objekten, deren `x` und `z` Bruchteile der Seitenlänge des Geländes sind, von 0 bis 1.

Jede Berechnung wird ein einziges Mal ausgeführt, wenn das Skript angewendet wird: Der Graph enthält ihre Ergebnisse.

### Variablen, Bedingungen und Schleifen {#variables-conditions-and-loops}

```text
const ranges = 3;
let height = 400;
for i in 0..ranges {
    ridge[i] = MountainRange(height: height, seed: i);
    height = height + 150;
}
if ranges > 2 { tallest = Max(ridge[1], ridge[2]); } else { tallest = Blur(ridge[0]); }
```

- `const`-Werte können sich nicht ändern; `let`-Werte ändern sich mit `name = …;`.
- `for v in 0..4` und `for v in [a, b, c]` wiederholen ihren Block. In einer Schleife werden Knoten mit einem Index benannt: `ridge[i]` erzeugt `ridge_0`, `ridge_1`…, und `ridge[i - 1]` liest einen davon.
- Schleifen und Bedingungen bestimmen nur, was gebaut wird. Der Graph selbst hat keine Schleifen.

### Gruppen {#groups}

```text
group "Geology" {
    color = #8a6a3a;
    description = "Erosion and rivers";
    …
}
```

Eine Gruppe ist ein Rahmen um die Knoten, die in ihr geschrieben stehen. Gruppen lassen sich verschachteln. Eine Gruppe kann weiter unten mit ihrer ID erneut geschrieben werden (`group geology "Geology" { … }`), um ihr Knoten hinzuzufügen; die IDs werden aus den Titeln gebildet (`geology`, `base_terrain`).

### Ausgaben {#outputs}

`output height = eroded;` speist die Höhe des Map Output. Die Karte nimmt:

- `height` und `water`;
- `albedo`, `terrain`, `biome`, `temperature` und `humidity`;
- `cover`, `objects`, `understory`, `pockets`, `caves`, `cave_biomes` und `annotations`;
- `structures` und `roads`;
- `volume.carve` und `volume.add`;
- jede Maske als `mask.<name>`.

Auch ein paar gängige Wörter werden verstanden: `terrain` mit einem Relief ist die Höhe, `vegetation` sind die Objekte.

### Komponenten {#components}

Eine Komponente ist ein im Skript geschriebener Verbundknoten:

```text
component MountainGenerator(relief: height?, seed: seed = 42, height: float = 800, roughness: float = 0.5) {
    label = "Mountain generator";
    summary = "Two noises, the higher of each.";
    expose height { label: "Mountain height"; min: 0; max: 2000; unit: "blocks"; }

    base = FractalNoise(seed: seed, height: height, roughness: roughness);
    ridges = RidgedNoise(seed: seed, scale: 900);
    terrain = Max(base, ridges);
    output terrain;
}

west = MountainGenerator(height: 900, seed: 1);
```

- Als Anschluss typisierte Parameter sind ihre **Eingänge**: height, mask, color, vector, terrain, biome, layer, points, splines, footprints, instances, density. Ein `?` macht einen optional.
- Parameter vom Typ `float`, `int`, `bool`, `seed`, `choice`, `string` oder `value` sind **Einstellungen**, die sie freigibt. Ihre Knoten übernehmen sie als Werte. Eine Einstellung kann die Einstellungen mehrerer Knoten speisen, wie `seed` oben.
- `expose name { … }` legt fest, wie eine Einstellung angezeigt wird: `label`, `help`, `min`, `max`, `soft` (der Bereich des Schiebereglers, `[0, 500]`), `unit`, `control`, `category`, `advanced`, `default`. Bei einem Eingang gibt es dessen Beschriftung und Hilfe an.
- `label`, `category`, `summary` beschreiben die Komponente in der Bibliothek.
- `output name;` (oder `output name = node;`) gibt ihr einen Ausgang. Verwende sie wie jeden Knoten und lies einen anderen Ausgang mit `west.name`.

Sie wird zu einem Verbundknoten des Dokuments (`project:MountainGenerator`), den der Editor öffnet und bearbeitet wie einen, der mit ⌘G erstellt wurde.

### Importe {#imports}

`import "lib.mscript";` führt zuerst ein anderes Skript aus, relativ zu dem, das es importiert: Seine Komponenten, Konstanten und Knoten werden zu denen dieses Skripts. Eine Datei wird nur einmal gelesen, egal wie oft sie importiert wird.

## Fehler {#errors}

Fehlermeldungen sagen, wo der Fehler liegt und was gemeint war:

```text
3:12: unknown node “FractalNoize” (did you mean “FractalNoise”?)
5:30: Levels has no setting “gama” (did you mean “gamma”?)
7:15: wrong type: “layers” gives a terrain, but Blur's input “in” takes a height
9:1: expected “;” at the end of the statement, found “b”
```

Eine Einstellung außerhalb ihres Bereichs ist eine Warnung: Sie wird in den Bereich zurückgeholt, wie es auch der Editor tut.

## Jedes Mal derselbe Graph {#the-same-graph-every-time}

Dasselbe Skript erzeugt immer denselben Graphen: Knoten-IDs sind die Namen im Skript, und Knoten, die in Argumenten oder Schleifen entstehen, werden danach benannt, wo sie geschrieben stehen. Schreibt man einen Graphen als Skript und wendet dieses Skript an, entsteht wieder derselbe Graph: seine Knoten, Einstellungen, Verbindungen, Namen, Notizen, Rahmen und Verbundknoten. Ein von Hand geschriebenes Skript darf Schleifen, Konstanten und Importe verwenden: Der Graph, den es erzeugt, enthält ihre Ergebnisse, und schreibt man diesen Graphen zurück, erhält man ein Skript ohne sie.

## Auf der Kommandozeile {#on-the-command-line}

```text
massif-cli mscript guide [--graph graph.json]   # the guide to paste into an AI chat
massif-cli mscript guide --reference            # the language and the catalogue alone
massif-cli mscript build in.mscript out.json    # a script made into a terrain graph
massif-cli mscript check in.mscript             # what is wrong in a script, line:column
massif-cli mscript decompile graph.json         # a graph written as a script
```

[massifscript-reference.md](massifscript-reference.md) ist die Referenz, die die Anleitung enthält: jeder Knoten unter seinem Skriptnamen, aus der Registry erzeugt.

## Für Werkzeuge {#for-tools}

`massif_terrain::mscript` ist dafür gebaut, von anderen Programmen aufgerufen zu werden. Ein **MCP-Server**, mit dem ein KI-Assistent den geöffneten Graphen in Massif direkt lesen, bauen und ändern könnte, ist geplant, aber noch nicht ausgeliefert: Vorerst ist **Für KI kopieren** und das Einfügen der Antwort in den Bereich Skript der Weg, und `massif-cli mscript` bedient Werkzeuge auf der Kommandozeile. Was ein solcher Server aufrufen wird, ist bereits vorhanden:

- `compile` liefert den Graphen, die Schritte, aus denen er besteht, und die Fehler mit Zeile und Spalte.
- `decompile` liefert den Text eines Graphen.
- `guide` und `reference` liefern die Dokumentation.
- `names` ordnet CamelCase-Namen Knotentypen zu und umgekehrt.

Die Schritte sind die Bearbeitungsoperationen von `massif_terrain::format::Op`, die auch der Editor und `massif-cli terrain patch` verwenden, sodass ein Skript, der Editor und ein Modell denselben Graphen auf dieselbe Weise ändern.
