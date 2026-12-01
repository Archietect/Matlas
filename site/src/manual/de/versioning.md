<!-- source: 95c4bc354e6785ed402fd6aaef236a49baae7c5a -->
# Gemeinsam an einer Karte arbeiten (Beta) {#working-on-one-map-together-beta}

Mehrere Personen können an derselben Karte arbeiten und ihre Arbeit
zusammenführen, so wie Programmierer ihren Code zusammenführen: Eine Person,
die **Eigentümerin**, hält die Karte; die anderen, die **Mitwirkenden**,
beginnen mit einer Version davon, arbeiten an ihrer eigenen Kopie und schicken
ihre Änderungen als kleine Datei zurück. Die Eigentümerin sieht auf der Karte,
was jeder Beitrag ändert, nimmt ihn Bereich für Bereich an oder lehnt ihn ab
und klärt die Stellen, an denen beide dasselbe Land geändert haben. An der
Karte ändert sich nichts, bis die Eigentümerin anwendet, was sie angenommen
hat, und das Anwenden ist ein Schritt zum Rückgängigmachen und eine neue
Version, sodass die Karte immer zurück kann.

Dieselbe Prüfung holt auch eine **in einem anderen Werkzeug bearbeitete Zone**
zurück: einen Teil der Karte, der als Höhenkarte und Masken an World Machine
oder Gaea geschickt und an seinen Platz zurückgebracht wird.

Alles geschieht im Panel **Versionen** (unter Welt in der Liste der Editoren
eines Bereichs). Dies ist eine Beta: Dateien und Schritte können sich vor
Massif 1.1 noch ändern.

## Versionen {#versions}

Die Sicherungspunkte einer Karte sind ihre **Versionen** (siehe
[Sicherungspunkte](guide.md#save-points)). Jede Version kennt die Version, aus
der sie entstand, wer sie erstellt hat und wann, sodass an andere geschickte
Kopien einer Karte unterschieden und wieder zusammengeführt werden können. Die
erste Version gibt der Karte eine eigene Kennung, in jeder Kopie dieselbe. Mit
Massif 0.6 bis 1.0 erstellte Sicherungspunkte werden beim Öffnen ihrer Karte
zu Versionen: Jeder baut auf dem vorherigen auf.

Das Panel Versionen zeichnet die Versionen als **Zeitleiste**, die neueste
oben: die eigene Linie der Karte links, eine Spur in der Akzentfarbe für jeden
Zweig, eine Kurve, wo ein Zweig eine Version verlässt und wo er zurückgeführt
wird, ein Ring bei einer Zusammenführung. Jede Version sagt, wer sie erstellt
hat und wann; **Aktuell** markiert die, auf der die Karte steht (die zuletzt
erstellte oder zurückgeholte), der Name ihres Zweigs den Zweig, auf dem sie
ist. Klicke auf eine Version für ihr Bild und das, was du damit tun kannst:
**Wiederherstellen**, **Vergleichen**, **Open as a copy**, **Open read-only**,
**Umbenennen…**, **Löschen…**.

Der Knopf **Versionen** rechts in der oberen Leiste nennt die Version, auf der
die Karte steht (mit ihrem Zweig), und öffnet das Panel; ein Punkt darauf
zeigt an, dass ein Beitrag im geteilten Ordner der Karte wartet oder geprüft
wird.

Eine Karte ohne Version zeigt, worum es beim gemeinsamen Arbeiten geht, mit
**Version anlegen** (ihre erste Version), **Beitrag importieren…** und
**Zone exportieren…**.

## Eine Zone durch ein anderes Werkzeug {#a-zone-through-another-tool}

1. **Datei ▸ Region exportieren…** (oder **Zone exportieren…** im Panel
   Versionen) schreibt einen Teil der Karte als Bilder: die Höhenkarte und ein
   Bild für jedes dort gefundene Gelände und jede Ebene (siehe
   [Maske importieren](guide.md#import-mask)). Mit **Bei der Rückkehr prüfen**
   eingeschaltet, wie es ist, sofern nicht ausgeschaltet, behält Massif auch
   eine Version der Karte, wie sie ist (wenn sie sich seit ihrer letzten
   Version geändert hat), und schreibt `zone.json` neben die Bilder: welche
   Karte, welche Version, welche Blöcke.
2. Bearbeite die Bilder im anderen Werkzeug: Erosion in World Machine, eine
   neu gezeichnete Maske für Fels oder Bäume, wobei Namen und Größe bleiben.
3. Hole sie mit **Beitrag importieren…** im Panel Versionen zurück (wähle die
   `zone.json` oder eine beliebige Datei des Ordners) oder mit
   **Bearbeiten ▸ Maske importieren…** und den Bildern. Der Dialog zeigt die
   Bilder wie Maske importieren, mit **Als Beitrag prüfen** eingeschaltet:
   **Prüfen…** malt sie auf die Version, von der die Zone ausging, nicht auf
   die Karte, und vergleicht das Ergebnis mit dieser Version.
4. Die Prüfung öffnet sich (siehe unten). Was das andere Werkzeug nicht
   geändert hat, kommt über eine 16-Bit-Höhenkarte höchstens um ein Haar
   abweichend zurück; diese Kacheln werden ausgelassen, sodass nur das
   wirklich geänderte Land gezeigt wird.

Ohne `zone.json` oder mit ausgeschalteter Prüfung malt Maske importieren die
Bilder sofort auf die Karte, als ein Schritt zum Rückgängigmachen.

## Eine Region der Karte für jemand anderen {#a-region-of-the-map-for-someone-else}

Der einfachste Weg, mit anderen an einer großen Karte zu arbeiten, braucht
keine geteilte Versionsliste und kein zusätzliches Dateiformat: Schicke jeder
Person den Teil, an dem sie arbeitet, als eigene Karte.

1. **Datei ▸ Region exportieren…**, **Massif-Karte** (statt Bilder): Die
   Auswahl (oder die ganze Karte oder eingetippte Blöcke) und ein **Rand** aus
   Kacheln von 128 Blöcken darum (standardmäßig 1) werden als eigene `.massif`
   geschrieben, an ihren Koordinaten, mit den Geländen, Ebenen, Objekten,
   Einstellungen und Versionen der Karte, auf diese Kacheln zugeschnitten.
   Massif behält eine Version der Karte, wie sie ist (wenn sie sich seit der
   letzten geändert hat): Die Arbeit wird bei der Rückkehr damit verglichen.
   Eine Region von 1.000 × 1.000 Blöcken mit ihrem Rand sind 81 Kacheln,
   wenige Megabyte.
2. Die mitwirkende Person öffnet sie wie jede Karte (Datei ▸ Öffnen…),
   arbeitet daran, fügt eigene Gelände, Ebenen oder Objekte hinzu, speichert
   sie und schickt die Datei zurück. Ihre Arbeit wird dafür nie nach Minecraft
   exportiert: Die Datei enthält jede Änderung, die die Karte speichern kann.
3. Die Eigentümerin wählt **Datei ▸ Massif-Karte zusammenführen…** und die
   Datei. Die Prüfung öffnet sich im Panel Versionen (siehe unten), mit
   **Die Karte zeigt: Vorher / Nachher**: Nachher zeichnet das Land der
   mitwirkenden Person über die Kacheln, die es bringen würde, jede in der
   Farbe dessen umrandet, was sie ist (grün neu, Akzentfarbe geändert, rot im
   Konflikt, wo die Eigentümerin dieselbe Kachel geändert hat, seit die Region
   hinausging). **Anwenden** führt das Angenommene als ein Schritt zum
   Rückgängigmachen und eine Version zusammen, **Zusammengeführt aus** der
   Datei.

Nur die eigenen Kacheln der Region kommen zurück: Die Kacheln außerhalb
bleiben, wie sie sind, obwohl die Datei der Region keine davon enthält. Der
Rand ist dazu da, zu sehen, was um die Arbeit herum liegt, und das Land daran
anzuschließen; unverändert gebliebene Kacheln des Rands sind keine Änderungen.

**Massif-Karte zusammenführen…** nimmt jede `.massif`:

- eine Region der Karte, wie oben;
- eine ganze Kopie der Karte, an der jemand gearbeitet hat: ihre Änderungen
  seit der neuesten Version, die beide Karten haben, jede Kachel, als Beitrag;
- eine andere, getrennt entstandene Karte: die Kacheln, in denen sie sich von
  der Karte, wie sie ist, unterscheidet, keine davon im Konflikt und keine
  entfernt.

Neue Gelände, Biome, Bodendecken, Ebenen und Objekte der zusammengeführten
Karte kommen mit den Kacheln, die sie verwenden, in die Karte (bei gleichem
Namen gilt das der Karte); ihre Palette und ihre Einstellungen werden getrennt
aufgeführt, jede mit einem Schalter.

## Beiträge aus anderen Kopien {#contributions-from-other-copies}

Eine mitwirkende Person öffnet die Karte (eine Kopie der Datei der
Eigentümerin, mit ihren Versionen), arbeitet daran und erstellt eigene
Versionen. Dann schreibt **Meine Änderungen exportieren…** (**Meine Änderungen
senden…** mit einem geteilten Ordner) eine `.massifpatch`: die seit einer
gewählten Version (standardmäßig der letzten, die jemand anderes erstellt hat)
geänderten Kacheln, jede mit ihrem Stand in dieser Version, die modellierten
Chunks darüber, die geänderten Einstellungen, die verwendeten Gelände und
Ebenen, einen Namen und eine Nachricht. Auf einer echten, in WorldPainter
erstellten Karte von 5.888 × 5.888 Blöcken (eine Datei von 22,6 MB) änderte
Terraforming auf 1.000 × 1.000 Blöcken 96 Kacheln: ein Beitrag von 2,0 MB, in
7 ms geschrieben, in 9 ms gelesen und eingeordnet.

Die Eigentümerin holt ihn mit **Beitrag importieren…** herein. Ein Beitrag zu
einer anderen Karte wird abgelehnt. Gelände, Biome, Bodendecken und Ebenen,
die die mitwirkende Person hinzugefügt hat, werden der Karte hinzugefügt; bei
gleichem Namen gilt das der Karte.

## Die Prüfung {#the-review}

Das Panel zeigt den Beitrag (wer, die Version, von der er ausgeht – **In
dieser Karte**, wenn die Karte sie hat –, wie viele Kacheln, die Nachricht)
und seine **Bereiche**: die geänderten Kacheln, die einander berühren, von
Norden an nummeriert. Über der 2D-Karte werden seine Kacheln farbig
gezeichnet:

- grün: **neu**, wo die Karte nichts hatte;
- Akzentfarbe: **geändert**, nur von der mitwirkenden Person, seit der Version,
  von der sie ausging;
- rot: **im Konflikt**, seitdem sowohl von der mitwirkenden Person als auch in
  der Karte geändert.

Klicke auf einen Bereich in der Liste, um ihn auf der Karte zu sehen.
**Annehmen** oder **Ablehnen** eines Bereichs; **Alles ohne Konflikt
annehmen** nimmt jeden Bereich ohne Konflikt an. **Rückgängig** neben einem
Bereich nimmt die Wahl zurück. **Lösen…** öffnet einen Bereich im Konflikt:
drei Bilder, die Kacheln der Karte (**Meine**), die des Beitrags (**Ihre**)
und das Ergebnis, und **Behalten**: Meine, Ihre oder **Kachel für Kachel**,
eine Wahl für jede Kachel im Konflikt. Die anderen Kacheln des Bereichs, nur
von der mitwirkenden Person geändert, werden ebenfalls übernommen, sofern
nicht ausgeschaltet.

Die Einstellungen der Karte, die der Beitrag ändert (Meeresspiegel, Seed,
Erze, Verläufe…), werden getrennt aufgeführt, jede mit altem und neuem Wert
und einem Schalter: Eine Einstellung ändert sich nur, wenn eingeschaltet.

**Anwenden** führt das Angenommene als ein Schritt zum Rückgängigmachen
zusammen und erstellt dann eine Version: **Zusammengeführt: Nachricht** (mit
zwei Eltern, der Version der Karte und der der mitwirkenden Person) oder
**Zone zurückgeholt**. Hat sich die Karte während der Prüfung geändert, wird
das Angenommene zuerst neu eingeordnet, und die Prüfung zeigt die neuen
Konflikte. **Abbrechen** oder **Schließen** lässt die Karte, wie sie ist.

## Ein geteilter Ordner {#a-shared-folder}

Ein mit Google Drive, Dropbox, iCloud geteilter Ordner oder eine Git-Arbeitskopie
kann die Karte und ihre Beiträge enthalten, sodass niemand Dateien von Hand
verschickt:

1. Die Eigentümerin wählt den Ordner mit **Geteilter Ordner ▸ Wählen…** und
   veröffentlicht die Karte darin (**Veröffentlichen**): die Karte mit ihren Versionen, als die
   Version, auf der sie steht (oder eine neue, **Veröffentlicht**, wenn sie
   sich seitdem geändert hat).
2. Eine mitwirkende Person öffnet die Karte aus dem Ordner (Datei ▸ Öffnen…).
   Massif kennt den Ordner; ihre Arbeit wird als eigene Karte gespeichert,
   nie über die der Eigentümerin, und die Versionen, die sie erstellt, landen
   auf einem Zweig ihres Namens (des Namens, mit dem sie ihre Beiträge
   unterzeichnet).
   **Meine Änderungen senden…** legt ihren Beitrag in den Ordner.
3. Die Eigentümerin sieht die wartenden Beiträge im Teil **Anteil** des
   Panels, mit **Prüfen** und **Beiseitelegen**. Ein zusammengeführter oder
   beiseitegelegter Beitrag wartet nicht mehr; er bleibt im Ordner.

Jede Datei des Ordners hat einen einzigen Schreiber: Die Eigentümerin schreibt
`depot.json` und die Karte, Mitwirkende fügen nur Dateien zu `contributions/`
hinzu, und ein Beitrag wird nie neu geschrieben. Ein Synchronisationsdienst
hat so nie zwei Fassungen einer Datei zur Auswahl. Mit Git lege die
`.massif`-Datei in Git LFS ab: Sie ist groß, und Git kann zwei davon nicht
zusammenführen.

```text
Alpes/                    the shared folder
  depot.json              the map, its owner, the version published, the contributions merged
  Alpes.massif            the map as published
  contributions/
    Jack 3f9a12c0.massifpatch
```

## Die Dateien {#the-files}

- **`.massifpatch`**: ein Beitrag, im Container der `.massif`-Datei: die
  geänderten Kacheln (jede unterschiedliche einmal), ein Manifest (Karte,
  Version, Autor, Nachricht, Einstellungen), die Registry, auf die sich seine
  Nummern beziehen, und die modellierten Chunks. Eine beschädigte oder
  gefälschte Datei wird als Ganzes abgelehnt.
- **`zone.json`**: neben den Bildern einer Region die Karte, Version,
  Dimension und Blöcke, aus denen sie genommen wurde.
- **`depot.json`**: in einem geteilten Ordner.

Jede Kachel ist an ihrem **Fingerabdruck** erkennbar, 128 Bits des
BLAKE3-Hashs ihrer komprimierten Bytes: Ein Beitrag verzeichnet für jede
Kachel, die er ändert, den Fingerabdruck ihres früheren Stands. Hat die Kachel
der Eigentümerin noch diesen Fingerabdruck, hat nur die mitwirkende Person sie
geändert; wenn nicht, beide. Fingerabdrücke werden bei Bedarf berechnet, nie
gespeichert: Die aller Kacheln einer Karte von 16.384 × 16.384 Blöcken
(16.384 Kacheln, 105 MB) brauchen 0,014 s auf einem M4 (0,13 s Prozessorzeit).

Die Zahlen oben stammen aus
`cargo test --release -p massif-format --test patch_perf -- --ignored --nocapture`
(`MASSIF_PATCH_WORLD` nennt die `.massif` einer echten Karte).

## Grenzen der Beta {#limits-of-the-beta}

- Eine Eigentümerin führt zusammen; Mitwirkende führen nicht gegenseitig ihre
  Arbeit zusammen.
- Ein Konflikt wird in ganzen Kacheln (128 × 128 Blöcke) geklärt: Meine, Ihre
  oder Kachel für Kachel. Überblenden an den Nähten und das Zusammenführen der
  Säulen, die jede Seite innerhalb einer Kachel geändert hat, kommen später;
  eine Naht lässt sich mit einem Pinsel glätten.
- Den Geländegraphen erneut auszuführen ändert jede Kachel: Ein Beitrag sollte
  von Hand gemachte Änderungen enthalten.
- Mitwirkende brauchen diese Version von Massif oder eine neuere.
