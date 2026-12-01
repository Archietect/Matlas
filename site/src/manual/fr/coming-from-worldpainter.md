<!-- source: 6bd256e24eae55740c46985f2de1add1a23c999f -->
# Vous venez de WorldPainter {#coming-from-worldpainter}

[← Guide](guide.md)

Massif est fait pour prendre le relais de WorldPainter : il ouvre vos
fichiers `.world` et vos fichiers `.layer`, lit vos pinceaux personnalisés là
où ils sont et exécute vos scripts. La plupart des outils de WorldPainter
sont là sous le même nom ou un nom proche. Cette page indique où se trouve
chacun.

## Commencer comme dans WorldPainter {#start-as-in-worldpainter}

Au premier démarrage, Massif demande **Vous venez de WorldPainter ?**

- **Oui, comme dans WorldPainter** ouvre l'espace de travail
  **WorldPainter**. La carte 2D occupe une grande place au milieu, les
  outils sont à gauche (avec Réglages de l'outil et Réglages du pinceau en
  dessous), et Terrain, Calques et Pinceaux sont à droite. Il passe aussi les
  raccourcis clavier à ceux de WorldPainter. Une fois une carte ouverte, une
  courte visite en huit étapes montre où sont vos outils.
- **Non, je découvre les deux** garde la disposition propre à Massif et sa
  visite.

Vous pouvez changer l'un ou l'autre choix à tout moment :

- l'onglet **WorldPainter**, à la fin des espaces de travail du côté Monde,
  affiche l'espace de travail ;
- **Réglages ▸ Clavier ▸ WorldPainter** règle les raccourcis ;
- **Aide ▸ Où sont mes outils WorldPainter ?** relance la visite.

Les cartes des outils indiquent aussi comment WorldPainter appelle chaque
outil (« Dans WorldPainter : Height, Raise Mountain, Raise Pyramid »).

Rien n'est retiré. La vue 3D et le graphe de nœuds restent à un clic :
choisissez-les comme éditeur d'une zone, ou passez au côté **Terrain** en
haut à gauche.

## Où se trouve chaque chose {#where-each-thing-is}

| WorldPainter | Massif | Où |
|---|---|---|
| Ouvrir un `.world` | **Ouvrir…** (`⌘O`) ou **Importer un monde WorldPainter…** | Menu Fichier, barre du haut, écran d'accueil. Le `.world` est seulement lu : enregistrez votre travail en `.massif` |
| New World | **Nouveau monde…** (`⌘N`) | Menu Fichier, écran d'accueil |
| Import ▸ Height map | **Nouveau monde depuis une carte des hauteurs…** | Menu Fichier, écran d'accueil |
| Import ▸ Existing Minecraft map | **Importer un monde Minecraft…** : voir [Importer un monde Minecraft](import-minecraft.md) | Menu Fichier, écran d'accueil |
| Height (`⌥H`), Raise Mountain (`⌥M`), Raise Pyramid | **Élever / Abaisser** ; le pinceau donne la forme | Outils ▸ Sculpter le terrain ; formes dans Pinceaux |
| Smooth (`⌥S`), Flatten (`⌥A`) | **Lisser**, **Aplanir** | Outils ▸ Sculpter le terrain |
| Path | **Route** | Outils ▸ Sculpter le terrain |
| Pencil (`⌥P`), Spray Paint (`⌥R`) avec un terrain | **Peindre le terrain** | Outils ▸ Peindre ; le terrain dans le panneau Terrain, chaque bloc dans Blocs |
| Fill | Sélectionnez la zone, puis peignez-la ; ou **Peinture auto** pour toute la carte selon des règles | Outils ▸ Sélectionner, menu Édition |
| Peindre un biome ; Automatic Biomes | **Peindre le biome** ; **Biome auto** | Outils ▸ Peindre ; panneau Biomes |
| La palette Layers (Frost, arbres, plantes, Resources…) | Le panneau **Calques** et les outils Décor : Couvert du sol, Objets, Tailles d'arbres, Poches souterraines, Calque combiné | À droite de l'espace de travail WorldPainter |
| Calques personnalisés, Import layer (`.layer`) | **Importer un calque WorldPainter…** | En haut du panneau Calques |
| Terrains et matériaux personnalisés | Chaque bloc du jeu et de vos mods ; palettes de blocs ; les réglages d'un terrain (Bruit, Taches, Calques) | Panneau Blocs ; panneau Terrain ▸ clic droit ▸ Réglages… ; Réglages pour les mods |
| Pinceaux, dossier de pinceaux personnalisés | **Pinceaux**, **Pinceaux perso** (les dossiers de pinceaux de WorldPainter sont lus là où ils sont) | Panneau Pinceaux |
| Intensité du pinceau `1`–`0`, rotation `⌥3` `⌥4` `⌥9` | Les mêmes touches | Réglages du pinceau |
| Flood (`⌥F`) | **Inonder** | Outils ▸ Eau |
| Sponge | **Inonder** avec `Shift` et le bouton droit, ou le bouton droit du **Pinceau d'eau** | Outils ▸ Eau |
| Calque River | **Rivière**, et **Édition ▸ Toute la carte ▸ Rivières** | Outils ▸ Eau, menu Édition |
| Select, Select with Brush | **Rectangle**, **Ellipse**, **Lasso** et **Pinceau de sélection** ; `⌘A`, `⌘D` | Outils ▸ Sélectionner, menu Édition |
| Text, Annotations | **Annotations** | Outils ▸ Peindre |
| Calques Caverns, Chasms, Tunnel | **Grottes…**, et les niveaux | Menu Édition, panneau Niveaux |
| Global Operations | **Toute la carte** | Menu Édition |
| Propriétés du monde et de la dimension | Nom, graine, niveau de la mer et taille | Panneau Infos |
| 3D View | Les éditeurs **Vue 3D** et **Sculpture 3D** | Espaces de travail 3D et Sculpture 3D |
| Export (`⌘E`) | **Exporter vers Minecraft…** | Menu Fichier, barre du haut |
| Export ▸ Height map | **Exporter une carte des hauteurs…** | Menu Fichier |
| Scripts | **Exécuter un script…** : les `.js` de WorldPainter tels quels, ou le Lua de Massif | Menu Fichier ([Venir des scripts WorldPainter](coming-from-worldpainter-scripts.md)) |
| Annuler `⌘Z`, Rétablir `⌘Y`, zoom `⌘+` `⌘−` `⌘0`, lumière `R` `L` | Les mêmes touches avec les raccourcis WorldPainter | Réglages ▸ Clavier |

Sur Windows et Linux, `⌘` est `Ctrl` et `⌥` est `Alt`.

## Ce que deviennent vos calques {#what-your-layers-become}

Un `.world` garde ses terrains et ses calques séparés, comme le fait
WorldPainter. Vos terrains, personnalisés compris, restent les terrains de
la carte, et chaque calque devient un calque du panneau Calques, peint là où
il était :

- Les **couverts du sol personnalisés** (un bloc d'eau, des couches de
  neige, les couches d'herbe de Conquest Reforged…) deviennent des couverts
  du sol de leurs blocs, aussi hauts qu'ils sont épais. Un couvert qui prend
  la place du dessus du terrain repose sur le sol abaissé sous lui. Un
  couvert réglé sur **Smooth** dans WorldPainter est exporté comme le fait
  WorldPainter : son épaisseur au-dessus de la hauteur précise du sol, ses
  blocs de couches s'arrêtant aux huitièmes de cette hauteur (les autres
  blocs de son mélange restent entiers), si bien que les pentes sont des
  rampes plutôt que des marches.
- **Chaque calque d'un bloc y reste**, avec sa propre intensité, comme
  WorldPainter les garde : un bloc avec une forêt à 50 %, des buissons à
  15 % et trois couverts du sol les garde tous. Les couverts se superposent
  comme WorldPainter les pose (les couverts du sol personnalisés sur le sol,
  les plantes par-dessus, le givre sur le tout), et l'export fait pousser
  chacun à son tour ; chaque calque d'arbres y dresse ses arbres éclaircis
  selon son intensité. Le panneau Infos les liste tous ; en gommer un laisse
  les autres, et peindre un calque sur le bloc remplace tous ceux de cet
  emplacement.
- Les **couvertures de couches** — des couverts du sol dont les blocs sont
  les couches d'un bloc (`conquest:grass_block_layer[layers=3]`, couches de
  neige, couverts qui en mélangent plusieurs) — sont intégrées au sol à
  l'import du monde. Avant de lire le monde, l'import demande les mods qu'il
  utilise (la version du jeu, les jars des mods ou l'instance d'un modpack,
  mémorisés pour la fois suivante), avec **Faire des couvertures de couches
  le sol** (activé) et **Lisser le terrain** (activé, et toujours avec le
  premier) : la carte s'ouvre avec ses couvertures de couches déjà devenues
  sol. Désactivées, elles sont listées en premier dans le rapport d'import,
  cochées, que Conquest Reforged soit lu ou non dans le panneau Blocs (les
  blocs propres à la carte sont connus). **En faire le sol** transforme
  celles que vous laissez cochées en terrain proprement dit : les couches du
  couvert prennent la place du dessus du terrain, quelle que soit la valeur
  `layers` de ses blocs, le sol gardant sa hauteur précise, et son dessus
  devient le bloc plein dont elles sont les couches, tel que l'indiquent les
  recettes et les noms des mods (les dalles de Conquest par huitièmes,
  `*_slab[layers=N]`, comptent aussi) (son terrain reste quand son dessus a
  déjà tous les blocs du couvert). Une couverture des couches de plusieurs
  blocs crée un seul terrain de ces blocs, mélangés selon les poids du
  couvert, sur les strates du terrain sur lequel elle repose le plus : un
  terrain par couvert, jamais un pour chaque couvert et chaque terrain sur
  lequel il repose, ni un par bloc. Là où deux couvertures de couches ont été
  posées sur les mêmes blocs, la dernière posée fait le sol, comme dans
  WorldPainter, et aucune ne reste à côté. Les couches ou dalles de feuilles,
  de branches et de bois (des `dead_cypress_leaves_slab` tombées dans un
  sous-bois) reposent sur le sol : leur couvert reste un couvert. Lisser le
  terrain pose ensuite des couches sur toute la carte, le sol sans couvert
  aussi (des demi-dalles sur un bloc qui n'a pas de couches, comme la terre
  cuite verte des pentes raides), pour que le sol qui avait un couvert et le
  sol qui n'en avait pas se rejoignent à niveau, sans raccord d'un bloc de
  haut là où le couvert s'arrêtait (WorldPainter pose le couvert sur le sol,
  un bloc plus haut que le sol voisin) ; la carte, la vue 3D, les pinceaux et
  le lissage suivent tous. C'est une seule étape à annuler. Les couches d'un
  bloc qui n'a pas de bloc plein à lui (`grass_and_sand_layer`) en utilisent
  huit comme bloc plein ; les autres blocs d'un mélange (petites pierres)
  restent un couvert, et les plantes ou le givre peints sur les couches
  restent. **Édition ▸ Couvertures de couches en sol…** fait la même chose à
  tout moment.
- Les **forêts, calques de packs d'arbres et calques d'objets
  personnalisés** deviennent des calques d'arbres et d'objets avec à peu près
  autant d'arbres qu'en dresse l'export de WorldPainter : l'import rejoue le
  placement de WorldPainter avec les formes propres de vos objets et règle
  l'espacement et la densité qui correspondent, à chaque force que vous avez
  peinte.
- Les **calques de plantes, Frost, Lava, Void, Annotations, poches, calques
  combinés, grottes, tunnels et River** arrivent comme décrit dans
  [Calques](layers.md).

Vos **images superposées** (View ▸ Overlays) deviennent des images de
référence, au même endroit, à la même échelle et avec la même opacité. Leurs
fichiers sont cherchés là où WorldPainter les avait, puis par nom à côté du
`.world` ; une image introuvable garde sa place, et **Retrouver son
fichier…** dans ses réglages la relie de nouveau.

Les **biomes personnalisés** arrivent comme biomes de la carte, peints là où
ils étaient et exportés sous leurs noms, qui sont leurs identifiants
(`terralith:alpine_highlands`) : le jeu les affiche avec le data pack ou le
mod qui les définit. Un biome nommé autrement garde son nom, son identifiant
étant fait à partir de lui. Faites un clic droit sur un biome de la carte
dans le panneau Biomes pour le renommer ou régler ses couleurs (sur la
carte, et celles de l'herbe et des feuilles dans la vue 3D et en Vraies
couleurs). Les **calques d'annotations personnalisés** deviennent des
calques d'annotations de la carte, avec leur nom et leur couleur, chacun un
calque à part qui chevauche les autres comme dans WorldPainter (un bloc
marqué par trois les garde tous les trois), dans la palette WorldPainter où
ils étaient rangés, chacun affiché ou masqué séparément. De même pour les
calques réglés pour ne pas être exportés (placeholders) : ils deviennent
des calques d'annotations portant leur nom, jamais exportés non plus. Chaque
calque personnalisé garde la couleur sous laquelle WorldPainter l'affiche
(sur la carte et dans le panneau Calques), et un couvert du sol son opacité.

Le rapport d'import liste tout calque qui n'a pas été repris, et toute image
superposée introuvable. Il est gardé avec la carte : **Fichier ▸ Rapport
d'import…** le montre de nouveau, couvertures de couches comprises.

## Ce que Massif ajoute {#what-massif-adds}

- **Une vue 3D** du monde tel qu'il se dressera dans le jeu, redessinée à
  mesure que vous peignez, et la **Sculpture 3D** pour y construire, creuser
  et s'y promener.
- **Le côté Terrain** : un graphe de nœuds qui fait pousser le relief et
  l'érode, puis l'envoie vers la carte ([Graphes de terrain](terrain-graphs.md)).
- **Lisser le terrain** : des dalles, des escaliers et des couches sur le
  dessus du terrain (**Édition ▸ Lisser le terrain…**).
- **Des scripts en Lua** avec l'API propre à Massif, à côté de ceux de
  WorldPainter ([Scripts](scripting.md)).
- Des espaces de travail que vous organisez vous-même, des points de
  sauvegarde, une vérification de la carte en survie, le relief de lieux
  réels, et plus encore : voir le [Guide](guide.md).
