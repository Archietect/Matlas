<!-- source: 20640fa4d89d5915709821e940af5d59f3c76a3a -->
# Entwicklung {#development}

[← Zurück zur README](../README.md)

Massif bauen, seine Tests, und einen Export im Spiel selbst prüfen. Die
Crates sind in der [README](../README.md#project-layout) aufgeführt.

## Bauen {#building}

Massif braucht eine Rust-Toolchain. Die genaue Version ist in
`rust-toolchain.toml` festgelegt, und `rustup` installiert sie automatisch.

```bash
cargo run --release -p massif-app
```

Auf einem Mac baut `tools/install-macos.sh` die App und installiert
**Massif.app** unter „Programme“ (oder im angegebenen Ordner), sodass du sie
wie jede andere App öffnen kannst; führe es nach dem Holen neuer Änderungen
erneut aus, um sie zu aktualisieren.

## Testen {#testing}

```bash
cargo test --workspace
```

Zwei Umgebungsvariablen schalten die aufwendigeren Tests ein:

- `MASSIF_SNAPSHOT_DIR=<folder>` rendert das ganze Fenster offscreen (mit
  egui_kittest und wgpu) – die Karte, die 3D-Ansicht, die Pinselpanels, die
  Dialoge, den Geländegraphen und sein Ansichtsfenster (ein verkraterter Mond, ein
  Wüstencanyon, verschneite Gipfel unter Wolken, jede Vorlage) und die echten Blöcke – als PNG-Dateien in diesen Ordner, und
  steuert den Editor mit simulierten Mausstrichen, 3D-Formen, dem Teilen
  von Bereichen, dem Übertragen eines Geländegraphen auf die Karte und dem Malen eines echten
  Blocks. Die echten
  Blöcke werden nur getestet, wenn eine Minecraft-Installation gefunden wird.
- `MASSIF_WORLD_SAMPLES=<file.world>` importiert außerdem eine echte WorldPainter-Welt
  über den Editor, rendert sie vollständig in der 3D-Ansicht und misst, was das
  kostet.
- `MASSIF_RIVER_WORLD=<world.massif>` (mit `MASSIF_SNAPSHOT_DIR`) lässt die
  Flüsse auf einer echten Karte laufen, wie es ein Nutzer tut – die Vorlage „Rivers on this map“,
  ein Fluss, der von den Bergen bis zum Meer angelegt wird, ein anderer, der an einer Quelle losgelassen wird – und rendert
  sie von oben und in 3D.
- `MASSIF_CONQUEST_DIR=<instance>` liest Conquest Reforged aus seiner eigenen
  Instanz (oder der besten aus einem Ordner von Instanzen, etwa CurseForges
  `Instances`): jeden Block mit seinen Texturen, seine Zustände gedreht und
  gespiegelt gegen seine Liste für WorldPainter, einen Export für 1.20.1, der
  zurückgelesen und gegen jeden Zustand geprüft wird, den das Spiel registriert, und die App
  von Anfang bis Ende (`Use` im Blöcke-Panel, eine bemalte Karte, die
  Auswahl des Exports). `MASSIF_CONQUEST_WORLD=<folder>` behält diese Karte und ihre Welt;
  `MASSIF_CONQUEST_CHECK=<world>` prüft eine andere exportierte Welt auf dieselbe
  Weise; `MASSIF_CONQUEST_JAR=<jar>` rendert den Verlaufspinsel mit seinen
  Blöcken.
- `MASSIF_INSTANCES_DIR=<folder>`: In Tests sind die Instanzen, die das Blöcke-Panel
  anbietet, nur die dieses Ordners (sonst die von `MASSIF_CONQUEST_DIR`), niemals
  das, was auf dem Computer installiert ist, auf dem die Tests laufen.
- Mod-Profile (`crates/massif-core/assets/mods/<namespace>/`, siehe dessen
  README) sind Daten: der Name eines Mods, die Version des Spiels, für die er gemacht ist, und
  eine optionale Palette. `build.rs` bündelt jeden gefundenen Ordner; außerhalb der Tests wird
  im Code kein Mod genannt.
- `MASSIF_MOD_JARS=<jar;jar…>` liest die Jars von Mods über der Version des Spiels,
  für die jeder gemacht ist: Jede Block-Datei ergibt einen Block, fast alle mit ihren
  Texturen, und es gibt aus, wie viele anfangs angezeigt werden, und die Anzahl jeder Familie.
- `MASSIF_VANILLA_WORLDS=<folder>` vergleicht Massifs level.dat mit denen,
  die das Spiel selbst dort gespeichert hat (ein saves-Ordner, eine Instanz, ein Ordner von
  Instanzen oder `auto` für die des offiziellen Launchers und jede Instanz).
  Diese lesen das eigene Spiel des Spielers und laufen daher nur auf Anfrage.
- `MASSIF_GRAPH_BUILD=<samples>` misst die Zeit eines vollständigen Aufbaus des Startgraphen
  (führe ihn mit `--release` aus), und mit `MASSIF_GRAPH_APPLY=1` sein Schreiben auf
  eine Karte von ebenso vielen Blöcken; `MASSIF_GRAPH_TEMPLATE=<word>` misst stattdessen eine Vorlage
  (`floating`, `karst`…).

## Leistung {#performance}

Der Leistungsrekorder (`crates/massif-app/src/perf.rs`) nimmt die Scopes
des Crates `profiling` auf: die von egui, eframe und wgpu selbst, und die von Massif
(`profiling::scope!("map view")`; `massif-core` hat auch einige). Massif schaltet
sein Backend `profile-with-tracing` ein und installiert beim Start einen kleinen `tracing`-Subscriber,
der jedem Scope „jetzt nicht“ antwortet, bis eine Aufzeichnung
läuft (ein atomarer Ladevorgang pro Scope; `scopes_cost_nothing_while_off` prüft, dass es
unter 200 ns bleibt). Ein neuer Scope von Massif erscheint von selbst in Aufzeichnungen;
gib ihm einen kurzen Namen und einen von `Recording::COLUMNS`, wenn er eine
Spalte in `frames.csv` bekommen soll.

Zwei Tests steuern die ganze App offscreen bei eingeschaltetem Rekorder (führe sie mit
`--release -- --nocapture` aus):

- `MASSIF_PROFILE=1 cargo test --release -p massif-app profile_a_session`: eine
  Karte (`MASSIF_MOVE_WORLD=<.massif>`, sonst eine aus `MASSIF_PROFILE_TILES`²
  Kacheln, standardmäßig 32: 4.096 Blöcke pro Seite) im Arbeitsbereich Layout mit einem
  Diorama und einer schwebenden 3D-Ansicht; dann ruhend, verschoben, gezoomt, ein großer Pinsel
  (`MASSIF_PROFILE_RADIUS`, 100 Blöcke), der anhebt und dann malt, ein
  Referenzbild von 4.096 × 3.072, hinzugefügt und gezogen. Jede Phase gibt ihre
  Bilder, ihre Prozessorzeit und aus, wohin die Zeit der Oberfläche ging;
  `MASSIF_PROFILE_STAGES=raise,paint` zeichnet nur diese auf,
  `MASSIF_PROFILE_PLAIN=1` lässt den Arbeitsbereich, wie er ist, und
  `MASSIF_PROFILE_OUT=<folder>` behält die Aufzeichnung jeder Phase als Zip.
- `MASSIF_REPLAY=<recording .zip or folder> MASSIF_REPLAY_MAP=<.massif>
  cargo test --release -p massif-app replay_a_recording`: die
  Aufzeichnung eines Nutzers, auf einer Karte abgespielt, in ihren Arbeitsbereichen, Fenstergröße und Pixeln
  pro Punkt, Bild für Bild, mit ihren Eingaben und dem Werkzeug in der Hand; die Bilder werden
  so gemessen, wie der Rekorder sie misst. Die eigenen Fenster schwebender Panels werden dort
  innerhalb des Fensters gezeichnet, und nur die Eingaben des Hauptfensters werden abgespielt.

Die Maschine wird geteilt: Vergleiche die Prozessorzeit, das Beste aus mehreren Läufen, und
führe die Programme vor und nach einer Änderung direkt nacheinander aus.

## Im Spiel selbst {#in-the-game-itself}

`tools/minecraft_check.py` prüft einen Export in Minecraft: Es exportiert eine
Welt für eine Version, startet darauf den eigenen Server dieser Version ohne
Fenster (das auf dem Computer installierte Spiel: seine Client-Jar, Bibliotheken und
Java) und lässt das Spiel Spalte für Spalte bestätigen, was
`massif-cli probe` dort als geschrieben meldet – den obersten Block, das Wasser darüber,
das Biom –, und berichtet dann, was übereinstimmt, was nicht, und jeden Fehler, den das
Spiel beim Lesen der Chunks protokolliert hat. Einen Server zu betreiben heißt, Mojangs
EULA zu akzeptieren: Es startet einen nur mit `--accept-eula`.

```bash
tools/minecraft_check.py --world my.massif --version 1.21.11 --minecraft "<game folder>" --accept-eula
```

### Chunks im eigenen Format jeder Version {#chunks-in-each-versions-own-format}

Ab 1.18.2 trägt jeder Chunk die Datenversion der Version, für die
exportiert wurde, und enthält nur Blöcke und Biome, die diese Version hat, unter ihren
Namen (`massif_anvil::version`: `blocks.txt` datiert jeden Block von 1.18.2
bis 26.3, gelesen aus `assets/minecraft/blockstates` der Client-Jars und den
Versionsseiten des Wikis; Umbenennungen stammen aus den Data Fixern des Spiels). Das Spiel
lädt die Chunks dann, ohne sie zu aktualisieren. Um die Blöcke oder Biome
einer installierten Version aufzulisten:

```bash
unzip -Z1 "<versions folder>/1.21.11/1.21.11.jar" 'assets/minecraft/blockstates/*' | sed 's#.*/##;s#\.json##'
```

`chunks_are_each_versions_own` (in `crates/massif-anvil/tests/export.rs`)
exportiert eine Karte mit Blöcken und Biomen, die seit 1.18.2 hinzugefügt oder umbenannt wurden, für jede
Version von 1.18.2 bis 26.3, liest jeden Chunk mit `fastnbt` und
`fastanvil` zurück und prüft seine Datenversion, seinen Status, seine Schlüssel und dass jeder Block
und jedes Biom eines ist, das die Version hat, so wie sie es benennt.

`level.dat` und die gespeicherten Daten sind ebenfalls die der jeweiligen Version
(`massif_anvil::level_dat`): Was sich seit 1.18.2 geändert hat, wurde aus den
Data Fixern des Spiels in der Jar von 26.3 gelesen, die eine ältere Welt in die neuere
umwandeln und so genau sagen, was jede Version schreibt (`LegacyWorldBorderFix`,
`WorldSpawnDataFix`, `WorldBorderWarningTimeFix`, `LevelDatDifficultyFix`,
`DayTimeToClockFix`, `LevelDatToSavedDataFileFix`,
`DimensionStorageFileFix`), und aus ihren Codecs. Seit 26.1 ist die Jar nicht
obfuskiert, sodass sich die Namen direkt aus den Konstantenpools ihrer Klassen lesen lassen;
`javap` aus Java 8 kann sie nicht lesen, ein kurzes Skript über die Klassendateien
schon. `each_version_gets_its_own_level_dat` prüft jede Version von 1.19 bis
26.3 Feld für Feld, und `older_versions_keep_their_bytes`, dass
`level.dat` bis 1.18.2 noch das ist, was Massif 0.6 geschrieben hat. 26.3 hat außerdem
die Schlüssel eines Blockzustands in den Paletten der Chunks umbenannt (`id` und `properties`,
`BlockStateFieldNamesFix`), die `Target::state_keys` liefert.

Um einen im Spiel von Hand zu prüfen:

1. Exportiere eine Karte für die Version (eine kleine, oder **Testexport**), mit
   Kirsch- oder Blasseichenbäumen, kurzem Gras und einem Kirschhain darin.
2. Öffne die Welt in dieser Version von Minecraft. Sie sollte sofort öffnen,
   ohne nach einer Sicherungskopie zu fragen (danach fragt das Spiel bei einer Welt, die es
   konvertieren muss).
3. Im Spiel zeigt F3 das Biom unter dem Spieler; die Blöcke sollten
   die sein, die die Version hat.
4. Beende das Spiel und suche in `logs/latest.log` des Spielordners nach Zeilen mit
   `Recoverable errors when loading section`, `Unknown registry key`,
   `Failed to read` oder `Couldn't load chunk`: Es sollte keine geben.
