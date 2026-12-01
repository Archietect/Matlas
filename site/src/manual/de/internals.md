<!-- source: 8fa0ee2a84d821729b5558bd6b0d21d680441560 -->
# Wie Massif funktioniert {#how-massif-works}

[← Zurück zur README](../README.md)

Das Weltmodell, modellierte Volumen, das Format `.massif`, der Import aus
WorldPainter, der Export nach Minecraft, die 3D-Ansicht und sehr große Karten.

## Das Weltmodell {#the-world-model}

Jede Ebene einer Dimension ist ein dünn besetztes Raster aus Kacheln von
128 × 128 Säulen. Jede Säule speichert eine Oberkante (in 1/256 eines Blocks),
eine Unterkante für Plattenebenen, ein Gelände, einen Flüssigkeitsstand, ein
Biom, eine Bodendecke und eine Objektebene. Setzt man die Ebenen einer Säule
zusammen, ergibt sich eine kurze Liste fester Abschnitte entlang Y, also eine
Lauflängenkodierung der Säule: Der Exporter macht aus den Abschnitten Blöcke,
die 3D-Ansicht Flächen, und die Karte zeigt den obersten.

Jede Schicht einer Kachel ist einheitlich (keine Speicherzuteilung),
lauflängenkodiert (getrennte Ströme, Nachschlagen in O(log n) ohne
Dekomprimieren) oder dicht, und wird nach Änderungen wieder verdichtet.
Kacheln sind entweder *heiß* (dekodiert und bearbeitbar) oder *kalt* (ein
komprimierter Blob, genau die Bytes, die die Datei speichert); nur kürzlich
berührte Kacheln bleiben dekodiert. Eine Bergkarte von 16.000 × 16.000 wird in
5,6 s erzeugt, belegt 182 MB auf der Festplatte (0,74 Byte pro Säule), und das
Werkzeug, das sie erzeugt und speichert, braucht höchstens 236 MB Speicher.

## Modellierte Volumen {#sculpted-volumes}

Wo du in 3D modellierst, hält die Dimension einen 16³-Chunk aus Dichten
(0–255, fest ab 128), der innerhalb dieses Würfels ersetzt, was die Ebenen
zusammensetzen. Ein neuer Chunk beginnt als genaue Kopie der Zusammensetzung,
mit der gebrochenen Oberflächenhöhe als Dichte der obersten Blöcke – und aus
ihnen zurückgelesen, auf 1/255 eines Blocks genau –, sodass das Modellieren
nichts außerhalb des Pinsels verändert. Chunks werden per Copy-on-Write
geteilt, was das Rückgängigmachen billig macht.
Jeder modellierte Block kann ein eigenes Gelände behalten: Herausgedrückte
Masse (ein herausgezogener Sims, ein Überhang, eine Beule) nimmt das Gelände
der Blöcke an, aus denen sie gedrückt wurde, sodass eine Sandwand einen
Sandsims ergibt, während der Boden darunter sein eigenes behält – nichts wird
vom Boden nach oben gezogen. **Malen** in 3D bemalt auch modellierte Masse neu,
ebenso das Malen des Geländes auf der Karte (Gelände malen, der Pinsel Verlauf,
Auto-Bemalung): Die über den bemalten Säulen modellierte Masse folgt ihnen
wieder, sodass die Farbe darauf sichtbar wird. Masse ohne eigenes Gelände
folgt der Säule: dem Gelände ihrer Oberfläche, wo sie zum Himmel offen ist,
sonst Gestein unter etwas anderem.

## Das Format `.massif` {#the-massif-format}

Little-Endian und für wahlfreien Zugriff gebaut:

```text
header (64 bytes)   magic "MASSIF\x1a\n", format version, oldest reader version,
                    directory offset and CRC32C, file length, header CRC32C
tile frames         one zstd frame per tile, independent of the others
sections            META  world settings, registry and levels (zstd JSON)
                    TIDX  tile index of a level: x, z, offset, length, CRC32C
                    VOXL  sculpted chunks of a dimension (zstd): densities,
                          and the terrain of each block that keeps one
                    THMB  a JPEG picture of the map, for the Finder
directory           32 bytes per section: kind, id, offset, length, CRC32C, flags
```

Jede Kachel und jeder Abschnitt hat eine eigene Prüfsumme. Unbekannte
Abschnittsarten und Kachelschichten werden übersprungen, sodass das Format
wachsen kann, ohne ältere Dateien oder ältere Leser zu brechen. Das Speichern
ist atomar (eine temporäre Datei wird über das Ziel umbenannt).

## Import aus WorldPainter {#worldpainter-import}

Eine `.world`-Datei ist ein gzip-Strom (dessen Header ein JPEG-Vorschaubild
trägt), der einen Java-`ObjectOutputStream` einer `World2` enthält. Massif
liest sie mit einer eigenen Implementierung des Java-Serialisierungsprotokolls
und wandelt die Kacheln parallel um, während sie gelesen werden. Importiert
werden Höhen, Gelände (eigene Gelände werden aus ihren gemischten Materialien
neu aufgebaut), Wasser, gemalte Biome, der Nether und das Ende, Seed, Spawn und
Baugrenzen (Welten, die WorldPainter höher als das Spiel gemacht hat, bis 2032
Blöcke, behalten ihre Höhe). Die Strände (und kahlen Strände) von WorldPainter
kommen so an, wie es sie zeichnet – Gras mit Flecken aus Sand und Kies, große,
und aus Ton, kleine, aus Rauschen mit eigenen Maßstäben – statt überall Sand.
Ebenen (Bäume, Vegetation, Frost, Höhlen…), Lava sowie die Decke, Höhlenboden
und schwebende Dimensionen noch nicht; der Importbericht listet auf, was
ausgelassen wurde.

## Export nach Minecraft {#minecraft-export}

Der Exporter schreibt `region/r.X.Z.mca` und `level.dat` für eine Version des
Spiels. Die Blöcke eines Chunks werden einmal ermittelt und dann so
gespeichert, wie es diese Version tut:

| Versionen | Chunks |
|---|---|
| 1.7.10 – 1.12.2 | Nummerierte Blöcke (eine ID und vier Bits Daten), ein Biom pro Säule, das Himmelslicht berechnet; 256 Blöcke hoch |
| 1.14 – 1.15 | Eine Palette benannter Blockzustände pro Abschnitt, Indizes lückenlos gepackt; Biome nummeriert, ab 1.15 in Zellen von 4 × 4 × 4 |
| 1.16 – 1.17 | Dasselbe, die Indizes überspannen keine zwei Longs mehr |
| 1.18 – 26.3 und neuer | Das heutige Layout: Paletten für Blöcke und für Biome, −64 bis 320 oder die eigene Höhe der Karte |

Blöcke und Biome, die eine Version noch nicht kennt, werden zum nächsten, das
sie hat (Tiefenschiefer ist vor 1.17 Stein, Moos ist Gras, Schlamm ist grobe
Erde…). Bodendecken wachsen oben auf jeder Säule, nach ihren Blöcken und ihrem
Wasser: in der Luft über trockenem Boden, im Wasser für die, die dort wachsen,
nur auf Erdreich für die, die es brauchen, und dort, wo die ganze Pflanze Platz
hat. Danach werden die Objekte, die in den Chunk hineinreichen, aus seiner
Kachel oder den benachbarten, in einer festen Reihenfolge hineingestellt,
sodass dort, wo zwei aufeinandertreffen, auf beiden Seiten einer Chunkgrenze
dasselbe gewinnt.
Versionen, die neuer als die eingebaute Liste sind, werden aus dem Spiel
selbst übernommen, wenn es installiert ist (seine Jar sagt, welche
Datenversion es schreibt). `level.dat` behält die Form von 1.18.2 für jede
spätere Version, die sie beim Öffnen der Welt auf den neuesten Stand bringt;
1.13 fehlt (sie beleuchtet Chunks auf eigene Weise). Regionen werden parallel
gebaut (4.096 Chunks in 0,15 s).
Rund um die Karte erzeugt Minecraft entweder normales Gelände aus dem
Welt-Seed oder nichts. Eine Karte, die höher (oder tiefer) ist als −64 bis 320
des Spiels, bekommt ihre Abschnitte bis zu ihrer Oberkante und ein in
`level.dat` aktiviertes Datenpaket, `massif_build_limits`, das der Oberwelt
diese Höhe gibt (Minecraft erlaubt −2032 bis 2032; das Format des Datenpakets
folgt der Version). Die Tests lesen die Regionen jeder Epoche mit einem
unabhängigen Anvil-Leser zurück und vergleichen die Blöcke mit dem Modell.

## Die 3D-Ansicht {#the-3d-view}

Die meisten Säulen einer Karte sind ein einziger Abschnitt Boden auf dem Grund
der Welt: ein Höhenfeld. Die Ansicht hält diese in GPU-Texturen, Seiten von
1024 × 1024 Säulen, die Höhe und Farben jeder Säule in 4 Bytes enthalten, mit
einer Maximum-Pyramide (die höchste Säule jedes Quadrats von 2 × 2, 4 × 4…).
Ein Raytracer im Fragment-Shader steigt die Pyramide hinab, überspringt die
Luft über dem Boden und hält auf einer Säule an oder auf einem Quadrat, das
kleiner als ein Pixel ist: Die ganze Karte wird Block für Block in jeder
Entfernung gezeichnet, ohne Detailstufen und ohne „Sichtweite“. Die übrigen
Säulen (Überhänge, schwebende Inseln, seitlich offene Höhlen) und das Wasser
werden pro Kachel vernetzt, wobei Flächen gleicher Höhe und Farbe zu
12-Byte-Instanzen zusammengefasst werden; Tracer und Netze teilen sich den
Tiefenpuffer. Kacheln werden nur dort neu gebaut, wo sich die Welt geändert
hat, die nächsten zuerst.

Auf einer bergigen WorldPainter-Welt von 100 MB mit 6.144 × 6.144 Blöcken ist
die ganze Karte in etwa einer Sekunde gebaut und belegt 176 MB GPU-Speicher;
sie zu vernetzen hätte stattdessen rund 58 Millionen Flächen ergeben.

Die Spieleransicht in 3D-Formen zeichnet das Aussehen des Spiels
(`textures.rs`). Jede Fläche und jede verfolgte Säule sagt auch, woraus sie
besteht: ein *Material*, der Blockindex der Registry oder danach ein Eintrag
der Palette eines Objekts; das Farbpaar einer Säule benennt ihren obersten
Block und ihr Erdreich, und das freie oberste Byte einer gepackten Säule hält
die Wassertiefe darüber. Aus der Client-Jar, die das Panel Blöcke liest,
sammelt ein Atlas die Texturen jedes Materials (oben, Seite und unten, die
Achse eines Stamms) in einem 16 × 16-Array mit seinen Detailstufen, und die
Shader tasten ihn nach Richtung und Höhe der Fläche ab (das Gestein unter dem
Erdreich wird unter y 0 zu Tiefenschiefer). Sie beleuchten ihn wie das Spiel –
seine Schattierung pro Fläche in seinem Gamma, die Ecken der weichen
Beleuchtung aus den acht Säulen ringsum, eine Lichtstufe pro Block unter
Wasser – und zeichnen seinen Himmel, die eckige Sonne, Wolken (die
`clouds.png` der Jar, vier Blöcke dick auf y 192, Zelle für Zelle durchquert)
und Nebel. Die Blöcke des Pinsels und der angeschaute Block werden ebenfalls
in den Shadern markiert, Block für Block. Das Aussehen des Spiels kostet etwa
0,4 ms pro Bild bei 1.600 × 1.000 auf einem M4 (2,3 ms → 2,7).

Das eigene Aussehen der Ansichten (die 3D-Ansicht und 3D-Formen, Gelände)
tastet denselben Atlas ab, in seinem eigenen Licht, mit der Eckschattierung
der weichen Beleuchtung des Spiels. Jedes Aussehen ist ein eigener Shader –
flache Farben, texturiert, das des Spiels –, sodass Niedrig nichts für
Texturen bezahlt, die es nicht zeichnet. Eine Oberseite nimmt die Tönung
dessen an, was darauf wächst: die Oberseite des Farbpaars über der nackten
Farbe des Blocks, und bei vernetzten Flächen die Farbe der Fläche über der
eigenen des Materials (eine Tabelle neben dem Atlas). In der Ferne nimmt ein
Quadrat der Maximum-Pyramide, das kleiner als ein Pixel ist, den Mittelwert
der Texturen seiner Säulen an (ihre letzte Detailstufe, also das, wozu eine
Textur aus der Nähe verblasst), sodass der nahe und der ferne Boden ohne Naht
zusammentreffen. Auf einer Karte von 16.384 × 16.384 Blöcken bei
2.560 × 1.440 (M4, bestes von 12) kosten Texturen 0,5 bis 1,9 ms pro Bild,
während sich die Ansicht bewegt (Mittel 5,2–6,4 → 5,7–7,5 ms, Hoch 11,0–14,2
→ 12,9–16,2), und 1 bis 4 ms für das einmal gezeichnete Bild, ein Strahl pro
Sample, wenn sie stehen bleibt; der Atlas belegt 0,1 bis 0,3 MB Speicher der
Grafikkarte.

Jeder Block einer Karte von 60.000 × 50.000 würde rund 13 GB Texturen
belegen. Ab 400 Seiten (etwa 1,9 GB) behält die Ansicht eine Säule alle 2, 4,
8 oder 16 Blöcke – die gröbste, die passt – und zeichnet trotzdem die ganze
Karte: Jede ihrer Kacheln hält so viele Kacheln der Karte, deren Wasser als
Oberfläche gezeichnet wird, und die Strahlen laufen in ihrem gröberen Raster.
Die Kopfzeile sagt es. Eine Karte von 24.000 × 24.000 Blöcken (35.000 Kacheln)
wird mit einer Säule alle 2 Blöcke in 672 MB gezeigt, gebaut in 25 Sekunden,
die der Kamera nächsten zuerst.

### Über OpenGL {#on-opengl}

wgpu zeichnet mit OpenGL, wo weder Vulkan noch DirectX 12 es kann (eine Intel
HD Graphics von 2013, eine nach einem hängengebliebenen Start zurückgestellte
Grafik-API), und OpenGL kann weniger. Die Ansichten zeichnen in sRGB, was egui
als rohe Bytes zeigt: Wo sich eine Textur nicht in einem anderen Format
ansehen lässt, kopiert ein kleiner Durchgang das Bild in eine eigene Textur,
dieselben Bytes (`view_image.rs`). Das Multisample-Bild wird behalten, bis es
aufgelöst ist (das OpenGL von wgpu verwirft es vorher, und das Bild kam leer
heraus), eine als Array gelesene Textur hat mindestens zwei Ebenen (OpenGL
hält eine mit einer einzigen Ebene für eine einfache 2D-Textur), die Eingabe
der Fragmente trägt kein `@invariant`, was OpenGL ES ablehnt, und auf ein
zurückgelesenes Bild wird erneut gewartet, wenn OpenGL das Warten aufgibt.

Die Tests laufen auch auf macOS mit OpenGL, über ANGLE: Der Test-Build hat
`angle` von wgpu, und `libEGL.dylib` und `libGLESv2.dylib` von ANGLE (Chrome
und Firefox liefern sie mit) müssen nur gefunden werden:

```
WGPU_BACKEND=gl DYLD_LIBRARY_PATH=<their folder> cargo test -p massif-app -- --test-threads=1
```

Einer nach dem anderen: ANGLE stürzt mit mehreren OpenGL-Kontexten gleichzeitig ab.

## Sehr große Karten {#very-large-maps}

Kacheln werden komprimiert (kalt) gehalten und dekodiert, wenn sie gebraucht
werden, sodass eine Karte ihre komprimierte Größe kostet. Gemessen auf einer
hügeligen Karte von 60.000 × 50.000 Blöcken (183.379 Kacheln): in 57 Sekunden
auf 10 Kernen erzeugt, 1,2 GB komprimiert und höchstens 1,4 GB Speicher; ein
Pinsel von 400 Blöcken Durchmesser wirkt in 2 ms; die ganze Karte, vom
Map-Knoten eines Graphen gelesen, bei 512 × 512 in 2 Sekunden.
WorldPainter-Welten werden als Strom importiert: Jede Kachel wird beim Lesen
umgewandelt und freigegeben.

## Bereiche, schwebende Panels und die Render-Seite {#areas-floating-panels-and-the-render-side}

Ein Arbeitsbereich (`layout::Workspace`) ist ein Baum von Bereichen plus
`floating`, die daraus herausgelösten Panels: Jedes behält seine Bereichs-ID
(sodass eine Kartenansicht oder eine 3D-Ansicht ihren Zustand behält), seinen
Editor und seinen Platz und seine Größe in Punkten. Wo egui native Fenster
öffnen kann (`!ctx.embed_viewports()`: eframe auf macOS, Windows, X11 und
Wayland), ist jedes ein unmittelbarer Viewport
(`MassifApp::float_window`, `ctx.show_viewport_immediate`), im selben
Durchgang wie das Hauptfenster über dasselbe `area()` wie ein angedockter
Bereich gezeichnet, mit dem ganzen Zustand der App: Das eine wgpu-Gerät und
der eine Renderer von eframe bedienen die Oberfläche jedes Viewports, sodass
die Paint-Callbacks der Karte, der 3D-Ansichten und des Pathtracers dort wie
im Hauptfenster funktionieren. `Floating::screen` besagt dann, dass sein
`pos` die äußere Ecke des Fensters auf dem Bildschirm und seine `size` das
Innere ist, in jedem Durchgang aus `ViewportInfo` zurückgelesen; die Position
des Builders bleibt die, mit der es geöffnet wurde (`float_opened`), da egui
ein Fenster verschiebt, dessen Builder-Position sich ändert. Ein Fenster
öffnet dort, wo es gespeichert wurde, wenn seine Oberkante auf einem
vorhandenen Bildschirm liegt (`screens::place`, die Arbeitsbereiche der
Bildschirme aus AppKit oder `EnumDisplayMonitors`; unter Linux sind keine
bekannt, dort platziert es der Fenstermanager), sonst vollständig auf dem
Bildschirm des Hauptfensters. Schließen des Fensters dockt das Panel wieder
an. In ihm gedrückte Tasten gehen wie im Hauptfenster durch `shortcuts`. Wo
egui Viewports einbettet (das kittest-Harness, sofern ein Test keinen
Ersatz-Renderer installiert), ist ein schwebendes Panel eine `egui::Area` der
mittleren Ordnung über dem zentralen Panel, mit einer Ecke zum Ändern der
Größe, ihre Position im Hauptfenster; `dock()` rechnet Positionen über die
innere Ecke des Hauptfensters von einem ins andere um. `Layout::detach` und
`Layout::dock_back` verschieben einen Bereich zwischen dem Baum und
`floating`; schwebende Panels werden mit dem Arbeitsbereich serialisiert,
beim Duplizieren neu nummeriert und beim Zurücksetzen geleert.

Jeder Arbeitsbereich gehört zu einer Seite (`Workspace::side`: `render`, sonst
`terrain`, sonst die Welt-Seite). Die Editoren der Render-Seite sind
`RenderView`, `RenderSky`, `RenderCamera`, `RenderOutput` und `Timeline`, alle
aus einer `render_side::RenderSide` gezeichnet; nur ein Bereich zeichnet den
Viewport in einem Bild (der erste), die anderen sagen, wo er ist.

### Kamerapfade {#camera-paths}

`massif_core::animation::Animation` (in `WorldMeta::animation` gehalten, also
in der `.massif`-Datei) enthält Keyframes: eine Zeit in Sekunden und eine
`Pose` (Auge, Ziel, vertikales Sichtfeld, Uhrzeit). `Animation::sample(t)`
liefert die Pose zu jeder Zeit: Auge und Ziel auf einem zentripetalen
Catmull-Rom-Spline durch die Keys (Enden gespiegelt), Sichtfeld und Uhrzeit
weich zwischen benachbarten Keys übergeblendet (die Uhrzeit auf dem kurzen Weg
über Mitternacht). Das Panel Zeitleiste bearbeitet sie; das Verschieben seines
Abspielkopfs setzt Orbit, Sichtfeld und Uhrzeit der Render-Seite auf
`sample(playhead)`.

Noch zu tun, in dieser Reihenfolge:

- **Eine Sequenz rendern**: für Bild `n` von `frames()` `sample(time_of(n))`,
  auf Kamera und Sonne setzen, ein Standbild mit den gewünschten Samples
  zeichnen (der Standbild-Pfad von `RenderSide` macht eines),
  `name_0001.png`… schreiben; Fortschritt und Abbrechen wie bei einem
  Standbild; dann MP4/ProRes über `ffmpeg`, wenn es im PATH liegt. Dieselbe
  Schleife in `massif-cli` für Batch-Renderings.
- **Geschwindigkeit entlang des Pfads**: Parametrisierung nach Bogenlänge,
  sodass sich die Kamera gleichmäßig bewegt, mit einer Easing-Kurve pro Key.
- **Ausrichtungs-Keys**: Rollen und eine vom Ziel unabhängige Ausrichtung
  (Quaternion-Squad) für frei fliegende Aufnahmen.
- **Mehr animierte Werte**: Fokusdistanz und Blende, Tag des Jahres, Wind der
  Wolken (ihr Treiben), Belichtung.
- **Rückgängig** für Keyframe-Änderungen und ein im Viewport und auf der
  2D-Karte gezeichneter Kamerapfad.
