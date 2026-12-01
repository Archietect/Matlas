<!-- source: 074669a6053ab517c8d772a6c58355db2a3a204b -->
# Importer un monde Minecraft {#importing-a-minecraft-world}

**Fichier ▸ Importer un monde Minecraft…** (ou **Importer un monde Minecraft…** sur l'écran d'accueil) transforme un monde Minecraft Java en carte Massif, comme le fait *Import ▸ Existing Minecraft map* de WorldPainter. Choisissez le dossier du monde (celui qui contient `level.dat` et `region/`). Déposer sur la fenêtre le dossier, son `level.dat` ou l'un de ses fichiers de région (`r.X.Z.mca`) fonctionne aussi. Le monde est seulement lu : enregistrez votre travail en `.massif`.

Tous les formats de chunk que Massif exporte sont lus : 1.18 à 26.x (y compris l'organisation `dimensions/` de 26.1 et les clés `id`/`properties` de 26.3), 1.13 à 1.17, et les blocs numérotés de 1.12 et avant. Les chunks compressés en gzip, zlib, LZ4 ou pas du tout, et les chunks trop grands pour leur fichier de région (`c.X.Z.mcc`), sont lus.

## La boîte de dialogue {#the-dialog}

- **Dimension** : l'Overworld, le Nether ou l'End, celles que le monde possède.
- **Zone** : **Le monde entier**, ou **Tracée sur la carte** : la carte montre chaque chunk que contiennent les fichiers de région du monde ; faites glisser dessus pour tracer la zone, ou cliquez pour choisir une région (512 × 512 blocs). La ligne en dessous indique combien de chunks et quels blocs.
- **Hauteurs** : le bloc le plus bas et le plus haut gardés (au départ, les hauteurs propres à la dimension). Un monde construit plus haut ou plus profond que les −64 à 320 du jeu l'indique dans le `dimension_type` d'un data pack (comme le font les exports de Massif et la plupart des packs de mondes hauts, sous forme de dossier ou de `.zip` dans son dossier `datapacks`) ou dans son `level.dat` : Massif le lit, les packs que le monde a activés dans leur ordre et pas ceux qu'il a désactivés, et garde les limites de construction du monde, jusqu'à −2032 et 2032, pour que ses montagnes au-dessus de 320 et ses profondeurs sous −64 soient importées.
- **Au-dessus du sol** : ce que devient ce qui se trouve sur le terrain.
  - **Garder** : les constructions, les arbres, les surplombs et tout le reste au-dessus du sol sont gardés bloc pour bloc, avec leurs états, en chunks sculptés (comme en fait la Sculpture 3D) : exportés de nouveau, ils reviennent inchangés. Chaque bloc reçoit son propre terrain dans le groupe **Imported blocks**.
  - **Arbres en calques** : chaque sorte d'arbre (chêne, sapin, les arbres d'un mod…) devient un calque d'objets fait d'au plus douze des arbres du monde lui-même, découpés dedans, peint là où cette sorte poussait à la densité où elle poussait ; les constructions sont laissées de côté.
  - **L'ignorer** : seul le terrain est importé.
- **Plantes, neige et tapis en couverts du sol** : une plante, une pile de cannes à sucre, des herbes marines ou du varech, de la neige, un tapis ou le bloc de couche d'un mod poussant sur le sol devient un couvert du sol de ce bloc à pleine densité (la neige d'une couche d'épaisseur est du Givre), si bien qu'il revient là où il était. Les couverts de blocs de couche peuvent ensuite être intégrés au sol dans le rapport d'import, comme pour les mondes WorldPainter.
- **Sol de blocs mêlés en terrains qui les mélangent** : là où le sol d'un chunk mêle plusieurs blocs (pierre et andésite, les sols tramés de Conquest), ils deviennent un seul terrain qui les mélange selon leurs parts (ou le terrain de la carte qui les mélange déjà) plutôt qu'un terrain par bloc. Exporté de nouveau, le mélange est tiré à nouveau, si bien que les blocs ne sont plus là où ils étaient.
- **Biomes** : lus par colonne, à la surface (les cellules de biome de 4×4×4 de 1.18 et après, les colonnes des mondes plus anciens). Le biome d'un mod ou d'un data pack garde son identifiant.
- **Grottes et sous-sol, en chunks sculptés** : les grottes, les aquifères, les minerais et tout le reste sous le sol sont gardés aussi. Cela prend beaucoup de mémoire sur un grand monde.

## Ce que devient chaque colonne {#what-each-column-becomes}

- **Hauteur** : le dessus de son sol, le plus haut bloc qui fait partie du terrain (pierre, terre, sable, le sol d'un mod…), sous ce qui pousse ou se trouve dessus. Dans le Nether, le plafond est ignoré.
- **Terrain** : le bloc au-dessus du sol. Un bloc que les terrains de la carte ont déjà en surface (herbe, sable, pierre…) prend ce terrain ; tout autre reçoit son propre terrain dans le groupe **Importé**, avec le bloc trouvé dessous comme deuxième couche. Les blocs d'un mod gardent leurs identifiants.
- **Eau et lave** : l'eau qui repose sur le sol, jusqu'à son niveau ; l'eau gelée est de l'eau sous du Givre ; la lave est de l'eau sous le couvert Lave.

## Le rapport d'import {#the-import-report}

Une fois l'import terminé, le rapport indique ce qui a été importé (les chunks, les hauteurs, le temps que cela a pris), les terrains créés, les couverts du sol et les calques d'objets, ce qui a été gardé en chunks sculptés, et les blocs laissés de côté avec leur nombre. Les chunks que le jeu n'avait pas fini de générer (au bord du monde) sont ignorés et comptés.

## Grands mondes {#large-worlds}

Les régions sont lues côte à côte sur tous les cœurs, chacune transformée en tuiles dès qu'elle est lue et compactée aussitôt, si bien que la mémoire reste stable avec **L'ignorer** ou **Arbres en calques** ; avec **Garder**, les chunks sculptés de ce qui se trouve au-dessus du sol restent en mémoire. L'import affiche sa progression et peut être annulé.

Une carte contient au plus 80 000 chunks sculptés (environ 80 millions de blocs de constructions et d'arbres) : pour un monde plus grand, **Garder** garde ce qui se trouve sur les premiers chunks lus et laisse le reste de côté, comme l'indique le rapport. Tracez une zone plus petite pour tout garder, ou prenez les arbres en calques ; la boîte de dialogue choisit **Arbres en calques** au départ pour un monde de plus de 60 000 chunks.

Mesuré sur un Mac à puce de la série M, le monde sur un SSD externe :

| Monde | Chunks | Au-dessus du sol | Temps | Mémoire au maximum |
|---|---|---|---|---|
| 1.21.11, survie | 26 831 | L'ignorer | 2,4 s | 218 Mo |
| 1.21.11, survie | 26 831 | Arbres en calques | 2,7 s | 305 Mo |
| 1.21.11, survie, avec une ville | 26 831 | Garder (3,6 millions de blocs) | 2,6 s | 658 Mo |
| 1.21.11, environ 8 200 × 8 200 blocs | 264 081 | L'ignorer | 28,8 s | 331 Mo |
| 1.21.11, environ 8 200 × 8 200 blocs | 264 081 | Garder (16,8 millions de blocs, plafonné) | 32,8 s | 2,1 Go |

## Exporté de nouveau {#exported-again}

Une carte importée puis exportée de nouveau redonne les mêmes hauteurs, blocs de surface, eau et biomes, et avec **Garder** les mêmes blocs au-dessus du sol, état pour état, pour chaque version à partir de 1.13. Avant 1.13, l'export écrit les blocs par leurs numéros sans leurs états (l'orientation des escaliers, la moitié haute des grandes plantes), comme pour n'importe quelle carte. Le jeu lui-même confirme les blocs de surface, l'eau et les biomes de l'export (`tools/minecraft_check.py`) ; un biome peut différer au bord d'une cellule de 4 × 4, car l'export écrit un biome par cellule.
