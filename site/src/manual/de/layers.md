<!-- source: b019e67dd3bd6e8e9b02253624e7115fd9d7c2bd -->
# Ebenen {#layers}

Alles, was in Massif auf das Land gemalt wird, ist eine **Ebene**: das Gelände, das
Biom, Pflanzen, Frost und Lava, Bäume und Objekte, die Baumgrößen, die
Taschen im Gestein und die Anmerkungen. Jede Ebene funktioniert gleich:

- wähle sie im Panel **Ebenen** und male sie mit einem beliebigen Pinsel – den Formen,
  deinen eigenen Pinseln, dem Verlaufspinsel für Gelände – und den Pinselfiltern
  (nur auf Gras, ein Höhenband, eine Neigung…);
- sieh sie auf der Karte und in der 3D-Ansicht, oder blende sie mit ihrem **Auge** aus;
- **sperre** sie, damit kein Pinsel über ihre Blöcke malt oder sie wegradiert;
- öffne ihre **Einstellungen** in einem Dialog, **dupliziere** sie, **lösche** sie oder
  verschiebe sie in ihrem Abschnitt nach oben und unten;
- speichere sie mit der Karte, teile sie in einem Paket, hol sie aus WorldPainter
  und exportiere sie.

Eine **kombinierte Ebene** malt mehrere davon auf einmal (siehe unten).

## Arten und Slots {#kinds-and-slots}

Ein Block enthält **eine Ebene pro Slot**. Malst du eine andere Ebene desselben
Slots über einen Block, ersetzt sie die vorhandene, sodass sich zwei Gelände,
zwei Pflanzen oder zwei Baumarten nie auf einem Block stapeln.

| Art | Was sie malt | Slot |
|---|---|---|
| Gelände | Die Blöcke des Bodens: ein Gelände, eine Mischung per Rauschen, ein Verlauf | Boden |
| Biom | Das Biom | Biom |
| Pflanzen | Gras, Blumen, beliebige Blöcke, die auf dem Boden wachsen | Bedeckung |
| Frost, Lava | Schnee auf dem Land und Eis auf dem Wasser; zu Lava gewordenes Wasser | Bedeckung |
| Bäume und Objekte | Bäume, Felsen, Ruinen, aus Schematics oder den Paketen | Bäume |
| Unterholz | Büsche, Hasel, Stechpalme, die unter den Bäumen wachsen | Unter den Bäumen |
| Unterirdische Taschen | Kies, Ton, der Stein einer Mod: Klumpen anderer Blöcke im Gestein | Untergrund |
| Baumgrößen | Wo Büsche, kleine, mittlere oder große Bäume wachsen | Größe |
| Anmerkungen | Farbige Markierungen (die fünfzehn von WorldPainter und die eigenen der Karte), gemalt oder als Kurven gezeichnet, um die Karte zu planen | Notizen |

Der Slot **Bäume** ist WorldPainters „base tree“ und der Slot **Bedeckung** seine
„base plant“, wie das Conquest-Reforged-Team sie verwendet: Ein Block hat von
jedem eins. Der Slot **Unter den Bäumen** liegt neben dem Slot Bäume: Eine Unterholz-Ebene
wächst unter dem Kronendach der Baumebene des Blocks, in der Luft, die ihre
Bäume freilassen, nie durch einen Stamm oder eine Krone. Frost und Lava teilen sich den
Slot Bedeckung mit den Pflanzen: Ein zugefrorener Teich trägt keine Blumen. Der Slot
**Untergrund** liegt im Gestein, unter den Schichten des Geländes des
Bodens: Eine Taschen-Ebene trifft nie auf die Blöcke des Bodens, seine Bedeckung oder seine
Bäume.

Eine aus WorldPainter geholte Karte behält stattdessen, was WorldPainter erlaubt:
**mehrere Ebenen eines Slots auf einem Block**, jede mit ihrer eigenen Intensität
(drei Bodenbewüchse, ein Wald zu 50 % und Büsche zu 15 %). Ihre Bewüchse
liegen übereinander, wie WorldPainter sie legt – eigene Bodenbewüchse auf
dem Boden, Pflanzen darauf, Frost und Lava über allem –, und der
Export lässt jeden der Reihe nach wachsen; jede ihrer Baumebenen stellt dort ihre Bäume,
ausgedünnt auf ihre Intensität. Das Panel Info listet sie alle auf. Radierst du eine
mit der rechten Taste weg, wird nur sie entfernt (der Bewuchs darunter erscheint
wieder); malst du eine Ebene des Slots über den Block, ersetzt sie
alle, da ein Slot nur eine enthält. Eine Karte ohne solche Blöcke wird wie
bisher gespeichert.

Wasser selbst ist keine Ebene: Fluten, das Fluss-Werkzeug und der Wasser-Pinsel
formen es. Niveaus und 3D-Modellieren sind ebenfalls keine Ebenen: Sie formen
das Land, auf dem die Ebenen liegen.

## Masken {#masks}

Eine **Maske** ist eine Ebene, die andere Ebenen lesen. **Baumgrößen** markiert, wo
Büsche, kleine, mittlere und große Bäume wachsen – oder eigene Größen; eine
darübergemalte Baumebene nimmt ihre Objekte der markierten Größe: Male zuerst die
Größen, dann einen Artenpinsel über alles. Masken werden nie
exportiert, Anmerkungen ebenso wenig.

### Baumgrößen {#tree-sizes}

Jede Karte hat vier Größen: Büsche, kleine, mittlere und große Bäume; die Einstellungen
des Werkzeugs Baumgrößen fügen eigene Größen hinzu (Tiny, Forest, Open-grown…),
benennen sie um, färben sie um und entfernen eigene (wo eine gemalt war,
steht dann jede Größe). Jedes Objekt einer Ebene hat seine Größe: von Hand gesetzt in der
Objektliste der Ebene (**Baumgröße**) oder **Auto**, geschätzt nach seiner Höhe
unter den anderen auf Auto belassenen Objekten der Ebene (das unterste Viertel Büsche,
dann kleine, mittlere und große Bäume). Wo eine Ebene kein Objekt der
markierten Größe hat, steht die nächstgelegene Größe, die sie hat.

Eine Ebene kann **nach Krone** verteilt werden (neue Ebenen importierter Objekte
sind es) oder **im Raster**. Im Raster steht in jedem
Quadrat des Abstands der Ebene höchstens ein Objekt, egal welcher Größe, so wie WorldPainter sie
setzt: Ein Abstand, der für breite Kronen groß genug ist, lässt schmale Bäume weit
auseinander. **Nach Krone** hat jedes Objekt den Radius seiner Krone: gemessen
an seinen Blättern (wie weit die Spalten mit Blättern von der Mitte der Blätter
reichen, das äußerste Zehntel ausgenommen, damit ein einzelner Ast oder
der Stamm nicht zählt; ein Objekt ohne Blätter wird an all seinen
Blöcken gemessen) oder von Hand in der Objektliste gesetzt (**Kronendach**). Zwei Nachbarn
stehen mindestens so weit auseinander wie ihre Radien zusammen, sodass sich bei voller Dichte
ihre Kronen berühren, ohne sich zu überlappen, schmale und breite Bäume gemischt, und
nie näher als der **Mindestabstand** der Ebene zwischen den Stämmen. Die breiteren
Kronen werden zuerst gesetzt, und die schmalen füllen, was sie übrig lassen, wie
unter einem echten Kronendach. Gemessen an einem Wald aus schmalen (Radius 1–2) und breiten
(5–6) Bäumen bei voller Dichte: 61 % des Landes unter einer Krone und keine
Lichtung breiter als 4.4 Blöcke, gegenüber 32 % und 10.2 Blöcken in einem Raster
von 14. Dasselbe gilt über die Kachelränder hinweg, nach dem, was dort auf den
Boden gemalt ist.

Jede Ebene hat eine **Dichte jeder Größe**, einen Anteil ihrer Dichte: 40 %
Büsche, 100 % große Bäume… Nach Krone dünnt die Dichte die stehenden Bäume aus
und lässt Lichtungen, statt Platz für andere zu schaffen. Kronen sind vorerst
Kreise; unregelmäßige Formen kommen vielleicht später.

**Bearbeiten ▸ Maske importieren…** malt jede davon aus einem Bild, wie WorldPainters
Import mask: die Anmerkungen (für jedes Pixel die nächstgelegene der 15 Farben oder eine
Farbe, wo das Bild „an“ ist), eine Ebene eines beliebigen Slots (einen Bodenbewuchs, Bäume,
Unter den Bäumen, Taschen, eine Baumgröße), ein Gelände, ein Biom, Wasser oder die
Höhe. Ein graues Pixel ist eine Stärke: „an“ ab einem Schwellwert oder ein Anteil der
gemalten Spalten, verstreut. Mit **Ersetzen**, **Hinzufügen**, **Max** und **Min**
verbindet es sich mit dem bereits Gemalten; gesperrte Ebenen behalten ihre Spalten. **Datei ▸
Region exportieren…** schreibt jedes Gelände und jede Ebene eines Teils der Karte als solches
Bild, um woanders daran zu arbeiten und es wieder an Ort und Stelle zu importieren. Siehe Maskenimport in
der Anleitung.

## Kombinierte Ebenen {#combined-layers}

Eine **kombinierte Ebene** ist ein Pinsel aus mehreren Ebenen, wie die kombinierten
Ebenen von WorldPainter: eine Ebene jedes Slots, den sie nennt – ein Gelände, ein Biom, ein
Bodenbewuchs, eine Baumebene, eine Unterholz-Ebene, eine Baumgröße, eine Taschen-Ebene
–, jede über ihren **Anteil** der gemalten Spalten. Sie hat keinen Slot
und keine eigenen Blöcke: Ein Strich schreibt jede ihrer Ebenen in ihren
Slot, wie es das eigene Werkzeug dieser Ebene tut (Sperren eingeschlossen), ein Rückgängig-Schritt;
so enthält ein Block weiterhin eine Ebene pro Slot, und eine Änderung an einer kombinierten
Ebene ändert, was sie künftig malt, nicht, was sie gemalt hat. Ein Anteil wird
einmal für immer gezogen: Malst du erneut über dieselben Blöcke, werden dieselben
Spalten gemalt. Die rechte Taste radiert weg, was sie malt: die Slots, die sie nennt,
geleert, das Biom wieder automatisch und das Gelände so zurückgesetzt, wie es die rechte Taste
von Gelände malen tut. Ihre Taschen gehen ins Gestein des
Bodens, egal welches Niveau bearbeitet wird. Eine kombinierte Ebene aus WorldPainter kommt
als eine herein, ihre Ebenen mit ihren Faktoren.

### Später: Objekte einen Block höher {#later-objects-one-block-up}

Die Bäume von Conquest Reforged sind dafür gemacht, einen Block über dem Boden zu stehen, sodass
eine Ebene (Moos, Wurzeln, ein eigener Bodenbewuchs) unter ihnen gemalt werden
kann. Die eigenen Regeln eines Objekts können es bereits anheben (**Angehoben um** 1); eine
Einstellung für die ganze Ebene oder eine Conquest-Vorlage, die ihre Bäume anhebt und einen
Bewuchs unter ihnen wachsen lässt, bleibt für später.

## Reihenfolge, Sichtbarkeit und Sperre {#order-visibility-and-lock}

Das Panel listet zuerst die kombinierten Ebenen, dann die Ebenen nach Slot, in
der Reihenfolge, in der der Export sie legt: Geländemischungen (der Boden), Bodenbewüchse,
Bäume und Objekte, Unter den Bäumen, unterirdische Taschen; dann
die Baumgrößen und die Anmerkungen. Biome werden im
Biom-Panel gemalt. Innerhalb eines Abschnitts bestimmst du die Reihenfolge: Zieh eine Ebene auf
eine andere ihrer Liste und lass sie auf der oberen Hälfte dieser Zeile los, um sie
darüber zu setzen, auf der unteren Hälfte, um sie darunter zu setzen (eine Linie in der Akzentfarbe zeigt,
wohin sie kommt); oder **Nach oben** und **Abwärts verschieben** in ihrem Menü. Jede Verschiebung
ist ein Rückgängig-Schritt und wird mit der Karte gespeichert. Da ein Block eine Ebene pro
Slot enthält, ändert die Reihenfolge die Liste, nicht die Welt: Der Export bleibt gleich.

Das **Auge** blendet eine Ebene auf der Karte und in der 3D-Ansicht aus, um zu sehen, was
darunter liegt; der Export schreibt sie trotzdem. Die **Sperre** (zeigst du auf eine
Zeile, erscheint sie rechts; auch in ihrem Menü) bewahrt die Blöcke eines Bodenbewuchses, einer
Baumebene oder einer Taschen-Ebene: Pinsel malen weder eine andere Ebene ihres Slots darüber
noch radieren sie sie weg, bis sie entsperrt wird. Gelände werden so bewahrt, wie
WorldPainter sie bewahrt, durch die Pinselfilter (**außer auf** einem Gelände).

## Paletten {#palettes}

**Paletten** ordnen die Ebenen, wie es WorldPainters Paletten tun: benannte Gruppen
von Ebenen beliebiger Art, oben im Panel Ebenen angezeigt, jede unter
ihrem Titel einklappbar. **Neue Palette** erstellt eine; eine Ebene tritt einer bei, wenn sie
darauf gezogen wird, oder über ihr Menü (▸ **Palette**), und wird dann in ihr aufgeführt
statt in ihrem Abschnitt, wobei unverändert bleibt, was sie ist und tut: ihr Slot,
ihre Reihenfolge im Export, ihre Sperre und ihr Auge. Auf den Titel eines Abschnitts gezogen
oder über ▸ Palette ▸ **Zurück in seinen Abschnitt** kehrt sie zurück. Das Menü einer Palette
benennt sie um, verschiebt sie nach oben oder unten oder löscht sie: Ihre Ebenen kehren in
ihre Abschnitte zurück, keine wird entfernt. Innerhalb einer Palette landet eine Ebene, die auf
eine andere ihrer Art gezogen wird, darüber oder darunter, wie in einem Abschnitt; auf
eine Ebene einer anderen Palette gezogen, tritt sie dieser Palette an dieser Stelle bei. Paletten
sind eine Art, Ebenen aufzulisten, nicht, sie zu malen: Sie ändern nie die
Blöcke der Karte.

Das **Auge** einer Palette, links von ihrem Titel, blendet jede ihrer Ebenen
auf einmal auf der Karte und in den 3D-Ansichten aus oder ein, Bodenbewüchse und Objektebenen
gleichermaßen, wie es das eigene Auge jeder Ebene tut (der Export wird nie geändert).
Sind einige ihrer Ebenen ausgeblendet und einige sichtbar, ist es ein halbes Auge, und
ein Klick zeigt sie alle. **Alt-Klick** auf das Auge oder ▸ **Nur diese Palette zeigen**
in ihrem Menü zeigt diese Palette allein, wie WorldPainters
Solo: Jede andere Bedeckungs- und Objektebene wird ausgeblendet; beim nächsten Mal werden die Ebenen
wieder so gezeigt, wie sie waren.

Auch eine einzelne Ebene hat ihr **Solo**: **Alt-Klick** auf ihr Auge oder ▸ **Solo**
in ihrem Menü, und sie ist die einzige Bedeckungs- oder Objektebene, die auf der Karte und
in den 3D-Ansichten gezeichnet wird (das Gelände wird weiterhin gezeichnet); eine kombinierte Ebene zeigt die
Bedeckung und die Bäume, die sie malt. Ihr Auge nimmt die Akzentfarbe an, und die Kopfzeile der Karte
zeigt **Solo: ihr Name**. Ein erneuter Alt-Klick auf das Auge, ▸ **Alle Ebenen
zeigen** oder der Chip in der Kopfzeile der Karte, und jede Ebene wird genau so gezeigt oder
ausgeblendet wie vor dem Solo. Die Karte behält ein Solo beim Speichern,
zusammen mit der Sichtbarkeit, zu der sie zurückkehren soll.

Die Karte speichert ihre Paletten und welche Ebene in welcher ist; eine Geländemischung,
die mit den Einstellungen der App statt mit der Karte gespeichert wird, behält ebenfalls ihre Palette.
Eine WorldPainter-Welt oder `.layer`-Datei bringt jede eigene Ebene in die
Palette, in die WorldPainter sie einsortiert hat, an ihren dortigen Platz; eine Palette,
die in WorldPainter ausgeblendet war, bleibt ausgeblendet, und eine im Solo bleibt allein.

Deine eigenen **Pinsel** haben eigene Paletten: die Gruppen des
Panels Pinsel, jede ein Ordner in Massifs Pinselordner. Sie lassen sich einklappen,
umbenennen und löschen (ihre Pinsel wandern zu Eigene Pinsel), und ein Pinsel wechselt
in eine andere, wenn er dorthin gezogen wird oder über sein Menü.

## Einstellungen {#settings}

Die Einstellungen eines Bodenbewuchses oder einer Baumebene öffnen sich in einem eigenen Dialog
(**Einstellungen…** in ihrem Menü) und in Werkzeug-Einstellungen, während sie gemalt wird: ihr
Name und ihre Farbe (bei einem Bodenbewuchs mit der Deckkraft, in der er auf der Karte erscheint)
und was ihre Art braucht – bei einer Pflanzenebene ihre Pflanzen, ihre Dichte
und was sie mit dem Wasser macht (Frost, Lava), bei einer Baumebene ihre Objekte und
deren Größen und Kronen, Abstand (nach Krone oder im Raster), Dichte und Dichte jeder Größe, Drehung und Slot (Basis oder Unterholz), bei einer
Taschen-Ebene ihre Blöcke, ihr Anteil am Gestein, Größe und Höhen, bei einer kombinierten
Ebene ihre Ebene jedes Slots und deren Anteil. Ein Doppelklick benennt eine Ebene um.
Jeder Abschnitt hat seine Schaltfläche, um eine hinzuzufügen: Neue kombinierte, Neue Mischung, Neuer
Bewuchs, Objekte importieren…, Neue Taschen.

## Blockzustände eines Bodenbewuchses {#block-states-of-a-ground-cover}

Die Blöcke eines Bodenbewuchses (**Wächst**) werden mit ihren Zuständen bearbeitet, wie in
WorldPainters Blockauswahl: Ein Klick auf eine Zeile oder ein gerade mit
**Block hinzufügen** hinzugefügter Block zeigt unter der Liste jede Eigenschaft seines Blocks –
`layers`, `facing`, `half`, `waterlogged`, `age`… – mit den Werten, die sie
zulässt, gelesen aus den Zustandsdateien des Spiels und der Mods (auch KubeJS-Blöcke)
oder aus einer für WorldPainter erstellten Blockliste. Zwei oder drei Werte
sind ein Segmentschalter, mehr eine Liste; **Standard** lässt die Eigenschaft weg,
und das Spiel gibt ihr seine eigene. Der entstehende Zustand steht darunter
(`conquest:muddy_autumnal_forest_floor_layer[layers=8,waterlogged=true]`),
und jede Zeile nennt ihre Eigenschaften nach ihrem Namen. **Zufällig**, neben einer
Eigenschaft, die ein Bewuchs variieren darf (`facing`, `rotation`, `age`, `axis`, Blütenblätter und
Meeresgurken), lässt ihn in jeder Ausprägung wachsen: eine Zeile pro Wert, die Gewichtung der Zeile
unter ihnen aufgeteilt.

## Objekteinstellungen {#object-settings}

Eine Baum- oder Objektebene listet ihre Objekte, eines pro Zeile, wie WorldPainters
Dialog für Objektebenen: Ein Klick wählt eines, **Shift+Click** oder
**Shift+↑/↓** eine Reihe davon, **⌘/Ctrl+Click** fügt eines hinzu oder nimmt es heraus,
**⌘/Ctrl+A** alle. Die Einstellungen unter der Liste sind die der
gewählten Objekte: Eine Änderung gilt für jedes, und eine Einstellung, die sie nicht teilen,
zeigt *gemischt*. Ein Objekt, das zwei Ebenen teilen, wird kopiert, bevor eine von ihnen
es ändert, sodass die andere es behält, wie es war.

Das eigene Fenster einer Baum- oder Objektebene (**Einstellungen…** in ihrem Menü) ist breit,
für Ebenen mit Hunderten von Schematics: links die hohe Liste ihrer
Objekte, mit einer Suche (nach Name oder Datei) und einer Sortierung (**Importiert**,
**Name**, **Höhe**, **Häufigkeit**), jede Zeile mit ihrem Bild, ihren
Maßen, ihrer Baumgröße und ihrem Anteil an der Ebene; **Objekte hinzufügen…** darüber.
Rechts die Einstellungen der Ebene und darunter die der
gewählten Objekte, mit **Take out of the layer**. Die Auswahl funktioniert wie oben,
entlang der angezeigten Reihenfolge. Jeder Bereich scrollt für sich; zieh an der Ecke des Fensters,
um es zu vergrößern oder zu verkleinern, und es öffnet sich wieder in dieser Größe.

Eigene Größen werden dort erstellt, wo sie verwendet werden: **Neue Größe…** am Ende
der Liste **Baumgröße** eines Objekts fügt eine hinzu und gibt sie den gewählten
Objekten, und **Neue Größe** unter **Dichte jeder Größe** fügt der
Karte eine hinzu. Umbenennen und malen kannst du sie mit dem Werkzeug Baumgrößen.

Jedes Objekt hat seine **Häufigkeit** im Verhältnis zu den anderen und seinen **Ursprung**,
den Block davon, der auf die Stelle über dem Boden gesetzt wird. Mit **Eigene Regeln** hat es
jedes Attribut aus WorldPainters Objektdialog, anstelle von Drehen, Spiegeln,
Unter Wasser und Boden ersetzen seiner Ebene (Nur auf Erde und Einsinken
der Ebene gelten weiterhin):

| Einstellung | Was sie bewirkt |
|---|---|
| Gedreht, Gespiegelt | Zufällig oder immer wie eingestellt |
| Höhe, Angehoben um, Variiert um | Über dem Boden oder in fester Höhe; so viele Blöcke höher; zufällig bis zu so viele höher oder tiefer |
| An Land, Unter Wasser, Auf Wasser, Unter Lava, Auf Lava | Wo es stehen darf: trockener Boden, der Grund oder die Oberfläche von Wasser und Lava |
| Auf Luft | In fester Höhe über dem Boden schwebt es, statt weggelassen zu werden |
| Stößt auf den Grund | Steht es auf Wasser, enden seine Blöcke unter Wasser am Grund |
| Verlängert sein Fundament | Seine untersten Blöcke reichen bis zum Boden hinunter, wo es schweben würde |
| Stößt an | Über dem Boden ersetzt es nur Luft (Alle), Luft, Wasser und Pflanzen (Massiv) oder alles (Keine) |
| Ersetzt unter Tage | Alle seine Blöcke im Boden ersetzen diesen, nur seine festen oder keine (sie füllen nur Luft) |
| Blätter | So wie sie sind, zum Verrotten gebracht oder nie verrottend |
| Geflutet | Durch das Wasser, in dem es steht, oder wie das Objekt sie hat |
| Verbindet Zäune und Scheiben | Seine Zäune, Scheiben, Gitter und Mauern verbinden sich mit ihren Nachbarn darin |
| Als Luft gesetzt | Ein Block davon als Luft geschrieben: ein Hohlraum im Boden |

Die Karte und die 3D-Ansicht zeigen, wo jedes Objekt steht, gedreht und angehoben,
wie seine Regeln es sagen; die Regeln seiner Blöcke (Kollisionen, Blätter, Verbindungen, Luft) sind
Sache des Exports. Objekte ohne eigene Regeln werden Byte für Byte wie bisher exportiert.

## Speichern, Pakete, WorldPainter und Export {#saving-packs-worldpainter-and-export}

- Die Karte speichert jede Ebene, ihre Einstellungen und was gemalt ist, sowie ihre
  kombinierten Ebenen.
- Ein Paket (`.massifpack`) enthält Gelände, Pflanzenebenen und Baumebenen mit
  ihren Einstellungen und ihrem Slot, zum Teilen; was gemalt ist, bleibt in der Karte.
- Eine WorldPainter-`.world` bringt ihre Ebenen als Massif-Ebenen mit: siehe die Tabelle in
  der Anleitung (Ebenen ▸ WorldPainters Ebenen in Massif).
- Eine WorldPainter-`.layer` (eine eigene Ebene, aus ihrem Menü exportiert) kommt
  ebenfalls als Massif-Ebenen herein, experimentell: siehe unten.
- Der Export schreibt den Boden, dann das Biom, die Taschen im Gestein
  unter den Schichten des Bodens, die Bedeckung, die Bäume und dann das Unterholz,
  wobei jeder Block eine Ebene pro Slot enthält.

## WorldPainter-Ebenendateien (experimentell) {#worldpainter-layer-files-experimental}

**WorldPainter-Ebene importieren…** oben im Panel Ebenen liest
`.layer`-Dateien, mehrere auf einmal; sie auf das Fenster zu ziehen, bewirkt dasselbe.
Jede wird zu Ebenen der Karte, nach derselben Zuordnung wie bei einer `.world`, und die
erste erstellte wird zum Malen ausgewählt. Ein Bericht sagt, was aus jeder wurde und
was nicht übernommen wurde.

| WorldPainter-`.layer` | In Massif |
|---|---|
| Plant layer | Ein Bodenbewuchs aus denselben Pflanzen, in denselben Anteilen, nur auf gültigen Blöcken, falls sie das verlangte |
| Custom object layer (Bo2, Schematics, Strukturen) | Eine Objektebene aus ihren Objekten, aus der Datei gelesen, mit ihrem Versatz, ihrer Häufigkeit, Dichte und ihrem Raster, und jedem Attribut jedes Objekts als dessen eigene Regeln (siehe Objekteinstellungen); die Bäume aus WorldPainters Baumpaket als die eigenen des Pakets |
| Ground cover layer | Über das Land gelegt: ein Bodenbewuchs aus ihren Blöcken, so hoch, wie sie dick ist. Anstelle der Oberseite des Landes: ein Gelände aus ihren Blöcken, so tief (in einer `.world` ein Bodenbewuchs auf dem um ebenso viel abgesenkten Boden) |
| Underground pockets layer | Unterirdische Taschen aus denselben Blöcken, ebenso häufig und ebenso groß, zwischen denselben Höhen |
| Combined layer | Eine kombinierte Ebene: ihr Gelände (ein eigenes aus dem mit ihr geschriebenen Material), ihr Biom und die erste Ebene jedes Slots, die sie enthält, mit ihrem Faktor; die anderen, die sie enthält, werden eigene Ebenen |
| Tunnel- und Floating-Ebenen | Nicht übernommen: Massif höhlt Land mit Aushöhlen und Massiv-Niveaus aus und hebt es an |
| Eigene Anmerkungsebenen | Aus einer `.layer`-Datei nicht übernommen; eine `.world` bringt sie als Anmerkungsebenen mit, überlappend, in ihren Paletten |

Ebenfalls nicht übernommen und im Bericht vermerkt: die Entitäten der
Objekte einer Custom object layer (ein Objekt nur aus Luft oder Entitäten ist
leer) und die alte Form ihres Replace with air; Randform und Rauschen eines
Bodenbewuchses; Ackerboden unter Feldfrüchten. Eine
Ebene der Karte wird nie geändert: Eine mit dem Namen einer Ebene der Datei,
aber anderen Einstellungen bleibt, wie sie ist, und die der Datei wird zu einer eigenen Ebene
(„Meadow 2“); eine zweimal importierte Pflanzenebene ist ein einziger Bodenbewuchs.

## Für Entwickler {#for-developers}

- Jeder Slot ist eine Ebene (Plane) der Kachel: `terrain`, `biome`, `cover`, `objects`
  (Bäume), `understory` (Unter den Bäumen), `pockets` (Untergrund), `sizes`
  (Größe) und `annotations` (Notizen); eine Plane enthält 0 für keine oder die
  Nummer der Ebene in der Registry (`TerrainId`, `BiomeId`,
  `Registry::covers`, `Registry::object_layers`, `Registry::pockets`; für
  Anmerkungen 1 bis 15, die Farben von WorldPainter, dann die eigenen der Karte in
  `Registry::annotations`, bis 255, jede mit ihrer Deckkraft). Anmerkungsebenen
  (die eigenen Farben der Karte mit einem Namen) überlappen, deshalb liegen sie nicht in
  der Plane, sondern in den gestapelten Ebenen der Spalte (`Tile::stacked`, Einträge von
  `layer_stack::Kind::Note`); `Tile::notes` liefert jede Anmerkung einer
  Spalte, die der Plane zuerst. Eine Plane wird nur dort geschrieben, wo sie
  etwas enthält, sodass Karten ohne sie unverändert bleiben, und eine Version, die eine Plane
  nicht kennt, behält sie so, wie sie sie gelesen hat.
- Jeder Slot wird mit `ops::paint_plane` gemalt: Der Pinsel, sein Tupfer, die
  Filter und die Auswahl gelten für alle. `History::locks`
  (`registry::Locks::of`, vom Werkzeug gesetzt, bevor es malt) enthält die
  gesperrten Bewüchse, Objektebenen und Taschen-Ebenen; `paint_plane` überspringt eine Spalte, deren
  Ebene in dieser Plane gesperrt ist, beim Malen wie beim Radieren.
- `order` (Bewüchse, Objektebenen, Taschen-Ebenen) ist der Platz einer Ebene in ihrem Abschnitt des
  Panels; `locked` ihre Sperre; `hidden` ihr Auge. Keines davon ändert den
  Export.
- Die Blöcke einer Taschen-Ebene sind die der Registry (`BlockId`), wie die eines Geländes.
  `pockets::Pockets` sagt, welcher Block einer Spalte zu einer Tasche gehört, gleich
  für den Export, die Survival-Prüfung und den Schnitt des Fensters Erze
  (`ores::rock_at` nimmt die Taschen der Spalte), damit sie Block
  für Block übereinstimmen, Erze eingeschlossen.
- `objects::tile_placements` stellt zuerst die Objekte des Slots Bäume und
  danach die des Slots Unter den Bäumen, mit dem Objekt der Größe, die die Größen-Plane
  verlangt (`ObjectLayerDef::pick`); der Export legt die Blöcke des Unterholzes
  nur in Luft, Wasser und Pflanzen.
- Pakete enthalten `CoverDef` (mit `frost` und `lava`), `TerrainDef` und
  `ObjectLayerDef` (mit `understory`).
- `massif_legacy::layer_file::read_layer_file` liest eine `.layer` (gzip, dann
  ein Java-Stream eines `CustomLayer`) mit dem `Converter` des `.world`-Imports
  in eine Kopie der Registry der Karte, stellt jede Ebene der
  Karte wieder her, die die Konvertierung namensgleich ersetzt hat, und gibt zurück, was erstellt
  (`Made`) und was weggelassen wurde (`LeftOut`). Beispiele: `crates/massif-legacy/tests/data/layers`,
  geschrieben von `tools/wp-layers/MakeLayers.java` mit WorldPainters Klassen;
  `MASSIF_WP_LAYERS=<folder>` liest weitere (Objekte von Drittanbietern).
- Eine kombinierte Ebene (`combined::CombinedDef`, in `Registry::combined`)
  enthält `Component`s, eine pro `Part`, mit der Nummer der Ebene in ihrem
  Slot und ihrem Anteil. `CombinedDef::to_paint` liest sie gegen die
  Registry (eine entfernte Ebene wird ausgelassen, eine Baumebene in den Slot gelegt, in dem sie
  jetzt ist), und `ops::paint_parts` malt sie über `paint_plane`, der
  Anteil eine Maske der Spalten, gezogen aus einem Seed des Teils.

## Schritte {#steps}

1. **Slots für Bäume, Größen und den Rest von WorldPainters Ebenen**
   (umgesetzt) – die Slots Bäume und Unter den Bäumen, die Größenmaske und ihr
   Werkzeug, die vier Größen jeder Baumart der Pakete; Höhlen, Tunnel,
   eigene Bodenbewüchse und kombinierte Ebenen aus einer `.world`.
2. **Ein Panel Ebenen und die Sperre** – die Abschnitte nach Slot (Geländemischungen,
   Bodenbewüchse, Bäume und Objekte, Unter den Bäumen, Baumgrößen,
   Anmerkungen), jede Zeile mit ihrem Auge und ihrer Sperre, ein Menü mit
   Einstellungen…, Malen, Umbenennen, Duplizieren, Nach oben und unten verschieben, Sperren, Ausblenden und
   Entfernen, und ein Dialog mit den Einstellungen eines Bewuchses oder einer Baumebene;
   Pinsel überspringen die Blöcke einer gesperrten Ebene (umgesetzt).
3. **Unterirdische Taschen** – der Slot Untergrund und sein Werkzeug, Taschen-Ebenen
   aus beliebigen Blöcken mit ihrem Anteil am Gestein, Größe und Höhen
   (`PocketDef::block_at`, dieselben Blöcke für den Export und jede Zählung),
   und WorldPainters unterirdische Taschen aus einer `.world`.
4. **Kombinierte Ebenen** – eine Ebene, die mehrere auf einmal malt (ein
   Gelände, ein Biom, eine Bedeckung, eine Baumebene, Taschen), jede über ihren eigenen
   Anteil, mit einem eigenen Editor; WorldPainters kombinierte Ebenen
   werden zu einer.
