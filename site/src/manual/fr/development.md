<!-- source: 20640fa4d89d5915709821e940af5d59f3c76a3a -->
# Développement {#development}

[← Retour au README](../README.md)

Compiler Massif, ses tests, et vérifier un export dans le jeu lui-même. Les
crates sont listées dans le [README](../README.md#project-layout).

## Compiler {#building}

Massif a besoin d'une chaîne d'outils Rust. La version exacte est fixée dans
`rust-toolchain.toml` et `rustup` l'installe automatiquement.

```bash
cargo run --release -p massif-app
```

Sur un Mac, `tools/install-macos.sh` le compile et installe **Massif.app**
dans Applications (ou le dossier indiqué), à ouvrir comme n'importe quelle
autre application ; relancez-le après avoir récupéré des modifications pour
la mettre à jour.

## Tester {#testing}

```bash
cargo test --workspace
```

Deux variables d'environnement activent les tests plus lourds :

- `MASSIF_SNAPSHOT_DIR=<folder>` fait le rendu de toute la fenêtre hors écran
  (avec egui_kittest et wgpu), la carte, la vue 3D, les panneaux de
  pinceaux, les boîtes de dialogue, le graphe de terrain et sa vue (une lune
  criblée de cratères, un canyon désertique, des sommets enneigés sous les
  nuages, chaque modèle) et les vrais blocs, dans des fichiers PNG de ce
  dossier, et pilote l'éditeur avec des traits de souris simulés, de la
  sculpture 3D, le découpage de zones, la conversion d'un graphe de terrain
  vers la carte et la peinture d'un vrai bloc. Les vrais blocs ne sont testés
  que lorsqu'une installation de Minecraft est trouvée.
- `MASSIF_WORLD_SAMPLES=<file.world>` importe aussi un vrai monde
  WorldPainter par l'éditeur, en fait le rendu entier dans la vue 3D et
  mesure ce que cela coûte.
- `MASSIF_RIVER_WORLD=<world.massif>` (avec `MASSIF_SNAPSHOT_DIR`) lance les
  rivières sur une vraie carte comme le fait un utilisateur — le modèle
  Rivières sur cette carte, une rivière tracée des montagnes à la mer, une
  autre lâchée depuis une source — et en fait le rendu vu du dessus et en 3D.
- `MASSIF_CONQUEST_DIR=<instance>` lit Conquest Reforged depuis sa propre
  instance (ou la meilleure d'un dossier d'instances, comme le dossier
  `Instances` de CurseForge) : chaque bloc avec ses textures, ses états
  tournés et mis en miroir comparés à sa liste pour WorldPainter, un export
  pour 1.20.1 relu et vérifié contre chaque état que le jeu enregistre, et
  l'application de bout en bout (`Use` dans le panneau Blocs, une carte
  peinte, les choix de l'export). `MASSIF_CONQUEST_WORLD=<folder>` garde
  cette carte et son monde ; `MASSIF_CONQUEST_CHECK=<world>` vérifie de la
  même façon un autre monde exporté ; `MASSIF_CONQUEST_JAR=<jar>` fait le
  rendu du pinceau dégradé avec ses blocs.
- `MASSIF_INSTANCES_DIR=<folder>` : dans les tests, les instances que
  propose le panneau Blocs sont seulement celles de ce dossier (sinon de
  `MASSIF_CONQUEST_DIR`), jamais ce que l'ordinateur qui fait tourner les
  tests a installé.
- Les profils de mods (`crates/massif-core/assets/mods/<namespace>/`, voir
  son README) sont des données : le nom d'un mod, la version du jeu pour
  laquelle il est fait et une palette facultative. `build.rs` embarque
  chaque dossier trouvé ; aucun mod n'est nommé dans le code hors des tests.
- `MASSIF_MOD_JARS=<jar;jar…>` lit les jars de mods par-dessus la version du
  jeu pour laquelle chacun est fait : chaque fichier de bloc donne un bloc,
  presque tous avec leurs textures, et il affiche combien sont visibles au
  départ et le nombre de chaque famille.
- `MASSIF_VANILLA_WORLDS=<folder>` compare le level.dat de Massif avec ceux
  que le jeu lui-même y a enregistrés (un dossier saves, une instance, un
  dossier d'instances, ou `auto` pour celui du launcher officiel et chaque
  instance). Ces tests lisent le jeu du joueur lui-même, ils ne tournent donc
  que sur demande.
- `MASSIF_GRAPH_BUILD=<samples>` chronomètre une construction complète du
  graphe de départ (lancez-le avec `--release`), et avec
  `MASSIF_GRAPH_APPLY=1` son écriture sur une carte d'autant de blocs ;
  `MASSIF_GRAPH_TEMPLATE=<word>` chronomètre plutôt un modèle (`floating`,
  `karst`…).

## Performances {#performance}

L'enregistreur de performances (`crates/massif-app/src/perf.rs`) prend les
scopes de la crate `profiling` : ceux d'egui, d'eframe et de wgpu, et ceux de
Massif (`profiling::scope!("map view")` ; `massif-core` en a aussi). Massif
active son backend `profile-with-tracing` et installe au démarrage un petit
subscriber `tracing` qui répond « pas maintenant » à chaque scope tant
qu'aucun enregistrement n'est en cours (une lecture atomique par scope ;
`scopes_cost_nothing_while_off` vérifie que cela reste sous 200 ns). Un
nouveau scope de Massif apparaît de lui-même dans les enregistrements ;
donnez-lui un nom court, et l'un de `Recording::COLUMNS` s'il doit avoir une
colonne dans `frames.csv`.

Deux tests pilotent toute l'application hors écran avec l'enregistreur actif
(lancez-les avec `--release -- --nocapture`) :

- `MASSIF_PROFILE=1 cargo test --release -p massif-app profile_a_session` :
  une carte (`MASSIF_MOVE_WORLD=<.massif>`, sinon une de
  `MASSIF_PROFILE_TILES`² tuiles, 32 par défaut : 4 096 blocs de côté) dans
  l'espace de travail Disposition avec un Diorama et une Vue 3D flottante ;
  puis immobile, déplacée, zoomée, un grand pinceau
  (`MASSIF_PROFILE_RADIUS`, 100 blocs) qui élève puis peint, une image de
  référence de 4 096 × 3 072 ajoutée et déplacée. Chaque étape affiche ses
  images, son temps processeur et où est passé le temps de l'interface ;
  `MASSIF_PROFILE_STAGES=raise,paint` n'enregistre que celles-là,
  `MASSIF_PROFILE_PLAIN=1` garde l'espace de travail tel quel, et
  `MASSIF_PROFILE_OUT=<folder>` garde l'enregistrement de chaque étape sous
  forme de zip.
- `MASSIF_REPLAY=<recording .zip or folder> MASSIF_REPLAY_MAP=<.massif>
  cargo test --release -p massif-app replay_a_recording` : l'enregistrement
  d'un utilisateur rejoué sur une carte, dans ses espaces de travail, sa
  taille de fenêtre et ses pixels par point, image par image, avec ses
  entrées et son outil en main ; les images sont chronométrées comme
  l'enregistreur les chronomètre. Les fenêtres propres des panneaux
  flottants y sont dessinées dans la fenêtre, et seules les entrées de la
  fenêtre principale sont rejouées.

La machine est partagée : comparez le temps processeur, le meilleur de
plusieurs exécutions, et lancez les binaires d'avant et d'après une
modification l'un après l'autre.

## Dans le jeu lui-même {#in-the-game-itself}

`tools/minecraft_check.py` vérifie un export dans Minecraft : il exporte un
monde pour une version, lance dessus le serveur propre à cette version sans
fenêtre (le jeu installé sur l'ordinateur : son jar client, ses
bibliothèques et son Java), et fait confirmer par le jeu, colonne par
colonne, ce que `massif-cli probe` dit y avoir écrit — le bloc du dessus,
l'eau au-dessus, le biome — puis indique ce qui correspond, ce qui ne
correspond pas et toute erreur que le jeu a notée en lisant les chunks.
Lancer un serveur suppose d'accepter l'EULA de Mojang : il n'en lance un
qu'avec `--accept-eula`.

```bash
tools/minecraft_check.py --world my.massif --version 1.21.11 --minecraft "<game folder>" --accept-eula
```

### Des chunks au format propre à chaque version {#chunks-in-each-versions-own-format}

À partir de 1.18.2, chaque chunk porte la data version de la version pour
laquelle il est exporté, et ne contient que des blocs et des biomes que
cette version possède, sous leurs noms (`massif_anvil::version` :
`blocks.txt` date chaque bloc de 1.18.2 à 26.3, lu dans
`assets/minecraft/blockstates` des jars clients et dans les pages de
versions du wiki ; les renommages viennent des data fixers du jeu). Le jeu
charge alors les chunks sans les mettre à niveau. Pour lister les blocs ou
les biomes d'une version installée :

```bash
unzip -Z1 "<versions folder>/1.21.11/1.21.11.jar" 'assets/minecraft/blockstates/*' | sed 's#.*/##;s#\.json##'
```

`chunks_are_each_versions_own` (dans `crates/massif-anvil/tests/export.rs`)
exporte une carte de blocs et de biomes ajoutés ou renommés depuis 1.18.2
pour chaque version de 1.18.2 à 26.3, relit chaque chunk avec `fastnbt` et
`fastanvil`, et vérifie sa data version, son statut, ses clés, et que chaque
bloc et chaque biome est l'un de ceux que la version possède, sous le nom
qu'elle lui donne.

`level.dat` et les données sauvegardées sont aussi propres à la version
(`massif_anvil::level_dat`) : ce qui a changé depuis 1.18.2 a été lu dans
les data fixers du jeu dans le jar de 26.3, qui convertissent un monde plus
ancien en plus récent et disent donc exactement ce que chaque version écrit
(`LegacyWorldBorderFix`, `WorldSpawnDataFix`, `WorldBorderWarningTimeFix`,
`LevelDatDifficultyFix`, `DayTimeToClockFix`, `LevelDatToSavedDataFileFix`,
`DimensionStorageFileFix`), et dans ses codecs. Depuis 26.1, le jar n'est
pas obfusqué, si bien que les noms se lisent en clair dans les pools de
constantes de ses classes ; `javap` de Java 8 ne sait pas les lire, un court
script sur les fichiers de classe le peut. `each_version_gets_its_own_level_dat`
vérifie chaque version de 1.19 à 26.3 champ par champ, et
`older_versions_keep_their_bytes` que `level.dat` jusqu'à 1.18.2 est
toujours ce qu'écrivait Massif 0.6. 26.3 a aussi renommé les clés d'un état
de bloc dans les palettes des chunks (`id` et `properties`,
`BlockStateFieldNamesFix`), ce que donne `Target::state_keys`.

Pour en vérifier un à la main dans le jeu :

1. Exportez une carte pour la version (une petite, ou **Export de test**),
   avec des cerisiers ou des chênes pâles, de l'herbe courte et une
   cerisaie.
2. Ouvrez le monde dans cette version de Minecraft. Il doit s'ouvrir
   aussitôt, sans proposer de faire une sauvegarde (le jeu le demande pour un
   monde qu'il doit convertir).
3. Dans le jeu, F3 affiche le biome sous le joueur ; les blocs doivent être
   ceux que la version possède.
4. Quittez, et cherchez dans `logs/latest.log` du dossier du jeu des lignes
   contenant `Recoverable errors when loading section`,
   `Unknown registry key`, `Failed to read` ou `Couldn't load chunk` : il ne
   doit y en avoir aucune.
