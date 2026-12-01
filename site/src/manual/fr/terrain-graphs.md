<!-- source: 0dc1d59a35676fabee53d174a999262557c8a19f -->
# Graphes de terrain {#terrain-graphs}

[← Retour au README](../README.md)

Le côté **Terrain** de Massif fabrique des paysages à partir de nœuds, dans l'esprit de Gaea et de World Machine : formes, érosion, rivières, climat, grottes et villages reliés en un graphe, vus éclairés dans une visionneuse, puis écrits dans la carte. Passez-y en haut à gauche de la fenêtre.

Son espace de travail **Générateur** contient le **Générateur de terrain** de la 1.2, quatre panneaux qui travaillent ensemble : la **Bibliothèque de nœuds**, la **Visionneuse du générateur**, le **Graphe du générateur** et les **Propriétés du nœud**. Les premières pages ci-dessous en parlent. Un graphe peut aussi s'écrire sous forme de texte, en [MassifScript](massifscript.md).

Le Générateur de terrain est le seul générateur de Massif. Une carte faite avec le générateur des versions précédentes, le graphe classique, s'ouvre avec ce graphe converti en graphe du Générateur de terrain, nœud par nœud (voir [Graphes des versions précédentes](#graphs-of-earlier-versions)).

Chaque nœud et chaque réglage est listé dans [terrain-nodes.md](terrain-nodes.md).

## Le Générateur de terrain {#the-terrain-generator}

Le côté Terrain s'ouvre sur l'espace de travail **Générateur**, dont les panneaux sont marqués **Expérimental** tant que le générateur se cherche. Les exemples et les modèles de l'écran d'accueil s'y ouvrent, avec leur graphe et son aperçu, et le côté Monde seulement quand vous y allez (Appliquer, ou le sélecteur de côté).

[![Générateur annoté avec un aperçu alpin au-dessus des nœuds de terrain reliés.](assets/workspaces/terrain-generator.webp)](assets/workspaces/terrain-generator.webp)

Suivez les connexions sous l'aperçu pour voir ce que chaque nœud apporte au terrain alpin. [Voir en taille réelle](assets/workspaces/terrain-generator.webp).

Les quatre panneaux sont disposés comme un tout et, comme tous les panneaux de Massif, chacun peut être déplacé, échangé, mis en onglets, détaché dans une fenêtre à lui ou fermé, puis choisi à nouveau depuis le sélecteur de panneaux de n'importe quelle zone, dans sa section **Terrain** :

- **Bibliothèque de nœuds**, à gauche : les nœuds du générateur par catégorie, à rechercher et à ajouter. Un nœud cliqué arrive au milieu de la vue du graphe ; glissé, là où il est déposé. Les composites sont listés sous **Composites**.
- **Visionneuse du générateur**, en haut au milieu : le terrain du nœud sélectionné, ou celui de la sortie de carte, éclairé, en 2D ou en 3D, avec **En direct** et **Appliquer à la carte** (voir [La Visionneuse du générateur](#the-generator-viewer)).
- **Graphe du générateur**, en dessous : les nœuds et leurs fils, avec le volet **Script** (MassifScript) et une ligne d'état en bas : ce qui est en cours de calcul, le temps qu'a pris la dernière image, la carte graphique, le cache (voir [Le graphe du générateur](#the-generator-graph)).
- **Propriétés du nœud**, à droite : les réglages du nœud sélectionné, ou ceux du graphe lui-même quand aucun nœud n'est sélectionné (voir [Réglages des nœuds](#node-settings)).

Ils travaillent ensemble où qu'ils soient : sélectionner un nœud dans le graphe montre ses réglages et son terrain, et annuler depuis n'importe lequel d'entre eux annule la dernière modification du graphe. Le graphe est enregistré avec le monde.

![L'espace de travail Générateur du côté Terrain : Bibliothèque de nœuds, Visionneuse, Graphe et Propriétés du nœud, le composite Alpine Range sélectionné](images/generator-workspace.png)

### Ce que fait un graphe {#what-a-graph-makes}

Un graphe se termine par une seule **Sortie de carte**, comme le Material Output de Blender : un nœud avec une entrée pour chaque chose que la carte peut recevoir — Hauteur, Eau, Albédo (la couleur du sol), Terrain, Biome, Température et Humidité, Végétation, Grottes, quatre niveaux de roche (avec leurs couleurs) et n'importe quel masque (`mask.snow`, `mask.flow`, `mask.<name>`). Chaque entrée est facultative et indique ce qui la remplace quand elle est laissée vide. Les prises ont des types, en couleurs : hauteurs, masques (de 0 à 1), couleurs, vecteurs (vent), terrains et biomes ; une hauteur et un masque s'alimentent l'un l'autre, une couleur alimente un nombre par sa luminosité, un nombre une couleur sous forme de gris.

### Nœuds {#nodes}

Les formes dont est faite une carte de montagne (chaînes le long d'une crête dessinée, sommets placés à la main, massifs alpins et arrondis, volcans, mesas, canyons, vallées glaciaires, escarpements de faille, dunes, karst, cratères, îles, archipels le long d'une chaîne, littoraux), des ajustements (niveaux, courbes, terrasses, strates, plis, déformations, accentuation, transformations), des simulations (érosion thermique et fluviale, écoulement de l'eau), le climat (température, vent, précipitations avec ombres pluviométriques, humidité, biomes du jeu), des masques de ce qu'est le relief (pente, hauteur, courbure, orientation, ensoleillement, ouverture, neige, humidité du sol, distance), des couleurs (dégradés tirés de la nature, mélanges) et des terrains (couches selon des masques). Les positions sont des fractions du terrain, les distances et les hauteurs des blocs. Chaque nœud et chaque réglage est listé dans [terrain-nodes.md](terrain-nodes.md).

### Primitives légères, Transformer et Combiner {#light-primitives-transform-and-combine}

Comme dans Gaea, un paysage peut se construire à partir de quelques pièces légères plutôt que d'un seul nœud lourd. **Montagne** fait une montagne au milieu du terrain à partir de six réglages : **Échelle** (sa largeur au pied), **Hauteur**, **Style** (De base, Érodé, Old, Alpin, Strates), **Bulk** (de Bas, un pic élancé, à Haut, un massif), **Reduce details** (laisse le relief le plus fin à l'érosion, et accélère l'aperçu) et **Graine**. Il coûte environ la moitié de ce que coûte Montagnes alpines (10,5 contre 23,4 ms pour une tuile de 256² en pleine précision sur un cœur). **Transformer** déplace ensuite, tourne, met à l'échelle, étire et déforme un relief, en pleine précision, tuile par tuile (sa première version travaillait à la résolution des simulations et reste pour les graphes faits avec elle). **Combiner** réunit autant de reliefs que voulu : reliez **In 1**, et un **In 2** vide apparaît, et ainsi de suite ; chaque entrée après la première a son propre **Masque**, et elles se combinent dans l'ordre de leurs numéros selon un mode (Mélange, Ajouter, Soustraire, Max, Min, Multiplier, Moyenne, Différence, Superposition, Incrustation, Power) et une **Force**. En MassifScript, les entrées sont données dans l'ordre, `Mixer(a, b, c, mode: "max")`, un masque par son nom entre accents graves (`` `mask.2`: m ``) ; dans le JSON d'un graphe, ce sont `in.1`, `in.2`… et `mask.2`, `mask.3`….

**Mélange**, **Mélanger les couleurs**, **Couches de terrain**, **Merge cave layers** et **Combine volumes** s'agrandissent de la même façon depuis la 1.3 : Mélange prend **A**, **B**, **C** et ainsi de suite, une nouvelle entrée vide apparaissant dès que la dernière est reliée, si bien qu'un seul Mélange · Max remplace toute une chaîne. Chaque entrée après A a son propre masque et, dans les réglages du nœud sous **Par entrée**, son propre mode (le Mode du nœud, sauf si un autre est choisi) : B ajouté, C pris par Max, D soustrait, en un seul nœud. Mélanger les couleurs superpose autant de colorations que voulu, chacune avec son masque et son mode ; Couches de terrain prend autant de couches qu'il faut (Layer 1, Layer 2…), chacune avec son terrain sous Par entrée ; Merge cave layers et Combine volumes prennent autant d'entrées que voulu, un volume avec une opération à lui si on le demande. Les graphes faits avant gardent leurs nœuds tels qu'ils étaient (Mélange avec A, B et Masque, Couches de terrain avec six couches) : ils se chargent et calculent sans changement, et les nouveaux nœuds sont les nouvelles versions. Dans le JSON d'un graphe, les entrées sont `in.1`, `in.2`… (`layer.1`… pour Couches de terrain) et le réglage d'une entrée s'écrit après son numéro : `"mode.3": "subtract"`, `"terrain.2": "Sand"`.

### Érosion {#erosion}

**Érosion** (dans la famille Simuler, une nouvelle version de Stream erosion) change des bosses en chaînes drainées par de vraies vallées. L'eau se rassemble en rivières qui creusent leur lit selon la puissance du courant (plus il y a d'eau et plus c'est raide, plus c'est profond), emportent ce qu'elles creusent et le déposent là où elles ralentissent, tandis que les pentes entre elles glissent et s'éboulent jusqu'à l'angle d'éboulis. Elle travaille du grossier au fin sur tout le terrain, de sorte qu'une rivière continue d'une vallée à la suivante, et Appliquer fenêtre par fenêtre donne la même chose qu'une seule application : il n'y a pas de raccords. Ses réglages sont ceux de Gaea : **Durée** (depuis combien de temps le terrain s'érode), **Downcutting** (vallées profondes et étroites et crêtes vives, ou vallées larges et collines arrondies), **Erosion scale** (la largeur des plus petites vallées ; plus large travaille plus grossièrement et plus vite), **Sediment removal** (0 comble le fond des vallées et étale des cônes, 1 emporte tout), **Rock softness**, **Base level** (rien n'est creusé en dessous, ni sous la mer), avec **Angle d'éboulis**, **Paliers** et **Graine** plus bas. Les masques **Hardness** et **Précipitations** font varier la roche et la pluie ; ses masques **Écoulement**, **Usure**, **Dépôt** et **Sédiments** colorent les rivières, les ravines et les alluvions. Elle est environ cent fois plus rapide que Stream erosion : 46, 148 et 660 ms pour une simulation de 512², 1024² et 2048² échantillons, contre 3,0, 15,4 et 83 s. Le même graphe donne le même résultat sur n'importe quelle machine. Les graphes faits avec Stream erosion le gardent (`Erosion@1` en MassifScript), et le composite **Alpine Range** utilise désormais Érosion (sa version 2 : Érosion et Downcutting exposés, une sortie Dépôt).

La version 3 d'Érosion fait serpenter les grandes vallées comme le font les rivières. Le drainage est toujours calculé du grossier au fin, mais la modification de chaque niveau est transmise au niveau plus fin par une déformation douce d'environ un échantillon grossier, si bien que les vallées ne courent plus en lignes droites selon les huit directions de la grille grossière ; les déformations de tous les niveaux s'additionnent en méandres à toutes les échelles. Elle coûte environ un cinquième de plus (0,69 s au lieu de 0,47 s sur un relief de 2048²). Les graphes faits avant gardent la version 2 (`Erosion@2`).

### Érosion fine : Micro-érosion, Éboulement, Vallées glaciaires {#fine-erosion-micro-erosion-rock-slide-glacial-valleys}

Trois nœuds de la famille Simuler finissent un relief qu'Érosion a façonné, comme le laisse l'érosion de Gaea, à la pleine résolution de la simulation :

- **Micro-érosion** creuse la texture fine : sur chaque pente, la pluie se rassemble en rigoles qui descendent côte à côte, se rejoignent et creusent des ravines, et ce qu'elles usent se dépose là où la pente s'adoucit. Elle laisse les grandes vallées telles quelles. **Échelle** est l'écart entre les ravines, **Force** leur profondeur, **Débris** la part de ce qu'elles creusent qui reste au pied des pentes ; **Hardness** garde la roche lisse et **Masque** dit où elle agit. Ses masques **Ravines** et **Débris** les colorent.
- **Éboulement** fait des parois nues au-dessus d'éboulis : les pentes plus raides que **Angle des falaises** perdent de la roche, davantage dans leurs creux (couloirs) que sur leurs nervures ; la roche tombe tant que le sol est plus raide que **Angle d'éboulis**, puis s'accumule en tabliers et en cônes à cet angle, ensevelissant le pied des parois. **Quantité** est de combien les parois reculent, **Évacuation par les rivières** la part de ce qui tombe dans un cours d'eau qui est emportée. Ses masques **Éboulis** et **Roche** colorent le gravier et la pierre.
- **Vallées glaciaires** change les vallées en V creusées par les rivières en auges en U que laissent les glaciers, d'un coup plutôt qu'en simulant la glace (**Glaciers** le fait, lentement) : chaque vallée qui draine au moins **Plus petit glacier** est abaissée de jusqu'à **Profondeur** blocs et élargie autour de son axe, son fond large de jusqu'à **Largeur** blocs et ses parois montant selon **Angle des parois** ; là où les auges se rencontrent, la plus basse l'emporte, si bien que les éperons sont tranchés, que les vallées latérales restent suspendues au-dessus de la principale et que les fonds sont réguliers, sous la mer en fjords. **Limite des neiges** cantonne la glace aux hautes vallées.

Utilisez-les dans cet ordre après Érosion : Vallées glaciaires, Micro-érosion, Éboulement. Le composite **Massif érodé** les enchaîne en un massif lu comme un tout : un sommet principal avec ses crêtes (trois montagnes et un large bruit en crêtes), une première Érosion à grande échelle qui creuse quelques grandes vallées sinueuses entre elles, une seconde à petite échelle pour les éperons et les vallées latérales, puis les trois nœuds. Il est fait en entier à 2048 × 2048 blocs, un échantillon par bloc, en 6,2 s sur un M4 (le meilleur de trois). La version 3 du composite **Alpine Range** les ajoute aussi, avec Glaciers et Ravines exposés ; les cartes faites avant gardent la version 2.

### SatMap {#satmap}

**SatMap** (dans la famille Couleur) colore le sol comme le font les images satellite de montagnes, en un seul nœud. Reliez le relief à Hauteur, et les sorties **Écoulement**, **Usure** et **Dépôt** d'un nœud Érosion aux entrées du même nom : les couleurs suivent alors ses ravines et ses cônes. Une palette donne deux dégradés selon la hauteur, celui du sol (terre, herbe, neige) et celui de la roche, et deux couleurs, celle des sédiments et celle des ravines. Les pentes plus raides que **Roche dès** prennent les couleurs de la roche, entièrement à **Roche à**, leur bord effiloché par **Variation** pour que l'herbe tienne sur certaines corniches et que la roche perce dans certaines prairies. Les creux s'assombrissent vers la couleur des ravines et les crêtes s'éclaircissent (**Creux**, sur **Taille des creux**), les chemins de l'eau s'assombrissent sur les pentes et à peine sur le plat (**Écoulement**), le sol usé montre la roche (**Usure**), les dépôts prennent la couleur des sédiments (**Dépôt**), les **Éboulis** d'un Éboulement une roche brisée plus pâle et ses parois nues (**Falaises**) les couleurs de la roche. **Détail** assombrit et éclaircit les rigoles et les nervures les plus fines, larges d'un ou deux blocs ; **Tons** donne les bancs de roche et un grain fin, et aux couleurs des taches plus chaudes et plus froides. Alimentées par Micro-érosion et Éboulement, dont les masques sont faits à la pleine résolution de la simulation, les couleurs suivent chaque ravine.
**Auto** étale la palette du point le plus bas du relief à son point le plus haut ; désactivez-le pour donner **Bas** et **Haut** en blocs. **Décalage** monte ou descend toutes les couleurs le long des pentes : la neige plus bas, l'herbe plus haut.

Les palettes sont Alpin (vallées vertes, prairies olive et brunes, roche grise, neige), Crête olive (herbe olive sur les pentes douces, roche grise sur les raides), Ocre (sol ocre sec, roche brun foncé), Désert, Badlands (bandes de roche rouge, orange et crème), Hautes terres, Toundra, Volcanique, Pierre et Tropical. **Personnalisé** utilise les dégradés **Sol** et **Roche** et les couleurs **Sédiments** et **Ravines** sous Avancé, pour faire une palette à vous.

Alimentez l'**Albédo** de la sortie de carte avec sa sortie Couleur : la Visionneuse du générateur la montre éclairée, et Appliquer peint chaque colonne avec le bloc le plus proche de sa couleur (dans la palette **Albedo blocks** de la sortie de carte) quand Terrain est laissé vide. Sa sortie **Roche** est un masque des endroits où les couleurs de la roche apparaissent, pour poser plutôt de la pierre ou du gravier avec **Couches de terrain**. Colorer une carte de 2048 × 2048 blocs prend environ 140 ms.

Quand la Résolution de la Visionneuse du générateur est plus fine que la Résolution de simulation du graphe, ses simulations tournent à celle de la visionneuse (jusqu'à la taille du terrain) : une érosion faite avec moitié moins d'échantillons puis étirée brouillerait le relief qu'elle montre.

### Plateau de canyons {#canyon-lands}

Le composite **Plateau de canyons** creuse des canyons comme l'eau les creuse, là où le nœud Canyon en dessine un : un plateau qui descend doucement vers l'endroit où ses rivières le quittent reçoit un léger tracé (le nœud Canyon, profond de quelques blocs, le long du **Tracé** dessiné ou en réseau espacé de **Espacement**), puis Érosion avec un fort encaissement creuse les gorges et leurs canyons latéraux, Micro-érosion texture les tables, Érosion thermique avec **Strates** laisse les bancs durs debout en falaises au-dessus de replats de roche tendre, et Éboulement entasse des éboulis au pied des falaises. Ses sorties donnent les canyons, les talus, les éboulis et la roche nue sous forme de masques. Une carte de 2048 × 2048 blocs est faite en environ 5 s. Sur le banc de relief, il est à 0,32 du Grand Canyon (drainage 0,03, crêtes 0,03), là où le nœud Canyon seul est à 1,39.

### Le banc de relief {#the-relief-bench}

`tools/relief_bench.sh fetch` télécharge une fois cinq reliefs réels (tuiles d'altitude Copernicus GLO-30, 168 MB, hors du dépôt : les Alpes bernoises, le Mont Perdu, le Grand Canyon, le plateau des Appalaches et Pico aux Açores) ; `tools/relief_bench.sh run` mesure chacun face aux nœuds de Massif sur un terrain aussi large (16,4 km), leurs hauteurs ramenées à la même plage : la distribution des pentes, la courbe hypsométrique, les densités de drainage et de crêtes et la courbure des fonds de vallée, avec un écart de 0 (identique) à 1 (éloigné) pour chacune, et une planche d'ombrages côte à côte (`relief-bench.md`, `relief-bench.png`). Les mesures se trouvent dans `massif_terrain::bench`, pour que le travail sur l'érosion et les formes soit jugé sur des chiffres.

### Sous-sol {#underground}

Un nœud **Cave layer** est l'une des couches de grottes de la carte, faite par le graphe (salles, tunnels, nouilles et ravins avec leurs densités, tailles et hauteurs, le plafond, les entrées en surface, les aquifères scellés et le plancher de lave), et son masque dit où vont ses grottes ; un nœud **Cave biome** peint des grottes luxuriantes, des grottes de spéléothèmes ou les abîmes entre deux hauteurs, là où un masque l'indique. **Merge cave layers** prend la plus forte de deux couches ou, avec **Les deux**, empile des biomes de grotte à leurs propres hauteurs dans les mêmes colonnes. Le composite **Cave System** les assemble sous un relief : les grottes du jeu, des grottes luxuriantes sous les sols humides, les abîmes bien en dessous des montagnes, des grottes de spéléothèmes entre les deux, avec ses densités, profondeurs, eau, lave et biomes comme réglages ; ouvrez-le pour changer ses règles. Ils vont aux entrées **Grottes** et **Cave biomes** de la sortie de carte : Appliquer ajoute ou met à jour la couche de grottes propre au graphe (marquée comme venant du graphe, supprimée quand son nœud l'est), laisse les couches peintes à la main là où le graphe ne met pas de grottes, et les grottes sont creusées, scellées et décorées à l'export comme celles qui sont peintes. Les **Volumes** servent à ce que les couches de grottes ne savent pas faire : un **Tube** le long d'une ligne dessinée ou des splines d'une rivière ou d'une route, une **Sphere** (une salle, ou une à chaque point que place Disperser), une **Box**, **Cave noise** (les grottes en bruit du jeu sous forme de volume), un **Noise volume**, combinés par **Combine volumes** (union, soustraction, intersection, avec une jointure douce), rendus rugueux par **Shape volume** et cantonnés à une bande de hauteurs, à un masque ou sous le sol par **Limit volume**. L'entrée **Volume carve** de la sortie de carte découpe son volume dans le sol, **Volume add** remplit son volume de roche : Appliquer les écrit dans les blocs sculptés de la carte, seulement là où le volume arrive.

### Exemples {#examples}

Cinq graphes pour commencer : une chaîne alpine avec une vallée glaciaire, des falaises de craie au-dessus de criques, des mesas désertiques au-dessus de dunes, un archipel volcanique, un canyon dans un haut plateau.

### Graphes des versions précédentes {#graphs-of-earlier-versions}

Une carte faite avec le graphe classique, le générateur de Massif d'avant le Générateur de terrain, s'ouvre avec ce graphe converti : chaque nœud devient le nœud (ou les quelques nœuds) qui fait la même chose, avec ses réglages, ses liens, sa place et sa graine, et la sortie de carte prend ce que prenaient ses sorties. Ce pour quoi le Générateur de terrain n'a pas de nœud à lui (îles flottantes, surplombs, plaques tectoniques, l'Erosion classique, rivières, lacs, la mer, Auto colour) devient un nœud marqué 1.2, qui exécute l'ancien code, et fait donc le même terrain. Les nœuds de simple arithmétique (Constante, Niveaux, Borner, Combiner, Mélange, Normaliser et autres) font aussi les mêmes hauteurs. Les bruits sont ceux du Générateur de terrain, si bien que les nœuds bâtis sur du bruit (Bruit, Cellules, Montagne, Chaîne de montagnes, Volcan, Cratères, Dunes, Canyon, Mesas, Île, Distorsion, Gradient colours et autres) gardent leur forme, leur taille et leurs réglages mais pas leurs motifs exacts : une chaîne de montagnes convertie de 71 à 144 blocs s'élève de 72 à 161 blocs, sa hauteur moyenne à deux blocs près.

Une carte qui a déjà son propre graphe du Générateur de terrain le garde pour piloter la carte : les nœuds convertis sont ajoutés en dessous, non reliés, dans un cadre intitulé **From the classic graph**, avec leur propre sortie de carte, qui n'est pas l'active. Reliez-les au graphe, ou faites de leur sortie de carte l'active, pour les utiliser. Une fois la carte ouverte, un avis dit combien de nœuds ont été convertis et lesquels sont proches plutôt qu'identiques. Une fois enregistrée, la carte ne garde que le graphe du Générateur de terrain ; les fichiers plus anciens s'ouvrent toujours.

### Pour les IA et les scripts {#for-models-and-scripts}

Un graphe est un document JSON lisible (des nœuds nommés, des entrées qui nomment ce qui les alimente). [terrain-graph.schema.json](terrain-graph.schema.json) en est le JSON Schema et [terrain-nodes.md](terrain-nodes.md) le catalogue, tous deux écrits à partir du générateur lui-même. En ligne de commande : `massif-cli terrain validate` nomme chaque erreur par son chemin et le nom probablement voulu ; `terrain patch` applique des modifications une étape à la fois (add, set, link, unlink, remove, rename) ou un JSON Patch ; `terrain render` dessine un graphe ; `terrain migrate` affiche le graphe d'un monde, migré ; `terrain build` construit un graphe dans un monde.

## Le graphe du générateur {#the-generator-graph}

- **Ajouter un nœud** : clic droit sur le graphe, appuyez sur **Shift A** (ou Tab hors d'un composite), ou utilisez le **+** en haut à droite du graphe, et tapez quelques lettres de son nom : le début d'un mot (`therm` trouve Érosion thermique), ou ses lettres dans l'ordre (`mtnrange` trouve Chaîne de montagnes). Les flèches choisissent, Entrée ajoute. Un nœud peut aussi être cliqué ou glissé depuis la Bibliothèque.
- **Sélectionnez** un nœud en cliquant dessus (Shift ou ⌘ ajoute à la sélection), ou tracez un cadre autour de nœuds sur le graphe vide. Glissez un nœud pour le déplacer avec le reste de la sélection ; lâchez-le, il s'aimante à la grille (l'aimant en haut à droite du graphe place plutôt les nœuds librement).
- **Visualisez** un nœud dans la visionneuse : appuyez sur **V**, ou double-cliquez dessus (un composite s'ouvre à la place). L'œil sur un nœud indique que c'est celui qui est visualisé. Quand aucun ne l'est, la visionneuse montre la sortie de carte active.
- **Nommez** un nœud : le réglage **Nom** lui donne un nom à afficher. Son identifiant, par lequel les fils et les scripts le désignent, ne change jamais.
- **Court-circuitez** un nœud (**M**, comme le mute de Blender, ou son menu) : il est laissé de côté, et ce qu'il alimente prend sa première entrée à la place. Il apparaît estompé, barré, sa vignette étant celle de ce qui le traverse.
- **Repliez** un nœud jusqu'à son titre avec le chevron à sa gauche, ou **H**.
- **Copiez et collez** des nœuds (⌘C, ⌘V) : ils passent par le presse-papiers en JSON, avec les fils entre eux, leurs cadres et les composites dont ils sont faits, si bien qu'ils se collent aussi dans un autre monde. **⌘D** duplique à côté d'eux ; **Shift D** duplique et déplace les copies avec le pointeur.
- **Supprimer et reconnecter** (⌘X, comme le Ctrl X de Blender, ou le menu d'un nœud) : les nœuds sélectionnés partent, et ce qu'ils alimentaient est relié à ce qui les alimentait, par leur première entrée reliée, quand ce qu'elle transporte convient.
- **Organiser** : le bouton grille dispose les nœuds sélectionnés (ou tous) en colonnes, de leurs sources à leur sortie ; le menu d'un nœud aligne aussi les bords gauches ou les hauts des nœuds sélectionnés, et les espace régulièrement.
- **Zoomer et se déplacer** : une molette de souris ou un pincement zoome autour du pointeur, d'assez loin pour voir un grand graphe en entier à assez près pour lire chaque mot d'un nœud ; **⌘+** et **⌘−** zooment aussi, **⌘0** revient à la taille réelle. Deux doigts sur un trackpad déplacent la vue, comme le fait un glisser avec le bouton du milieu (ou avec Space enfoncée). **F**, le bouton de cadrage, ou un double-clic sur le fond vide montre tout le graphe.
- **Mini-carte** : en bas à gauche quand une partie du graphe est hors de la vue, la partie visible encadrée. Cliquez dedans pour y aller, glissez le cadre pour déplacer la vue ; la molette au-dessus zoome toujours le graphe.
- **Annuler** et **Rétablir** (⌘Z, ⌘⇧Z) reviennent sur les modifications du graphe tant que le pointeur est au-dessus de la zone, dans les composites aussi ; un glisser ou un curseur déplacé compte pour une étape.

Chaque modification de ce que fait le graphe passe par les étapes d'édition propres au graphe (add, set, link, rename, bypass, frame, group, expose…), les mêmes qu'utilise un script ou une IA : voir [Pour les IA et les scripts](#for-models-and-scripts).

Chaque nœud montre son résultat sous forme de vignette, éclairée comme l'éclaire la visionneuse, avec la plage de ses valeurs (en blocs pour une hauteur, de 0 à 1 pour un masque) quand le graphe est zoomé.

![La recherche d'ajout de nœud du Graphe du générateur après avoir tapé therm](images/generator-add-node.png)

### Composites {#composites}

Un composite est un nœud qui contient un graphe à lui, avec des entrées, des sorties et des réglages qu'il expose. Massif fournit **Alpine Range** (une chaîne le long d'une crête dessinée, ses rivières creusant des vallées sur tous ses flancs, de la neige au-dessus d'une limite), **Massif érodé** (un massif usé fait de crêtes, d'auges, de ravines et d'éboulis), **Plateau de canyons** (un plateau découpé par ses rivières en canyons à gradins), **Cave System** et **Village Generator** ; n'importe quels nœuds peuvent devenir un composite propre au monde.

- **Créer un composite** : sélectionnez des nœuds et appuyez sur **⌘G** (ou le bouton composite). Ils passent dans un nouveau composite, dont un nœud prend leur place ; les fils qui entraient chez eux deviennent ses entrées, ceux qui en sortaient ses sorties. **⌘⇧G** (ou **Dégrouper**) remet en place les nœuds d'un composite.
- **Ouvrir** un composite : double-cliquez dessus, cliquez sur la pile en haut à droite, ou sur **Ouvrir** dans ses réglages. Le graphe montre ce qu'il contient, un fil d'Ariane en haut (`Graph › Alpine Range`) permet de revenir, comme **Esc**. Ses entrées et ses sorties sont deux colonnes sur les bords du graphe : reliez depuis la colonne des entrées, et vers la colonne des sorties pour dire ce que donne chaque sortie.
- **Les composites de Massif** s'ouvrent en lecture seule. **Modifier une copie** en fait une copie propre au monde, sous un nouveau nom, que le nœud devient alors ; ses réglages sont conservés.
- **Exposer un réglage** : dans un composite du monde, le **⤴** à côté du réglage d'un nœud le montre sur le composite, sous un libellé, dans un groupe, avec sa plage, replié parmi les réglages avancés si vous le voulez. Chaque nœud de ce composite le montre alors dans ses réglages, comme un réglage à lui.
- Quand rien n'est sélectionné à l'intérieur, les réglages montrent le composite lui-même : son nom, son groupe dans la bibliothèque, ses entrées et ses sorties (pour en ajouter ou en retirer) et ses réglages exposés.

Les composites sont listés dans la bibliothèque sous **Composites** et trouvés par la recherche comme n'importe quel nœud. Ils sont enregistrés avec le monde.

![Le composite Alpine Range ouvert : le fil d'Ariane Graph › Alpine Range, ses sorties en colonne](images/generator-composite.png)

### Cadres {#frames}

Les cadres regroupent des nœuds sous un titre, une couleur et une note ; des cadres peuvent se trouver dans des cadres. Sélectionnez des nœuds et appuyez sur **⌘J** (ou le bouton cadre) pour les encadrer, dans le cadre où ils se trouvent tous. Comme dans Blender, un cadre **s'ajuste** pour épouser ses nœuds : il les suit quand ils bougent, et grandit ou rétrécit quand des nœuds y entrent ou en sortent. Glissez un cadre par son titre, ou par n'importe quel endroit vide à l'intérieur, pour le déplacer avec tout ce qu'il contient (maintenez Shift ou ⌘ pour tracer plutôt un cadre de sélection dans un cadre) ; un nœud déposé dans un cadre y entre, glissé dehors il en sort ; un cadre déposé dans un autre s'y place. Glissez ses bords ou ses coins pour le redimensionner : son réglage **Ajuster** se désactive, et il garde la taille donnée (jamais plus petite que ses nœuds) jusqu'à ce qu'Ajuster soit réactivé, dans ses réglages ou son menu du clic droit. Le chevron replie un cadre jusqu'à sa barre de titre, ses fils s'arrêtant dessus. Cliquez sur son titre pour montrer ses réglages (titre, couleur, note, replié, Ajuster) ; double-cliquez pour le renommer ; clic droit pour sa couleur, Ajuster, ou pour le supprimer (les nœuds restent).

### Prises et fils {#sockets-and-wires}

Ce que transporte une prise se voit à sa couleur et à sa forme :

| Prise | Transporte | Couleur |
|---|---|---|
| ● | une hauteur, en blocs | gris ardoise |
| ● | un masque, de 0 à 1 | ambre |
| ● | une couleur | rose |
| ● | un vecteur (le vent, le sens où coule l'eau) | indigo |
| ■ | un terrain (le matériau en blocs), un par colonne | vert |
| ■ | un biome du jeu, un par colonne | bleu-vert |
| ■ | un calque peint (son numéro et son intensité) | olive |
| ▶ | des points (où se trouvent les choses) | cyan |
| ▶ | des lignes (routes, rivières, murs) | orange |
| ▶ | des emprises (le sol que prennent les choses) | beige |
| ▶ | des instances (ce qui se trouve là) | bleu ciel |
| ⬢ | un volume (grottes, arches, surplombs) | violet |
| ◆ | un réglage piloté par un champ (voir [Réglages](#node-settings)) | ambre |

Les cercles transportent des valeurs qui varient en douceur, les carrés des catégories, les triangles de la géométrie faite d'un seul tenant, les hexagones des volumes, les losanges des réglages qui varient sur la carte. Une prise pleine est reliée ; un anneau vide est une entrée laissée vide, qui prend la valeur par défaut qu'indique son nœud.

Glissez d'une sortie vers une entrée pour les relier ; lâchez sur une partie vide du graphe pour ajouter un nœud qui prend ce que transporte le fil, déjà relié. Glissez depuis une entrée reliée pour emmener son fil ailleurs. Un fil entre deux types différents (une hauteur vers une couleur, une couleur vers un masque) est converti en chemin, et un point sur le fil l'indique ; des catégories ne sont jamais tirées de nombres sur un fil : c'est un nœud qui dit comment. Une entrée qui ne peut pas prendre ce que transporte le fil devient rouge sous lui, et dit pourquoi et quel nœud mettre entre les deux (des points vers un masque : **Points to mask**). Clic droit (ou Alt-clic) sur un fil pour le couper ; double-cliquez dessus pour ajouter un point de renvoi, qui se glisse, et qu'un clic droit supprime.

## La sortie de carte {#the-map-output}

Un graphe se termine par une seule **Sortie de carte**, comme un matériau Blender se termine par son Material Output : un nœud avec une entrée pour tout ce que la carte peut recevoir, en groupes qui se replient (Sol et Surface ouverts, ainsi que tout groupe dont une entrée est reliée) :

Pendant qu'un fil est tiré près de lui, les groupes repliés de la sortie de carte qui contiennent une entrée acceptant ce que transporte le fil s'ouvrent d'eux-mêmes (une couche ouvre Sous-sol, pour les grottes), et se replient à nouveau si le fil va ailleurs ; les entrées qui l'acceptent s'illuminent, sur tous les nœuds. Replié, un groupe indique combien d'entrées il contient, et combien sont reliées. Un graphe sans sortie de carte l'indique en haut du canevas, avec un bouton qui en ajoute une, sa Hauteur alimentée par le nœud le plus à droite qui produit des hauteurs ; Appliquer l'indique aussi.

- **Sol** : Hauteur, Eau.
- **Surface** : Albédo (la couleur du sol), Terrain, Biome.
- **Climat** : Température, Humidité. **Vie** : Végétation. **Sous-sol** : Grottes.
- **Roche sur le vide** : le dessus et le dessous de niveaux de roche au-dessus du sol (îles flottantes, arches).
- **Masques** : Écoulement, Usure, Dépôt, Neige, et des masques à vous : **+ Masque** en ajoute un (double-cliquez sur son nom sur le nœud pour le renommer), écrit dans la carte sous son nom.

Chaque entrée est facultative. Une entrée reliée montre une petite image de ce qui arrive et d'où ; une entrée vide montre en gris ce qui la remplace (« le sol de la carte tel quel », « aucune »). Un graphe peut contenir plusieurs sorties de carte pour comparer des variantes : celle marquée **Active** est celle que prend la carte ; cliquez sur **Inactive** sur une autre (ou utilisez son menu) pour en faire l'active.

## Réglages des nœuds {#node-settings}

Les réglages du nœud sélectionné sont construits à partir de la description du nœud lui-même, en groupes : ses réglages principaux, **Forme**, **Détail**, et **Avancé** à la demande. Chaque réglage a son éditeur : un curseur avec son unité pour un nombre (le curseur couvre la plage habituelle ; une valeur au-delà peut être tapée), un interrupteur, un choix, une couleur, une graine avec un dé pour en tirer une autre, un fichier, des points et des lignes (placés sur la visionneuse, ou tapés dans un tableau), une courbe de 0 à 1 (glissez ses points, double-cliquez pour en ajouter un, clic droit pour en retirer un), et un dégradé (glissez ses arrêts, cliquez sur l'un pour le colorer, double-cliquez sur la barre pour en ajouter un). Un point à côté d'un réglage modifié par rapport à sa valeur par défaut la rétablit. Le bas du panneau dit ce que fait le réglage sous le pointeur.

**◇ — réglages pilotés par un champ.** Un nombre marqué ◇ peut varier sur la carte : cliquez sur le ◇ et le nœud reçoit une prise en losange pour lui ; reliez-y un masque et le réglage prend, à chaque endroit, la valeur du masque à cet endroit (une montagne plus haute au nord, une érosion plus forte sur la roche tendre).

Quand aucun nœud n'est sélectionné, le panneau montre les réglages de tout le graphe : la taille du terrain, sa graine, le niveau de la mer et la résolution à laquelle tournent les simulations dans les aperçus.

![Propriétés du nœud d'un nœud Chaîne de montagnes, sa Hauteur pilotée par un masque relié à sa prise en losange](images/generator-node-settings.png)

## La Visionneuse du générateur {#the-generator-viewer}

La visionneuse montre le nœud visualisé, ou la sortie de carte active, éclairé comme un rendu : un soleil au nord-ouest, des ombres douces, la lumière du ciel dans les creux. **2D** le montre vu d'en haut ; **3D** depuis une caméra qui tourne autour. **Argile** montre la forme seule, en gris neutre, comme le fait Gaea ; **Couleurs** montre les couleurs du sol (l'Albédo qui lui parvient, ou des teintes selon la hauteur quand il n'y en a pas). Un masque apparaît en ambre sur le relief dont il vient ; une couleur, un terrain ou un biome sous forme de ses couleurs sur ce relief. Une image arrive d'abord grossière, puis nette.

- 2D : glissez pour déplacer, faites défiler pour zoomer autour du pointeur, double-cliquez pour revoir tout le terrain.
- 3D : glissez pour tourner autour du terrain, faites défiler pour vous approcher ; tourner garde la distance de la caméra, seule la molette la change.
- **Shift + glisser** fait tourner le soleil, dans les deux.
- En haut à droite de l'image, les réglages les plus souvent modifiés sont à portée de main : **Relief** (son exagération), **Masque** (l'opacité d'un masque sur son relief), la **Résolution**, et en 2D les courbes de niveau.
- L'endroit d'où regarde la visionneuse, en 2D comme en 3D, est gardé dans la carte : elle s'ouvre là où elle était quand la carte a été enregistrée.
- Les options **Voir**, les curseurs à côté de 2D/3D et Argile/Couleurs : elles ne changent que ce que montre la visionneuse, jamais la carte. L'exagération du relief, les courbes de niveau, l'opacité du masque, la hauteur du soleil, le **Fond** de la vue 3D (**Sombre** uni, comme dans Gaea, par défaut, ou le **Ciel**), la **Résolution** (Auto : autant d'échantillons qu'il en faut à l'image, au plus 1024 de côté ; ou 1K, 2K, 4K ou 8K, les deux derniers lourds en mémoire et lents, comme le disent les options).
- Que les vignettes des nœuds soient en argile ou en couleurs est le réglage du graphe **Vignettes des nœuds**, dans Propriétés du nœud quand aucun nœud n'est sélectionné.
- Les points ou la ligne du nœud sélectionné (l'épine d'une chaîne, des sommets) apparaissent sur l'image 2D : glissez-les, double-cliquez pour en ajouter un, clic droit pour en retirer un.
- Ce qui est fait à la carte se tient à part, à droite après un trait : **En direct** montre le résultat du graphe sur la carte du côté Monde pendant qu'on l'édite, sans l'écrire ; **Appliquer à la carte** l'écrit, en une étape qui peut être annulée (voir [Appliquer](#live-and-apply)) ; la flèche à côté contient les autres façons d'écrire le terrain.

La visionneuse s'ouvre en **3D**, sous le ciel. Une carte faite à partir d'un modèle, ou un exemple de l'écran d'accueil, est vue comme son modèle se voit le mieux : son soleil, ses nuages, sa brume et sa mer. Quand la sortie de carte est visualisée, la vue 3D montre tout le résultat de la carte : son relief et ses couleurs, l'eau de ses rivières et de ses lacs (l'entrée Eau), et ses niveaux de roche au-dessus du sol (îles flottantes, surplombs), tels que la carte les aura. La flèche à côté de **Appliquer à la carte** contient **Garder le sol de la carte**, qui écrit ce que le graphe creuse et élève dans des niveaux à part, le sol de la carte restant tel qu'il était (ils peuvent être masqués ou supprimés dans le panneau Niveaux), et **Carte des hauteurs : Enregistrer…**, qui enregistre le terrain à un échantillon par bloc sous forme de carte des hauteurs PNG 16 bits, le noir étant le Y le plus bas du monde et le blanc son plus haut, sans l'écrire dans la carte.

En **3D**, la visionneuse dessine la sortie du générateur sous un ciel à la lumière douce, avec des nuages, la mer au niveau de la mer du monde et les flancs du terrain, avec une caméra que vous tournez, déplacez et zoomez librement. Sa barre en bas ouvre les réglages de rendu (soleil, nuages, brume, exposition), active et désactive les nuages et la mer, cadre le relief et enregistre la vue sous forme d'image. Le fond **Sombre** affiche un arrière-plan sombre uni à la place du ciel.

![La Visionneuse du générateur en 3D, sa barre en bas](images/generator-viewer.png)

## En direct et Appliquer {#live-and-apply}

Avec En direct activé, la carte du côté Monde montre le graphe pendant qu'on l'édite, sans l'écrire : la zone visible d'abord, nette en quelques millisecondes sur la carte graphique, le reste de la carte ensuite ; les simulations tournent d'abord en rapide, puis en exact une fois le graphe au repos. **Appliquer** l'écrit dans la carte en une étape annulable, comme le fait Convert.

**Appliquer à la carte** écrit dans la carte tout ce que transporte la sortie de carte active, en une seule étape que ⌘Z annule en entier :

- le sol (hauteurs, eau, terrains, couleurs sous forme de blocs, niveaux de roche, biomes du climat), fait fenêtre après fenêtre de 1024 blocs, de sorte qu'une grande carte s'écrit sans jamais la tenir entière en mémoire ;
- ce qui va sous terre : les couches de grottes de ses nœuds Cave Layer (marquées comme venant du graphe, mises à jour à la prochaine application, jamais mêlées à celles peintes à la main), les biomes de grotte, et les volumes creusés dans le sol ou ajoutés ;
- ses villages : les structures et les routes de la sortie de carte, posées sur le sol tel qu'il est écrit. Les villages posés par une application précédente sont remplacés ; les structures placées à la main restent.

Une boîte de dialogue montre où il en est (le terrain fenêtre par fenêtre, puis les grottes, puis les villages) ; **Annuler** l'arrête et laisse la carte telle qu'elle était. Une carte de 2048 blocs de côté avec une montagne et son érosion s'écrit en environ une seconde.

Les vignettes et la visionneuse montrent toutes les sortes de sorties : points, lignes, emprises et instances dessinés sur le relief où ils se trouvent, et un volume sous forme de sa coupe un peu sous le niveau de la mer, posée sur le relief.

> 📷 **Capture d'écran :** la carte du côté Monde avec **En direct** activé, le résultat du graphe dessiné sur la carte avant Appliquer, et la boîte de dialogue de progression d'Appliquer.

## MassifScript {#massifscript}

Un graphe peut s'écrire sous forme de texte, et un texte devenir un graphe : le bouton **script** en haut à droite du Graphe du générateur (une page avec `<>`) montre le volet **Script**. **Appliquer** construit le graphe à partir du script (une étape à annuler), **From graph** écrit le graphe ouvert sous forme de script, et **Copier pour l'IA** copie un guide à coller dans n'importe quel chat d'IA (ChatGPT, Claude, Mistral…) : le langage, chaque nœud, des exemples et le graphe ouvert à ce moment. Collez dans le volet le script qu'il vous répond, puis Appliquer. Voir [MassifScript](massifscript.md) et [sa référence](massifscript-reference.md). Un serveur MCP, pour qu'un assistant IA puisse travailler directement sur le graphe dans Massif, est prévu, pas encore livré.

![Le volet Script à côté du Graphe du générateur, le bouton Copier pour l'IA parmi ses commandes](images/generator-script.png)

## Raccourcis du générateur {#generator-keys}

Les raccourcis sont ceux de l'éditeur de nœuds de Blender : Ctrl fait office de ⌘ sur Mac. Ils agissent tant que le pointeur est au-dessus du graphe et qu'aucun champ de texte n'est en cours de saisie (y compris celui du volet Script).

| Touche | Au-dessus du graphe |
|---|---|
| Shift A, clic droit | ajouter un nœud au pointeur |
| Tab | ouvrir le composite sélectionné, ou quitter celui qui est ouvert (au niveau supérieur, sans sélection : ajouter un nœud) |
| double-clic | ouvrir un composite, visualiser un autre nœud |
| Esc | désélectionner ; sans sélection, quitter le composite ouvert |
| V | visualiser le nœud |
| ⌘A | sélectionner tous les nœuds |
| Alt A, ⌘⇧A, Esc | désélectionner |
| ⌘I | inverser la sélection |
| B | sélection par cadre : tracer un cadre à partir de l'appui suivant, au-dessus des nœuds aussi |
| L, Shift L | ajouter les nœuds qui alimentent la sélection, ou ceux qu'elle alimente |
| G | déplacer la sélection avec le pointeur : un clic la pose, Esc ou un clic droit la remet en place |
| Shift D | dupliquer et déplacer les copies avec le pointeur |
| ⌘D | dupliquer à côté |
| ⌘C, ⌘V | copier, coller au pointeur |
| X, Delete, Backspace | supprimer les nœuds sélectionnés (un cadre sélectionné : le cadre, ses nœuds restant) |
| ⌘X | supprimer et reconnecter |
| M | court-circuiter les nœuds sélectionnés, ou arrêter (le mute de Blender) |
| H | replier ou déplier les nœuds sélectionnés |
| ⌘G | faire un composite des nœuds sélectionnés |
| ⌘⇧G, ⌘⌥G | dégrouper le composite |
| ⌘J | encadrer les nœuds sélectionnés |
| F, Home, double-clic sur le fond | montrer tout le graphe |
| . (. du pavé numérique) | montrer les nœuds sélectionnés |
| molette, pincement, + − 0 | zoomer (0 : taille réelle) ; ⌘+ ⌘− ⌘0 dimensionnent toute l'interface |
| ⌘Z, ⌘⇧Z | annuler, rétablir |
