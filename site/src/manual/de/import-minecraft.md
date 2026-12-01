<!-- source: 074669a6053ab517c8d772a6c58355db2a3a204b -->
# Eine Minecraft-Welt importieren {#importing-a-minecraft-world}

**Datei ▸ Minecraft-Welt importieren…** (oder **Eine Minecraft-Welt importieren…** auf dem Startbildschirm) macht aus einer Minecraft-Java-Welt eine Massif-Karte, wie es *Import ▸ Existing Minecraft map* in WorldPainter tut. Wähle den Ordner der Welt (den, der `level.dat` und `region/` enthält). Du kannst auch den Ordner, seine `level.dat` oder eine seiner Regionsdateien (`r.X.Z.mca`) auf das Fenster ziehen. Die Welt wird nur gelesen: Sichere deine Arbeit als `.massif`.

Jedes Chunk-Format, das Massif exportiert, wird gelesen: 1.18 bis 26.x (einschließlich des `dimensions/`-Aufbaus von 26.1 und der Schlüssel `id`/`properties` von 26.3), 1.13 bis 1.17 und die nummerierten Blöcke von 1.12 und älter. Chunks, die mit gzip, zlib, LZ4 oder gar nicht komprimiert sind, und Chunks, die zu groß für ihre Regionsdatei sind (`c.X.Z.mcc`), werden gelesen.

## Der Dialog {#the-dialog}

- **Dimension**: die Oberwelt, der Nether oder das Ende – die, die die Welt hat.
- **Bereich**: **Die ganze Welt** oder **Auf der Karte gezogen**: Die Karte zeigt jeden Chunk, den die Regionsdateien der Welt enthalten; ziehe darüber, um den Bereich zu zeichnen, oder klicke, um eine Region (512 × 512 Blöcke) zu wählen. Die Zeile darunter sagt, wie viele Chunks und welche Blöcke.
- **Höhen**: der niedrigste und der höchste behaltene Block (anfangs die eigenen Höhen der Dimension). Eine Welt, die höher oder tiefer gebaut ist als −64 bis 320 des Spiels, gibt das in einem `dimension_type` eines Datenpakets an (wie es Massifs Exporte und die meisten Pakete für hohe Welten tun, als Ordner oder `.zip` in ihrem Ordner `datapacks`) oder in ihrer `level.dat`: Massif liest es – die Pakete, die die Welt aktiviert hat, in ihrer Reihenfolge, und nicht die, die sie deaktiviert hat – und behält die Baugrenzen der Welt bei, bis −2032 und 2032, sodass ihre Berge über 320 und ihre Tiefen unter −64 mitkommen.
- **Über dem Boden**: was aus dem wird, was auf dem Land steht.
  - **Behalten**: Gebäude, Bäume, Überhänge und alles andere über dem Boden bleiben Block für Block mit ihren Zuständen erhalten, als modellierte Chunks (wie sie 3D-Formen erzeugt): Erneut exportiert, kommen sie unverändert zurück. Jeder Block bekommt ein eigenes Gelände in der Gruppe **Imported blocks**.
  - **Bäume als Ebenen**: Jede Baumart (Eiche, Fichte, die Bäume eines Mods…) wird zu einer Objektebene aus bis zu zwölf der eigenen Bäume der Welt, aus ihr herausgeschnitten und dort gemalt, wo diese Art wuchs, in der Dichte, in der sie wuchs; Gebäude werden weggelassen.
  - **Weglassen**: Nur das Land kommt herein.
- **Pflanzen, Schnee und Teppiche als Bodenbedeckungen**: Eine Pflanze, ein Stapel Zuckerrohr, Seegras oder Seetang, Schnee, ein Teppich oder der Schichtblock eines Mods, der auf dem Boden wächst, wird zu einem Bodenbewuchs aus diesem Block in voller Dichte (Schnee von einer Schicht Tiefe ist Frost), sodass er dort zurückkommt, wo er war. Schichtdecken können dann im Importbericht zum Boden gemacht werden, wie bei WorldPainter-Welten.
- **Boden aus gemischten Blöcken als Terrains, die sie mischen**: Wo der Boden eines Chunks mehrere Blöcke mischt (Stein und Andesit, die geditherten Böden von Conquest), werden sie zu einem Gelände, das sie nach ihren Anteilen mischt (oder zu dem Gelände der Karte, das sie bereits mischt), statt zu einem Gelände pro Block. Erneut exportiert, wird die Mischung neu gezeichnet, die Blöcke liegen also nicht mehr dort, wo sie waren.
- **Biome**: pro Spalte gelesen, an der Oberfläche (die 4×4×4-Biomzellen von 1.18 und später, die Spalten älterer Welten). Das Biom eines Mods oder eines Datenpakets behält seine ID.
- **Höhlen und Untergrund als modellierte Chunks**: Die Höhlen, Grundwasserleiter, Erze und alles andere unter dem Boden bleiben ebenfalls erhalten. Bei einer großen Welt braucht das viel Speicher.

## Was aus jeder Spalte wird {#what-each-column-becomes}

- **Höhe**: die Oberkante ihres Bodens, der höchste Block, der Land ist (Stein, Erde, Sand, der Boden eines Mods…), unter dem, was darauf wächst oder steht. Im Nether wird die Decke übersprungen.
- **Gelände**: der Block oben auf dem Boden. Ein Block, den die Gelände der Karte bereits oben haben (Gras, Sand, Stein…), nimmt dieses Gelände; jeder andere bekommt ein eigenes Gelände in der Gruppe **Importiert**, mit dem darunter gefundenen Block als zweiter Schicht. Die Blöcke eines Mods behalten ihre IDs.
- **Wasser und Lava**: das Wasser, das auf dem Boden steht, bis zu seinem Spiegel; gefrorenes Wasser ist Wasser unter Frost; Lava ist Wasser unter dem Bewuchs Lava.

## Der Importbericht {#the-import-report}

Wenn der Import fertig ist, sagt der Bericht, was hereingekommen ist (die Chunks, die Höhen, wie lange es gedauert hat), welche Gelände er angelegt hat, die Bodenbedeckungen und Objektebenen, was er als modellierte Chunks behalten hat und welche Blöcke er mit ihrer Anzahl weggelassen hat. Chunks, die das Spiel noch nicht fertig generiert hatte (am Rand der Welt), werden übersprungen und gezählt.

## Große Welten {#large-worlds}

Regionen werden nebeneinander auf allen Kernen gelesen, jede in dem Moment, in dem sie gelesen wird, in ihre Kacheln umgewandelt und sofort gepackt, sodass der Speicher mit **Weglassen** oder **Bäume als Ebenen** gleich bleibt; mit **Behalten** bleiben die modellierten Chunks dessen, was über dem Boden steht, im Speicher. Der Import zeigt seinen Fortschritt und kann abgebrochen werden.

Eine Karte fasst höchstens 80.000 modellierte Chunks (etwa 80 Millionen Blöcke an Gebäuden und Bäumen): Bei einer größeren Welt behält **Behalten** das, was auf den zuerst gelesenen Chunks steht, und lässt den Rest weg, wie der Bericht sagt. Zeichne einen kleineren Bereich, um alles zu behalten, oder nimm die Bäume als Ebenen; der Dialog wählt anfangs **Bäume als Ebenen** für eine Welt mit mehr als 60.000 Chunks.

Gemessen auf einem Mac mit einem Chip der M-Serie, die Welt auf einer externen SSD:

| Welt | Chunks | Über dem Boden | Zeit | Speicher höchstens |
|---|---|---|---|---|
| 1.21.11, Überleben | 26.831 | Weglassen | 2,4 s | 218 MB |
| 1.21.11, Überleben | 26.831 | Bäume als Ebenen | 2,7 s | 305 MB |
| 1.21.11, Überleben, mit einer Stadt | 26.831 | Behalten (3,6 Millionen Blöcke) | 2,6 s | 658 MB |
| 1.21.11, etwa 8.200 × 8.200 Blöcke | 264.081 | Weglassen | 28,8 s | 331 MB |
| 1.21.11, etwa 8.200 × 8.200 Blöcke | 264.081 | Behalten (16,8 Millionen Blöcke, begrenzt) | 32,8 s | 2,1 GB |

## Erneut exportiert {#exported-again}

Eine importierte und erneut exportierte Karte gibt dieselben Höhen, obersten Blöcke, dasselbe Wasser und dieselben Biome zurück, und mit **Behalten** dieselben Blöcke über dem Boden, Zustand für Zustand, für jede Version ab 1.13. Vor 1.13 schreibt der Export Blöcke nach ihren Nummern ohne ihre Zustände (wohin Treppen zeigen, die obere Hälfte hoher Pflanzen), wie bei jeder Karte. Das Spiel selbst bestätigt die obersten Blöcke, das Wasser und die Biome des Exports (`tools/minecraft_check.py`); ein Biom kann am Rand einer 4 × 4-Zelle abweichen, da der Export ein Biom pro Zelle schreibt.
