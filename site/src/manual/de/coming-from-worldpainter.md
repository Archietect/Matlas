<!-- source: 6bd256e24eae55740c46985f2de1add1a23c999f -->
# Von WorldPainter kommend {#coming-from-worldpainter}

[← Anleitung](guide.md)

Massif ist dafür gemacht, WorldPainter abzulösen: Es öffnet deine `.world`-Dateien
und deine `.layer`-Dateien, liest deine eigenen Pinsel dort, wo sie liegen, und führt
deine Skripte aus. Die meisten Werkzeuge von WorldPainter gibt es hier unter demselben
oder einem ähnlichen Namen. Diese Seite sagt, wo jedes zu finden ist.

## Wie in WorldPainter beginnen {#start-as-in-worldpainter}

Beim ersten Start fragt Massif **Kommen Sie von WorldPainter?**

- **Ja, wie WorldPainter einrichten** öffnet den Arbeitsbereich
  **WorldPainter**. Die 2D-Karte ist groß in der Mitte, die Werkzeuge sind links
  (mit Werkzeug-Einstellungen und Pinsel-Einstellungen darunter), und Gelände, Ebenen
  und Pinsel sind rechts. Außerdem stellt es die Tastenkürzel auf die von
  WorldPainter um. Sobald eine Karte offen ist, zeigt eine kurze Tour in acht Schritten,
  wo deine Werkzeuge sind.
- **Nein, beide sind neu für mich** behält Massifs eigenes Layout und seine Tour.

Du kannst beide Entscheidungen jederzeit ändern:

- der Reiter **WorldPainter**, am Ende der Arbeitsbereiche der Welt-Seite,
  zeigt den Arbeitsbereich;
- **Einstellungen ▸ Tastatur ▸ WorldPainter** setzt die Tastenkürzel;
- **Hilfe ▸ Wo sind meine WorldPainter-Werkzeuge?** zeigt die Tour erneut.

Die Werkzeugkarten sagen auch, wie WorldPainter jedes Werkzeug nennt („In
WorldPainter: Height, Raise Mountain, Raise Pyramid“).

Nichts wird weggenommen. Die 3D-Ansicht und der Knotengraph bleiben einen Klick entfernt:
Wähle sie als Editor eines Bereichs, oder wechsle oben links zur Seite **Gelände**.

## Wo was ist {#where-each-thing-is}

| WorldPainter | Massif | Wo |
|---|---|---|
| Eine `.world` öffnen | **Öffnen…** (`⌘O`) oder **WorldPainter-Welt importieren…** | Menü Datei, obere Leiste, Startbildschirm. Die `.world` wird nur gelesen: Sichere deine Arbeit als `.massif` |
| New World | **Neue Welt…** (`⌘N`) | Menü Datei, Startbildschirm |
| Import ▸ Height map | **Neue Welt aus Höhenkarte…** | Menü Datei, Startbildschirm |
| Import ▸ Existing Minecraft map | **Minecraft-Welt importieren…**: siehe [Eine Minecraft-Welt importieren](import-minecraft.md) | Menü Datei, Startbildschirm |
| Height (`⌥H`), Raise Mountain (`⌥M`), Raise Pyramid | **Anheben / Absenken**; der Pinsel gibt die Form vor | Werkzeuge ▸ Gelände formen; Formen unter Pinsel |
| Smooth (`⌥S`), Flatten (`⌥A`) | **Glätten**, **Ebnen** | Werkzeuge ▸ Gelände formen |
| Path | **Straße** | Werkzeuge ▸ Gelände formen |
| Pencil (`⌥P`), Spray Paint (`⌥R`) mit einem Gelände | **Gelände malen** | Werkzeuge ▸ Malen; Gelände im Gelände-Panel, jeder Block unter Blöcke |
| Fill | Den Bereich auswählen und dann bemalen; oder **Auto-Bemalung** für die ganze Karte nach Regeln | Werkzeuge ▸ Auswählen, Menü Bearbeiten |
| Ein Biom malen; Automatic Biomes | **Biom malen**; **Auto-Biom** | Werkzeuge ▸ Malen; Biome-Panel |
| Die Ebenen-Palette (Frost, Bäume, Pflanzen, Resources…) | Das Panel **Ebenen** und die Deko-Werkzeuge: Bodenbewuchs, Objekte, Baumgrößen, Unterirdische Taschen, Kombinierte Ebene | Rechts im Arbeitsbereich WorldPainter |
| Eigene Ebenen, Import layer (`.layer`) | **WorldPainter-Ebene importieren…** | Oben im Ebenen-Panel |
| Eigene Gelände und Materialien | Jeder Block des Spiels und deiner Mods; Blockpaletten; die Einstellungen eines Geländes (Rauschen, Flecken, Schichten) | Blöcke-Panel; Gelände-Panel ▸ Rechtsklick ▸ Einstellungen…; Einstellungen für Mods |
| Brushes, Ordner für eigene Pinsel | **Pinsel**, **Eigene Pinsel** (die Pinselordner von WorldPainter werden dort gelesen, wo sie liegen) | Pinsel-Panel |
| Pinselstärke `1`–`0`, Drehung `⌥3` `⌥4` `⌥9` | Dieselben Tasten | Pinsel-Einstellungen |
| Flood (`⌥F`) | **Fluten** | Werkzeuge ▸ Wasser |
| Sponge | **Fluten** mit `Shift` und der rechten Taste, oder die rechte Taste des **Wasserpinsels** | Werkzeuge ▸ Wasser |
| Ebene River | **Fluss**, und **Bearbeiten ▸ Ganze Karte ▸ Flüsse** | Werkzeuge ▸ Wasser, Menü Bearbeiten |
| Select, Select with Brush | **Rechteckauswahl**, **Ellipsenauswahl**, **Lasso-Auswahl** und **Auswahlpinsel**; `⌘A`, `⌘D` | Werkzeuge ▸ Auswählen, Menü Bearbeiten |
| Text, Annotations | **Anmerkungen** | Werkzeuge ▸ Malen |
| Ebenen Caverns, Chasms, Tunnel | **Höhlen…** und Stufen | Menü Bearbeiten, Stufen-Panel |
| Global Operations | **Ganze Karte** | Menü Bearbeiten |
| Eigenschaften von Welt und Dimension | Name, Seed, Meeresspiegel und Größe | Info-Panel |
| 3D View | Die Editoren **3D-Ansicht** und **3D-Formen** | Arbeitsbereiche 3D und 3D-Formen |
| Export (`⌘E`) | **Nach Minecraft exportieren…** | Menü Datei, obere Leiste |
| Export ▸ Height map | **Höhenkarte exportieren…** | Menü Datei |
| Scripts | **Skript ausführen…**: die `.js` von WorldPainter, wie sie sind, oder Massifs Lua | Menü Datei ([Von WorldPainter-Skripten kommend](coming-from-worldpainter-scripts.md)) |
| Undo `⌘Z`, Redo `⌘Y`, Zoom `⌘+` `⌘−` `⌘0`, Licht `R` `L` | Dieselben Tasten mit den WorldPainter-Tastenkürzeln | Einstellungen ▸ Tastatur |

Unter Windows und Linux ist `⌘` `Ctrl` und `⌥` `Alt`.

## Was aus deinen Ebenen wird {#what-your-layers-become}

Eine `.world` hält ihre Gelände und ihre Ebenen getrennt, wie WorldPainter es tut.
Deine Gelände, eigene eingeschlossen, bleiben die Gelände der Karte, und jede Ebene
wird zu einer Ebene des Ebenen-Panels, gemalt, wo sie war:

- **Eigene Bodenbedeckungen** (ein Wasserblock, Schneeschichten, die Grasschichten
  von Conquest Reforged…) werden zu Bodenbedeckungen aus ihren Blöcken, so hoch, wie
  sie dick sind. Eine, die die Oberseite des Landes ersetzt, liegt auf dem
  darunter abgesenkten Boden. Eine in WorldPainter auf **Smooth** gestellte Decke wird
  so exportiert, wie WorldPainter es tut: ihre Dicke über der genauen Höhe des Bodens,
  ihre Schichtblöcke enden in den Achteln dieser Höhe (andere
  Blöcke ihrer Mischung bleiben ganz), sodass Hänge Rampen statt Stufen sind.
- **Jede Ebene eines Blocks bleibt auf ihm**, mit ihrer eigenen Stärke, wie
  WorldPainter sie behält: Ein Block mit einem Wald zu 50 %, Büschen zu 15 %
  und drei Bodenbedeckungen behält sie alle. Decken liegen übereinander, wie
  WorldPainter sie legt (eigene Bodenbedeckungen auf dem Boden, Pflanzen darauf,
  Frost über allem), und der Export lässt jede der Reihe nach wachsen; jede
  Baumebene stellt ihre Bäume dort auf ihre Stärke ausgedünnt auf. Das Info-Panel
  listet sie alle auf; eine wegzuradieren lässt die anderen stehen, und eine
  Ebene über den Block zu malen ersetzt alle in diesem Platz.
- **Schichtdecken** – Bodenbedeckungen, deren Blöcke die Schichten eines
  Blocks sind (`conquest:grass_block_layer[layers=3]`, Schneeschichten, Decken, die
  mehrere davon mischen) – werden beim Import der Welt zum Boden gemacht.
  Bevor die Welt gelesen wird, fragt der Import nach den Mods, die sie verwendet (die
  Version des Spiels, die Jars der Mods oder die Instanz eines Modpacks, für das
  nächste Mal gemerkt), mit **Schichtdecken zu Boden machen** (an) und
  **Gelände glätten** (an, und immer mit dem ersten): Die Karte öffnet sich mit
  ihren Schichtdecken bereits als Boden. Ausgeschaltet werden sie im Importbericht
  zuerst aufgeführt, angehakt, ob Conquest Reforged im Blöcke-Panel gelesen ist
  oder nicht (die eigenen Blöcke der Karte sind bekannt). **Zum Boden machen**
  verwandelt die angehakt gelassenen in das Land selbst: Die Schichten der Decke ersetzen
  die Oberseite des Landes, was auch immer `layers` ihrer Blöcke sagt, wobei der Boden
  seine genaue Höhe behält, und seine Oberseite wird zu
  dem vollen Block, dessen Schichten sie sind, wie es die Rezepte und Namen der Mods angeben
  (Conquests Stufen in Achteln, `*_slab[layers=N]`, zählen auch) (sein Gelände
  bleibt, wenn seine Oberseite bereits alle Blöcke der Decke hat). Eine Decke aus den
  Schichten mehrerer Blöcke ergibt ein Gelände aus diesen Blöcken, gemischt nach den
  Gewichten der Decke, über den Lagen des Geländes, auf dem sie am meisten liegt: ein
  Gelände pro Decke, nie eines für jede Decke und jedes Gelände, auf dem sie liegt, noch eines
  pro Block. Wo zwei Schichtdecken auf dieselben Blöcke gelegt wurden, bildet die
  zuletzt gelegte den Boden, wie in WorldPainter, und keine bleibt
  daneben übrig. Schichten oder Stufen aus Laub, Ästen und Holz (heruntergefallene
  `dead_cypress_leaves_slab` in einem Unterholz) liegen auf dem Boden: Ihre
  Decke bleibt eine Decke. Gelände glätten legt dann Schichten auf die ganze
  Karte, auch auf den Boden ohne Decke (halbe Stufen auf einem Block, der keine
  Schichten hat, wie die grüne Keramik steiler Hänge), sodass Boden, der eine Decke hatte, und
  Boden, der keine hatte, eben aufeinandertreffen, ohne eine blockhohe Naht dort, wo die
  Decke endete (WorldPainter legt die Decke über den Boden, einen Block höher
  als den Boden daneben); die Karte, die 3D-Ansicht, die
  Pinsel und das Glätten folgen alle. Es ist ein Schritt zum Rückgängigmachen. Schichten
  eines Blocks, der keinen eigenen vollen Block hat (`grass_and_sand_layer`), verwenden
  acht davon als ihren vollen Block; die anderen Blöcke einer Mischung (kleine Steine)
  bleiben eine Decke, und über die Schichten gemalte Pflanzen oder Frost bleiben. **Bearbeiten ▸
  Schichtdecken zu Boden…** tut dasselbe jederzeit.
- **Wälder, Ebenen aus Baumpaketen und eigene Objektebenen** werden zu Baum- und
  Objektebenen mit etwa so vielen Bäumen, wie der Export von WorldPainter aufstellt:
  Der Import spielt die Platzierung von WorldPainter mit den eigenen Formen deiner Objekte
  nach und setzt den passenden Abstand und die passende Dichte, bei jeder Stärke, die du
  gemalt hast.
- **Pflanzenebenen, Frost, Lava, Void, Annotations, Taschen, kombinierte
  Ebenen, Höhlen, Tunnel und River** kommen so, wie es unter
  [Ebenen](layers.md) beschrieben ist.

Deine **Overlay-Bilder** (View ▸ Overlays) werden zu Referenzbildern, an derselben
Stelle, in derselben Skalierung und Deckkraft. Ihre Dateien werden dort gesucht, wo WorldPainter
sie hatte, dann nach Namen neben der `.world`; eines, das nicht gefunden wird, behält seinen Platz,
und **Datei suchen…** in seinen Einstellungen verknüpft es erneut.

**Eigene Biome** kommen als Biome der Karte herein, gemalt, wo sie waren,
und unter ihren Namen exportiert, die ihre IDs sind
(`terralith:alpine_highlands`): Das Spiel zeigt sie mit dem Datenpaket oder
Mod, der sie definiert. Eines, das anders benannt ist, behält seinen Namen, und seine ID wird
daraus gebildet. Klicke im Biome-Panel mit der rechten Maustaste auf ein Biom der Karte, um es umzubenennen oder
seine Farben festzulegen (auf der Karte sowie von Gras und Laub in der 3D-Ansicht und in
True Colour). **Eigene Anmerkungsebenen** werden zu Anmerkungsebenen der
Karte, mit ihrem Namen und ihrer Farbe, jede eine eigene Ebene, die die
anderen überlappt wie in WorldPainter (ein von dreien markierter Block behält alle drei), in der
WorldPainter-Palette, in die sie einsortiert waren, jede für sich ein- oder ausblendbar.
Ebenso die Ebenen, die nicht exportiert werden sollen (Platzhalter): Sie werden zu
Anmerkungsebenen ihres Namens, die ebenfalls nie exportiert werden. Jede eigene Ebene behält die Farbe, in der WorldPainter sie zeigt
(auf der Karte und im Ebenen-Panel), und eine Bodenbedeckung ihre Deckkraft.

Der Importbericht listet jede Ebene auf, die nicht übernommen wurde, und jedes
Overlay-Bild, das nicht gefunden wurde. Er wird mit der Karte gespeichert: **Datei ▸
Importbericht…** zeigt ihn erneut, einschließlich seiner Schichtdecken.

## Was Massif hinzufügt {#what-massif-adds}

- **Eine 3D-Ansicht** der Welt, wie sie im Spiel stehen wird, neu gezeichnet, während du
  malst, und **3D-Formen**, um darin zu bauen, zu graben und herumzulaufen.
- **Die Gelände-Seite**: ein Knotengraph, der Relief wachsen lässt und erodiert
  und es dann auf die Karte bringt ([Geländegraphen](terrain-graphs.md)).
- **Gelände glätten**: Stufen, Treppen und Schichten oben auf dem Land
  (**Bearbeiten ▸ Gelände glätten…**).
- **Skripte in Lua** mit Massifs eigener API, neben denen von WorldPainter
  ([Skripte](scripting.md)).
- Arbeitsbereiche, die du selbst anordnest, Sicherungspunkte, eine Überlebensprüfung der
  Karte, das Relief realer Orte und mehr: siehe die [Anleitung](guide.md).
