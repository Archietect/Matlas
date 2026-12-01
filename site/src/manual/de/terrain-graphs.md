<!-- source: 0dc1d59a35676fabee53d174a999262557c8a19f -->
# Geländegraphen {#terrain-graphs}

[← Zurück zum README](../README.md)

Die **Gelände**-Seite von Massif erzeugt Landschaften aus Knoten, im Geist von Gaea und World Machine: Formen, Erosion, Flüsse, Klima, Höhlen und Dörfer, zu einem Graphen verdrahtet, beleuchtet in einem Betrachter angesehen und dann in die Karte geschrieben. Du wechselst oben links im Fenster zu ihr.

Ihr Arbeitsbereich **Generator** enthält den **Geländegenerator** von 1.2, vier Panels, die zusammenarbeiten: die **Knotenbibliothek**, die **Generator-Ansicht**, den **Generator-Graph** und die **Knoteneigenschaften**. Die ersten Seiten unten behandeln ihn. Ein Graph lässt sich auch als Text schreiben, in [MassifScript](massifscript.md).

Der Geländegenerator ist der einzige Generator von Massif. Eine Karte, die mit dem Generator früherer Versionen, dem klassischen Graphen, erstellt wurde, öffnet sich mit diesem Graphen, Knoten für Knoten in einen des Geländegenerators umgewandelt (siehe [Graphen früherer Versionen](#graphs-of-earlier-versions)).

Jeder Knoten und jede Einstellung ist in [terrain-nodes.md](terrain-nodes.md) aufgeführt.

## Der Geländegenerator {#the-terrain-generator}

Die Gelände-Seite öffnet sich im Arbeitsbereich **Generator**, dessen Panels als **Experimentell** markiert sind, solange der Generator seinen Weg sucht. Die Beispiele und Vorlagen des Startbildschirms öffnen sich dort, mit ihrem Graphen und seiner Vorschau, und die Welt-Seite erst, wenn du zu ihr gehst (Auf die Karte anwenden oder der Seitenumschalter).

[![Kommentierter Generator mit einer alpinen Vorschau über den verbundenen Geländeknoten.](assets/workspaces/terrain-generator.webp)](assets/workspaces/terrain-generator.webp)

Folge den Verbindungen unter der Vorschau, um zu sehen, was jeder Knoten zum alpinen Gelände beiträgt. [In voller Größe ansehen](assets/workspaces/terrain-generator.webp).

Die vier Panels sind als Einheit angeordnet, und wie jedes Panel von Massif lässt sich jedes verschieben, tauschen, in Tabs legen, in ein eigenes Fenster lösen oder schließen und in der Panelauswahl jedes Bereichs, in deren Abschnitt **Gelände**, wieder wählen:

- **Knotenbibliothek**, links: die Knoten des Generators nach Kategorie, zum Suchen und Hinzufügen. Ein angeklickter Knoten landet in der Mitte der Graphansicht; gezogen dort, wo er abgelegt wird. Verbundknoten sind unter **Verbundknoten** aufgeführt.
- **Generator-Ansicht**, oben in der Mitte: das Terrain des ausgewählten Knotens oder des Map Output, beleuchtet, in 2D oder 3D, mit **Live** und **Auf die Karte anwenden** (siehe [Die Generator-Ansicht](#the-generator-viewer)).
- **Generator-Graph**, darunter: die Knoten und ihre Verbindungen, mit dem Bereich **Skript** (MassifScript) und einer Statuszeile am unteren Rand: was gerade berechnet wird, wie lange das letzte Bild gedauert hat, die Grafikkarte, der Cache (siehe [Der Generator-Graph](#the-generator-graph)).
- **Knoteneigenschaften**, rechts: die Einstellungen des ausgewählten Knotens oder die des Graphen selbst, wenn kein Knoten ausgewählt ist (siehe [Knoteneinstellungen](#node-settings)).

Sie arbeiten zusammen, wo immer sie liegen: Einen Knoten im Graphen auszuwählen zeigt seine Einstellungen und sein Terrain, und Rückgängig in jedem von ihnen macht die letzte Änderung am Graphen rückgängig. Der Graph wird mit der Welt gespeichert.

![Der Arbeitsbereich Generator der Gelände-Seite: Knotenbibliothek, Betrachter, Graph und Knoteneigenschaften, der Verbundknoten Alpine Range ausgewählt](images/generator-workspace.png)

### Was ein Graph erzeugt {#what-a-graph-makes}

Ein Graph endet in einem **Map Output**, wie Blenders Material Output: ein Knoten mit einem Eingang für alles, was die Karte aufnehmen kann – Höhe, Wasser, Albedo (die Farbe des Bodens), Gelände, Biom, Temperatur und Feuchte, Vegetation, Höhlen, vier Felsebenen (mit ihren Farben) und jede Maske (`mask.snow`, `mask.flow`, `mask.<name>`). Jeder Eingang ist optional und sagt, wofür er steht, wenn er leer bleibt. Anschlüsse haben Typen, in Farben: Höhen, Masken (0 bis 1), Farben, Vektoren (Wind), Terrains und Biome; eine Höhe und eine Maske speisen einander, eine Farbe speist eine Zahl über ihre Helligkeit, eine Zahl eine Farbe als Grauton.

### Knoten {#nodes}

Formen, aus denen eine Gebirgskarte besteht (Ketten entlang eines gezeichneten Kamms, von Hand platzierte Gipfel, alpine und abgerundete Massive, Vulkane, Tafelberge, Canyons, Gletschertäler, Bruchstufen, Dünen, Karst, Krater, Inseln, Archipele entlang einer Kette, Küstenlinien), Anpassungen (Stufen, Kurven, Terrassen, Schichten, Falten, Verzerrungen, Schärfen, Transformationen), Simulationen (thermische und fluviale Erosion, Wasserfluss), Klima (Temperatur, Wind, Niederschlag mit Regenschatten, Feuchtigkeit, die Biome des Spiels), Masken dessen, was das Relief ist (Neigung, Höhe, Krümmung, Ausrichtung, Sonnenlicht, Offenheit, Schnee, Nässe, Abstand), Farben (Verläufe aus der Natur, Mischungen) und Terrains (Schichten nach Masken). Positionen sind Bruchteile des Geländes, Abstände und Höhen Blöcke. Jeder Knoten und jede Einstellung ist in [terrain-nodes.md](terrain-nodes.md) aufgeführt.

### Leichte Grundformen, Transformieren und Kombinieren {#light-primitives-transform-and-combine}

Wie in Gaea lässt sich eine Landschaft aus ein paar leichten Teilen statt aus einem schweren Knoten bauen. Der Knoten **Berg** erzeugt einen Berg in der Mitte des Geländes aus sechs Einstellungen: **Maßstab** (seine Breite am Fuß), **Höhe**, **Stil** (Einfach, Erodiert, Old, Alpin, Schichten), **Bulk** (von Niedrig, einem schlanken Gipfel, bis Hoch, einem Massiv), **Reduce details** (überlässt das feinste Relief der Erosion und beschleunigt die Vorschau) und **Seed**. Er kostet etwa halb so viel wie Alpine mountains (10,5 gegenüber 23,4 ms für eine Kachel von 256² in voller Detailstufe auf einem Kern). **Transformieren** verschiebt, dreht, skaliert, streckt und verformt dann ein Relief, in voller Detailstufe, Kachel für Kachel (seine erste Version arbeitete in der Auflösung der Simulationen und bleibt für Graphen erhalten, die damit erstellt wurden). **Kombinieren** vereint beliebig viele Reliefs: Verbinde **In 1**, und ein leeres **In 2** erscheint, und so weiter; jeder Eingang nach dem ersten hat eine eigene **Maske**, und sie werden in der Reihenfolge ihrer Nummern nach einem Modus (Überblenden, Addieren, Subtrahieren, Max, Min, Multiplizieren, Mittel, Differenz, Negativ multiplizieren, Überlagern, Power) und einer **Stärke** kombiniert. In MassifScript werden die Eingänge der Reihe nach angegeben, `Mixer(a, b, c, mode: "max")`, eine Maske über ihren Namen in Backticks (`` `mask.2`: m ``); im JSON eines Graphen heißen sie `in.1`, `in.2`… und `mask.2`, `mask.3`….

**Überblenden**, **Farben mischen**, **Terrain layers**, **Merge cave layers** und **Combine volumes** wachsen seit 1.3 auf dieselbe Weise: Überblenden nimmt **A**, **B**, **C** und so weiter, wobei ein neuer leerer Eingang erscheint, sobald der letzte verbunden ist, sodass ein einziges Überblenden · Max für eine ganze Kette davon steht. Jeder Eingang nach A hat eine eigene Maske und, in den Einstellungen des Knotens unter **Je Eingang**, einen eigenen Modus (den Modus des Knotens, sofern kein anderer gewählt ist): B addiert, C per Max übernommen, D subtrahiert, in einem Knoten. Farben mischen legt beliebig viele Färbungen übereinander, jede mit ihrer Maske und ihrem Modus; Terrain layers nimmt so viele Schichten wie nötig (Layer 1, Layer 2…), jede mit ihrem Terrain unter Je Eingang; Merge cave layers und Combine volumes nehmen beliebig viele Eingänge, ein Volumen auf Wunsch mit einer eigenen Operation. Zuvor erstellte Graphen behalten ihre Knoten, wie sie waren (Überblenden mit A, B und Maske, Terrain layers mit sechs Schichten): Sie laden und rechnen unverändert, und neue Knoten sind die neuen Versionen. Im JSON eines Graphen heißen die Eingänge `in.1`, `in.2`… (`layer.1`… bei Terrain layers), und die Einstellung eines Eingangs wird hinter seine Nummer geschrieben: `"mode.3": "subtract"`, `"terrain.2": "Sand"`.

### Erosion {#erosion}

**Erosion** (in der Familie Simulieren, eine neue Version von Stream erosion) macht aus Buckeln Gebirgsketten, die von echten Tälern entwässert werden. Wasser sammelt sich zu Flüssen, die ihr Bett nach der Fließkraft einschneiden (je mehr Wasser und je steiler, desto tiefer), mitnehmen, was sie abtragen, und es ablagern, wo sie langsamer werden, während die Hänge dazwischen kriechen und bis zum Schuttwinkel zurückrutschen. Sie arbeitet über das ganze Gelände von grob nach fein, sodass ein Fluss von einem Tal ins nächste weiterläuft, und Anwenden Fenster für Fenster ergibt dasselbe wie ein einziges Anwenden: Es gibt keine Nähte. Ihre Einstellungen sind die von Gaea: **Duration** (wie lange das Land erodiert ist), **Downcutting** (tiefe, enge Täler und scharfe Grate oder breite Täler und runde Hügel), **Erosion scale** (wie breit die kleinsten Täler sind; breiter arbeitet gröber und schneller), **Sediment removal** (0 füllt die Talböden und breitet Schwemmfächer aus, 1 trägt alles fort), **Rock softness**, **Base level** (darunter wird nichts eingeschnitten, auch nicht unter dem Meer), dazu weiter unten **Talus angle**, **Stufen** und **Seed**. Die Masken **Hardness** und **Rainfall** variieren den Fels und den Regen; ihre Masken **Abfluss**, **Wear**, **Ablagerung** und **Sediment** färben Flüsse, Rinnen und Schwemmland. Sie ist etwa hundertmal schneller als Stream erosion: 46, 148 und 660 ms für eine Simulation von 512², 1024² und 2048² Samples, gegenüber 3,0, 15,4 und 83 s. Derselbe Graph liefert auf jedem Rechner dasselbe Ergebnis. Mit Stream erosion erstellte Graphen behalten sie (`Erosion@1` in MassifScript), und der Verbundknoten **Alpine Range** verwendet jetzt Erosion (seine Version 2: Erosion und Downcutting freigegeben, ein Ausgang Ablagerung).

Version 3 von Erosion lässt die großen Täler sich winden, wie Flüsse es tun. Die Entwässerung wird weiterhin von grob nach fein berechnet, aber die Änderung jeder Stufe wird über eine sanfte Verzerrung von etwa einem groben Sample an die feinere weitergegeben, sodass die Täler nicht mehr in geraden Linien entlang der acht Richtungen des groben Rasters verlaufen; die Verzerrungen aller Stufen summieren sich zu Windungen auf jeder Skala. Sie kostet etwa ein Fünftel mehr (0,69 s statt 0,47 s auf einem Relief von 2048²). Zuvor erstellte Graphen behalten Version 2 (`Erosion@2`).

### Feine Erosion: Mikroerosion, Felssturz, Gletschertäler {#fine-erosion-micro-erosion-rock-slide-glacial-valleys}

Drei Knoten der Familie Simulieren vollenden ein Relief, das Erosion geformt hat, so wie Gaeas Erosion es hinterlässt, in der vollen Auflösung der Simulation:

- **Mikroerosion** schneidet die feine Textur: Auf jedem Hang sammelt sich der Regen zu Rillen, die nebeneinander hinablaufen, sich vereinen und Rinnen einschneiden, und was sie abtragen, setzt sich dort ab, wo der Hang flacher wird. Die großen Täler lässt sie, wie sie sind. **Maßstab** ist, wie weit die Rinnen auseinanderliegen, **Stärke**, wie tief sie einschneiden, **Schutt**, wie viel des Abgetragenen am Fuß der Hänge liegen bleibt; **Hardness** hält Fels glatt, und **Maske** sagt, wo sie wirkt. Ihre Masken **Rinnen** und **Schutt** färben sie.
- **Felssturz** erzeugt nackte Wände über Geröll: Hänge, die steiler als **Wandwinkel** sind, verlieren Fels, mehr in ihren Mulden (Rinnen) als an ihren Rippen; der Fels fällt, solange der Boden steiler als **Talus angle** ist, und sammelt sich dann zu Schuttschürzen und -kegeln, die in diesem Winkel stehen und den Fuß der Wände begraben. **Menge** ist, wie weit die Wände zurückweichen, **Abtrag durch Flüsse**, wie viel von dem, was in einen Bach fällt, fortgetragen wird. Seine Masken **Geröll** und **Fels** färben Kies und Stein.
- **Gletschertäler** macht aus den V-Tälern, die Flüsse einschneiden, die U-Tröge, die Gletscher hinterlassen, und zwar auf einmal statt durch Simulation des Eises (**Gletscher** tut das, langsam): Jedes Tal, das mindestens **Kleinster Gletscher** entwässert, wird um bis zu **Tiefe** Blöcke abgesenkt und um seine Achse verbreitert, sein Boden bis zu **Breite** Blöcke breit und seine Wände mit der **Wandneigung** ansteigend; wo Tröge aufeinandertreffen, gewinnt der tiefste, sodass Sporne abgeschnitten werden, Seitentäler über dem Haupttal hängen und Talböden eben verlaufen, unter dem Meer als Fjorde. **Schneegrenze** beschränkt das Eis auf die hohen Täler.

Verwende sie in dieser Reihenfolge nach Erosion: Gletschertäler, Mikroerosion, Felssturz. Der Verbundknoten **Erodiertes Massiv** verkettet sie zu einem Massiv, das als Ganzes wirkt: ein Hauptgipfel mit seinen Graten (drei Berge und breites Gratrauschen), eine erste Erosion in großem Maßstab, die ein paar große, gewundene Täler dazwischen schneidet, eine zweite in feinem Maßstab für die Sporne und Seitentäler, dann die drei Knoten. Er wird vollständig bei 2048 × 2048 Blöcken, ein Sample pro Block, in 6,2 s auf einem M4 erzeugt (das beste von drei). Version 3 des Verbundknotens **Alpine Range** fügt sie ebenfalls hinzu, mit Gletscher und Rinnen freigegeben; zuvor erstellte Karten behalten Version 2.

### SatMap {#satmap}

**SatMap** (in der Familie Farbe) färbt den Boden in einem Knoten so, wie Satellitenbilder von Gebirgen es zeigen. Verbinde das Relief mit Höhe und die Ausgänge **Abfluss**, **Wear** und **Ablagerung** eines Erosion-Knotens mit den gleichnamigen Eingängen: Die Farben folgen dann seinen Rinnen und Schwemmfächern. Eine Palette liefert zwei Verläufe über die Höhe, den des Bodens (Erde, Gras, Schnee) und den des Felses, sowie zwei Farben, die des Sediments und die der Rinnen. Hänge, die steiler als **Fels ab** sind, nehmen die Farben des Felses an, vollständig bei **Rock at**, ihr Rand durch **Variation** ausgefranst, sodass sich Gras auf manchen Simsen hält und Fels durch manche Wiesen scheint. Mulden werden zur Rinnenfarbe hin dunkler und Kämme heller (**Cavity**, über **Cavity size**), die Wege des Wassers werden an Hängen dunkler und auf flachem Land nur schwach (**Abfluss**), abgetragener Boden zeigt Fels (**Wear**), Ablagerungen nehmen die Farbe des Sediments an (**Ablagerung**), das **Geröll** eines Felssturz einen helleren, gebrochenen Fels und seine nackten Wände (**Klippen**) die Farben des Felses. **Detail** verdunkelt und erhellt die feinsten Rillen und Rippen, einen oder zwei Blöcke breit; **Tones** gibt dem Fels Schichtbänke und eine feine Körnung und den Farben wärmere und kühlere Flecken. Gespeist von Mikroerosion und Felssturz, deren Masken in der vollen Auflösung der Simulation entstehen, folgen die Farben jeder Rinne.
**Auto** verteilt die Palette vom niedrigsten bis zum höchsten Boden des Reliefs; schalte es aus, um **Niedrig** und **Hoch** in Blöcken anzugeben. **Shift** verschiebt jede Farbe die Hänge hinauf oder hinab: Schnee tiefer, Gras höher.

Die Paletten sind Alpin (grüne Täler, olivfarbene und braune Wiesen, grauer Fels, Schnee), Olive ridge (olivfarbenes Gras auf sanften Hängen, grauer Fels auf steilen), Ochre (trockener ockerfarbener Boden, dunkelbrauner Fels), Wüste, Tafelberge (Bänder aus rotem, orangem und cremefarbenem Fels), Hochland, Tundra, Vulkanisch, Stein und Tropisch. **Eigene** verwendet die Verläufe **Boden** und **Fels** und die Farben **Sediment** und **Gully** unter Erweitert, um eine eigene Palette zu erstellen.

Speise den Eingang **Albedo** des Map Output mit seinem Ausgang Farbe: Die Generator-Ansicht zeigt sie beleuchtet, und Anwenden malt jede Spalte mit dem Block, der ihrer Farbe am nächsten ist (aus der Palette **Albedo blocks** des Map Output), wenn Gelände leer gelassen ist. Sein Ausgang **Fels** ist eine Maske dafür, wo die Farben des Felses erscheinen, um stattdessen Stein oder Kies über **Terrain layers** zu legen. Das Färben einer Karte von 2048 × 2048 Blöcken dauert etwa 140 ms.

Wenn die Auflösung der Generator-Ansicht feiner ist als die Simulationsauflösung des Graphen, laufen seine Simulationen in der Auflösung der Ansicht (bis zur Größe des Geländes): Eine mit halb so vielen Samples berechnete und dann gestreckte Erosion würde das Relief verwischen, das sie zeigt.

### Canyonland {#canyon-lands}

Der Verbundknoten **Canyonland** schneidet Canyons so, wie Wasser sie schneidet, dort, wo der Knoten Canyon einen zeichnet: Ein Plateau, das sanft dorthin abfällt, wo seine Flüsse es verlassen, erhält einen schwachen Lauf (der Knoten Canyon, wenige Blöcke tief, entlang der gezeichneten Linie **Verlauf** oder als Netz mit dem **Abstand** dazwischen), dann schneidet Erosion mit starkem Downcutting die Schluchten und ihre Seitencanyons, Mikroerosion texturiert die Tafeln, Thermische Erosion mit **Schichten** lässt harte Schichten als Klippen über Terrassen der weichen stehen, und Felssturz häuft Geröll am Fuß der Klippen an. Seine Ausgänge liefern die Canyons, den Schutt, das Geröll und den nackten Fels als Masken. Eine Karte von 2048 × 2048 Blöcken entsteht in etwa 5 s. Auf der Relief-Bench liegt er bei 0,32 vom Grand Canyon entfernt (Entwässerung 0,03, Grate 0,03), wo der Knoten Canyon allein bei 1,39 liegt.

### Die Relief-Bench {#the-relief-bench}

`tools/relief_bench.sh fetch` lädt einmalig fünf echte Landschaftsformen herunter (Copernicus-GLO-30-Höhenkacheln, 168 MB, außerhalb des Repositorys: die Berner Alpen, der Monte Perdido, der Grand Canyon, das Appalachen-Plateau und der Pico auf den Azoren); `tools/relief_bench.sh run` misst jede davon an den Knoten von Massif auf einem gleich breiten Gelände (16,4 km), ihre Höhen auf denselben Bereich gebracht: die Verteilung der Neigungen, die hypsometrische Kurve, die Entwässerungs- und Gratdichte und die Krümmung der Talböden, mit einer Abweichung von 0 (gleich) bis 1 (weit entfernt) für jede, sowie eine Tafel mit Schummerungen nebeneinander (`relief-bench.md`, `relief-bench.png`). Die Messungen liegen in `massif_terrain::bench`, sodass die Arbeit an Erosion und Formen nach Zahlen beurteilt wird.

### Untergrund {#underground}

Ein Knoten **Cave layer** ist eine der Höhlenschichten der Karte, vom Graphen erzeugt (Kammern, Tunnel, Nudeln und Schluchten mit ihren Dichten, Größen und Höhen, die Decke, die Eingänge an der Oberfläche, abgedichtete Grundwasserleiter und der Lavaboden), und seine Maske sagt, wohin seine Höhlen kommen; ein Knoten **Cave biome** malt üppige Höhlen, Tropfsteinhöhlen oder die Tiefe Finsternis zwischen zwei Höhen, wo eine Maske es vorgibt. **Merge cave layers** nimmt die stärkere von zweien oder stapelt mit **Both** Höhlenbiome in ihren eigenen Höhen in denselben Spalten. Der Verbundknoten **Cave System** fügt sie über einem Relief zusammen: die Höhlen des Spiels, üppige Höhlen unter feuchtem Boden, die Tiefe Finsternis weit unter den Bergen, Tropfsteinhöhlen dazwischen, mit seinen Dichten, Tiefen, Wasser und Lava und Biomen als Einstellungen; öffne ihn, um seine Regeln zu ändern. Sie gehen an die Eingänge **Höhlen** und **Cave biomes** des Map Output: Anwenden fügt die eigene Höhlenschicht des Graphen hinzu oder aktualisiert sie (als die des Graphen markiert, entfernt, wenn ihr Knoten entfernt wird), lässt die von Hand gemalten Schichten dort, wo der Graph keine Höhlen setzt, und die Höhlen werden beim Export geschnitten, abgedichtet und dekoriert wie gemalte. **Volumes** sind für das, was Höhlenschichten nicht können: eine **Tube** entlang einer gezeichneten Linie oder der Splines eines Flusses oder einer Straße, eine **Sphere** (eine Halle oder eine an jedem Punkt, den der Knoten Verstreuen platziert), eine **Box**, **Cave noise** (die Rauschhöhlen des Spiels als Volumen), ein **Noise volume**, kombiniert durch **Combine volumes** (Vereinigung, Differenz, Schnitt, mit weicher Naht), aufgeraut durch **Shape volume** und durch **Limit volume** auf ein Höhenband, eine Maske oder auf unter dem Boden beschränkt. **Volume carve** des Map Output schneidet sein Volumen aus dem Boden, **Volume add** füllt sein Volumen mit Fels: Anwenden schreibt sie in die geformten Blöcke der Karte, nur dorthin, wo das Volumen reicht.

### Beispiele {#examples}

Fünf Graphen als Ausgangspunkt: eine Alpenkette mit einem Gletschertal, Kreideklippen über Buchten, Wüstentafelberge über Dünen, ein vulkanischer Archipel, ein Canyon in einer Hochebene.

### Graphen früherer Versionen {#graphs-of-earlier-versions}

Eine Karte, die mit dem klassischen Graphen erstellt wurde, dem Generator von Massif vor dem Geländegenerator, öffnet sich mit diesem Graphen umgewandelt: Jeder Knoten wird zu dem Knoten (oder den wenigen Knoten), der dasselbe tut, mit seinen Einstellungen, Verbindungen, seiner Position und seinem Seed, und der Map Output übernimmt, was seine Ausgaben übernommen haben. Wofür der Geländegenerator keinen eigenen Knoten hat (schwebende Inseln, Überhänge, tektonische Platten, die klassische Erosion, Flüsse, Seen, das Meer, Auto-Farbe), wird zu einem als 1.2 markierten Knoten, der den alten Code ausführt und daher dasselbe Gelände erzeugt. Knoten reiner Arithmetik (Konstante, Stufen, Begrenzen, Kombinieren, Überblenden, Normalisieren und ähnliche) erzeugen ebenfalls dieselben Höhen. Die Rauschfunktionen sind die eigenen des Geländegenerators, daher behalten die auf Rauschen aufbauenden Knoten (Rauschen, Zellen, Berg, Gebirge, Vulkan, Krater, Dünen, Canyon, Tafelberge, Insel, Verzerren, Gradient colours und ähnliche) ihre Form, Größe und Einstellungen, aber nicht ihre genauen Muster: Eine umgewandelte Gebirgskette von 71 bis 144 Blöcken steigt von 72 auf 161 Blöcke, ihre mittlere Höhe innerhalb von zwei Blöcken.

Eine Karte, die einen eigenen Graphen des Geländegenerators hat, behält ihn als steuernden Graphen der Karte: Die umgewandelten Knoten werden unverbunden darunter hinzugefügt, in einem Rahmen mit dem Titel **From the classic graph**, mit einem eigenen Map Output, der nicht der aktive ist. Verbinde sie mit dem Graphen oder mache ihren Map Output zum aktiven, um sie zu verwenden. Sobald die Karte geöffnet ist, sagt ein Hinweis, wie viele Knoten umgewandelt wurden und welche nur ähnlich statt gleich sind. Gespeichert behält die Karte nur den Graphen des Geländegenerators; ältere Dateien lassen sich weiterhin öffnen.

### Für Modelle und Skripte {#for-models-and-scripts}

Ein Graph ist ein lesbares JSON-Dokument (benannte Knoten, Eingänge, die nennen, was sie speist). [terrain-graph.schema.json](terrain-graph.schema.json) ist sein JSON-Schema und [terrain-nodes.md](terrain-nodes.md) sein Katalog, beide aus dem Generator selbst geschrieben. Von der Kommandozeile aus: `massif-cli terrain validate` benennt jeden Fehler mit seinem Pfad und dem vermutlich gemeinten Namen; `terrain patch` wendet Änderungen schrittweise an (add, set, link, unlink, remove, rename) oder einen JSON Patch; `terrain render` zeichnet einen Graphen; `terrain migrate` gibt den Graphen einer Welt migriert aus; `terrain build` baut einen Graphen in eine Welt ein.

## Der Generatorgraph {#the-generator-graph}

- **Einen Knoten hinzufügen**: Rechtsklicke in den Graphen, drücke **Shift A** (oder Tab außerhalb eines Verbundknotens) oder verwende das **+** oben rechts im Graphen, und tippe ein paar Buchstaben seines Namens: den Anfang eines Wortes (`therm` findet Thermische Erosion) oder seine Buchstaben in Reihenfolge (`mtnrange` findet Gebirge, englisch Mountain range). Die Pfeiltasten wählen, Enter fügt hinzu. Ein Knoten lässt sich auch aus der Bibliothek anklicken oder herausziehen.
- **Auswählen**: Klicke einen Knoten an (Shift oder ⌘ fügt zur Auswahl hinzu) oder ziehe auf dem leeren Graphen ein Rechteck um Knoten. Ziehe einen Knoten, um ihn mit dem Rest der Auswahl zu verschieben; lässt du los, rastet er am Raster ein (der Magnet oben rechts im Graphen platziert Knoten stattdessen frei).
- **Ansehen**: Zeige einen Knoten im Betrachter: Drücke **V** oder doppelklicke ihn (ein Verbundknoten öffnet sich stattdessen). Das Auge auf einem Knoten zeigt, dass er der angesehene ist. Ist keiner angesehen, zeigt der Betrachter den aktiven Map Output.
- **Benennen**: Der **Name** in den Einstellungen eines Knotens gibt ihm einen angezeigten Namen. Seine ID, über die Verbindungen und Skripte ihn ansprechen, ändert sich nie.
- **Umgehen** (**M**, wie Blenders Mute, oder über sein Menü): Der Knoten wird ausgelassen, und was er speist, erhält stattdessen seinen ersten Eingang. Er wird abgeblendet und durchgestrichen dargestellt, sein Vorschaubild ist das dessen, was durchgereicht wird.
- **Einklappen**: Klappe einen Knoten mit dem Winkelpfeil links oder mit **H** auf seinen Titel zusammen.
- **Kopieren und Einfügen** (⌘C, ⌘V): Knoten gehen als JSON über die Zwischenablage, mit den Verbindungen zwischen ihnen, ihren Rahmen und den Verbundknoten, aus denen sie bestehen, sodass sie sich auch in eine andere Welt einfügen lassen. **⌘D** dupliziert daneben; **Shift D** dupliziert und verschiebt die Kopien mit dem Zeiger.
- **Entfernen und neu verbinden** (⌘X, wie Blenders Ctrl X, oder das Menü eines Knotens): Die ausgewählten Knoten verschwinden, und was sie gespeist haben, wird mit dem verbunden, was sie gespeist hat, über ihren ersten verbundenen Eingang, sofern passt, was er trägt.
- **Anordnen**: Die Raster-Schaltfläche ordnet die ausgewählten Knoten (oder alle) in Spalten an, von ihren Quellen bis zu ihrer Ausgabe; das Menü eines Knotens richtet außerdem die linken Kanten oder Oberkanten der ausgewählten Knoten aus und verteilt sie gleichmäßig.
- **Zoomen und Verschieben**: Ein Mausrad oder eine Zwei-Finger-Geste zoomt um den Zeiger, von so weit draußen, dass ein großer Graph ganz zu sehen ist, bis so nah, dass jedes Wort eines Knotens lesbar ist; **⌘+** und **⌘−** zoomen ebenfalls, **⌘0** zurück auf volle Größe. Zwei Finger auf einem Trackpad verschieben die Ansicht, wie Ziehen mit der mittleren Maustaste (oder mit gedrückter Leertaste). **F**, die Schaltfläche zum Einpassen oder ein Doppelklick auf den leeren Hintergrund zeigt den ganzen Graphen.
- **Minimap**: unten links, wenn ein Teil des Graphen außerhalb der Ansicht liegt, der sichtbare Teil umrandet. Klicke hinein, um dorthin zu springen, ziehe den Umriss, um die Ansicht zu verschieben; das Mausrad darüber zoomt weiterhin den Graphen.
- **Rückgängig** und **Wiederholen** (⌘Z, ⌘⇧Z) nehmen die Änderungen am Graphen zurück, solange der Zeiger über dem Bereich ist, auch innerhalb von Verbundknoten; ein Ziehen oder ein verschobener Schieberegler ist ein Schritt.

Jede Änderung an dem, was der Graph erzeugt, geht über die eigenen Bearbeitungsschritte des Graphen (add, set, link, rename, bypass, frame, group, expose…), dieselben, die ein Skript oder ein Modell verwendet: siehe [Für Modelle und Skripte](#for-models-and-scripts).

Jeder Knoten zeigt sein Ergebnis als Vorschaubild, so beleuchtet wie im Betrachter, mit dem Bereich seiner Werte (in Blöcken bei einer Höhe, von 0 bis 1 bei einer Maske), wenn in den Graphen hineingezoomt ist.

![Die Knotensuche des Generator-Graphs nach Eingabe von therm](images/generator-add-node.png)

### Verbundknoten {#composites}

Ein Verbundknoten ist ein Knoten, der einen eigenen Graphen enthält, mit Eingängen, Ausgängen und Einstellungen, die er freigibt. Massif liefert **Alpine Range** (eine Kette entlang eines gezeichneten Kamms, deren Flüsse Täler in jede Flanke schneiden, Schnee oberhalb einer Grenze), **Erodiertes Massiv** (ein abgetragenes Massiv aus Kämmen, Trögen, Rinnen und Geröll), **Canyonland** (ein Plateau, von seinen Flüssen in gestufte Canyons zerschnitten), **Cave System** und **Village Generator** mit; beliebige Knoten lassen sich zu einem eigenen Verbundknoten der Welt machen.

- **Einen Verbundknoten erstellen**: Wähle Knoten aus und drücke **⌘G** (oder die Verbundknoten-Schaltfläche). Sie wandern in einen neuen Verbundknoten, der als ein Knoten an ihre Stelle tritt; die Verbindungen, die zu ihnen hineinführten, werden seine Eingänge, die aus ihnen herausführten, seine Ausgänge. **⌘⇧G** (oder **Gruppierung aufheben**) holt die Knoten eines Verbundknotens wieder heraus.
- **Einen Verbundknoten öffnen**: Doppelklicke ihn, klicke auf den Stapel oben rechts oder auf **Öffnen** in seinen Einstellungen. Der Graph zeigt, was er enthält, eine Brotkrumenleiste oben (`Graph › Alpine Range`) führt zurück, wie **Esc**. Seine Eingänge und Ausgänge sind zwei Spalten an den Rändern des Graphen: Verbinde von der Spalte der Eingänge aus und in die Spalte der Ausgänge hinein, um festzulegen, was jeder Ausgang liefert.
- **Die Verbundknoten von Massif** öffnen sich schreibgeschützt. **Kopie bearbeiten** erstellt eine eigene Kopie der Welt unter neuem Namen, die der Knoten dann ist; seine Einstellungen bleiben erhalten.
- **Eine Einstellung freigeben**: In einem Verbundknoten der Welt zeigt das **⤴** neben der Einstellung eines Knotens sie am Verbundknoten an, unter einer Beschriftung, in einer Gruppe, mit ihrem Bereich, auf Wunsch als erweitert eingeklappt. Jeder Knoten dieses Verbundknotens zeigt sie dann in seinen Einstellungen wie eine eigene.
- Ist darin nichts ausgewählt, zeigen die Einstellungen den Verbundknoten selbst: seinen Namen, seine Gruppe in der Bibliothek, seine Eingänge und Ausgänge (zum Hinzufügen oder Entfernen) und seine freigegebenen Einstellungen.

Verbundknoten sind in der Bibliothek unter **Verbundknoten** aufgeführt und werden von der Suche wie jeder Knoten gefunden. Sie werden mit der Welt gespeichert.

![Der geöffnete Verbundknoten Alpine Range: die Brotkrumenleiste Graph › Alpine Range, seine Ausgänge als Spalte](images/generator-composite.png)

### Rahmen {#frames}

Rahmen fassen Knoten unter einem Titel, einer Farbe und einer Notiz zusammen; Rahmen können in Rahmen liegen. Wähle Knoten aus und drücke **⌘J** (oder die Rahmen-Schaltfläche), um sie zu umrahmen, innerhalb des Rahmens, in dem sie alle liegen. Wie in Blender **schrumpft** ein Rahmen auf seine Knoten: Er folgt ihnen, wenn sie sich bewegen, und wächst oder schrumpft, wenn Knoten hinzukommen oder ihn verlassen. Ziehe einen Rahmen an seinem Titel oder an einer beliebigen leeren Stelle darin, um ihn mit allem, was er enthält, zu verschieben (halte Shift oder ⌘, um stattdessen innerhalb eines Rahmens ein Auswahlrechteck aufzuziehen); ein in einen Rahmen abgelegter Knoten tritt ihm bei, herausgezogen verlässt er ihn; ein in einen anderen abgelegter Rahmen liegt dann in diesem. Ziehe an seinen Kanten oder Ecken, um seine Größe zu ändern: Sein **Anpassen** schaltet sich aus, und er behält die gegebene Größe (nie kleiner als seine Knoten), bis Anpassen wieder eingeschaltet wird, in seinen Einstellungen oder seinem Rechtsklickmenü. Der Winkelpfeil klappt einen Rahmen auf seine Titelleiste zusammen, seine Verbindungen enden dann an ihr. Klicke auf seinen Titel, um seine Einstellungen zu zeigen (Titel, Farbe, Notiz, eingeklappt, Anpassen); doppelklicke, um ihn umzubenennen; rechtsklicke ihn für seine Farbe, Anpassen oder um ihn zu entfernen (die Knoten bleiben).

### Anschlüsse und Verbindungen {#sockets-and-wires}

Was ein Anschluss trägt, zeigt seine Farbe und Form:

| Anschluss | Trägt | Farbe |
|---|---|---|
| ● | eine Höhe, in Blöcken | Schiefergrau |
| ● | eine Maske, von 0 bis 1 | Bernstein |
| ● | eine Farbe | Rosa |
| ● | einen Vektor (Wind, die Fließrichtung des Wassers) | Indigo |
| ■ | ein Terrain (das Blockmaterial), eines pro Spalte | Grün |
| ■ | ein Biom des Spiels, eines pro Spalte | Blaugrün |
| ■ | eine gemalte Schicht (ihre Nummer und Stärke) | Oliv |
| ▶ | Punkte (wo Dinge stehen) | Cyan |
| ▶ | Linien (Straßen, Flüsse, Mauern) | Orange |
| ▶ | Grundflächen (der Boden, den Dinge einnehmen) | Hellbraun |
| ▶ | Instanzen (was dort steht) | Himmelblau |
| ⬢ | ein Volumen (Höhlen, Bögen, Überhänge) | Violett |
| ◆ | eine von einem Feld gesteuerte Einstellung (siehe [Einstellungen](#node-settings)) | Bernstein |

Kreise tragen Werte, die sich stetig ändern, Quadrate Kategorien, Dreiecke vollständig erzeugte Geometrie, Sechsecke Volumen, Rauten Einstellungen, die über die Karte variieren. Ein gefüllter Anschluss ist verbunden; ein leerer Ring ist ein leer gelassener Eingang, der den Standardwert nimmt, den sein Knoten angibt.

Ziehe von einem Ausgang zu einem Eingang, um sie zu verbinden; lass auf einer leeren Stelle des Graphen los, um einen Knoten hinzuzufügen, der aufnimmt, was die Verbindung trägt, gleich verbunden. Ziehe von einem verbundenen Eingang, um seine Verbindung woandershin zu legen. Eine Verbindung zwischen zwei verschiedenen Typen (eine Höhe in eine Farbe, eine Farbe in eine Maske) wird unterwegs umgewandelt, und ein Punkt auf der Verbindung zeigt das an; Kategorien werden auf einer Verbindung nie aus Zahlen gemacht: Das legt ein Knoten fest. Ein Eingang, der nicht aufnehmen kann, was die Verbindung trägt, wird darunter rot und sagt, warum und welcher Knoten dazwischengehört (Punkte in eine Maske: **Points to mask**). Rechtsklicke (oder Alt-klicke) eine Verbindung, um sie zu trennen; doppelklicke sie, um einen Umleitungspunkt hinzuzufügen, der sich ziehen lässt und den ein Rechtsklick entfernt.

## Der Map Output {#the-map-output}

Ein Graph endet in einem **Map Output**, so wie ein Blender-Material in seinem Material Output endet: ein Knoten mit einem Eingang für alles, was die Karte aufnehmen kann, in einklappbaren Gruppen (Boden und Oberfläche offen, sowie jede Gruppe mit einem verbundenen Eingang):

Während eine Verbindung in seiner Nähe gezogen wird, öffnen sich die eingeklappten Gruppen des Map Output, die einen Eingang für das enthalten, was die Verbindung trägt, von selbst (eine Schicht öffnet Untergrund, für die Höhlen), und klappen wieder zu, wenn die Verbindung woandershin geht; die Eingänge, die sie aufnehmen, leuchten, auf jedem Knoten. Eingeklappt zeigt eine Gruppe, wie viele Eingänge sie enthält und wie viele verbunden sind. Ein Graph ohne Map Output sagt das oben auf der Arbeitsfläche, mit einer Schaltfläche, die einen hinzufügt, dessen Höhe vom am weitesten rechts liegenden Knoten gespeist wird, der Höhen erzeugt; Auf die Karte anwenden sagt es ebenfalls.

- **Boden**: Höhe, Wasser.
- **Oberfläche**: Albedo (die Farbe des Bodens), Gelände, Biom.
- **Klima**: Temperatur, Feuchte. **Leben**: Vegetation. **Untergrund**: Höhlen.
- **Fels über der Leere**: die Ober- und Unterseite von Felsebenen über dem Boden (schwebende Inseln, Bögen).
- **Masken**: Abfluss, Wear, Ablagerung, Schnee und eigene Masken: **+ Maske** fügt eine hinzu (doppelklicke ihren Namen auf dem Knoten, um sie umzubenennen), die unter ihrem Namen in die Karte geschrieben wird.

Jeder Eingang ist optional. Ein verbundener zeigt ein kleines Bild dessen, was ankommt, und woher; ein leerer zeigt in Grau, was an seiner Stelle steht („the map's ground as it is“, „keine“). Ein Graph kann mehrere Map Outputs enthalten, um Varianten zu vergleichen: Der als **Aktiv** markierte ist der, den die Karte übernimmt; klicke auf einem anderen auf **Inaktiv** (oder verwende sein Menü), um ihn zum aktiven zu machen.

## Knoteneinstellungen {#node-settings}

Die Einstellungen des ausgewählten Knotens entstehen aus der eigenen Beschreibung des Knotens, in Gruppen: seine Haupteinstellungen, **Form**, **Detail** und auf Wunsch **Erweitert**. Jede Einstellung hat ihren Editor: einen Schieberegler mit Einheit für eine Zahl (der Regler deckt den üblichen Bereich ab; ein Wert darüber hinaus lässt sich eintippen), einen Schalter, eine Auswahl, eine Farbe, einen Seed mit einem Würfel für einen anderen, eine Datei, Punkte und Linien (im Betrachter platziert oder in einer Tabelle eingetippt), eine Kurve von 0 bis 1 (ziehe ihre Punkte, doppelklicke, um einen hinzuzufügen, rechtsklicke, um einen zu entfernen) und einen Verlauf (ziehe seine Stopps, klicke einen an, um ihn einzufärben, doppelklicke auf den Balken, um einen hinzuzufügen). Ein Punkt neben einer vom Standard abweichenden Einstellung setzt sie zurück. Der Fuß des Panels sagt, was die Einstellung unter dem Zeiger bewirkt.

**◇ – von einem Feld gesteuerte Einstellungen.** Eine mit ◇ markierte Zahl kann über die Karte variieren: Klicke auf das ◇, und der Knoten erhält dafür einen Rauten-Anschluss; verbinde dort eine Maske, und die Einstellung nimmt an jeder Stelle den Wert der Maske an dieser Stelle an (ein Berg, der im Norden höher ist, eine Erosion, die auf weichem Fels stärker ist).

Ohne ausgewählten Knoten zeigt das Panel die Einstellungen des ganzen Graphen: die Größe des Geländes, seinen Seed, den Meeresspiegel und die Auflösung, in der Simulationen in den Vorschauen laufen.

![Knoteneigenschaften eines Gebirge-Knotens, dessen Höhe von einer Maske gesteuert wird, die mit seinem Rauten-Anschluss verbunden ist](images/generator-node-settings.png)

## Die Generator-Ansicht {#the-generator-viewer}

Die Generator-Ansicht zeigt den angesehenen Knoten oder den aktiven Map Output, beleuchtet wie ein Render: eine Sonne aus Nordwesten, weiche Schatten, Himmelslicht in den Mulden. **2D** zeigt ihn von oben; **3D** aus einer Kamera, die um ihn kreist. **Ton** zeigt nur die Form, in neutralem Grau, wie Gaea es tut; **Farben** zeigt die Farben des Bodens (das ankommende Albedo oder Tönungen nach Höhe, wenn keines da ist). Eine Maske erscheint in Bernstein über dem Relief, aus dem sie stammt; eine Farbe, ein Terrain oder ein Biom als seine Farben auf diesem Relief. Ein Bild kommt erst grob, dann scharf.

- 2D: Ziehe zum Verschieben, scrolle zum Zoomen um den Zeiger, doppelklicke, um wieder das ganze Gelände zu sehen.
- 3D: Ziehe, um um das Gelände zu kreisen, scrolle, um näher heranzukommen; Drehen behält den Abstand der Kamera bei, nur das Mausrad ändert ihn.
- **Shift + Ziehen** dreht die Sonne, in beiden.
- Oben rechts im Bild sind die am häufigsten geänderten Einstellungen griffbereit: **Relief** (wie stark es überhöht wird), **Maske** (die Deckkraft einer Maske über ihrem Relief), die **Auflösung** und in 2D die Höhenlinien.
- Von wo der Betrachter schaut, in 2D und in 3D, wird in der Karte gespeichert: Er öffnet sich dort, wo er beim Speichern der Karte war.
- **Ansichtsoptionen**, die Schieberegler neben 2D/3D und Ton/Farben: Sie ändern nur, was der Betrachter zeigt, nie die Karte. Wie stark das Relief überhöht wird, Höhenlinien, die Deckkraft der Maske, die Höhe der Sonne, der **Hintergrund** der 3D-Ansicht (standardmäßig schlichtes **Dunkel**, wie in Gaea, oder **Himmel**), die **Auflösung** (Auto: so viele Samples, wie das Bild braucht, höchstens 1024 pro Seite; oder 1K, 2K, 4K oder 8K, die letzten beiden speicherhungrig und langsam, wie die Optionen sagen).
- Ob die Vorschaubilder der Knoten in Ton oder in Farben sind, ist die Graph-Einstellung **Node thumbnails**, in den Knoteneigenschaften ohne ausgewählten Knoten.
- Die Punkte oder die Linie des ausgewählten Knotens (das Rückgrat einer Kette, Gipfel) erscheinen über dem 2D-Bild: Ziehe sie, doppelklicke, um einen hinzuzufügen, rechtsklicke, um einen zu entfernen.
- Was mit der Karte geschieht, steht abgesetzt rechts nach einem Strich: **Live** zeigt das Ergebnis des Graphen auf der Karte der Welt-Seite, während er bearbeitet wird, ohne es zu schreiben; **Auf die Karte anwenden** schreibt es, in einem Schritt, der sich rückgängig machen lässt (siehe [Anwenden](#live-and-apply)); der Pfeil daneben enthält die anderen Arten, das Gelände zu schreiben.

Der Betrachter öffnet sich in **3D**, unter dem Himmel. Eine aus einer Vorlage erstellte Karte oder ein Beispiel des Startbildschirms wird so gezeigt, wie seine Vorlage am besten aussieht: mit ihrer Sonne, ihren Wolken, ihrem Dunst und ihrem Meer. Ist der Map Output angesehen, zeigt die 3D-Ansicht das ganze Ergebnis der Karte: ihr Relief und ihre Farben, das Wasser ihrer Flüsse und Seen (der Eingang Water) und ihre Felsebenen über dem Boden (schwebende Inseln, Überhänge), so wie die Karte sie haben wird. Der Pfeil neben **Auf die Karte anwenden** enthält **Boden der Karte behalten**, das, was der Graph gräbt und aufschüttet, in eigene Ebenen schreibt, während der Boden der Karte bleibt, wie er war (sie lassen sich im Panel Stufen ausblenden oder löschen), und **Höhenkarte: Speichern…**, das das Gelände mit einem Block pro Sample als 16-Bit-PNG-Höhenkarte speichert, Schwarz das niedrigste Y der Welt und Weiß ihr höchstes, ohne es in die Karte zu schreiben.

In **3D** zeichnet der Betrachter die Ausgabe des Generators unter einem Himmel mit weichem Licht, Wolken, dem Meer auf Meereshöhe der Welt und den Seiten des Geländes, mit einer Kamera, die du frei drehst, verschiebst und zoomst. Seine Leiste am unteren Rand öffnet die Render-Einstellungen (Sonne, Wolken, Dunst, Belichtung), schaltet Wolken und Meer ein und aus, passt das Relief ins Bild ein und speichert die Ansicht als Bild. Der Hintergrund **Dunkel** zeigt statt des Himmels einen schlichten dunklen Hintergrund.

![Die Generator-Ansicht in 3D, seine Leiste am unteren Rand](images/generator-viewer.png)

## Live und Anwenden {#live-and-apply}

Mit eingeschaltetem Live zeigt die Karte der Welt-Seite den Graphen, während er bearbeitet wird, ohne ihn zu schreiben: zuerst den sichtbaren Bereich, nach wenigen Millisekunden scharf auf der Grafikkarte, den Rest der Karte dahinter; Simulationen laufen zuerst schnell und genau, sobald der Graph ruht. **Anwenden** schreibt ihn in die Karte, in einem rückgängig machbaren Schritt, wie Convert es tut.

**Auf die Karte anwenden** schreibt alles, was der aktive Map Output trägt, in die Karte, als ein Schritt, den ⌘Z vollständig zurücknimmt:

- den Boden (Höhen, Wasser, Terrains, Farben als Blöcke, Felsebenen, Biome des Klimas), Fenster für Fenster zu 1024 Blöcken erzeugt, sodass eine große Karte geschrieben wird, ohne sie je ganz im Speicher zu halten;
- was unter die Erde kommt: die Höhlenschichten seiner Cave-Layer-Knoten (als die des Graphen markiert, beim nächsten Anwenden aktualisiert, nie mit von Hand gemalten vermischt), die Höhlenbiome und die Volumen, die aus dem Boden geschnitten oder ihm hinzugefügt werden;
- seine Dörfer: die Strukturen und Straßen des Map Output, so auf den Boden gelegt, wie er geschrieben wurde. Die Dörfer, die ein früheres Anwenden angelegt hat, werden ersetzt; von Hand platzierte Strukturen bleiben.

Ein Dialog zeigt den Fortschritt (das Gelände Fenster für Fenster, dann die Höhlen, dann die Dörfer); **Abbrechen** hält ihn an und lässt die Karte, wie sie war. Eine Karte von 2048 Blöcken Seitenlänge mit einem Berg und seiner Erosion ist in etwa einer Sekunde geschrieben.

Vorschaubilder und der Betrachter zeigen jede Art von Ausgabe: Punkte, Linien, Grundflächen und Instanzen über dem Relief gezeichnet, auf dem sie stehen, und ein Volumen als sein Schnitt etwas unter dem Meeresspiegel, über das Relief gelegt.

> 📷 **Screenshot:** die Karte der Welt-Seite mit eingeschaltetem **Live**, das Ergebnis des Graphen vor dem Anwenden über die Karte gezeichnet, und der Fortschrittsdialog des Anwendens.

## MassifScript {#massifscript}

Ein Graph lässt sich als Text schreiben und Text zu einem Graphen machen: Die Schaltfläche **script** oben rechts im Generator-Graph (eine Seite mit `<>`) zeigt den Bereich **Skript**. **Anwenden** baut den Graphen aus dem Skript (ein Schritt zum Rückgängigmachen), **From graph** schreibt den geöffneten Graphen als Skript, und **Copy for AI** kopiert eine Anleitung, die du in einen beliebigen KI-Chat einfügen kannst (ChatGPT, Claude, Mistral…): die Sprache, jeden Knoten, Beispiele und den gerade geöffneten Graphen. Füge das Skript, das er antwortet, in den Bereich ein und klicke auf Anwenden. Siehe [MassifScript](massifscript.md) und [seine Referenz](massifscript-reference.md). Ein MCP-Server, über den ein KI-Assistent direkt in Massif am Graphen arbeiten könnte, ist geplant, aber noch nicht ausgeliefert.

![Der Bereich Skript neben dem Generator-Graph, die Schaltfläche Copy for AI unter seinen Befehlen](images/generator-script.png)

## Tasten des Generators {#generator-keys}

Die Tasten sind die des Node-Editors von Blender: Ctrl wirkt auf einem Mac wie ⌘. Sie wirken, solange der Zeiger über dem Graphen ist und in kein Textfeld getippt wird (das des Bereichs Skript eingeschlossen).

| Taste | Über dem Graphen |
|---|---|
| Shift A, Rechtsklick | einen Knoten am Zeiger hinzufügen |
| Tab | den ausgewählten Verbundknoten öffnen oder den geöffneten verlassen (auf oberster Ebene, ohne Auswahl: einen Knoten hinzufügen) |
| Doppelklick | einen Verbundknoten öffnen, einen anderen Knoten ansehen |
| Esc | Auswahl aufheben; ist nichts ausgewählt, den geöffneten Verbundknoten verlassen |
| V | den Knoten ansehen |
| ⌘A | alle Knoten auswählen |
| Alt A, ⌘⇧A, Esc | Auswahl aufheben |
| ⌘I | Auswahl umkehren |
| B | Auswahlrechteck: ab dem nächsten Drücken ein Rechteck ziehen, auch über Knoten |
| L, Shift L | die Knoten hinzufügen, die die Auswahl speisen, oder die, die sie speist |
| G | die Auswahl mit dem Zeiger verschieben: Ein Klick setzt sie ab, Esc oder ein Rechtsklick setzt sie zurück |
| Shift D | duplizieren und die Kopien mit dem Zeiger verschieben |
| ⌘D | daneben duplizieren |
| ⌘C, ⌘V | kopieren, am Zeiger einfügen |
| X, Delete, Backspace | die ausgewählten Knoten entfernen (ist ein Rahmen ausgewählt: den Rahmen, seine Knoten bleiben) |
| ⌘X | entfernen und neu verbinden |
| M | die ausgewählten Knoten umgehen oder damit aufhören (Blenders Mute) |
| H | die ausgewählten Knoten ein- oder ausklappen |
| ⌘G | aus den ausgewählten Knoten einen Verbundknoten machen |
| ⌘⇧G, ⌘⌥G | den Verbundknoten auflösen |
| ⌘J | die ausgewählten Knoten mit einem Rahmen umgeben |
| F, Home, Doppelklick auf den Hintergrund | den ganzen Graphen zeigen |
| . (Ziffernblock .) | die ausgewählten Knoten zeigen |
| Mausrad, Zwei-Finger-Zoom, + − 0 | zoomen (0: volle Größe); ⌘+ ⌘− ⌘0 skalieren die ganze Oberfläche |
| ⌘Z, ⌘⇧Z | rückgängig, wiederholen |
