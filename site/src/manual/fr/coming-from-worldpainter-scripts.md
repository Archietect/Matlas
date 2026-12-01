<!-- source: 87749d897707dacfa4b17f8c3e1d8f35c2f1037b -->
# Venir des scripts WorldPainter {#coming-from-worldpainter-scripts}

[← Scripts](scripting.md)

Vos scripts WorldPainter tournent dans Massif sans modification : **Fichier ▸
Exécuter un script…** dans l'éditeur, `massif-cli script your-script.js arguments…` en
ligne de commande. Cette page dit à quoi vous attendre.

## Ce qui est pareil {#the-same}

- **L'API.** `wp` et ses opérations, leurs options, leurs vérifications et
  leurs messages d'erreur sont ceux de WorldPainter : un script qui tournait dans
  WorldPainter tourne ici, et un script qui contient une erreur échoue avec le
  message que donne WorldPainter (« You forgot to invoke go() on the getLayer()
  operation »). `print(e)` d'une erreur affiche les mêmes noms d'exceptions Java.
- **Les résultats.** Massif applique les masques, les filtres, les calques et les terrains comme
  WorldPainter, colonne par colonne : ce qu'un script produit est, une fois
  exporté, ce que WorldPainter aurait produit. Mesuré face à
  WorldPainter lui-même sur ses propres scripts de test et sur des scripts de 60 et 600
  masques : les mêmes hauteurs, eau, terrains, biomes, givre, forêts et
  annotations.
- **Les numéros de terrain.** `applyTerrain(36)`, `toTerrain(0)` et
  `Terrain.VALUES[i]` numérotent les terrains comme les
  [valeurs des types de terrain](https://www.worldpainter.net/trac/wiki/Scripting/TerrainTypeValues)
  de WorldPainter (36 les plages, 0 l'herbe).
- **Les images.** Les masques sont lus comme Java les lit : un masque 1 bit donne 0 et 1, un
  masque à palette donne les indices de la palette, une carte des hauteurs 16 bits de 0 à
  65 535. `fromLevels(1, 255)` sur un masque noir et blanc fonctionne comme avant.
- **Les bizarreries conservées.** Là où WorldPainter fait quelque chose de surprenant, Massif
  le fait aussi, pour que les résultats concordent : le
  `onlyOnLayer(layer).withValue(v)` d'un filtre garde les colonnes où le calque n'a *pas*
  cette valeur (et `exceptOnLayer(layer).withValue(v)` celles
  où il l'a) ; un terrain personnalisé utilisé avant `installCustomTerrain`
  peint un terrain vide (Massif avertit) ; une carte faite à partir d'une carte des hauteurs à
  l'échelle 1 pour 1 se trouve 0,4375 bloc plus bas, comme WorldPainter la fait.
- **Les liaisons.** `world`, `dimension`, `arguments`, `argv`, `argc`,
  `params`, `scriptDir`, `print`, et le descripteur en tête du script.

## Ce qui diffère {#different}

- **L'enregistrement.** `wp.saveWorld(world).toFile('map.world')` écrit `map.massif` :
  Massif garde son propre format. Il le signale quand il le fait. Massif ouvre
  les fichiers `.world` (`wp.getWorld().fromFile(…)`) comme le fait son import.
- **Les plages.** Le terrain Beaches de WorldPainter devient de l'herbe avec des taches de
  sable, de gravier et d'argile, comme WorldPainter l'exporte : `getTerrainAt()` sur une
  plage donne cette herbe, ce sable, ce gravier ou cette argile, pas `Terrain.BEACHES`.
- **Les forêts à intensité partielle.** Une forêt peinte à moitié d'intensité garde
  la moitié de ses colonnes, autant que celle de WorldPainter : le choix des colonnes revient à
  Massif (WorldPainter place ses arbres au hasard lors de l'export).
  Là où deux forêts se chevauchent, la plus forte l'emporte, et là où elles sont aussi
  fortes, celle que WorldPainter garde en premier.
- **Les cartes faites à partir d'une carte des hauteurs.** Les hauteurs, l'eau et les règles du thème sont
  celles de WorldPainter (plages de deux sous l'eau à une au-dessus, puis herbe,
  permadirt, mélange de pierre et neige épaisse selon la hauteur, givre en altitude) ; là où
  WorldPainter brouille les bandes qui les séparent avec un bruit qu'il initialise
  au hasard, Massif utilise son propre bruit, si bien que les bords de ces bandes diffèrent
  d'une exécution de WorldPainter à l'autre comme de Massif. Une carte des hauteurs mise à l'échelle
  est lue en bilinéaire (WorldPainter : bicubique).
- **Les fichiers.** Un script ne peut utiliser que les fichiers de son dossier, ceux qu'on lui donne
  et les sauvegardes de Minecraft ; voir [Ce qu'un script peut toucher](scripting.md#what-a-script-may-touch).
- **L'annulation.** Dans l'éditeur, une exécution entière est une seule étape à annuler.
- **La vitesse.** Des centaines de masques prennent quelques secondes : 600 masques sur une carte de 4096², 8 s
  contre 6 minutes.

## Pas encore {#not-yet}

Ceux-ci arrêtent le script avec « … is not supported yet » :

- `wp.mergeWorld()` (un TODO dans WorldPainter aussi) ;
- les dimensions de plafond (`applyToSurfaceCeiling()` et consorts) ;
- `onlyOnAutoBiome(id)` et `exceptOnAutoBiome(id)` (Massif décide des
  biomes automatiques lors de l'export) ;
- le calque Resources (Massif répartit ses minerais sur toute la carte : Édition ▸
  Minerais), Half Blocks, et le calque River de WorldPainter (les rivières de Massif :
  Édition ▸ Toute la carte ▸ Rivières) ;
- les classes Java autres que celles qu'utilisent les scripts pour les cartes (`java.io.File`,
  `java.util.*`…) : utilisez celles de JavaScript (`Math`, tableaux, `JSON`) ;
- quelques appels de `dimension` et `world` que les scripts font rarement
  (`getLayersAt`, `getMixedMaterial`…).

Populate et Read Only ne font rien dans Massif, qui écrit des chunks terminés :
il le dit une fois.

## Aller plus loin {#going-further}

Les nouveaux scripts gagnent à être écrits pour [l'API propre de Massif, en Lua](scripting.md#massifs-own-api-in-lua) :
elle lit et écrit des rectangles de colonnes d'un coup, peint les masques dans les
termes propres à Massif (ses terrains, calques et biomes, par leur nom), exécute les passes
d'Édition ▸ Toute la carte, et c'est l'API avec laquelle seront écrits les plugins de Massif.
