<!-- source: 87749d897707dacfa4b17f8c3e1d8f35c2f1037b -->
# Von WorldPainter-Skripten umsteigen {#coming-from-worldpainter-scripts}

[← Skripte](scripting.md)

Deine WorldPainter-Skripte laufen in Massif ohne Änderungen: **Datei ▸ Run
Script…** im Editor, `massif-cli script your-script.js arguments…` auf
der Kommandozeile. Diese Seite sagt, was dich erwartet.

## Gleich {#the-same}

- **Die API.** `wp` und seine Operationen, ihre Optionen, ihre Prüfungen und
  ihre Fehlermeldungen sind die von WorldPainter: Ein Skript, das in
  WorldPainter lief, läuft auch hier, und ein Skript mit einem Fehler scheitert mit der
  Meldung, die WorldPainter ausgibt („You forgot to invoke go() on the getLayer()
  operation“). `print(e)` eines Fehlers zeigt dieselben Namen der Java-Exceptions.
- **Die Ergebnisse.** Massif wendet Masken, Filter, Ebenen und Gelände so an wie
  WorldPainter, Spalte für Spalte: Was ein Skript erstellt, ist nach dem
  Export das, was WorldPainter erstellt hätte. Gemessen an
  WorldPainter selbst mit seinen eigenen Testskripten und mit Skripten mit 60 und 600
  Masken: dieselben Höhen, dasselbe Wasser, dieselben Gelände, Biome, derselbe Frost, dieselben Wälder und
  Anmerkungen.
- **Geländenummern.** `applyTerrain(36)`, `toTerrain(0)` und
  `Terrain.VALUES[i]` nummerieren Gelände wie WorldPainters
  [terrain type values](https://www.worldpainter.net/trac/wiki/Scripting/TerrainTypeValues)
  (36 die Strände, 0 Gras).
- **Bilder.** Masken werden gelesen, wie Java sie liest: Eine 1-Bit-Maske ergibt 0 und 1, eine
  Maske mit Palette die Indizes der Palette, eine 16-Bit-Höhenkarte 0 bis
  65,535. `fromLevels(1, 255)` auf einer Schwarz-Weiß-Maske funktioniert wie bisher.
- **Beibehaltene Eigenheiten.** Wo WorldPainter etwas Überraschendes tut, tut Massif
  es auch, damit die Ergebnisse übereinstimmen: `onlyOnLayer(layer).withValue(v)`
  eines Filters behält die Spalten, in denen die Ebene diesen Wert
  *nicht* hat (und `exceptOnLayer(layer).withValue(v)` die,
  in denen sie ihn hat); ein eigenes Gelände, das vor `installCustomTerrain` verwendet wird,
  malt ein leeres Gelände (Massif warnt); eine im Verhältnis eins zu eins aus einer Höhenkarte
  erstellte Karte liegt 0.4375 Blöcke tiefer, so wie WorldPainter sie erstellt.
- **Die Bindungen.** `world`, `dimension`, `arguments`, `argv`, `argc`,
  `params`, `scriptDir`, `print` und der Deskriptor am Anfang des Skripts.

## Anders {#different}

- **Speichern.** `wp.saveWorld(world).toFile('map.world')` schreibt `map.massif`:
  Massif behält sein eigenes Format. Es sagt es, wenn es das tut. Massif öffnet
  `.world`-Dateien (`wp.getWorld().fromFile(…)`) so, wie sein Import es tut.
- **Strände.** WorldPainters Gelände Beaches wird zu Gras mit Flecken aus
  Sand, Kies und Ton, so wie WorldPainter es exportiert: `getTerrainAt()` auf einem
  Strand liefert dieses Gras, diesen Sand, Kies oder Ton, nicht `Terrain.BEACHES`.
- **Wälder mit Teilstärke.** Ein mit halber Stärke gemalter Wald behält
  die Hälfte seiner Spalten, so viele wie bei WorldPainter: Welche Spalten, entscheidet Massif
  selbst (WorldPainter setzt seine Bäume beim Export zufällig).
  Wo sich zwei Wälder überlappen, gewinnt der stärkere, und wo sie gleich
  stark sind, der, den WorldPainter zuerst behält.
- **Aus einer Höhenkarte erstellte Karten.** Höhen, Wasser und die Regeln des Themas sind
  die von WorldPainter (Strände von zwei unter dem Wasser bis eins darüber, dann Gras,
  Permadirt, Steinmischung und tiefer Schnee nach Höhe, Frost weit oben); wo
  WorldPainter die Bänder dazwischen mit einem Rauschen verwackelt, das es zufällig
  initialisiert, verwendet Massif sein eigenes Rauschen, sodass sich die Ränder dieser Bänder
  von einem WorldPainter-Lauf zum nächsten genauso unterscheiden wie von Massif. Eine skalierte Höhenkarte
  wird bilinear gelesen (WorldPainter bikubisch).
- **Dateien.** Ein Skript darf nur Dateien in seinem Ordner verwenden, die, die es bekommt,
  und Minecrafts saves; siehe [Worauf ein Skript zugreifen darf](scripting.md#what-a-script-may-touch).
- **Rückgängig.** Im Editor ist ein ganzer Lauf ein Rückgängig-Schritt.
- **Geschwindigkeit.** Hunderte von Masken brauchen Sekunden: 600 Masken auf einer 4096²-Karte, 8 s
  gegenüber 6 Minuten.

## Noch nicht {#not-yet}

Diese halten das Skript mit „… is not supported yet“ an:

- `wp.mergeWorld()` (auch in WorldPainter ein TODO);
- die Deckendimensionen (`applyToSurfaceCeiling()` und Ähnliches);
- `onlyOnAutoBiome(id)` und `exceptOnAutoBiome(id)` (Massif legt die
  automatischen Biome beim Export fest);
- die Ebene Resources (Massif verteilt seine Erze über die ganze Karte: Bearbeiten ▸
  Erze), Half Blocks und WorldPainters Ebene River (Massifs Flüsse:
  Bearbeiten ▸ Ganze Karte ▸ Flüsse);
- andere Java-Klassen als die, die Skripte für Karten verwenden (`java.io.File`,
  `java.util.*`…): Nimm die eigenen von JavaScript (`Math`, Arrays, `JSON`);
- ein paar Aufrufe von `dimension` und `world`, die Skripte selten machen
  (`getLayersAt`, `getMixedMaterial`…).

Populate und Read Only bewirken in Massif nichts, da es fertige Chunks schreibt:
Es sagt das einmal.

## Weiterführendes {#going-further}

Neue Skripte schreibst du am besten für [Massifs eigene API, in Lua](scripting.md#massifs-own-api-in-lua):
Sie liest und schreibt Rechtecke von Spalten auf einmal, malt Masken in Massifs
eigenen Begriffen (seinen Geländen, Ebenen und Biomen, nach Namen), führt die Durchgänge von Bearbeiten ▸ Ganze Karte
aus und ist die API, mit der Massifs Plugins geschrieben werden.
