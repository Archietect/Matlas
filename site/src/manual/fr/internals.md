<!-- source: 8fa0ee2a84d821729b5558bd6b0d21d680441560 -->
# Comment fonctionne Massif {#how-massif-works}

[← Retour au README](../README.md)

Le modèle du monde, les volumes sculptés, le format `.massif`, l'import
WorldPainter, l'export Minecraft, la vue 3D et les très grandes cartes.

## Le modèle du monde {#the-world-model}

Chaque niveau d'une dimension est une grille clairsemée de tuiles de 128 × 128 colonnes.
Chaque colonne stocke une hauteur du dessus (au 1/256 de bloc), une hauteur du dessous pour les
niveaux en dalle, un terrain, un niveau de fluide, un biome, une couverture du sol et une couche
d'objets. Composer les niveaux d'une colonne
donne une courte liste de tranches pleines le long de Y, qui est un codage par plages de
la colonne : l'exporteur transforme les tranches en blocs, la vue 3D en faces, et la
carte affiche celle du dessus.

Chaque plan d'une tuile est uniforme (aucune allocation), codé par plages (flux
séparés, recherche en O(log n) sans décompression) ou dense, et il est recompacté
après les modifications. Les tuiles sont soit *chaudes* (décodées et modifiables), soit *froides*
(un seul bloc compressé, les octets exacts que stocke le fichier) ; seules les tuiles
touchées récemment restent décodées. Une carte de montagnes de 16 000 × 16 000 se génère en 5,6 s, occupe
182 Mo sur le disque (0,74 octet par colonne), et l'outil qui la génère et l'enregistre
monte au plus à 236 Mo de mémoire.

## Volumes sculptés {#sculpted-volumes}

Là où vous sculptez en 3D, la dimension garde un chunk de 16³ densités (0–255,
plein à partir de 128) qui remplace ce que composent les niveaux dans ce cube. Un nouveau
chunk part d'une copie exacte de la composition, avec la hauteur fractionnaire de la
surface comme densité des blocs du dessus — et relue à partir d'eux, au
1/255 de bloc près —, si bien que sculpter ne change jamais rien hors du pinceau. Les chunks sont partagés en copie sur écriture, ce qui rend l'annulation peu coûteuse.
Chaque bloc sculpté peut garder un terrain à lui : la matière poussée vers l'extérieur (une
corniche extrudée, un surplomb, une bosse) prend le terrain des blocs d'où elle a été
poussée, si bien qu'un mur de sable donne une corniche de sable, tandis que le sol laissé dessous
garde le sien — rien n'est étiré depuis le sol. En 3D, **Peindre**
repeint aussi la matière sculptée, tout comme peindre le terrain sur la carte
(Peindre le terrain, le pinceau Dégradé, Peinture auto) : la matière sculptée au-dessus
des colonnes peintes les suit de nouveau, si bien que la peinture s'y voit. La matière qui ne garde pas de terrain à elle
suit la colonne : le terrain de sa surface là où elle est à l'air libre,
de la roche sous autre chose.

## Le format `.massif` {#the-massif-format}

Petit-boutiste et conçu pour l'accès aléatoire :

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

Chaque tuile et chaque section a sa propre somme de contrôle. Les types de section et les plans
de tuile inconnus sont ignorés, si bien que le format peut évoluer sans casser les anciens fichiers ni
les anciens lecteurs. L'enregistrement est atomique (un fichier temporaire renommé par-dessus la cible).

## Import WorldPainter {#worldpainter-import}

Un fichier `.world` est un flux gzip (dont l'en-tête porte une miniature JPEG)
contenant un `ObjectOutputStream` Java d'un `World2`. Massif le lit avec sa
propre implémentation du protocole de sérialisation Java et convertit les tuiles en
parallèle à mesure qu'elles sont lues. Les hauteurs, les terrains (les terrains personnalisés sont reconstruits
à partir de leurs matériaux mélangés), l'eau, les biomes peints, le Nether et l'End,
la graine, le point d'apparition et les limites de construction (les mondes que WorldPainter a faits plus hauts que le
jeu, jusqu'à 2032 blocs, gardent leur hauteur) sont importés. Les
Beaches (et Bare Beaches) de WorldPainter arrivent comme il les dessine — de l'herbe avec des taches de
sable et de gravier, grandes, et d'argile, petites, issues d'un bruit à ses propres
échelles — plutôt que du sable partout. Les couches (arbres, végétation, givre,
grottes…), la lave et le plafond, le sol des grottes et les dimensions flottantes ne le sont pas
encore ; le rapport d'import liste ce qui a été laissé de côté.

## Export Minecraft {#minecraft-export}

L'exporteur écrit `region/r.X.Z.mca` et `level.dat` pour une version du
jeu. Les blocs d'un chunk sont calculés une seule fois, puis stockés comme
le fait cette version :

| Versions | Chunks |
|---|---|
| 1.7.10 – 1.12.2 | Blocs numérotés (un identifiant et quatre bits de données), un biome par colonne, la lumière du ciel calculée ; 256 blocs de haut |
| 1.14 – 1.15 | Une palette d'états de bloc nommés par section, indices empaquetés bout à bout ; biomes numérotés, en cellules de 4 × 4 × 4 à partir de 1.15 |
| 1.16 – 1.17 | Pareil, les indices ne chevauchant plus deux longs |
| 1.18 – 26.3 et suivantes | La disposition actuelle : palettes de blocs et de biomes, de −64 à 320, ou la hauteur propre de la carte |

Les blocs et biomes qu'une version n'a pas encore deviennent le plus proche qu'elle a
(l'ardoise des abîmes est de la pierre avant 1.17, la mousse de l'herbe, la boue de la terre stérile…).
Les couvertures du sol poussent sur le dessus de chaque colonne, après ses blocs et son
eau : dans l'air au-dessus d'un sol sec, dans l'eau pour celles qui y poussent,
sur de la terre seulement pour celles qui en ont besoin, là où la plante entière a la place. Ensuite
les objets qui débordent dans le chunk, depuis sa tuile ou les suivantes, y sont
posés dans un ordre fixe, si bien que là où deux se rencontrent, le même l'emporte des
deux côtés d'une limite de chunk.
Les versions plus récentes que la liste intégrée sont prises dans le jeu lui-même quand
il est installé (son jar indique quelle version de données il écrit). `level.dat`
garde la forme de 1.18.2 pour toutes les versions ultérieures, qui le mettent à
jour en ouvrant le monde ; 1.13 est laissée de côté (elle éclaire les chunks d'une manière
bien à elle). Les régions sont construites en parallèle (4 096 chunks en 0,15 s).
Autour de la carte, Minecraft génère soit un terrain vanilla à partir de la graine du monde,
soit rien. Une carte plus haute (ou plus profonde) que les −64 à 320 du jeu reçoit
ses sections jusqu'à son sommet et un pack de données, `massif_build_limits`, activé
dans `level.dat`, qui donne cette hauteur à l'Overworld (Minecraft autorise de −2032
à 2032 ; le format du pack de données suit la version). Les tests relisent les régions de chaque époque avec un
lecteur Anvil indépendant et comparent les blocs avec le modèle.

## La vue 3D {#the-3d-view}

La plupart des colonnes d'une carte sont une seule tranche de sol posée au fond du monde : un
champ de hauteurs. La vue les garde dans des textures GPU, des pages de 1024 × 1024
colonnes contenant la hauteur et les couleurs de chaque colonne sur 4 octets, avec une
pyramide de maxima (la colonne la plus haute de chaque carré de 2 × 2, 4 × 4…). Un lanceur de rayons dans
le fragment shader descend la pyramide, en sautant l'air au-dessus du
sol, et s'arrête sur une colonne, ou sur un carré plus petit qu'un pixel : toute la
carte est dessinée bloc par bloc à n'importe quelle distance, sans niveau de détail ni
« distance de vue ». Les autres colonnes (surplombs, îles flottantes, grottes ouvertes
sur le côté) et l'eau sont maillées par tuile, les faces de même hauteur
et de même couleur fusionnées en instances de 12 octets ; le lanceur de rayons et les maillages partagent le
tampon de profondeur. Les tuiles ne sont reconstruites que là où le monde a changé, les plus proches d'abord.

Sur un monde WorldPainter montagneux de 100 Mo et de 6 144 × 6 144 blocs, toute la
carte est construite en une seconde environ et occupe 176 Mo de mémoire GPU ; la mailler
à la place aurait demandé quelque 58 millions de faces.

La vue joueur de la Sculpture 3D dessine l'aspect du jeu (`textures.rs`). Chaque
face et chaque colonne tracée dit aussi de quoi elle est faite : un *matériau*,
l'indice de bloc du registre, ou après eux une entrée de la palette d'un objet ;
la paire de couleurs d'une colonne nomme son bloc du dessus et sa terre, et l'octet
du haut libre d'une colonne empaquetée contient la profondeur d'eau au-dessus d'elle. À partir du jar
client que lit le panneau Blocs, un atlas rassemble les textures de chaque matériau
(dessus, côté et dessous, l'axe d'une bûche) dans un seul tableau 16 × 16 avec ses niveaux
de détail, et les shaders l'échantillonnent selon la direction et la hauteur de la face
(la roche sous la terre devient de l'ardoise des abîmes sous y 0). Ils l'éclairent comme
le fait le jeu — son ombrage par face dans son gamma, les coins de l'éclairage
adouci à partir des huit colonnes autour, un niveau de lumière par bloc sous l'eau —
et dessinent son ciel, son soleil carré, ses nuages (le `clouds.png` du jar, épais de quatre blocs
à y 192, traversés cellule par cellule) et son brouillard. Les blocs du pinceau et le
bloc visé sont aussi marqués dans les shaders, bloc par bloc. L'aspect du jeu
coûte environ 0,4 ms par image en 1 600 × 1 000 sur un M4 (2,3 ms → 2,7).

L'aspect propre des vues (la Vue 3D et la Sculpture 3D, Terrain) échantillonne le même
atlas, avec sa propre lumière, et l'ombrage aux coins de l'éclairage adouci du
jeu. Chaque aspect est un shader à part — couleurs unies, texturé, celui du
jeu — si bien que Bas ne paie rien pour des textures qu'il ne dessine pas. Un dessus
prend la teinte de ce qui pousse dessus : le dessus de la paire de couleurs par-dessus la couleur
nue du bloc, et pour les faces maillées la couleur de la face par-dessus celle du matériau
(une table à côté de l'atlas). Au loin, un carré de la pyramide de maxima plus petit
qu'un pixel prend la moyenne des textures de ses colonnes (leur dernier niveau de
détail, ce vers quoi une texture s'estompe de près), si bien que le sol proche et
le lointain se rejoignent sans couture. Sur une carte de 16 384 × 16 384 blocs en
2 560 × 1 440 (M4, meilleur de 12), les textures coûtent de 0,5 à 1,9 ms par image pendant que
la vue bouge (Moyen 5,2–6,4 → 5,7–7,5 ms, Haut 11,0–14,2 → 12,9–16,2),
et de 1 à 4 ms sur l'image dessinée une seule fois, un rayon par échantillon, quand elle s'arrête ;
l'atlas occupe de 0,1 à 0,3 Mo de la mémoire de la carte graphique.

Tous les blocs d'une carte de 60 000 × 50 000 demanderaient quelque 13 Go de textures.
Au-delà de 400 pages (environ 1,9 Go), la vue garde une colonne tous les 2, 4, 8 ou 16
blocs — le pas le plus grossier qui tienne — et dessine quand même toute la carte : chacune
de ses tuiles contient autant de tuiles de la carte, leur eau dessinée comme une surface,
et les rayons parcourent sa grille plus grossière. L'en-tête l'indique. Une carte de
24 000 × 24 000 blocs (35 000 tuiles) est affichée à une colonne tous les 2 blocs
dans 672 Mo, construite en 25 secondes, au plus près de la caméra d'abord.

### Sous OpenGL {#on-opengl}

wgpu dessine avec OpenGL là où ni Vulkan ni DirectX 12 ne le peuvent (un Intel HD
Graphics de 2013, une API graphique écartée après un démarrage bloqué), et OpenGL
en fait moins. Les vues dessinent en sRGB, qu'egui affiche comme de simples octets : là où une
texture ne peut pas être vue dans un autre format, une petite passe copie l'image
dans une texture à elle, les mêmes octets (`view_image.rs`). L'image
multiéchantillonnée est gardée jusqu'à sa résolution (l'OpenGL de wgpu la supprime
avant, et l'image sortait vide), une texture lue comme un tableau a au moins deux
couches (OpenGL prend une texture d'une seule couche pour une simple 2D),
l'entrée des fragments ne porte pas de `@invariant`, qu'OpenGL ES refuse, et
une image relue est attendue de nouveau quand OpenGL renonce à attendre.

Les tests tournent aussi sous OpenGL sur macOS, via ANGLE : la build de test a
le `angle` de wgpu, et il suffit de trouver les `libEGL.dylib` et `libGLESv2.dylib` d'ANGLE
(ceux de Chrome ou de Firefox les fournissent) :

```
WGPU_BACKEND=gl DYLD_LIBRARY_PATH=<their folder> cargo test -p massif-app -- --test-threads=1
```

Un à la fois : ANGLE plante avec plusieurs contextes OpenGL simultanés.

## Très grandes cartes {#very-large-maps}

Les tuiles sont gardées compressées (froides) et décodées quand on en a besoin, si bien qu'une
carte coûte sa taille compressée. Mesuré sur une carte vallonnée de 60 000 × 50 000
blocs (183 379 tuiles) : générée en 57 secondes sur 10 cœurs, 1,2 Go
compressée et 1,4 Go de mémoire au plus ; un pinceau de 400 blocs de diamètre s'applique
en 2 ms ; toute la carte lue par le nœud Map d'un graphe, en 512 × 512, en 2
secondes. Les mondes WorldPainter sont importés en flux : chaque tuile est
convertie puis libérée à mesure qu'elle est lue.

## Zones, panneaux flottants et le côté Rendu {#areas-floating-panels-and-the-render-side}

Un espace de travail (`layout::Workspace`) est un arbre de zones plus `floating`, les
panneaux qui en ont été sortis : chacun garde son identifiant de zone (si bien qu'une vue de carte ou une vue 3D
garde son état), son éditeur, et sa place et sa taille en points. Là où egui
peut ouvrir des fenêtres natives (`!ctx.embed_viewports()` : eframe sur macOS,
Windows, X11 et Wayland), chacun est un viewport immédiat
(`MassifApp::float_window`, `ctx.show_viewport_immediate`), dessiné dans la
même passe que la fenêtre principale par la même `area()` qu'une zone ancrée,
avec tout l'état de l'app : l'unique device wgpu et l'unique renderer d'eframe servent
la surface de chaque viewport, si bien que les callbacks de dessin de la carte, des vues 3D
et du path tracer y fonctionnent comme dans la fenêtre principale. `Floating::screen`
indique alors que son `pos` est le coin extérieur de la fenêtre à l'écran et sa
`size` l'intérieur, relus à chaque passe dans `ViewportInfo` ; la
position du builder reste celle d'ouverture (`float_opened`), puisque egui déplace une
fenêtre dont la position du builder change. Une fenêtre s'ouvre là où elle a été enregistrée
quand son haut est sur un écran existant (`screens::place`, les zones de travail
des écrans venant d'AppKit ou d'`EnumDisplayMonitors` ; aucune connue sous Linux, où le
gestionnaire de fenêtres la place), sinon entière sur l'écran de la fenêtre principale. Fermer
la fenêtre réancre le panneau. Les touches pressées dedans passent par
`shortcuts`, comme dans la fenêtre principale. Là où egui intègre les viewports (le harnais
kittest, sauf si un test installe un renderer de remplacement), un panneau flottant est
une `egui::Area` d'ordre intermédiaire au-dessus du panneau central, avec un coin pour
la redimensionner, sa position dans la fenêtre principale ; `dock()` convertit les positions de
l'un à l'autre par le coin intérieur de la fenêtre principale. `Layout::detach` et
`Layout::dock_back` déplacent une zone entre l'arbre et `floating` ; les panneaux
flottants sont sérialisés avec l'espace de travail, renumérotés quand il est dupliqué
et vidés quand il est réinitialisé.

Chaque espace de travail appartient à un côté (`Workspace::side` : `render`, sinon
`terrain`, sinon le côté Monde). Les éditeurs du côté Rendu sont
`RenderView`, `RenderSky`, `RenderCamera`, `RenderOutput` et `Timeline`,
tous dessinés à partir d'un seul `render_side::RenderSide` ; une seule zone dessine le
viewport dans une image (la première), les autres indiquent où il se trouve.

### Trajectoires de caméra {#camera-paths}

`massif_core::animation::Animation` (gardée dans `WorldMeta::animation`, donc dans
le fichier `.massif`) contient des images clés : un temps en secondes et une `Pose` (œil,
cible, champ de vision vertical, heure). `Animation::sample(t)` donne la pose
à n'importe quel instant : l'œil et la cible sur une spline de Catmull-Rom centripète
passant par les clés (extrémités en miroir), le champ de vision et l'heure lissés
entre clés voisines (l'heure par le plus court chemin autour de minuit). Le
panneau Timeline l'édite ; déplacer sa tête de lecture met l'orbite, le
champ de vision et l'heure du côté Rendu à `sample(playhead)`.

Reste à faire, dans l'ordre :

- **Rendre une séquence** : pour l'image `n` de `frames()`, `sample(time_of(n))`,
  l'appliquer à la caméra et au soleil, dessiner une image fixe aux échantillons demandés (le
  chemin d'image fixe de `RenderSide` en fait une), écrire `name_0001.png`… ; progression
  et Annuler comme pour une image fixe ; puis MP4/ProRes via `ffmpeg` quand il est dans le
  PATH. La même boucle dans `massif-cli` pour les rendus par lots.
- **Vitesse le long de la trajectoire** : paramétrage par abscisse curviligne, pour que la
  caméra se déplace à vitesse régulière, avec une courbe d'accélération par clé.
- **Clés d'orientation** : roulis, et orientation indépendante de la cible
  (squad de quaternions) pour les plans en vol libre.
- **Davantage de valeurs animées** : distance de mise au point et ouverture, jour de l'année,
  vent des nuages (leur dérive), exposition.
- **Annulation** des modifications d'images clés, et une trajectoire de caméra dessinée dans le viewport
  et sur la carte 2D.
