<!-- source: 9a58d2577cc9138576614290c8deba42a0f1c9e7 -->
# Massif benutzen {#using-massif}

[← Zurück zur README](../README.md)

Massif erstellt Karten für Minecraft Java. Du formst das Land, bemalst es, lässt Pflanzen und Bäume darauf wachsen, gräbst Höhlen, legst Flüsse, Straßen und Dörfer an und schreibst es dann als Welt, die das Spiel so öffnet, wie sie ist. Es arbeitet wie WorldPainter (dieselben Pinsel, Ebenen und Tasten, und es öffnet `.world`-Dateien) und bringt dazu einen knotenbasierten Geländegenerator im Geist von Gaea, echtes 3D-Formen, einen Path-Tracing-Renderer und vieles mehr.

Diese Anleitung geht die App Bereich für Bereich durch, je eine Seite, in der Reihenfolge, in der du ihnen begegnest: Erste Schritte, das Fenster, die Karte und ihre Werkzeuge, die 3D-Ansichten, Mods und Blöcke, Importieren und Exportieren, dann Sichern, Zusammenarbeit, Skripte und Einstellungen. Die Seite **Gelände**, auf der der Knotengenerator lebt, hat [eine eigene Anleitung](terrain-graphs.md). Andere Seiten gehen tiefer:

- [Von WorldPainter kommend](coming-from-worldpainter.md): wo jedes seiner Werkzeuge in Massif zu finden ist, und [seine Skripte](coming-from-worldpainter-scripts.md).
- [Ebenen](layers.md): jede Art von Ebene, ihre Einstellungen und wie die von WorldPainter gelesen werden.
- [Bauwerke und Dörfer](structures.md) und [ein Dorfpaket erstellen](village-packs.md).
- [Eine Minecraft-Welt importieren](import-minecraft.md).
- [Gemeinsam an einer Karte arbeiten](versioning.md).
- [Skripte](scripting.md): die JavaScript-Skripte von WorldPainter und die Lua-API von Massif.
- [MassifScript](massifscript.md), der Geländegraph als Text geschrieben, und [seine Referenz](massifscript-reference.md).
- [Jeder Knoten des Geländegenerator](terrain-nodes.md).
- [Wie Massif innen funktioniert](internals.md).

In der App enthält **Hilfe ▸ Massif-Hilfe** (F1) dieselbe Anleitung in Kurzform, mit Suche.

Ein Hinweis zu den Bildern: Sie werden von der App selbst gerendert (siehe `doc_captures_tests.rs`), im dunklen Thema. Zeilen, die noch mit **📷 Screenshot** markiert sind, nennen ein Bild, das noch nicht aufgenommen wurde, und wo in der App es aufzunehmen ist.

## Erste Schritte {#getting-started}

### Installieren {#install}

Builds für Windows, macOS (Apple Silicon und Intel) und Linux findest du auf der [Release-Seite](https://github.com/M-U-C-K-A/Massif/releases). Lade den für dein System herunter und entpacke ihn.

- **macOS**: Verschiebe **Massif.app** in den Ordner Programme. Die Builds sind nicht signiert: Klicke beim ersten Mal mit der rechten Maustaste auf Massif.app und wähle **Öffnen** (oder führe `xattr -dr com.apple.quarantine Massif.app` im Terminal aus).
- **Windows**: Starte `Massif.exe`. Wenn SmartScreen nachfragt, wähle **Weitere Informationen ▸ Trotzdem ausführen**. Massif braucht kein Installationsprogramm; beim ersten Start registriert es seine Dateisymbole für deinen Benutzer (siehe [Im Finder und im Explorer](#in-the-finder-and-explorer)).
- **Linux**: Starte die Datei `massif` aus dem Archiv.

Massif liest seine Blöcke, Texturen und Bauwerke aus **deinem eigenen Minecraft Java**: Die Installation des Launchers wird von selbst gefunden. Nichts von Minecraft wird mit Massif ausgeliefert. Ohne das Spiel funktioniert Massif trotzdem, mit einfarbigen Flächen statt Texturen; du kannst es unter **Datei ▸ Spiel und Mods…** auf eine Client-JAR verweisen (siehe [Mods und Ressourcenpakete](#mods-and-resource-packs)).

Massif sagt dir, wenn eine neue Version erschienen ist, höchstens einmal am Tag (siehe [Neue Versionen](#new-versions)); es lädt oder installiert selbst nie etwas.

> 📷 **Screenshot:** das Kontextmenü des macOS-Finders auf Massif.app, mit hervorgehobenem **Öffnen** (erster Start eines nicht signierten Builds).

### Deine erste Karte {#your-first-map}

1. Starte Massif. Es öffnet sich auf dem [Startbildschirm](#the-home-screen). Beim allerersten Mal fragt es **Kommen Sie von WorldPainter?**: **Ja** richtet das Fenster wie WorldPainter ein und setzt dessen Tasten; **Nein** behält das eigene Layout von Massif.
2. Wähle **Neue Karte**, gib ihr eine Größe (1.024 × 1.024 Blöcke ist eine gute erste Karte), ein **Gelände** (probiere **Hügel**) und einen **Startwert**, und drücke **Karte erstellen** (oder Enter).
3. Die Karte öffnet sich auf der Seite **Welt**. Wähle **Anheben / Absenken** im Panel **Werkzeuge** und male auf der Karte: Die linke Taste hebt den Boden an, die rechte senkt ihn ab. Das Mausrad ändert die Pinselgröße.
4. Wähle **Gelände malen**, such dir ein Gelände im Panel **Gelände** aus und male es auf. **Bodenbewuchs** und **Objekte** lassen Gras, Blumen und Bäume dort wachsen, wo du sie malst.
5. Sieh es dir in der **3D-Ansicht** an (ziehen zum Drehen, scrollen zum Heranfahren, WASD zum Fliegen).
6. **Datei ▸ Sichern** (⌘S, Ctrl+S unter Windows und Linux) speichert sie als `.massif`-Datei.
7. **Datei ▸ Nach Minecraft exportieren…** (⌘E) schreibt sie in deinen Minecraft-Ordner „saves“. Öffne Minecraft, und die Welt steht in der Einzelspielerliste.

Eine kurze Tour zeigt das Fenster, wenn zum ersten Mal eine Karte offen ist; **Hilfe ▸ Tour starten** zeigt sie erneut.

![Eine neue Hügel-Karte im Arbeitsbereich Layout der Seite Welt, mit Anheben / Absenken in der Hand](images/first-map.png)

### Beispiele {#samples}

Unter den Einstiegen erstellt **Beispiele** eine von drei kleinen Karten (768 Blöcke Seitenlänge), die du sofort erkunden kannst: **Alpenkette**, **Archipel** und **Schwebende Berge**. Keine davon wird mit Massif ausgeliefert: Ein Klick baut die Karte aus der entsprechenden Vorlage des Geländegenerator (ein paar Sekunden), und sie öffnet sich ohne etwas zu sichern, bis du sie änderst.

### Wie es weitergeht {#where-to-go-next}

- Von WorldPainter kommend: [wo jedes seiner Werkzeuge ist](coming-from-worldpainter.md), und **Hilfe ▸ Wo sind meine WorldPainter-Werkzeuge?** in der App.
- Eine Welt hereinholen: eine WorldPainter-`.world`, eine Minecraft-Welt, eine Höhenkarte oder einen realen Ort ([Importieren](#importing)).
- Eine Landschaft aus Knoten bauen: [der Geländegenerator](terrain-graphs.md).

## Der Startbildschirm {#the-home-screen}

Massif öffnet sich auf seinem Startbildschirm, **Was willst du bauen?**. **Hilfe ▸ Startbildschirm** oder ⌘N (Datei ▸ Neue Welt…) führt von einer Karte dorthin zurück, mit **Zurück zu** *der Karte* (Esc) für den Rückweg.

Links stehen die Einstiege:

- **Neue Karte**: die Einstellungen einer neuen Karte in der Mitte (unten).
- **Aus einer Höhenkarte**: ein Graustufenbild aus Gaea, World Machine oder einem Bildbearbeitungsprogramm (16-Bit-PNG, JPEG, OpenEXR, `.r16` oder `.r32`): sein **Maßstab** in Blöcken pro Pixel und die Höhen, für die Schwarz und Weiß stehen (**Schwarz ist Y**, **Weiß ist Y**). Siehe [Höhenkarten](#height-maps).
- **Aus einem realen Ort**: das Relief eines Ortes auf der Erde, im Maßstab deiner Wahl. Siehe [Reale Orte](#real-places).
- **Karte öffnen…**: eine Massif-Karte (`.massif`).
- **Aus WorldPainter importieren…**: eine WorldPainter-Welt (`.world`). Siehe [Importieren](#importing).
- **Eine Minecraft-Welt importieren…**: eine Welt aus Minecraft Java, ihr Ordner oder ihre Regionsdateien (`.mca`). Siehe [Eine Minecraft-Welt importieren](import-minecraft.md).
- **Beispiele**: drei kleine Karten aus Vorlagen (siehe [Beispiele](#samples)).
- **Letzte Karten**: die zuletzt geöffneten Karten, jede mit ihrem Bild und dem Zeitpunkt, zu dem sie geöffnet wurde. Ein Rechtsklick auf eine bietet **Im Finder zeigen** (**Im Explorer zeigen** unter Windows, **Im Ordner zeigen** unter Linux) oder **Aus der Liste entfernen**.
- **Einstellungen** (⌘,) und eine Zeile, die eine neue Version von Massif nennt, wenn eine erschienen ist.

Eine `.massif`, eine `.world` oder eine Höhenkarte, die auf das Fenster gezogen wird, öffnet sich ebenfalls.

Die Einstellungen einer neuen Karte stehen neben einer Vorschau der ganzen Karte, so hoch wie sie selbst (das Kreuz markiert ihre Mitte), die sich bei jeder Änderung neu zeichnet:

- **Benenne deine Karte**.
- **Größe**: Breite × Tiefe in Blöcken, in ganzen Kacheln zu 128 Blöcken, bis 65.536 (262.144 mit **Einstellungen ▸ Experimentell ▸ Größere Karten**, siehe [Einstellungen](#settings)). Gib eine beliebige Zahl ein: Bei Enter oder beim Verlassen des Feldes wird sie zum nächsten Vielfachen, und ein Hinweis sagt es (aus 5000 wird 4.992). Die Kette zwischen den beiden koppelt sie für eine quadratische Karte; klicke darauf, um sie zu trennen. Die Zeile darunter sagt, wie lange man braucht, um die Karte zu Fuß zu durchqueren.
- **Höhe**: die von Minecraft selbst (Y −64 bis 320) oder höher, in ganzen Abschnitten zu 16 Blöcken, bis Y 2.032 und hinab bis −2.032 (höhere Welten bekommen ein Datenpaket, das der Export schreibt).
- **Gelände**: eine Landform (**Flach**, **Flachland**, **Hügel**, **Berge**, **Inseln**) mit ihrer **Relief**-Höhe, der Größe der **Formen** und der Höhe des **Bodens**, oder eine Vorlage **Vom Geländegenerator** (Alpenkette, Kontinente, Archipel…), deren Karte sich dann auf der Seite Gelände mit ihren Knoten öffnet.
- **Automatische Oberfläche** (Gras, Sand, Fels und Schnee nach Höhe und Hangneigung) oder ein einziges Gelände für den ganzen Boden.
- **Wasser**: seine **Stufe**, **Lava** statt Wasser (undurchsichtig und leuchtend, die Ufer verbrannt zu Basalt und Schwarzstein) und **Strände** aus Sand am Wasser entlang.
- **Blöcke**: die Blockpalette, aus der die Gelände bestehen: **Vanilla**, eine Palette eines für diese Karte gelesenen Mods oder eine eigene (siehe [Blockpaletten](#block-palettes)).
- **Startwert**, mit **Anderer Startwert**: Derselbe Startwert ergibt immer dasselbe Land.

**Karte erstellen** (Enter) erstellt sie.

[![Neue Karte auf dem Startbildschirm gewählt, mit Einstellungen für Abmessungen, Gelände und Wasser, einer Live-Vorschau und Karte erstellen.](assets/workspaces/new-map.webp)](assets/workspaces/new-map.webp)

### Die Tour {#the-tour}

Wenn in Massif zum ersten Mal eine Karte offen ist, zeigt eine kurze Tour das
Fenster in sechs Schritten: die Seiten Welt und Gelände, die Werkzeuge, die
Pinsel-Einstellungen, die 2D-Karte, die 3D-Ansicht sowie Sichern und
Exportieren. Jeder Schritt dunkelt das Fenster ab, bis auf den Teil, um den es
geht, und sagt ein paar Worte daneben. **Weiter** und **Zurück** (oder die
Pfeiltasten) führen durch sie; **Tour überspringen** oder Esc beendet sie bei
jedem Schritt. Ist **Nicht mehr anzeigen** angehakt, wie es anfangs ist, kommt
sie nicht von selbst wieder; **Hilfe ▸ Tour starten** zeigt sie erneut (über
einem Beispiel, vom Startbildschirm aus). Massif zeigt sonst keine Tipps oder
Pop-ups. Mit Bewegung reduzieren springt das Licht von einem Teil zum nächsten,
statt zu gleiten.

Davor fragt der allererste Start **Kommen Sie von WorldPainter?** **Ja** öffnet
den Arbeitsbereich WorldPainter (die Karte groß in der Mitte, die Werkzeuge
links, Gelände, Ebenen und Pinsel rechts), setzt die Tastenkürzel von
WorldPainter und zeigt stattdessen eine eigene Tour, acht Schritte von dort, wo
WorldPainter jedes Ding hatte, dorthin, wo Massif es hat, dann was Massif
hinzufügt. **Nein** behält das Layout von Massif und die Tour oben. **Hilfe ▸
Wo sind meine WorldPainter-Werkzeuge?** zeigt diese Tour erneut. [Von
WorldPainter kommend](coming-from-worldpainter.md) enthält die ganze Tabelle.

### Der Hintergrund des Startbildschirms {#the-home-screens-background}

Dahinter liegt der Hintergrund, der unter **Einstellungen ▸ Darstellung ▸ Hintergrund des Startbildschirms** gewählt ist, einer von vier Stilen:

- **Grate**, der Standard: Bergketten aus der Ferne gesehen, eine vor der anderen, unter einem Schein der Akzentfarbe tief rechts, aus geditherten Punkten gemacht. Die Ketten treiben und atmen; der Schein pulsiert. **Palette** färbt den Schein und die Kämme (standardmäßig **Thema**, die Akzentfarbe; **Glut**, **Gletscher**, **Dämmerung**, **Wald**), **Höhe** legt fest, wie hoch die Ketten aufragen (60 bis 140 %), **Glühen** wie stark der Schein ist (0 bis 150 %) und **Bergketten** wie viele es sind (3 bis 8).
- **Wellen**: sanfte Farbbänder, die vom unteren Rand aufsteigen und ineinander verschmelzen. **Palette** (**Thema**, **Flamingo**, der Standard, **Lagune**, **Glut**, **Gletscher**, **Tinte**), **Maßstab**, **Verschmelzen**, **Tempo** und **Richtung**.
- **Pixel**: dieselben Wellen in großen quadratischen Pixeln, mit einer **Pixelgröße**.
- **Prisma**: klare Farbsäulen, die eine **Form** zeichnen (**Kamm**, **Tal**, **Gezeiten**, **Schräge**, **Linse**), von der Seite aus wachsend, die **Richtung** angibt, und sich bewegend, wie **Bewegung** es sagt (**Ausbreiten**, **Sammeln**, **Atmen**), in eigenen Paletten (**Thema**, **Glut**, der Standard, **Ultraviolett**, **Petrol**, **Zitronat**, **Blaue Stunde**).

Die Schrift darüber bleibt immer lesbar: Unter dem Text werden die Farben zur Farbe der Seite hin gedämpft, und über Wellen, Pixel und Prisma stehen die Einstellungen der neuen Karte auf einer festen Fläche. Im hellen Thema werden die Farben zu Pastelltönen; im hohen Kontrast zu ruhigen Grautönen. Der Hintergrund bewegt sich mit höchstens 12 Bildern pro Sekunde, und nur, solange der Startbildschirm vorne ist; mit ausgeschaltetem **Hintergrund animieren** oder mit Bewegung reduzieren steht er still.

![Einstellungen ▸ Darstellung: der Abschnitt Hintergrund des Startbildschirms mit gewählten Wellen und seinem Live-Bild](images/settings-appearance.png)

## Das Fenster {#the-window}

Das Fenster von Massif hat drei **Seiten**, oben links umgeschaltet, jede mit ihren eigenen Arbeitsbereichen, die so bleiben, wie du sie verlassen hast:

- **Welt**: der Karteneditor, in dem du die Karte bemalst und formst. Seine Arbeitsbereiche sind **Layout** (Werkzeuge links, die Karte in der Mitte, 3D-Ansicht, Pinsel, Gelände, Ebenen, Stufen und Info rechts), **Formen** (eine große Karte mit den Pinseln und der 3D-Ansicht), **Malen** (Paletten auf beiden Seiten der Karte), **3D** (die 3D-Ansicht steht im Mittelpunkt), **3D-Formen** (die Welt in 3D mit ihren Werkzeugen), **Karten** (zwei Karten nebeneinander, um Anzeigemodi zu vergleichen), **Minimal** (die Werkzeuge und die Karte) und **WorldPainter** (angeordnet wie WorldPainter).
- **Gelände**: der knotenbasierte Geländegenerator. Sein Arbeitsbereich **Generator** enthält die vier Panels des [Geländegenerator](terrain-graphs.md), des einzigen Generators von Massif: Eine Karte, die mit dem klassischen Graphen früherer Versionen erstellt wurde, öffnet sich mit ihm umgewandelt. Seine Rahmen passen sich ihren Knoten an wie in Blender, Blend, Mix colours und Terrain layers nehmen so viele Eingänge, wie verbunden sind, und der Generator-Ansicht hält sein Relief, die Maskendeckkraft und die Auflösung am Bild griffbereit und seine Kamera in der Karte.
- **Rendern** (Beta): die Karte mit Path-Tracing unter einem echten Himmel, als Bilder gesichert, in den Arbeitsbereichen **Standbild** und **Animation** (siehe [Rendern](#render)).

[![Kommentierter Karteneditor mit einem Pinselabdruck, Biomen, einem Dorf und einer Diorama-Vorschau.](assets/workspaces/map-editor.webp)](assets/workspaces/map-editor.webp)

Der Kreis markiert den Pinselabdruck. Das Diorama rechts zeigt das Dorf im Blockmaßstab. [In voller Größe ansehen](assets/workspaces/map-editor.webp).

**Einstellungen ▸ Darstellung ▸ Größe der Oberfläche**, unter Kompaktmodus,
macht die ganze Oberfläche kleiner oder größer, Text und Bedienelemente
gleichermaßen: 90, 100, 110, 125 oder 150 %. **⌘+** (⌘= auf einer
QWERTY-Tastatur, oder das + des Ziffernblocks) und **⌘−** (Ctrl unter Windows
und Linux) ändern sie von überall aus, auch im Generator-Graph, und **⌘0**
setzt sie auf 100 % zurück; auf einem Mac geht es auch mit **⌃**, das ist die
Windows-Taste einer PC-Tastatur, deren Ctrl als ⌘ wirkt. Während die Tasten sie
ändern, wird die Größe kurz oben rechts im Fenster angezeigt (100 % ist der
Standard); gedrückt gehalten, halten sie bei 50 % und 300 % an. Die Größe
bleibt für den nächsten Start von Massif erhalten.

**Einstellungen ▸ Darstellung ▸ Kompaktmodus**, die erste Einstellung der Seite,
oder **Ansicht ▸ Kompaktmodus** legt den oberen Teil des Fensters für kleine Bildschirme in eine Zeile: Neu, Öffnen, Sichern und Exportieren, die Seiten, die Arbeitsbereiche (seitlich gescrollt, wenn das Fenster schmal ist), dann der Titel der Karte als Menü (Weltinformationen, Sicherungspunkt, Versionen, Sichern unter) und Versionen. Die Lieblingswerkzeuge wandern aus der Leiste ins Panel Werkzeuge, Rückgängig und Wiederholen ins Menü Bearbeiten und auf ⌘Z, und der Hinweis zum Maximieren und Verschieben von Bereichen wandert in den Tooltip der Arbeitsbereiche. Auch die Abstände zwischen den Panels werden schmaler.

### Arbeitsbereiche {#workspaces}

Arbeitsbereiche sind die Reiter oben: Anordnungen von Panels. **+** dupliziert den vorderen; ein Rechtsklick auf einen Reiter **setzt** ihn **zurück** (wie er ausgeliefert wurde, eine Kopie auf das, wovon sie kopiert wurde), dupliziert, benennt oder löscht ihn. **Ansicht ▸ Arbeitsbereiche zurücksetzen** setzt alle in den Auslieferungszustand zurück. Das Layout wird gesichert und kommt beim nächsten Start von Massif wieder.

### Bereiche und die Panelauswahl {#areas-and-the-panel-chooser}

Ein Arbeitsbereich besteht aus **Bereichen**, wie in Blender. Jeder Bereich zeigt ein Panel, und jedes Panel kann in jeden Bereich. Das Symbol vor dem Titel eines Bereichs öffnet die **Panelauswahl**: alle Panels auf einer Seite, in Spalten, mit einer Zeile, die sagt, wofür das Panel unter dem Zeiger da ist und ob ein anderer Bereich es schon zeigt. Ein leerer Bereich zeigt dieselbe Seite.

| Abschnitt | Panels |
|---|---|
| **Ansicht** | **Karte** (die Karte von oben, zum Bemalen und Formen), **Diorama** (Beta: die Karte von oben, wie das Spiel sie zeigt, Block für Block, und ihre Höhlen), **3D-Ansicht** (die ganze Karte in 3D, Block für Block), **3D-Formen** (in 3D bauen, graben und glätten, oder als Spieler darin herumlaufen) |
| **Welt** | **Info** (was unter dem Cursor liegt), **Versionen** (die Sicherungspunkte der Karte: wiederherstellen, öffnen oder vergleichen) |
| **Werkzeuge** | **Werkzeuge** (alle Werkzeuge, eine Zeile pro Thema), **Werkzeug-Einstellungen** (die Optionen des Werkzeugs in der Hand), **Pinsel** (Formen für den Pinsel und Geländestempel), **Eigene Pinsel** (Pinsel aus Graustufenbildern, deine und die von WorldPainter), **Pinsel-Einstellungen** (Größe, Stärke, Drehung und wo der Pinsel malt) |
| **Malen** | **Gelände** (der Block oben auf dem Boden), **Ebenen** (Bodenbedeckungen, Objekte und Geländemischungen), **Pakete** (fertige Bäume, Pflanzen und Blockmischungen), **Blöcke** (alle Blöcke des Spiels und seiner Mods), **Biome** (die des Spiels und seiner Mods), **Stufen** (Stufen, die Fels über dem Boden hinzufügen oder ihn wegschneiden) |
| **Gelände** | **Generator-Graph**, **Generator-Ansicht**, **Knotenbibliothek**, **Knoteneigenschaften** (siehe [den Geländegenerator](terrain-graphs.md)) |
| **Rendern** | **Render-Ansicht**, **Sonne und Himmel**, **Kamera**, **Render-Ausgabe**, **Zeitleiste** |
| **Entwickler** | **Entwickler** (Bilder, Speicher und Prozessor, live): bei eingeschaltetem Einstellungen ▸ Entwickler ▸ Entwicklermodus |

![Die Panelauswahl über einem Bereich geöffnet, alle Abschnitte in Spalten, der Zeiger über Ebenen](images/panel-chooser.png)

### Bereiche anordnen {#arranging-areas}

- Das Menü **⋮** eines Bereichs teilt ihn, verbindet ihn mit seinem Nachbarn, maximiert ihn (Ctrl+Space) oder schließt ihn. Halte Shift gedrückt für eine Schließen-Schaltfläche mit einem Klick.
- Ziehe eine beliebige Ecke eines Bereichs in ihn hinein, um ihn dort zu teilen, wo du loslässt: Der neue Bereich öffnet sich auf der Seite dieser Ecke.
- Ziehe einen Bereich an seinem Titel auf einen anderen, um ihn dorthin zu verschieben (auf einen Rand: daneben), oder auf dessen Mitte, um die beiden zu tauschen. Ziehe an den Lücken zwischen Bereichen, um ihre Größe zu ändern.
- **Lösen** im Menü ⋮ nimmt den Bereich aus dem Layout in ein eigenes Fenster: Verschiebe es irgendwohin, auf einen anderen Bildschirm, ändere seine Größe an den Rändern. **Wieder andocken** in seinem eigenen Menü ⋮, oder das Schließen seines Fensters, setzt ihn neben den größten Bereich zurück. Jedes Panel kann frei schweben, die Karte, die 3D-Ansicht und die Render-Ansicht eingeschlossen; schwebende Panels werden mit ihrem Arbeitsbereich gesichert. Wo das System keine eigenen Fenster bietet (manche Linux-Desktops), steht ein schwebendes Panel stattdessen über dem Layout: Ziehe an seinem Titel, um es zu verschieben, an seiner unteren rechten Ecke, um seine Größe zu ändern, und ziehe seinen Titel mit gedrückter Shift-Taste auf einen Bereich, um es dort anzudocken.
- Jeder Bereich mit einer 3D-Ansicht ist eine eigene Ansicht, mit eigenem Modus, eigenem Wasser und eigener Kamera: Teile einen, um die Karte in zwei Modi nebeneinander zu betrachten.

![Der Bereich Pinsel an seinem Titel über die 3D-Ansicht gezogen, die Ablagezone hervorgehoben](images/area-drag.png)

### Bedienelemente der Panels {#controls-of-the-panels}

Ein Schieberegler ist eine schmale Spur mit ihrem Wert dahinter: Klicke auf die Spur, um dorthin zu springen, ziehe den Regler (Shift: feiner), ziehe den Wert seitwärts, oder klicke darauf, um einen einzutippen. Ein schmaler Bereich Werkzeuge hält jede Werkzeugzeile auf einer Linie, mit dem Namen unter dem Zeiger.

Was Massif im Hintergrund tut (Sichern, Exportieren, die automatischen Werkzeuge über eine ganze Karte), wird unten rechts im Fenster über den Bereichen angezeigt, mit **Abbrechen** für lange Aufgaben. Dort erscheinen auch Meldungen, die dann verblassen.

### Menüs {#menus}

**Massif**, **Datei**, **Bearbeiten**, **Ansicht** und **Hilfe** enthalten alle
Befehle, jeder Eintrag mit seinem Tastenkürzel daneben. Ein Eintrag ist
ausgegraut, wenn er nicht verwendet werden kann: Was auf die Karte wirkt, wartet,
solange der Startbildschirm angezeigt wird, und alles außer Beenden wartet,
solange ein Dialog offen ist oder eine Karte geöffnet wird.

Auf einem Mac stehen sie in der Menüleiste oben am Bildschirm, wie bei jeder
Mac-App, und die obere Leiste des Fensters behält nur ihre Schaltflächen.
**Über Massif**, **Einstellungen…** (⌘,) und **Massif beenden** (⌘Q) stehen im
Menü **Massif**, wo Mac-Apps sie haben, und **Hilfe** bietet die Menüsuche des
Systems. **Hilfe ▸ Dem Discord beitreten…** öffnet [den Discord von
Massif](https://discord.gg/2dP7xJb655) in deinem Browser: Fragen, Karten zum
Herzeigen und `#bug-reports`.
⌘Q fragt zuerst nach, wenn die Karte ungesicherte Änderungen hat. Unter Windows
und Linux stehen die Menüs oben links im Fenster, mit Ctrl statt ⌘, und das
erste, **Massif**, steht für das des Mac: **Über Massif**, **Einstellungen…**
(Ctrl+,), **Nach Updates suchen…** (fragt GitHub sofort, unabhängig von der
täglichen Prüfung, und öffnet Einstellungen ▸ Updates mit der Antwort), dann
**Vollbild** (F11) und **Beenden** (Ctrl+Q), das wie ⌘Q zuerst nachfragt.

Auf einem Mac fragt das Beenden über das Dock (**Beenden** im dortigen Menü von
Massif) oder über den App-Umschalter (⌘Tab, dann Q) wie ⌘Q nach, wobei Massif
dafür nach vorne kommt. Ebenso ein Abmelden, ein Neustart oder ein
Ausschalten, das auf die Antwort wartet: **Sichern** oder **Nicht sichern**,
und es geht weiter, sobald Massif beendet ist; **Abbrechen**, und es hält an,
Massif und seine Karte bleiben, wie sie waren. Der Mac wartet höchstens zwei
Minuten, bevor er das Abmelden aufgibt. Ohne ungesicherte Änderungen wird
Massif sofort beendet.

Die Menüleiste zeigt die Tastenkürzel von Datei, Bearbeiten, Ansicht und Hilfe,
ohne ihre Tasten abzufangen: Diese gehen weiterhin an das Fenster, sodass ⌘Z wie
zuvor in der Karte, in einem Textfeld oder in Bearbeiten ▸ Erze rückgängig
macht, und ⌘C, ⌘V und ⌘A in Textfeldern funktionieren.

Die Menüs enthalten alle Befehle, jeder Eintrag mit seinem Tastenkürzel daneben (⌘ auf einem Mac ist Ctrl unter Windows und Linux):

- **Massif** (das App-Menü des Mac; das erste Menü unter Windows und Linux): **Über Massif**, **Einstellungen…** (⌘,), **Nach Updates suchen…**, **Vollbild** (F11), **Beenden**.
- **Datei**: **Neue Welt…** (⌘N), **Öffnen…** (⌘O), **WorldPainter-Welt importieren…**, **Minecraft-Welt importieren…**, **Massif-Karte zusammenführen…**, **Neue Welt aus Höhenkarte…**, **Neue Welt aus einem realen Ort…**, **Zuletzt geöffnet**; **Sichern** (⌘S), **Sichern unter…**, **Sicherungspunkt…**, **Weltinformationen…**, **Importbericht…** (nach dem Import einer WorldPainter-Welt), **Spiel und Mods…**; **Bild teilen…**, **Höhenkarte exportieren…**, **Region exportieren…**, **Auswahl als Schematic exportieren…**, **Nach Minecraft exportieren…** (⌘E); **Skript ausführen…**; **Paket importieren…**, **Paket exportieren…**.
- **Bearbeiten**: **Rückgängig** und **Wiederholen** (mit Nennung des Schritts), **Alles auswählen**, **Auswahl aufheben**, **Auswahl umkehren**; **Auto-Biom: ganze Karte**, **Auto-Bemalung: ganze Karte…** (fragt nach dem Stil), **Automatische Regeln…**, **Gelände glätten…**, **Schichtdecken zu Boden…**; **Ganze Karte ▸** (Erosion, Thermische Erosion, Flüsse, Seen, Glätten, Schärfen, Terrassen, Schichten, Skalieren und anheben, dann Schneefall… und Höhlen…), **Gelände ersetzen…**, **Relief eines realen Orts…**, **Maske importieren…**, **Referenzbild hinzufügen…**; **Erze…**, **Karte analysieren…**.
- **Ansicht**: das Thema (**Dem System folgen**, **Hell**, **Dunkel**), **Ganze Karte zeigen**, **Anmerkungen anzeigen**, **Arbeitsbereiche zurücksetzen**.
- **Hilfe**: **Massif-Hilfe** (F1), **Tastenkürzel**, **Tour starten**, **Wo sind meine WorldPainter-Werkzeuge?**, **Problem melden …**, **Leistung aufzeichnen…**, **Dem Discord beitreten…**, **Startbildschirm**.

## Die Kartenansicht {#the-map-view}

Das Panel **Karte** zeigt die Karte von oben, zum Bemalen und Formen. Verschiebe sie mit der mittleren Maustaste, Space + Ziehen oder dem Werkzeug **Verschieben**; zoome mit Ctrl + Mausrad (auf einem Mac auch ⌘ + Mausrad) oder durch Aufziehen auf dem Trackpad; **Ansicht ▸ Ganze Karte zeigen** zeigt sie vollständig. Das Mausrad allein ändert die Pinselgröße, wie in WorldPainter (siehe [Steuerung](#controls), um das zu ändern). Die Fußzeile nennt die Koordinaten und die Höhe unter dem Zeiger, ihre Regionsdatei und den Zoom.

![Die Kopfzeile des Panels Karte: seine Anzeigemodi und Überlagerungsschaltflächen](images/map-header.png)

### Anzeigemodi und Überlagerungen {#display-modes-and-overlays}

Die Kopfzeile der Karte wählt, was sie zeigt:

- **Gelände**: jede Säule in der Farbe ihres Geländes, schattiert nach dem Relief.
- **Höhe**: die Höhen in einer Farbskala.
- **Hang**: wie steil der Boden ist, so gemessen wie vom Hangfilter des Pinsels.
- **Biom**: das Biom jeder Säule, gemalt oder automatisch.
- **Relief**: das Land schattiert wie auf einer Reliefkarte.
- **Echtfarben**: die Karte, wie sie im Spiel aussehen wird (siehe [Echtfarben](#true-colour)).

Wird **Biom malen** gewählt, zeigt die Karte den Modus Biom, bei **Gelände malen** den Modus Gelände, und die Ansicht kehrt zurück, wenn du das Werkzeug wechselst; **Einstellungen ▸ Darstellung ▸ Kartenansicht mit dem Werkzeug wechseln** schaltet das ab.

Die Kopfzeile der 2D-Karte wählt, was sie zeigt (Gelände, Höhe, Hang, Biom,
Relief, Echtfarben), und was darüber liegt: Höhenlinien, **Block steps** und das Raster
der Chunks (16 Blöcke), Kacheln (128 Blöcke) und Regionsdateien (512 Blöcke).
Die Grenzen der Regionsdateien sind die kräftigen Linien, jede Region in ihrer
Ecke so benannt, wie das Spiel ihre Datei nennt (`r.1.-2.mca`), und die
Fußzeile der Karte nennt zusätzlich die Region der Säule unter dem Zeiger: was
man wissen muss, um Karten Region für Region zusammenzuführen.

Die **Höhenlinien** werden wie in WorldPainter gezeichnet: alle 10 Blöcke eine
durchgezogene dunkle Linie und auf halbem Weg dazwischen eine feinere, blassere.
Der Pfeil neben ihrer Schaltfläche (oder ein Rechtsklick darauf) stellt sie
ein: den **Abstand** (5, 10, 20, 50 oder eine beliebige Zahl von Blöcken), ihre
**Stärke**, Linien in **Schwarz** oder **Weiß** (Weiß liest sich besser auf
dunklem Boden, den Schatten des Modus Relief), Kanten **Scharf** (eine Linie
auf den Blöcken, wo die Höhe eine Stufe kreuzt) oder **Glätten** (weich, der
Form des Bodens folgend), und **Feine Linien dazwischen**. Herausgezoomt
wächst der Abstand auf ein rundes Vielfaches des eingestellten (20, 50,
100…), damit die Linien nie ineinanderlaufen, und die feinen Linien erscheinen
nur, wo Platz für sie ist. Im hohen Kontrast werden die Linien in voller Stärke
gezeichnet. Die Einstellungen gelten für jede Karte.

Mit eingeschaltetem **Block steps**, dem Standard, wird die Karte aus der Nähe
(ein Pixel oder mehr pro Block) nach der Höhe des obersten Blocks jeder Säule
schattiert, wie die Karten des Spiels selbst: Jeder Block wird mit seinem
Nachbarn auf der Seite verglichen, von der das Licht kommt, sodass eine Stufe
von einem Block eine scharfe, einen Block breite Linie ist, beleuchtet, wo sie
zum Licht zeigt, und im Schatten an ihrem Fuß, und die Höhenlinien folgen den
Blöcken. Ausgeschaltet folgt die Schattierung der glatten Höhe, auf die der
Boden geformt wurde, weicher und ohne die Stufen. Etwas weiter draußen, wo ein
Pixel 2 × 2 oder 4 × 4 Blöcke umfasst, ist das Licht der Hänge das glatte, und
jede Stufe zeichnet noch ihre Linie darüber, dünner und blasser, je weiter man
herauszoomt; noch weiter draußen, wo ein Pixel 8 Blöcke oder mehr umfasst, sind
beide die glatte Schattierung.

### Info {#info}

Das Panel **Info** (Welt) ist das von WorldPainter: Es zeigt, was unter dem
Cursor liegt, auf der 2D-Karte oder in der 3D-Ansicht, und folgt ihm, wenn er
sich bewegt, in vier Teilen. **Position**: die Koordinaten der Säule, ihr Chunk
und ihre Regionsdatei, die Stufen, die sie enthalten, und ob die Auswahl sie
einschließt. **Boden**: ihre Höhe (der Block, auf dem man steht), das Wasser
darüber und wie tief, ihr Gelände und ihr Biom (gemalt, oder bei automatisch
das, welches das Land verlangt). **Ebenen hier**: jede dort gemalte Ebene —
ihre Bodenbedeckung, ihre Baum- oder Objektebene und die unter den Bäumen, ihre
Baumgröße, ihre unterirdischen Taschen, ihre geglätteten Stufen, die
kombinierten Ebenen, die sie gemalt haben könnten, und ihre Anmerkungen — jede
in ihrer Farbe, mit ihrer Stärke, wo sie eine hat (der Anteil der Säulen, auf
denen eine Bedeckung wächst, der Felder, in denen ein Baum steht, des Felses,
den die Taschen einnehmen). **Messen**: die Ergebnisse des
[Werkzeugs Messen](#measure), solange es eine Messung gibt.

![Das Panel Info liest die Säule unter dem Zeiger](images/info-panel.png)

Die eigenen Angaben der Welt — ihr Name, Startwert, Meeresspiegel, Spawn und
Blockpalette, die Größe der Karte, der Speicher, den sie belegt, und der Cache
der Karte, ihre Datei — stehen unter **Datei ▸ Weltinformationen…**.

**Hilfe ▸ Massif-Hilfe** (F1) öffnet die Hilfe: jeder Teil von Massif, Thema für
Thema, mit Suche, und die Tastenkürzel.

### Referenzbilder {#reference-images}

Ein Referenzbild ist ein Bild, das über oder unter die 2D-Karte gelegt wird, um
es nachzuzeichnen, wie das Overlay von WorldPainter: ein Plan, eine Skizze, eine
echte Karte. Es wird nur angezeigt: Es verändert nie das Land und wird nie
exportiert. **Bearbeiten ▸ Referenzbild hinzufügen…**, oder ein auf die Karte
gezogenes Bild (PNG, JPEG, WebP, BMP, TIFF oder GIF), fügt eines dort hinzu, wo
es landet; ein Bild, das größer als die Karte ist, wird auf sie eingepasst,
andere bekommen einen Block pro Pixel.

![Ein Plan mit halber Deckkraft über die Karte gelegt, seine Griffe beim Platzieren sichtbar](images/reference-image.png)

Die Bildschaltfläche in der Kopfzeile der Karte listet sie auf, jedes mit einem
Auge zum Ein- und Ausblenden und einem Schloss, um es an Ort und Stelle zu
halten; klicke auf eines für seine Einstellungen: **Über der Karte** oder
**Darunter** (das schattierte Relief blendet dann darüber aus, so weit das Bild
deckend ist), **Deckkraft**, seine **Mitte**, sein **Maßstab** in Blöcken pro
Pixel und seine **Drehung**, eingetippt. Die Bilder sind passiv: Klicks und
Striche gehen an das Werkzeug in der Hand, egal was darunter liegt. Mit dem
Werkzeug **Verschieben**, oder nach **Platzierung bearbeiten** in seinem Menü
(bis zur Schaltfläche **Fertig** oben auf der Karte, oder `Esc`), ziehst du ein
Bild, um es zu verschieben, eine Ecke, um es zu skalieren (die gegenüberliegende
Ecke bleibt), und den Knauf darüber, um es zu drehen (Shift: in 15°-Schritten);
mit Verschieben bewegt das Ziehen der Karte abseits der Bilder weiterhin die
Ansicht. Es kann mehrere geben. Sie werden über den Pfad ihrer Dateien mit der
Karte gesichert und neben der Karte wiedergefunden, wenn die Karte und ihre
Bilder zusammen umziehen. Jedes wird einmal gelesen und mit Mipmaps auf der
Grafikkarte gehalten, verkleinert ab 8.192 Pixeln Seitenlänge: Ein großes Bild
kostet bei keinem Zoom etwas pro Bild.

## Die Werkzeuge {#the-tools}

Das Panel **Werkzeuge** enthält alle Werkzeuge der Seite Welt, eine Zeile pro Thema. Fahre mit dem Zeiger über eines, um seine Karte zu sehen: eine kleine Animation dessen, was es tut, dann jede Geste und Taste. Die linke Taste benutzt ein Werkzeug, die rechte tut das Gegenteil (absenken, radieren, wegnehmen). Werkzeug-Einstellungen zeigt die Optionen des Werkzeugs in der Hand, Pinsel-Einstellungen seinen Pinsel. Die Tasten sind die ab Werk; **Einstellungen ▸ Tastatur** ändert sie (siehe [Steuerung](#controls)).

| Gruppe | Werkzeug | Was es tut |
|---|---|---|
| **Gelände formen** | **Anheben / Absenken** (⌥H) | Den Boden anheben; rechte Taste: absenken. Siehe [Das Land formen](#sculpting-the-land). |
| | **Glätten** | Den Boden glätten. |
| | **Ebnen** | Auf die Höhe einebnen, an der der Strich beginnt. |
| | **Höhe setzen** | Den Boden auf die Zielhöhe bringen. |
| | **Aufrauen** | Den Boden aufrauen; rechte Taste: glatter. |
| | **Straße** | Punkte anklicken: Eine Straße läuft durch sie, Enter baut sie. Siehe [Straßen](#roads). |
| **Malen** | **Gelände malen** (⌥P) | Ein Gelände malen, oder mehrere, durch ein Rauschen gemischt; rechte Taste: zurück zum eigenen Gelände der Karte. Siehe [Gelände malen](#painting-terrain). |
| | **Verlaufspinsel** | Über den Rand zwischen zwei Geländen malen: Sie gehen über die Bänder des Verlaufs ineinander über. |
| | **Biom malen** | Ein Biom malen; rechte Taste: zurück auf automatisch. |
| | **Auto-Bemalung** | Malen, was das Land verlangt: Fels an Klippen, Sand an Ufern… Siehe [Automatische Biome und Bemalung](#automatic-biomes-and-paint). |
| | **Auto-Biom** | Das Biom setzen, das das Land verlangt: Strand, Wald, Gipfel… |
| | **Anmerkungen** | Die Karte farbig markieren, um sie zu planen: nie exportiert. Siehe [Anmerkungen](#annotations). |
| **Auswählen** | **Rechteckauswahl**, **Ellipsenauswahl**, **Lasso-Auswahl**, **Auswahlpinsel** | Den Teil der Karte markieren, den die anderen Werkzeuge ändern. Siehe [Auswahlen](#selections). |
| **Deko** | **Bodenbewuchs** | Malen, was wächst: Gras, Blumen, Schnee… Siehe [Bodenbedeckungen](#ground-covers). |
| | **Objekte** | Malen, wo Objekte stehen: Bäume, Felsen… Siehe [Eigene Objekte](#custom-objects). |
| | **Baumgrößen** | Markieren, wo Büsche, kleine, mittlere oder große Bäume wachsen. Siehe [Ebenen](#layers). |
| | **Unterirdische Taschen** | Taschen aus anderen Blöcken in den Fels unter dem Boden malen. |
| | **Glättung** | Malen, wo Gelände glätten die Oberseite des Landes aus Teilblöcken baut, oder wo nicht. |
| | **Kombinierte Ebene** | Mehrere Ebenen auf einmal malen: ein Gelände, ein Biom, eine Bedeckung, Bäume, Taschen. |
| | **Bauwerke** | Dörfer und die Bauwerke des Spiels, mit einem Klick platziert. Siehe [Bauwerke und Dörfer](#structures-and-villages). |
| | **Gebäude** | Ein einzelnes Gebäude eines Dorfes, aus einem Paket platziert: auswählen, verschieben, drehen, austauschen. |
| **Wasser** | **Wasserpinsel** | Wasser unter den Pinsel legen; rechte Taste: es entfernen. Siehe [Wasser](#water). |
| | **Fluten** (⌥F mit den WorldPainter-Tasten) | Ein Becken mit Wasser füllen; auf Wasser: es um einen Block anheben; rechte Taste: absenken; Shift: ablassen. |
| | **Fluss** | Eine Quelle anklicken: Das Wasser findet seinen Weg nach unten. Siehe [Flüsse](#rivers). |
| **Untergrund** | **Schicht** | Die Karte Schicht für Schicht bearbeiten, in einer Höhe geschnitten (Page Up, Page Down). Siehe [Höhlen](#caves). |
| | **Höhlen** | Malen, wo eine Höhlenebene ihre Höhlen gräbt. |
| | **Biom nach Höhe** | Ein beliebiges Biom zwischen zwei Höhen malen (üppige Höhlen, Tropfsteinhöhlen, die Tiefe Finsternis), oder über dem Boden, ihm folgend. |
| **Stufen** | **Platte stempeln**, **Platte löschen** | Fels zur aktiven Stufe hinzufügen oder ihn löschen. Siehe [Stufen](#levels). |
| **Navigieren** | **Verschieben** | Die Karte bewegen (auch: mittlere Maustaste, Space). |
| | **Pipette** (⌥Y) | Aufnehmen, was unter dem Cursor liegt, um damit zu malen. Siehe [Die Pipette](#the-eyedropper). |
| | **Messen** | Die Länge, Höhen und Steigungen einer Linie messen, oder die Größe, das Volumen und die Bedeckung einer Fläche. Siehe [Messen](#measure). |
| | **Reichweite** | Ringe um den Zeiger: wie weit Spieler in einer bestimmten Zeit kommen. Siehe [Reichweite](#travel-range). |
| | **Spawnpunkt** | Festlegen, wo Spieler in der Welt erscheinen. Siehe [Der Spawnpunkt](#the-spawn-point). |

Die in dieser Version neuen Werkzeuge sind im Panel markiert, bis du sie zum ersten Mal ausprobierst. Im Panel **3D-Formen** funktionieren dieselben Werkzeuge in 3D, mit drei eigenen: **Formen**, **Graben** und **Glätten** (siehe [3D-Formen](#3d-sculpt)).

![Das Panel Werkzeuge, der Zeiger über Verlaufspinsel und seiner Karte](images/tools-panel.png)

### Karten {#cards}

Fährst du mit dem Zeiger über ein Werkzeug, erscheint seine Karte: eine kleine,
sich wiederholende Animation des Werkzeugs bei der Arbeit auf einem Stück Land,
gezeichnet wie die Karte — ein Hügel, der unter dem Pinsel wächst, Blumen, die
sich ausbreiten, Bäume, die dort wachsen, wo sie gemalt werden, ein Fluss, der
Punkt für Punkt angelegt und gegraben wird, Wasser, das in einem Becken steigt —,
dann was es tut, was jede Geste und Taste damit bewirkt, und eine Anmerkung.
Die Karte eines Pinsels zeigt das Land, das er anhebt, schattiert und mit
Höhenlinien auf einem Block Boden, langsam von einer Seite zur anderen drehend,
damit seine Form leicht zu erkennen ist. (Wie im WorldPainter-Fork des
Benutzers, aus dem diese Karten stammen.)

## Pinsel {#brushes}

Pinsel funktionieren wie in WorldPainter. Ein Pinsel hat eine Form (einer der
zwölf eingebauten Pinsel, ein Geländestempel oder ein Bild), einen Radius, eine
Stärke und eine Drehung:

![Pinsel-Einstellungen mit eingeschalteten Höhengrenzen: der seitliche Schnitt durch die Karte zeigt das Band, auf das der Pinsel wirkt](images/brushes.png)

- **Built-in brushes**: Kreis oder Quadrat mit einem Profil Constant, Linear,
  Sine, Plateau, Spike oder Dome.
- **Terrain stamps**: generierte Höhenkarten-Pinsel für Landformen; benutze sie
  mit Anheben, um einen Gipfel zu stempeln, mit Absenken, um ein Tal zu graben.
- **Custom brushes**: Graustufenbilder (Weiß malt, Schwarz nicht), über den
  Pinsel gestreckt. Massif liest seinen eigenen Ordner `brushes` (jeder
  Unterordner ist eine Gruppe) und die Pinselordner von WorldPainter, an Ort
  und Stelle.

Pinseloperationen laufen Kachel für Kachel parallel, sodass selbst ein Pinsel
von 8.000 Blöcken Durchmesser flüssig bleibt und wenig Speicher braucht.

Der Umriss auf der Karte ist exakt: Hineingezoomt folgt er den Blöcken, die der
Pinsel ändern wird, Block für Block; herausgezoomt wird ein eigener Pinsel über
jedes Pixel seines Bildes umrissen. Innen zeigt der Pinsel, wie stark er
drückt: Die Karte ist heller, wo er stärker drückt, mit einer Linie dort, wo
seine Stärke ein Viertel, die Hälfte und drei Viertel beträgt — die Ringe eines
weichen runden Pinsels, die Gipfel eines Geländestempels.

**Brush options** (in den Pinsel-Einstellungen) begrenzen, wo jeder Pinsel
wirkt, nach dem, was die Karte zeigt:

- **Höhengrenzen**: auf oder über, auf oder unter, zwischen oder außerhalb von
  zwei Höhen, wahlweise über 4 Blöcke auslaufend. Ein Bild zeigt die Karte von
  der Seite, von West nach Ost durch ihren höchsten Punkt geschnitten, mit dem
  Meer in Blau und den Höhen auf einer Skala daneben: Das Land in den Höhen,
  auf die der Pinsel wirkt, zwischen den Linien der Grenzen, ist in der
  Akzentfarbe. Jede Grenze ist eine waagerechte Linie, nach oben oder unten
  gezogen (Shift: fein) oder eingetippt. Darunter steht der Anteil der Karte,
  auf den der Pinsel wirkt.
- **Nur auf / außer auf**: Gelände, Biome, Wasser oder trockenes Land, und
  Ebenen: Bodenbedeckungen (Farne, hohes Gras, Frost…), Baum- und Objektebenen,
  die Ebenen unter den Bäumen, unterirdische Taschen und Anmerkungen. Wie in
  WorldPainter verlangt **nur auf** alle aufgeführten Arten zugleich: Eine
  Bodenbedeckung und ein Gelände (Wiesenschwingel und Erde) bedeuten diese
  Bedeckung auf diesem Gelände, nirgends sonst; zwei derselben Art, die sich
  keine Säule teilen können (zwei Gelände, zwei Biome, zwei Bodenbedeckungen),
  bedeuten eines von beiden. **außer auf** hält sich von allem fern, was es
  aufführt. **Hinzufügen**
  öffnet eine durchsuchbare Liste, nach Name oder Art, auf drei Weisen sortiert:
  **Auf der Karte** (was die Karte enthält zuerst, dann der Rest), **Zuletzt**
  (worauf die Filter zuletzt gesetzt waren, zuerst) oder **A–Z**. Die
  **Pipette** daneben nimmt auf der Karte auf, wie „select on map“ in
  WorldPainter: Klicke darauf, dann auf eine Stelle der 2D-Karte oder der
  3D-Ansicht; was dort ist — sein Gelände, Biom, Wasser oder Land und jede
  Ebene — erscheint am Zeiger, und das angeklickte wird zum Filter. Sie wirkt
  einmalig: Danach ist der Pinsel wieder in der Hand, und Esc legt die Pipette
  weg.
- **Hang**: über oder unter einem Winkel. Hänge sind die Neigung des Hangs als
  Ganzes (eine über 9 × 9 Säulen angepasste Ebene), nicht die Stufen zwischen
  einzelnen Blöcken; der Modus Hang der Karte und der 3D-Ansichten verwendet
  dasselbe Maß (in 3D nehmen auch die Wände einer Säule ihre Farbe an, wie in
  Höhe und Biom).
- **Ausrichtung**: nur die Hänge, die in eine bestimmte Richtung zeigen, plus
  oder minus einen Winkel — die Seite, die die Sonne beleuchtet, die Seite im
  Schatten. Ein Kompass legt die Richtung fest (Norden oben, wie auf der Karte);
  **Sonne** und **Schatten** übernehmen sie vom Licht der Karte. Ebener Boden
  zeigt nirgendwohin. Schnee auf den Nordhängen, Moos im Schatten, gebleichter
  Fels in der Sonne: je ein Strich.
- **Krümmung**: Mulden oder Buckel, tiefer als eine Anzahl von Blöcken
  gegenüber den Säulen ringsum.

Die Optionen werden in Quadraten von 4 × 4 Kacheln parallel gelesen, jedes mit
dem Ring von Säulen darum, den seine Tests brauchen, sodass ein Pinsel jeder
Größe wenig Speicher braucht; Hänge werden aus Summen entlang der Zeilen, dann
die Spalten hinab angepasst, ein paar Additionen pro Säule statt der 81 des
Quadrats.

### Bleistift {#pencil}

**Bleistift** (Pinsel-Einstellungen) zeichnet wie der Bleistift von WorldPainter:
eine harte Linie in voller Stärke, die der Maus Block für Block folgt, ohne
Lücke, egal wie schnell sie sich bewegt, mit welchem Werkzeug auch immer in der
Hand — Gelände, eine Ebene, ein Biom, die Höhe. Einen Block breit, verbinden
sich ihre Blöcke über ihre Seiten, nie nur über eine Ecke (eine „durchgehende“
Linie, wie Straßen und Mauern sie brauchen); **Breite** macht sie 3, 5 oder
mehr Blöcke breit.

Das Mausrad ändert die Pinselgröße; **Alt** und das Mausrad drehen ihn, wie in
WorldPainter (auf einem Mac auch ⌘ und das Mausrad, sonst Ctrl + Shift), 5° pro
Raste, 1° mit Shift; Ctrl und das Mausrad zoomen die Karte.

## Auswahlen {#selections}

Wie in WorldPainter und Bildbearbeitungsprogrammen markiert eine Auswahl den
Teil der Karte, den die Werkzeuge ändern. Die Zeile **Auswählen** des Panels
Werkzeuge enthält vier Werkzeuge:

![Eine Lasso-Auswahl um einen Hügel gezogen, die Einstellungen der Auswahlwerkzeuge neben der Karte](images/select-tools.png)

- **Rechteckauswahl** und **Ellipsenauswahl**: über die Karte ziehen.
- **Lasso-Auswahl**: um einen Bereich herum zeichnen; beim Loslassen wird er
  geschlossen.
- **Auswahlpinsel**: die Auswahl mit dem aktuellen Pinsel malen; die rechte
  Taste (oder Alt) nimmt aus ihr heraus. Die weiche Kante des Pinsels lässt
  aus, was er malt.

Shift oder ⌘ (Ctrl unter Windows und Linux) beim Ziehen fügt die Form der
Auswahl hinzu, Alt oder die rechte Taste nimmt sie heraus, beide zusammen
behalten nur, was beide enthalten. Ohne Taste tut die Form, was die
Schaltflächen **Neu · Hinzufügen · Subtrahieren · Schnittmenge** der
Werkzeug-Einstellungen sagen (standardmäßig Neu). Um die Auswahl aufzuheben,
klicke mit der rechten Maustaste auf die Karte, drücke Esc oder drücke
**Aufheben** neben diesen Schaltflächen (auch ⌘D); im Modus Neu hebt sie auch
ein Klick ohne Ziehen auf. Esc verwirft zuerst eine Form, die gerade gezeichnet
wird. Die Tasten zum Hinzufügen und Herausnehmen lassen sich unter
Einstellungen ▸ Tastatur ändern.

Sobald etwas ausgewählt ist, hält sich alles, was die Karte bearbeitet, daran:
jeder Pinsel (Formen, Malen, Bedeckungen, Objekte, Wasser, Stufen, die
3D-Werkzeuge auf der Karte benutzt), die Flutfüllung (sie hält am Rand der
Auswahl an), **Auto-Biom** und **Auto-Bemalung** über die ganze Karte, die
Rausch-Bemalung über die ganze Karte und **Bearbeiten ▸ Ganze Karte** (Erosion,
Flüsse, Terrassen…). Außerhalb ändert sich nichts; ein Strich ganz außerhalb
bewirkt überhaupt nichts, und ein kurzer Hinweis unten im Fenster sagt das
einmal pro Strich, zusammen damit, wie man wieder überall wirkt (Esc mit einem
Auswahlwerkzeug, oder Bearbeiten ▸ Auswahl aufheben).

**Feathering.** Eine Auswahl gewichtet jede Säule von ganz drin bis ganz
draußen. **Weiche Kante** in den Werkzeug-Einstellungen lässt neue Formen über
so viele Blöcke auf beiden Seiten ihres Randes auslaufen (bis 64), und
**Kante weich machen** macht die bestehende Auswahl weicher. Ein Pinsel wirkt
auf einen weichen Rand so stark, wie dessen Gewicht sagt: Anheben um 10 Blöcke
hebt die Mitte des Randes um etwa 5 an. Bemalung, die einen Wert setzt (ein
Gelände, ein Biom), setzt ihn auf diesen Anteil der Säulen, verstreut.

**Auswählen nach** wählt Säulen über die ganze Karte, so wie die Pinselfilter
sie lesen: ein Gelände (das in Gelände oder Blöcke gewählte), ein Band von
Höhen oder Hänge steiler oder flacher als ein Winkel. Es verbindet sich mit der
Auswahl so, wie die Modusschaltflächen sagen, sodass „das Gras zwischen 70 und
90“ eine Auswahl nach Gelände ist, dann eine nach Höhe mit Schnittmenge.

**Alle**, **Umkehren** und **Auswahl aufheben** stehen in den
Werkzeug-Einstellungen und im Menü Bearbeiten (⌘A, ⇧⌘I, ⌘D; Ctrl unter Windows
und Linux). Jede Änderung der Auswahl ist ein Schritt zum Rückgängigmachen.

Die Karte zeigt die Auswahl als gestrichelten Umriss, dessen Striche wandern;
mit Einstellungen ▸ Bedienungshilfen ▸ Bewegung reduzieren stehen sie still.
Die Auswahl wird in der `.massif`-Datei gesichert, in einem Abschnitt, den
ältere Versionen überspringen. **Exportieren** bietet **Nur die Auswahl** an,
wenn es eine gibt: Nur die Kacheln von 128 × 128 Blöcken, die die Auswahl
berührt, werden geschrieben, und Spieler erscheinen darin, ein schneller Weg,
einen Teil einer großen Karte im Spiel auszuprobieren.

## Das Land formen {#sculpting-the-land}

Die Gruppe **Gelände formen** gestaltet die Höhe des Bodens, mit dem in **Pinsel** gewählten und in **Pinsel-Einstellungen** eingestellten Pinsel:

- **Anheben / Absenken**: Die linke Taste hebt den Boden unter dem Pinsel an, die rechte senkt ihn ab, nach Stärke und Form des Pinsels. Mit einem Geländestempel aus dem Panel Pinsel stempelt ein Klick einen Gipfel (oder gräbt mit der rechten Taste ein Tal).
- **Glätten**: gleicht den Boden aus, Block für Block. Seine Stärke und wie weit es reicht, stehen in den Werkzeug-Einstellungen.
- **Ebnen**: ebnet das Land auf die Höhe ein, an der der Strich beginnt (unten).
- **Höhe setzen**: bringt den Boden auf die **Target height** der Werkzeug-Einstellungen (die Pipette daneben nimmt die Höhe unter dem Cursor auf).
- **Aufrauen**: raut den Boden auf; die rechte Taste glättet ihn.
- **Straße**: eine ins Land eingearbeitete Straße (siehe [Straßen](#roads)).

Jeder Strich ist ein Schritt zum Rückgängigmachen. Pinsel laufen Kachel für Kachel parallel, sodass ein Pinsel von Tausenden Blöcken Durchmesser flüssig bleibt. Dieselben Werkzeuge formen in 3D im Panel 3D-Formen, wo Anheben / Absenken die Oberfläche entlang ihres Hangs zu Überhängen hinausschiebt (siehe [3D-Formen](#3d-sculpt)).

[![Anheben / Absenken mit dem Umriss eines eigenen Pinsels auf dem Gelände, seine Höhenkarte rechts sichtbar.](assets/workspaces/raise-lower.webp)](assets/workspaces/raise-lower.webp)

Ist **Anheben / Absenken** gewählt, zeigt der weiße Umriss den Pinselabdruck. Halte die linke Maustaste gedrückt, um den Boden anzuheben, oder die rechte, um ihn abzusenken.

### Ebnen {#flatten}

Ebnen ebnet das Land auf die Höhe ein, an der der Strich beginnt, wie in
WorldPainter. Seine Optionen in den Werkzeug-Einstellungen:

- **Beide Richtungen** (der Standard) hebt an, was unter der Höhe liegt, und
  senkt ab, was darüber liegt.
- **Nur anheben** füllt die Mulden bis zur Höhe auf und lässt das Land
  darüber, wie es ist; **Nur absenken** schneidet das Land über der Höhe ab und
  lässt die Mulden.
- **Thema anwenden** bemalt das Land, das es einebnet, neu mit dem Gelände,
  das seine neue Höhe verlangt (Sand am Meer, Gras, Fels und Schnee weiter
  oben), wie es Gelände malen mit Alt tut.

## Gelände malen {#painting-terrain}

Ein **Gelände** ist das, woraus die Oberseite des Bodens besteht: Gras, Sand, Stein, eine Mischung von Blöcken oder ein beliebiger Block des Spiels oder eines Mods. **Gelände malen** malt eines. Die Werkzeug-Einstellungen legen fest, wie:

- **Ein Gelände**: das oben in seinen Einstellungen angezeigte, dort gewählt, im Panel **Gelände**, im Panel **Blöcke** oder mit Alt-Klick auf der Karte.
- **Rauschen**: mehrere Gelände oder Blöcke auf einmal, durch ein Rauschen gemischt (siehe [Rausch-Bemalung](#noise-painting)).
- **Zonen**: Jede Säule bekommt das Gelände, das ihre Höhe, ihr Hang und ihr Wasser verlangen (unten).
- **Verlauf**: Gelände, über eine Grenze hinweg ineinander übergehend (siehe den Verlaufspinsel unten).

Die rechte Taste bringt den Boden zum eigenen Gelände der Karte zurück. **Biom malen** malt auf dieselbe Weise ein Biom aus dem Panel **Biome**, seine rechte Taste zurück auf automatisch.

![Der Arbeitsbereich Malen mit Gelände malen in der Hand](images/painting-workspace.png)

### Das Gelände wählen {#picking-the-terrain}

Das Gelände, das Gelände malen aufträgt, wird oben in seinen
Werkzeug-Einstellungen mit seinem Bild angezeigt: Ein Klick darauf öffnet eine
durchsuchbare Liste, die zuletzt gewählten Gelände zuerst, dann die Gelände der
Karte, dann jeder ganze Block des Spiels (ein Block wird zu einem Gelände der
Karte, wenn er zum ersten Mal gewählt wird). Die Panels Gelände und Blöcke
wählen es ebenfalls, und Alt-Klick nimmt das unter dem Cursor auf der Karte.

**The Terrain panel's categories are yours.** Seine Gelände sind nach Kategorie
aufgeführt (Grass & Soil, Stein, die Importierten einer WorldPainter-Welt…),
jede mit einem Klick auf ihren Titel ein- und ausklappbar. Ziehe ein Gelände
auf eine andere Kategorie, oder Rechtsklick darauf ▸ **Verschieben nach**, um es
dort einzuordnen, oder in eine **Neue Kategorie…**, die gleich benannt wird.
Rechtsklicke auf eine Kategorie, um sie umzubenennen (oder doppelklicke auf
ihren Titel), sie nach oben oder unten zu verschieben, ihre Gelände
auszublenden oder sie zu löschen (ihre Gelände kommen nach Other; keines wird
entfernt). **Aus der Liste ausblenden** nimmt ein Gelände aus den Listen, ohne
die Karte anzurühren: Es wird unter **Ausgeblendet** aufgeführt, am Ende, wo
**In der Liste zeigen** es zurückholt. Ziehe ein Gelände auf ein anderes, um es
davor oder dahinter zu setzen (je nach der Hälfte, auf der es losgelassen wird;
eine Linie in der Akzentfarbe zeigt, wo), in seiner Kategorie oder einer
anderen, als ein Schritt zum Rückgängigmachen; die Reihenfolge ändert nur die
Listen, nie den Export. Rechtsklick auf ein Gelände ▸ **Kartenfarbe**, um seine
Farbe auf der 2D-Karte und in seinen Farbfeldern zu wählen; **Auto** gibt ihm
seine eigene Farbe zurück, aus seinen Blöcken. Die Karte behält ihre
Kategorien, deren Reihenfolge, die Reihenfolge und Farben der Gelände und die
ausgeblendeten Gelände.

**Terrain settings.** Rechtsklick auf ein Gelände ▸ **Einstellungen…** (oder ein
Doppelklick darauf) öffnet seine Einstellungen, wie der Dialog Custom Material
von WorldPainter, für jedes Gelände, auch die, die eine WorldPainter-Welt
mitgebracht hat: sein **Name**, seine **Kartenfarbe** und wie sich die Blöcke
seiner Oberfläche mischen — **Rauschen** (jeder Block für sich, nach seiner
Anzahl), **Flecken** (der häufigste Block ringsum, jeder andere in gerundeten
Flecken, so viele, wie seine Anzahl verlangt; **Fleckengröße** in Blöcken,
**Variation**, um sie hier größer und dort kleiner zu machen, **Rauheit**, um
ihre Ränder auszufransen) oder **Ebenen** (Bänder nach Höhe, jeder Block so
viele Blöcke dick wie seine Anzahl, ab Y 0; **Wiederholen** sie, geneigt um
einen **X-Winkel** und einen **Z-Winkel**) — und die **Tiefe** der Oberfläche.
Darunter seine Blöcke mit ihrer **Anzahl** (ihrer **Dicke** bei Ebenen) und
ihrem Anteil; ✕ nimmt einen heraus, und eine Block-ID oder eine Suche in den
Blöcken des Spiels und der Mods fügt einen hinzu. Die **Vorschau** zeigt die
Mischung von oben und von der Seite, während du sie änderst. **Anwenden** setzt
das Gelände, ein Schritt zum Rückgängigmachen; die Schichten unter der
Oberfläche bleiben, wie sie sind.

**Blocks of your game and mods, as terrains.** Unter den Geländen der Karte
führt **Aus deinem Spiel und deinen Mods** die Blöcke auf, die Boden bilden,
nach Quelle und Kategorie (Minecraft · Stone, Conquest Reforged · Soil, sand
and snow…), jede Gruppe anfangs eingeklappt: ganze, undurchsichtige Würfel aus
Stein, Erde, Holz oder Baumaterial, kein Glas, keine Lampen, Möbel, Türen,
Stufen oder Pflanzen. Klicke auf einen, um damit zu malen: Er wird zu einem
Gelände der Karte, in der Kategorie seiner Gruppe, und steht von da an unter
den Geländen (ein Block, der schon ein Gelände der Karte ist, wird nicht
doppelt aufgeführt). **Jeder Block** führt auch die anderen auf, und eine Suche
durchsucht jeden Block. Sind die Mods gelesen, werden die **Importiert**en
Gelände einer WorldPainter-Welt mit einem Klick (**… importierte Gelände nach
Mod und Art sortieren**, oben im Panel) in die Kategorien ihrer Blöcke
einsortiert; die, deren Block nicht gelesen ist, bleiben unter Importiert. Das
Panel Blöcke führt weiterhin jeden Block auf, für alle, die den ganzen Katalog
wollen.

**A WorldPainter world made of a mod's blocks.** Der Importbericht nennt die
Mods, aus deren Blöcken die Welt besteht und die noch nicht gelesen sind, und
bietet an, sie zuerst zu lesen (aus einer auf diesem Computer gefundenen
Instanz, oder über **Spiel und Mods…**): ihre echten Farben, die Sortierung der
importierten Gelände und die Schichtdecken, die als Blöcke des Mods zum Boden
selbst gemacht werden.

### Entmalen {#unpainting}

Die rechte Taste von Gelände malen bringt das Land zum eigenen Gelände der
Karte zurück: dem, mit dem eine neue Karte gefüllt wurde (**Ein Gelände** in
den Einstellungen der neuen Karte), oder, auf einer Karte, die erstellt wurde,
bevor Massif es sich merkte, dem, das fast ihr gesamtes trockenes Land bedeckt.
Werkzeug-Einstellungen ▸ **Rechte Taste** zeigt es; ein Klick darauf öffnet die
Liste der Gelände und Blöcke, um ein anderes zu wählen, das mit der Karte
gesichert wird. Auf einer Karte, deren Gelände aus ihrer Höhe kamen, oder mit
**Nach Höhe** setzt die rechte Taste zurück, was die Zonen der Karte verlangen
(siehe [Zonen](#zones)). In 3D-Formen tut das Gegenstück von Malen dasselbe.

### Wenn die Bemalung nicht sichtbar wird {#when-the-paint-does-not-show}

Manche Teile der Karte können unter einem Strich ihr Aussehen behalten. Sobald
der Strich endet, sagt ein Hinweis unten im Fenster, wie viel davon keine
Änderung zeigt, und warum:

- **A ground cover lies over the terrain.** Eine Bedeckung, die Blöcke über den
  Boden legt (Sand, Kies, Schichten: die eigenen Bodenbedeckungen einer
  WorldPainter-Karte kommen als solche herein), bleibt über jedem Gelände, das
  darunter gemalt wird, auf der Karte und im Spiel. Das Gelände wird trotzdem
  gemalt. Radiere die Bedeckung mit der rechten Taste von **Bodenbewuchs** weg,
  oder blende sie im Panel Ebenen aus, um das Gelände darunter zu sehen.
- **A level stands over the one painted.** Wähle diese Stufe im Panel Stufen,
  um sie zu bemalen.
- **A layer is locked.** Bodenbewuchs und Objekte lassen die Blöcke einer
  gesperrten Ebene, wie sie sind: Entsperre sie im Panel Ebenen.
- **The brush's filter** (Nur auf, Außer auf, die Höhen, die Hänge) lässt die
  Säulen aus, die er nicht durchlässt.
- **The layer is hidden** auf der Karte: Sie wird bemalt und erscheint, sobald
  sie wieder eingeblendet ist.

Das Panel Info sagt dasselbe über die Säule unter dem Cursor, für das Werkzeug
in der Hand.

### Gelände ersetzen {#replace-terrain}

**Bearbeiten ▸ Gelände ersetzen…** bemalt jede Säule eines Geländes mit einem
anderen, über die ganze Karte, oder nur in der Auswahl, wenn es eine gibt (nach
ihrem Gewicht). Wähle das zu ersetzende Gelände und das, zu dem es wird, jedes
in einer Liste nach Kategorie mit Suche; **Ersetzen** läuft über die Karte und
ist ein Schritt zum Rückgängigmachen. So werden zwei Gelände aus demselben
Block (das importierte einer WorldPainter-Welt und das eigene eines Mods) zu
einem: Das ersetzte Gelände bleibt unter den Geländen der Karte, um es aus den
Listen des Panels Gelände auszublenden. Rechtsklick auf ein Gelände im Panel
Gelände ▸ **Ersetzen…** öffnet dasselbe Fenster mit diesem Gelände gewählt.

### Zonen {#zones}

**Zonen** von Gelände malen (neben **Ein Gelände**, **Rauschen**, **Zonen**,
**Verlauf**) bemalt jede Säule mit dem Gelände, das ihre Zone verlangt: nach
der Höhe ihres obersten Blocks, ihrem Hang und dem Wasser darüber. Die rechte
Taste mit **Nach Höhe** setzt dasselbe zurück. Die Zonen erscheinen unter
**Zonen** in den Werkzeug-Einstellungen, jede mit ihrem Geltungsbereich (`y 140–200 · under 50°`, `under
water, 4–6 deep`), von oben gelesen: Die erste Zone, die eine Säule nimmt,
bemalt sie, und eine Säule, die keine Zone nimmt, behält ihr Gelände.
**Ausgefranste Ränder** bricht die Linien zwischen den Zonen auf, ein paar
Blöcke nach oben und unten.

Vorlagen zum Starten:

- **Klassisch**: wie eine neue Karte bemalt wird: Gras, Sand am Wasser, Fels an
  Klippen, felsiger Boden, dann Schnee in der Höhe.
- **Flachland**: Gras, grobe Erde an den steileren Hängen, Fels an Klippen.
- **Berg**: Gras unten, Kies an den steilen Hängen, Stein an Klippen und über
  der Baumgrenze, Schnee auf den Gipfeln.
- **Tafelberg**: roter Sand im Flachen, Bänder aus Keramik in jeder Farbe die
  Hänge hinauf, grobe Erde auf hohen Plateaus.
- **Wüste**: Sand, Sandstein an den Hängen und unter dem Wasser.
- **Taiga**: Podsol, Kies am Wasser, grobe Erde an Hängen, Stein an Klippen,
  Schnee in der Höhe.
- **Küste**: Sand am Wasser, Kies und Stein an den Meeresklippen, Gras im
  Landesinneren.

**Diese Zonen bearbeiten** macht die Vorlage zur eigenen der Karte
(**Eigene**): Klicke auf eine Zone, um ihr Gelände zu ändern (dieselbe Liste
wie oben), ob sie auf trockenem Land oder unter Wasser liegt, ihre Höhen (Y auf
der Karte) oder ihre Tiefe unter dem Wasser und ihren Hang in Grad; verschiebe
sie nach oben oder unten, nimm sie heraus, oder **Zone hinzufügen**. Die Zonen
werden mit der Karte gesichert; die Diskettenschaltfläche sichert sie unter
einem Namen in den Einstellungen, um andere Karten damit zu bemalen
(**Gesichert**).

Unter Wasser wird nie etwas gemalt, das nur an der freien Luft wächst — Gras,
Podsol, Myzel, Moos, Schnee —, egal was eine Zone sagt: Die für unter Wasser
gemachten Zonen übernehmen, oder sonst die Bodenschichten des Spiels nach
Tiefe: Sand, dann Ton, Erde und tief unten Kies. Ein See über dem Meer liegt
ebenfalls unter Wasser. Unter einem Meer aus Lava Schwarzstein und Basalt.
(Der Export legt bereits Erde statt Gras, Podsol oder Myzel überall dort, wo
Wasser darauf steht.)

### Verlaufspinsel {#gradient-brush}

![Der Editor des Verlaufspinsels mit dem Verlauf aus der Skizze der Terraformer: Moos, grobe Erde, Podsol und Gras auf einem Balken mit ihren Texturen, die Stopps und Mittelpunkte darunter, die Markierung des Randes darüber, ein fleckiger Übergang gewählt, ein Fleck und ein Streifen zeigen das Ergebnis](assets/renders/gradient-editor.jpg)

![Die Werkzeug-Einstellungen des Verlaufspinsels neben der Karte](images/gradient-brush.png)

Der **Verlaufspinsel** (bei den Malwerkzeugen, neben Gelände malen: ein
auslaufendes Farbfeld, mit einem Punkt markiert, bis er zum ersten Mal
ausprobiert wird; oder **Verlauf** oben in den Werkzeug-Einstellungen von
Gelände malen, neben **Ein Gelände** und **Rauschen**) lässt zwei Gelände über
ihren Rand ineinander übergehen, statt eine harte Linie zu lassen. Male zuerst
die Grundgelände — Felsflecken im Gras, eine dunkle Grube —, dann ziehe den
Verlaufspinsel über die Grenze: Fels, dann ein Saum aus anderen Blöcken, dann
Gras.

Ein Verlauf ist eine Liste von Geländen in **Bändern** von so und so vielen
Blöcken, A → B → C → D, und zwischen je zweien ein **Übergang**:

- **Harter Schnitt**: eine saubere Linie.
- **Rauschen**: ein ausgefranster Rand, jedes Gelände greift in das andere.
  **Stärke** legt fest, wie weit, **Maßstab** die Größe seiner Finger.
- **Flecken**: Flecken des nächsten Geländes in jeder Größe, immer dichter, bis
  sie zusammenwachsen, mit Flecken des ersten darin. **Dichte** legt fest, wie
  viele, **Fleckengröße** die Größe der größten.

Jeder Übergang hat außerdem einen **Mittelpunkt**, wie zwischen zwei Stopps
des Verlaufs eines Bildbearbeitungsprogramms: wo die beiden Gelände halb und
halb sind. Zum ersten Gelände hin verschoben, reicht das nächste weiter in es
hinein; zum nächsten hin, reicht das erste weiter hinaus. Ein Band kann jedes
Gelände der Karte sein, eine Geländemischung oder ein beliebiger Block des
Spiels oder der unter Blöcke gelesenen Mods (etwa die von Conquest Reforged):
Ein Block wird zu einem Gelände, wenn er zum ersten Mal gewählt wird.

**Über einen Rand**, die Hauptweise des Pinsels: Jede Säule bekommt das Band,
das ihr Abstand zur Grenze vorgibt. Die Bänder vor dem **Rand** liegen auf der
Seite des ersten Geländes des Verlaufs, die danach auf der Seite seines
letzten; ab Werk fällt der Rand in den ersten Übergang, sodass das erste
Gelände seinen Boden behält und die anderen es umringen. Die Grenze wird
innerhalb der Reichweite des Pinsels gesucht, zwischen dem ersten Gelände des
Verlaufs und seinem letzten, so wie sie war, bevor der Pinsel dort malte, und
nur diese beiden Gelände werden bemalt: Seine mittleren Gelände sind der
Übergang, den er gelegt hat, und ein Gelände, das er nicht malt (ein Strand,
ein Feld), bleibt, wie es ist, ebenso der Boden unter Wasser (der Verlauf hält
am Wasserrand an). Ein erneuter Klick über demselben Rand malt dasselbe: Der
Pinsel merkt sich die gefundene Grenze, bis der Boden durch etwas anderes
geändert wird, und ein weicher Pinsel füllt nur den Saum auf, den sein erster
Klick halb bemalt gelassen hat. Jenseits der Enden des Verlaufs bleibt der
Boden, wie er ist. **Schwankung** verbreitert und verengt die Bänder entlang des
Randes, sodass ein Saum hier breit und dort schmal ist wie auf echtem Boden;
der Rand selbst bleibt, wo er ist. Mit einer Auswahl läuft der Verlauf
stattdessen vom Rand der Auswahl nach innen. **Von der Mitte** legt ihn von der
Mitte des Pinsels (sein Anfang) bis zu seinem Rand (sein Ende): ein Fleck mit
einem Kern und Ringen. Die rechte Taste malt den Verlauf andersherum.

![Eine dunkle Grube im Gras, nach einem Klick mit dem Verlaufspinsel von Andesit und Kies umringt, die ins Gras übergehen](assets/renders/gradient-patch.jpg)

Er hält sich an die Auswahl, die Filter des Pinsels, seine Stärke und weichen
Kanten, und ein Strich ist ein Schritt zum Rückgängigmachen. Der Verlauf wird
in Weltkoordinaten aus dem Startwert der Karte und seinem eigenen gelegt:
Derselbe Strich malt denselben Boden, und nebeneinanderliegende Striche fügen
sich nahtlos zusammen. Ein Pinsel von Tausenden Blöcken Breite wird Quadrat für
Quadrat zu je 1.024 Blöcken berechnet.

**Bearbeiten…** öffnet den Editor des Verlaufs. **Vorlagen** oben darin sind die
eingebauten Verläufe, deine und die der Karte: Ein Klick startet von einem aus.
Der Balken zeigt die Bänder und Übergänge mit den echten Texturen der Blöcke und
ihren Breiten in Blöcken. Ziehe einen Stopp unter dem Balken, um Blöcke von
einem Segment zu seinem Nachbarn zu verschieben; klicke unter dem Balken
zwischen zwei Stopps, um dort einen hinzuzufügen und das Band zu teilen; ziehe
die Raute eines Übergangs, um seinen Mittelpunkt zu verschieben, und die
Markierung über dem Balken, um den Rand zu verschieben. Klicke auf ein Segment,
um sein Gelände zu wählen, seine Breite einzutippen oder seinen Übergang und
dessen Einstellungen zu wählen. Ein Fleck und ein Streifen entlang eines Randes
zeigen das Ergebnis, während es sich ändert. **Sichern** behält den Verlauf
unter deinen (in jeder Karte) und in der Karte, die jeden Verlauf behält, mit
dem sie bemalt wird. **Exportieren…** schreibt ihn als `.massifpack` mit den
Geländen, die er braucht; **Importieren…** liest einen. Die eingebauten
Verläufe sind ein Anfang: Rock to grass (ein goldgrüner Saum aus Moos um Fels),
Pit to grass (zwei Grautöne um eine dunkle Grube), Deciduous forest to grass
(ein harter Schnitt, ein Rauschen und Flecken über 30 Blöcke) und Shore.
Verläufe reisen auch in Paketen mit: **Datei ▸ Paket exportieren…** bietet die
Verläufe der Karte an, und ein im Panel Pakete gewählter fügt der Karte seine
Gelände hinzu und malt mit ihm.

### Die Pipette {#the-eyedropper}

Die **Pipette** (⌥Y, in der Gruppe Navigieren) nimmt auf, was unter dem Cursor liegt, um damit zu malen, wie die von WorldPainter: Ein Klick listet am Zeiger das Gelände, das Biom und jede Ebene dort auf; das gewählte kommt mit seinem Werkzeug in die Hand (wo es nur ein Gelände gibt, wird es sofort gewählt). **Shift + Klick** nimmt das Gelände, die Höhe und das Wasser auf einmal auf und kehrt zum vorherigen Werkzeug zurück. Sie funktioniert auch in den 3D-Ansichten. **Alt + Klick** mit Gelände malen nimmt das Gelände unter dem Cursor auf, ohne das Werkzeug zu wechseln, und die kleine Pipette neben einem Pinselfilter oder einem Höhenfeld nimmt nur für dieses Feld auf.

### Messen {#measure}

Das Werkzeug **Messen** (in der Gruppe Navigieren) misst die Karte, wobei ein
Block wie im Spiel ein Meter ist. Wähle **Linie** oder **Bereich** in den
Werkzeug-Einstellungen.

- **Linie**: über die Karte ziehen, oder von Punkt zu Punkt klicken und zum
  Beenden doppelklicken (oder Enter drücken); der Zeiger ist währenddessen der
  nächste Punkt, und Backspace nimmt den letzten zurück. Eine Beschriftung
  an der Linie nennt ihre Länge, ihren Höhenunterschied von Anfang bis Ende
  (↑ hinauf, ↓ hinab, in Blöcken) und ihre mittlere Steigung, zum Beispiel
  „21.06 km · ↓54 blocks · slope 10 %“; zeige auf die Beschriftung, um zu sehen,
  wie lange man für die Linie braucht. Das Panel Info nennt ihren **Abstand**
  auf der Karte, ihre Länge **Entlang des Bodens** (die Hänge hinauf und
  hinab), ihre **Höhe** an jedem Ende, die entlang eines Punktepfads
  erklommenen und abgestiegenen Blöcke, ihre **Mittlere Steigung** und ihre
  **Steilste** (über 4 Blöcke), als Prozent und in Grad, und das **profile**
  des Landes darunter, mit dem Wasser über dem Boden: Zeige auf das Profil, und
  die Karte markiert die Stelle. Darunter ihre **Travel time, in a straight
  line**, für jede Fortbewegungsart im Spiel (siehe unten), mit den
  Minecraft-Tagen, die es dauert, sobald es mehr als einer ist (ein Tag hat 20
  Minuten).
- **Bereich**: um einen Teil der Karte herumziehen (ein Lasso), oder seine
  Ecken anklicken und wieder auf die erste klicken (oder Enter drücken), um ihn
  zu schließen. Das Panel Info nennt seinen **Bereich** (in m², ab einer
  Million in km²), seinen **Umfang**, seine niedrigste, höchste und mittlere
  Höhe, die Blöcke Boden **over** einer Höhe und den Raum **under** ihr — was
  das Einebnen wegnehmen oder hinzubringen würde —, gezählt ab seinem
  **Tiefster Boden**, dem **Meeresspiegel** oder **A height** deiner Wahl
  (Werkzeug-Einstellungen ▸ Volumen gezählt ab), den Anteil davon unter Wasser
  und was ihn bedeckt: seine Gelände, seine Biome und seine Ebenen, jeweils mit
  ihrem Anteil. Ein Bereich von Millionen Blöcken wird nur jede soundsovielte
  Säule gelesen, und das wird angegeben.

Messungen funktionieren auch in den 3D-Ansichten: Jeder Klick fügt einen Punkt
auf dem Land hinzu, ein Doppelklick oder Enter beendet sie. Eine Messung wird
nie mit der Karte gesichert. Sie wird angezeigt, solange das Werkzeug in der
Hand ist; **Auf dem Bildschirm behalten** lässt sie mit den anderen Werkzeugen
auf der Karte und im Panel Info. **Esc**, ein Rechtsklick oder **Aufheben**
löscht sie.

### Reichweite {#travel-range}

Das Werkzeug **Reichweite** (in der Gruppe Navigieren) zeichnet Ringe um den
Zeiger auf der Karte und auf dem Land in den 3D-Ansichten: wie weit Spieler in
einer bestimmten Zeit kommen, um eine Karte für sie anzulegen (wie weit Dörfer,
eine Basis und ihre Ressourcen auseinanderliegen können). Jeder Ring ist mit
seiner Zeit, seiner Fortbewegungsart und seinem Radius beschriftet. Die
Abstände sind gerade und flach, Luftlinie, sodass ein Ring das Weiteste ist,
was man erreicht, es sei denn, er folgt dem Land.
Klicke, um die Ringe dort festzuheften; Esc, ein Rechtsklick oder **Lösen**
gibt sie wieder frei.

Die Werkzeug-Einstellungen listen die Ringe auf (anfangs zwei: ein und zwei
Minecraft-Tage zu Fuß), jeder eine Zeit in **minutes** oder **MC-Tage** (ein
Minecraft-Tag hat 20 Minuten), eine Fortbewegungsart und wie weit er reicht;
**Hinzufügen** fügt einen hinzu, bis zu acht. **Distances** zeigt die Abstände
in Metern und Kilometern (ein Block ist ein Meter) oder in Fuß und Meilen, und
die Geschwindigkeiten der Fortbewegungsarten in km/h oder mph.

**Follow the land**, für Gehen, Sprinten, Sprint-Springen, ein Pferd und ein
Boot, biegt einen Ring nach dem Land: Er ist der Rand dessen, was in seiner
Zeit von der Mitte aus auf dem schnellsten Weg erreicht wird. Zu Fuß oder zu
Pferd ist der Weg bergauf langsamer (eine Steigung von eins zu zwei braucht die
doppelte Zeit), langsamer sehr steilen Boden hinab, von Klippen aufgehalten
(ein Anstieg von mehr als einem Block auf einen Block Strecke, ein Abfall von
mehr als drei), und Wasser wird mit 2,2 Blöcken pro Sekunde durchschwommen; ein
Boot bleibt auf dem Wasser. Das Land wird auf einem Raster von höchstens etwa
512 Zellen Seitenlänge um die Mitte gelesen (eine Zelle einen Block breit bei
einem Ring von 256 Blöcken, 32 Blöcke breit für einen Tagesmarsch), abseits der
Oberfläche: Der Ring folgt dem Zeiger einen Moment später, und der letzte
bleibt angezeigt, bis der nächste fertig ist. Elytren, Loren und Boote auf Eis
bleiben Kreise. Die Geschwindigkeiten, aus dem Minecraft Wiki (Java Edition),
in Blöcken pro Sekunde:

| Fortbewegungsart | Geschwindigkeit |
|---|---|
| Gehen | 4,317 |
| Sprinten | 5,612 |
| Sprint-Springen | 7,127 |
| Schnelles Pferd | 9,5 (Pferde laufen 4,8 bis 14,2) |
| Boot auf Wasser | 8 |
| Boot auf Eis | 40 (Packeis) |
| Lore | 8 (Antriebsschienen) |
| Elytren mit Raketen | 33,5 (Horizontalflug) |

### Der Spawnpunkt {#the-spawn-point}

Das Werkzeug **Spawnpunkt** (in der Gruppe Navigieren), wie das Spawn-Werkzeug von WorldPainter, legt fest, wo Spieler erscheinen, wenn sie die Welt zum ersten Mal betreten. Klicke auf die 2D-Karte oder eine 3D-Ansicht: Der Spawnpunkt kommt auf den Boden dieser Säule, oder auf das Wasser darüber, als ein Schritt zum Rückgängigmachen. Eine Stecknadel markiert ihn auf der Karte und in den 3D-Ansichten (in der Akzentfarbe, solange das Werkzeug in der Hand ist); ziehe sie auf der Karte, um ihn zu verschieben. Mit dem Werkzeug Verschieben oder diesem öffnet ein Rechtsklick auf die Karte ein Menü mit **Spawn hierher setzen**. Der Spawnpunkt liegt in der Oberwelt; **Datei ▸ Weltinformationen…** zeigt und setzt seine Zahlen, und der **Spawnpunkt** des Exports kann für einen einzelnen Export noch einen anderen setzen.

## Rausch-Bemalung {#noise-painting}

Gelände malen kann mehrere Gelände oder Blöcke auf einmal auftragen, durch ein
Rauschen gemischt (Werkzeug-Einstellungen ▸ **Rauschen**), wie es die
Rauschmaler von Axiom und anderen Editoren tun: Gras mit Flecken aus grober
Erde und Podsol, Stein mit Kiesadern, Wurzelerde in Andesit, ein Flickenteppich
aus Feldern. Das Rauschen hat eine **shape** — **patches**, **veins**,
**blobs**, **cells** oder wellige **stripes** —, eine Art (**simplex**-,
**Perlin**- oder **value**-Rauschen), eine **size**, **octaves**,
**lacunarity** und **gain** für sein Detail, einen **stretch** und eine
**direction**, um es zu Streifen oder Bändern auszuziehen, weiche oder scharfe
Kanten und einen Startwert.

![Gelände malen im Modus Rauschen: drei Gelände und ihre Anteile](images/noise-painting.png)

Die Blöcke sind eine geordnete Liste — Nachbarn in der Liste treffen auf dem
Boden aufeinander, wie in einem Verlauf —, jeder mit seinem **share of the
ground**: Die Anteile ergeben immer 100 %, und jeder Block bedeckt seinen
Anteil, egal wie das Rauschen aussieht (das Muster lernt seine eigene Verteilung
und malt nach Rang). Ziehe das Symbol eines Blocks, um ihn in der Liste zu
verschieben; klicke auf seinen Namen, um einen anderen Block an seine Stelle zu
setzen; **Block hinzufügen** bietet die Gelände der Karte und jeden ganzen
Block des installierten Spiels an (ein Block wird beim ersten Mal zu einem
Gelände). Bilder zeigen den Boden, den es malt, sein Rauschen und wie sich die
Werte des Rauschens auf die Blöcke verteilen; über der Karte zeigt der Pinsel,
was er malen würde, schon vor dem ersten Strich. Vorlagen (Meadow, Forest
floor, Rocky ground, Gravel paths, Snowy rocks, Dunes, Fields) sind ein Anfang,
und jedes Muster lässt sich unter einem Namen sichern.

Es malt mit dem Pinsel jedes Werkzeugs — seiner Form, Größe (bis zu einem
Radius von 4.096 Blöcken, 10.000 mit **Einstellungen ▸ Experimentell ▸ Größere
Pinsel**: in den Pinsel-Einstellungen eintippen oder scrollen), Stärke und
Optionen —, und **Die ganze Karte malen** legt es im Hintergrund über jede
Säule der aktiven Stufe, wo die Pinseloptionen es zulassen (nur auf Gras, ein
Höhenband, ein Hang…), als ein Schritt zum Rückgängigmachen. Das Muster wird in
Weltkoordinaten gelegt: Nebeneinanderliegende Striche fügen sich nahtlos
zusammen, und eine Stelle erneut zu bemalen ergibt dieselben Blöcke.

**Überblenden** macht die Liste zu einem geordneten Verlauf: Nachbarn in der
Liste werden Block für Block über ihre Anteile ineinander gedithert. Bei 0
treffen die Blöcke in scharfen Bändern aufeinander (mit dem ausgefransten Rand,
den **Weiche Kanten** gibt); bei 100 % geht jeder Block über die ganze Breite
ihrer Anteile in den nächsten über, sodass Erde 30 %, grobe Erde 30 % und Gras
40 % von Erde über grobe Erde zu Gras laufen, ohne harte Linie und nie Erde
neben Gras. Das Dithering wird ebenfalls aus der Weltposition gesät: Striche
fügen sich weiterhin zusammen.

Dieselbe Mischung ist ein Knoten des Geländegraphen, **Rausch-Bemalung** (ein
Ausgang): sein Rauschen, seine Blöcke in Reihenfolge mit ihren Anteilen, und die
Vorlagen — die eingebauten und die vom Pinsel oder vom Knoten gesicherten, eine
Liste für beide, sodass eine mit dem Pinsel gemachte Mischung von einem Graphen
gelegt wird und umgekehrt. Sein Maskeneingang sagt, wo er malt (gedithert, wo
die Maske zwischen 0 und 1 liegt); ohne einen malt er überall. Ausgänge, die im
Graphen darunter stehen, malen darüber.

## Automatische Biome und Bemalung {#automatic-biomes-and-paint}

Zwei Werkzeuge der Gruppe **Malen** arbeiten mit dem, was die Karte schon
ist, mit einem Pinsel (und seinen Optionen) oder auf der ganzen Karte auf
einmal:

![Auto-Biom in der Hand über der Karte](images/auto-biome.png)

- **Auto-Biom** liest das Land und gibt ihm Biome. Jede Spalte gehört zu
  einer von zwanzig Geländearten, erkannt an ihrem Wasser (tief, flach oder
  mit einem Ufer nah auf beiden Seiten: ein Fluss), ihrer Höhe über dem Meer
  (Tiefland, Hügel, Berge, Gipfel), ihrer Neigung (Klippen sind Fels, was
  auch immer auf ihnen wächst) und dem, woraus ihr Boden besteht (Gras, Sand,
  roter Sand, Schnee, Moos, Schlamm, Myzel, Podsol, Stein); Sand am
  Wasserrand ist ein Strand, und Sand abseits davon nur dann eine Wüste, wenn
  ringsum Sand ist (sieben Zehntel des trockenen Bodens im Umkreis von 48
  Blöcken): Ein Sandfleck in einer Ebene ist die Ebene. Jede Art hat ein
  Biom. Eine Spalte behält ihr Biom, wenn ihr Boden dazu passt: eine Wüste
  auf Sand (so wie das Klima des Geländegenerator sie malt), Tafelberge auf
  rotem Sand, eine Savanne, Taiga oder ein Dschungel auf Gras, verschneite
  Biome auf Schnee; anders übermalt (Gras über einer Wüste) wird sie neu
  gelesen. Eine mit Fels gefüllte Karte wird an der Form ihres Landes
  gelesen: Ihre Füllung sagt darüber nichts aus. Eine Karte, die
  hauptsächlich aus Sand besteht, ist eine Wüste, eine aus Schnee ein
  verschneites Land. Die **Werkzeug-Einstellungen** führen auf, wofür die
  Farben der Vorschau stehen: jedes Biom, das die Regeln vergeben, mit den
  Geländearten, die es bekommen.
- **Auto-Bemalung** geht den umgekehrten Weg: Jedes Biom hat ein Gelände für
  seinen Boden, eines für seine Klippen und eines für das, was unter seinem
  Wasser liegt. Wo kein Biom gesetzt ist, wird der Boden als das Land
  gemalt, das er ist: Über der Gipfelhöhe (140 Blöcke über dem Meer) werden
  Gras, Waldboden und Fels zu vereisten Gipfeln, Schnee mit dem Stein des
  Spiels, wo es für Schnee zu steil ist (55° und mehr); darunter ist steiler
  Fels in den Bergen Stein. Sein **Stil**, oben in den
  Werkzeug-Einstellungen, ist standardmäßig **Dem Biom folgen**; die anderen
  Stile malen allein nach der Form des Landes, egal welche Biome dort sind,
  sodass eine Wüste wie ein Dschungel gemalt werden kann: **Gemäßigter
  Wald**, **Dschungel**, **Berg**, **Wüste**, **Tafelberge**, **Taiga**,
  **Verschneit**, **Savanne**, **Küste** und **Sumpf** geben jeweils dem
  Ufer, dem Boden unterhalb der Hügel, den Hügeln, den Bergen, den Gipfeln,
  den Klippen und dem, was unter Wasser liegt, ein Gelände (die Höhen und
  Neigungen der **Regeln…**). **Eigene** legt sie einzeln fest (ein Teil,
  der auf **Darunter** bleibt, nimmt das des Teils darunter), ausgehend vom
  angezeigten Stil; **Als Vorgabe speichern** behält ihn unter einem Namen
  deiner Wahl, im Menü bei den anderen, und **Löschen** nimmt ihn wieder
  heraus. **Ändern…** macht aus dem angezeigten Stil einen eigenen.

Bearbeiten ▸ **Auto-Bemalung: ganze Karte…** fragt zuerst nach dem Stil: ein
Menü **Stil** mit allen Stilen (Dem Biom folgen, die von Massif, deine
Vorgaben und Eigene, sobald es Gelände hat), auf den des Werkzeugs gesetzt,
mit einer Zeile darüber, was der gewählte malt; **Malen** malt die ganze
Karte darin, und das Werkzeug übernimmt ihn auch, sodass der Pinsel in dem
Stil weitermalt, in dem die Karte gemalt wurde. **Ganze Karte** in den
Werkzeug-Einstellungen malt in dem direkt darüber gewählten Stil, ohne zu
fragen.

Auf der ganzen Karte (**Ganze Karte** in den Werkzeug-Einstellungen, oder
Bearbeiten ▸ Auto-Biom: ganze Karte und Auto-Bemalung: ganze Karte…) laufen
sie im Hintergrund, mit einem Fortschrittsbalken und einer Schaltfläche
Abbrechen vor der Karte, und ihr Ergebnis ist ein einziger Schritt zum
Rückgängigmachen; die Karte wird in Quadraten von 4 × 4 Kacheln gelesen und
nie als Ganzes dekodiert (eine Karte von 44.544 × 33.536 Blöcken braucht
etwa 15 Sekunden). Wenn du mit dem Zeiger über der Karte bist, zeigen beide,
was sie ändern würden, bevor etwas gemalt wird: unter dem Pinsel die
Spalten, die sich ändern würden, in ihrer neuen Farbe, und schraffiert
diejenigen, die schon haben, was das Land verlangt (von einem früheren
Strich gemalt oder von Anfang an so), sodass der ganze Pinsel sichtbar ist;
eine Leiste unter der Karte nennt, was die Spalten werden, mit ihren Farben,
und wie viel vom Pinsel bleibt, wie es ist. Biome erscheinen nicht auf der
Karte in ihrem Geländemodus: Ihr Biommodus zeigt sie. Ein Strich ändert jede
Spalte im Kern des Pinsels (den ganzen Pinsel bei 100 % Intensität, darunter
mit einem weichen Rand) und sagt, wie viele er geändert hat – oder dass das
Land den Regeln schon folgt.

Was das Land verlangt, wird kachelweise berechnet, in Quadraten von Kacheln,
die jeweils mit ihrem Rand gelesen werden, und aufbewahrt: Solange sich die
Karte nicht ändert, lesen die dem Zeiger folgende Vorschau und die Tupfer
eines Strichs jede Kachel nur einmal (ein Strich von Auto-Biom gibt, was er
gelesen hat, an die Vorschau zurück), und ein Pinsel jeder Größe braucht
wenig Speicher. Die Vorschau wird mit einer Spalte pro Pixel gezeichnet. Mit
einem Pinsel von 4.000 Blöcken Durchmesser auf einer WorldPainter-Karte von
5.888 Blöcken bewegt sich der Zeiger mit 30 ms pro Bild und ein Strich mit
etwa 100; bei 300 Blöcken beide unter 10 ms.

### Biome aus Mods und Datenpaketen {#biomes-of-mods-and-data-packs}

Sobald die Blöcke einer Mod gelesen sind (Panel **Blöcke**), liest Massif
auch die Biome, die das Spiel, seine Mods und seine Datenpakete definieren
(`data/<namespace>/worldgen/biome/*.json`): die JAR-Dateien der Mods, die
mit **Mods hinzufügen…** hinzugefügten Datenpakete (eine `.zip` oder ein als
Ordner belassenes Paket) und die, die eine Instanz jeder Welt mitgibt (ihre
Ordner `datapacks`, `global_packs` und `openloader`), dazu Mods, die Biome
und keinen Block hinzufügen. Das Panel **Biome** listet sie nach denen des
Spiels auf, unter dem Namen jeder Mod mit der Anzahl ihrer Biome; seine
Suche findet ein Biom über seinen Namen, seine ID oder den Namen seiner Mod.
Ein Biom wird der Karte hinzugefügt, wenn es zum ersten Mal gewählt wird, und
mit ihr gespeichert; die Biome des Spiels, die der eingebauten Liste fehlten
(die des Nethers und des Endes, Eiszapfentundra, Abgetragene Tafelberge…),
kommen genauso hinzu, sobald das Spiel gelesen ist.

Jedes hat eine Farbe auf der Karte: die seines Grases (bei Meer, Fluss oder
See die seines Wassers), gemischt mit einer eigenen, aus seiner ID
abgeleiteten Farbe, damit Biome mit gleichem Gras unterscheidbar bleiben. In
der 3D-Ansicht nehmen Gras und Laub die Farben an, die das Biom ihnen im
Spiel gibt: seine eigene `grass_color` und `foliage_color`, sonst die
Farbtabellen des Spiels bei seiner Temperatur und seinem Niederschlag, das
Gras eines Sumpfs oder dunklen Walds so verändert, wie das Spiel es tut.

**Jedes Biom über seine ID.** Tippe `namespace:biome` in die Suche des
Panels (`terralith:moonlight_grove`) und dann **Verwenden**: für eine Mod
oder ein Datenpaket, das hier nicht gelesen wird. Es wird nach seiner ID
benannt und bekommt eine eigene Farbe; der Export schreibt es so, wie es
eingetippt wurde.

Der Export schreibt jedes Biom über seine ID in die Biom-Paletten der Chunks:
Öffne die Welt mit installierter Mod oder installiertem Datenpaket, die sie
definieren. Die **Regeln…** von Auto-Biom bieten sie für jede Geländeart an,
und ein Gelände, dessen Mod-Profil ein Biom für seinen Block nennt (siehe
*Mod-Profile*), nimmt dieses Biom dort, wo das Biom auf automatisch
belassen ist. Vor 1.18, als Biome Nummern waren, wird das Biom einer Mod als
Ebene geschrieben.

**Regeln…** (in den Werkzeug-Einstellungen oder unter Bearbeiten ▸
Automatische Regeln) öffnet beide Tabellen: die Tiefen, Höhen und
Neigungen, nach denen das Land gelesen wird, das Biom jeder Geländeart, die
drei Gelände jedes Bioms. Sie werden mit den Einstellungen gespeichert.
Wälder werden vorerst am Boden erkannt (Podsol, grobe Erde); Bäume zählen
mit, sobald es Ebenen gibt.

## Ebenen {#layers}

Was WorldPainter Ebenen nennt – seine eigenen Pflanzenebenen, eigenen
Objektebenen und eigenen Geländemischungen –, sind in Massif der
**Bodenbewuchs**, die **Objektebenen** und die **Geländemischungen**. Das
Panel **Ebenen** listet alle Ebenen der Karte an einem Ort auf: zuerst die
**kombinierten Ebenen**, dann die anderen nach dem Platz eines Blocks, den
sie bemalen – Geländemischungen, Bodenbewuchs, Bäume und Objekte, unter den
Bäumen, unterirdische Taschen, Baumgrößen, Anmerkungen (es liegt unter dem
Panel **Gelände**; jeder Bereich kann es zeigen, über **Malen** in der
Auswahl des Bereichs). Wie sie zusammenpassen, steht unter
[Ebenen](layers.md).

![Das Panel Ebenen mit den Ebenen der Karte](images/layers-panel.png)

- ein **Klick** wählt eine zum Malen, mit ihrem Werkzeug – Bodenbewuchs,
  Objekte oder Gelände malen mit seinem Rauschen –, und die
  Werkzeug-Einstellungen zeigen ihre Einstellungen zum Bearbeiten;
- ein **Doppelklick** benennt sie um;
- ihr **Auge** blendet sie auf der Karte und in der 3D-Ansicht aus, um den
  Boden darunter zu sehen; der Export schreibt sie trotzdem, und die Karte
  merkt es sich;
- ihr **Schloss** (rechts in der Zeile, auf die der Zeiger zeigt, und in
  ihrem Menü) schützt die Blöcke eines Bodenbewuchses, einer Baumebene oder
  einer Taschenebene: Kein Pinsel malt eine andere Ebene ihres Platzes
  darüber oder radiert sie aus, bis sie entsperrt ist;
- ihr Menü (rechte Maustaste) öffnet ihre **Einstellungen…** in einem
  Dialog, malt mit ihr, **findet** sie – die Karte springt zur nächsten
  Stelle, an der sie gemalt ist, die 3D-Ansicht mit ihr, wenn sie der Karte
  folgt, und ein erneutes **Finden** geht zur nächsten Stelle, nach der
  letzten wieder zur ersten (jeder Fleck gemalter Kacheln ist eine Stelle;
  was jede Kachel enthält, wird von einem Finden zum nächsten aufbewahrt,
  eine Kachel nur dann neu gelesen, wenn sie sich geändert hat, sodass es
  auch auf den größten Karten schnell geht) –, benennt sie um,
  **dupliziert** sie, verschiebt sie in ihrem Abschnitt **nach oben** oder
  **nach unten**, sperrt sie oder **entfernt** sie;
- **Neue kombinierte**, **Neuer Bewuchs**, **Objekte importieren…**,
  **Neue Taschen** und **Neue Mischung** fügen eine hinzu. Eine Mischung
  wird in Gelände malen ▸ Rauschen eingerichtet und dort unter einem Namen
  gespeichert.
- darunter die fünfzehn Farben der **Anmerkungen**: Ein Klick malt mit
  dieser Farbe.

Eine Spalte hat höchstens einen Bewuchs und eine Objektebene; malst du einen
anderen darüber, tritt er an die Stelle des ersten.

**Frost und Lava** sind Bewuchse, die jede neue Karte mitbringt, wie
WorldPainter sie hat. **Frost** legt Schnee auf den Boden und verwandelt die
Oberfläche des Wassers dort, wo er gemalt ist, in Eis; **Lava** verwandelt
das Wasser dort, wo sie gemalt ist, in Lava (ein Lavasee in einer Welt aus
Wasser). Jeder Bewuchs kann beides: **Das Wasser** in seinen Einstellungen
ist **Wie es ist**, **Gefroren** oder **Lava**. Eine früher erstellte Karte
hat sie unter Pakete ▸ Plants & ground cover und Water plants. Die Karte
zeigt das Eis weiß und die Lava orange, die 3D-Ansicht genauso.

**Anmerkungen** (das Werkzeug **Anmerkungen**, in der Gruppe Malen)
markieren die Karte in Farbe, wie die von WorldPainter – wo eine Stadt
hinkommt, eine Straße zu bauen, ein Fluss zu graben ist –, um eine Karte zu
planen. Sie werden in jedem Ansichtsmodus über die Karte gezeichnet, egal
welche Stufe bearbeitet wird, und auf das Land der 3D-Ansichten, und nie
exportiert. Die rechte Maustaste radiert sie aus.

- **Farben**: die fünfzehn von WorldPainter, und jede andere: Die
  Schaltfläche **Farbe** in den Einstellungen des Werkzeugs öffnet eine
  Farbauswahl. Ausgehend von einer der fünfzehn fügt sie eine eigene Farbe
  der Karte hinzu (mit der Karte gespeichert, bis zu 240, nach den fünfzehn
  angezeigt); ausgehend von einer eigenen Farbe der Karte ändert sie diese,
  und die damit gemalten Markierungen ändern sich mit.
- **Deckkraft**: Jede Farbe hat ihre eigene (75 %, sofern nicht anders
  eingestellt), in den Einstellungen des Werkzeugs.
- **Alle zeigen oder ausblenden**, auf der Karte und in 3D gleichermaßen:
  das Auge in den Einstellungen des Werkzeugs und neben den Farben im Panel
  Ebenen, die Stift-Schaltfläche in der Kopfzeile der Karte oder **Ansicht ▸
  Anmerkungen anzeigen**.
- **Kurven**: **Kurve** oben in den Einstellungen des Werkzeugs, anstelle
  von **Pinsel**, zeichnet Anmerkungen als Kurven, wie das Path-Werkzeug von
  Axiom: Klicke, um Punkte zu setzen, ziehe einen Punkt, um ihn zu
  verschieben, ziehe die Kurve, um dort einen Punkt hinzuzufügen,
  rechtsklicke einen Punkt (oder Delete für den gewählten), um ihn zu
  entfernen. Sie verläuft **Glätten** (ein Catmull-Rom-Spline durch jeden
  Punkt), **Bézier** (der gewählte Punkt zeigt zwei gespiegelte Griffe;
  ziehe einen, um die Kurve dort zu biegen) oder **Gerade** (von Punkt zu
  Punkt). Sie wird als das Band gezeichnet, das sie malen wird, von ihrer
  **Startbreite** bis zu ihrer **Endbreite**, in der gewählten Farbe. Sie
  bleibt eine bearbeitbare Kurve, bis **Kurve malen** (Enter) sie malt, in
  einem Schritt zum Rückgängigmachen; von da an ist sie eine Anmerkung wie
  jede andere und wird genauso ausradiert. Escape verwirft sie.

Die Kurve ist eine eigene Form im Kern von Massif (`massif_core::curve`),
getrennt von den Anmerkungen: Die Werkzeuge Fluss und Straße sollen später
einer folgen, ein Fluss oder eine Straße entlang einer zuvor gezeichneten
Kurve.

### Basisebenen, Unterholz und Baumgrößen {#base-layers-sub-canopy-and-tree-sizes}

Wie alle Ebenen zusammenpassen – Arten, die Plätze eines Blocks, Masken,
Reihenfolge, Sichtbarkeit und Sperre –, steht unter [Ebenen](layers.md).

Ein Block hat eine **Basis**-Pflanzenebene (seinen Bodenbewuchs) und eine
**Basis**-Baumebene (seine Objektebene): Malst du eine andere darüber, tritt
sie an die Stelle der ersten, sodass nie zwei Pflanzen oder zwei Baumarten
auf einem Block wachsen. WorldPainter lässt Ebenen auf einem Block
übereinanderliegen; Massif hält sie von selbst auseinander.

Eine Objektebene kann stattdessen eine **Unterholz**-Ebene sein
(**Kronendach ▸ Unterholz** in ihren Einstellungen): Sie wird neben die
Basis-Baumebene eines Blocks gemalt, nicht an ihre Stelle, und ihre Objekte
wachsen unter den Bäumen dieser Ebene – Hasel, Stechpalme, Hartriegel,
Büsche. Ein Block hat auch nur eine Unterholz-Ebene. Im Export und in der
3D-Ansicht stehen zuerst die Bäume der Basisebene, und das Unterholz wächst
nur in der Luft, die sie freilassen (und in Wasser und Pflanzen): nie durch
einen Stamm oder eine Krone. Die **Büsche** und **Azaleenbüsche** unter
Pakete ▸ Bäume sind Unterholz-Ebenen. Wird eine Ebene zu Unterholz oder
zurück zur Basis gemacht, nimmt sie mit, was von ihr gemalt ist, als ein
Schritt zum Rückgängigmachen. Im Panel Ebenen sagt eine Unterholz-Ebene das
neben ihrer Anzahl an Objekten.

**Baumgrößen** (das Werkzeug **Baumgrößen**, in der Gruppe Deko, und die
vier Farbfelder unter den Objektebenen im Panel Ebenen) markieren, wo
**Büsche**, **kleine Bäume**, **mittlere Bäume** und **große Bäume**
wachsen. Male sie zuerst, dann male eine Art über alles – etwa Große
Eichen –, und jede Stelle nimmt die Objekte dieser Art in der markierten
Größe: ihre kleinsten, wo Büsche gemalt ist, ihre höchsten, wo Große Bäume
gemalt ist. Die Objekte einer Ebene werden nach ihrer Höhe in die vier
Größen aufgeteilt, je ein Viertel (die sechzehn Baumarten der Pakete gibt es
in acht Größen, je zwei pro Größe); wo eine Ebene keine Objekte der
verlangten Größe hat, steht die nächstliegende, die sie hat. Die
Einstellungen einer Objektebene zeigen die Größe jedes ihrer Objekte. Die
Größen erscheinen über der Karte in vier Grüntönen, solange das Werkzeug in
der Hand ist, oder immer mit dem Auge ihres Abschnitts im Panel Ebenen; die
rechte Maustaste malt jede Größe wieder.

### Kombinierte Ebenen {#combined-layers}

Eine **kombinierte Ebene** (das Werkzeug **Kombinierte Ebene**, in der
Gruppe Deko, und der erste Abschnitt des Panels Ebenen) malt mehrere Ebenen
auf einmal, wie die kombinierten Ebenen von WorldPainter: das Gras eines
Eichenwalds, sein Waldbiom, seine Farne und seine Eichen in einem Strich.
Ihre Einstellungen nennen die Ebene jedes Platzes, den sie bemalt –
**Gelände**, **Biom**, **Bedeckung**, **Bäume**, **Unterholz**,
**Baumgröße** und **Taschen**, oder **Keine** – und den Anteil der
gemalten Spalten, den jede bekommt: Farne auf 60 % davon etwa, jedes Mal
dieselben Spalten, wenn der Pinsel darübergeht. Jede Ebene kommt so auf
ihren Platz, wie ihr eigenes Werkzeug sie malt, Sperren eingeschlossen,
sodass ein Block weiterhin eine Ebene pro Platz hat; eine kombinierte Ebene
zu ändern, ändert, was sie als Nächstes malt, nicht, was sie gemalt hat. Ein
Strich ist ein Schritt zum Rückgängigmachen. Die rechte Maustaste radiert
aus, was sie malt: ihr Bewuchs, ihre Bäume, Größe und Taschen weg, das Biom
zurück auf automatisch, das Gelände so zurückgesetzt, wie es die rechte
Maustaste von Gelände malen zurücksetzt. Ihre Taschen kommen in den Fels des
Bodens, egal welche Stufe bearbeitet wird.

### Unterirdische Taschen {#underground-pockets}

**Unterirdische Taschen** (das gleichnamige Werkzeug, in der Gruppe Deko)
legen Klumpen anderer Blöcke in den Fels unter dem Boden, wie die
gleichnamige Ebene von WorldPainter: Kies, Ton, Granit, der Stein einer Mod.
Jede Taschenebene besteht aus Blöcken deiner Wahl, mit ihren Gewichten, und
nimmt ihren **Anteil** am Fels dort, wo sie gemalt ist (5 % bis alles), in
Taschen von etwa ihrer **Größe** im Durchmesser, zwischen ihrer
**niedrigsten** und **höchsten** Höhe. Die Taschen reichen nie in die
Schichten des Bodengeländes – Gras und Erde über dem Fels bleiben, wie sie
sind – und nie in Höhlen oder Wasser. **Neue Taschen** (in den
Werkzeug-Einstellungen oder im Panel Ebenen) erstellt eine: Kies, Erde,
Ton, Andesit, Diorit, Granit oder Tuff, oder jeder volle Block des Spiels
oder einer Mod. Die Taschen erscheinen über der Karte, schraffiert in der
Farbe der Ebene, solange das Werkzeug in der Hand ist; die rechte Maustaste
radiert sie aus. Erze treten an die Stelle der Blöcke einer Tasche, wo diese
Fels sind, den ein Erz ersetzt (Andesit, Diorit, Granit, Tuff), wie im
übrigen Fels, nie an die Stelle von Kies oder Ton; der Export, die
Survival-Prüfung und der Schnitt des Fensters Erze stimmen Block für Block
überein, sodass eine Tasche aus Diamantblöcken als herumliegende Schätze
erkannt wird.

### Gelände glätten {#smooth-terrain}

**Bearbeiten ▸ Gelände glätten…** baut die Oberfläche des Landes beim
Export der Karte aus Teilblöcken, sodass sie ihrer genauen Höhe folgt statt
ganzen Blöcken – was die Halbblöcke von WorldPainter und die Plugins taten,
die die ganze Palette an Modellen einer Mod nutzten, ohne eine Ebene, die
man von Hand mit dem Gelände abgleichen muss. Ein Schalter, **Ganze Karte
glätten**, schaltet es ein; dann nimmt jede Spalte die Teile des dort
gemalten Blocks, und wird Gras als Sand übermalt, folgt die Glättung.

- **Schichten** (Achtel eines Blocks, wie bei Schnee): Die Höhe des Landes
  zwischen zwei Blöcken bestimmt, wie viele, anstelle des obersten Blocks
  oder darüber.
- **Stufen**: eine halbe Stufe, nach derselben Höhe – in Achteln bei den
  Stufen einer Mod, die sie haben (die von Conquest Reforged). Ein Block,
  dessen Stufe in Achteln geht, der aber keine Schichten hat (das braune
  Moos und der dunkle Schlamm von Conquest), nimmt seine Stufe, wo
  Schichten verlangt sind.
- **Treppen**: am Fuß einer Kante von einem Block eine Treppe, die ihr
  zugewandt ist; in einer Innenecke eine innere Treppe, an einer Außenecke
  eine äußere.
- **Senkrechte Stufen**, am Fuß einer Klippe von zwei oder mehr Blöcken, an
  ihr anliegend; **Ecken**, Eckstücke an den Außenecken von Kanten.

An einem steilen Hang, wo das Land neben einer Spalte zwei oder mehr Blöcke
höher liegt, wird ihr Fuß gefüllt wie an einer Kante von einem Block (ein
halber Block aus Schichten oder eine dem Hang zugewandte Treppe), es sei
denn, senkrechte Stufen sind erlaubt.

Die Seite listet die auf der Karte gemalten Gelände auf (**Alle Gelände**
zeigt sie alle), jedes mit den Teilen, die es verwenden darf: ein Kästchen
pro Art, ausgegraut, wo sein oberster Block im Spiel oder in den gelesenen
Mods keines hat. Die von dir geänderten sind fett; die anderen nehmen die
Standardwerte ihres Blocks, aus dem Spiel (Stufen und Treppen für Stein,
Ziegel und Bretter, Schichten für Schnee) und aus den Profilen der Mods –
das von Conquest Reforged gibt seinen Böden, Sanden und Kiesen Schichten und
seinem Fels und Mauerwerk die ganze Palette. Ein Block, den keine Regel
nennt, nimmt seine Höhe in Schichten oder Stufen, wo er sie hat. **Auf
Standard zurücksetzen** vergisst die Änderungen; **Anwenden** ist ein
Schritt zum Rückgängigmachen.

Die Teile werden über ihren Namen gefunden, so wie das Panel Blöcke die
Formen eines Blocks findet, unter den Blöcken der Zielversion des Exports
und der gelesenen Mods: Das Profil einer Mod fügt seine Suffixe als Daten
hinzu (`_layer`, `_vertical_slab`, `_corner_slab`…), in seinem eigenen
Namensraum oder für die Blöcke des Spiels (`grass_block_layer` von Conquest
für das Gras des Spiels). Die Steinsägen-Rezepte der Mods sagen den Rest:
aus welchem Block jede Form geschnitten wird, sodass auch eine Form gefunden
wird, die eine Mod anders benennt – Conquest nennt den Stein des Spiels
Limestone und schneidet ihn zu `limestone_slab`, seine schwarze Terrakotta
ist Black Hardened Clay mit einer `black_hardened_clay_slab`. Eine Stufe in
Achteln aus ihnen hat Vorrang vor der halben Stufe des Spiels (Stein wird in
Achteln aus Limestone-Stufen geglättet, wenn Conquest gelesen ist). Nur die
eigenen Formen eines Blocks zählen: Ein Rezept, das Sand zu Gras- und
Sandschichten schneidet, ergibt einen anderen Block, nicht die Schichten von
Sand. Ein Block ohne Teil bleibt ganz. Ein Teil kommt nur in die Luft oder in
stehendes Wasser über dem obersten Block (im Wasser ist es wassergeflutet),
nie unter ein Objekt. Unter den Pflanzen eines Bodenbewuchses (oder Schnee)
behält das Land seine Höhe in Schichten oder Stufen, und die Pflanzen stehen
darauf, wie auf den Ebenen von WorldPainter.

Der Pinsel **Glättung** (Gruppe Deko) malt über die Einstellung der Karte:
**Ein** hier, **Aus** hier, oder **Eine Stufe** deiner Wahl an den Kanten
mit ihren Treppen, egal welcher Block; die rechte Maustaste stellt die
Einstellung der Karte wieder her. Was er gemalt hat, erscheint schraffiert,
solange er in der Hand ist. Die 3D-Ansicht zeigt die Teile als Quader ihrer
Höhe (Treppen drei Viertel hoch, senkrechte Stufen und Ecken halb). Exporte
für 1.12 und älter haben keine Teile.

### Die Ebenen von WorldPainter in Massif {#worldpainters-layers-in-massif}

| WorldPainter | In Massif | Aus einer `.world` |
|---|---|---|
| Deciduous, Pine, Jungle, Swamp | Objektebenen mit den Bäumen des Pakets: große Eichen und Birken; hohe Fichten, schlanke Fichten und Tannen; Regenwaldriesen und Büsche; Weiden | Umgewandelt, so dicht wie gemalt (WorldPainter dünnt seine Wälder mit dem Quadrat ihrer Stärke aus, und der Import ebenso) |
| Das Baumpaket von WorldPainter Modernised (Big oaks, Firs, Tall spruces…) | Dieselben Bäume, unter Pakete ▸ Bäume | In dieselbe Objektebene umgewandelt |
| Eigene Objektebenen | Objektebenen | Umgewandelt: Ihre Objekte (Sponge `.schem`, MCEdit `.schematic`, Strukturen, Bo2) werden aus der Welt selbst gelesen, mit ihrem Versatz, ihrer Häufigkeit, zufälligen Drehung und Dichte |
| Eigene Pflanzenebenen | Bodenbewuchs | Umgewandelt: dieselben Pflanzen in denselben Anteilen, auf jeder gemalten Spalte, nur auf geeigneten Blöcken, falls die Ebene das vorsah |
| Frost | Der Bewuchs Frost | Umgewandelt |
| Lava (mit Lava fluten) | Der Bewuchs Lava | Umgewandelt |
| Void | Spalten aus nichts: das Land bis zum Boden der Welt absenken | Umgewandelt: nichts in diesen Spalten |
| Annotations | Anmerkungen | Umgewandelt, Farbe für Farbe |
| Biome, eigene Gelände | Biome, Gelände | Umgewandelt: jedes eigene Gelände ein Gelände aus seinen Blöcken, gelegt, wie WorldPainter seine Mischung legt – Rauschen als jeder Block für sich, Klumpen als Klumpen in der Größe von WorldPainter (seine Skalierung und die seiner Zeilen, die unterschiedlichen Größen der Zeilen als Variation der Klumpen), Schichten nach Höhe ab Y 0 (wiederholend und geneigt wie eingestellt; ihre Variation entfällt); rechtsklicke eines im Panel Gelände ▸ **Einstellungen…**, um es zu ändern |
| Caverns, Chasms, Caves | Höhlenebenen (das Werkzeug Höhlen, Bearbeiten ▸ Ganze Karte ▸ Höhlen) | Umgewandelt: eine Höhlenebene für jede zusammen gemalte Mischung davon – Caverns als Kammern, Chasms als Schluchten, Caves als Tunnel und Nudeln –, so dicht, wie sie im Durchschnitt gemalt waren, gemalt, wo sie waren; unter dem Boden geschlossen, ohne Seen (in der Ebene einstellen) |
| Resources | Bearbeiten ▸ Erze | Massif legt seine eigenen Erze |
| Tunnels, Floating layers | Stufen: Aushöhlen und Massiv | Umgewandelt: je eine Aushöhlen-Stufe (eine Massiv-Stufe für eine schwebende), Boden und Decke dort, wo WorldPainter sie hinsetzt (auf einer Höhe, so tief unter dem Boden, umgekehrt, so hoch über dem Boden, innerhalb ihrer Grenzen), bis zu ihrem Pegel geflutet; ihr Rauschen und ihre Boden-, Wand- und Deckenmaterialien entfallen (der Boden behält das Gelände des Bodens) |
| Eigene Bodendeckschichten (Custom ground cover) | Gelände mit Schichten | Umgewandelt: ein Gelände aus den Blöcken der Deckschicht über jedem Gelände, auf dem sie liegt („Snow Block on Grass“), das Land um die Dicke der Deckschicht angehoben, oder die Oberfläche des Landes ersetzt bei negativer Dicke; ihre Ränder sind senkrecht |
| Combined layers | Kombinierte Ebenen | Umgewandelt: eine kombinierte Ebene aus denselben Ebenen (ihr Gelände, Biom, Bewuchse, Bäume und Taschen) mit ihren Faktoren, zum Weitermalen; wo sie gemalt war, die Ebenen, die sie enthält, jede so stark wie ihr Faktor, und ihr Gelände und Biom, wo sie mit halber Stärke oder mehr gemalt war |
| Underground pockets | Unterirdische Taschen | Umgewandelt: eine Taschenebene aus denselben Blöcken (ihr Material, ihr gemischtes Material oder die Blöcke ihres Geländes), genauso häufig und genauso groß, zwischen denselben Höhen |
| River | Ein in den Boden gegrabener Fluss | Umgewandelt: gegraben, wo gemalt, so wie der Export von WorldPainter ihn gräbt (sein Wasser zwei Blöcke unter dem Boden, sein Bett vier bis sieben Blöcke unter dem Wasser, flacher zu den Rändern des Gemalten hin, unter bereits vorhandenem Wasser nur sein Bett), mündet innerhalb von zehn Blöcken auf seiner Höhe in einen See oder das Meer; sein Bett ist das der Flüsse von Massif (Kies, Sand im Flachwasser, stellenweise Ton) statt der Mischung von WorldPainter aus Gras, Kies, Ton und Stein, mit dem Flussbiom. Exportiert stimmen sein Boden und sein Wasser in 78 von 80 geprüften Spalten blockgenau mit dem eigenen Export von WorldPainter überein, die anderen zwei liegen einen Block daneben |
| Populate, Read Only | – (Massif schreibt fertige Chunks und führt keine zusammen) | Entfällt |

Der Bericht des Imports sagt, welche Ebenen zu was wurden, und listet die
entfallenen mit der Anzahl der Kacheln auf, die jede bedeckte.

**WorldPainter-Ebenendateien** (experimentell): Eine aus WorldPainter
exportierte eigene Ebene (Export in ihrem Menü, eine `.layer`-Datei) kommt
mit **WorldPainter-Ebene importieren…** oben im Panel Ebenen herein, auch
mehrere auf einmal, oder auf das Fenster gezogen. Pflanzenebenen, eigene
Objektebenen (Bo2, Schematics, Strukturen, ihre Objekte aus der Datei
gelesen), Bodendeckschichten, unterirdische Taschen und kombinierte Ebenen
(mit einem mit ihnen geschriebenen eigenen Gelände) werden zu Ebenen von
Massif, wie aus einer `.world`; Tunnel-, schwebende und eigene
Anmerkungsebenen werden nicht übernommen. Ein Bericht sagt, was jede Datei
wurde und was sie enthielt, das Massif weggelassen hat – Einstellungen von
Objekten, die Massif nicht hat (Kollision, Laubzerfall, Fundamente…), die
Ränder und das Rauschen einer Bodendeckschicht. Die eigenen Ebenen der Karte
werden nie geändert: Eine Ebene der Datei mit dem Namen einer Ebene der
Karte kommt als eigene Ebene herein.
[Ebenen](layers.md) hat die ganze Tabelle.

## Anmerkungen {#annotations}

**Anmerkungen** (das Werkzeug **Anmerkungen**, in der Gruppe Malen) markieren die Karte in Farbe, wie die von WorldPainter: wo eine Stadt hinkommt, eine Straße zu bauen, ein Fluss zu graben ist. Sie werden in jedem Ansichtsmodus über die Karte und auf das Land der 3D-Ansichten gezeichnet und werden **nie exportiert**. Die rechte Maustaste radiert sie aus.

- **Farben**: die fünfzehn von WorldPainter, dann die eigenen **Anmerkungsebenen** der Karte. Die Schaltfläche **Farbe** in den Einstellungen des Werkzeugs öffnet eine Farbauswahl: Ausgehend von einer der fünfzehn fügt sie eine eigene Farbe der Karte hinzu (mit der Karte gespeichert, bis zu 240, nach den fünfzehn angezeigt); ausgehend von einer eigenen Farbe der Karte ändert sie diese Farbe, und die damit gemalten Markierungen ändern sich mit. Jede Farbe malt in ihrer eigenen Farbe.
- **Anmerkungsebenen**: **+** neben Anmerkungen im Panel **Ebenen** erstellt eine, mit eigenem Namen und eigener Farbe, wie die eigenen Anmerkungsebenen von WorldPainter. Die fünfzehn Farben ersetzen einander auf einem Block; Anmerkungsebenen nicht: Jede ist eine eigene Ebene, über den Farben und über den anderen Ebenen, sodass mehrere dieselben Blöcke markieren können, als Masken (Biome, Baumgrößen, Fließlinien, die Farben des Landes). Pinsel und Kurven malen die gewählte über das, was da ist; die rechte Maustaste radiert nur diese aus. Die Karte und die 3D-Ansicht zeichnen jede in ihrer Farbe und Deckkraft, eine über der anderen; das Panel **Info** listet sie alle auf; das **Nur auf** eines Filters findet jede, wo immer sie ist. Jede wird mit ihrem Namen unter den Farben aufgeführt, oder in ihrer Palette: Anmerkungsebenen werden mit den anderen Ebenen in Paletten sortiert, und das Auge und Solo einer Palette zeigen und verbergen auch sie. Ein Klick malt mit einer, ein Doppelklick benennt sie um, ihr Auge zeigt oder verbirgt nur sie (ihre Markierungen bleiben erhalten), und ihr Menü stellt ihre Farbe und Deckkraft ein, findet sie auf der Karte, zeigt sie allein (Solo), verschiebt sie nach oben oder unten oder in eine andere Palette (oder ziehe sie auf eine andere Anmerkungsebene, um sie darüber oder darunter zu legen, wie die anderen Ebenen), und **Entfernen** löscht sie mit ihren Markierungen (ein Schritt zum Rückgängigmachen; die anderen Ebenen behalten ihre Nummern). Eine Ebene in einer Palette wird nur dort aufgeführt, nicht unter den Farben, und das Auge ihrer Palette zeigt oder verbirgt sie auch dann, wenn alle Anmerkungen ausgeblendet sind; das Auge aller Anmerkungen zeigt oder verbirgt die Farben und die Ebenen, die in keiner Palette sind. Wie in WorldPainter wird die Ebene, mit der du zu malen beginnst, angezeigt, egal welches Auge sie verborgen hat. Die Anmerkungsebenen einer WorldPainter-Welt werden als solche importiert, Überlappungen erhalten, jede in der Palette, in die sie einsortiert war, und ebenso eine WorldPainter-Ebene, die **nicht exportiert** werden soll (ein Platzhalter, der markiert, wo etwas hinkommt): Sie kommt als Anmerkungsebene mit ihrem Namen herein, markiert, wo sie gemalt war, statt als die Pflanzen oder Blöcke, die sie enthält.
- **Deckkraft**: Jede Farbe hat ihre eigene (75 %, sofern nicht eingestellt), in den Einstellungen des Werkzeugs.
- **Alle zeigen oder ausblenden**, auf der Karte und in 3D: das Auge in den Einstellungen des Werkzeugs und neben den Farben im Panel Ebenen, die Stift-Schaltfläche in der Kopfzeile der Karte oder **Ansicht ▸ Anmerkungen anzeigen**.
- **Kurven**: **Kurve** oben in den Einstellungen des Werkzeugs, anstelle von **Pinsel**, zeichnet Anmerkungen als Kurven, wie das Path-Werkzeug von Axiom: Klicke, um Punkte zu setzen, ziehe einen Punkt, um ihn zu verschieben, ziehe die Kurve, um einen Punkt hinzuzufügen, rechtsklicke einen Punkt (oder Delete), um ihn zu entfernen. **Glätten** (ein Spline durch jeden Punkt), **Bézier** (zwei Griffe am gewählten Punkt) oder **Gerade**. Sie wird als das Band gezeichnet, das sie malen wird, von ihrer **Startbreite** bis zu ihrer **Endbreite**, bis **Kurve malen** (Enter) sie in einem Schritt zum Rückgängigmachen malt. Escape verwirft sie.
- **Maske importieren** malt Anmerkungen aus einem Farbbild, wobei jedes Pixel die nächstliegende Farbe nimmt (siehe [Maske importieren](#import-mask)), und Skripte lesen und schreiben sie (siehe [Skripte](#scripting)).

![Das Werkzeug Anmerkungen: die Farben von WorldPainter, eine auf die Karte gemalte Anmerkung](images/annotations-tool.png)

## Pakete {#packs}

**Pakete** ist die Bibliothek fertiger Dinge zum Malen, damit eine neue
Karte ausgestattet werden kann, ohne etwas einzurichten, wie in WorldPainter
Modernised. Es ist der zweite Reiter des Panels Ebenen (**Diese Karte** ·
**Pakete**) und ein eigener Editor in der Bereichsauswahl. Ein Klick auf ein
Element fügt es der Karte hinzu und wählt es zum Malen, mit seinem Werkzeug;
ein Klick auf eines, das die Karte schon hat (mit einem Punkt markiert),
wählt es erneut. Ein Suchfeld filtert sie.

![Das Panel Pakete und seine Kategorien](images/packs-panel.png)

| Abschnitt | Enthält | Wird zu |
|---|---|---|
| Bäume | Hohe Fichten, schlanke Fichten, Tannen, Lärchen, Riesenmammutbäume, große Eichen, Blasseichen, Birken, Kirschbäume, Akazien, Weiden, Regenwaldriesen, Palmen, tote Bäume, Büsche, Azaleenbüsche – je acht, in verschiedenen Größen und Formen, und acht kleinere (Büsche und kleine Bäume), die nur dort stehen, wo Baumgrößen sie verlangen | Eine Objektebene (Büsche und Azaleenbüsche: eine Unterholz-Ebene) |
| Flowers | Wildblumenwiese, Blumenmischung, Tulpenfeld, Sonnenblumenfeld, Rosen und Flieder, Frühlingsblumen, Rosa Blütenblätter, Sumpfblumen | Ein Bodenbewuchs |
| Plants & ground cover | Gras und Blumen, dichtes Gras, Waldfarne, Waldboden, Beerensträucher, trockenes Gras, Wüstenpflanzen, Dschungel-Unterwuchs, Blasser Garten, Pilzflecken, Kürbisse und Melonen | Ein Bodenbewuchs |
| Water plants | Seegras und Seetang, Korallengarten, Zuckerrohr | Ein Bodenbewuchs |
| Mixes | Gras, Erde und Boden, Stein, Sand und Ufer, Klippenschichten, Schnee, Eis und Vulkangestein, bebaute Flächen | Ein Gelände |

Die Bäume werden von Massif erzeugt, immer auf dieselbe Weise, so wie das
Baumpaket von WorldPainter Modernised sie erzeugt; ihr Laub zerfällt nie.
Die Mischungen legen ihre Blöcke einzeln, in **Flecken** von wenigen Blöcken
Durchmesser, oder, bei den Klippenschichten, in **Bänken**: waagerechte
Bänder, die sich nach oben wiederholen, jeder Block so dick wie sein Anteil,
leicht geneigt und gewellt, durch das ganze Land hindurch, sodass Klippen sie
zeigen. Einmal hinzugefügt, ist jedes eine Ebene wie jede andere: ihre
Einstellungen in den Werkzeug-Einstellungen, nach Belieben zu ändern.

Ein Export für eine ältere Version des Spiels macht aus dem, was sie nicht
hat, das Nächstliegende, das sie hat: Kirschbäume werden zu Birken,
Blasseichen zu Schwarzeichen, die Mangrovenblätter der Weiden zu
Eichenblättern, wobei die Ausrichtung ihrer Stämme und die Beständigkeit
ihres Laubs erhalten bleiben.

### Pakete teilen {#sharing-packs}

Pakete können aus einer Karte erstellt und geteilt werden, damit die
Community die Bäume, Pflanzen und Mischungen tauschen kann, die sie
eingerichtet hat.

**Datei ▸ Paket exportieren…** erstellt ein Paket aus den Ebenen der Karte.
Sein Dialog listet die Objektebenen der Karte auf sowie ihre
Bodenbewuchse und Geländemischungen, die nicht zu denen gehören, die jede
neue Karte hat; hake die an, die das Paket enthält. Gib ihm einen
**Namen**, einen **Autor** (für das nächste Mal gemerkt) und eine
**Beschreibung**. Sein **Bild** wird aus dem gezeichnet, was es enthält,
nebeneinander, oder **Wählen…** eines (ein PNG oder ein JPEG, in 512 × 512
eingepasst). **Exportieren…** schreibt die `.massifpack`-Datei.

Ein Paket wird auf jedem dieser Wege zu **deinen Paketen** hinzugefügt:

- **Datei ▸ Paket importieren…** oder die Schaltfläche **Importieren…** des
  Panels Pakete;
- die Datei auf das Fenster von Massif ziehen, auf den Startbildschirm oder
  über eine Karte;
- sie aus dem Finder oder Explorer öffnen (ein Doppelklick: Massif ist für
  den Typ `.massifpack` zuständig, wie für `.massif`).

Deine Pakete kommen zuerst im Panel Pakete, jedes unter seinem Bild, seinem
Namen und seinem Autor („von Nedgar · 3 Dinge“; seine Beschreibung
erscheint beim Darüberfahren). Ihre Dinge sind Kacheln wie die von Massif
selbst: Ein Klick fügt eines der Karte hinzu und wählt es zum Malen. Hat die
Karte eine Ebene dieses Namens, die nicht dieselbe ist, kommt die des Pakets
als „Name (Pack)“ herein, die der Karte bleibt, wie sie war. Die Suche
findet ein Paket über seinen Namen oder seinen Autor. Das Menü **⋯** jedes
Pakets hat **Kopie exportieren…**, um es weiterzugeben, und
**Entfernen…**; Karten behalten die Ebenen, die sie aus einem entfernten
Paket übernommen haben.

Beim Importieren eines Pakets, dessen Namen eines deiner Pakete schon hat,
wirst du gefragt, ob du es **ersetzen** oder **beide behalten** willst, das
neue unter einem anderen Namen.

**Was eine Paketdatei enthält.** Ein `.massifpack` ist ein Zip-Archiv:
`manifest.json` (sein Format, `massif-pack`, und die Version dieses Formats,
dann sein Name, Autor, Beschreibung und die Version von Massif, die es
geschrieben hat); `content.json` (seine Bewuchse, Gelände, Objektebenen und
Objekte, jeder Block mit seinem Zustand wie `minecraft:oak_log[axis=y]`);
`objects/<n>.bin` (die Blöcke jedes Objekts); und `preview.png`. Ein
neueres Massif liest jede ältere Version des Formats; ein älteres sagt, wenn
ein Paket ein neueres Massif braucht.

**Sicherheit.** Ein Paket kommt von jemand anderem, daher prüft Massif es
vollständig, bevor es hinzugefügt wird, und lehnt es als Ganzes ab, wenn
etwas nicht stimmt: eine Datei über 64 MB, mehr als 2048 Einträge, ein
Eintrag, der sich auf über 32 MB entpackt (160 MB insgesamt) oder auf etwas
anderes als die angegebene Größe, eine fehlgeschlagene Prüfsumme, eine
verschlüsselte oder unbekannte Art von Eintrag, ein Eintrag, dessen Name
`..`, eine Wurzel, ein Laufwerk oder einen Backslash enthält, ein
Blockzustand, der keiner ist, ein Objekt mit mehr als 16 Millionen Blöcken
oder mit Verweisen auf Blöcke, die es nicht hat, ein Bild über 1024 × 1024.
Ein Paket enthält nur Blöcke und Einstellungen: Nichts darin wird je
ausgeführt, und kein Name darin wird je zu einem Pfad. Massif schreibt seine
eigene Kopie jedes hinzugefügten Pakets in seinen Ordner (Application
Support oder AppData), nach dem Paket benannt.

## Bodenbewuchs {#ground-covers}

Das Werkzeug **Bodenbewuchs** (Gruppe Malen) malt, was auf dem Boden wächst:
Gras, hohes Gras, Blumen, Farne, Pilze, tote Büsche, Schnee, Seegras, Frost
und Lava sind bei jeder Welt dabei, und **Neuer Bewuchs** erstellt einen
eigenen. Ein Bewuchs ist eine Mischung von Blöcken mit ihren Gewichten – die
Blumen einer Wiese oder ein beliebiger Block, eingetippt oder aus den Blöcken
des Spiels gewählt – mit seiner Farbe auf der Karte und der **Deckkraft**,
mit der er erscheint, einer **Dichte** (dem Anteil des gemalten Bodens, auf
dem etwas wächst), einer **Höhe** (Zuckerrohr und Kaktus 1 bis 3 Blöcke),
**Nur auf Erde** (Gras, Erde, Podsol, Moos, Schlamm: Pflanzen fallen im
Spiel von Sand und Stein ab) und **Unter Wasser** (Seegras, Korallen). Die
rechte Maustaste entfernt einen Bewuchs. Der Pinsel, seine Intensität und
seine Optionen (Höhenband, Neigung, nur auf einem Gelände…) gelten wie bei
jedem Malen; die Pipette nimmt den Bewuchs unter dem Zeiger auf.

![Die Einstellungen eines Bodenbewuchses: seine Pflanzen und ihre Anteile](images/ground-cover.png)

Bewuchs wächst auf der obersten Oberfläche einer Spalte – dem Boden, der
Oberseite einer schwebenden Insel, dem Boden, den eine Aushöhlung freilegt –,
nie unter einem Überhang. Wo jede Pflanze wächst, wird Spalte für Spalte aus
dem Startwert der Welt bestimmt, sodass Karte, 3D-Ansicht und Export
übereinstimmen. Hineingezoomt zeigt die Karte die Farbe des Bewuchses mit
seiner Deckkraft in jeder Spalte, in der etwas wächst, und heller (zwei
Fünftel davon), wo der Boden kahl bleibt; aus der Ferne den Mittelwert aus
beidem: Je dichter ein Bewuchs wächst, desto mehr von seiner Farbe ist zu
sehen, und bei 0 % bleibt sein gemalter Boden sichtbar. Die 3D-Ansicht zeigt
jede Pflanze in ihrer eigenen Farbe (Löwenzahn gelb, Mohn rot, Kornblumen
blau…). Hohe Pflanzen werden in ihren zwei Hälften geschrieben; Versionen
des Spiels ohne eine Pflanze bekommen die nächstliegende, die sie haben
(kurzes Gras ist vor 1.20.3 Gras, Kornblumen sind vor 1.14 Blaue Orchideen,
und vor 1.13 sind Pflanzen nummeriert, hohe als doppelte Pflanzen).

## Eigene Objekte {#custom-objects}

Das Werkzeug **Objekte** (in Deko, neben Bodenbewuchs) malt, wo Objekte
stehen. **Objekte importieren…** in seinen Einstellungen – oder auf das
Fenster gezogene Dateien – liest sie aus:

![Die Einstellungen einer Objektebene: ihre Objekte, ihre Größen und wie sie stehen](images/object-layer.png)

| Datei | Aus |
|---|---|
| `.schem` | WorldEdit und FAWE (Sponge-Schematics, Versionen 1 bis 3) |
| `.schematic` | MCEdit, Schematica und altes WorldEdit (vor 1.13 nummerierte Blöcke, in die heutigen umgewandelt: Stämme und ihre Achse, Laub, Blumen, Stufen, Treppen…) |
| `.bp` | Axiom-Blueprints |
| `.litematic` | Litematica (alle seine Regionen in einem Objekt) |
| `.nbt` | Konstruktionsblöcke |

Luft und Konstruktionsleere werden weggelassen; ein Objekt steht auf seiner
untersten Schicht, die nicht Erde oder hängende Pflanzen ist – dem Fuß eines
Stamms –, und die Erde, mit der ein Baum kopiert wurde, kommt in den Boden.
Zusammen importierte Dateien ergeben eine Ebene, und jede Ebene hat ihre
Objekte mit ihren Gewichten, einen **Abstand** (die Seite der Quadrate
ihres Rasters: höchstens ein Objekt in jedem), eine **Dichte** (den Anteil
der Quadrate, die eines bekommen), zufälliges **Drehen** und **Spiegeln**
(ihre Blöcke folgen: Stämme liegen entlang der neuen Achse, Treppen und
Ranken zeigen in die neue Richtung), **Nur auf Erde**, **Unter Wasser**,
**Einsinken** (wie tief sie in den Boden gehen) und **Boden ersetzen**
(sonst nehmen ihre Blöcke nur den Platz von Luft, Wasser und Pflanzen ein).
Die rechte Maustaste entfernt eine Ebene; Objekte hinzufügen… liest weitere
Dateien in eine Ebene.

### Bäume wachsen lassen {#growing-trees}

**Bäume wachsen lassen…**, in den Einstellungen des Werkzeugs Objekte und
neben Objekte hinzufügen… in denen einer Ebene, lässt Bäume aus wenigen
Einstellungen wachsen, statt sie aus Dateien zu lesen. Beginne mit einer Art
(Eiche, Fichte, Birke, Kirsche, Palme, Weide, Akazie, Toter Baum, und zwei
Riesen: Riesenmammutbaum, etwa hundert Blöcke hoch, und Große Eiche) und
ändere, was ihn ausmacht:

| Einstellung | Was sie bewirkt |
|---|---|
| Höhe, Stammbreite | Die Größe des Baums, bis zu 128 Blöcke hoch und 9 breit; jeder Startwert variiert sie ein wenig |
| Hauptäste | Wie viele Hauptäste den Stamm verlassen, in einer Spirale (in Quirlen bei einem Kegel) |
| Hängen, Zur Sonne | Wie stark sich Äste unter ihrem Gewicht nach unten biegen und sich zum Licht hin aufrichten |
| Crown | Kegel, Rund, Schirm (flache Büschel), Hängend (Vorhänge aus Laub), Palme (Wedel) |
| Größe der Büschel, Dichte | Die Laubbüschel an den Enden der Zweige; 0 % für einen kahlen Baum |
| Holz, Blätter | Die Blöcke |
| Survival-freundlich | Nur Stämme und Laub, die Blöcke, die ein Baum des Spiels hat |
| Weitere Einstellungen | Die Verbreiterung des Stamms, wie weit sie hinaufreicht, wo die Hauptäste beginnen, Astebenen (1 bis 4), ihr Winkel, ihre Länge und wie krumm sie wachsen |

Der Stamm verbreitert sich an seinem Fuß zu Wurzeln, geglättet mit Treppen
und Stufen; dickes Holz sind entlang ihrer Achse gelegte Stämme, dünnere Äste
Mauern (aus dem Stein, der der Rinde am nächsten kommt), die dünnsten Zäune
(aus den Brettern, die ihr am nächsten kommen), die im Laub verschwinden,
dessen Büschel Lücken lassen, durch die das Holz hindurchscheint; jedes Blatt
ist beständig und in der Reichweite des Spiels zum Holz (die Wedel einer
Palme reichen weiter). Nichts schwebt: Jeder Block hängt am Stamm. Das Bild
zeigt den Baum des Startwerts und darunter die der nächsten vier Startwerte;
ein Klick auf einen übernimmt seinen Startwert. **… Bäume zu einer neuen
Ebene hinzufügen** erstellt eine Objektebene aus so vielen Varianten, wie
Bäume angibt, jede aus dem nächsten Startwert gewachsen; **Zu … hinzufügen**
fügt sie der gewählten Ebene hinzu. Büsche und kleine Bäume für Baumgrößen
wachsen mit ihnen, mit Gewicht 0, wie bei den Bäumen der Pakete. Dieselben
Einstellungen und derselbe Startwert lassen immer denselben Baum wachsen. Ein
Baum, der zu hoch ist, um dort, wo er gemalt ist, unter die Obergrenze der
Welt zu passen, wird dort weggelassen statt abgeschnitten, auf der Karte, in
der 3D-Ansicht und im Export gleichermaßen. Einen Riesen von 120 Blöcken
wachsen zu lassen, dauert etwa 30 ms.

Wo jedes Objekt steht, wird aus dem Startwert der Welt bestimmt, Quadrat für
Quadrat, dort, wo die Ebene auf die Oberfläche des Landes gemalt ist: Die
Karte zeichnet die Objekte hineingezoomt von oben mit ihren Schatten, die
3D-Ansicht Block für Block in ihren Farben (denen des Spiels, wenn seine
Blöcke geladen sind), und der Export schreibt sie vollständig, über Chunks
und Kacheln hinweg, für jede Version, in der die Blöcke existieren.
Blockobjekte (Inhalt von Truhen, Text von Schildern) und Objekte (Entities)
werden nicht übernommen.

## Wasser {#water}

Die Gruppe **Wasser** enthält drei Werkzeuge, die in jeder Höhe arbeiten: Der Meeresspiegel ist keine Grenze.

- **Wasserpinsel**: legt Wasser unter den Pinsel, in der Höhe, die die Werkzeug-Einstellungen angeben; die rechte Maustaste entfernt es.
- **Fluten**: Ein Klick füllt das Becken darunter mit Wasser, wie ein Eimer es täte, bis dahin, wo es überlaufen würde; ein Klick auf Wasser hebt es um einen Block, die rechte Maustaste senkt es um einen Block, **Shift + Rechtsklick** lässt es ganz ab. Gedrückt halten, um zu wiederholen.
- **Fluss**: Klicke eine Quelle an, und das Wasser findet seinen eigenen Weg hinunter zum Meer (siehe [Flüsse](#rivers)).

Die Einstellung **Lava** einer neuen Karte und der Bodenbewuchs **Lava** geben Lava statt Wasser. In die Welt geschriebenes Wasser hält, wie das Spiel es hält (siehe [Wasser im Spiel](#water-in-the-game)).

![Fluten in der Hand: seine Werkzeug-Einstellungen neben der Karte](images/flood-tool.png)

### Fluten und ablassen {#flood-and-drain}

Die Gruppe Wasser hat drei Werkzeuge: den **Wasserpinsel**, **Fluten** und
das Werkzeug **Fluss**. Sie arbeiten in jeder Höhe, wo immer du sie
einsetzt; der Meeresspiegel ist keine Grenze.

![Ein in einer Senke gefluteter See, gesehen in der 3D-Ansicht](images/flood-lake.png)

**Wasserhöhe.** Wasserpinsel und Fluten nehmen die Höhe des Wassers jeweils
aus einer Auswahl in den Werkzeug-Einstellungen, mit einer Zeile darunter,
die in einfachen Worten sagt, was passieren wird:

Für Fluten ist diese Höhe der Pegel einer neuen Füllung auf trockenem Land:
Ein Klick auf Wasser hebt es immer um einen Block, egal was gewählt ist.

- **Wo ich beginne** (Wasserpinsel): Jeder Strich füllt bis zu der Höhe, an
  der er beginnt, der Wasseroberfläche dort oder einen Block über dem
  Boden. **Wo ich klicke** (Fluten, und worauf es steht, bis du etwas
  anderes wählst): Das Wasser, das du beim Klicken ausgießt, läuft den Hang
  hinunter in die Senke darunter und füllt sie bis zum tiefsten Punkt ihres
  Rands, wo es überlaufen würde; ein See, der schon darin liegt, zählt als
  ihr Boden. In einer Senke geklickt, ist das die angeklickte Senke.
- **Meeresspiegel (63)**: Das Wasser wird bis zum Meeresspiegel der Karte
  gelegt.
- **Fest**: bis zu einem eigenen Pegel, eingestellt im Feld **Stufe**, das
  in diesem Modus erscheint. Das ist der Pegel des Wassers, keine Grenze:
  Der Wasserpinsel lässt Boden auf oder über diesem Pegel trocken und sagt
  das. Fluten, auf Land geklickt, das so hoch wie dieser Pegel oder höher
  liegt, füllt stattdessen die Senke, in die das Wasser läuft, wie Wo ich
  klicke, und sagt das am Zeiger (**Über y 63: füllt stattdessen diese
  Senke, bis y 118**) und noch einmal, wenn es fertig ist.

Über der Karte sagt ein Hinweis am Zeiger, was das Werkzeug dort tun würde:
**Füllt bis y 74** (der Wasserpinsel), **Bis y 63 füllen**, **Läuft in eine
Senke: füllt sie bis y 104** (mit einem Ring um die Senke und einer
gepunkteten Linie dorthin) oder **Dieses Wasser auf y 64 anheben**
(Fluten), **Höhengrenze y 80 erreicht**, oder warum der Boden trocken
bleibt (**Bleibt trocken: Der Boden liegt auf y 62 oder höher.**), sodass
ein Pegel nie eine Überraschung ist. Von einer älteren Version gespeicherte
Einstellungen werden übernommen: Ab dem Klick ist Wo ich beginne, aus ist
Fest auf dem eingestellten Pegel, beim Wasserpinsel; die Wasserhöhe von
Fluten kehrt zu Wo ich klicke zurück, bis du eine wählst.

**Fluten.**

- Auf trockenes Land geklickt, setzt es dort Wasser hin: in die angeklickte
  Senke oder, an einem Hang oder auf einer Hügelkuppe, in die Senke, in die
  das Wasser hinunterläuft, bis dahin, wo es überlaufen würde (mit
  Meeresspiegel oder Fest unter dem angeklickten Land den angeklickten
  Bereich, wo immer das Land tiefer liegt). Pfützen von weniger als einem
  Dutzend Spalten auf dem Weg werden übersprungen. Die Meldung sagt, wohin
  es ging: **230 Spalten bis 104 geflutet** oder **Das Wasser ist in eine
  Senke gelaufen: 230 Spalten bis 104 geflutet**. Läuft es in einen See, der
  nicht voll ist, hebt es ihn bis zu seinem Rand an. Wo das Wasser
  weglaufen würde (ins Meer, aus der Karte, mehr als 256 Blöcke hinunter oder
  hinaus auf weites flaches Land), füllt es stattdessen die nächste Senke
  innerhalb von 64 Blöcken um den Klick (**Keine Senke hier: die nächste
  gefüllt, 140 Spalten bis 96**). Nur wenn keine Senke in der Nähe ist,
  fragt es zuerst: Würde man das Wasser einen Block über der Stelle stehen
  lassen, würde es sich überall ausbreiten, wo das Land tiefer liegt, und
  die Frage sagt, über wie viele Spalten und bis zu welchem Pegel; **Trotzdem
  fluten** flutet (ein Schritt zum Rückgängigmachen, nur innerhalb der
  Auswahl, wenn es eine gibt), **Abbrechen** lässt die Karte, wie sie war.
  Mit ausgeschaltetem **Vor dem Fluten über eine Senke hinaus warnen** flutet
  es sofort.
- Auf Wasser geklickt, egal welche Wasserhöhe gewählt ist, hebt es diesen
  Wasserkörper um einen Block: Es bedeckt das Ufer einen Block darüber, so
  weit es reicht. Ein See auf y 63, angeklickt mit Fest auf y 63, steigt auf
  y 64. Am Rand seiner Senke, wo ein Block mehr überlaufen würde, fragt es
  zuerst, wie oben. An der Höhengrenze, wenn sie eingeschaltet ist, bleibt es
  stehen und sagt **Höhengrenze y 80 erreicht**.
- Seine **rechte Maustaste** senkt den angeklickten Wasserkörper um einen
  Block: Seine oberste Schicht verschwindet, und das freigelegte Ufer bleibt,
  wie der Boden war. Wenn die letzte Schicht verschwindet, ist das Wasser
  weg. **Shift + Rechtsklick** lässt den ganzen Wasserkörper auf einmal ab.
  (Fluten hat das Werkzeug Ablassen ersetzt: Ein in deinen Einstellungen
  gespeichertes Ablassen ist jetzt Fluten.)
- **Gedrückt gehalten** macht jede Taste weiter, einen Block nach dem
  anderen, im Tempo von **Haltetempo** in den Werkzeug-Einstellungen
  (standardmäßig 6 Blöcke pro Sekunde): bis zum Rand der Senke (oder darüber
  hinaus, wenn Vor dem Fluten über eine Senke hinaus warnen aus ist), nie
  über die Höhengrenze oder die Obergrenze der Welt, hinunter bis zum Grund.
  Die 2D-Karte und die 3D-Ansichten folgen dabei, und der ganze Druck ist
  ein Schritt zum Rückgängigmachen.
- Eine Flutung ändert **höchstens 67.108.864 Spalten** (ein Quadrat von rund
  8.000 Blöcken Seitenlänge), alle oder keine: Eine, die mehr bedecken
  würde, ein so großer Wasserkörper, der gesenkt oder abgelassen werden
  soll, oder Wasser, das einen Block über die Stelle hinaus angehoben würde,
  an der es sich so weit ausbreiten würde, bleibt, wie es war, und die
  Meldung sagt warum (**Zu viel Wasser für eine Flutung: Es würde mehr als
  67.108.864 Spalten bedecken. Nichts wurde geflutet.**). Auf halbem Weg
  angehalten, würde das Wasser abgeschnitten dort stehen, wo es aufhörte,
  eine Wasserwand über dem Land und dem Meer dahinter.

**Wasserpinsel.** Er legt Wasser unter den Pinsel in der gewählten
Wasserhöhe; die rechte Maustaste entfernt Wasser.

**Höhengrenze.** Unter den anderen Einstellungen eingeklappt, mit ihrem
Zustand im Titel (**Aus** oder die Grenze), ist **Wasserhöhe begrenzen** das
Einzige, was das Wasser deckelt: Jedes Wasserwerkzeug hält an der dort
eingestellten **Höchsten Stelle** an, egal welche Wasserhöhe, und sagt das,
wenn die Grenze unter der verwendeten Stelle liegt.

Alle halten sich an die Auswahl, und jeder Klick, jeder Druck und jeder
Strich ist ein Schritt zum Rückgängigmachen.

## Flüsse {#rivers}

Das Werkzeug **Fluss** (Gruppe Wasser) legt einen Fluss von seiner Quelle
aus an:

![Das Werkzeug Fluss in der Hand: seine Werkzeug-Einstellungen neben der Karte](images/river-tool.png)

- **Klick** auf Land: Der Fluss entspringt dort, und sein Wasser findet
  seinen eigenen Weg hinunter – den Hang hinab, einen Block nach dem
  anderen; eine Senke, auf die es trifft, füllt sich bis dahin, wo sie
  überläuft, und von dort geht es weiter – zum Meer, in schon vorhandenes
  Wasser oder aus der Karte hinaus. Vor dem Klick zeigt das Darüberfahren,
  wohin das Wasser fließen würde.
- **Klick woanders**: ein weiterer Punkt, genau dort, wo du geklickt hast,
  und der Fluss endet dort; jeder weitere Klick auf das Land fügt am Ende
  einen Punkt hinzu, die schon gesetzten Punkte bleiben, wo sie sind. Der
  Weg von einem Punkt zum nächsten wird über das Land berechnet, wie Wasser
  ihn nehmen würde: entlang der Täler, so wenig ansteigend wie möglich, in
  das Wasser, auf das er trifft, nahe an der Linie zwischen den beiden. Die
  Punkte sind in der Reihenfolge nummeriert, in der der Fluss sie
  durchläuft: die Quelle blau, das Ende dunkel.
- **Klick auf den Fluss**, oder ziehe ihn, irgendwo entlang seines Laufs, um
  ihn zu biegen: ein Punkt, den er passieren muss, zwischen den beiden
  Punkten, die dieser Abschnitt verbindet. Ziehe einen Punkt (seinen Griff,
  den nummerierten Kreis), um ihn zu verschieben: Nur er bewegt sich, um so
  viel wie der Zeiger, und ein Klick auf einen Griff ohne Ziehen bewegt
  nichts. **Rechtsklicke** einen Punkt, um ihn zu entfernen: Die anderen
  bleiben, der Punkt vor dem Ende wird zum Ende und der nach der Quelle zur
  Quelle.
- **Fluss graben** (oder Enter) gräbt ihn, ein Schritt zum
  Rückgängigmachen; **Abbrechen** (oder Esc) verwirft ihn. Die Leiste über
  der Karte sagt, wie lang er ist und wohin er fließt.

Seine Einstellungen: **Breite** an der Quelle, **Zunahme** (wie stark er
flussabwärts wächst: bis zu fünfmal breiter und zweieinhalbmal tiefer an
seiner Mündung; unterwegs, je mehr Land in ihn entwässert, so wie Wasser
seinen Weg über den Boden um ihn herum findet: Er verbreitert sich über rund
dreißig Blöcke, wo ein Tal in ihn mündet, kaum entlang eines Abschnitts, der
nichts sammelt), **Tiefe**, **Erosion** (wie stark er das Land neben seinem
Bett abträgt: ein breiteres Tal), **Ufer**, **Seen** (welche Senken sich
füllen: nur tiefe, jede oder keine – durch die anderen schneidet er eine
Schlucht), das Gelände seines Betts und ein Flussbiom auf seinem Wasser.

- Der Lauf wird natürlich gemacht, bevor er gezeigt und gegraben wird. Wo er
  bis auf eine Breite an eine frühere Stelle zurückkehrt (Wasser, das eine
  flache Senke füllt, mäandert um sie herum), geht er stattdessen gerade
  hindurch, es sei denn, das würde ansteigen; seine Strecken entlang des
  Rasters (die über Senken und über das Land gefundenen Wege gehen von Zelle
  zu Zelle) werden über etwa seine Breite geglättet, ohne einen Hang
  hinaufzuwandern; und auf sanftem Gelände (ein Gefälle von weniger als
  einem Block auf zwanzig) mäandert er: eine Welle quer zu seinem Weg, etwa
  zehnmal so lang wie seine Breite und bis zu seiner halben Breite zu jeder
  Seite, kleiner, wo er aus seinem Tal klettern würde, keine nahe seinen
  Enden und den Punkten, durch die du ihn gezogen hast. Nichts davon
  verschiebt ihn um mehr als seine halbe Breite vom gefundenen Weg, noch
  über sich selbst oder auf sich selbst zurück: Ein Abschnitt zwischen zwei
  Punkten, der das täte, bleibt, wie er gefunden wurde. Dann läuft eine
  glatte Kurve durch alles, durch jeden Punkt, durch den du ihn gezogen hast,
  und bis zu dem Ende, das du angeklickt hast: Was gegraben wird, ist das,
  was gezeigt wurde. Während ein Punkt gezogen wird, wird sein Weg grob
  berechnet; losgelassen fein, entlang des gezeigten Wegs statt durch ein
  anderes Tal.
- Das Wasser fließt von der Quelle abwärts. Sein Pegel entlang des Flusses
  ist der niedrigste, den das Land bis dahin zulässt, ein wenig unter den
  Ufern: Er steigt flussabwärts nie an, egal welche Buckel.
- Wo das Land wirklich steil ist (der Fluss würde über die nächsten 24
  Blöcke sieben Blöcke oder mehr fallen, ein Gefälle von rund 30 %), fällt
  er von Becken zu Becken, statt alle paar Blöcke um einen Block
  hinabzusteigen: Sein Wasser bleibt eben in einem in den Hang gegrabenen
  Becken und fällt dann drei bis fünf Blöcke in das nächste, je steiler,
  desto höher, mit einem unter jedem Fall gegrabenen Tosbecken, ein Viertel
  breiter ausgerundet. Auf sanfterem Gelände (auch ein Tal mit 10 oder 20 %
  hinab) steigt er Block für Block ab, als Stromschnellen. Durch einen See
  oder einen Fluss auf seinem Weg behält er deren Pegel und fällt nie unter
  das Wasser, in dem er endet.
- Seine Form folgt dem Land. Auf sanftem Gelände ist der Fluss etwas
  breiter, über einem flachen Bett mit gerundeten Seiten; wo das Land steil
  ist (ein Gefälle von 12 % oder mehr über 16 Blöcke in beide Richtungen),
  ist er schmaler und ein Viertel flacher, V-förmig eingeschnitten. Seine
  Breite schwankt um etwa ein Zehntel über rund fünfzig Blöcke, wie die
  eines echten Flusses.
- Das Bett ist in der Mitte `depth` tief und steigt zum Wasserrand an; die
  Ufer steigen sanft zum Boden zurück, mindestens über die gewählte Breite
  und über das Zweieinhalbfache dessen, wie tief der Fluss unter dem Land
  ringsum liegt (höchstens 48 Blöcke): ein Tal, das zum Wasser hin abfällt,
  nicht die Wände eines Grabens. Die Ufer folgen dem Pegel des Flusses,
  geglättet über rund zwanzig Blöcke in beide Richtungen, als ein Tal: Nach
  einem Fall fallen sie als Rampe ab statt als Stufe, und keine Reihe von
  Absätzen säumt sie. Nur der Boden wird abgesenkt, außer bei einem Ufer,
  das zum Boden zurückgehoben wird, um das Wasser zu halten.
- Wo das Wasser langsam fließt, auf sanftem Gelände, hat das Bett Flecken
  aus Ton zwischen seinem Kies.
- Ein Lauf, der auf einem Fluss beginnt, ist ein Seitenarm, der ihn auf
  seinem Pegel verlässt; einer, der auf einem Fluss oder einem See endet, ist
  ein Nebenfluss, der auf seinem Pegel in ihn mündet. Zwei Seitenarme, die
  sich wieder treffen, ergeben einen geteilten Flusslauf.
- Das Bett bekommt ein Gelände (standardmäßig Kies), das Wasser ein
  Flussbiom. Seine Flachwasserbereiche sind Sand: die Ränder des Betts, die
  Innenseite seiner Biegungen, wo die Strömung langsam ist, mit einem
  Strandstreifen am Fuß des Ufers dort.
- Ins Meer hinein verbreitert sich der Fluss nicht: Sein Kanal geht unter
  dem Wasser weiter, in den Meeresboden geschnitten und an ihm hinab, immer
  flacher, bis er im Boden ausläuft (oder nach dem Sechsfachen seiner
  Breite), dabei höchstens ein Drittel breiter werdend; sein Boden ist Sand,
  mit einem Sandfächer, wo er endet, und das Biom des Flusses geht allmählich
  in das des Meeres über. Sein Wasser liegt nie unter der Meeresoberfläche,
  auch wo es das Meer über einen Strand auf Höhe des Wassers erreicht.
- Die Seen und Flüsse, in die er fließt, behalten ihren Boden, ihr Gelände
  und ihr Wasser.

Der Pegel des Wassers ist ein ganzer Block pro Spalte, daher steht es entlang
des Flusses in Stufen. Die 3D-Ansicht und 3D-Formen zeichnen jede Stufe so
wie das Spiel: fließendes Wasser, das über das tiefere Wasser gegossen ist,
seine Oberfläche vom Wasser darüber abfallend (ein Fall: ein Vorhang davon
bis zum Wasser darunter), keine Wasserwand. Das Wasser bleibt in seinem
Bett: Wo ein Ufer tiefer gegraben wurde als das Wasser daneben, steigt das
Ufer zu dem Boden zurück, den es brauchte, um es zu halten, und wo es das
nicht kann, sinkt das eigene Wasser des Flusses auf die Höhe des Ufers.
Wasser, das vor dem Fluss auf der Karte war (von Hand gemalt oder aus
WorldPainter übernommen), wird nie abgesenkt. Bearbeiten ▸ Ganze Karte ▸
Flüsse hält sein Wasser auf dieselbe Weise.

### Wasser im Spiel {#water-in-the-game}

Minecraft lässt das Wasser einer exportierten Welt still, bis sich ein Block
daneben ändert: Dann fließt jeder Wasserblock mit offener Luft daneben
hinein. Zwei Quellen neben demselben Block ergeben eine neue Quelle, sodass
ein Becken eine Stufe unter einem anderen auf den oberen Pegel steigt, dann
das nächste, bis das Wasser über seine Ufer tritt. Auf einer
WorldPainter-Karte mit Flüssen und Seen von 5.888 Blöcken Seitenlänge würden
so fast 400.000 Wasserblöcke entstehen, 157.000 davon über trockenem Land.

Der Export schreibt das Wasser so, wie das Spiel es hinterlässt, sobald
jeder Block davon aktualisiert ist, berechnet nach den eigenen Regeln des
Spiels: eine Reihe fließenden Wassers am Rand jeder Stufe, fallendes Wasser,
wo es abfällt. Nur wo zwei Quellen eine neue ergeben würden und ein Becken
steigen würde, werden die Quellen daneben stattdessen als fließendes Wasser
geschrieben, das sich über anderem Wasser nie ausbreitet. Das Spiel findet
dann nichts mehr zu ändern: Kein Becken steigt, nichts läuft über. Über Land
gemaltes Wasser, das tiefer liegt als das Wasser selbst (etwa an einem
Hang), läuft im Export dieses Land hinunter, wie es im Spiel täte. Blöcke
eigener Objekte, die in stehendem Wasser stehen und es halten können
(Zäune, Stufen, Treppen, Laub…), werden wassergeflutet geschrieben, ohne
Lufttasche. Eine Welt aus Lava wird wie bisher geschrieben.

## Straßen {#roads}

Das Werkzeug **Straße** (Gruppe Gelände formen) legt eine Straße durch auf
der 2D-Karte angeklickte Punkte und baut sie ins Land ein:

![Das Werkzeug Straße in der Hand: seine Werkzeug-Einstellungen neben der Karte](images/road-tool.png)

- **Klick** auf die Karte: wo die Straße beginnt; jeder weitere Klick fügt an
  ihrem Ende einen Punkt hinzu. Eine glatte Kurve läuft durch alle.
- **Ziehe einen Punkt**, um ihn zu verschieben; **ziehe die Straße**
  irgendwo zwischen zwei Punkten, um dort einen hinzuzufügen und ihn zu
  verschieben. **Rechtsklicke** einen Punkt oder drücke **Delete** (für den
  zuletzt gefassten Punkt), um ihn zu entfernen.
- **Straße bauen** (oder Enter) baut sie, ein Schritt zum
  Rückgängigmachen; **Abbrechen** (oder Esc) verwirft sie. Die Leiste über
  der Karte sagt, wie lang sie ist, wie steil sie höchstens ansteigt und wie
  viel davon auf Brücken liegt.

Ihre Einstellungen, in den Werkzeug-Einstellungen: **Breite** des ebenen
Wegs, **Ufer** (wie weit ihre Seiten ins Land auslaufen), **Steilste
Neigung** (in Prozent: 12 % steigt einen Block auf acht), **Oberfläche** und
**Brücken über Wasser** mit der **Fahrbahn**, aus der sie bestehen.

- Die Straße folgt dem Land, wo das Land sanft ist. Wo es steiler ist als die
  Grenze, schneidet die Straße durch die Buckel und füllt die Senken, jeweils
  zur Hälfte, sodass sie nie steiler als die Grenze ansteigt. Ihre beiden
  Enden treffen das Land, wie es ist.
- Über ihre Breite ist die Straße eben; darüber hinaus gehen die Ufer wieder
  ins Land über.
- **Oberfläche**: ein ausgetretener Pfad, eine Kiesmischung, eine
  Bruchsteinmischung, Steinziegel oder ein Holzbelag (den Geländen der Karte
  hinzugefügt, wenn eine Straße damit gebaut wird), jedes Gelände der Karte,
  das Rauschen des Malwerkzeugs oder der Boden, wie er ist. Nichts wächst auf
  der Straße (ihr Bodenbewuchs verschwindet), und kein Objekt steht auf ihr
  oder an ihren Rändern.
- **Über Wasser** überquert die Straße mit Brücken auf einer Fahrbahn von
  einem Block Dicke einen Block über der Wasseroberfläche, gelegt auf eine
  eigene Stufe namens **Bridges** (mit der ersten Brücke hinzugefügt); das
  Wasser und das Bett bleiben darunter, und die Straße steigt an beiden Ufern
  auf die Höhe der Fahrbahn hinab. Ohne Brücken wird die Straße einen Block
  über dem Wasser aufgeschüttet.
- Eine **Auswahl** begrenzt die Straße: Nur was ausgewählt ist, ändert sich,
  entlang eines weichen Rands ausgeblendet. Die **Pinselfilter** wählen, wo
  ihre Oberfläche gemalt wird (nur auf Gras, nicht über einer Höhe…); das
  Planieren ignoriert sie.

## Stufen {#levels}

Der Boden der Karte ist eine Höhe pro Spalte. **Stufen** fügen darüber Fels hinzu oder höhlen Fels daraus aus, zwischen einer eigenen Unter- und Obergrenze, für das, was eine einzelne Höhe nicht halten kann: Überhänge, Bögen, schwebende Inseln, Tunnel, Gruben. Das Panel **Stufen** listet sie auf:

- **Welt** oben, mit dem **Namen**, dem **Startwert**, dem **Meeresspiegel** und dem **Spawn** der Karte.
- Der **Boden**, dann jede Stufe, mit ihrer Art, ihrem Namen und wie viele Kacheln sie bedeckt (Doppelklick zum Umbenennen). **Massiv** fügt Fels hinzu, **Aushöhlen** entfernt ihn; eine höhere Stufe hat Vorrang vor einer tieferen. Die Schaltflächen fügen eine Stufe **Massiv** oder **Aushöhlen** hinzu; jede Stufe hat **Zeigen** / **Ausblenden**, **Nach oben**, **Abwärts verschieben** und **Löschen**.
- Klicke eine Stufe an, um sie zur **aktiven Stufe** zu machen.

Die Werkzeuge der Gruppe **Stufen** malen auf die aktive Stufe, die eine Massiv- oder Aushöhlen-Stufe sein muss: **Platte stempeln** fügt ihr etwas hinzu (die rechte Maustaste löscht), **Platte löschen** löscht davon (die rechte Maustaste fügt hinzu). Die Werkzeug-Einstellungen legen die **Dicke** der Platte fest und wo ihre **Mitte** liegt (**Über dem Boden**, um einen **Versatz**, negativ unter der Erde; oder **In einer Höhe**), und was ein Strich bearbeitet: die **Oberfläche** der Stufe, ihre **Oben**- oder ihre **Unten**-Seite. Stufen sieht man am besten in der 3D-Ansicht. Gelände malen und die anderen Malwerkzeuge bemalen die Oberseite der aktiven Stufe, wenn sie nicht der Boden ist. Der Geländegenerator schreibt schwebende Inseln und Überhänge als eigene Massiv-Stufen, und die Tunnel- und schwebenden Ebenen von WorldPainter werden als Aushöhlen- und Massiv-Stufen importiert.

![Das Panel Stufen: Massiv, Aushöhlen und der Boden](images/levels-panel.png)

## Höhlen {#caves}

Höhlen sind eine auf die Karte gemalte Ebene, überall dort, wo sie gemalt
ist, so ausgehöhlt, wie Minecraft sie seit 1.18 aushöhlt. Eine
**Höhlenebene** sagt, was ihre Höhlen sind:

![Bearbeiten ▸ Ganze Karte ▸ Höhlen…: Kammern, Tunnel, Nudeln und Schluchten](images/caves-dialog.png)

- **Kammern**: große Räume mit dünnen, stehen gebliebenen Felssäulen darin,
  die „Käse“-Höhlen des Spiels.
- **Tunnel**: lange gewundene Tunnel, seine „Spaghetti“-Höhlen.
- **Nudeln**: dünne Tunnel, viele davon, in der Hälfte des Felses.
- **Schluchten**: lange, tiefe, schmale Einschnitte mit steilen Wänden, zu
  ihrem Boden hin schmaler.

Jede hat ihre **Dichte** (den Anteil des Felses, den sie einnimmt, von
nichts bis zum Maximum), ihre **Größe** (1×: wie das Spiel sie aushöhlt) und
die Höhen, an die sie sich hält (**Höchste Stelle**, **Tiefste**); sie dünnt
zu den Enden ihrer Höhen hin aus, statt flach aufzuhören. Die Höhlen behalten
eine **Decke** aus Fels unter der Bodenoberfläche, außer wo sie **zum Himmel
offen** sind: der Anteil des trockenen Lands, wo sie durchbrechen dürfen,
nie innerhalb von drei Blöcken um Wasser, sodass kein See und kein Meer in
sie hineinläuft.

**Grundwasser** füllt die Höhlen mit Wasser, und tief unten mit Lava, auf
eigenen Pegeln, wie die Grundwasserleiter des Spiels: Der Fels wird in Zonen
von rund fünfzig Blöcken Durchmesser aufgeteilt, jede trocken oder mit
Wasser bis zu ihrem eigenen Pegel (**Seen**: der Anteil der Zonen, die
welches enthalten; **Lavaseen**: der Anteil der Zonen unter **Lava unter**,
die Lava enthalten), und wo Zonen unterschiedlicher Pegel aufeinandertreffen,
bleibt eine Felswand zwischen ihnen. **Lavaboden** füllt jede Höhle unter
einer Höhe mit Lava, wie das Spiel unter y −54. Wasser und Lava fließen nie,
sobald das Spiel einen Block daneben aktualisiert: Keine Flüssigkeit liegt
neben offener Luft oder über einer Höhle, die Höhlen halten einen Block
Abstand unter dem Boden jedes benachbarten Sees oder Meeres, und der Export
macht die wenigen Blöcke zu Fels, die eine Flüssigkeit noch fließen lassen
würden (etwa ein Raum einer Aushöhlung oder eine geformte Mulde neben einem
See).

Das Werkzeug **Höhlen** (Gruppe Untergrund) malt eine Ebene dorthin, wo ihre
Höhlen hinkommen; die rechte Maustaste radiert sie aus. Seine Einstellungen,
in den Werkzeug-Einstellungen, ändern die Höhlen überall, wo die Ebene gemalt
ist, jederzeit: Nichts wird endgültig ausgehöhlt. **Neue Höhlenebene**
erstellt eine wie die des Spiels. Die Ränder einer Ebene laufen aus: Die
Höhlen dünnen über die letzten paar gemalten Blöcke aus.

**Bearbeiten ▸ Ganze Karte ▸ Höhlen…** malt eine Ebene – eine neue oder eine
der Karte mit geänderten Einstellungen – über die ganze Karte oder über die
Auswahl nach ihrer Gewichtung, als ein Schritt zum Rückgängigmachen. Bevor
etwas geschieht, zeigt es die Höhlen zweier Kacheln in der Mitte der Karte:
einen Grundriss der Höhlen in einer Höhe deiner Wahl und einen Schnitt durch
das Land, ihr Wasser und ihre Lava in ihren Farben.

Höhlen werden berechnet, während die Karte gezeichnet und exportiert wird,
allein aus der Ebene, dem Boden und dem Startwert, eine Kachel nach der
anderen (36 ms Prozessorzeit pro Kachel, 5,6 s für eine Karte von 4.096
Blöcken Seitenlänge auf einem Mac mit zehn Kernen): Sie nehmen keinen Platz
in der Datei ein, und die zuletzt berechneten Kacheln werden im Speicher
gehalten (höchstens 384 MB). Die 2D-Karte und die 3D-Ansichten zeigen die
zum Himmel offenen Höhlen; **Untergrund** auf der 2D-Karte und
**Röntgenblick** in den 3D-Ansichten zeigen die anderen. 3D-Formen gräbt und
baut in ihnen wie überall: Ein geformter Würfel von 16³ Blöcken geht von den
Höhlen dort aus, mit ihrem Wasser und ihrer Lava, und behält sie so, wie sie
beim Formen waren.

### Schicht für Schicht {#layer-by-layer}

Das Werkzeug **Schicht**, das erste der Gruppe Untergrund, bearbeitet die
Karte Block für Block, eine Schicht nach der anderen – der Weg, eine Höhle
von Hand auszubessern, einen Eingang zu öffnen, einen See abzumauern oder
eine Mine zu graben.

![Das Werkzeug Schicht: die Karte in einer Höhe geschnitten, angezeigt in der Kopfzeile der Karte](images/layer-tool.png)

- **Eine Schicht sehen.** Mit dem Werkzeug in der Hand ist die 2D-Karte in
  einer Höhe geschnitten: Die Schaltfläche **Untergrund** in der Kopfzeile
  der Karte schaltet den Schnitt ein und aus, ihr Schieberegler und ihr Feld
  stellen die Höhe ein, und **PageUp** / **PageDown** verschieben ihn um eine
  Schicht (mit **Shift** um 8 Schichten). Die Karte zeigt diese Schicht: Fels
  in Grau (dunkler unter y 0), die Farbe der Erde innerhalb von vier Blöcken
  unter der Bodenoberfläche und die eigene Farbe eines Blocks, wo einer
  eingefüllt wurde, Höhlen dunkel (umso dunkler, je tiefer ihr Boden liegt),
  Wasser blau, Lava orange, Höhlenbiome getönt, das Land über dem Schnitt
  verblasst. Jede Kachel wird in jeder Höhe einmal zusammengesetzt und
  aufbewahrt, solange die Karte geschnitten bleibt, sodass das Durchwandern
  der Schichten nur das Bild neu zeichnet.
- **Sie bearbeiten.** **Graben** macht Luft, **Füllen** füllt mit dem Fels
  der Spalte oder mit dem im Panel Gelände gewählten Gelände, **Wasser** und
  **Lava** gießen stehendes Wasser oder Lava, **Biom** malt ein Höhlenbiom.
  **Layers under** und **Layers over** reichen so viele Schichten um den
  Schnitt herum; mit **Rund** ist jeder Tupfer eine Kugel (ein Ellipsoid bei
  einem Pinsel, der nicht rund ist), sodass ein runder Pinsel eine Kugel
  gräbt, sonst einen Zylinder. Der Rand des Pinsels ist hart, Block für
  Block, und die Auswahl begrenzt ihn wie jeden Pinsel. Die rechte Maustaste
  füllt wieder mit dem Fels der Spalte. Jeder Strich ist ein Schritt zum
  Rückgängigmachen.
- **Mit dem Geländegraphen.** Höhlen, die vom Cave System und von Volumen
  eines Graphen erzeugt wurden, erscheinen auf der Schicht wie gemalte. Was
  hier bearbeitet wird, bleibt erhalten, wenn der Graph erneut angewendet
  wird: Die Blöcke, die der Graph vorher ausgehöhlt hat, folgen seinen neuen
  Einstellungen, die von Hand bearbeiteten Blöcke bleiben, wie sie sind.

### Biome nach Höhe und Höhlenbiome {#biomes-by-height-and-cave-biomes}

Das Werkzeug **Biom nach Höhe** (Gruppe Untergrund) malt ein Biom nur in
bestimmten Höhen. Seine Schaltflächen enthalten die Höhlenbiome des Spiels,
**Üppige Höhlen**, **Tropfsteinhöhlen** und die **Tiefe Dunkelheit**; jedes
andere Biom, auch das einer Mod, wird im Panel **Biome** gewählt, während
das Werkzeug in der Hand ist. Es malt entweder:

- **Zwischen Höhen**: von **Tiefste** bis **Höchste Stelle**, egal was der
  Boden tut: etwa ein Höhlenbiom unter dem Land.
- **Über dem Boden**: von **Ab über dem Boden** Blöcken über dem Boden unter
  dem Pinsel bis **Bis über dem Boden** Blöcken darüber, dem Gelände über
  Hügel und Täler folgend: ein Waldbiom in den Baumkronen über einer Wüste,
  sodass ihr Laub grün ist, während der Sand der einer Wüste bleibt.

Das Spiel speichert ein Biom für jede Zelle von 4 × 4 × 4 Blöcken, und das
Malen ebenso (über dem Boden ab der ersten ganzen Zelle über der verlangten
Höhe), sodass ein Biom unter einem anderen oder über dem der Oberfläche
liegen kann. Was der Spieler sieht, folgt den Regeln des Spiels: Gras, Laub,
Wasser und Ranken nehmen Block für Block die Farbe des Bioms an, in dem sie
stehen; Himmel, Nebel, Regen oder Schnee und die Musik folgen dem Biom, in
dem sich der Spieler befindet, sodass sich beim Flug durch einen über einer
Wüste gemalten Wald Himmel und Nebel in die des Walds verwandeln. Ein Biom
über dem Boden kostet Speicher für jede gemalte Zelle: Male es so hoch wie
nötig (standardmäßig 40 Blöcke), nicht bis zur Obergrenze der Welt.

Der Export schreibt die Höhlenbiome und schmückt ihre Höhlen wie das Spiel:

- **Üppige Höhlen**: Moos auf Boden und Decke, Moosteppiche, Gras, Azaleen
  und blühende Azaleen, Höhlenranken mit Leuchtbeeren, Sporenblüten,
  Wurzelerde mit hängenden Wurzeln und kleine, mit Ton ausgekleidete
  Wasserbecken, in denen große und kleine Tropfblätter stehen.
- **Tropfsteinhöhlen**: Tropfsteinblöcke in Flecken über Böden, Wänden und
  Decken, hängende Stalaktiten und stehende Stalagmiten aus spitzem
  Tropfstein, dick an ihrer Basis und dünn an ihrer Spitze (verschmolzen, wo
  sie sich treffen).
- **Tiefe Dunkelheit**: Sculk auf Boden, Wänden und Decke, Sculk-Adern am
  Fels ringsum, Sculk-Sensoren, Sculk-Kreischer (die den Wärter rufen
  können, wie die des Spiels) und Sculk-Katalysatoren, jeder mit seinem
  Blockobjekt.
- Andere Höhlen: hier und da Leuchtflechten an Wänden und Decken.

Was ein Block der Oberfläche einer Höhle bekommt, hängt von seiner Lage ab:
ein Boden, eine Wand oder eine Decke, wie flach der Boden ist, wie viel Platz
darüber oder darunter ist. Die Ausschmückung ist jedes Mal dieselbe, egal
welcher Teil der Karte exportiert wird. Sculk braucht 1.19 oder neuer;
ältere Versionen bekommen, was sie haben.

### Röntgenblick in den 3D-Ansichten {#x-ray-in-the-3d-views}

**Röntgenblick** in der Kopfzeile der 3D-Ansicht und von 3D-Formen (das
scannende Auge) zeichnet die Böden und Decken der Höhlen unter dem Boden
durch ihn hindurch, durchscheinend, warm nahe der Oberfläche und kalt in der
Tiefe: wo die Höhlenebenen aushöhlen, wie tief, wie die Netze verlaufen.
Gehen oder Fliegen im Land (der Spieler, sein Geist) zeigt jede Höhle so,
wie sie ist, zum Hineingehen.

### Objekte und ihre Dichte in den 3D-Ansichten {#objects-and-their-density-in-the-3d-views}

**Objekte** in der Kopfzeile der 3D-Ansichten (der Baum) zeigt oder verbirgt
die Bäume, Büsche und Felsen, die die Objektebenen platzieren; die
platzierten Strukturen bleiben. **Dichte** (das Raster) färbt das Land danach,
wie viele Objekte seine Ebenen um jede Spalte herum platzieren werden,
gezählt über Zellen von 8 Blöcken und angezeigt als Objekte pro 100 Blöcke²,
von wenigen (blau) bis vielen (rot), mit ihrer Skala unten links. Land, auf
dem nichts platziert wird, behält seine Farben, und die Objekte treten
beiseite, solange die Dichte angezeigt wird, sodass man vor dem Export sehen
kann, wie dicht jeder Wald, jedes Dickicht oder jedes Geröll sein wird.
### Untergrund auf der 2D-Karte {#underground-on-the-2d-map}

**Untergrund** in der Kopfzeile der 2D-Karte (das geteilte Quadrat)
schneidet die Karte in einer Höhe durch: der Fels in Grautönen
(Tiefenschiefer dunkler), die Höhlen dunkel, beleuchtet vom Relief ihres
Bodens und getönt von ihrem Höhlenbiom, ihr Wasser und ihre Lava in ihren
Farben, das Land über dem Schnitt verblasst. Stelle die Höhe daneben ein.

## Bauwerke und Dörfer {#structures-and-villages}

Das Werkzeug **Bauwerke** (Gruppe **Deko**) platziert Dörfer und die Bauwerke des Spiels selbst, gelesen aus deinem eigenen Minecraft und deinen Mods und so zusammengesetzt, wie es das Spiel tut. Wähle in den **Werkzeug-Einstellungen**, was platziert werden soll: unter **Dörfer** ein Thema (Ebene, Wüste, Savanne, Taiga oder verschneit aus dem Spiel oder das Paket eines Bauenden, hinzugefügt mit **Paket hinzufügen…**); unter **Die Bauwerke des Spiels** einen Plünderer-Außenposten, den Wüsten- oder Dschungeltempel, eine Hexenhütte, ein Iglu, ein Schiffswrack, Ozeanruinen, eine Antike Stadt, Prüfungskammern, eine Festung, Pfadruinen oder eine Bastionsruine. Klicke dann auf die Karte, um es dort zu platzieren, oder ziehe bei einem Dorf ein Rechteck auf, das es ausfüllt. Mit einer Auswahl baut **Auswahl füllen** ein Dorf darin.

Klicke ein platziertes Bauwerk an, um es auszuwählen: Ziehe es, um es zu verschieben, ziehe an seinen Ecken, um die Größe eines Dorfes zu ändern, und ändere in den Werkzeug-Einstellungen sein Thema, seinen Seed, seine Wege, Mauern und Dichte; die rechte Maustaste entfernt es. Dörfer legen ihre Wege ins Gelände, ebnen ihre Grundstücke und können ummauert werden.

Das Werkzeug **Gebäude** ändert ein einzelnes Gebäude eines Dorfes, das aus einem Paket platziert wurde: Ein Klick wählt es aus (sein Umriss, seine Griffe und sein Name auf der Karte, sein Bild, seine Datei und Größe in den Werkzeug-Einstellungen), Ziehen verschiebt es und legt einen Pfad von seiner Tür zum nächsten Weg, **R** dreht es um eine Vierteldrehung, **Delete** entfernt es (einen Hof samt seinem Feld), und in den Werkzeug-Einstellungen setzt du an seine Stelle ein anderes Gebäude des Pakets aus einem Menü mit Bildern von oben, ziehst ein anderes seines Typs oder stellst es wieder so her, wie es gezeichnet war. Jede Änderung ist ein Schritt zum Rückgängigmachen und bleibt beim Dorf erhalten, wenn es neu gebaut wird.

Die ganze Geschichte mit jeder Einstellung steht in [Bauwerke und Dörfer](structures.md); [Dorfpakete](village-packs.md) erklärt, wie du ein Paket aus deinen eigenen Bauten machst.

![Das Werkzeug Bauwerke in der Hand: seine Werkzeug-Einstellungen neben der Karte](images/structures-tool.png)

![Das Werkzeug Gebäude: ein Haus eines Paket-Dorfes ausgewählt, seine Werkzeug-Einstellungen neben der Karte](images/building-tool.png)

## Die ganze Karte auf einmal {#the-whole-map-at-once}

**Bearbeiten ▸ Ganze Karte** wendet einen der Filter des Geländegraphen auf die
ganze Karte an, ohne den Graphen zu öffnen:

![Bearbeiten ▸ Ganze Karte ▸ Erosion…: seine Einstellungen und die Karte vorher und nachher](images/erosion-dialog.png)

- **Erosion**: Regen läuft die Hänge hinab und trägt Erde von den Höhen
  in die Täler – Rinnen, abgetragene Flanken, Schwemmfächer aus Schlick (der
  Erosion-Knoten: Regen, Erosion, Ablagerung, Kapazität, Verdunstung, Pinsel,
  Seed).
- **Thermische Erosion**: Loses Gestein rutscht überall dort ab, wo ein Hang
  steiler ist, als er halten kann – Geröll am Fuß der Klippen, weichere Grate.
- **Flüsse**: dort gezogen, wo das Wasser der ganzen Karte abfließt, in die
  Talsohlen gegraben, flussabwärts breiter, mit ihren Seen, und sie halten
  sich an das Wasser, das schon auf der Karte ist. Sie sind geformt wie die des
  Werkzeugs **Fluss**: In steilen Tälern fallen sie von Becken zu Becken,
  schmaler und V-förmig; auf sanftem Gelände fließen sie breiter über ein
  flaches Bett; ihre Breite schwankt ein wenig; ihre Ufer weiten sich zu einem
  Tal, wo sie tief unter dem Land liegen; und ins Meer hinein setzt sich ihre
  Rinne unter Wasser fort und verliert sich im Grund. Unter ihrem Wasser ist
  das Bett aus Kies, aus Sand in den Untiefen (unter einem Block Wasser) und in
  den Rinnen unter dem Meer; die Ufer behalten ihren Boden, ebenso ein Bett,
  das das Wasser trocken lässt. Wo ein Fluss verläuft, hängt davon ab, wie viel
  Land dort entwässert: ein Anteil des Landes der Karte oder, auf einer sehr
  großen Karte, deren Täler jeweils nur einen kleinen Anteil davon sammeln, ein
  Einzugsgebiet von etwa 900 Blöcken Seitenlänge bei der Standardeinstellung
  (200 bis 4.000, von vielen Flüssen bis zu wenigen). **Breite** ist die Breite
  des größten Flusses; die anderen sind schmaler, je weniger Wasser sie
  sammeln, bis hinunter auf ein Viertel davon, und ein Nebenfluss, der noch
  schmaler wäre, wird weggelassen. Das Wasser hält, wie das Spiel es hält,
  Block für Block: Das Bett unter einer Stufe bleibt unter dem Wasser darüber
  (kein Damm aus Land quer über einen Fluss), ein einzelner Landblock, der
  allein im Wasser steht, verschwindet darunter, und ein See steht höchstens
  einen Block über dem Wasser neben ihm. Ein See bedeckt höchstens ein 64stel
  des Landes (viermal mehr mit **Seen** ganz oben, viermal weniger nahe null):
  Eine breitere Senke hält einen in ihrem tiefsten Teil.
- **Seen**: Wasser füllt die Senken bis dorthin, wo sie überlaufen, Block für
  Block: Jeder See steht auf jeder Seite auf oder unter seinem Rand, auf einer
  Höhe. Kein See bedeckt mehr als ein 64stel des Landes (oder 64 Blöcke
  Seitenlänge): Das Wasser einer breiteren Senke steht tiefer, ein See in
  ihrem tiefsten Teil (eine Senke, die überall fast flach ist, bleibt ganz).
  Sein Grund wird zu einer Schüssel gegraben, alle drei Blöcke vom Ufer einen
  Block tiefer, bis auf 2 bis 10 Blöcke, je größer er ist; Sand unter seinen
  Untiefen, Kies tiefer, ein Sandstrand, wo sein Ufer flach ist (mit
  **Füllen** hebt sich stattdessen ihr Boden).
- **Glätten**, **Schärfen**, **Terrassen** (flache Stufen über die ganze Höhe
  der Karte) und **Schichten** (Felsbänke entlang der Hänge).
- **Skalieren und anheben**: das Relief um den Meeresspiegel herum skaliert
  (doppelt so hoch, halb so hoch…), dann um eine Anzahl Blöcke nach oben oder
  unten verschoben.

Jeder öffnet sich in einem Fenster mit seinen Einstellungen – denen seines
Knotens – und der Karte im Kleinen, vorher und nachher, einen Moment nach jeder
Änderung neu berechnet. **Auf die ganze Karte anwenden** arbeitet im
Hintergrund an einer Kopie der Karte, mit Fortschrittsanzeige und
**Abbrechen**, und setzt das Ergebnis als einen Schritt zum Rückgängigmachen
ein. Die Oberfläche der Karte wird so gelesen, wie der Map-Knoten sie liest,
der Filter ändert sie, und nur die Änderung geht zurück in den Boden: Seine
Bemalung bleibt (außer bei den Flussbetten), ebenso das Gestein seiner anderen
Ebenen und was in 3D darüber geformt wurde. Bis 4096 Blöcke Breite wird jeder
Block gelesen; eine größere Karte wird alle paar Blöcke abgetastet und die
Änderung auf die Blöcke dazwischen verteilt, sodass der Boden seine eigenen
Details behält. Auf einer WorldPainter-Karte von 5.888 Blöcken Seitenlänge
dauert die Erosion etwa zwanzig Sekunden, die anderen zwei oder drei, Terrassen
und Glätten weniger als eine halbe Sekunde.

### Schneefall {#snowfall}

**Bearbeiten ▸ Ganze Karte ▸ Schneefall…** legt Schnee über die Karte, mit
einer kleinen Simulation, so wie Wind und Hänge ihn liegen lassen würden:

![Bearbeiten ▸ Ganze Karte ▸ Schneefall…: seine Einstellungen und der Schnee, den er legen würde](images/snowfall-dialog.png)

- **Stärke**: wie viel Schnee fällt, in Blöcken, bevor er sich bewegt.
- **Tiefste**, **Höchste Stelle** und **Übergang**: das Höhenband, auf das er
  fällt, das über so viele Blöcke jenseits jedes Endes ausdünnt.
- **Tiefste Stelle**: der meiste Schnee an irgendeiner Stelle, in
  Schneeschichten (8 ergeben einen Block).
- **Ansammlung**: wie viel des Schnees dort liegen bleibt, wo er fällt; der
  Rest treibt mit dem Wind.
- **Steilste Neigung**: Hänge, die steiler sind, werfen ihren Schnee ab, der
  an ihren Fuß rutscht.
- **Wind ▸ Stärke** (wie weit er Schnee trägt, in Blöcken; 0 für keinen) und
  **Von** (0° Norden, 90° Osten): Der Wind fegt die ihm zugewandten Hänge und
  das offene Gelände frei und lässt den Schnee im Windschatten von Graten und
  in Senken fallen, wo sich Verwehungen sammeln.
- **Durchläufe**: Durchgänge der Simulation; mehr ergeben glattere
  Verwehungen.
- **Nur auf Frost und Schneedecken**: Schnee nur dort, wo Frost oder eine
  Bodendecke aus Schneeschichten gemalt ist.

Das Bild neben den Einstellungen zeigt die Karte von oben mit dem Schnee, den
er legen würde, bei jeder Änderung neu berechnet, mit dem Anteil des Landes
unter Schnee und der tiefsten Verwehung. **Lass es schneien** legt ihn im
Hintergrund, ein Schritt zum Rückgängigmachen, innerhalb der Auswahl, wenn es
eine gibt: Jede Säule steigt um die Tiefe des Schnees in Achteln eines Blocks –
Minecrafts Schneeschichten, 1 bis 8, darunter dann ganze Schneeblöcke –,
erhält das Gelände Schnee und wird geglättet (egal, was der Schalter
**Gelände glätten** der Karte sagt), damit der Export die Schichten schreibt.
Eine dort gemalte Frost- oder Schneedecke wird von der Säule entfernt, ihr
Schnee ist nun Teil des Bodens; das Wasser und das Eis von Frost bleiben, wie
sie sind.

## Die 3D-Ansichten {#the-3d-views}

**3D-Ansicht** zeigt die ganze Karte in 3D, Block für Block, mit den Texturen des Spiels. Setze sie in einen beliebigen Bereich; jeder Bereich mit einer 3D-Ansicht hat seinen eigenen Modus, sein eigenes Wasser und seine eigene Kamera.

- Ziehen mit links dreht die Ansicht, Ziehen mit rechts verschiebt sie. Scrollen fliegt auf das Land unter dem Mauszeiger zu und zurück; Alt + Scrollen kommt um den Punkt näher, um den sich die Ansicht dreht, Shift + Scrollen verschiebt die Ansicht. Ein Doppelklick blickt auf den Punkt unter dem Mauszeiger.
- **W A S D** oder die Pfeiltasten fliegen über die Karte, **Q** und **E** sinken und steigen (Shift: schneller).
- Die Kopfleiste wählt den Modus (**Gelände**, **Höhe**, **Hang**, **Biom**, **Relief**, **Echtfarben**), **Wasser zeigen**, **X-ray** (die Höhlen unter dem Boden durch ihn hindurch gezeichnet, warm nahe der Oberfläche, kalt in der Tiefe), **Objekte** (die Bäume, Büsche und Felsen der Ebenen ein- oder ausgeblendet) und **Dichte** (das Land danach eingefärbt, wie viele Objekte seine Ebenen platzieren werden, von wenigen in Blau bis zu vielen in Rot), **Shaders** (die Sonne: das Aussehen eines Minecraft-Shaderpacks, mit den Schatten, die Hügel und Bäume im Sonnenlicht werfen, Schatten dort, wo sich Blöcke eng zusammenschließen, wärmerem Sonnenlicht und den AgX-Farben der Seite **Rendern**; von einer Sitzung zur nächsten gemerkt) sowie Schaltflächen, um auf die Mitte der Kartenansicht zu blicken oder die ganze Karte zu zeigen.
- In der Darstellung **Gelände** zeigt jeder Block seine Textur aus dem Spiel und aus den Mods und Ressourcenpaketen, die im Panel **Blöcke** gelesen wurden. **Einstellungen ▸ Grafik ▸ Spieltexturen in den 3D-Ansichten** schaltet das aus.
- Große Karten werden in der Ferne gröber gezeichnet und jeder Block nahe den Augen; **Einstellungen ▸ Grafik** legt fest, wie viel die Ansichten laden (siehe [Einstellungen](#settings)).

Das Panel **3D-Formen** ist eine 3D-Ansicht mit den Werkzeugen (siehe unten), und sein Modus **Spieler** geht über das Land wie im Spiel. Das **Diorama** zeigt die Karte senkrecht von oben, wie das Spiel es täte. Die Seite **Rendern** berechnet sie per Path Tracing.

![Der 3D-Arbeitsbereich der Seite Welt: die 3D-Ansicht über der Karte](images/view3d.png)

![Die 3D-Ansicht mit X-ray: die Höhlen leuchten durch den Boden](images/xray.png)

## 3D-Formen {#3d-sculpt}

[![Beschrifteter Arbeitsbereich 3D-Formen mit Pinsel-Einstellungen, Ebenen sowie Hang- und Höhenkarten.](assets/workspaces/3d-sculpt.webp)](assets/workspaces/3d-sculpt.webp)

Stelle den Strich mit den Pinsel-Einstellungen ein und lies den umgebenden Boden an den Hang- und Höhenkarten ab. [In voller Größe ansehen](assets/workspaces/3d-sculpt.webp).

![Der Modus Spieler von 3D-Formen, die Tasten am unteren Rand aufgelistet](images/player-ghost.png)

Das Formen in 3D hat einen eigenen Editor, **3D-Formen** (sein Arbeitsbereich
liegt neben 3D; die Schaltfläche **Formen** der 3D-Ansicht öffnet ihn): eine
3D-Ansicht, die mit dem im Panel **Werkzeuge** gewählten Werkzeug arbeitet, wie
die Karte, mit dessen Werkzeug-Einstellungen und dem Pinsel, den die Karte
verwendet: der im Panel **Pinsel** gewählte, seine Form (auch eigene Bilder,
so gedreht, wie sie sind), Größe, Stärke und Drehung die aus den
**Pinsel-Einstellungen**. Ein dort gewählter Pinsel oder eine dort
eingestellte Größe gilt sofort auch für 3D-Formen. Sein Arbeitsbereich zeigt
links das Panel Werkzeuge, die Werkzeug-Einstellungen und die
Pinsel-Einstellungen, rechts die Karte, das Panel Pinsel und die Ebenen; oben
in der Ansicht stehen das Werkzeug in der Hand, der Pinsel mit seiner Größe
und Stärke (ein Klick darauf zeigt das Panel Pinsel, kurz umrandet, und holt
es in den Arbeitsbereich, wenn es nicht dort ist) und was die Maustasten tun.
(Ein Arbeitsbereich 3D-Formen, der von einer früheren Version angelegt wurde,
erhält diese Panels einmal; einer, dem du das Panel Werkzeuge von Hand gegeben
hast, bleibt, wie er ist. 3D-Formen hatte vor 0.4 einen eigenen Pinsel: Er
weicht dem gemeinsamen.)

- **Anheben / Absenken** formt in 3D: Es drückt die Oberfläche unter dem
  Pinsel heraus (linke Maustaste) oder hinein (rechte), entlang ihres Hangs,
  Schicht für Schicht – mit seinem **Tempo** in den Werkzeug-Einstellungen, in
  Blöcken pro Sekunde bei voller Stärke –, wobei die Form des Pinsels
  bestimmt, wie weit jeder Punkt geht: Ein Klick fügt eine Beule hinzu,
  Halten lässt sie wachsen, und an einer Klippe baut es nach außen, zu
  Überhängen, oder gräbt Höhlen hinein.
- **Glätten** glättet die Säulen unter dem Pinsel genau so wie auf der Karte –
  derselbe Kernel, dieselbe Stärke und dieselben Durchgänge, die Form des
  Pinsels (auch ein Stempel) formt nur seinen Abfall –: Ein Strich in 3D und
  einer auf der Karte über derselben Stelle hinterlassen dieselben Höhen.
  (Smooth3d, über sein Tastenkürzel, schmilzt geformte Materie weiterhin in
  3D, mit Taubin-Glättung.)
- **Gelände malen** malt das in Gelände oder Blöcke gewählte Gelände oder ein
  Rauschen aus mehreren auf die Säulen unter dem Pinsel und auf die dort
  geformte Materie; die rechte Maustaste stellt das eigene Gelände der Karte
  wieder her. Auch auf der Karte bemalen Gelände malen, der Verlaufspinsel und
  Auto-Bemalung die Materie neu, die über den Säulen geformt ist, die sie
  bemalen.
- Die anderen Pinsel der Karte – Ebnen, Höhe setzen, Aufrauen, der
  Verlaufspinsel, Biom malen, Auto-Bemalung und Auto-Biom, Bodenbewuchs,
  Objekte, Baumgrößen, Taschen, kombinierte Ebenen, der Wasserpinsel, die
  Stufen – wirken auf die Säulen um den Punkt unter dem Mauszeiger, wie auf der
  Karte; die Pipette und Fluten wirken dort, wohin der Klick zeigt. Ein
  Werkzeug, das es nur auf der Karte gibt – die Auswahlen, Verschieben, Straße,
  Fluss, Anmerkungen –, sagt das oben in der Ansicht, wo dann die linke
  Maustaste die Ansicht dreht und die rechte sie verschiebt.
- Der Pinsel zeigt in die Richtung, in die das Land über seine ganze Fläche
  zeigt – das Mittel der Flächen zwischen Boden und Luft innerhalb seines
  Radius (bis zu 16 Blöcke), jede nach ihrer Fläche gewichtet, zum Rand hin
  weniger –, nicht in die der Blockfläche unter dem Mauszeiger: Auf einem Hang
  aus Ein-Block-Stufen ergeben Tritte und Stufenhöhen zusammen den Hang, auf
  wenige Grad genau (höchstens 2,4° auf einem Hang von 22°, wo die Fläche unter
  dem Mauszeiger um 52° danebenlag), und er gleitet von einem Frame zum
  nächsten, während sich der Mauszeiger bewegt. **Anheben / Absenken** wirkt
  auf Hängen bis 25° senkrecht nach oben, auf denselben Säulen wie Anheben auf
  der Karte, und ab 40° entlang der Oberfläche (Klippen, Höhlenwände und
  -decken, auch im Modus Geist), dazwischen überblendet.
- Der Pinsel der Werkzeuge, die auf Säulen wirken (Gelände malen, Glätten und
  die Pinsel der Karte), zeigt genau die Säulen, die er erfasst: sein Umriss,
  in Blöcken so breit wie auf der Karte, Säule für Säule aufs Land gelegt, und
  in der Spieleransicht die Blöcke dieser Säulen in jeder Höhe markiert,
  Klippen eingeschlossen. Die Werkzeuge, die in 3D formen, zeigen den Pinsel
  entlang des Hangs gelegt.
- Shift + Ziehen verschiebt die Ansicht, Alt + Ziehen (oder die mittlere
  Maustaste) dreht sie. Das Mausrad fliegt auf das Land unter dem Mauszeiger
  zu, bis auf wenige Blöcke darüber auf einer Karte beliebiger Größe, und die
  Ansicht dreht sich von da an um diesen Punkt; Alt + Mausrad bringt die
  Ansicht näher an das, worum sie sich dreht; Shift + Mausrad bewegt sich über
  dem Land vorwärts; ⌘ (Ctrl) + Mausrad ändert die Größe des Pinsels. In 3D
  formt ein Pinsel höchstens 64 Blöcke im Umkreis: Die Arbeit eines Tupfers
  wächst mit der dritten Potenz seiner Größe – ein Tupfer von Anheben /
  Absenken dauert etwa 18 ms bei 64, 50 ms bei 96 und 145 ms bei 128, das
  Glätten geformter Materie 32, 200 und 310 ms –, daher wirkt ein größerer
  Pinsel wie 64 für die Werkzeuge, die Materie formen oder bemalen (Anheben /
  Absenken, Gelände malen), wobei oben in der Ansicht seine Größe in der
  Akzentfarbe steht und die Pinsel-Einstellungen das unter **Größe** sagen;
  die Pinsel der Karte reichen so weit wie auf der Karte.
- **Spieler** geht in der Ansicht wie in Minecraft mit Axiom, um das Land aus
  der Höhe eines Spielers zu sehen und zu formen: Er landet dort, wohin die
  Mitte der Ansicht blickt, mit Minecrafts Körper (0,6 × 1,8 Blöcke, die Augen
  auf 1,62) und Sichtfeld.
  - Es sieht aus wie das Spiel: die Texturen der eigenen Blöcke des Spiels
    (gelesen aus dem auf dem Computer installierten Minecraft, wie es das Panel
    Blöcke tut), das Licht des Spiels – Oberseiten voll, die Seiten entlang z
    und x dunkler, die Ecken, in denen sich Blöcke eng zusammenschließen,
    schattiert wie bei seiner weichen Beleuchtung –, sein blauer Himmel mit der
    eckigen Sonne, seine Wolken auf 192 und sein Nebel, in dem ferne Landschaft
    verblasst. Tiefes Wasser verdunkelt seinen Grund um eine Lichtstufe pro
    Block. Die Blöcke, die der Pinsel erfasst, sind in Axioms Lavendel
    markiert, heller am Rand dessen, was er erfasst, und der Block unter dem
    Mauszeiger (oder dem Fadenkreuz) wird umrandet, wie es das Spiel tut. Ohne
    installiertes Minecraft behalten die Blöcke ihre Farben. In Höhe, Hang,
    Biom und Relief behält die Ansicht ihr eigenes Aussehen.
  - Mit freiem Mauszeiger funktioniert es wie der Editor von Axiom: Die linke
    Maustaste schaut sich um (wie die Pfeiltasten), die rechte verwendet das
    Werkzeug unter dem Mauszeiger (Alt + rechts: sein Gegenteil, Graben bei
    Formen), die mittlere übernimmt den Block unter dem Mauszeiger zum Malen;
    Ctrl (⌘) + links dreht um den Punkt unter dem Mauszeiger, Ctrl + rechts
    verschiebt die Ansicht, Ctrl + Mitte ändert die Größe des Pinsels, und das
    Mausrad stellt die Fluggeschwindigkeit ein (10 bis 800 %, auch in der
    Leiste am unteren Rand, die auflistet, was die Maustasten und Tasten tun).
  - Ein Klick überlässt der Ansicht die Maus, wie im Spiel: Sie schaut sich
    dann um, während die Maus sich bewegt, das Fadenkreuz zielt, die rechte
    Maustaste verwendet das Werkzeug (baut) und die linke sein Gegenteil
    (baut ab); Esc gibt die Maus zurück. Der Klick, der die Maus übernimmt,
    formt nichts.
  - Die Tasten des Spiels: W A S D gehen, Ctrl (oder zweimal W) sprintet,
    Space springt – gehalten, erneut bei der Landung –, zweimal schnell fliegt
    (Space nach oben, Shift oder Q nach unten; erneut zweimal, oder bis zum
    Boden hinunterfliegen, landet), Shift (oder Q) schleicht, und ein
    geduckter Spieler tritt nicht über eine Kante; wer gegen eine Stufe von
    einem Block läuft, springt hinauf (Minecrafts Automatisches Springen).
    Drehen oder Verschieben der Ansicht mit Ctrl fliegt.
  - **Geist**, gewählt unten rechts in der Ansicht (**Gehen**, **Fliegen**,
    **Geist**) oder mit G (die Taste lässt sich unter Einstellungen ▸ Tastatur
    ändern), fliegt durch alles hindurch, wie es der Zuschauermodus des Spiels
    tut: in Höhlen, unter Überhänge, durch Tunnel, um dort zu formen oder zu
    malen. Space steigt, Shift (oder Q) sinkt, Ctrl ist schneller, mit der
    Fluggeschwindigkeit. Mit den Augen im Boden sieht die Ansicht durch ihn
    hindurch – ihre Ränder abgedunkelt, **Im Boden** in der Leiste – auf die
    Luft dahinter und was darin steht, die Wände und den Boden einer Höhle, und
    Mauszeiger und Pinsel wirken auf diese Oberfläche, die gezeigte. Erneut G
    oder Fliegen verlässt den Geist-Modus; im Boden steigt der Spieler bis zur
    ersten Luft darüber auf.
  - Wasser bremst und lässt schwimmen, und darunter wird die Welt blau und
    trüb, wie im Spiel; Materie, die über dem Spieler geformt wird, hebt ihn
    an, und ein Sturz von der Karte setzt ihn dorthin zurück, wo er zuletzt
    stand. Mit ausgeschaltetem Spieler kehrt die Orbit-Kamera von den Augen des
    Spielers zurück.

Geformte Materie wird in Würfeln von 16 Blöcken gespeichert, von denen jeder
für seinen ganzen Würfel steht. Ein Pinsel auf der Karte, der den Boden darunter
bewegt, nimmt sie mit: In den Säulen, die der Pinsel bewegt, behält das
Geformte seine Form und fährt auf dem Boden mit, nach oben oder unten um die
ganzen Blöcke, um die sich der Boden dort bewegt hat, und der Boden, den der
Pinsel bewegt hat, zeigt sich darum herum (ein Schritt zum Rückgängigmachen
zusammen mit dem des Pinsels). Ein Überhang bleibt ein Überhang unter einem
leichten Anheben, Absenken oder Glätten daneben, auf der Karte oder in
3D-Formen. Striche in 3D behalten nur die Würfel, die sie ändern, und eine
geöffnete Karte gibt Würfel frei, die nichts Eigenes enthalten – frühere
Versionen legten sie über die ganze Reichweite des Pinsels an, und der Boden,
der später darunter geändert wurde, zeigte sich dort nicht –, und sagt, wie
viele.

Der Pinsel wird auf den Hang unter dem Mauszeiger gelegt, gelesen aus der
umgebenden Materie, über fünf Blöcke geglättet, sodass er ohne Zittern über die
Stufen des Geländes gleitet und ein eigener Pinsel seine Form an einem Hang
behält. Wo dieser geglättete Hang und die anvisierte Fläche nicht
übereinstimmen – am Fuß einer Klippe, an einer Kante, in einer Mulde –, gewinnt
die Fläche, sodass der Pinsel immer auf das Auge zu wirkt, nie in die Materie
hinein oder an ihr entlang. Die gewöhnliche 3D-Ansicht zeigt nur die Welt
(ihr Mausrad funktioniert genauso).

Aus der Nähe ist jeder Block an einer eigenen Schattierung und einer feinen
Linie entlang seiner Kanten zu erkennen (die nach ein paar Dutzend Blöcken
verblasst), und Wasser, das stufenweise abfällt – die Pegel eines Flusses, der
einen Hang hinabläuft –, zeigt seine Fälle.

Wie geformte Materie gespeichert wird, steht unter [Interna](internals.md#sculpted-volumes).

## Diorama {#diorama}

Das **Diorama** (Beta) ist eine Ansicht der Karte senkrecht von oben, so wie
das Spiel sie vom Himmel aus zeigen würde: Block für Block, mit den Texturen
des Spiels (und denen der Mods und Ressourcenpakete, die im Panel **Blöcke**
gelesen wurden), den Bäumen, Pflanzen, Häusern und anderen Objekten, die der
Export platzieren würde, dem Wasser über den Untiefen, das ihren Grund zeigt,
und einem Licht aus Nordwesten, das Hänge, Klippen und Täler lesbar macht,
wobei jeder Baum und jedes Gebäude seinen Schatten nach Südosten wirft. Es ist
ein Editor wie die Karte und die 3D-Ansicht, im Abschnitt **Ansicht** der
Auswahl eines Bereichs: Setze es neben die 2D-Karte, um auf der einen zu malen
und das Ergebnis auf der anderen zu sehen, lass es schweben oder gib ihm das
ganze Fenster. Es folgt den Bearbeitungen der Karte: Die geänderten Kacheln
werden neu gebaut, die alten bis dahin gezeigt. Mehrere Diorama-Bereiche
können gleichzeitig offen sein, wie mehrere 3D-Ansichten: Jeder hat seinen
eigenen Ort, Zoom, seine eigene Drehung und Oberfläche oder Höhlen, mit dem
Layout gespeichert (jeder baut seine eigenen Kacheln, zwei brauchen also
doppelt so viel Speicher wie einer).

![Das Diorama über einem Dorf, jeder Block texturiert](images/diorama.png)

![Das Diorama mit Höhlen: die Höhlenböden unter einer Höhe](images/diorama-caves.png)

- Ziehen zum Verschieben, das Mausrad (oder eine Zwei-Finger-Geste) zum
  Zoomen, bis hinunter zu den Blöcken, **Space**, um zur Mitte der Karte
  zurückzukehren.
- **R** dreht die Ansicht um eine Vierteldrehung im Uhrzeigersinn (**Shift + R**
  zurück): Norden, Osten, Süden oder Westen oben. Das kleine **N** unten rechts
  zeigt nach Norden.
- **Höhlen** (die Schaltfläche in der Kopfleiste des Bereichs oder **C**) zeigt,
  was unter einer Höhe liegt: die Böden der Höhlen, Schluchten und Höhlenseen,
  in ihren eigenen Blöcken, umso dunkler, je tiefer sie darunter liegen, und
  das Gestein fast schwarz. **Page Up** und **Page Down** verschieben die Höhe
  um einen Block (**Shift**: 8 Blöcke); die Einstellungen haben einen
  Schieberegler. Über dem Land zeigt es die Oberfläche.
- Die Leiste am oberen Rand sagt, was gezeigt wird, den Block unter dem
  Mauszeiger (x, y, z: y ist die Oberseite des gesehenen Blocks), wie viele
  Chunks im Blick sind und welche Richtung oben ist; ihr Zahnrad enthält die
  Einstellungen: Oberfläche oder Höhlen, die Höhe, welche Richtung oben ist und
  wie stark das Relief ist. Die Leiste am unteren Rand listet die Tasten auf.

Die Kacheln werden vom Exporter selbst gebaut, im Hintergrund, die der Ansicht
nächsten zuerst, sodass das Gezeigte das ist, was ein Export schreiben würde.
Von jeder Säule wird nur behalten, was von oben zu sehen ist: wo etwas unter
Luft oder Wasser liegt, mit dem, was darauf steht. Eine Karte von 1024 × 1024
Blöcken ist auf einem M4 in etwa einer Viertelsekunde gebaut, und ein Frame
braucht etwa 2 ms der Grafikkarte. Aus der Ferne ist jede Kachel ein kleines
Bild; aus der Nähe wird jeder Block mit seiner Textur gezeichnet. Die Böden der
am längsten nicht gesehenen Kacheln werden ab 384 MB freigegeben und neu
gebaut, wenn man sie wieder ansieht.

## Echtfarben {#true-colour}

> 📷 **Screenshot:** derselbe Teil einer Karte nebeneinander in zwei Kartenbereichen (der Arbeitsbereich **Karten**): links der Modus Gelände, rechts Echtfarben, mit einem gelesenen Ressourcenpaket.

**Echtfarben** zeigt die Karte so, wie sie nach dem Export im Spiel aussehen
wird, statt in Massifs eigenen Farben: Die Oberseite jedes Blocks hat die Farbe
seiner Textur, und Gras, Laub, Ranken und Wasser nehmen die Tönung an, die das
Spiel ihnen in dem Biom gibt, in dem sie stehen, ob gemalt oder automatisch,
gelesen aus den Farbtabellen des Spiels anhand von Temperatur und Niederschlag
des Bioms (oder der Farben, die das Biom selbst angibt: Tafelberge, Sümpfe,
warme Ozeane). Ein Fluss-Biom, das im Modus Biom blau gemalt ist, hat hier
grünes Gras, wie im Spiel. Pflanzen von Bodendecken und die Blöcke von Bäumen
zeigen sich ebenfalls in ihren eigenen Farben, ebenso Blöcke aus Mods, anhand
ihrer Texturen. Die 3D-Ansichten haben denselben Modus: ihre Texturen auf
dieselbe Weise getönt.

Die Farben stammen aus den Blöcken, die im Panel **Blöcke** gelesen wurden:
denen des Spiels, dann jedes Mods, dann jedes dort hinzugefügten
Ressourcenpakets, in ihrer Reihenfolge, wobei das letzte Paket gewinnt, so wie
ein Paket weiter oben in der Liste des Spiels (Rechtsklick auf den Chip eines
Pakets, um es früher oder später zu lesen). Wie im Spiel liegt jedes Paket über
jedem Mod, egal in welcher Reihenfolge sie hinzugefügt wurden: Ein Paket, das
die Blöcke eines Mods neu texturiert oder umfärbt (ArdaCraft über den Gräsern
und dem Laub von Conquest Reforged), zeigt sein eigenes Aussehen, seine
Texturen, Modelle und Farbtabellen. `colormap/grass.png` und `foliage.png`
eines Pakets ersetzen die des Spiels, und Pakete für OptiFine (oder MCPatcher)
geben Blöcken eigene Farbtabellen: `optifine/colormap/*.properties` mit ihren
`blocks=`, gelesen nach Temperatur und Niederschlag (`format=vanilla`), nach
Biom und Höhe (`format=grid`, eine Spalte pro Biom nach OptiFines Nummern, eine
Zeile pro Höhenblock ab `yOffset`) oder als eine Farbe (`format=fixed`), sowie
`water.png`, `pine.png`, `birch.png`, `swampgrass.png`, `swampfoliage.png` und
`palette.block.*` in `color.properties`. Pakete, die als Ordner im
`resourcepacks` einer Instanz liegen, werden ebenfalls gelesen. Ein Hinweis
unten links auf der Karte nennt, wessen Farben sie zeigt. Die Seite **Rendern**
tönt ihre Blöcke mit denselben Tabellen.

Die Ansicht wird Kachel für Kachel im Hintergrund gezeichnet, wie die anderen
Modi, und neu, wo die Karte bearbeitet wird oder wenn andere Blöcke oder Pakete
gelesen werden.

## Mods und Ressourcenpakete {#mods-and-resource-packs}

Massif malt mit jedem Block deines Spiels und der Mods und Ressourcenpakete, die du ihm gibst. **Datei ▸ Spiel und Mods…** (auch **Spiel und Mods…** oben im Panel **Blöcke**) wählt sie aus:

- **Minecraft**: die gelesene Version des Spiels, gefunden unter den Installationen des Launchers. **Wählen…** liest die **Client-JAR einer anderen Version**.
- **Mods**: **Mods hinzufügen…** nimmt die JARs von Mods mit Blöcken (aus dem Ordner `mods` deiner Instanz), die Ressourcenpakete (`.zip`), die ihnen ihre Texturen geben, und die für WorldPainter erstellten Blocklisten (`.csv`), die ihre Zustände angeben: Ihre Blöcke werden gemalt und exportiert wie die des Spiels. **Instanz…** nimmt die Instanz eines Modpacks auf einmal (CurseForge, Prism, Modrinth…): ihre Mods mit Blöcken, ihre Ressourcenpakete und ihre Blocklisten, über der Version des Spiels, die sie spielt.
- Jeder Mod und jedes Paket ist ein Chip: Rechtsklick darauf für **Früher lesen** oder **Später lesen (gewinnt)**, so wie ein Paket weiter oben in der Liste des Spiels gewinnt, oder **Entfernen**.

Einmal gelesen, stehen die Blöcke eines Mods im Panel **Blöcke** und unter den Geländen, seine Biome im Panel **Biome** (siehe [Biome aus Mods und Datenpaketen](#biomes-of-mods-and-data-packs)), seine Texturen in den 3D-Ansichten und in [Echtfarben](#true-colour) und seine Bauwerke unter denen des Werkzeugs **Bauwerke**. Ein gelesenes Ressourcenpaket ändert die Texturen und Farben, die Massif zeigt, über denen der Mods. Der Export schreibt die Blöcke von Mods mit ihren IDs: Öffne die Welt mit diesen installierten Mods. Der Export-Dialog warnt, wenn die gewählte Version nicht zu den Mods der Karte passt.

![Datei ▸ Spiel und Mods…: die gefundene Minecraft-Version, Mods und Instanzen](images/game-and-mods.png)

### Blockpaletten {#block-palettes}

Eine Blockpalette sagt, woraus die Gelände einer Karte bestehen: das Gras,
Gestein, der Sand, Kies und Schnee, die der Generator nach Höhe und Hang legt
(und der Basalt und Schwarzstein entlang eines Lavameers), die anderen
natürlichen Gelände (Erde, Podsol, Moos, Schlamm, Ton, Eis…) und das Gestein
darunter, wo Höhlen gegraben und Erze gelegt werden. Seen, Flüsse, die
automatische Bemalung und die Pinsel malen dieselben Gelände, sodass auch ihre
Strände und Betten der Palette folgen. Ein Gelände, das eine Palette auslässt,
ist das des Spiels; deine eigenen Gelände werden nie angefasst.

![Das Fenster der Blockpaletten](images/palettes.png)

**Vanilla**, die Blöcke des Spiels, ist bei Massif dabei. Auch ein Mod kann
eine Palette seiner Blöcke haben, die erst angeboten wird, wenn die Blöcke
dieses Mods gelesen sind (siehe [Blöcke aus Mods](#blocks-from-mods)): Die
Menüs listen Vanilla, die Paletten der für diese Karte gelesenen Mods und deine
eigenen. Massif kennt in seinem Code keinen Mod: Die Palette eines Mods sind
Daten, ein *Mod-Profil*, das mit Massif ausgeliefert wird
(`crates/massif-core/assets/mods/<namespace>/`: der Name des Mods, die Version
des Spiels, für die er gemacht ist, und seine Palette), und jeder Mod kann eins
haben.

Das Profil von Conquest Reforged zum Beispiel hat eine Palette, die aus den
Listen erstellt ist, die Conquest für WorldPainter schreibt (`conquest_wp.csv`):
seine Grasblöcke, lehmige Erde und braune Erde, Waldböden für Podsol,
Torfmoos, Schlamme, graue und bemooste Kalksteine, kleine Steine und Findlinge
auf felsigem Boden, gelbbrauner Sand an den Stränden, Kiese und Kiesel in Fluss-
und Seebetten, Schnee über eisigem Kalkstein, Gletschereis und verwitterter
Basalt, wobei sich mehrere Blöcke jede Oberfläche in Flecken teilen. Das Gestein
darunter bleibt der Stein des Spiels, also sind die Erze die des Spiels.

**Eine wählen.** **Blöcke** in den Einstellungen für eine neue Karte wählt die
Palette einer neuen Karte; ihre Vorschau zeigt sie, und die Zeile unter den
Einstellungen nennt die Version, für die sie ist: die, die das Profil ihres
Mods nennt. Wenn eine Palette die Blöcke eines Mods verwendet, der noch nicht
gelesen, aber in einer Instanz hier installiert ist, liest **Karte erstellen**
(und **Blöcke** im Panel **Info**) diese Instanz so, wie es **Verwenden** im
Panel Blöcke tut. Später macht **Blöcke** im Panel Info (Welt) die ganze Karte
auf einmal aus einer anderen Palette, in einem Schritt zum Rückgängigmachen:
Nichts wird neu gemalt, die Gelände bestehen nur aus anderen Blöcken. Die Karte
speichert ihre Palette in ihrer Datei.

**Deine eigenen.** **Paletten bearbeiten…** unten in beiden Menüs öffnet die
Paletten. Vanilla und die Paletten der gelesenen Mods werden so gezeigt, wie sie
sind: **Duplizieren** macht aus jeder davon eine eigene, **Aus dieser Karte**
eine aus den Blöcken der Gelände der offenen Karte. Wähle ein Gelände (zuerst
die des Generators, dann die anderen, ein Punkt markiert die, die die Palette
festlegt), dann jede seiner Schichten von der Oberfläche abwärts: wie tief sie
reicht, ob ihre Blöcke in Flecken liegen und wie groß, und ihre Blöcke, jeder
mit einer Gewichtung (sein Anteil steht daneben). Klicke eine Schicht an, um
sie zu wählen, dann einen Block im Raster darunter (die des Spiels und der in
Blöcke gelesenen Mods, mit Suche), oder tippe eine beliebige ID mit ihren
Eigenschaften (`mod:block[axis=x]`), für einen Block eines Mods oder
Ressourcenpakets, der hier nicht gelesen ist. **+ Layer** fügt eine unter den
anderen hinzu, **Zurück zu dem des Spiels** überlässt das Gelände dem Spiel.
**Gestein unter den Geländen** legt das Gestein über und unter Y 0 fest. Deine
Paletten werden mit Massifs Einstellungen gespeichert; eine, die sich geändert
hat, seit sie einer Karte gegeben wurde, wird erneut gegeben, indem du sie in
**Blöcke** wählst.

### Blöcke aus Mods {#blocks-from-mods}

Massif malt mit den Blöcken jedes Mods wie mit denen des Spiels: den 17.000
Blöcken von Conquest Reforged, Chipped, Macaw's und dergleichen, gemacht für
Forge, NeoForge, Fabric oder Quilt. Kein Mod wird gesondert behandelt: Was
Massif von einem liest (seine JAR, seine Instanz, seine Liste für
WorldPainter), liest es von allen.

> 📷 **Screenshot:** das Panel Blöcke mit den Blöcken eines Mods unter seinem Namen, die Suche findet einen, **Alle Formen** an.

**Spiel und Mods.** Das Panel **Blöcke** listet die Blöcke, mit denen gemalt
wird; aus welchem Spiel und welchen Mods sie stammen, legst du unter
**Datei ▸ Spiel und Mods…** fest, das auch die Schaltfläche oben im Panel
Blöcke öffnet: die Version von Minecraft (gefunden neben jeder Instanz und
überall dort, wo der offizielle Launcher, CurseForge auf jedem Laufwerk, die
Modrinth App, Prism, MultiMC, ATLauncher oder GDLauncher sie ablegen;
**Wählen…** für eine andere JAR), die Mods und die Instanzen. Das Panel
**Gelände** enthält die eigenen Gelände der Karte.

**In einem Schritt, aus der Instanz des Modpacks.** Massif durchsucht die hier
installierten Instanzen (CurseForge, Prism, MultiMC, Modrinth oder der
offizielle Launcher, auf jedem Laufwerk) nach Mods mit Blöcken, egal welche
Mods. Die, deren Blöcke noch nicht gelesen sind, werden in
**Datei ▸ Spiel und Mods…** (auch die Schaltfläche oben im Panel Blöcke) unter
**Mods mit Blöcken in deinen Minecraft-Instanzen** aufgelistet: jede Instanz
in einer Zeile, mit ihrem Loader, der Version des Spiels, die sie spielt, und
wie viele Mods mit Blöcken sie hat, und **Verwenden** liest sie. Klicke eine
Zeile an, um ihre Mods aufzuklappen, einen pro Zeile, nach Namen: der Name,
den sich der Mod selbst gibt (in `mods.toml`, `fabric.mod.json` oder
`mcmod.info`), sonst der Dateiname seiner JAR ohne Versionen und Loader, dann
seine ID und wie viele Blöcke er hat; fahre mit der Maus über einen Mod, um
den Dateinamen seiner JAR zu sehen. Sobald es viele sind, findet eine Suche
über der Liste Instanzen und Mods nach Name, ID oder Dateiname und klappt die
Instanzen bei den gefundenen Mods auf. Instanzen mit Blocklisten für
WorldPainter stehen zuerst. **Instanz…** liest jedes andere Modpack: Wähle
seinen Ordner (den mit `mods` darin oder den der Instanz selbst). Das Lesen
einer Instanz:

- liest ihre Mods, die Blöcke haben (die anderen, Sodium, Iris und
  dergleichen, werden ausgelassen), ihre für WorldPainter erstellte Blockliste
  (siehe unten) und die Ressourcenpakete, die sie im Spiel aktiviert hat;
- liest die Blöcke, die ihre KubeJS-Skripte erstellen, als Mod namens KubeJS:
  die, die ihre Startskripte registrieren (`StartupEvents.registry('block', …)`
  oder `onEvent('block.registry', …)` vor KubeJS 6), mit dem Namen, dem Typ
  (ein Würfel, eine Stufe, eine Treppe, ein Zaun, eine Mauer, eine
  Feldfrucht) und den Texturen, die das Skript ihnen gibt (`displayName`,
  `textureAll`, `texture('up', …)`, `model`), die Texturen aus ihrem Ordner
  `kubejs/assets`, so wie KubeJS sie selbst beim Start des Spiels erstellt;
  sowie die Zustände, Modelle und Texturen, die in diesem Ordner stehen und
  über das gewinnen, was Massif aus einem Skript macht. Massif liest die
  Skripte, es führt sie nicht aus: Ein Block, dessen ID per Code gebildet wird
  (in einer Schleife, aus einer Variablen), ist nicht bekannt;
- liest sie über der Version des Spiels, die die Instanz spielt, wenn diese
  Version hier installiert ist; sonst über der gerade gelesenen Version, und
  das Panel sagt das.

**Eine Datei nach der anderen.** **Mods hinzufügen…** nimmt die JARs von Mods
(aus dem Ordner `mods` einer Instanz), Ressourcenpakete (`.zip`, nach den Mods
gelesen: Die Texturen eines Pakets ersetzen die seines Mods) und Blocklisten
für WorldPainter (`.csv`). Jede Datei erscheint als Chip; ein Klick darauf
nimmt sie heraus. Sie werden gemerkt und bei jedem Start von Massif erneut
gelesen.

**Verbundene Texturen.** Fusion zeichnet eine Textur über mehrere Blöcke
hinweg (continuous), nach Position (random) oder mit den Blöcken daneben
verbunden (connecting), aus einem Kachelblatt, das seine `.png.mcmeta`
beschreibt; OptiFine (und Continuity, das dessen Dateien liest) tut dasselbe
aus `optifine/ctm/**/*.properties`: `method=ctm` (47 Kacheln), `ctm_compact`,
`horizontal`, `vertical`, `repeat` und `random`, für die Texturen
(`matchTiles`) oder Blöcke (`matchBlocks`), die sie nennen, auf den Seiten,
die sie nennen. Das Panel Blöcke zeigt jeden Block mit der Kachel eines
einzeln stehenden Blocks, in der Größe eines Blocks. In der Ansicht
Echtfarben zeigt aus der Nähe jede Oberseite die Kacheln, die ihre Nachbarn
ihr geben: Ein Block verbindet sich mit denen desselben Blocks auf derselben
Höhe neben ihm.

**Die Blöcke.** Die Blöcke eines Mods kommen nach denen des Spiels, in seinen
eigenen Kreativ-Tabs, wenn er welche angibt
(`assets/<namespace>/groups/*.txt`: die 36 von Conquest Reforged, Cobble and
Brick, Advanced Masonry, Roofing…), mit ihren echten Texturen und Namen,
sonst nach Familie. Eine Familie, die der Name eines Blocks nicht verrät, wird
daraus gelesen, wie der Block gezeichnet ist: ein Kreuz aus zwei Ebenen, eine
Feldfrucht oder Laub ergeben eine Pflanze (`amaranth`, `cattail`, `barley`
eines Mods), Bretter oder ein Stamm ergeben Holz (seine Zäune, Türen,
Schilder), Ziegel, Bruchstein oder Stein einen Baublock. Eine Pflanze, die mit
einem eigenen Modell gezeichnet wird (Wasserlinse, Klee, Laubstreu, Efeu,
Quasten von Regions Unexplored), wird an den Pflanzen-Tags des Spiels erkannt,
in die der Mod sie einordnet (Blumen, Setzlinge, Laub, Feldfrüchte, was Bäume
durchwachsen, was erklettert wird); ein Topf davon nicht. Die Bodenblöcke
eines Mods (`silt_grass_block`, `peat_dirt`, `volcanic_ash` und die nicht
ganz vollen, `peat_dirt_path`, `silt_farmland`) gehören zu den Böden. Volle
Blöcke, Pflanzen und die Blöcke des Bodens werden zuerst gezeigt;
**Alle Formen** fügt jede andere Form hinzu (die Tabs eines Mods listen jeden
Block einmal, und seine Formen folgen ihm): Stufen, Treppen, Bögen, Kapitelle,
senkrechte Stufen, Zäune, Türen… Die Suche durchsucht jeden Block und jede
Form, angehakt oder nicht. Ein voller Block wird zu einem Gelände und jeder
andere (eine Pflanze, eine Form) zu einem Bodenbewuchs, wie die des Spiels.
Die Gelände eines Mods mischen sich, liegen in Mustern und Lagen und dienen der
automatischen Bemalung wie jedes andere. Die hohen Pflanzen eines Mods (seine
Flieder, Pfingstrosen…) wachsen in ihren zwei Hälften, und seine Pflanzen
wachsen auf seinem eigenen Boden: Sein Gras, Moos, seine Waldböden, Erden,
Böden, Schlicke, Schlamme und Torf zählen als Erdboden.

**Jeder Block über seine ID.** Für einen Block, den nichts im Panel findet,
tippe seine ID in das Feld unter der Suche, mit seinen Eigenschaften, wenn er
welche hat: `regions_unexplored:redwood_log[axis=x]`. **Als Terrain** malt
ihn als Boden, **Als Bewuchs** lässt ihn über dem Boden wachsen. Ein Block
unter den gelesenen behält seine Texturen; ein anderer wird so geschrieben,
wie er getippt wurde, und grau gezeichnet, und das Spiel braucht seinen Mod,
um ihn zu haben. Eine vertippte ID oder Eigenschaft sagt, was falsch ist, und
eine Eigenschaft, die die Liste eines Mods für WorldPainter nicht angibt, wird
abgelehnt.

**Die Liste eines Mods für WorldPainter.** Manche Mods schreiben eine Liste
ihrer Blöcke für WorldPainter, im Format für eigene Materialien von
WorldPainter (`<mod>_wp.csv`, die WorldPainter aus dem Ordner `materials`
seiner Einstellungen liest: Conquest Reforged schreibt `conquest_wp.csv`), und
manche daneben die Liste jedes Blocks, den das Spiel registriert
(`blocks-pls.txt`). Massif liest sie für jeden Mod, aus der Instanz oder aus
dem Ordner von WorldPainter, sodass jemand, der WorldPainter nutzt, dieselben
Blöcke findet: Die Liste gibt jede Eigenschaft jedes Blocks und die Werte, die
sie annimmt; die Liste der Registry unterscheidet die echten Blöcke von
Blockdateien der JAR, die das Spiel nie registriert (79 bei Conquest), die
Massif auslässt. Objekte (Schematics) aus geformten Blöcken eines Mods behalten
gültige Zustände, wenn sie gedreht oder gespiegelt werden: Ein Bogen, der
Nord–Süd liegt, dreht sich nach Ost–West, linke und rechte Formen tauschen in
einer Spiegelung.

**Mod-Profile: eine Palette für jeden Mod.** Was Massif über die JAR hinaus
von einem Mod weiß, sind Daten, ein Ordner pro Mod in
`crates/massif-core/assets/mods/`, benannt nach dem Namespace seiner Blöcke.
Massif liefert Profile für Conquest Reforged (`conquest`), Biomes O' Plenty
(`biomesoplenty`), Regions Unexplored (`regions_unexplored`) und Oh The Biomes
We've Gone (`biomeswevegone`) mit; ein Profil wird erst verwendet, wenn die
Blöcke seines Mods gelesen sind. Jeder kann eins für einen anderen Mod
schreiben, ohne Code:

- `profile.json`: der Name des Mods, wie seine JAR ihn angibt, sein Namespace
  und die Version des Spiels, für die er gemacht ist:

  ```json
  { "name": "Regions Unexplored", "namespace": "regions_unexplored", "minecraft": "1.21.1" }
  ```

- `biomes` in `profile.json` (optional): das Biom, das jeder Block des Mods
  verlangt. Ein Gelände aus diesem Block (aus dem Panel Blöcke) erhält es dort,
  wo das Biom auf automatisch steht: **Auto-Biom**, der Modus Biom der Karte
  und der Export geben ihm dieses Biom, so wie der Sand einer Wüste die Wüste
  ergibt. Der Torfschlamm von Regions Unexplored ist sein Bayou, sein
  Schlick-Podsol sein herbstlicher Ahornwald:

  ```json
  { "name": "Regions Unexplored", "namespace": "regions_unexplored", "minecraft": "1.21.1",
    "biomes": { "regions_unexplored:peat_mud": "regions_unexplored:bayou" } }
  ```

- `palette.json` (optional): eine Blockpalette aus den Blöcken des Mods, nach
  Belieben mit denen des Spiels gemischt. `terrains` ordnet einem eingebauten
  Gelände (`Grass`, `Dirt`, `Coarse Dirt`, `Podzol`, `Moss`, `Mud`, `Clay`,
  `Rocky`, `Sand`, `Red Sand`, `Gravel`, `Snow`, `Ice`, `Basalt`…) seine
  Schichten von der Oberfläche abwärts zu: Blöcke mit ihren Gewichtungen, ein
  Tiefenbereich in Blöcken und `patches`, wie breit die Flecken seiner Blöcke
  sind. `colors` gibt die Farbe jedes Mod-Blocks an, für die Karte, bevor das
  Spiel gelesen ist. Am einfachsten schreibst du eins so: Erstelle die Palette
  in **Paletten bearbeiten…** mit gelesenem Mod und kopiere sie dann aus
  Massifs Einstellungen.

  ```json
  { "name": "Regions Unexplored", "colors": { "regions_unexplored:peat_mud": [67, 56, 45] },
    "terrains": { "Mud": { "strata": [ { "blocks": [["minecraft:mud", 2], ["regions_unexplored:peat_mud", 2]],
                                         "depth": [2, 4], "patches": 4 } ] } } }
  ```

Baue Massif neu, und das Profil ist drin. `MASSIF_MOD_JARS=<the mod's jar>
cargo test -p massif-assets mod_profiles_match_their_mods` prüft es gegen den
Mod: seinen Namen, dass jeder Block ein voller Block mit seiner Textur und
einem Zustand ist, den der Mod angibt, und die Farben (es gibt die richtigen
aus). Die Voreinstellungen des Verlaufspinsels brauchen nichts pro Mod: Sie
malen die eingebauten Gelände, die die Palette eines Mods aus seinen Blöcken
macht.

**Export für den Mod.** Ein Mod ist für eine Version des Spiels gemacht: der
von Conquest Reforged für Minecraft 1.20.1, wie seine JAR sagt. Wenn die Karte
die Blöcke eines Mods verwendet, wählt **Exportieren** diese Version und den
Ordner `saves` der Instanz und listet jeden Mod unter **Mods** mit der Anzahl
seiner Blöcke auf, die die Karte verwendet. Es warnt in Rot, wenn eine andere
Version gewählt ist (das Spiel lädt die Blöcke des Mods womöglich nicht;
**Export for** diese Version stellt sie wieder ein), wenn ein Block von einem
Mod stammt, den Massif nicht gelesen hat, und wenn ein Zustand laut der Liste
des Mods keiner des Spiels ist. Blöcke werden mit ihren eigenen IDs und
Zuständen geschrieben
(`conquest:travertine_brick_small_arch[direction=eastwest,waterlogged=false]`),
also öffne die Welt im Spiel mit denselben Mods. Vor Minecraft 1.13, wo Blöcke
nummeriert sind, werden die Blöcke eines Mods als Stein geschrieben.

**Am Spiel geprüft.** Eine Karte, die mit 150 Blöcken von Conquest Reforged
bemalt ist (Gelände, Mischungen, Muster, Pflanzen und Objekte in jede Richtung
gedreht), wird für 1.20.1 exportiert und mit einem unabhängigen Leser wieder
eingelesen: Jeder geschriebene Blockzustand ist einer der 726.881, die das
Spiel registriert. Die 222 MB große JAR von Conquest Reforged wird mit
Minecraft 1.20.1 in etwa einer halben Sekunde gelesen, und ihre Blöcke
belegen etwa 70 MB Speicher.

## Echte Blöcke {#real-blocks}

Massif liest die Blöcke des Spiels aus deiner eigenen Installation: die
Client-JAR einer veröffentlichten Version, gefunden dort, wo der offizielle
Launcher, CurseForge, Prism oder die Modrinth App sie ablegen (auf jedem
Laufwerk, unter Windows, macOS und Linux), oder von Hand gewählt. Nichts vom
Spiel wird in Massif oder das Repository kopiert; die JAR wird an Ort und
Stelle gelesen, in einem Bruchteil einer Sekunde, bei jedem Start von Massif.

![Das Panel Blöcke](images/blocks-panel.png)

- Jede Blockzustandsdatei ergibt einen Block; sein Modell, über seine
  Eltern verfolgt, ergibt die Texturen seiner Oberseite, Seiten und
  Unterseite; Gras, Laub und Wasser werden getönt wie im Spiel (Farben der
  Ebene).
- Die Blöcke und Gelände der offenen Welt nehmen die echten Farben ihrer
  Texturen an, auf der Karte und in der 3D-Ansicht.
- Das Panel **Gelände** zeichnet jedes Gelände mit den Texturen seines
  Hauptblocks.
- Das Panel **Blöcke** listet jeden Block des Spiels nach Familie (Erdboden,
  Stein, Erze, Holz, Pflanzen, Baublöcke, farbige Blöcke, Nether, End), mit
  einem Suchfeld und der Version, aus der gelesen wird. Ein Klick auf einen
  vollen Block macht ihn zu einem Gelände der Welt (Gras, Podsol und Myzel über
  Erde, wie im Spiel; andere Blöcke einige Blöcke tief über dem natürlichen
  Gestein) und malt ihn. Ein Klick auf einen anderen Block (eine Blume, Gras,
  einen Teppich, Koralle…) macht ihn zu einem Bodenbewuchs, der ihn wachsen
  lässt, und malt diesen.
- **Mods** im Panel Blöcke fügt die Blöcke von Mods hinzu: siehe
  [Blöcke aus Mods](#blocks-from-mods).

## Importieren {#importing}

Massif holt herein, was du schon hast:

- **Eine WorldPainter-Welt** (`.world`): **Datei ▸ WorldPainter-Welt importieren…**, der Startbildschirm, oder zieh sie auf das Fenster. Ihre Gelände, Höhen, Wasser, Biome, Ebenen (Bodenbewuchs, Bäume, eigene Objekte, Taschen, Anmerkungen, Tunnel und schwebende Ebenen), Auswahlen und Einstellungen kommen mit; **Datei ▸ Importbericht…** sagt, was hereinkam, was ausgelassen wurde, und bietet an, die Bodendecken aus Ebenenblöcken, die manche Karten (die von Conquest Reforged) legen, zum eigenen Boden zu machen. Wohin jedes Werkzeug von WorldPainter gewandert ist: [Von WorldPainter kommend](coming-from-worldpainter.md); seine Ebenen: [Die Ebenen von WorldPainter in Massif](#worldpainters-layers-in-massif).
- **Eine Minecraft-Java-Welt**: **Datei ▸ Minecraft-Welt importieren…**: ihr Land, Wasser, ihre Biome und Pflanzen und was darauf steht, aus jeder Version, die Massif exportiert. Siehe [Eine Minecraft-Welt importieren](import-minecraft.md).
- **Eine Höhenkarte**: ein Graustufenbild, aus dem eine neue Welt wird, oder zurück exportiert. Siehe [Höhenkarten](#height-maps).
- **Ein realer Ort**: das Relief eines Orts auf der Erde, als neue Welt oder in die Karte. Siehe [Reale Orte](#real-places).
- **Masken**: Bilder, die als Anmerkungen, eine Ebene, ein Gelände, ein Biom, Wasser oder die Höhe auf die Karte gemalt werden. Siehe [Maskenimport](#import-mask).
- **Referenzbilder**: ein Bild über oder unter der Karte zum Nachzeichnen, nie exportiert. Siehe [Referenzbilder](#reference-images).
- **Eine Kopie oder ein Bereich dieser Karte**, anderswo bearbeitet: **Datei ▸ Massif-Karte zusammenführen…**. Siehe [Zusammenarbeiten](#working-together).
- **Pakete**: **Datei ▸ Paket importieren…** fügt ein `.massifpack` hinzu, das jemand geteilt hat. Siehe [Pakete](#packs).

![Der Importbericht einer WorldPainter-Welt](images/import-report.png)

## Höhenkarten {#height-maps}

- **Datei ▸ Neue Welt aus Höhenkarte…** macht eine Welt aus einem
  Graustufenbild – einem 16-Bit-PNG aus Gaea, World Machine oder einem
  Bildbearbeitungsprogramm (JPEG, OpenEXR und rohe quadratische `.r16` /
  `.r32` werden ebenfalls gelesen): für welche Höhe Schwarz und Weiß stehen,
  wie viele Blöcke ein Pixel abdeckt, die Höhe des Meeres; Gelände werden nach
  Höhe und Hang gemalt. Der Startbildschirm bietet das ebenfalls an.
- **OpenEXR**-Höhenkarten (`.exr`) behalten ihre Gleitkommawerte vollständig,
  Half oder 32 Bit: Massif liest ihren Kanal `Y` (oder die Luminanz von `R`,
  `G` und `B`), zeigt den niedrigsten und höchsten Wert der Datei und beginnt
  mit Schwarz und Weiß genau auf diesen Höhen (innerhalb der Grenzen der Welt),
  sodass Höhen in Blöcken wieder dort landen, wo sie waren; eine EXR mit
  Bruchwerten von 0 bis 1 beginnt bei den üblichen Höhen.
- **Datei ▸ Bild teilen…** zeichnet Bilder der Karte, bereit zum Posten auf
  Discord oder Reddit, und zeigt sie als Karussell zur Auswahl (die Pfeile,
  die Vorschaubilder oder ← →): **Diorama**, die ganze Karte als Block mit
  ihren Seiten, auf einem weichen Hintergrund; **Relief**, ein flacher Blick
  auf das dramatischste Relief der Karte, die Sonne tief und seitlich;
  **Karte**, die Karte von oben in den Farben, die das Spiel seinen Blöcken
  gibt (in den Farben ihrer Gelände, wenn die Blöcke des Spiels nicht gelesen
  sind), mit Maßstab und Nordpfeil; **Karte und Relief**, beide
  nebeneinander. Ein Band am unteren Rand nennt den Namen der Karte, ihre
  Größe und die Minecraft-Version, mit Massifs Zeichen; es kann weggelassen
  werden, hell oder dunkel sein. Die Bilder sind 16:9 (1920 × 1080), quadratisch
  (1080 × 1080) oder 4K, in wenigen Sekunden aus einer Kopie der Karte
  gezeichnet; **Kopieren** legt das gewählte in die Zwischenablage,
  **Als PNG speichern…** speichert es.
- **Datei ▸ Höhenkarte exportieren…** speichert die Oberfläche der Karte (mit
  ihren Ebenen und dem Geformten) als 16-Bit-PNG, Schwarz der Boden der Welt,
  Weiß ihre Obergrenze, oder, mit dem im Dialog gewählten Format **OpenEXR**,
  als EXR mit einem 32-Bit-Gleitkommakanal `Y`, der die Höhe jeder Säule in
  Blöcken enthält, für Gaea, World Machine oder Houdini.
- In einem Graphen holt der Knoten **Dateieingabe** eine Datei als Relief
  herein: eine Höhenkarte (über das Gelände gestreckt, Schwarz und Weiß auf
  beliebige Höhen gesetzt), eine WorldPainter-`.world` oder eine `.massif` (an
  das Gelände angepasst oder an ihrem eigenen Ort gelesen). Seine Ausgänge
  Height, Water und Colour funktionieren wie die des Map-Knotens, und die
  Datei wird neu gelesen, wenn sie sich ändert. Der Pfeil neben
  **Auf die Karte anwenden** im Generator-Ansicht speichert, was ein Graph erzeugt, als
  16-Bit-PNG-Höhenkarte oder als OpenEXR seiner Höhen in Blöcken
  (**Height map: Save…**), ein Block pro Abtastwert, ohne es in die Karte zu
  schreiben.
- Der Knoten **Heightmap** des Geländegenerator liest ebenfalls OpenEXR, sein
  niedrigster Wert als Schwarz und sein höchster als Weiß; neben der Datei
  werden die beiden Werte gezeigt, und ein Klick darauf macht sie zu
  **Niedrig** und **Hoch**.

![Die Seite Aus einer Höhenkarte des Startbildschirms mit gewähltem 16-Bit-PNG](images/from-height-map.png)

## Reale Orte {#real-places}

Eine Welt oder ein Teil davon aus dem Relief eines realen Orts auf der Erde.

> 📷 **Screenshot:** Datei ▸ Neue Welt aus einem realen Ort… mit einem nach Namen gefundenen Gebirge, dem orangefarbenen Umriss der Karte auf der kleinen Karte und darunter dem Bild des Bodens, den es erzeugt.

- **Datei ▸ Neue Welt aus einem realen Ort…** (auch **Aus einem realen Ort**
  auf dem Startbildschirm) macht daraus eine neue Welt;
  **Bearbeiten ▸ Relief eines realen Orts…** schreibt es in die offene Karte,
  in die Auswahl (nach ihrer Gewichtung, entlang eines weichen Rands
  ausblendend) oder über die ganze Karte. Beide schreiben die Höhen, setzen
  das Meer unter den Meeresspiegel (und nehmen es vom Land darüber) und malen
  den Boden mit der automatischen Bemalung; in der Karte ist es ein Schritt
  zum Rückgängigmachen.
- **Gelände.** In der Karte sagt **Gelände** im Abschnitt **Karte**, was aus
  der Bemalung wird. **Neu bemalen** (die Standardeinstellung) bemalt das neue
  Land nach dem realen Ort, wie eine neue Welt (Sand nur am Wasser, Fels an
  Klippen, Schnee über der Schneegrenze), und entfernt die dort gemalten Biome,
  Bodenbewüchse und Objektebenen, damit die Sandgruben und Biome der alten
  Karte nicht zufällig über dem neuen Relief liegen. **Behalten** schreibt nur
  die Höhen und das Wasser, die Gelände und alles Gemalte bleiben.
- **Blöcke.** Die Blockpalette, wie im Dialog Neue Karte: Vanilla, deine
  eigenen Paletten und die der Mods, deren Blöcke gelesen sind (etwa die von
  Conquest Reforged). Eine neue Welt besteht daraus. In der Karte beginnt sie
  als Palette der Karte; eine andere wechselt die Palette der Karte mit dem
  Relief, ihre Gelände auf der ganzen Karte aus den Blöcken dieser Palette, im
  selben Schritt zum Rückgängigmachen.
- **Kartengröße.** Über die ganze Karte (ohne Auswahl) sagt der Abschnitt
  **Karte** des Dialogs deutlich, dass das Land der Karte ersetzt wird, und
  ihre **Größe** kann beibehalten oder geändert werden: **Ändern** nimmt eine
  neue Breite und Tiefe in Blöcken, nach der Eingabe auf ganze Kacheln von 128
  gerundet, bis zu 32.768 pro Seite (die Kette zwischen ihnen hält sie gleich,
  bis sie angeklickt wird, wie bei jeder Größe einer Karte: Neue Karte, eine
  neue Welt aus einem realen Ort). Die Karte wird um ihre Mitte beschnitten
  oder erweitert, und die Höhen des Orts füllen sie ganz, neuen Boden
  eingeschlossen. Die anderen Ebenen und der geformte Boden (und mit
  **Behalten** die gemalten Biome, Bodenbewüchse und Objekte) bleiben dort, wo
  die neue Größe die Karte abdeckt, und fallen außerhalb weg. Ein Hinweis nennt
  die Größe, wo sie beginnt und etwa wie viel Speicher sie braucht, und warnt
  vor einer Karte, die langsam sein wird (über 16.384 Blöcke pro Seite) oder
  vielleicht nicht in den Speicher des Computers passt. Größe und Relief sind
  ein Schritt: Rückgängig stellt die Karte wieder her, wie sie war, samt
  Größe. (Im Geländegenerator legt **Terrain size** des Graphen in den
  **Knoteneigenschaften** fest, wie viel der Welt das Gelände abdeckt.)
- **Quelle.** **Terrain Tiles** sind die Höhen der ganzen Erde, etwa 30 m
  auseinander (feiner, wo es bessere Daten gibt), Meeresböden eingeschlossen,
  nach Bedarf heruntergeladen. **Eine Datei** liest eine, die du
  heruntergeladen hast: ein GeoTIFF (16 Bit oder 32 Bit, seine Pixelgröße aus
  seinen Tags gelesen), ein 16-Bit-PNG oder ein rohes `.r16` / `.r32`, für das
  du angibst, wie viele Meter ein Pixel abdeckt und für welche Höhen Schwarz
  und Weiß stehen. Eine Datei wird auf der Karte zentriert.
- **Ort.** Tippe den Namen eines Orts und drücke Enter, um ihn zu suchen (mit
  Nominatim von OpenStreetMap; nur wenn du suchst), oder tippe seinen
  Breiten- und Längengrad (`45.83, 6.86`, `33.9S 18.4E`) oder seine Grenzen
  im Norden, Süden, Westen und Osten. Die kleine Karte daneben zeigt das
  Relief der Erde, das Gebiet, das die Karte abdeckt, orange umrandet: Ziehe
  es zum Verschieben, scrolle zum Zoomen.
- **Maßstab.** **Blöcke pro Meter** ist der horizontale Maßstab: 1 macht einen
  Block zu einem Meter, 0.1 zu zehn Metern. Eine neue Welt hat die **Breite**
  und **Tiefe**, die du ihr gibst, bis zu 32.768 Blöcke pro Seite, das Gebiet
  folgt (aufgerundet auf ganze Kacheln von 128 Blöcken, jede aus den Daten
  gelesen); in einer Karte ist das Gebiet das der Karte (oder der Auswahl),
  und der Maßstab legt fest, wie viel der Erde sie abdeckt. Eine Welt von
  16.384 Blöcken pro Seite braucht etwa eine halbe Minute und 650 MB Speicher,
  eine von 32.768 etwa zwei Minuten und 600 MB; ab etwa 30 km werden die Daten
  etwas gröber gelesen (höchstens 1.024 Kacheln), ihre Pixel dann größer als
  ein Block.
- **Saubere Daten.** Höhen, die kein Ort der Erde hat (die Lücken der Daten),
  und einzelne, ein Pixel breite Spitzen und Gruben werden verworfen, aus den
  Höhen um sie herum gefüllt und ohne Stufe angeschlossen; ein ebenso schmaler
  Grat oder eine Rinne bleibt. Eine Kachel, die der Server nicht schickt, wird
  erneut angefordert und sonst aus der Kachel einer gröberen Zoomstufe darüber
  gebildet, an ihren Rändern so gebogen, dass sie an ihre Nachbarn anschließt;
  Statusleiste und Protokoll sagen, wie viele Kacheln nicht zu bekommen waren.
- **Küsten.** Die Daten nahe dem Meer stammen aus Quellen jeder Auflösung und
  schwanken an einer Küste um 0 m: Die Küstenlinie folgt einer glatten Linie
  durch sie hindurch, nicht den Quadraten der Daten, sodass flache Küsten und
  Lagunen keine eckigen Tümpel haben. Wo der feine Teil der Daten in
  Rechtecken über einer groben Füllung liegt (wie an den Küsten Schwedens),
  übernimmt die Füllung in ihrer Nähe deren Küste, und die Nähte entlang der
  Rechtecke werden weggeglättet. Der Meeresboden fällt vom Ufer aus so weit ab,
  wie es die Bathymetrie sagt, über ihre eigenen Zellen geglättet, damit kein
  Rechteck ihrer Quellen sichtbar wird (höchstens etwa 30 m tief, wo nichts
  etwas sagt, fern von Stellen, wo etwas etwas sagt). Ein See, den die Daten
  flach über dem Meeresspiegel angeben, ist Wasser auf seiner eigenen Höhe,
  sein Grund fällt von seinen Ufern ab.
- **Bemalung und Biome.** Der Boden wird nach dem realen Ort bemalt: Sand nur
  am Wasser (ein Strand von etwa 30 m, nicht mehr als 12 Blöcke), Fels an
  steilen Hängen, Schnee über der Schneegrenze des Breitengrads (etwa 3.000 m
  in den Alpen, 5.000 m in den Tropen), nicht nach den Blockhöhen, die
  Maßstab und Überhöhung verschieben. Die Biome folgen: Das Meer ist Ozean
  (Tiefsee, wo es tief ist), warm in den Tropen und kalt zu den Polen hin;
  Seen und Flüsse sind Fluss; der Sand am Wasser Strand.
- **Höhen.** Bei einer **Überhöhung** von 1 behält das Relief nach oben
  denselben Maßstab wie in der Breite. **Meeresspiegel** ist der der Karte,
  und **Reale Höhe dort** die reale Höhe, die auf ihm liegt (0, die des Meeres;
  für einen Ort im Landesinneren der Talboden, das Land darunter dann
  geflutet). Der Boden bleibt zwischen **Tiefste** und **Höchste Stelle**
  (Minecrafts −64 bis 320, die einer höheren Welt oder die eigenen der Karte);
  **In den Bereich stauchen** bringt, was darüber hinausginge, in ihn hinein,
  getrennt über und unter dem Meer, sodass der Gipfel oben steht und das Meer,
  wo es ist, statt ihn abzuschneiden.
- **Küste glätten.** Die Höhendaten kommen in Quadraten (etwa 30 m
  auseinander, stellenweise feiner), und so gelesen, wie sie sind, wären ihre
  Küsten Stufen aus ebenso vielen Blöcken. Die Höhen werden zwischen den
  Abtastwerten mit einer glatten Kurve gelesen, und nahe dem Meeresspiegel
  wird die Küstenlinie über bis zu 30 m gerundet: **Küste glätten** legt fest,
  wie stark, von 0 % (die Daten, wie sie sind, samt Stufen) bis 100 %; der
  Standardwert, 50 %, nimmt die Stufen weg und behält die schmalen Buchten.
  Die Ufer von Seen und der Sand am Wasser folgen derselben Kurve.
- **Vorschau.** Das Bild unter der kleinen Karte zeigt den Boden, den es
  erzeugt, und die Zeile unter den Höhen die realen Höhen, die es liest, und
  die Blockhöhen, die daraus werden.
- **Downloads.** Kacheln kommen aus den offenen Daten von Amazon, ein paar auf
  einmal, im Hintergrund mit Fortschrittsanzeige und **Abbrechen**, und werden
  auf der Festplatte gespeichert (`~/Library/Caches/Massif`,
  `%LOCALAPPDATA%\Massif\cache`, `~/.cache/massif`; bis zu 2 GB, die ältesten
  zuerst verworfen): Ein einmal gesehener Ort funktioniert offline. Massif
  sendet nichts über dich, nur seinen Namen und seine Version. Offline ist ein
  noch nicht gesehener Ort nicht zu bekommen, und Massif sagt das, statt ein
  Loch zu schreiben.
- **Quellenangaben.** Elevation: Terrain Tiles by Mapzen (Tilezen), on AWS Open
  Data. ArcticDEM terrain data DEM(s) were created from DigitalGlobe, Inc.,
  imagery and funded under National Science Foundation awards 1043681,
  1559691, and 1542736; Australia terrain data © Commonwealth of Australia
  (Geoscience Australia) 2017; Austria terrain data © offene Daten
  Österreichs – Digitales Geländemodell (DGM) Österreich; Canada terrain
  data contains information licensed under the Open Government Licence –
  Canada; Europe terrain data produced using Copernicus data and
  information funded by the European Union - EU-DEM layers; Global ETOPO1
  terrain data U.S. National Oceanic and Atmospheric Administration;
  Mexico terrain data source: INEGI, Continental relief, 2016; New Zealand
  terrain data Copyright 2011 Crown copyright (c) Land Information New
  Zealand and the New Zealand Government (All rights reserved); Norway
  terrain data © Kartverket; United Kingdom terrain data © Environment
  Agency copyright and/or database right 2015. All rights reserved; United
  States 3DEP (formerly NED) and global GMTED2010 and SRTM terrain data
  courtesy of the U.S. Geological Survey. Ortssuche: Nominatim, ©
  OpenStreetMap contributors (ODbL). Wenn du eine daraus erstellte Karte
  teilst, nenne sie ebenfalls.

## Maskenimport {#import-mask}

**Bearbeiten ▸ Maske importieren…** malt ein Bild auf die Karte, wie es der
Maskenimport von WorldPainter tut: ein in einem Bildbearbeitungsprogramm
gezeichneter Plan, eine Waldmaske aus einem anderen Werkzeug, eine Biomkarte,
eine Höhenkarte eines Teils der Karte. Massif liest PNG (8 oder 16 Bit, Grau,
Farbe oder Palette, mit oder ohne Alpha), TIFF (8-, 16- oder 32-Bit-Ganzzahlen
oder -Gleitkommawerte, in Streifen oder Kacheln), BMP (1 bis 32 Bit), JPEG und
OpenEXR (als Grautöne, seine Gleitkommawerte, wie sie sind; Schwarz und Weiß
einer Höhe beginnen dann bei seinem niedrigsten und höchsten Wert). Das Bild
wird einmal im Hintergrund gelesen, für den Bereich seiner Werte und eine
Vorschau davon, dann öffnet sich der Dialog.

![Bearbeiten ▸ Maske importieren… mit zwei Bildern: was das erste malt, seine Tonwerte und Schwelle](images/import-mask.png)

**Was es malt**:

- **Anmerkungen**: Ein Farbbild gibt jedem Pixel die nächste der 15 Farben
  der Anmerkungen (**Die nächste der 15**) oder **Eine Farbe** überall dort,
  wo das Bild an ist; ein Graustufenbild malt die gewählte Farbe.
- **Schicht**: jeder Bodenbewuchs, jede Baumebene (als Bäume oder unter den
  Bäumen), Taschenebene oder eine Baumgröße.
- **Gelände**, **Biom**: das gewählte.
- **Wasser**: Wasser bis zur eingestellten Oberfläche (zu Beginn der
  Meeresspiegel).
- **Höhe**: der Boden, als Höhenkarte: Schwarz ergibt die **Höhe von
  Schwarz** (den Versatz), Weiß die **Höhe von Weiß**, die Grautöne die Höhen
  dazwischen (der Maßstab ist die Differenz). Es wirkt auf die Karte, wie sie
  ist, während eine neue Welt aus einer Höhenkarte eine neue erstellt.

**Wo es landet**: **Am Ursprung der Welt** setzt seine obere linke Ecke auf
x 0, z 0, ein Block pro Pixel; **An die Karte angepasst** macht es so groß,
wie die Karte es zulässt, in ihrer Mitte (ein Bild in der Größe der Karte
landet Block für Block darauf). **Maßstab** und **Versatz** verschieben es von
dort: der Maßstab um die Mitte des Bildes, von einem Achtel des Maßstabs, der
zur Karte passt, bis zum Vierfachen davon (100 % ist ein Block pro Pixel), die
Versätze ein Block pro Schritt, von dort, wo das Bild gerade den West- oder
Nordrand der Karte berührt, bis dort, wo es ihren Ost- oder Südrand berührt;
jeder eingetippte Wert wird genau beibehalten. Darunter die Karte im Kleinen,
das Bild darüber, wo es landet, so eingefärbt, wie es malen wird: Ziehe das
Bild dort, um es zu verschieben, oder nutze die Pfeiltasten, ein Block pro
Druck (mit Shift 16).
Größer als ein Block pro Pixel werden die Grautöne zwischen den Pixeln
überblendet; kleiner nimmt jeder Block den Durchschnitt seiner Pixel an
(Farben: den mittleren).

**Wie die Werte gelesen werden**: **An ab einer Schwelle** malt dort, wo das
Grau auf oder über der Schwelle liegt; **Stärke, verstreut** malt diesen Anteil
der Säulen (ein Grau von 30 % etwa 30 % davon), wie es eine Sprühdose tut, jedes
Mal dieselben Säulen. Der **Bereich** reicht von Schwarz bis Weiß oder vom
niedrigsten Wert des Bildes bis zu seinem höchsten (Gleitkommabilder beginnen
dort). **Umkehren** dreht ihn um; **Schwarz lässt die Karte, wie sie ist**
überspringt schwarze Pixel (und die Fast-Schwarztöne eines JPEG), damit nur
zählt, was gezeichnet ist. Transparente Pixel lassen die Karte immer, wie sie
ist.

**Mit dem Vorhandenen**: **Ersetzen** lässt allein das Bild entscheiden, wo
sie liegt, und radiert die Ebene dort aus, wo es aus ist (ein Gelände bleibt,
eine Säule hat immer eins); **Hinzufügen** und **Max** malen dort, wo es an ist,
und behalten, was gemalt war (für eine Ebene, die in einer Säule ist oder
nicht, sind die beiden gleich); **Min** behält die Ebene nur dort, wo sie
gemalt war und das Bild an ist. Für die Höhe addieren sie zum Boden, heben ihn
auf das Bild an oder senken ihn auf das Bild ab. Nur die Kacheln, die die Karte
hat, werden bemalt, innerhalb der Auswahl, wenn es eine gibt; eine
**gesperrte** Ebene behält ihre Säulen.

**Mehrere Bilder** gehen auf einmal hinein: Wähle sie zusammen aus oder nutze
**Bilder hinzufügen…** im Dialog. Jedes hat seinen Tab, mit dem, was es malt
und wie; sie landen alle an derselben Stelle, und **Importieren** fügt sie alle
als einen Schritt zum Rückgängigmachen ein, die Höhenkarten zuerst, damit die
Masken danach den neuen Boden lesen. Das ✕ neben den Tabs lässt eins weg.

**Ränder der Höhen überblenden auf** (sichtbar, sobald ein Bild die Höhe malt)
blendet eine Höhenkarte eines Teils der Karte in das Land um sie herum über:
Über so viele Blöcke von den Rändern des Bildes nach innen geht der Boden
sanft von seiner eigenen Höhe zu der des Bildes über, sodass es an der Naht
keine Klippe gibt (zu Beginn 16 Blöcke; 0 für keine).

**Importieren** läuft im Hintergrund, mit Fortschrittsanzeige und
**Abbrechen**, und ist ein Schritt zum Rückgängigmachen. Das Bild wird
durchgestreamt: ein Band von 128 Zeilen der Karte auf einmal, die nächsten
Zeilen werden derweil dekodiert, nie das ganze Bild im Speicher (außer JPEG
und komprimiertem BMP, die ganz mit 8 Bit dekodiert werden). Auf einem M4 wird
ein Graustufen-PNG von 16.384 × 16.384 auf eine Karte derselben Größe in
1,7 s gelesen und in 2,2 bis 2,6 s gemalt, der ganze Vorgang unter 0,5 GB.

**Das Bild als Referenzbild behalten** (zu Beginn an) lässt das Bild als
[Referenzbild](#reference-images) auf der 2D-Karte, genau dort, wo es landet
(seine Mitte, sein Maßstab), mit der eingestellten Deckkraft, sodass du die
Quelle unter dem siehst, was sie gemalt hat. Es wird mit der Karte gespeichert
und nie exportiert; die Schaltfläche Referenzbilder der Karte zeigt, blendet
ab, verschiebt oder entfernt es wie jedes andere. Bei mehreren Bildern bleibt
das, das beim Drücken von **Importieren** gezeigt wird.

### Das Maskenfenster {#the-mask-window}

Wo das Fenster Platz hat (1100 × 640 Punkte oder mehr), öffnet sich der
Maskenimport als **Maskenfenster**: links groß die Karte, rechts die
Einstellungen, **Importieren** und **Abbrechen** darunter. **Kleiner** kehrt
zum Dialog zurück, und **Maskenfenster** im Dialog kommt wieder dorthin.

Was es über der Karte zeigt:

- **Über der Karte**: das Bild in der Farbe, die es malt, über der Karte.
- **Maske**: das Bild allein, in Grau, so wie seine Werte gelesen werden
  (Tonwerte, Mitteltöne, Weichzeichnen und Schwelle angewendet), die Karte
  darunter abgedunkelt.
- **Vorher**: was die Karte jetzt von dem hat, was das Bild malt: ihre
  Gelände, ihre Biome, die Ebene, ihr Wasser oder ihre Höhen.
- **Nachher**: dasselbe, wie der Import es hinterlässt.
- **Vorher | Nachher**: vorher links einer Linie, nachher rechts davon;
  ziehe die Linie.
- **Änderungen**: nachher, die Säulen, die sich ändern, hervorgehoben, der
  Rest abgedunkelt.

**Überlagern** legt fest, wie stark das Bild oder das, was es malt, über der
Karte liegt, von 0 % (die Karte allein) bis 100 %. Die linke Maustaste zieht
das Bild, das Mausrad (oder eine Zwei-Finger-Geste) zoomt um den Mauszeiger,
die rechte oder mittlere Maustaste verschiebt die Ansicht, **Einpassen** zeigt
Karte und Bild wieder ganz; die Pfeiltasten verschieben das Bild um einen
Block, mit Shift um 16. Unter der Zeichenfläche sagt das Fenster, etwa wie
viele Säulen der Import ändert und welchen Anteil der Karte.

**Was jeder Wert malt** ist die Legende: ab welchem Grau das Ziel gemalt wird
und was darunter geschieht (ausradiert oder belassen, wie **Mit dem
Vorhandenen** sagt), wie dicht eine verstreute Ebene wächst, für welche Höhen
Schwarz und Weiß stehen oder, bei einem Farbbild, jede Anmerkungsfarbe, die es
enthält, und wie viel davon.

**Stufen** zeigt das Histogramm des Bildes, seine Grautöne von Schwarz bis
Weiß, mit der Kurve, durch die seine Werte laufen: **Schwarzpunkt** und
**Weißpunkt** (auch auf dem Histogramm ziehbar) strecken die Grautöne zwischen
ihnen über den ganzen Bereich, **Mitteltöne** hellt sie auf (über 1) oder
dunkelt sie ab, und **Weichzeichnen** macht das Bild über so viele Blöcke
weicher, bevor eine Schwelle es schneidet, für weiche Ränder, oder glättet eine
Höhenkarte. **Tonwerte zurücksetzen** stellt sie zurück. Sie gelten für den
Import selbst, so wie die Ansichten ihn zeigen.

Die Ansichten werden aus der einmal mit dem Bild gelesenen Karte berechnet
(eine Säule alle paar Blöcke, höchstens 512 in der Breite) und aus der
Vorschau des Bildes, egal wie groß sie sind: Verschieben, Skalieren oder das
Ändern einer Einstellung zeichnet sie sofort neu. Der Import selbst liest
jedes Pixel und bemalt jede Säule.

### Eine Region hinaus und zurück {#a-region-out-and-back}

**Datei ▸ Region exportieren…** schreibt einen Teil der Karte als Bilder mit
1 Pixel pro Block, um ihn in einem anderen Werkzeug (World Machine, Gaea,
einem Bildbearbeitungsprogramm) zu bearbeiten und zurückzuholen: die
**Auswahl** (ihr umschließendes Rechteck), **die ganze Karte** oder **diese
Blöcke** (eine obere linke Ecke und eine Größe). In einen eigenen Ordner,
benannt nach der Karte und der Ecke der Region, kommen `height.png` (16
Bit: Schwarz ist der Boden der Welt, Weiß ihre Obergrenze), ein Bild für
jedes Gelände und jede Ebene, die dort vorkommen (`terrain Grass.png`,
`cover Tall grass.png`, `trees Big oaks.png`, `under the trees …`,
`pockets …`, `tree size medium.png`: weiß, wo es vorkommt, sonst schwarz),
und auf Wunsch eines für jedes Biom, das Wasser und die Anmerkungen (in
ihren Farben, sofern es welche gibt). Daneben sagt `region.txt`, wo die
Region liegt und für welche Höhen Schwarz und Weiß stehen:

```text
x = -512
z = -512
width = 1024
depth = 1024
black = -64
white = 320
```

**Bearbeiten ▸ Maske importieren…** liest, wenn du ihm diese Bilder gibst
(alle auf einmal oder die, die aus dem anderen Werkzeug zurückgekommen
sind), die `region.txt` daneben und setzt sie wieder an ihren Platz (**Wo
region.txt es sagt**; ein Bild, das inzwischen vergrößert oder verkleinert
wurde, wird auf die Region skaliert). Jedes malt, was sein Name sagt, die
Höhen zwischen dem Schwarz und dem Weiß der Datei. Nur ein Name, den das
andere Werkzeug beibehalten hat, wird verstanden; für jedes andere Bild
wählst du wie üblich ein Ziel. Die Zeilen werden geschrieben, während sie
gelesen werden, eine Kachelreihe nach der anderen: Eine Region von
16.384 × 16.384 Blöcken, ihre Höhenkarte und ein Gelände, wird auf einem M4
in etwa 2 s geschrieben.

Ist **Bei der Rückkehr prüfen** eingeschaltet (was es ist, solange du es
nicht ausschaltest), behält Region exportieren außerdem eine Version der
Karte und schreibt `zone.json` neben die Bilder. Kommen die Bilder zurück,
werden sie auf diese Version gemalt, und was sie ändern, wird auf der Karte
zum Annehmen oder Ablehnen gezeigt, als Beitrag: siehe
[Eine Zone durch ein anderes Werkzeug](versioning.md#a-zone-through-another-tool).

**Massif-Karte** (statt Bilder) schreibt die Region stattdessen als eigene `.massif`, mit
einem Rand aus ganzen Kacheln drumherum, damit jemand sie in Massif bearbeiten kann; Datei ▸
Massif-Karte zusammenführen… holt diese Arbeit zurück: siehe
[Eine Region der Karte für jemand anderen](versioning.md#a-region-of-the-map-for-someone-else).

### Ein Teil der Karte als Schematic {#a-part-of-the-map-as-a-schematic}

**Datei ▸ Auswahl als Schematic exportieren…** (oder **Als Schematic
exportieren…** unter der Auswahl in den Einstellungen eines Auswahlwerkzeugs)
schreibt die ausgewählten Säulen als Schematic, um einen Berg, ein Dorf oder
einen Wald mit WorldEdit einzufügen oder mit Litematica danach zu bauen. Es
enthält die Blöcke, die der Export nach Minecraft dort schreibt, auf
dieselbe Weise gebaut: den Boden und seine Schichten, das Wasser, wie der
Export es setzt, die Höhlen, die Pflanzen der Bedeckungen, die Bäume und
anderen Objekte, die Bauwerke mit ihren Truhen und Schildern.

- **Format**: **WorldEdit .schem** (Sponge-Schematic Version 3: WorldEdit
  7.3 und neuer, FAWE, Axiom), **WorldEdit 7.2 .schem** (Version 2, Biome
  pro Säule) oder **Litematica** (`.litematic`, ohne Biome).
- **Hinunter bis**: eine Anzahl Blöcke **unter dem tiefsten Boden** der
  Auswahl (anfangs 8) oder **den Weltboden**. Der Kasten reicht bis zum
  höchsten Block der Auswahl hinauf.
- **Bäume und Objekte**, **Bauwerke**, **Biome**: werden weggelassen, wenn
  ausgeschaltet.
- **Luft behalten**: Beim Einfügen räumt die Luft weg, was dort steht
  (WorldEdits `//paste -a` lässt sie weg). Ausgeschaltet sind die leeren
  Blöcke Strukturleeren, die Litematica und Massif so lassen, wie sie sind;
  WorldEdit setzt sie als Blöcke, also behalte für WorldEdit die Luft.
- **Ursprung**: die Mitte der Grundfläche des Kastens oder seine Ecke: von
  wo aus sich der Kasten von dem Block aus erstreckt, auf dem ein Spieler
  beim Einfügen steht.

Die Blöcke werden im Hintergrund gebaut, sobald sich der Dialog öffnet, und
erneut, wenn sich eine Einstellung ändert, von der sie abhängen (**Stopp**
hält das an), und die Datei wird aus ihnen erzeugt. So zeigt der Dialog,
noch bevor etwas gespeichert ist, die Größe und die Höhen des Kastens, wie
viele Blöcke er enthält, die Größe der Datei, die **Materialien** (jeder
Block mit seinem Namen, der häufigste zuerst, mit seinem Symbol) und die
**Bäume und Objekte** jeder Objektebene. **Als Text kopieren** kopiert die
Größe und die Materialien, je eines pro Zeile. Ein Kasten darf 64 Millionen
Blöcke enthalten; ab 16 Millionen gilt er als groß, da WorldEdit und
Litematica ihn nur langsam einfügen und Massifs eigener Objektimport ihn
ablehnt. Eine Auswahl von 256 × 256 Säulen Hügelland mit Bäumen wird in
etwa 1 s gebaut und geschrieben.

In der Objektliste einer Objektebene schreibt **Als .schem exportieren…** die
gewählten Objekte als Sponge-Schematics, ihr Ankerpunkt der Ursprung: eines
in eine Datei, mehrere in einen Ordner, je eine Datei. **Bäume wachsen
lassen…** schreibt seine Bäume auf dieselbe Weise.

## Neue Welten und Export {#new-worlds-and-export}

Eine Karte wird auf dem Startbildschirm angelegt und vom Export als Minecraft-Welt geschrieben. Diese Seite enthält die Einstellungen einer neuen Karte, jede Option des Exportdialogs, die Spielversionen, für die er schreibt, und die Weltregeln.

### Eine neue Karte {#a-new-map}

Eine neue Karte (der Startbildschirm) bekommt einen Namen, eine Größe
(Breite × Tiefe, in Vielfachen von 128 Blöcken, bis 65.536: Gib eine
beliebige Zahl ein, und sobald du Enter drückst oder das Feld verlässt, wird
sie zum nächsten Vielfachen, mit einem Hinweis darunter — aus 5000 wird
4.992), ihre **Höhe** — die von Minecraft selbst (−64 bis 320) oder höher,
bis 512, 1024 oder 2032 (das Höchste, was Minecraft erlaubt), und bis
−2032 tief —, ihr Land — eine
Topografie (flach, Flachland, Hügel, Berge, Inseln) mit ihrer Reliefhöhe
(bis zum Fünfzehnfachen der Landform in einer hohen Welt; Gipfel nähern
sich der Obergrenze der Welt, statt flach abgeschnitten zu werden),
Formgröße und Bodenhöhe, oder eine Vorlage des Geländegenerators
(Alpenkette, Kontinente, Archipel…), deren Karte sich dann auf der
Gelände-Seite mit ihren Nodes öffnet —, den Wasserspiegel, Lava statt
Wasser (undurchsichtig und leuchtend, ihre Ufer versengter Basalt und
Schwarzstein, nie Sand), Strände (Sand am Wasser entlang, bis zu sechs
Blöcke davon entfernt: tiefer liegender Boden weiter landeinwärts bleibt
Gras), automatische Gelände (Gras, Sand, Fels und Schnee nach Höhe und
Neigung) oder ein einziges, und einen Startwert; eine Vorschau der ganzen
Karte aktualisiert sich, während du sie änderst. Eine Karte aus einer
Höhenkarte bekommt ebenfalls eine Höhe.

### Der Exportdialog {#the-export-dialog}

**Datei ▸ Nach Minecraft exportieren…** (⌘E) öffnet den Exportdialog. Seine drei Reiter an der rechten Seite stellen denselben Export ein; wechsle zwischen ihnen, bevor du **Exportieren** wählst.

#### Allgemein {#general}

- **Speicherort**: der **Speicherort** (deine Minecraft-Spielstände, von selbst gefunden; **Ordner wählen** für einen anderen) und der **Name** der Welt in Minecraft.
- **Minecraft**: die Version, für die geschrieben wird, von 1.7.10 bis 26.3 und jedes neuere installierte Spiel (die installierten sind markiert). Eine Zeile sagt, was die Chunks dieser Version fassen (Y −64 bis 320 für heutige Chunks, 0 bis 255 vor 1.18). Mit Mods auf der Karte sagt ein Hinweis, wenn die Version nicht zu ihnen passt, mit einer Schaltfläche, um für deren Version zu exportieren.
- **Spiel**: **Cheats erlauben**, **Bauwerke jenseits der Karte** (Minecraft erzeugt Dörfer, Festungen und Ähnliches in dem Land, das es rund um die Karte erzeugt) und **Nur die Auswahl**, wenn es eine gibt (nur die Kacheln von 128 × 128 Blöcken, die sie berührt, werden geschrieben).
- **Weltbarriere**: ihre **Mitte** und **Größe**, und **An Karte anpassen**, um sie auf der Karte zu zentrieren, gerade groß genug.
- **Datenpakete**: ZIP-Dateien oder Ordner, die in die Welt kopiert und aktiviert werden (**Datenpakete hinzufügen**, **Datenpaket-Ordner hinzufügen**, **Entfernen**).

[![Reiter Allgemein mit Speicherort, Weltname, Minecraft-Version, Weltbarriere und Datenpaketen.](assets/workspaces/export-general.webp)](assets/workspaces/export-general.webp)

#### Welt {#world}

- **Rund um die Karte**: was ein Spieler jenseits der Ränder findet: **Vanilla-Gelände aus dem Startwert der Welt** oder **Nichts: Die Karte schwebt in der Leere**.
- **Erze**: **Erze legen** im Fels, wie Minecraft sie legt (Minecraft fügt den fertigen Chunks der Karte keine hinzu); wo, wie viele und wie groß, steht in **Bearbeiten ▸ Erze…** (siehe [Erze](#ores)).
- **Spawnpunkt**: wo Spieler beim ersten Mal erscheinen, für diesen Export.

[![Reiter Welt mit gewähltem Gelände aus dem Startwert, eingeschaltetem Erzlegen und den Koordinaten des Spawnpunkts.](assets/workspaces/export-world.webp)](assets/workspaces/export-world.webp)

#### Regeln {#rules}

**Spielmodus** (Überleben, Kreativ, Abenteuer, Zuschauer), **Schwierigkeit** (Friedlich, Einfach, Normal, Schwer), **Hardcore** und die **Weltregeln**: eine Vorlage oder jede Regel einzeln (siehe [Weltregeln](#world-rules)).

[![Reiter Regeln mit Kreativmodus, Schwierigkeit Normal und der Weltregel-Vorlage Vanilla.](assets/workspaces/export-rules.webp)](assets/workspaces/export-rules.webp)

#### Testexport {#test-export}

**Test-Export…** schreibt einen Teil der Karte in eine eigene Welt neben dem Export („*Name* test“), um ihn schnell im Spiel auszuprobieren: **Die Auswahl**, **Um die Ansicht** (384 × 384 Blöcke um die Mitte der Kartenansicht), **Diese Blöcke** (eine Ecke, Breite und Tiefe eingetippt) oder **Regionen**: **Auf der Karte wählen…** zeigt das Raster und die Namen der Regionsdateien über der Karte; ein Klick nimmt eine Region von 512 × 512 Blöcken, ein Ziehen nimmt oder lässt mehrere, und **Fertig** kehrt zurück. **An Regionen ausrichten** rundet die anderen Teile auf ganze Regionsdateien auf. Der Dialog listet die Regionsdateien auf, die er schreiben wird (`r.0.-1.mca`…), und **Test exportieren** schreibt sie.

![Der Testexport des Exportdialogs mit gewählten Regionen und den aufgelisteten Regionsdateien](images/export-test-regions.png)

### Spielversionen {#versions-of-the-game}

**Datei ▸ Exportieren** schreibt die Welt in einen Minecraft-Spielstandordner
für die Spielversion, die du wählst — anfangs die neueste auf dem Computer
installierte —, mit ihren Cheats, den Bauwerken jenseits der Karte, der
Weltbarriere, dem Spawnpunkt, dem, was die Karte umgibt (Vanilla-Gelände
oder Leere), den Datenpaketen (hineinkopiert und aktiviert) und, in ihrem
Reiter **Regeln**, ihrem Spielmodus, ihrer Schwierigkeit, Hardcore und den
Weltregeln (siehe [Weltregeln](#world-rules)). Versionen vor 1.18 fassen 256
Blöcke Höhe: Die Karte wird unter 0 und über 255 abgeschnitten, und der
Dialog sagt das. Das Wasser wird so geschrieben, dass das Spiel es lässt,
wie es ist (siehe [Wasser im Spiel](#water-in-the-game)). **Test-Export…**
fragt, welcher Teil der Karte ausprobiert werden soll: die Auswahl (zeichne
zuerst mit den Auswahlwerkzeugen ein Rechteck, eine Ellipse oder ein Lasso),
die 384 × 384 Blöcke um die Mitte der Kartenansicht oder eingetippte Blöcke;
die Kacheln von 128 Blöcken, die er berührt, werden in eine eigene Welt
neben dem Export geschrieben („… test“), um das Ergebnis schnell im Spiel zu
prüfen. **Regionen** testet ganze Regionsdateien, wie es der Testexport von
WorldPainter tut: **Auf der Karte wählen…** macht der Karte Platz, mit dem
Raster und den Namen der Regionsdateien darüber; ein Klick nimmt eine Region
von 512 × 512 Blöcken (ein weiterer lässt sie wieder), ein Ziehen nimmt oder
lässt weitere, und **Fertig** am Fuß des Fensters kehrt zum Dialog zurück
(Esc bricht ab). Für die anderen Teile rundet **An Regionen ausrichten** sie
auf die ganzen Regionsdateien auf, die sie berühren, wie es das
Zusammenführen von Karten Region für Region verlangt. In jedem Fall listet
der Dialog die Regionsdateien auf, die er schreiben wird (`r.0.-1.mca`…),
und die Testwelt hat genau diese Dateien und keine anderen.

Die angebotenen Versionen reichen von 1.7.10 bis 26.3, dazu jedes neuere
auf dem Computer installierte Spiel. Ab 1.18.2 (1.19, 1.20, 1.21 bis
1.21.11, 26.1, 26.2, 26.3) werden die Chunks so geschrieben, wie diese
Version sie selbst schreibt, mit ihrer eigenen Datenversion: Das Spiel
öffnet sie, wie sie sind, ohne sie erst umzuwandeln, sodass das erste Laden
schneller geht und bei keiner Umwandlung etwas verloren geht. Ein Block oder
ein Biom, das die Version noch nicht hat, wird zum ähnlichsten, das sie hat
— ein Kirsch- oder Blasseichenstamm zu einem Birken- oder
Schwarzeichenstamm, ein Kirschhain zu einer Wiese, ein Blasser Garten zu
einem Dichten Wald; ein Block, zu dem es nichts Ähnliches gibt, wird aus
Bäumen und Pflanzen weggelassen und ist im Boden Stein —, und ein seither
umbenannter Block bekommt den Namen der Version (Kurzes Gras ist vor 1.20.3
Gras, eine Eisenkette vor 1.21.9 eine Kette). Blöcke von Mods werden
geschrieben, wie sie sind.

Auch die Einstellungen der Welt sind die der Version: `level.dat` bekommt
die Form, die die Version ihr gibt (der Spawnpunkt und die Barriere, wie
1.21.9 sie schreibt, die Barriere ab 1.21.11 in einer eigenen Datei), und
für 26.1 und neuer wird die Welt so angelegt, wie 26.1 sie anlegt — die
Regionen unter `dimensions/minecraft/overworld/`, die Generierung der Welt,
Wetter, Tageszeit und Barriere in eigenen Dateien. Das Spiel öffnet die Welt,
wie sie ist, ohne die Frage nach einer Sicherungskopie und ohne etwas
umzuwandeln.

### Weltregeln {#world-rules}

Der Reiter **Regeln** des Exportdialogs legt fest, was in der Welt von
selbst geschieht, und schreibt es in sie hinein, damit sie so geöffnet wird,
wie eingestellt: kein `/gamerule` mehr, das nach jedem Export einzutippen
wäre.

![Die Regeln des Exportdialogs, Kreativ / Eingefroren gewählt, ausgegraute Regeln, wo die Version sie nicht hat](images/export-rules.png)

- **Spiel**: der Spielmodus, die Schwierigkeit, Hardcore.
- **Vorlage**: **Kreativ / Eingefroren** (nichts erscheint, breitet sich
  aus, wächst oder zerfällt: keine Kreaturen, Patrouillen, kein Fahrender
  Händler und keine Phantome, zufällige Ticks auf 0, Feuer, das sich nicht
  ausbreitet, Kreaturen, die keine Blöcke zerstören, kein Wetter und kein
  Tagesverlauf, für immer Mittag — um eine Karte so abzugehen, wie sie
  gebaut wurde), **Sicheres Überleben** (Feuer breitet sich nicht aus und
  Kreaturen zerstören keine Blöcke, der Rest wie im Spiel) und **Vanilla**
  (die Regeln des Spiels selbst). Unter **Eigene** die Vorlagen, die du
  gespeichert hast: Ändere eine Regel, und **Als Vorlage speichern…**
  behält die Regeln unter einem eigenen Namen. **Einstellungen ▸
  Exportieren** listet sie auf, zum Umbenennen oder Entfernen.
- **Kreaturen**: Kreaturen erscheinen, Plünderer-Patrouillen, der Fahrende
  Händler, Phantome, Kreaturen verändern Blöcke (Creeper, Endermen…).
- **Blöcke und Spieler**: Feuer breitet sich aus, **Zufällige Ticks** (die
  Blöcke, die in jedem Chunk-Abschnitt pro Spieltick zufällig aktualisiert
  werden, 3 im Spiel: Pflanzen und Gras wachsen, Laub zerfällt, Eis
  schmilzt; 0 hält all das an), Inventar behalten.
- **Zeit und Wetter**: Tag und Nacht vergehen, die Tageszeit, mit der die
  Welt beginnt (oder bei der sie bleibt: Morgen, Mittag, Sonnenuntergang,
  Nacht), das Wetter wechselt, und das Wetter, mit dem sie beginnt (oder das
  sie behält: klar, Regen, Gewitter).

Die Regeln werden so geschrieben, wie jede Version sie aufbewahrt: als
`GameRules` in `level.dat` bis 1.21.10 (`doMobSpawning`,
`randomTickSpeed`…), unter den neuen Namen ab 1.21.11
(`minecraft:spawn_mobs`, `minecraft:random_tick_speed`, die
Feuerausbreitung als `minecraft:fire_spread_radius_around_player`…) und in
`data/minecraft/game_rules.dat` ab 26.1. Eine Regel, die eine Version nicht
hat (die Patrouillen und der Fahrende Händler vor 1.15.2, Phantome vor
1.15, der Wetterzyklus vor 1.11), ist ausgegraut und wird aus ihrer Welt
weggelassen; geschrieben werden nur die Regeln, die von denen des Spiels
abweichen. Die Karte behält die Regeln, den Spielmodus und die
Schwierigkeit ihres letzten Exports, und der Dialog bietet sie wieder an.

## Erze {#ores}

Der Export schreibt die Chunks der Karte fertig, daher fügt Minecraft ihnen
kein Erz hinzu: Der Export legt seine eigenen, im Fels, wie das Spiel sie
seit 1.18 legt. **Bearbeiten ▸ Erze…** stellt sie ein — für jedes Erz Bänder
von Höhen, in denen seine Adern beginnen: wenige an den Enden eines Bandes,
die meisten über seinem Höhepunkt (ein Trapez: ein Dreieck, wenn der
Höhepunkt eine einzige Höhe ist, eine gleichmäßige Verteilung, wenn er das
ganze Band ist), so viele Adern pro Chunk, so viele Blöcke pro Ader.

![Bearbeiten ▸ Erze…: der Schnitt durch die Karte mit den Kerzen jedes Bandes und das Diagramm](images/ores-dialog.png)

- **Oben**: jedes Erz mit der Menge, die die Karte voraussichtlich davon
  enthält (ein Klick wählt es; ein Trichter markiert eines, das auf einige
  Biome beschränkt ist), und die Karte im Kleinen: Klicke oder ziehe darauf,
  um die Zeile zu wählen, entlang der die Karte geschnitten wird. Das **+**
  am Ende fügt ein herausgenommenes Erz wieder hinzu, oder ein Erz aus einem
  beliebigen Block (siehe unten).
- **Der Schnitt**: die Karte entlang dieser Zeile, ihr Fels, Wasser und
  Himmel, mit den Erzen genau dort, wo der Export sie legen wird, und
  darüber eine **Kerze** für jedes Band — der Docht von der niedrigsten bis
  zur höchsten Höhe, der Körper über dem Höhepunkt, seine Breite die Größe
  einer Ader. Ziehe die Enden des Dochts oder die Kanten des Körpers, um
  diese Höhen zu verschieben, den Körper, um das ganze Band zu verschieben,
  seine Seite, um die Adern größer oder kleiner zu machen; das Mausrad über
  einem Körper stellt die Adern pro Chunk ein. Ziehen an anderer Stelle
  schaut sich entlang des Schnitts um.
- **Das Diagramm**: das erwartete Erz in jeder Höhe der Karte, Erz für Erz,
  in **Blöcke**, auf einer **Log**-Skala oder als **Anteil** am festen Boden
  in dieser Höhe (der Fels der Karte, jede sechzehnte Säule gelesen); beim
  Zeigen die Menge jedes Erzes in dieser Höhe.
- **Darunter**: die Details des gewählten Erzes, seine Farbe an ihrer Seite
  entlang: die Biome, auf die es beschränkt ist (siehe unten), seine Bänder
  in Zahlen (von, am meisten von … bis, bis, Adern pro Chunk, Blöcke pro
  Ader), **Band hinzufügen**, **Gelegt**, um dieses Erz wegzulassen, und
  **Entfernen**. Das gewählte Band ist in der Akzentfarbe umrandet, so wie
  seine Kerze im Schnitt; das Band, über dessen Kerze der Zeiger steht,
  leuchtet auf, und das Zeigen auf die Zeile eines Bandes lässt seine Kerze
  aufleuchten.

**Delete** (Backspace auf einer Mac-Tastatur) nimmt das gewählte Erz heraus,
wie **Entfernen** es tut, und das nächste wird gewählt; **⌘Z** (Ctrl+Z)
legt das Herausgenommene — ein Erz oder ein Band — dorthin zurück, wo es
war, egal was seitdem geändert wurde. Während eine Zahl eingetippt wird,
bearbeiten die Tasten die Zahl. Das **+** fügt ein Erz so wieder hinzu, wie
es beim Herausnehmen war, oder wie die Vorlage für die Höhen der Karte es
vorsieht.

**Erze aus einem beliebigen Block.** **+ ▸ Erz aus einem beliebigen Block…**
fügt ein Erz aus einem Block deiner Wahl hinzu — aus einem Mod
(`create:zinc_ore`, ein Zinn- oder Silbererz) oder aus dem Spiel (ein Block
des Blöcke-Panels oder einer der Karte) —, gelegt wie die des Spiels: in
Adern, in eigenen Bändern, Biomen und Größen, und nur an die Stelle des
Felses. Die Suche durchsucht die Blöcke des Spiels und der Mods und Pakete,
die **Spiel und Mods…** gelesen hat (Erze zuerst; ohne Eingabe nur die
Erze); **In Tiefenschiefer und Tuff** ist der Block, den es dort legt,
gefunden so, wie das Spiel seine eigenen benennt (`deepslate_zinc_ore` für
`zinc_ore`), oder **Derselbe Block**. Es beginnt als ein Band um y 16,
sechs Adern pro Chunk zu je acht Blöcken, einzustellen wie jedes andere. Es
wird mit der Karte gespeichert, in den Mengen, dem Schnitt und dem
Survival-Check mitgezählt (eine eigene Zeile unter den Erzen des Spiels) und
als ID seines Blocks geschrieben: Das Spiel braucht den Mod, damit es
erscheint. Ohne ein solches Erz sind eine Karte und ihr Export dieselben wie
zuvor.

**Biome.** Ein Erz kann **Nur in** einigen Biomen gelegt werden, oder in
jedem Biom **Außer in** einigen, so wie ein Pinsel sich an das hält, was auf
der Karte ist: Setze das Häkchen, dann öffnet **Hinzufügen** die Biome (mit
einer Suche) zum An- und Abhaken; jedes angehakte wird als Chip gezeigt, den
ein Klick entfernt. Nur in ohne angehaktes Biom legt das Erz nirgends. Das
Biom ist das, welches der Export am Block schreibt — das seiner Zelle von
4 × 4 × 4 (vor 1.15 das seiner Säule). Die Adern werden wie zuvor gezogen,
ihre Blöcke nur außerhalb dieser Biome nicht gelegt, sodass die anderen Erze
bleiben, wo sie waren (und den übrigen Fels einnehmen); der Schnitt zeigt
es, und die Mengen und das Diagramm zählen nur den Fels dieser Biome. Ohne
Auswahl ist ein Export derselbe wie zuvor.

**Minecraft 1.18+** (die Voreinstellung für jede Karte, neu oder geöffnet)
folgt den Adern und Höhen des Spiels selbst, die Zahlen so eingestellt, dass
der Anteil jedes Erzes am Fels in jeder Höhe nahe an den Welten liegt, die
das Spiel erzeugt — Kohle über die ganze Höhe, das meiste davon weit oben;
Eisen bei 16 und in Bergen; Kupfer um 48; Gold, Redstone, Lapislazuli und
Diamanten tief unten, Diamanten meist im Tiefenschiefer; Smaragde nur hoch
in Bergen. **Vor 1.18** legt sie wie ältere Versionen, von 0 bis 128. Sie
sind Annäherungen an das Spiel, nicht sein genauer Generator.
**Ergiebigkeit** vervielfacht die Adern jedes Bandes; **Erze legen**
schaltet sie alle ab. **Große Adern** fügt die großen Erzadern hinzu, die
das Spiel seit 1.18 hat: Bänder aus Kupfererz in Granit zwischen y 0 und 50,
aus Eisenerz in Tuff zwischen y −60 und −8, ab und zu mit einem Rohmetallblock;
neue Karten haben sie, Karten, die vor ihnen angelegt wurden, behalten ihre
Erze, wie sie waren, bis sie eingeschaltet werden.

Erze nehmen nur die Stelle von natürlichem Fels ein — Stein, Granit, Diorit
und Andesit; Tiefenschiefer und Tuff bekommen die Tiefenschiefer-Erze — und
nie die eines Blocks im Freien (eines ohne festen Boden direkt darüber):
keine an der Oberfläche, auch wenn Klippen und Höhlen einige zeigen, wie im
Spiel. Eine Ader beginnt in einem Chunk und kann in den nächsten reichen;
die erste Ader, die einen Block erreicht, behält ihn. Die Adern ergeben sich
aus dem Startwert, dem Chunk und dem Band: Der Export, der Schnitt und der
Survival-Check stimmen Block für Block überein. Versionen vor 1.17 bekommen
für die Tiefenschiefer-Erze einfache Erze (und Eisen statt Kupfer). Die
Einstellungen werden mit der Karte gespeichert; der Reiter Welt des Exports
kann die Erze bei einem Export weglassen, und das kann auch
`massif-cli export --no-ores`.

## Survival-Check {#survival-check}

**Bearbeiten ▸ Karte analysieren…** prüft die ganze Karte für ein
Überlebensspiel. Jeder Block wird so gezählt, wie der Export ihn schreibt —
die Schichten des Geländes jeder Säule, der Stein und Tiefenschiefer
darunter, der Grundgesteinboden, das Wasser, das Wasser und die Lava der
Höhlen (die Lava einer Höhlen-Ebene zählt als Lava für ein Netherportal),
die Pflanzen der Bedeckungen, die Blöcke der Objekte —, und das Land wird
vermessen: die Höhe, auf der Spieler stehen, die Stufe von jeder Säule zu
ihren Nachbarn, das Wasser darüber, ihr Biom, das Land um den Spawnpunkt.
Auf einer WorldPainter-Karte mit 5.888 Blöcken Seitenlänge (4,3 Milliarden
Blöcke) dauert das im Hintergrund ein paar Sekunden. Die Erze werden dort
gezählt, wo der Export sie legt, Block für Block.

![Bearbeiten ▸ Karte analysieren…: die Befunde des Survival-Checks](images/survival-check.png)

Was er findet, kommt in drei Tönen, so wie ein Survival-Spieler es lesen
würde:

- **Rot, bricht Survival**: herumliegende Reichtümer (Diamant-, Smaragd-
  oder Netheritblöcke, Erze an der Oberfläche oder ein Erz, das weit
  häufiger ist, als Minecraft es unter Tage erzeugt), Grundgestein über den
  untersten fünf Schichten oder an der Oberfläche, Blöcke, die kein Spieler
  abbauen kann (Barrieren, Befehlsblöcke), Löcher in die Leere, gar kein
  Holz, kein Stein für Werkzeuge, ein Spawnpunkt in Lava oder über der
  Leere.
- **Gelb, fehlt**: Erze — der Export schreibt die Chunks der Karte fertig,
  daher fügt Minecraft ihnen kein Erz, keinen Baum, kein Dorf und keine
  Festung hinzu; die Erze sind die, die der Export legt (siehe
  [Erze](#ores)), und die Karte führt dorthin —, Lava für ein Netherportal,
  Wasser, Gras (Tiere erscheinen nur darauf), Bäume nahe dem Spawn, Laub,
  um Holz nachwachsen zu lassen, ein Spawnpunkt im Wasser oder außerhalb der
  Karte, von der Obergrenze der Welt flach abgeschnittene Gipfel, viele
  Abstürze von 23 Blöcken oder mehr (ein Fall, der bei voller Gesundheit
  tötet).
- **Was hält**: die Bäume, die Erze zum Abbauen, das Wasser, das Gras, der
  Boden, der Spawnpunkt und seine Umgebung.

Darüber der Weg durch ein Spiel: Holz, Stein, Eisen, Diamanten, der Nether
(zehn Obsidian, aus Lava mit einem Eimer Wasser gegossen oder mit einer
Diamantspitzhacke abgebaut). Darunter fasst **So behebst du es** zusammen,
was bei jedem Punkt zu tun ist. **Relief** zeichnet die Höhen, auf denen
Spieler auf trockenem Land stehen, das Meer markiert (die Säulen unter
Wasser werden weggelassen, ihr Anteil unter dem Diagramm genannt, damit das
Meer das Land nicht abflacht), und die Stufen zwischen den Säulen: keine,
ein Block (gegangen), zwei oder drei (geklettert), 4 bis 22 (ein Fall, der
wehtut), 23 und mehr (ein Fall, der tötet); das Wasser und die Form des
Landes (Überhänge, Luft unter der Oberfläche, Säulen an der Obergrenze der
Welt oder offen zur Leere). **Blöcke** listet die Erze (Blöcke,
Speicherblöcke, im Freien, pro Chunk), die Blöcke an der Oberfläche und im
Boden, die Pflanzen und die Objekte; **Biome** die Biome, wie der Export sie
setzt. Die Karte daneben fasst es zusammen: Erze, Bäume, Wasser, Lava, Gras,
Spawn; die Chunks, Höhen und der begehbare Anteil der Karte; ihre
Oberfläche.

**Auf der Karte zeigen** gleitet die Karte zur Stelle eines Befunds (der
nächsten zum Spawn) und weist darauf hin. **Bericht kopieren** kopiert den
ganzen Check als Markdown, um ihn dort einzufügen, wo über die Karte
gesprochen wird; das Menü **…** speichert ihn in eine Datei. Geschlossen und
auf derselben Karte wieder geöffnet, ist der Check sofort wieder da. Von der
Kommandozeile gibt `massif-cli analyse <map.massif>` denselben Bericht aus.

## Rendern {#render}

[![Kommentiertes Rendering eines Dorfs mit Kamerasteuerung, Einstellungen für Sonne und Himmel und einer Animations-Zeitleiste.](assets/workspaces/render.webp)](assets/workspaces/render.webp)

Rahme das Dorf mit der Kamera ein, stelle das Licht unter Sonne und Himmel ein und richte dann mit der Zeitleiste eine Kamerafahrt ein. [In voller Größe ansehen](assets/workspaces/render.webp).

Die Seite **Rendern** (Beta, oben links nach Gelände und Welt) zeichnet
die geöffnete Karte per Pathtracing auf der Grafikkarte: Das Licht der Sonne
und des Himmels wird vom Land zurückgeworfen, Schatten sind weich, Wasser
spiegelt den Himmel und lässt im flachen Wasser den Meeresboden durchscheinen,
und leuchtende Blöcke (Leuchtstein, Laternen, Fackeln, Lava…) erhellen ihre
Umgebung. Die Karte wird so gebaut, wie das Spiel sie aus einem Export
bekäme (ihre Ebenen, Bedeckungen, Bäume und Objekte, Erze und Wasser), mit
den Texturen und Modellen des Spiels, das der Ansicht Nächste zuerst: Das
Bild füllt sich von der Mitte nach außen. Solange die Ansicht stillsteht,
kommt pro Bild ein Sample pro Pixel hinzu, und sie wird sauber; bewegt sie
sich, zeichnet sie ein Viertel der Pixel und beginnt von vorn.

Ihre Panels sind Editoren wie alle anderen, im Abschnitt **Rendern** der
Auswahl eines Bereichs: **Render-Ansicht**, **Sonne und Himmel**,
**Kamera**, **Render-Ausgabe** und **Zeitleiste**. **Standbild** zeigt die
Ansicht mit dem Himmel, der Kamera und der Ausgabe daneben; **Animation**
die Ansicht über der Zeitleiste. Bereiche lassen sich teilen, tauschen,
schweben lassen und wechseln wie auf den anderen Seiten. Nur ein Bereich
zeichnet die Ansicht zur selben Zeit; ein zweiter sagt, wo sie ist.

- Die Seite Rendern lädt die Karte rund um die Kamera, so weit wie die
  Sichtweite der Ansichten (Einstellungen): Eine Karte innerhalb davon wird
  einmal ganz geladen und bleibt, wie auch immer sich die Kamera dreht; auf
  einer größeren Karte wird, wenn die Kamera weit wandert, der Teil um sie
  herum im Hintergrund gebaut, während das bereits vorhandene Land sichtbar
  bleibt, und nimmt seinen Platz ein, sobald er vollständig ist.
- **Ziehen** greift das Land: Die Kamera bewegt sich waagerecht darüber,
  und der Punkt unter dem Zeiger, an dem das Ziehen begann, bleibt unter
  ihm, wie bei einer gezogenen Karte. Die **mittlere Taste** oder **Alt**
  mit der linken dreht sich um diesen Punkt, wie in Blender;
  **Shift-Ziehen** verschiebt quer zur Ansicht, wobei der gehaltene Punkt
  dem Zeiger folgt; das **Mausrad** (oder ein Zusammenziehen mit zwei
  Fingern) nähert sich dem Punkt unter dem Zeiger, bei jedem Schritt um
  einen Teil des Weges, sodass zwei Blöcke über dem Gras und zwei Kilometer
  über der Karte beide gut zu handhaben sind. **Doppelklick** (oder **.**)
  geht nah an den Punkt dort heran; auf dem Himmel an die ganze Karte.
  **Numpad 1, 3, 7** schauen von vorn, von rechts, von oben (mit **Ctrl**
  von der anderen Seite); **Shift-Klick** stellt das Objektiv dort scharf.
  Das Ziehen mit links bewegt die Kamera, was auch sonst eingeschaltet ist:
  beim Gehen, mit entsperrter Kamera, nach einem Doppelklick oder beim
  Umsehen. Die Kamera von Hand zu bewegen hält einen laufenden Kamerapfad
  an.
- Die Schaltfläche **Karte** oben rechts in der Ansicht zeigt eine
  Minikarte der ganzen Karte (wird gemerkt): die Kamera darauf mit dem, was
  sie sieht, und den Pfad der Zeitleiste. Ein Klick darauf setzt die Kamera
  über diesen Ort, ihre Höhe und Richtung beibehalten; Ziehen verschiebt
  sie. Sie wird nicht gezeichnet, während ein Bild oder eine Animation
  gesichert wird.
- Gehen wie mit Blenders Walk-Navigation: Halte die **rechte Taste**, um
  dich von dort umzusehen, wo die Kamera steht, **W A S D** (nach ihrer
  Lage: Z Q S D auf einer AZERTY-Tastatur), um dich dorthin zu bewegen,
  wohin du schaust, **E** oder **Space** nach oben und **Q** oder **C**
  nach unten, wie beim Fliegen im Spiel, mit einer Geschwindigkeit nach dem
  Abstand zu dem, was vor dir liegt, **Shift** viermal schneller, **Alt**
  viermal langsamer, das **Mausrad** bei gehaltener rechter Taste, um sie
  einzustellen. Solange eine Zeitleiste gezeigt wird, spielt **Space**
  stattdessen ab und pausiert; ein Feld, in das getippt wird, behält seine
  Tasten.
  Die Ansicht bleibt, während sie sich bewegt, bei halber Auflösung
  entrauscht.
- **Kamera** ▸ **Position**: die **Location** des Auges auf ein Zehntel
  Block genau, ihr **Drehen** und ihre **Neigung**. **Kamera an Ansicht
  binden** (anfangs an): Ausgeschaltet bewegt sich die Ansicht allein, und
  Standbilder, Schlüsselbilder und das Video halten sich an die Kamera;
  **Kamera an Ansicht ausrichten** (Ctrl+Alt+Numpad 0) setzt sie dorthin, wo
  die Ansicht ist, **Durch die Kamera sehen** (Numpad 0) die Ansicht dorthin,
  wo sie ist.
- **Sonne und Himmel**: ein **Look** als Ausgangspunkt (Clear noon, Fair
  weather, Golden hour, Blaue Stunde, Foggy morning, Nacht, Talnebel: ein
  dünner, heller Nebel in den Niederungen bei Sonnenaufgang, die Luft
  darüber klar; der Nebel und der Dunst liegen auf dem Grund der Täler der
  Karte, aus der Szene gemessen, wie hoch die Karte auch ist), dann setzen
  die **Uhrzeit**, der **Day** des Jahres und die **Breite** die Sonne;
  **North** dreht die Karte unter ihr. **Sonne** und **Himmel** stellen ihr
  Licht ein. Nachts ein Mond.
- Ein **Look** stellt alles am Himmel ein, was ihm gehört: die Stunde, die
  Stärke von Sonne und Himmel, die Luft, den Dunst, den Nebel, die Wolken
  und die Belichtung (die Blaue Stunde und die Nacht für ihr schwaches Licht
  belichtet, wie es eine Kamera täte); das Objektiv, die Lichtsprünge und
  das Gras bleiben, wie sie waren. Ändert man danach eine seiner
  Einstellungen, wird der Look zu **Eigene**. Hat der Kamerapfad
  Schlüsselbilder, verschiebt ein Look oder eine von Hand bewegte
  **Uhrzeit** deren Stunden um ebenso viel, damit der Pfad nicht die alte
  Stunde zurückbringt.
- Während sich die Ansicht bewegt, wird sie in halber Auflösung gezeichnet
  und in jedem Bild entrauscht; auf einem Retina-Bildschirm zeichnet die
  Ansicht ein Pixel pro Punkt, wie Blenders automatische Pixelgröße, ein
  Viertel der Strahlen; an die Grafikkarte geht jeweils ein Sample, und
  keines, während Massif im Hintergrund ist, damit der Rest der App flüssig
  bleibt.
- **Atmosphere**: das Blau der **Air**, **Dunst**, ein **Nebel** (eingestellt
  über seine **Sichtweite**, wie weit man hindurchsieht, 40 bis 4000 Blöcke),
  der zuerst die Niederungen füllt (seine **Höhe** und wie schnell er darüber
  **ausblendet**), **Shafts of light** durch ihn hindurch und ein **Sea
  around the map** bis zum Horizont.
- **Wolken**: ihre **Bedeckung** (0: keine), **Höhe**, **Dicke**,
  **Dichte**, **Größe** und wie weit der **Wind** sie bewegt hat; sie
  beschatten das Land.
- **Kamera** ▸ **Linse**: der **Winkel** des Blickfelds, die **Aperture**
  (0: alles scharf) und die **Focus**-Entfernung, für eine Schärfentiefe.
  **Position**: der Punkt, auf den sie **schaut**, ihr **Drehen**, ihre
  **Neigung** und ihr **Abstand**, und **Ganze Karte einrahmen**.
- **Image**: wie stark die leuchtenden Blöcke **glühen**, die
  **Bounces** des Lichts, **Indirektes begrenzen** (das meiste Licht, das
  ein Lichtsprung bringt, anfangs 10: seltene helle Pfade werden gekappt,
  sodass sich das Bild schneller und mit weniger hellen Flecken beruhigt,
  für etwas weniger Licht; 0 für keine Grenze) und **Entrauschen**.
- **Farbmanagement**, wie in Blender: das **Anzeigegerät** (sRGB), die
  **Ansichtstransformation** (Standard, Khronos PBR Neutral, anfangs
  **AgX**, Filmic, Filmic Log, False Color, Raw), ihr **Look** (AgX: None,
  Punchy, Greyscale und sieben Kontraste von Very High bis Very Low; Filmic:
  seine Kontraste), die **Belichtung** in Blendenstufen und das **Gamma**
  der Anzeige. AgX und Filmic führen jede Farbe entlang einer S-Kurve über
  16,5 Blendenstufen Licht, sodass Schatten weich bleiben und helle Farben
  ins Weiß laufen, statt zu einem Farbton auszubrennen; Khronos PBR Neutral
  lässt Farben, wie sie sind, und komprimiert nur die hellsten; False Color
  zeigt die Belichtung in Bändern (Grau ist Mittelgrau, Grün eine
  Blendenstufe darunter, Gelb zwei darüber, Rot das Hellste). Geschrieben
  nach den öffentlichen Beschreibungen der Transformationen.
- **Entrauschen** (anfangs an) glättet das Rauschen der ersten Samples weg,
  während sie sich summieren, wie es das Viewport-Entrauschen von Cycles
  tut: ein kantenerhaltender Filter, gelenkt von dem, worauf die Strahlen
  jedes Pixels zuerst treffen (seine Farbe, wohin es zeigt, wie weit
  entfernt es ist), der die Texturen und die Kanten der Blöcke scharf hält.
  Die Samples selbst bleiben, wie sie sind: Der Filter zeichnet nur das
  angezeigte Bild aus ihnen, und je mehr Samples, desto weniger glättet er,
  bis er sie ab etwa 128 Samples pro Pixel in Ruhe lässt.
  Intels **Open Image Denoise** (der Entrauscher, den Blenders Cycles nutzt,
  Version 2.5.1, Apache-2.0, seine Lizenz und die Hinweise zu Dritten im
  Ordner der App) liegt den Builds von Massif bei (auf einem Mac nur für
  Apple Silicon: Macs mit Intel-Chip behalten den Filter oben oder nutzen
  Blenders Kopie davon, wenn Blender installiert ist); er
  übernimmt, während sich die Samples beruhigen: nach 1, 4, 16, 64, 256 und
  1024 Samples und beim letzten, ohne die Ansicht aufzuhalten, und er
  entrauscht das gesicherte Bild. Gemessen auf einer hügeligen Karte am
  späten Tag, verglichen mit 1024 Samples: 1 Sample durch ihn ist näher am
  Endergebnis als 4 rohe (ein Fehler von 0,026 gegenüber 0,043); er braucht
  etwa 0,2 s bei 1920 × 1080.
- Das Bild wird geglättet, wie Cycles ein Pixel filtert, die Texturen werden
  gemittelt, wo sie kleiner als ein Pixel sind (aus der Nähe bleiben die
  scharfen Pixel des Spiels), und Laub und Glas in der Ferne summieren sich
  zu dem Anteil, der von ihnen fest ist, sodass aus der Ferne gesehene
  Wälder sich glatt beruhigen, statt in einem Pixelmuster zu flimmern.
- **Gras** (als Erstes in der Render-Ausgabe): als **Blöcke** wie im Spiel
  oder als **Halme**: über jedem Grasblock (nicht verschneit), an der Stelle
  des Kurzen Grases und der Farne, eine Wiese aus dünnen Halmen, die beim
  Zeichnen des Bildes entsteht. Das Feld ist gekämmt, wie vom Wind, in die
  Richtung, die ein großflächiges Rauschen des Ortes angibt, und wächst
  stellenweise höher oder niedriger; das Hohe Gras und die Großen Farne
  werden zu höheren Halmen. Jeder Halm biegt sich entlang einer Kurve zu
  einer feinen Spitze, quer gerundet, an seinem Fuß dunkler und kühler und
  zur Spitze hin heller und gelblicher, jeder ein wenig in seinem eigenen
  Ton, ein paar trockene darunter; die Sonne scheint von hinten durch sie
  hindurch, und der Boden zwischen ihnen nimmt den Ton des Grases an, nicht
  seine Pixel. Die Blumen bleiben, wie sie sind. **Dichte**: Halme pro Block
  (anfangs 45); **Höhe** (anfangs 0,8 Block). In der Ferne bedecken
  weniger und breitere Halme ebenso viel. Halme kosten Zeit: Ein Sample auf
  Höhe des Grases dauerte auf diesem Mac etwa viermal so lange wie mit dem
  Gras des Spiels. Der Wechsel zwischen Blöcke und Halme baut die Szene neu.
- **Image to save**: eine **Größe** (die der Ansicht, HD, 4K oder 8K), die
  **Samples a pixel** (mehr: sauberer und langsamer) und **Entrauschen**
  (für ein Bild mit wenigen Samples: ab etwa 128 ändert es nichts), dann
  fragt **Bild sichern…**, wohin, und zeichnet das Bild ein Zeilenband nach
  dem anderen, wobei die Ansicht es zeigt, während es entsteht, mit seinem
  Fortschritt und **Abbrechen**; es wird als PNG geschrieben, oder als
  **OpenEXR**, wenn dieses Format im Dialog gewählt ist: das Licht, wie es
  verfolgt wurde, linear und vor Ansicht, Look und Belichtung des
  Farbmanagements, in Half-Floats (`R`, `G`, `B`, `A`), über 1, wo es heller
  als Weiß ist, mit den Hilfsbildern des Entrauschers als Ebenen derselben
  Datei: `Depth.Z` (Blöcke von der Kamera, 32 Bit), `Normal.X/Y/Z` und
  `Albedo.R/G/B`. Es wird von Open Image Denoise entrauscht, wenn
  **Entrauschen** an ist und er vorhanden ist. Eine Größe, die größer ist,
  als die Grafikkarte zeichnen kann, wird abgelehnt.
- **Szene**: gebaute Kacheln, Chunks, die Zeit, die sie gebraucht haben,
  der Grafikspeicher und die Samples pro Sekunde.

- **Zeitleiste**: Schlüsselbilder der Kamera (wo sie steht, wohin sie
  schaut, ihr Winkel) und der Stunde, über die Zeit. Setze den Abspielkopf
  irgendwohin (Klick oder Ziehen entlang der Spur), platziere die Kamera,
  dann **Schlüsselbild hinzufügen** (auf einem Schlüsselbild:
  **Schlüsselbild aktualisieren**); **Entfernen** nimmt das gewählte weg.
  Ziehe ein Schlüsselbild, um es zeitlich zu verschieben. Zwischen
  Schlüsselbildern folgt die Kamera einem weichen Pfad durch sie hindurch,
  der Winkel und die Stunde gehen sanft von einem zum nächsten über
  (Mitternacht auf dem kurzen Weg überquert). Den Abspielkopf zu bewegen
  setzt die Ansicht dorthin; **Abspielen** lässt ihn laufen (nicht bei
  reduzierter Bewegung: dann stattdessen scrubben); die Schaltflächen
  daneben springen zum Anfang, zum vorigen oder nächsten Schlüsselbild, zum
  Ende. **Länge** und **Bilder pro Sekunde** sagen, wie die Animation
  gezeichnet wird. Die Schlüsselbilder werden mit der Karte gespeichert.
- Einstellungen werden wie in Blender mit Schlüsseln versehen: eine kleine
  Raute neben der Sonne, dem Himmel, der Luft, dem Dunst, dem Nebel, den
  Wolken (Bedeckung, Höhe, Dichte, Größe, Wind), der Stunde, der Belichtung,
  der Blende und dem Fokus des Objektivs; ein Klick darauf oder **I** mit dem
  Zeiger über der Einstellung hält ihren Wert am Abspielkopf fest (die Raute
  füllt sich), ein Klick auf eine gefüllte oder **Alt+I** nimmt den Schlüssel
  weg; eine umrissene Raute sagt, dass die Einstellung animiert ist.
  Zwischen ihren Schlüsseln geht eine Einstellung sanft von einem Wert zum
  nächsten über, vor dem ersten und nach dem letzten hält sie ihn; den
  Abspielkopf zu bewegen setzt die Werte dort, und das Video zeichnet sie.
  Ihre Schlüssel erscheinen auf der Zeitleiste als kleine Rauten unter denen
  der Kamera.
- Die Render-Panels sind in Blenders Abschnitte gegliedert, jeder mit einem
  Klick auf seinen Titel einklappbar: **Sampling** (die **Samples der
  Ansicht**, bei denen die Ansicht anhält, **Entrauschen**, **Indirektes
  begrenzen**), **Lichtpfade** (Lichtsprünge, Glühen),
  **Farbmanagement**, **Gras**, **Ausgabe: Bild** und **Ausgabe:
  Animation**.
- Die Zeitleiste reagiert auf Blenders Tasten (nicht, während in ein Feld
  getippt wird): **Space** spielt ab und pausiert, **I** (oder **K**) setzt
  ein Schlüsselbild am Abspielkopf, **Alt+I** entfernt das dortige, **←**
  und **→** gehen ein Bild zurück oder vor, **↓** und **↑** zum vorigen oder
  nächsten Schlüsselbild, **Shift+←** und **Shift+→** zum Anfang oder Ende,
  **Home** rahmt die ganze Karte ein.
- **Animation to save** (Render-Ausgabe): **Animation rendern…** zeichnet
  den Kamerapfad der Zeitleiste Bild für Bild, jedes Bild ein Standbild in
  der für Bilder eingestellten **Größe** und mit so vielen **Samples je
  Bild**, entrauscht wie die Standbilder, und sichert es als **MP4-Video**
  (H.264, über den eigenen Encoder von macOS; unter Windows und Linux
  vorerst nur PNG-Bilder) oder als **PNG-Bilder** in einem Ordner deiner
  Wahl (`name_00001.png` und folgende). Der Fortschritt zeigt die fertigen
  Bilder und die verbleibende Zeit; **Abbrechen** hält an, die bis dahin
  gezeichneten Bilder bleiben erhalten: ein MP4, das mit ihnen abgeschlossen
  wird, und PNG-Bilder, die erneut in denselben Ordner angefordert werden,
  setzen beim ersten fehlenden fort.

Eine Karte, die größer ist als die Puffer der Grafikkarte, wird nur
teilweise gezeichnet, und das wird gesagt. Mit reduzierter Bewegung
(Einstellungen ▸ Bedienungshilfen) hält die Ansicht bei 64 Samples pro
Pixel an.

![Der Arbeitsbereich Standbild der Seite Rendern: die Render-Ansicht mit Sonne und Himmel, Kamera und Render-Ausgabe](images/render-still.png)

## Sicherungspunkte {#save-points}

Ein Sicherungspunkt behält die Karte, wie sie jetzt ist, unter einem Namen —
„vor den Flüssen“, „Version 2“ —, um später zu ihr zurückzukehren, sie zu
öffnen oder die Karte mit ihr zu vergleichen. **Datei ▸ Sicherungspunkt…**
oder **Sicherungspunkt…** oben im Panel **Versionen** (unter Welt in der
Editorliste eines Bereichs) fragt nach seinem Namen.

![Das Panel Versionen mit drei Sicherungspunkten](images/versions-panel.png)

Das Panel Versionen listet die Punkte der Karte auf, den neuesten zuerst,
jeden mit einem kleinen Bild von oben, seinem Namen und dem Zeitpunkt, zu
dem er angelegt wurde:

- **Wiederherstellen** setzt die Karte auf den damaligen Stand zurück: ihr
  Land, ihre Ebenen, modellierten Chunks, Auswahl, Blöcke und Einstellungen
  (sie behält ihren Namen und ihre Punkte). Es ist ein Schritt zum
  Rückgängigmachen: ⌘Z bringt die Karte zurück, wie sie vorher war.
- **Vergleichen** zeichnet über die 2D-Karte, wo sich die Karte und der
  Punkt unterscheiden: in der Akzentfarbe, wo das Land höher oder tiefer
  ist, umso kräftiger, je mehr Blöcke; in Grau, wo nur die Bemalung
  abweicht (Gelände, Biom, Bodenbedeckung, Objekte oder Wasser). Unter dem
  Punkt zählt das Panel die Säulen, die höher, tiefer und anders bemalt
  sind, und wie weit das Land höchstens gestiegen und gesunken ist. Der
  Vergleich folgt der Karte, während du sie änderst. **Vergleich beenden**
  nimmt ihn weg.
- Im Menü **…** eines Punkts öffnet **Als Kopie öffnen** den Punkt als eigene
  Karte, nie gesichert, zum Ändern und Sichern unter einem anderen Namen;
  **Schreibgeschützt öffnen** öffnet ihn zum Ansehen: Jede Änderung wird
  sofort zurückgenommen, und **Sichern unter…** macht ihn zu einer eigenen
  Karte. Beide schließen die gerade geöffnete Karte und fragen vorher, wenn
  sie Änderungen zu sichern hat. **Umbenennen…** und **Löschen…** tun, was
  sie sagen.

Sicherungspunkte werden in der `.massif`-Datei der Karte aufbewahrt, sodass
sie mitgehen, wenn die Datei kopiert, verschickt oder gesichert wird, und
auch das automatische Sichern behält sie. Sie brauchen wenig Platz: Ein
Punkt teilt jede Kachel, die er mit der Karte und den anderen Punkten
gemeinsam hat, und kostet daher nur die seit seinem Anlegen geänderten
Kacheln (je 128 × 128 Blöcke, komprimiert): Auf einer Karte mit 8.192
Blöcken Seitenlänge (einer Datei von 50 MB) kamen dreißig Punkte mit einer
Änderung von ein paar hundert Blöcken zwischen jedem auf 4 MB, und das
Sichern dauerte so lange wie ohne sie. Einen Punkt anzulegen, umzubenennen
oder zu löschen ist eine zu sichernde Änderung; das Löschen eines Punkts
nimmt seine Kacheln beim nächsten Sichern aus der Datei. Versionen von
Massif vor 0.6 öffnen eine Datei mit Sicherungspunkten nur als die Karte
selbst, und wer sie daraus sichert, verliert die Punkte. Sicherungspunkte
werden nicht exportiert.

Sicherungspunkte sind auch die **Versionen** der Karte: Jeder weiß, aus
welchem er entstanden ist und wer ihn angelegt hat, sodass Kopien der Karte,
die an andere Leute gingen, wieder zusammengeführt werden können. Um mit
anderen an einer Karte zu arbeiten oder eine in einem anderen Werkzeug
bearbeitete Zone zurückzuholen, siehe
[Gemeinsam an einer Karte arbeiten](versioning.md) (Beta).

## Automatisches Sichern {#autosave}

Solange die Karte ungesicherte Änderungen hat, behält Massif eine Kopie
davon: sobald sie so lange Änderungen hatte, wie unter **Einstellungen ▸
Autom. Sichern** eingestellt (standardmäßig 5 Minuten), und dann wieder nach
jeder ebenso langen Zeit. Die Kopie kommt in einen eigenen Ordner von
Massif, nie über deine Datei: `Autosave`, neben `startup.log`
(`~/Library/Logs/Massif/Autosave` auf einem Mac, `%LOCALAPPDATA%\Massif\Autosave`
unter Windows, `~/.local/state/massif/Autosave` unter Linux). Sie wird
zwischen zwei Strichen genommen und im Hintergrund geschrieben, auf Threads,
die dem Rest von Massif den Vortritt lassen: Auf einer Karte von 44.544 ×
33.536 Blöcken (91.176 Kacheln, eine Datei von 1 GB) hält der Editor für 3
bis 8 Millisekunden an, um sie zu nehmen, und die Bilder behalten ihr Tempo,
während sie geschrieben wird (5 bis 12 Sekunden).

![Das Fenster Ungesicherte Änderungen wiederherstellen? nach einem erzwungenen Beenden](images/restore-unsaved.png)

Sollte Massif sich ohne Sichern schließen — ein Absturz, ein erzwungenes
Beenden, ein Stromausfall —, zeigt es beim nächsten Start **Ungesicherte
Änderungen wiederherstellen?**: jede so zurückgelassene Karte mit Namen, dem
Zeitpunkt ihrer Kopie, ihrer Datei und ihrer Größe. **Wiederherstellen**
öffnet die Kopie als diese Karte, mit zu sichernden Änderungen (⌘S sichert
sie in ihre eigene Datei; eine nie gesicherte Karte fragt, wohin);
**Verwerfen** löscht die Kopie; **Später** behält sie, um sie beim nächsten
Start wieder anzubieten.

Stößt Massif bei der Arbeit auf einen Fehler, sichert es die Karte auf der
Stelle: Es schreibt sofort eine Kopie, egal welche Zeit eingestellt ist, und
meldet **Massif ist auf einen Fehler gestoßen**, mit dem Fehler. **Sichern
unter…** sichert die Karte unter einem eigenen Namen; **Weiterarbeiten**
kehrt zur Arbeit zurück; **Beenden** schließt Massif und behält die Kopie,
die beim nächsten Start wieder angeboten wird wie nach einem Absturz. Ein
Fehler in einer Hintergrundaufgabe (Öffnen, Sichern, Exportieren, Höhlen
graben…) hält nur diese Aufgabe an, die Karte bleibt, wie sie war.

Sichern schadet nie der bereits vorhandenen Datei: Massif schreibt in eine
neue Datei daneben und setzt sie erst an ihren Platz, wenn sie vollständig
und auf der Festplatte ist. Eine volle Festplatte, ein nicht beschreibbarer
Ordner oder eine Datei, die von OneDrive, einem Virenscanner oder einem
Backup-Programm festgehalten wird, lässt die alte Datei, wie sie war, und
die Meldung sagt, was davon es war und was zu tun ist. Exporte, Pakete,
Höhenkarten, Bilder und die eigenen Einstellungen von Massif werden auf
dieselbe Weise geschrieben.

Das Sichern der Karte entfernt ihre Kopie, und ebenso das Schließen: Beenden
oder eine andere Karte öffnen oder anlegen, ob ihre Änderungen gesichert
oder verworfen wurden. Höchstens 5 Kopien werden behalten, zusammen
höchstens 4 GB, die älteste wird zuerst entfernt; eine Kopie, die ein in
einem anderen Fenster laufendes Massif behält, wird nie entfernt.

## Zusammenarbeiten {#working-together}

Mehrere Leute können an einer Karte arbeiten, und ein Teil einer Karte kann durch ein anderes Werkzeug gehen und zurückkommen:

- **Sicherungspunkte sind Versionen.** Jeder Sicherungspunkt weiß, aus welchem er entstanden ist und wer ihn angelegt hat (siehe [Sicherungspunkte](#save-points)); das Panel **Versionen** zeichnet sie als Zeitleiste, mit der Linie der Karte und einer Spur für jeden Zweig.
- **Eine Region für jemand anderen**: **Datei ▸ Region exportieren…** schreibt einen Teil der Karte als Höhenkarte und Masken (oder als eigene Karte), um ihn in einem anderen Werkzeug oder von jemand anderem bearbeiten zu lassen; **Datei ▸ Massif-Karte zusammenführen…** holt die auf einer Kopie oder einer Region dieser Karte geleistete Arbeit zurück, auf der Karte geprüft, bevor sich etwas ändert.
- **Beiträge**: Ein Mitwirkender arbeitet an einer Kopie und schickt seine Änderungen als kleine `.massifpatch`-Datei zurück; die Besitzerin oder der Besitzer sieht auf der Karte, was jeder Beitrag ändert, nimmt ihn Bereich für Bereich an oder lehnt ihn ab, klärt die Stellen, an denen beide dasselbe Land geändert haben, und wendet ihn als einen rückgängig zu machenden Schritt und eine neue Version an.
- **Eine Zone durch ein anderes Werkzeug**: Region exportieren mit **Bei der Rückkehr prüfen** schreibt eine `zone.json` neben die Bilder; bearbeitest du sie in World Machine oder Gaea und importierst sie zurück (**Beitrag importieren…** im Panel Versionen), werden sie als Beitrag geprüft.
- **Ein geteilter Ordner** (Dropbox, ein Netzlaufwerk) kann die Versionen für alle bereithalten.

All das steht in [Gemeinsam an einer Karte arbeiten](versioning.md) (Beta).

![Die Prüfung eines Beitrags: sein geänderter Bereich und der Konflikt auf der Karte, das Panel Versionen daneben](images/review.png)

## Skripte {#scripting}

**Datei ▸ Skript ausführen…** führt ein Skript auf der geöffneten Karte aus, und `massif-cli script` führt eines von der Kommandozeile aus. Massif führt drei Arten von Text aus:

- **JavaScript-Skripte von WorldPainter** (`.js`), so wie sie sind: die `wp`-API, ihre Argumente und Parameter, der Deskriptor des Skripts. Für WorldPainter geschriebene Skripte laufen unverändert, in einer modernen JavaScript-Engine; alles, was Massif noch nicht kann, hält das Skript mit Angabe seiner Zeile an, nie stillschweigend.
- **Massifs eigene API, in Lua** (`.lua`): liest und schreibt Rechtecke von Säulen auf einmal (Höhen, Wasser, Gelände, Biome, Ebenen, Anmerkungen, Baumgrößen, die Auswahl), malt Masken aus Bildern, führt die Durchgänge für die ganze Karte aus, öffnet, erstellt, sichert und exportiert Karten.
- **MassifScript** (`.mscript`), etwas anderes: der Node-Graph des Geländegenerators als Text geschrieben, im Bereich **Skript** des Graphen. Mit **Für KI kopieren** gibt es jedem KI-Chat, was er braucht, um einen Graphen für dich zu schreiben.

Der Dialog von Skript ausführen… zeigt die Parameter des Skripts (aus seinem Deskriptor), führt es mit einem Fortschrittsbalken und **Stopp** aus und zeigt, was es ausgibt. Ein Skript liest und schreibt nur Dateien in seinem eigenen Ordner und die, die du ihm gibst, und hat kein Netzwerk. Jeder Lauf ist ein Schritt zum Rückgängigmachen.

- [Skripte](scripting.md): der Dialog, die Skripte von WorldPainter und jede Funktion der Lua-API, mit Beispielen.
- [MassifScript](massifscript.md): die Sprache, der Editor, Für KI kopieren und [die Referenz jedes Nodes](massifscript-reference.md).
- Ein **MCP-Server** für MassifScript, damit ein KI-Assistent Graphen direkt in Massif bauen und ändern könnte, ist geplant, aber nicht ausgeliefert: Heute ist der Weg, Für KI kopieren zu nutzen und die Antwort zurück einzufügen.

![Datei ▸ Skript ausführen…: der Parameter eines Lua-Skripts und seine Ausgabe nach einem Lauf](images/run-script.png)

## Kommandozeile {#command-line}

`massif-cli`, das in den Release-Archiven neben der App liegt, tut von einem Terminal aus, was die App tut, für Stapelverarbeitung, Server und Skripte. Rufe es ohne Argumente auf, um die vollständige Liste zu sehen.

| Befehl | Was er tut |
|---|---|
| `massif-cli new <out.massif> [--size WxD] [--landform NAME] [--seed N] [--name TEXT] [--limits MIN..MAX] [--relief BLOCKS]` | Eine neue Karte (Größe in Kacheln von 128 Blöcken, standardmäßig 8x8; Landform flat, plains, hills, mountains oder islands). |
| `massif-cli info <world.massif>` | Was die Karte enthält. |
| `massif-cli verify <world.massif>` | Prüft die Datei. |
| `massif-cli export <world.massif> <folder> [--version V] [--void] [--survival] [--no-ores] [--overwrite] [--rules frozen\|survival-safe\|vanilla\|map] [--regions x,z:x,z]` | Exportiert nach Minecraft (standardmäßig 1.18.2). |
| `massif-cli rules <preset> [--version V]` | Gibt die Spielregeln aus, die eine Vorlage schreibt. |
| `massif-cli import <old.world> <out.massif>` | Importiert eine WorldPainter-Welt. |
| `massif-cli import-minecraft <world folder> <out.massif> [--above keep\|trees\|drop] [--area X0,Z0,X1,Z1] [--nether\|--end] [--mixes] [--caves] [--no-covers]` | Importiert eine Minecraft-Welt. |
| `massif-cli probe <world.massif> [<x> <z>…] [--random N]` | Was der Export an bestimmten Säulen schreibt, als JSON. |
| `massif-cli analyse <world.massif>` | Der Survival-Check, als Bericht. |
| `massif-cli water`, `rivers`, `lakes`, `spring` | Wasser: ein Bericht, Flüsse und Seen über die ganze Karte, ein Fluss aus einer Quelle. |
| `massif-cli crop <world.massif> <out.massif> <x0> <z0> <x1> <z1>` | Ein Teil der Karte als eigene Karte. |
| `massif-cli caves <world.massif> <out.massif> [--biomes] [--seed N] [--keep]` | Höhlen über die ganze Karte. |
| `massif-cli cut <world.massif> <y> <out.png> [--rect …]` | Ein Bild der Karte, in einer Höhe geschnitten. |
| `massif-cli structure …`, `village …` | Platziert ein Bauwerk oder ein Dorf. |
| `massif-cli village-check <pack>`, `village-pack-from-world <world> <dir>` | Prüft ein Dorfpaket; schneidet eines aus einer Welt. |
| `massif-cli script [--world <map>] [--out <map.massif>] [--allow <folder>] [--param name=value] <script> [arguments…]` | Führt ein WorldPainter-`.js`- oder ein Massif-`.lua`-Skript aus. |
| `massif-cli terrain schema\|catalog\|validate\|patch\|render\|stream\|migrate\|build` | Arbeitet mit Graphen des Geländegenerators (JSON): ihr Schema, jeder Node, Prüfungen, Bearbeitungen, Bilder, ihr Bauen zu einer Karte. |
| `massif-cli mscript guide\|build\|check\|decompile` | MassifScript: die Anleitung für eine KI, ein Skript zu einem Graphen, Prüfungen, ein Graph zu einem Skript. |

## Einstellungen {#settings}

**Einstellungen** (⌘, – im Menü **Massif**, dem ersten, auf jedem System – oder
in der Seitenleiste des Startbildschirms) haben zehn Abschnitte, in einem eigenen
Fenster:

- **Darstellung**: das Design (**Dem System folgen**, die Vorgabe, **Hell**
  oder **Dunkel**; auch im Menü **Ansicht**), die Akzentfarbe (die Farbe dessen, was
  gewählt ist, der Hauptschaltflächen und der Grafik des Startbildschirms: acht Farben oder
  jede andere), die **Ladeanzeige**, die erscheint, während Massif arbeitet (acht Punktraster,
  die in Mustern aufleuchten – Orbit, Ripple, Scan, Rain, Bars, Spiral, Sweep,
  Twinkle –, jedes lebendig in seiner Kachel, auch mit Bewegung reduzieren ruhig; Fortschrittsbalken
  sind zwei Reihen derselben Punkte, die sich in der Akzentfarbe füllen, mit dem erledigten
  Anteil daneben, einige funkeln am Rand, oder eine Welle läuft an ihnen
  entlang, solange das Ende nicht bekannt ist, eine einfache Füllung mit Bewegung reduzieren), die **Werkzeugsymbole**
  (**Linie**, die Vorgabe, im Stil der anderen Symbole der Oberfläche,
  oder **Klassisch**, Massifs erste Zeichnungen), das **Fadenkreuz** der Spieleransicht: ein **Punkt**, ein
  **Kreuz** (die Vorgabe: vier kurze Striche um eine offene Mitte), ein
  **Kreis**, ein schlichtes **Minecraft**-Plus oder **Keine**, mit seiner **Größe** (6
  bis 32 Punkte) und **Deckkraft**, neben einer Vorschau auf hellem und dunklem Grund.
  Es wird weiß mit einem weichen dunklen Umriss gezeichnet, damit es auf Schnee wie auf
  tiefem Wasser sichtbar ist, im hohen Kontrast kräftiger. Die 2D-Karte zeichnet es auch in der
  Mitte der Karte (der Mitte ihrer Ausdehnung, dem Ursprung bei einer um ihn herum
  angelegten Karte), fest an die Karte gebunden: Es bewegt sich mit, wenn die Karte verschoben oder gezoomt wird, und
  wird nicht gezeichnet, solange die Mitte außerhalb der Ansicht liegt; der Zeiger behält das
  Fadenkreuz des Systems, mit einem weißen Punkt. Zuletzt der **Hintergrund des Startbildschirms** (**Grate**, **Wellen**, **Pixel**
  oder **Prisma**, lebendig in einem Bild über seinen wenigen Einstellungen, und **Hintergrund
  animieren**; siehe [den Startbildschirm](#the-home-screen)).
- **Bedienungshilfen**: **Hoher Kontrast** – Text schwarz oder weiß, gedämpfter Text
  über 7 zu 1 auf den Karten, Linien und die Ränder von Bedienelementen über 3 zu 1, der
  Akzent abgedunkelt oder aufgehellt, bis er lesbar ist, Links unterstrichen und die
  Grate des Startbildschirms auf ihre Kämme reduziert, keine hinter seinen Worten; **Bewegung reduzieren** – die Karte
  und die 3D-Ansichten bleiben stehen, wo sie losgelassen werden, und gehen direkt dorthin, wohin sie
  geschickt werden (kein Weitergleiten, kein Ausrollen, kein Abbremsen), die Grate des Startbildschirms und
  die Karten der Werkzeuge und Pinsel bleiben still, Schalter springen sofort um (die
  Größe der Oberfläche steht unter Darstellung). Unter macOS
  folgen die ersten beiden standardmäßig dem System (Systemeinstellungen ▸
  Bedienungshilfen ▸ Anzeige: Kontrast erhöhen, Bewegung reduzieren) und lassen sich
  unabhängig davon aus- oder einschalten.
- **Schrift**: worin die Oberfläche gesetzt ist – die eigene des Systems (SF Pro unter
  macOS, Segoe UI unter Windows) oder eine von vier in Massif eingebauten: **Inter**,
  für Bildschirme gezeichnet, **Geist**, eine klare geometrische Grotesk, **IBM Plex
  Sans**, technisch konstruiert, und **Manrope**, offen und gerundet. Alle sind variable
  Schriften unter der SIL Open Font License, sodass Medium und Halbfett von
  Titeln und Werten echte Schnitte sind. Jede wird in sich selbst gezeigt, und ein Klick
  setzt die ganze Oberfläche sofort in ihr.
- **Töne**: kleine Klänge, beim Abspielen synthetisiert – weiche Schlegel,
  Klicks und Luft, wie [Cuelume](https://cuelume.dev/) sie erzeugt, sodass es
  keine Tondatei in der App gibt: drei aufsteigende Töne, wenn eine lange Aufgabe fertig ist,
  zwei, wenn die Karte gesichert wird, ein tiefes Paar, wenn etwas fehlschlägt, ein schwankender,
  wenn etwas abgelehnt oder gestoppt wird; mit **Alle** leise Ticks für
  Auswahlen, Schalter, sich öffnende und schließende Fenster, Arbeitsbereiche. **Aus**,
  **Wichtige** (was endet und was fehlschlägt) oder **Alle**, eine Lautstärke und jeden
  Ton zum Anhören. Die Tonausgabe ist nur offen, während ein Ton spielt (und zwei
  Sekunden danach): Still hält Massif weder die Lautsprecher noch kabellose
  Kopfhörer, die so zu einem anderen Gerät wechseln können.
- **Mitteilungen**: die eigenen des Systems (die Mitteilungszentrale, eine Toast-Meldung unter
  Windows, die des Desktops unter Linux), wenn eine Aufgabe von mehr als zwei Sekunden endet
  – ein Export, ein Import, eine Umwandlung, ein Durchgang über die ganze Karte –:
  nie, solange Massif nicht im Vordergrund ist, oder immer; und eine Schaltfläche zum Ausprobieren.
- **Speicher**: eine Grenze (automatisch, 1, 2, 4 oder 8 GB) für das, was dekodiert gehalten wird
  – drei Fünftel für die Kacheln der Karte, gemessen an der Größe, die sie einnehmen, der
  Rest für die Spaltendaten und Bilder der Kartenansicht –, jenseits derer das am wenigsten
  Genutzte komprimiert weggelegt wird; und was gerade in Gebrauch ist.
- **Autom. Sichern**: an oder aus, und wie oft: alle 1, 2, 5 (die Vorgabe), 10
  oder 15 Minuten nicht gesicherter Änderungen (siehe [Automatisches Sichern](#autosave)).
- **Updates**: **Nach neuen Versionen suchen**, standardmäßig an (siehe
  [Neue Versionen](#new-versions)), und die übersprungene Version, um wieder auf sie
  hingewiesen zu werden.
- **Grafik**: wie viel der Grafikkarte abverlangt wird. **Niedrig**,
  **Mittel** und **Hoch** setzen alles auf einmal; eine Änderung an irgendeiner Einstellung
  macht daraus **Eigene**, und jede Änderung gilt sofort, ohne Neustart.
  Die 3D-Ansichten: ihre **Renderskalierung** (gezeichnet mit 50, 67, 85 oder 100 % ihrer
  Pixel und passend gestreckt: was am meisten spart, fast die Hälfte der
  Zeit bei 67 %), **Kantenglättung** (vier Samples pro Pixel; sobald die Ansicht
  einen Moment still stand, wird der geraytracte Boden erneut gezeichnet, mit einem Strahl
  durch jedes Sample, auch die Kanten seiner Stufen geglättet, für etwa das Dreifache
  der Zeit dieses einen Bildes), **Nebel**, **Wasserspiegelungen**,
  **Spieltexturen in den 3D-Ansichten** (jeder Block mit
  seiner Textur aus dem Spiel oder seinem Mod gezeichnet, in der 3D-Ansicht und in 3D-Formen wie in
  der Spieleransicht; aus, eine flache Farbe pro Block, wie Niedrig sie zeichnet; wenn kein
  Minecraft gefunden wird oder die Grafikkarte sie nicht zeichnen kann, zeichnen die Ansichten
  die flachen Farben, und eine Zeile unter dem Schalter sagt warum, auch in
  `startup.log` vermerkt), und
  wie viel der Karte die 3D-Ansicht auf der Grafikkarte hält (etwa 320 MB, 800 MB oder
  2 GB): Eine größere Karte wird mit einer Spalte alle 2, 4 oder 8 Blöcke gezeichnet, ganz,
  gröber – auf einer riesigen Karte mit viel Wasser weit schneller als jeder Block.
  Kommst du tief über das Land (innerhalb von 1.500 Blöcken), zeichnen die 3D-Ansichten
  jeden Block, texturiert, über etwa 3 km um die Augen, abseits der
  Bilder in etwa einer Sekunde erstellt und neu erstellt, während die Augen weiterziehen, das
  fernere Land wie zuvor; die Statuszeile sagt es (jeder Block nahe den
  Augen). Das Wasser dort wird wie auf einer kleineren Karte gezeichnet, klarer über den
  Untiefen, während es weiter weg eine schlichte Fläche ist.
  **Laden**: **Um die Ansicht** (die Vorgabe) oder **Die ganze Karte**. Um
  die Ansicht baut eine 3D-Ansicht jeden Block innerhalb der **Sichtweite** ihrer
  Kamera (512, 1.024, 2.048, 4.096 oder 8.192 Blöcke; 512 für einen langsameren
  Computer), den nächsten zuerst, und den Rest der Karte in Ringen
  gröberer Detailstufe bis an ihren Rand, wie es der Mod Distant Horizons im
  Spiel tut: eine Spalte alle 2 Blöcke bis zur doppelten Sichtweite, alle 4 bis
  zur vierfachen, dann 8, 16, 32 und 64. Jeder Ring kostet etwa so viel wie der
  innere, sodass die ganze Karte für kaum mehr als das Land um die Kamera am Horizont steht
  (auf einer Karte mit 108.000 Kacheln in etwa
  12 Sekunden). Jeder Block innerhalb der Sichtweite wird zuerst gebaut, der
  nächste zuerst, ohne vorher etwas Gröberes an seiner Stelle; die Ringe kommen
  danach. Was gebaut ist, bleibt: Eine Kachel wird nur neu gebaut, wenn sie sich
  ändert, oder feiner, wenn die Kamera näher kommt, nie gröber, wenn sie sich
  entfernt, sodass das Land beim Fliegen nicht hin- und herspringt. Mit **Nebel**
  an verblasst das Land jenseits der Sichtweite ein wenig im Dunst (auch in der
  Spieleransicht und mit Shadern), bleibt aber bis zum Rand der Karte sichtbar. Das
  Diorama baut die Kacheln in der Ansicht und ein Viertel der Ansicht um sie herum,
  innerhalb der Sichtweite seiner Mitte, und zeigt jede andere Kachel
  der Karte als kleines Bild ihrer Spalten. Rendern hält und baut
  nur den Teil der Karte innerhalb der Sichtweite des Punktes, auf den seine
  Kamera blickt, und erstellt ihn um die neue Stelle neu, sobald die Kamera
  die halbe Distanz weit weg ist (für einen Kameraweg, der weit fliegt, wähle
  die ganze Karte); dahinter zeichnet es kein gröberes Land: Was es rendert, ist die
  Karte, wie sie ist. Sobald gebaut ist, was sie zeigen, ruhen sie, und Bewegung baut die neue Stelle.
  Auf einer riesigen Karte
  sind sie weit früher bereit, und der Prozessor ruht. Die ganze Karte baut
  jede Kachel, wie vor 1.2, um lange über alles zu fliegen.
  Das Gelände-Ansichtsfenster: sein **Licht und Schatten** (die Stufen seiner
  Schatten, Wolken und des Himmelslichts; gesicherte Bilder nehmen immer das Höchste) und seine
  **Wolken**, was dort am meisten kostet. Dann die Bilder der Kartenansicht, die
  auf der Grafikkarte gehalten werden (128 MB, 512 MB oder 2 GB), und wie viele Bilder pro Sekunde
  das Fenster zeichnet, während nichts berührt wird, sich aber etwas bewegt (20, 30, 60
  oder ohne Grenze). Bei seinem allerersten Start wählt Massif die Vorgabe für die
  gefundene Grafikkarte (Niedrig unter OpenGL, auf älterer integrierter Grafik oder einem
  Software-Renderer; Mittel auf neuerer integrierter Grafik; Hoch auf einer
  eigenen Grafikkarte), nachdem es probehalber einige Bilder der 3D-Ansicht gezeichnet hat,
  und schreibt die Wahl in `startup.log`; eine von dir gewählte Vorgabe wird
  nie geändert. Wenn die 3D-Ansichten beim Bewegen eine Weile langsam bleiben
  (nicht, solange ihre Kacheln noch gebaut werden), schlägt ein dezenter Hinweis die
  Vorgabe eine Stufe tiefer vor, mit einer Schaltfläche, die sie anwendet; sein × beendet den
  Vorschlag für immer.
- **Exportieren**: **Dateinamen**, der Name, unter dem jeder Export angeboten wird
  (Welten, Schematics, Höhenkarten, Renderbilder und Animationen, Bilder von Share
  Image): eine Vorlage aus Platzhaltern – `{name}` (der der Karte), `{kind}`
  (World, Render, Height map…), `{date}`, `{time}`, `{timestamp}`,
  `{counter}` (die bisher erstellten Exporte, `007`), `{size}` (`1920x1080`, in
  Pixeln oder Blöcken) und `{version}` (die von Massif) –, getippt oder unter
  **Vorlagen** gewählt, anfangs `{name} {kind}`. **Datum** wird nach ISO
  (2026-11-27, die Vorgabe), europäisch (27-11-2026) oder US-amerikanisch (11-27-2026) geschrieben;
  **Uhrzeit** in 24 h (14.05) oder 12 h (2.05 PM). Darunter der Name, den ein Render
  jetzt bekäme. Zeichen, die Windows oder macOS ablehnen, werden zu einem Bindestrich, und der
  Sichern-Dialog öffnet sich im Ordner des letzten Exports mit einem dort freien Namen
  (sonst `-2`, `-3` dahinter). Darunter die als
  Vorgaben gesicherten Weltregeln, zum Umbenennen oder Entfernen.
- **Entwickler**: Der Entwicklermodus fügt dem Menü jedes Bereichs ein Panel **Entwickler** hinzu,
  wie die Pinsel oder die Ebenen: Bilder pro Sekunde und die Zeit, die jedes
  braucht (und wie viel davon Massifs eigene Arbeit ist), der Speicher, den das System
  für Massif zählt, und die Prozessorzeit, in live laufenden Diagrammen; dann
  was dekodiert gehalten wird, die Karte, die laufenden Aufgaben, die Grafikkarte und
  warum Massif neu zeichnet.
  **Bilder pro Sekunde** legt fest, wie das Fenster zeichnet: **VSync** (die Vorgabe)
  hält Schritt mit dem Bildschirm; höchstens 60, 120, 144 oder 240 Bilder pro Sekunde
  oder **Unbegrenzt** zeigen jedes Bild, sobald es gezeichnet ist (der
  Immediate-Modus der Grafikkarte, sonst Mailbox; wo sie keins von beiden hat, gibt der
  Bildschirm weiter den Takt vor). **Jedes Bild zeichnen** lässt das Fenster weiter
  zeichnen, wenn sich nichts ändert, sodass die Diagramme zeigen, wie viele Bilder der
  Computer schafft. Beides gilt sofort, und nur im Entwicklermodus.
- **Experimentell**: Funktionen, die funktionieren, aber noch nicht schnell oder auf
  jedem Computer erprobt sind. **Größere Karten** erlaubt einer neuen Karte bis zu 262.144 Blöcke pro
  Seite statt 65.536. Eine Karte braucht etwa 12 KB Speicher für jede Kachel
  von 128 × 128 Blöcken, komprimiert: 131.072 Blöcke pro Seite sind etwa 12 GB,
  262.144 etwa 47 GB. Unter der Größe sagt der Startbildschirm, was die Karte
  brauchen wird, in Rot, wenn es mehr als die Hälfte des Speichers des Computers ist. Das Anlegen
  dauert Minuten, und Kartenansicht, 3D-Ansicht und Export sind darauf langsamer;
  so gesicherte Karten öffnen, sichern und exportieren wie jede andere. Wieder
  ausgeschaltet, kehrt eine Größe über 65.536 auf diesen Wert zurück. **Größere Pinsel** erlaubt einem
  Pinsel bis zu 10.000 Blöcke Radius statt 4.096, und dem **Tempo** von Anheben /
  Absenken bis zu 2.000 Blöcke pro Sekunde statt 120. Ein so großer Pinsel
  ändert bei jeder Bewegung rund 300 Millionen Spalten: auf einer 24.576
  Blöcke breiten Karte jeweils eine Drittelsekunde und 1,7 GB Speicher mehr über einen
  Strich. Ein Pinsel, dessen Anwendung länger als ein Bild dauert, wird
  alle paar Bilder statt bei jedem angewendet, sobald die gehaltene Zeit doppelt so lang ist wie die
  Anwendung, für diese ganze Zeit und den ganzen Weg seit seiner letzten Anwendung: Die
  Karte bleibt dazwischen flüssig (bei einem Radius von 10.000 sind etwa neun von zehn Bildern
  frei), der Pinsel folgt dem Zeiger in Schritten, und ein Strich hebt an,
  glättet, ebnet oder malt in einer Sekunde so viel wie ein kleiner; was
  übrig bleibt, wird angewendet, wenn die Taste losgelassen wird. Wieder ausgeschaltet, bringt das Mausrad
  den Pinsel zurück auf höchstens 4.096.

![Einstellungen ▸ Grafik: die Vorgaben Niedrig · Mittel · Hoch über den Einstellungen der 3D-Ansichten](images/settings-graphics.png)

## Steuerung {#controls}

Massif folgt den Vorgaben von WorldPainter. Dies sind die Tasten ab Werk;
**Einstellungen ▸ Tastatur** ändert jede davon.

![Einstellungen ▸ Tastatur: die Tastenkürzel in einklappbaren Gruppen und die Suche](images/settings-keyboard.png)

### Eigene Tastenkürzel {#your-own-shortcuts}

[![Tastatur-Einstellungen mit gewählter Massif-Vorgabe. Die Zeile Sichern unter Allgemein zeigt ⌘S und eine Plus-Schaltfläche.](assets/workspaces/keyboard-massif.webp)](assets/workspaces/keyboard-massif.webp)

Um **Sichern** zu ändern, klicke auf sein Tastenkürzel **⌘S** (**Ctrl+S** unter Windows und Linux) und drücke dann die Tasten, die du verwenden willst. Klicke in dieser Zeile auf **+**, um das ursprüngliche Tastenkürzel zu behalten und ein zweites hinzuzufügen.

[![Tastatur-Einstellungen mit WorldPainter unter Ausgehend von gewählt. Wiederholen zeigt zuerst ⌘Y.](assets/workspaces/keyboard-worldpainter.webp)](assets/workspaces/keyboard-worldpainter.webp)

Wähle **WorldPainter** unter **Ausgehend von**, um dessen Belegung zu verwenden: Unter macOS führt die Massif-Vorgabe **⇧⌘Z** zuerst für **Allgemein ▸ Wiederholen**, die WorldPainter-Vorgabe **⌘Y**.

Einstellungen ▸ Tastatur listet jedes Tastenkürzel in Gruppen auf – die Werkzeuge so, wie das
Werkzeuge-Panel sie gruppiert (Gelände formen, Malen, Auswählen, Deko, Wasser,
Untergrund, Stufen, Navigieren), 3D-Formen, dann Allgemein, Karte, Pinsel,
3D-Ansicht, Spieler –, in so vielen Spalten angeordnet, wie das Fenster Platz hat.

- Klicke auf den Namen einer Gruppe, um sie einzuklappen. **Suchen** findet eine Aktion nach ihrem Namen,
  ihren Tasten oder dem Namen ihrer Gruppe und öffnet beim Suchen jede Gruppe;
  **Nur mit Tasten** blendet die Aktionen ohne Tasten aus. Der Name jeder Gruppe
  sagt, wie viele ihrer Aktionen Tasten haben.
- Tasten, die sich zwei Aktionen teilen, wo beide gehört werden, sind rot, und der
  Name der Gruppe trägt ein ⚠: Der Zeiger über den Tasten nennt die andere Aktion.

- Klicke auf ein Tastenkürzel und drücke dann die neuen Tasten. Eine Aktion kann zwei haben; das
  `+` neben ihren Tasten fügt eines hinzu, ein Rechtsklick entfernt eines. Für Gehaltenes
  (Karte verschieben, Fliegen, Gehen, zu einer Auswahl hinzufügen) zählen
  auch Modifikatoren allein: Drücke Shift und lass die Taste wieder los.
- Tasten, die eine andere Aktion schon hat, wo beide gehört werden, werden
  zuerst erfragt: **Ersetzen** nimmt sie ihr weg, **Abbrechen** lässt beide, wie
  sie waren. W ist Vorwärts sowohl in der 3D-Ansicht als auch bei Spieler, die nie
  gleichzeitig hören.
- **Ausgehend von** den Tasten von Massif oder von WorldPainter: Dort wiederholt ⌘Y zuerst,
  und ⌘ mit +, − und 0 zoomt die Karte statt der Oberfläche (⌃ mit
  ihnen ändert auf einem Mac die Größe der Oberfläche). Deine Änderungen
  bleiben über der gewählten Vorgabe; ↺ neben einer Aktion oder **Alle zurücksetzen** nimmt
  sie zurück.
- **Exportieren…** schreibt jedes Tastenkürzel in eine Keymap-Datei (JSON, gleich unter
  macOS, Windows und Linux: `Cmd` ist ⌘ auf einem Mac und sonst Ctrl);
  **Importieren…** liest eine. Eine Aktion, die die Datei nicht nennt, behält die
  Tasten der Vorgabe; ein Name, den Massif nicht kennt, wird übergangen.
- Die Menüs, auch die Menüleiste von macOS, zeigen die Tasten, wie sie gerade sind.
- Während in ein Textfeld getippt wird, warten Tastenkürzel, außer denen mit ⌘ (Ctrl),
  mit denen das Tippen nichts anfangen kann: Neu, Öffnen, Sichern, Sichern unter, Exportieren, Einstellungen,
  Hilfe und die Größe der Oberfläche.
- Die Maus behält ihre eigenen: das Mausrad und seine Modifikatoren, die Tasten.

### Ab Werk {#out-of-the-box}

| Eingabe | Aktion |
|---|---|
| Linke / rechte Taste | Das Werkzeug anwenden / seine Umkehrung (absenken, radieren, trockenlegen…) |
| Alt + Klick | Aufnehmen, was unter dem Cursor ist: das Gelände, oder das Biom, den Bodenbewuchs oder die Objektebene des Werkzeugs in der Hand (auch in 3D) |
| Werkzeug Pipette (⌥Y), Klick | Was unter dem Cursor ist, um damit zu malen, wie bei WorldPainter: sein Gelände, sein Biom oder eine Ebene, in einer Liste beim Zeiger; mit dem gewählten wird gemalt, sein Werkzeug in der Hand (nur ein Gelände dort: sofort aufgenommen). Shift + Klick: Gelände, Höhe und Wasser auf einmal, zurück zum vorigen Werkzeug (auch in 3D) |
| Scrollen | Pinselgröße (Shift: einen Block nach dem anderen) |
| Alt + Scrollen | Den Pinsel drehen, wie in WorldPainter, 5° pro Raste (Shift: 1°); auf einem Mac auch ⌘ + Scrollen, unter Windows und Linux Ctrl + Shift + Scrollen |
| Ctrl + Scrollen, Zusammenziehen | Die Karte zoomen |
| Mittlere Taste, Leertaste + Ziehen | Die Karte verschieben |
| Home, Ansicht ▸ Ganze Karte zeigen, die Schaltfläche beim Zoom | Die ganze Karte in der Ansicht (eine geöffnete Karte wird von selbst so eingerahmt) |
| `−` `+` (auch `=`) | Pinselgröße, ein Zehntel auf einmal, in beide Richtungen dieselben Schritte (Shift: ein Block) |
| `1` … `9`, `0` | Stärke 10 % … 100 % |
| `[` `]` | Den Pinsel drehen |
| `R` `L` | Das Licht der Karte drehen |
| ⌥H ⌥A ⌥S ⌥P ⌥R ⌥F ⌥Y | Höhe, Ebnen, Glätten, Malen, Sprühen, Fluten, Pipette |
| ⌘Z / ⇧⌘Z, ⌘S, ⌘O, ⌘N, ⌘E | Rückgängig / Wiederholen, Sichern, Öffnen, Neu, Exportieren |
| ⌘A, ⌘D, ⇧⌘I | Die ganze Karte auswählen, Auswahl aufheben, Auswahl umkehren |
| ⌘+ (⌘=), ⌘−, ⌘0 | Eine größere, kleinere Oberfläche; zurück auf ihre Größe (auf einem Mac auch ⌃) |
| Ctrl + Leertaste | Das Fenster mit dem Bereich unter dem Zeiger füllen |
| Shift oder ⌘ (Ctrl) / Alt + Ziehen (Auswahlwerkzeuge) | Zur Auswahl hinzufügen / aus ihr herausnehmen (beides: Schnittmenge) |
| Rechtsklick, Esc (Auswahlwerkzeuge) | Die Auswahl aufheben |
| Esc | Den Strich oder die Auswahl, die gerade gezeichnet wird, abbrechen |

In der 3D-Ansicht:

| Eingabe | Aktion |
|---|---|
| Links ziehen / rechts ziehen | Die Ansicht drehen / verschieben |
| Scrollen, Zusammenziehen | Näher kommen / zurückgehen |
| W A S D oder Pfeiltasten, Q / E | Über die Karte fliegen, abwärts / aufwärts (Shift: schneller) |
| Doppelklick | Auf den Punkt unter dem Cursor schauen |
| Schaltflächen der Kopfzeile | Auf die Mitte der Kartenansicht schauen; die ganze Karte zeigen |
| Der Punkt auf der 2D-Karte | Wo die 3D-Ansicht ist (der Punkt, um den sie sich dreht, oder der Spieler, umringt), mit einem Keil in Blickrichtung; er folgt der Ansicht live, und ihn zu ziehen bewegt die 3D-Ansicht dorthin. Bei eingeblendetem Raster markiert ein kleines blasses Plus den Ursprung der Welt, x 0, z 0 |
| In 3D-Formen, mit dem Werkzeug des Werkzeuge-Panels | Links wendet es an, wohin der Cursor zeigt, rechts kehrt um; mittleres Ziehen oder Alt + Ziehen dreht, Shift + mittleres Ziehen verschiebt |
| **Spieler** von 3D-Formen, Cursor frei (der Editor von Axiom) | Links ziehen schaut sich um; rechts wendet das Werkzeug unter dem Cursor an (Alt: kehrt um); mittel nimmt den Block auf; Ctrl (⌘) + links dreht um den Punkt, Ctrl + rechts verschiebt, Ctrl + mittel ändert die Pinselgröße; das Mausrad setzt die Fluggeschwindigkeit |
| **Spieler** von 3D-Formen, Maus gefangen (ein Klick) | Die Maus schaut sich um; rechts wendet das Werkzeug am Fadenkreuz an, links kehrt um; Esc gibt die Maus zurück |
| **Spieler** von 3D-Formen, Tasten | W A S D gehen, Ctrl oder zweimal W sprintet, Leertaste springt (zweimal: fliegt, aufwärts), Shift oder Q schleicht (fliegend: abwärts), G schaltet Geist ein und aus (fliegt durch den Boden) |

### Flüssig bewegen {#moving-smoothly}

Karte und 3D-Ansicht sind dafür gemacht, der Hand zu folgen:

- Eine 3D-Ansicht, die der Arbeitsbereich nicht mehr zeigt (ein anderer Arbeitsbereich, oder ihr Bereich
  einem anderen Editor gegeben), hört sofort auf, ihre Kacheln zu bauen, und gibt nach 20
  Sekunden außer Sicht ihre Kacheln und den Speicher frei, den sie auf der
  Grafikkarte hält; wieder gezeigt, baut sie sie erneut. Auf einer großen Karte geöffnet,
  zeigt sie zuerst alles auf einmal aus dem, was die 2D-Karte von jeder
  Kachel gelesen hat (einige Spalten pro Kachel), und liest dann jede Spalte, die nächste zuerst;
  ein noch nicht gebauter Teil wird nie schwarz gezeichnet. Ihre Threads für die
  Kacheln sind höchstens 16, unter Windows mit niedrigerer Priorität als die Oberfläche.
- Ein in der Bewegung losgelassenes Ziehen der Karte gleitet weiter und bremst innerhalb einer
  Viertelsekunde ab (jeder Klick stoppt es); die Zoom-Schaltflächen und -Tasten und
  **Ganze Karte zeigen** gleiten in etwa 150 ms dorthin, wohin sie führen, um die
  Mitte der Ansicht, und landen genau dort.
- In 3D läuft eine in der Bewegung losgelassene Drehung oder Verschiebung einen Moment weiter, Fliegen
  mit W A S D beginnt und endet über eine Zehntelsekunde, ein Doppelklick und
  *Auf die Mitte der Kartenansicht schauen* in der Kopfzeile gleiten dorthin.
- Während sich die 3D-Ansicht bewegt, wird sie auf einem Retina-Bildschirm mit 60 % ihrer Größe gezeichnet
  (sonst 80 %) und gestreckt, dann 150 ms nach dem Anhalten wieder scharf: Millionen
  Pixel pro Bild zu tracen war es, was das Drehen schwerfällig machte.
- Die Bilder der Karte werden einige Kacheln auf einmal erstellt, innerhalb eines Budgets pro
  Bild – 5 ms, während sich eine Ansicht bewegt, sonst 12 ms, wobei die gröberen Bilder
  so lange einspringen –, und während sich eine Ansicht bewegt, verschiebt die 3D-Ansicht das
  Bauen ihrer Kacheln (eine Kachel kann länger als ein Bild dauern), bis sie anhält.
  Auf einer WorldPainter-Karte mit 5.888 Blöcken pro Seite, bei 60 Bildern pro Sekunde auf einem
  Retina-Bildschirm, ging das Zoomen der Karte von 32 ms Arbeit pro Bild auf 6 zurück, und
  das Verschieben von 12 auf 2.

**Einstellungen ▸ Entwickler** zeigt live die Bilder pro Sekunde, die Zeit jedes Bildes und
seiner Arbeit.

## Neue Versionen {#new-versions}

Höchstens einmal am Tag, einen Moment nach dem Start und ohne ihn aufzuhalten,
fragt Massif bei GitHub, welche Version von Massif die neueste ist. Die Anfrage
enthält Massifs Version und sonst nichts: nichts über dich, deinen Computer
oder deine Karten. Die Antwort wird einen Tag lang in `update.json` neben
`startup.log` aufbewahrt; offline, oder wenn GitHub nicht antwortet, sagt Massif nichts.

Wenn die neueste Version neuer ist als die laufende, erscheint rechts in der oberen Leiste
eine kleine Pille, **0.6.1 ist erschienen**, und auf dem Startbildschirm über **Einstellungen** eine Zeile, **Massif
0.6.1 ist erschienen**. Beide öffnen die
Versionshinweise: was in jeder Version seit deiner neu ist. **Versionsseite
öffnen** öffnet sie in deinem Browser, um die neue Version herunterzuladen und
so zu installieren, wie du diese installiert hast; Massif lädt nie selbst etwas herunter
oder installiert etwas. **Diese Version überspringen** hört auf, auf diese hinzuweisen (auf eine neuere wird
wieder hingewiesen), und **Später** behält die Pille. **Einstellungen ▸ Updates** schaltet
die Prüfung aus oder weist wieder auf eine übersprungene Version hin.

## Im Finder und Explorer {#in-the-finder-and-explorer}

Eine `.massif`-Datei zeigt ihre Karte als Symbol: Massif hält ein kleines Bild der
Karte in der Datei, das das System liest, ohne die Karte zu öffnen – wie es
der WorldPainter-Fork für `.world`-Dateien tut.

- **macOS**: Die mit der App gelieferte Quick-Look-Erweiterung
  (`tools/macos`) zeichnet es, im Finder und in Quick Look. Ein Doppelklick
  auf eine `.massif` öffnet sie in Massif; Öffnen mit ▸ Massif importiert eine
  WorldPainter-`.world`.
- **Windows**: `MassifThumbnails.dll` neben `Massif.exe`
  (`crates/massif-thumbnails`) zeichnet es im Explorer. Massif registriert sie
  bei jedem Start für den aktuellen Benutzer (kein Installer, keine Administratorrechte),
  wobei sich `.massif`-Dateien per Doppelklick in Massif öffnen; seinen Ordner zu verschieben
  und es erneut zu starten verschiebt die Registrierung.

Karten, die vorher gesichert wurden, haben kein Bild, bis sie erneut gesichert werden.

## Ein Problem melden {#reporting-a-problem}

**Hilfe ▸ Problem melden …** erstellt eine `.zip`-Datei, die du uns schicken kannst, wenn Massif
abstürzt oder langsam ist: in `#bug-reports` auf [Massifs Discord](https://discord.gg/2dP7xJb655) oder als
[Issue auf GitHub](https://github.com/M-U-C-K-A/Massif/issues). Von Massif aus wird nichts
gesendet: Du sicherst die Datei, wo du willst, und schickst sie selbst. Der
Dialog verlinkt auf beides. Sie enthält:

![Hilfe ▸ Problem melden …: was es beilegt](images/report-problem.png)

- `report.txt`: was passiert ist, in deinen Worten, wenn du sie schreibst; Massifs
  Version und den Commit, aus dem es gebaut wurde; das System, den Prozessor und
  seine Threads, den Speicher, die Grafikkarte, ihre Grafik-API und ihren Treiber,
  Größe und Skalierung des Fensters; die Einstellungen, die beeinflussen, wie Massif zeichnet
  (Design, Schrift, Skalierung der Oberfläche, Bedienungshilfen, Speicher, ein
  `WGPU_BACKEND`, falls gesetzt); Größe, Höhen und Stufen der Karte; und die
  Zahlen des Entwickler-Panels über die letzte Minute (Bilder pro Sekunde, Bildzeiten,
  Speicher, Prozessor, was Massif hält);
- `startup.log`, `startup.previous.log` und `graphics.txt` (siehe unten);
- `last-minute.csv`: jedes Bild der letzten Minute, mit dem Speicher und
  dem Prozessor;
- `map.massif`, die Karte, wie sie jetzt ist, nur wenn **Karte beilegen** an ist.

Der Dialog listet jede Datei mit ihrer Größe auf, und **Zeigen** öffnet jede so, wie sie
geschrieben wird. Dein Benutzerordner wird in allen als `~` geschrieben, und die
Namen im Ordner jedes anderen Kontos werden weggelassen. **Zusammenfassung kopieren** legt
einige Zeilen für eine Nachricht in die Zwischenablage: die Version, den Computer, die
Grafikkarte, wie die letzte Minute lief, und den letzten Fehler des Logs.

**Leistungsaufzeichnung** ist für das, was langsam ist: **Aufzeichnung starten**, das
Langsame tun, dann **Stopp** in der Pille oben im Fenster (sie stoppt nach zehn Minuten
von selbst). Der Bericht enthält dann auch `recording/`, die
Dateien einer Leistungsaufzeichnung (siehe unten).

## Leistung aufzeichnen {#recording-performance}

Wenn Massif ruckelt, zeichnet **Hilfe ▸ Leistung aufzeichnen…** (auch **Aufzeichnen…** unter
**Einstellungen ▸ Entwickler**) es für uns auf. **Aufzeichnung starten**, dann benutze
Massif wie dann, wenn es langsam wird: Verschiebe die Karte, forme, male, öffne die Ansichten,
die ruckeln. Ein roter Punkt und die aufgezeichnete Zeit erscheinen rechts in der oberen
Leiste; klicke darauf oder auf **Hilfe ▸ Leistungsaufzeichnung beenden**, um zu stoppen. Die
Aufzeichnung wird auf deinem Schreibtisch als `Massif performance <date>.zip` gesichert und
im Finder (unter Windows im Explorer) gezeigt, um sie in `#bug-reports` zu schicken. Sie stoppt
nach zehn Minuten von selbst und kostet zu wenig, um während der Aufnahme spürbar zu sein.

Sie enthält:

- `summary.txt`: die Bilder, die langsamsten davon und was ihre Zeit gekostet hat,
  wohin die Zeit der Oberfläche über die ganze Aufzeichnung ging, die Arbeit der anderen
  Threads und warum Bilder gezeichnet wurden, wenn nichts geschah;
- `frames.csv`: jedes Bild, seine Zeit, wie lange es die Oberfläche beschäftigt hat
  und die eigene Arbeit der App darin, die Zeit seiner Hauptteile (die 2D-Karte und
  ihre Kacheln, die 3D-Ansichten, das Diorama, die Render-Seite, die Panels,
  Layout, Tessellierung, Zeichnen, Warten auf den Bildschirm), den Speicher,
  den Prozessor, die dekodierten Kacheln, den Speicher der Grafikkarte, das Werkzeug in
  der Hand, die Eingaben, warum es gezeichnet wurde und die laufenden Aufgaben;
- `trace.json`: eine Zeitleiste jedes Teils jedes Bildes in jedem Thread,
  von Massif und seinen Bibliotheken (egui, wgpu), mit den Eingaben, dem Speicher und
  dem Prozessor, zum Öffnen in `chrome://tracing` oder
  [ui.perfetto.dev](https://ui.perfetto.dev);
- `inputs.jsonl`: der Zeiger, die Tasten und das Werkzeug in der Hand, Bild für
  Bild: was du getan hast, um es auf derselben Karte abzuspielen;
- `system.txt`: Massifs Version, der Computer, seine Grafikkarte und ihr
  Treiber, die Einstellungen, die beeinflussen, wie Massif zeichnet (Grafikvorgabe,
  Bilder pro Sekunde), Größe und Stufen der Karte, was Massif hält, die
  Arbeitsbereiche und ihre Bereiche, schwebende Panels eingeschlossen;
- `layout.json`: die Arbeitsbereiche, für das Abspielen.

Nie die Karte selbst, nicht was du tippst (nur wie viele Zeichen) und nicht,
wo deine Dateien liegen: Der Benutzerordner wird als `~` geschrieben.

Das Abspielen spielt eine Aufzeichnung auf einer Karte offscreen ab und misst ihre Bilder,
wie es der Rekorder tut (siehe [Entwicklung](development.md#performance)).

Nachdem Massif ohne Sichern geschlossen wurde, hat auch der Dialog, der anbietet, deine
Karte wiederherzustellen, **Problem melden …**.

## Wenn Massif nicht startet {#if-massif-does-not-start}

Massif schreibt jeden Schritt seines Starts in ein eigenes Log, mit der
Zeit, die jeder gedauert hat, der gefundenen Grafikkarte und jedem Fehler oder Absturz, ohne
irgendetwas irgendwohin zu senden:

| System | Log |
|---|---|
| Windows | `%LOCALAPPDATA%\Massif\startup.log` |
| macOS | `~/Library/Logs/Massif/startup.log` |
| Linux | `~/.local/state/massif/startup.log` |

Das Log des vorigen Starts wird daneben als `startup.previous.log` aufbewahrt, sodass
ein erneuter Start nach einem hängengebliebenen Start es nicht verliert. Startet Massif
wieder, legt **Hilfe ▸ Problem melden …** beide in eine Datei zum Verschicken, mit dem
Computer und der Grafikkarte (siehe oben); andernfalls schicke die beiden Logs:
Die letzte Zeile sagt, wo Massif stehen geblieben ist.

Ein Start, der scheitert, bevor das Fenster erscheint, sagt das in einem Meldungsfenster,
mit dem Ort des Logs: keine Grafikkarte, die DirectX 12, Vulkan oder OpenGL
nutzen kann, oder ein Absturz (etwa in einem Grafiktreiber). Unter Windows braucht Massif
nichts daneben installiert, nicht einmal das Visual C++ Redistributable: Wenn
es gar nichts zeigt und keine `startup.log` schreibt, hat Windows es nicht
laufen lassen (ein Virenschutz, oder ein nicht vollständig entpacktes Zip).

- Die ersten Bilder werden Schritt für Schritt verfolgt, bis eines auf dem Bildschirm ist:
  das Layout der Oberfläche, Teil für Teil (die Grate des Startbildschirms, seine Seitenleiste,
  die Einstellungen der neuen Karte), ihre Formen und Texturen an die Grafikkarte gesendet,
  das Bild, das das Fenster zum Zeichnen gibt (`get_current_texture`), das Bild
  gezeichnet und präsentiert. Ein Bild, für das das Fenster kein Bild gibt, wird
  mit dem Grund vermerkt.
- Wenn Massif nicht starten kann (keine nutzbare Grafikkarte, ein Treiber, der
  ablehnt) oder bei einem Fehler stoppt, sagt eine Meldung das und wo das Log ist. Unter
  Windows wird ein Absturz, etwa in einem Grafiktreiber, mit seiner
  Ausnahme und der Datei, aus der er kam, vermerkt.
- Das Fenster bleibt verborgen, bis sein erstes Bild gezeichnet ist, damit es
  nicht weiß aufblitzt; unter Windows wird es vorher gezeigt, da das Zeichnen in ein
  nie gezeigtes Fenster das ist, was manche Treiber am schlechtesten verkraften.
- Wenn der Start 12 Sekunden in einem Schritt der Grafikkarte verharrt (sie
  öffnen, die Formen und Texturen des Bildes übernehmen, das Bild des Fensters geben,
  es präsentieren), hängt der Grafiktreiber: Die Grafik-API, mit der Massif
  gezeichnet hat, wird auf diesem Computer beiseitegelegt, und die nächsten Starts zeichnen mit
  einer anderen – unter Windows DirectX 12 nach Vulkan, dann OpenGL. Unter Windows bietet eine
  Meldung an, sofort damit neu zu starten. Ein Start, der in einem solchen Schritt
  wortlos gestorben ist, wird vom nächsten gefunden, der seine API auf
  dieselbe Weise beiseitelegt. Die beiseitegelegten APIs sind in `graphics.txt`
  neben dem Log aufgeführt: Lösche die Datei, damit Massif sie wieder versucht (etwa nach einem
  Treiberupdate).
- Ein Start, der in seiner eigenen Arbeit langsam ist (etwa beim Layout der Oberfläche), wird
  nur im Log vermerkt, mit dem Teil, in dem er sich befindet: Eine andere Grafik-API
  würde ihm nicht helfen. Die Bilder des Startbildschirms, die Vorschau der neuen Karte
  und die Daten der zuletzt geöffneten Karten werden in eigenen Threads erstellt, und die
  Pinsel und die Texturen des Spiels laden in dafür reservierten Threads, sodass das
  erste Bild auf nichts davon wartet. Massif 0.5.1 hat jede API beiseitegelegt, wenn sein
  erstes Bild von ihnen aufgehalten wurde; diese Zeilen von `graphics.txt` (sie enden
  mit „the first frame did not come“) werden entfernt und die APIs erneut versucht.
- Massifs Fenster antwortet weiter, während es startet: Nichts, was es auf seinem
  Weg tut, wartet auf die Festplatte, das Netzwerk oder den Explorer. Das Log wird von einem
  eigenen Thread geschrieben, der Ordner der Kopien, die während der Arbeit aufbewahrt werden, wird im
  Hintergrund gelesen (das Angebot, eine wiederherzustellen, kommt, sobald er gelesen ist), die
  `.massif`-Dateitypen werden neben dem Start registriert, und die Arbeit des
  Startbildschirms und der Ladevorgänge läuft unter der Priorität des Fensters, sodass ein
  Computer mit wenigen Kernen es trotzdem zeichnet. Der Aufbau der App wird
  Teil für Teil vermerkt, mit der Zeit, die jeder gedauert hat.
- Solange Massif läuft, wird ein Bild, das es mehr als fünf
  Sekunden beschäftigt (wenn Windows das Fenster „reagiert nicht“ nennen würde), im
  Log vermerkt, mit der Stelle, an der Massif ist; unter Windows der Code, in dem es steckt, nach Datei
  und Stelle (`massif.exe+0x…` oder die Datei eines Treibers). Es wird erneut vermerkt
  nach 15 Sekunden, einer Minute und drei, und sobald das Fenster wieder antwortet,
  wie lange es gedauert hat.
- Massif zeichnet unter Windows mit Vulkan, DirectX 12 oder OpenGL, unter macOS mit Metal
  und unter Linux mit Vulkan oder OpenGL. Den Grafiktreiber zu aktualisieren hilft oft.
  Um eine zu wählen, setze `WGPU_BACKEND` auf `dx12`, `vulkan` oder `gl` dort, wo
  Massif gestartet wird; `WGPU_POWER_PREF=low` wählt bei einem Laptop die integrierte Grafik
  statt der dedizierten. Unter Windows tippe `cmd` in
  die Adressleiste von Massifs Ordner, dann im sich öffnenden Fenster:

  ```
  set WGPU_BACKEND=dx12
  Massif.exe
  ```

  Ein danach aus dem Explorer gestartetes Massif sieht es nicht. Das Log sagt,
  welche API angefordert wurde.
