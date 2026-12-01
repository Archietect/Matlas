<!-- source: 9a58d2577cc9138576614290c8deba42a0f1c9e7 -->
# Utiliser Massif {#using-massif}

[← Retour au README](../README.md)

Massif crée des cartes pour Minecraft Java. Vous façonnez le terrain, le peignez, y faites pousser plantes et arbres, creusez des grottes, tracez rivières, routes et villages, puis l'écrivez comme un monde que le jeu ouvre tel quel. Il fonctionne comme WorldPainter (mêmes pinceaux, mêmes calques, mêmes touches, et il ouvre les fichiers `.world`), et ajoute un générateur de terrain à nœuds dans l'esprit de Gaea, une vraie sculpture en 3D, un moteur de rendu par lancer de rayons et bien plus encore.

Ce guide parcourt l'application zone par zone, une page chacune, dans l'ordre où vous les rencontrez : premiers pas, la fenêtre, la carte et ses outils, les vues 3D, les mods et les blocs, l'import et l'export, puis l'enregistrement, le travail à plusieurs, les scripts et les réglages. Le côté **Terrain**, où vit le générateur à nœuds, a [son propre guide](terrain-graphs.md). D'autres pages vont plus loin :

- [Venir de WorldPainter](coming-from-worldpainter.md) : où se trouve chacun de ses outils dans Massif, et [ses scripts](coming-from-worldpainter-scripts.md).
- [Calques](layers.md) : chaque type de calque, ses réglages, et la façon dont ceux de WorldPainter sont lus.
- [Structures et villages](structures.md), et [créer un pack de village](village-packs.md).
- [Importer un monde Minecraft](import-minecraft.md).
- [Travailler à plusieurs sur une carte](versioning.md).
- [Scripts](scripting.md) : les scripts JavaScript de WorldPainter et l'API Lua de Massif.
- [MassifScript](massifscript.md), le graphe de terrain écrit sous forme de texte, et [sa référence](massifscript-reference.md).
- [Tous les nœuds du générateur de terrain](terrain-nodes.md).
- [Comment Massif fonctionne à l'intérieur](internals.md).

Dans l'application, **Aide ▸ Aide de Massif** (F1) contient ce même guide en abrégé, avec une recherche.

Un mot sur les images : elles sont rendues par l'application elle-même (voir `doc_captures_tests.rs`), dans le thème sombre. Les lignes encore marquées **📷 Capture d'écran** désignent une image pas encore prise, et l'endroit de l'application où la prendre.

## Premiers pas {#getting-started}

### Installation {#install}

Les versions pour Windows, macOS (Apple silicon et Intel) et Linux se trouvent sur la [page des versions](https://github.com/M-U-C-K-A/Massif/releases). Téléchargez celle de votre système et décompressez-la.

- **macOS** : déplacez **Massif.app** dans Applications. Les versions ne sont pas signées : la première fois, faites un clic droit sur Massif.app et choisissez **Ouvrir** (ou lancez `xattr -dr com.apple.quarantine Massif.app` dans le Terminal).
- **Windows** : lancez `Massif.exe`. Si SmartScreen vous interroge, choisissez **Informations complémentaires ▸ Exécuter quand même**. Massif n'a pas besoin d'installateur ; il enregistre ses icônes de fichiers pour votre utilisateur au premier démarrage (voir [Dans le Finder et l'Explorateur](#in-the-finder-and-explorer)).
- **Linux** : lancez le binaire `massif` de l'archive.

Massif lit ses blocs, ses textures et ses structures dans **votre propre Minecraft Java** : l'installation du launcher est trouvée toute seule. Rien de Minecraft n'est livré avec Massif. Sans le jeu, Massif fonctionne quand même, avec des couleurs unies à la place des textures ; vous pouvez lui indiquer un jar client dans **Fichier ▸ Jeu et mods…** (voir [Mods et packs de ressources](#mods-and-resource-packs)).

Massif vous prévient quand une nouvelle version sort, une fois par jour au plus (voir [Nouvelles versions](#new-versions)) ; il ne télécharge ni n'installe jamais rien de lui-même.

> 📷 **Capture d'écran :** le menu du clic droit du Finder de macOS sur Massif.app, avec **Ouvrir** en surbrillance (premier lancement d'une version non signée).

### Votre première carte {#your-first-map}

1. Lancez Massif. Il s'ouvre sur l'[écran d'accueil](#the-home-screen). La toute première fois, il demande **Vous venez de WorldPainter ?** : **Oui** dispose la fenêtre comme WorldPainter et reprend ses touches ; **Non** garde la disposition propre à Massif.
2. Choisissez **Nouvelle carte**, donnez-lui une taille (1 024 × 1 024 blocs fait une bonne première carte), un **Relief** (essayez **Collines**) et une **Graine**, puis appuyez sur **Créer la carte** (ou Entrée).
3. La carte s'ouvre sur le côté **Monde**. Prenez **Élever / Abaisser** dans le panneau **Outils** et peignez sur la carte : le bouton gauche élève le sol, le bouton droit l'abaisse. La molette règle la taille du pinceau.
4. Prenez **Peindre le terrain**, choisissez un terrain dans le panneau **Terrain**, et peignez-le. **Couvert du sol** et **Objets** font pousser herbe, fleurs et arbres là où vous les peignez.
5. Regardez le résultat dans la **Vue 3D** (faites glisser pour tourner, la molette pour vous rapprocher, WASD pour voler).
6. **Fichier ▸ Enregistrer** (⌘S, Ctrl+S sous Windows et Linux) la conserve dans un fichier `.massif`.
7. **Fichier ▸ Exporter vers Minecraft…** (⌘E) l'écrit dans votre dossier de sauvegardes Minecraft. Ouvrez Minecraft : le monde est dans la liste du mode solo.

Une courte visite présente la fenêtre la première fois qu'une carte est ouverte ; **Aide ▸ Faire la visite** la remontre.

![Une nouvelle carte Collines dans l'espace de travail Disposition du côté Monde, Élever / Abaisser en main](images/first-map.png)

### Exemples {#samples}

Sous les points d'entrée, **Exemples** crée l'une de trois petites cartes (768 blocs de côté) à explorer tout de suite : **Chaîne alpine**, **Archipel** et **Montagnes flottantes**. Aucune n'est livrée avec Massif : un clic construit la carte à partir de ce modèle du générateur de terrain (quelques secondes), et elle s'ouvre sans rien à enregistrer tant que vous ne la modifiez pas.

### Et ensuite {#where-to-go-next}

- Vous venez de WorldPainter : [où se trouve chacun de ses outils](coming-from-worldpainter.md), et **Aide ▸ Où sont mes outils WorldPainter ?** dans l'application.
- Faire venir un monde : un `.world` de WorldPainter, un monde Minecraft, une carte des hauteurs ou un lieu réel ([Importer](#importing)).
- Créer un paysage à partir de nœuds : [le générateur de terrain](terrain-graphs.md).

## L'écran d'accueil {#the-home-screen}

Massif s'ouvre sur son écran d'accueil, **Qu'allez-vous construire ?**. **Aide ▸ Écran d'accueil**, ou ⌘N (Fichier ▸ Nouveau monde…), y revient depuis une carte, avec **Retour à** *la carte* (Échap) pour y retourner.

À gauche se trouvent les points d'entrée :

- **Nouvelle carte** : les réglages d'une nouvelle carte, au milieu (ci-dessous).
- **Depuis une carte des hauteurs** : une image en niveaux de gris venue de Gaea, de World Machine ou d'un éditeur d'images (PNG 16 bits, JPEG, OpenEXR, `.r16` ou `.r32`) : son **Échelle** en blocs par pixel et les hauteurs que représentent le noir et le blanc (**Le noir est Y**, **Le blanc est Y**). Voir [Cartes des hauteurs](#height-maps).
- **Depuis un lieu réel** : le relief d'un lieu sur Terre, à l'échelle de votre choix. Voir [Lieux réels](#real-places).
- **Ouvrir une carte…** : une carte Massif (`.massif`).
- **Importer depuis WorldPainter…** : un monde WorldPainter (`.world`). Voir [Importer](#importing).
- **Importer un monde Minecraft…** : un monde Minecraft Java, son dossier ou ses fichiers de région (`.mca`). Voir [Importer un monde Minecraft](import-minecraft.md).
- **Exemples** : trois petites cartes faites à partir de modèles (voir [Exemples](#samples)).
- **Cartes récentes** : les cartes ouvertes dernièrement, chacune avec son image et la date de son ouverture. Faites un clic droit sur l'une d'elles pour **Afficher dans le Finder** (**Afficher dans l’Explorateur** sous Windows, **Afficher dans le dossier** sous Linux) ou **Retirer de la liste**.
- **Réglages** (⌘,), et une ligne qui annonce une nouvelle version de Massif quand il y en a une.

Un `.massif`, un `.world` ou une carte des hauteurs déposé sur la fenêtre s'ouvre aussi.

Les réglages d'une nouvelle carte se trouvent à côté d'un aperçu de la carte entière, aussi haut qu'elle (la croix en marque le centre), redessiné à mesure que vous les changez :

- **Nommez votre carte**.
- **Taille** : largeur × profondeur en blocs, en tuiles entières de 128 blocs, jusqu'à 65 536 (262 144 avec **Réglages ▸ Expérimental ▸ Cartes plus grandes**, voir [Réglages](#settings)). Tapez n'importe quel nombre : avec Entrée ou en quittant le champ, il devient le multiple le plus proche et une note le signale (5000 devient 4 992). La chaîne entre les deux les lie pour une carte carrée ; cliquez dessus pour les séparer. La ligne en dessous indique combien de temps il faut pour traverser la carte à pied.
- **Hauteur** : celle de Minecraft (Y −64 à 320) ou plus haute, en sections entières de 16 blocs, jusqu'à Y 2 032 et jusqu'à −2 032 vers le bas (les mondes plus hauts sont accompagnés d'un data pack que l'export écrit).
- **Relief** : une forme de terrain (**Plat**, **Plaines**, **Collines**, **Montagnes**, **Îles**) avec sa hauteur de **Relief**, la taille de ses **Formes** et son niveau de **Sol**, ou un modèle **Du générateur de terrain** (chaîne alpine, continents, archipel…), dont la carte s'ouvre alors sur le côté Terrain avec ses nœuds.
- **Surface automatique** (herbe, sable, roche et neige selon la hauteur et la pente) ou un seul terrain pour tout le sol.
- **Eau** : son **Niveau**, de la **Lave** à la place de l'eau (opaque et lumineuse, ses rives brûlées en basalte et en roche noire), et des **Plages** de sable le long de l'eau.
- **Blocs** : la palette de blocs dont sont faits les terrains : **Vanilla**, la palette d'un mod lu pour cette carte, ou l'une des vôtres (voir [Palettes de blocs](#block-palettes)).
- **Graine**, avec **Une autre graine** : la même graine donne toujours le même terrain.

**Créer la carte** (Entrée) la crée.

[![Nouvelle carte sélectionnée sur l'écran d'accueil, avec les réglages de dimensions, de relief et d'eau, un aperçu en direct et Créer la carte.](assets/workspaces/new-map.webp)](assets/workspaces/new-map.webp)

### La visite {#the-tour}

La première fois qu'une carte est ouverte dans Massif, une courte visite présente la fenêtre en six étapes : les côtés Monde et Terrain, les outils, Réglages du pinceau, la carte 2D, la vue 3D, puis l'enregistrement et l'export. Chaque étape assombrit la fenêtre sauf la partie dont elle parle, et dit quelques mots à côté. **Suivant** et **Reculer** (ou les touches fléchées) la parcourent ; **Passer la visite** ou Échap la termine à n'importe quelle étape. Avec **Ne plus afficher** coché, comme au départ, elle ne revient pas d'elle-même ; **Aide ▸ Faire la visite** la remontre (sur un exemple, depuis l'écran d'accueil). Massif n'affiche aucune autre astuce ni fenêtre surgissante. Avec Réduire les animations activé, la lumière saute d'une partie à la suivante au lieu de glisser.

Avant elle, le tout premier démarrage demande **Vous venez de WorldPainter ?** **Oui** ouvre l'espace de travail WorldPainter (la carte en grand au milieu, les outils à gauche, Terrain, Calques et Pinceaux à droite), reprend les raccourcis clavier de WorldPainter, et montre à la place une visite à part, huit étapes qui vont de l'endroit où WorldPainter mettait chaque chose à celui où Massif la range, puis ce que Massif ajoute. **Non** garde la disposition de Massif et la visite ci-dessus. **Aide ▸ Où sont mes outils WorldPainter ?** remontre cette visite. [Venir de WorldPainter](coming-from-worldpainter.md) donne le tableau complet.

### Le fond de l'écran d'accueil {#the-home-screens-background}

Derrière lui se trouve le fond choisi dans **Réglages ▸ Apparence ▸ Fond de l'accueil**, dans l'un de quatre styles :

- **Arêtes**, par défaut : des chaînes de montagnes vues de loin, l'une devant l'autre, sous une lueur de la couleur d'accent, basse sur la droite, faites de points tramés. Les chaînes dérivent et respirent ; la lueur pulse. **Palette** colore la lueur et les crêtes (**Thème**, l'accent, par défaut ; **Braise**, **Glacier**, **Crépuscule**, **Forêt**), **Hauteur** règle la hauteur à laquelle montent les chaînes (60 à 140 %), **Lueur** l'intensité de la lueur (0 à 150 %) et **Chaînes** leur nombre (3 à 8).
- **Vagues** : des bandes de couleur douces qui montent du bas et se fondent les unes dans les autres. **Palette** (**Thème**, **Flamant**, par défaut, **Lagon**, **Braise**, **Glacier**, **Encre**), **Échelle**, **Fondu**, **Vitesse** et **Direction**.
- **Pixels** : les mêmes vagues en grands pixels carrés, avec une **Taille des pixels**.
- **Prisme** : des colonnes de couleur nettes qui dessinent une **Forme** (**Crête**, **Vallée**, **Marée**, **Pente**, **Lentille**), poussant depuis le côté qu'indique **Direction** et bougeant comme le dit **Mouvement** (**S'étendre**, **Se resserrer**, **Respirer**), dans leurs propres palettes (**Thème**, **Braise**, par défaut, **Ultraviolet**, **Pétrole**, **Cédrat**, **Heure bleue**).

Les textes posés dessus restent toujours lisibles : sous le texte, les couleurs sont ramenées vers celle de la page, et sur Vagues, Pixels et Prisme les réglages de la nouvelle carte reposent sur une surface pleine. Dans le thème clair, les couleurs s'adoucissent en pastels ; en contraste élevé, elles passent à des gris calmes. Le fond bouge à 12 images par seconde au plus, seulement tant que l'écran d'accueil est au premier plan ; avec **Animer l'arrière-plan** désactivé, ou Réduire les animations activé, il reste immobile.

![Réglages ▸ Apparence : la section Fond de l'accueil, avec Vagues choisi et son image en direct](images/settings-appearance.png)

## La fenêtre {#the-window}

La fenêtre de Massif a trois **côtés**, qu'on change en haut à gauche, chacun avec ses propres espaces de travail, retrouvés tels que vous les avez laissés :

- **Monde** : l'éditeur de carte, où vous peignez et façonnez la carte. Ses espaces de travail sont **Disposition** (les outils à gauche, la carte au milieu, la vue 3D, les pinceaux, les terrains, les calques, les niveaux et les infos à droite), **Sculpture** (une grande carte avec les pinceaux et la vue 3D), **Peinture** (des palettes des deux côtés de la carte), **3D** (la vue 3D occupe la scène), **Sculpture 3D** (le monde en 3D avec ses outils), **Cartes** (deux cartes côte à côte, pour comparer des modes d'affichage), **Minimal** (les outils et la carte) et **WorldPainter** (disposé comme WorldPainter).
- **Terrain** : le générateur de terrain à nœuds. Son espace de travail **Générateur** contient les quatre panneaux du [générateur de terrain](terrain-graphs.md), le seul générateur de Massif : une carte faite avec le graphe classique des versions précédentes s'ouvre avec ce graphe converti. Ses cadres s'ajustent à leurs nœuds comme ceux de Blender, Blend, Mix colours et Terrain layers prennent autant d'entrées qu'il y en a de connectées, et le Visionneuse du générateur garde son relief, l'opacité du masque et la résolution à portée de main sur l'image, et sa caméra dans la carte.
- **Rendu** (bêta) : la carte rendue par lancer de rayons sous un vrai ciel et enregistrée en images, dans les espaces de travail **Image fixe** et **Animation** (voir [Rendu](#render)).

[![Éditeur de carte annoté montrant l'empreinte d'un pinceau, des biomes, un village et l'aperçu en diorama.](assets/workspaces/map-editor.webp)](assets/workspaces/map-editor.webp)

Le cercle marque l'empreinte du pinceau. Le diorama à droite montre le village à l'échelle des blocs. [Voir en taille réelle](assets/workspaces/map-editor.webp).

**Réglages ▸ Apparence ▸ Taille de l'interface**, sous Mode compact, rend toute l'interface plus petite ou plus grande, texte et contrôles à la fois : 90, 100, 110, 125 ou 150 %. **⌘+** (⌘= sur un clavier QWERTY, ou le + du pavé numérique) et **⌘−** (Ctrl sous Windows et Linux) la changent depuis n'importe où, Generator Graph compris, et **⌘0** la ramène à 100 % ; sur Mac, **⌃** le fait aussi, c'est-à-dire la touche Windows d'un clavier de PC dont la touche Ctrl agit comme ⌘. Pendant que les touches la changent, la taille s'affiche un instant en haut à droite de la fenêtre (100 % est la valeur par défaut) ; maintenues enfoncées, elles s'arrêtent à 50 % et à 300 %. La taille est conservée pour la prochaine ouverture de Massif.

**Réglages ▸ Apparence ▸ Mode compact**, le premier réglage de la page, ou **Affichage ▸ Mode compact** met le haut de la fenêtre sur une seule rangée, pour les petits écrans : Nouveau, Ouvrir, Enregistrer et Exporter, les côtés, les espaces de travail (qui défilent de côté quand la fenêtre est étroite), puis le titre de la carte sous forme de menu (Informations sur le monde, Point de sauvegarde, Versions, Enregistrer sous) et Versions. Les outils favoris quittent la barre pour le panneau Outils, Annuler et Rétablir pour le menu Édition et ⌘Z, et l'astuce sur l'agrandissement et le déplacement des zones passe dans l'infobulle des espaces de travail. Les espaces entre les panneaux se resserrent aussi.

### Espaces de travail {#workspaces}

Les espaces de travail sont les onglets du haut : des agencements de panneaux. **+** duplique celui qui est au premier plan ; faites un clic droit sur un onglet pour le **réinitialiser** (le remettre tel qu'il était à l'origine, une copie tel qu'était celui dont elle vient), le dupliquer, le renommer ou le supprimer. **Affichage ▸ Réinitialiser les espaces de travail** les remet tous tels qu'à l'origine. La disposition est enregistrée et revient à la prochaine ouverture de Massif.

### Zones et sélecteur de panneaux {#areas-and-the-panel-chooser}

Un espace de travail est fait de **zones**, comme dans Blender. Chaque zone affiche un panneau, et n'importe quel panneau peut aller dans n'importe quelle zone. L'icône placée avant le titre d'une zone ouvre le **sélecteur de panneaux** : tous les panneaux sur une page, en colonnes, avec une ligne qui dit à quoi sert celui qui est sous le pointeur et si une autre zone l'affiche déjà. Une zone vide affiche la même page.

| Section | Panneaux |
|---|---|
| **Affichage** | **Carte** (la carte vue de dessus, pour peindre et façonner), **Diorama** (bêta : la carte vue de dessus comme le jeu la montre, bloc par bloc, et ses grottes), **Vue 3D** (toute la carte en 3D, bloc par bloc), **Sculpture 3D** (construire, creuser et lisser en 3D, ou la parcourir en joueur) |
| **Monde** | **Infos** (ce qui se trouve sous le curseur), **Versions** (les points de sauvegarde de la carte : les restaurer, les ouvrir ou les comparer) |
| **Outils** | **Outils** (tous les outils, une rangée par thème), **Réglages de l'outil** (les options de l'outil en main), **Pinceaux** (des formes pour le pinceau, et des tampons de terrain), **Pinceaux perso** (des pinceaux tirés d'images en niveaux de gris, les vôtres et ceux de WorldPainter), **Réglages du pinceau** (taille, intensité, rotation et endroits où le pinceau peint) |
| **Peindre** | **Terrain** (le bloc au-dessus du sol), **Calques** (couverts du sol, objets et mélanges de terrains), **Packs** (arbres, plantes et mélanges de blocs tout prêts), **Blocs** (tous les blocs du jeu et de ses mods), **Biomes** (ceux du jeu et de ses mods), **Niveaux** (des niveaux qui ajoutent de la roche sur le sol ou la creusent) |
| **Terrain** | **Graphe du générateur**, **Visionneuse du générateur**, **Bibliothèque de nœuds**, **Propriétés du nœud** (voir [le générateur de terrain](terrain-graphs.md)) |
| **Rendu** | **Vue du rendu**, **Soleil et ciel**, **Caméra**, **Sortie du rendu**, **Timeline** |
| **Développeur** | **Développeur** (images, mémoire et processeur, en direct) : avec Réglages ▸ Développeur ▸ Mode développeur activé |

![Le sélecteur de panneaux ouvert sur une zone, chaque section en colonnes, le pointeur sur Calques](images/panel-chooser.png)

### Agencer les zones {#arranging-areas}

- Le menu **⋮** d'une zone la divise, la fusionne avec sa voisine, l'agrandit (Ctrl+Espace) ou la ferme. Maintenez Maj pour un bouton de fermeture en un clic.
- Faites glisser n'importe quel coin d'une zone vers l'intérieur pour la diviser là où vous relâchez : la nouvelle zone s'ouvre du côté de ce coin.
- Faites glisser une zone par son titre sur une autre pour l'y déplacer (sur un bord : à côté d'elle), ou sur son centre pour échanger les deux. Faites glisser les espaces entre les zones pour les redimensionner.
- **Détacher**, dans le menu ⋮, sort la zone de la disposition pour la mettre dans sa propre fenêtre : déplacez-la n'importe où, sur un autre écran, redimensionnez-la par ses bords. **Réancrer** dans son propre menu ⋮, ou la fermeture de sa fenêtre, la remet à côté de la plus grande zone. N'importe quel panneau peut être détaché, la carte, la Vue 3D et la Vue du rendu comprises ; les panneaux détachés sont enregistrés avec leur espace de travail. Là où le système ne donne pas de fenêtres séparées (certains bureaux Linux), un panneau détaché flotte au-dessus de la disposition : faites glisser son titre pour le déplacer, son coin inférieur droit pour le redimensionner, et faites glisser son titre avec Maj enfoncée sur une zone pour l'y ancrer.
- Chaque zone Vue 3D est une vue à part entière, avec son propre mode, son eau et sa caméra : divisez-en une pour regarder la carte dans deux modes côte à côte.

![La zone Pinceaux tirée par son titre au-dessus de la Vue 3D, la zone de dépôt en surbrillance](images/area-drag.png)

### Contrôles des panneaux {#controls-of-the-panels}

Un curseur est une piste fine suivie de sa valeur : cliquez sur la piste pour y sauter, faites glisser la poignée (Maj : plus finement), faites glisser la valeur de côté, ou cliquez dessus pour en taper une. Une zone Outils étroite garde chaque rangée d'outils sur une seule ligne, avec le nom de celui qui est sous le pointeur.

Ce que Massif fait en arrière-plan (enregistrer, exporter, les outils automatiques sur toute une carte) s'affiche en bas à droite de la fenêtre, au-dessus des zones, avec **Annuler** pour les tâches longues. Les messages y apparaissent aussi, puis s'effacent.

### Menus {#menus}

**Massif**, **Fichier**, **Édition**, **Affichage** et **Aide** contiennent toutes les commandes, chaque élément avec son raccourci à côté. Un élément est grisé quand il ne peut pas servir : ce qui agit sur la carte attend tant que l'écran d'accueil est affiché, et tout sauf Quitter attend tant qu'une boîte de dialogue est ouverte ou qu'une carte est en cours d'ouverture.

Sur Mac, ils se trouvent dans la barre des menus en haut de l'écran, comme dans toute application Mac, et la barre du haut de la fenêtre ne garde que ses boutons. **À propos de Massif**, **Réglages…** (⌘,) et **Quitter Massif** (⌘Q) sont dans le menu **Massif**, là où les applications Mac les rangent, et **Aide** propose la recherche des menus du système. **Aide ▸ Rejoindre le Discord…** ouvre [le Discord de Massif](https://discord.gg/2dP7xJb655) dans votre navigateur : questions, cartes à montrer, et `#bug-reports`. ⌘Q demande d'abord confirmation quand la carte a des modifications non enregistrées. Sous Windows et Linux, les menus se trouvent en haut à gauche de la fenêtre, avec Ctrl pour ⌘, et le premier, **Massif**, tient lieu de celui du Mac : **À propos de Massif**, **Réglages…** (Ctrl+,), **Rechercher les mises à jour…** (interroge GitHub tout de suite, quelle que soit la vérification quotidienne, et ouvre Réglages ▸ Mises à jour avec la réponse), puis **Plein écran** (F11) et **Quitter** (Ctrl+Q), qui demande d'abord confirmation comme ⌘Q.

Sur Mac, quitter depuis le Dock (**Quitter** dans le menu de Massif à cet endroit) ou depuis le sélecteur d'applications (⌘Tab, puis Q) demande confirmation comme ⌘Q, Massif passant au premier plan pour cela. De même pour une fermeture de session, un redémarrage ou une extinction, qui attend la réponse : **Enregistrer** ou **Ne pas enregistrer**, et elle se poursuit une fois Massif quitté ; **Annuler**, et elle s'arrête, Massif et sa carte restant tels quels. Le Mac attend deux minutes au plus avant de renoncer à la fermeture de session. S'il n'y a aucune modification à enregistrer, Massif quitte aussitôt.

La barre des menus affiche les raccourcis de Fichier, Édition, Affichage et Aide sans prendre leurs touches : celles-ci vont toujours à la fenêtre, si bien que ⌘Z annule dans la carte, dans un champ de texte ou dans Édition ▸ Minerais comme avant, et que ⌘C, ⌘V et ⌘A fonctionnent dans les champs de texte.

Les menus contiennent toutes les commandes, chaque élément avec son raccourci à côté (⌘ sur Mac correspond à Ctrl sous Windows et Linux) :

- **Massif** (le menu de l'application sur Mac ; le premier menu sous Windows et Linux) : **À propos de Massif**, **Réglages…** (⌘,), **Rechercher les mises à jour…**, **Plein écran** (F11), **Quitter**.
- **Fichier** : **Nouveau monde…** (⌘N), **Ouvrir…** (⌘O), **Importer un monde WorldPainter…**, **Importer un monde Minecraft…**, **Fusionner une carte Massif…**, **Nouveau monde depuis une carte des hauteurs…**, **Nouveau monde depuis un lieu réel…**, **Ouvrir un récent** ; **Enregistrer** (⌘S), **Enregistrer sous…**, **Point de sauvegarde…**, **Informations sur le monde…**, **Rapport d'import…** (après l'import d'un monde WorldPainter), **Jeu et mods…** ; **Partager une image…**, **Exporter une carte des hauteurs…**, **Exporter une région…**, **Exporter la sélection en schematic…**, **Exporter vers Minecraft…** (⌘E) ; **Exécuter un script…** ; **Importer un pack…**, **Exporter un pack…**.
- **Édition** : **Annuler** et **Rétablir** (qui nomment l'étape), **Tout sélectionner**, **Désélectionner**, **Inverser la sélection** ; **Biome auto : toute la carte**, **Peinture auto : toute la carte…** (demande le style), **Règles automatiques…**, **Lisser le terrain…**, **Couvertures de couches en sol…** ; **Toute la carte ▸** (Érosion, Érosion thermique, Rivières, Lacs, Lisser, Accentuer, Terrasses, Strates, Mise à l'échelle et élévation, puis Chute de neige… et Grottes…), **Remplacer un terrain…**, **Relief d'un lieu réel…**, **Importer un masque…**, **Ajouter une image de référence…** ; **Minerais…**, **Analyser la carte…**.
- **Affichage** : le thème (**Suivre le système**, **Clair**, **Sombre**), **Voir toute la carte**, **Afficher les annotations**, **Réinitialiser les espaces de travail**.
- **Aide** : **Aide de Massif** (F1), **Raccourcis clavier**, **Faire la visite**, **Où sont mes outils WorldPainter ?**, **Signaler un problème…**, **Enregistrer les performances…**, **Rejoindre le Discord…**, **Écran d'accueil**.

## La vue de la carte {#the-map-view}

Le panneau **Carte** montre la carte vue de dessus, pour la peindre et la façonner. Déplacez-la avec le bouton du milieu, Espace + glisser ou l'outil **Déplacer** ; zoomez avec Ctrl + molette (⌘ + molette aussi sur Mac) ou en pinçant sur un trackpad ; **Affichage ▸ Voir toute la carte** la montre en entier. La molette seule règle la taille du pinceau, comme dans WorldPainter (voir [Commandes](#controls) pour changer cela). Le pied du panneau donne les coordonnées et la hauteur sous le pointeur, son fichier de région, et le zoom.

![L'en-tête du panneau Carte : ses modes d'affichage et ses boutons de surimpression](images/map-header.png)

### Modes d'affichage et surimpressions {#display-modes-and-overlays}

L'en-tête de la carte choisit ce qu'elle montre :

- **Terrain** : chaque colonne dans la couleur de son terrain, ombrée selon le relief.
- **Hauteur** : les hauteurs sur une échelle de couleurs.
- **Pente** : la raideur du sol, telle que la mesure le filtre de pente du pinceau.
- **Biome** : le biome de chaque colonne, peint ou automatique.
- **Relief** : le terrain ombré comme une carte en relief.
- **Vraies couleurs** : la carte telle qu'elle apparaîtra dans le jeu (voir [Vraies couleurs](#true-colour)).

Prendre **Peindre le biome** affiche le mode Biome, et **Peindre le terrain** le mode Terrain, et la vue revient quand vous changez d'outil ; **Réglages ▸ Apparence ▸ Changer la vue de la carte avec l'outil** désactive ce comportement.

L'en-tête de la carte 2D choisit ce qu'elle montre (Terrain, Hauteur, Pente, Biome, Relief, Vraies couleurs) et ce qui s'y superpose : courbes de niveau, **Marches des blocs** et la grille des chunks (16 blocs), des tuiles (128 blocs) et des fichiers de région (512 blocs). Les bordures des fichiers de région sont les lignes fortes, chaque région nommée dans son coin comme le jeu nomme son fichier (`r.1.-2.mca`), et le pied de la carte ajoute la région de la colonne sous le pointeur : ce qu'il faut savoir pour fusionner des cartes région par région.

Les **courbes de niveau** sont dessinées comme celles de WorldPainter : une ligne sombre pleine tous les 10 blocs, et une plus fine et plus pâle à mi-chemin. La flèche à côté de leur bouton (ou un clic droit dessus) les règle : l'**Intervalle** (5, 10, 20, 50, ou n'importe quel nombre de blocs), leur **Force**, des lignes **Noir** ou **Blanc** (le blanc se lit mieux sur un sol sombre, les ombres du mode Relief), des bords **Nettes** (une ligne sur les blocs où la hauteur franchit un niveau) ou **Lisser** (douces, suivant la forme du sol), et les **Lignes fines entre**. En dézoomant, l'intervalle grandit jusqu'à un multiple rond de celui choisi (20, 50, 100…), pour que les lignes ne se confondent jamais, et les lignes fines n'apparaissent que là où elles ont la place. En contraste élevé, les lignes sont dessinées à pleine force. Les réglages sont conservés pour toutes les cartes.

Avec **Marches des blocs** activé, par défaut, la carte vue de près (un pixel ou plus par bloc) est ombrée d'après la hauteur du bloc supérieur de chaque colonne, comme les cartes du jeu : chaque bloc est comparé à son voisin du côté d'où vient la lumière, si bien qu'une marche d'un bloc est une ligne nette d'un bloc de large, éclairée là où elle fait face à la lumière et dans l'ombre à son pied, et les courbes de niveau suivent les blocs. Désactivé, l'ombrage suit la hauteur lisse à laquelle le sol a été façonné, plus doux et sans les marches. Un peu plus loin, quand un pixel couvre 2 × 2 ou 4 × 4 blocs, la lumière des versants est celle de l'ombrage lisse et chaque marche dessine encore sa ligne par-dessus, plus fine et plus pâle à mesure qu'on s'éloigne ; plus loin encore, quand un pixel couvre 8 blocs ou plus, les deux sont l'ombrage lisse.

### Infos {#info}

Le panneau **Infos** (Monde) est celui de WorldPainter : il montre ce qui se trouve sous le curseur, sur la carte 2D ou dans la vue 3D, et le suit dans ses déplacements, en quatre parties. **Position** : les coordonnées de la colonne, son chunk et son fichier de région, les niveaux qui la contiennent, et si la sélection la prend. **Sol** : sa hauteur (le bloc sur lequel on se tient), l'eau au-dessus et sa profondeur, son terrain et son biome (peint, ou celui qu'appelle le terrain en automatique). **Calques ici** : chaque calque peint à cet endroit — son couvert du sol, son calque d'arbres ou d'objets et celui sous les arbres, sa taille d'arbres, ses poches souterraines, ses marches lissées, les calques combinés qui ont pu le peindre, et ses annotations —, chacun dans sa couleur, avec son intensité quand il en a une (la part des colonnes où pousse un couvert, des carrés où se dresse un arbre, de la roche que prennent les poches). **Mesure** : les résultats de l'[outil Mesure](#measure), tant qu'il y a une mesure.

![Le panneau Infos lisant la colonne sous le pointeur](images/info-panel.png)

Les détails propres au monde — son nom, sa graine, le niveau de la mer, le point d'apparition et la palette de blocs, la taille de la carte, la mémoire qu'elle occupe et le cache de la carte, son fichier — se trouvent dans **Fichier ▸ Informations sur le monde…**.

**Aide ▸ Aide de Massif** (F1) ouvre l'aide : chaque partie de Massif, sujet par sujet, avec une recherche, et les raccourcis clavier.

### Images de référence {#reference-images}

Une image de référence est une image posée au-dessus ou en dessous de la carte 2D pour décalquer, comme la surimpression de WorldPainter : un plan, un croquis, une vraie carte. Elle ne fait que s'afficher : elle ne change jamais le terrain et n'est jamais exportée. **Édition ▸ Ajouter une image de référence…**, ou une image (PNG, JPEG, WebP, BMP, TIFF ou GIF) déposée sur la carte, en ajoute une là où elle tombe ; une image plus grande que la carte y est ajustée, les autres prennent un bloc par pixel.

![Un plan posé sur la carte à demi-opacité, ses poignées sorties pendant son placement](images/reference-image.png)

Le bouton image de l'en-tête de la carte les liste, chacune avec un œil pour l'afficher ou la masquer et un cadenas pour la garder en place ; cliquez sur l'une d'elles pour ses réglages : **Sur la carte** ou **Sous elle** (le relief ombré s'estompe alors par-dessus, d'autant que l'image est opaque), **Opacité**, son **Milieu**, son **Échelle** en blocs par pixel et sa **Rotation**, à taper. Les images sont passives : clics et coups de pinceau vont à l'outil en main, quoi qu'il y ait dessous. Avec l'outil **Déplacer**, ou après **Modifier le placement** dans son menu (jusqu'à la pastille **Terminé** en haut de la carte, ou `Esc`), faites glisser une image pour la déplacer, un coin pour la mettre à l'échelle (le coin opposé reste en place), la poignée au-dessus pour la faire tourner (Maj : par pas de 15°) ; avec Déplacer, faire glisser la carte hors des images déplace toujours la vue. Il peut y en avoir plusieurs. Elles sont enregistrées avec la carte par le chemin de leurs fichiers, retrouvées à côté de la carte quand la carte et ses images sont déplacées ensemble. Chacune est lue une fois et gardée sur la carte graphique avec des mipmaps, réduite au-delà de 8 192 pixels de côté : une grande image ne coûte rien à chaque image affichée, à n'importe quel zoom.

## Les outils {#the-tools}

Le panneau **Outils** contient tous les outils du côté Monde, une rangée par thème. Survolez-en un pour voir sa fiche : une petite animation de ce qu'il fait, puis chaque geste et chaque touche. Le bouton gauche utilise un outil, le bouton droit fait l'inverse (abaisse, gomme, retire). Réglages de l'outil montre les options de l'outil en main, Réglages du pinceau son pinceau. Les touches sont celles par défaut ; **Réglages ▸ Clavier** les change (voir [Commandes](#controls)).

| Groupe | Outil | Ce qu'il fait |
|---|---|---|
| **Sculpter le terrain** | **Élever / Abaisser** (⌥H) | Élève le sol ; bouton droit : l'abaisse. Voir [Sculpter le terrain](#sculpting-the-land). |
| | **Lisser** | Lisse le sol. |
| | **Aplanir** | Aplanit à la hauteur où commence le coup de pinceau. |
| | **Fixer la hauteur** | Met le sol à la hauteur cible. |
| | **Rendre rugueux** | Rend le sol rugueux ; bouton droit : plus lisse. |
| | **Route** | Cliquez des points : une route passe par eux, Entrée la construit. Voir [Routes](#roads). |
| **Peindre** | **Peindre le terrain** (⌥P) | Peint un terrain, ou plusieurs mélangés par un bruit ; bouton droit : retour au terrain propre à la carte. Voir [Peindre le terrain](#painting-terrain). |
| | **Pinceau dégradé** | Peint sur la limite entre deux terrains : ils se fondent à travers les bandes du dégradé. |
| | **Peindre le biome** | Peint un biome ; bouton droit : retour à l'automatique. |
| | **Peinture auto** | Peint ce qu'appelle le terrain : roche sur les falaises, sable sur les rivages… Voir [Biomes et peinture automatiques](#automatic-biomes-and-paint). |
| | **Biome auto** | Met le biome qu'appelle le terrain : plage, forêt, sommets… |
| | **Annotations** | Marque la carte en couleur, pour la planifier : jamais exporté. Voir [Annotations](#annotations). |
| **Sélectionner** | **Sélection rectangulaire**, **Sélection elliptique**, **Sélection au lasso**, **Pinceau de sélection** | Marquent la partie de la carte que changent les autres outils. Voir [Sélections](#selections). |
| **Décor** | **Couvert du sol** | Peint ce qui pousse : herbe, fleurs, neige… Voir [Couverts du sol](#ground-covers). |
| | **Objets** | Peint là où se dressent des objets : arbres, rochers… Voir [Objets personnalisés](#custom-objects). |
| | **Tailles d'arbres** | Marque où poussent buissons, petits, moyens ou grands arbres. Voir [Calques](#layers). |
| | **Poches souterraines** | Peint des poches d'autres blocs dans la roche sous le sol. |
| | **Lissage** | Peint là où Lisser le terrain construit le dessus du terrain en blocs partiels, ou là où il ne le fait pas. |
| | **Calque combiné** | Peint plusieurs calques à la fois : un terrain, un biome, un couvert, des arbres, des poches. |
| | **Structures** | Villages et structures du jeu, placés d'un clic. Voir [Structures et villages](#structures-and-villages). |
| | **Bâtiment** | Un bâtiment d'un village placé depuis un pack : sélectionner, déplacer, tourner, échanger. |
| **Eau** | **Pinceau d'eau** | Pose de l'eau sous le pinceau ; bouton droit : la retire. Voir [Eau](#water). |
| | **Inonder** (⌥F avec les touches de WorldPainter) | Remplit un bassin d'eau ; sur de l'eau, la monte d'un bloc ; bouton droit : la baisse ; Maj : la vide. |
| | **Rivière** | Cliquez une source : l'eau trouve son chemin vers le bas. Voir [Rivières](#rivers). |
| **Souterrain** | **Couche** | Modifie la carte couche par couche, coupée à une hauteur (Page Up, Page Down). Voir [Grottes](#caves). |
| | **Grottes** | Peint là où un calque de grottes creuse ses grottes. |
| | **Biome par hauteur** | Peint n'importe quel biome entre deux hauteurs (grottes luxuriantes, grottes de spéléothèmes, deep dark), ou au-dessus du sol, en le suivant. |
| **Niveaux** | **Tamponner une dalle**, **Effacer une dalle** | Ajoute de la roche au niveau actif, ou l'efface. Voir [Niveaux](#levels). |
| **Navigation** | **Déplacer** | Déplace la carte (aussi : bouton du milieu, Espace). |
| | **Pipette** (⌥Y) | Prend ce qui est sous le curseur pour peindre avec. Voir [La pipette](#the-eyedropper). |
| | **Mesure** | Mesure la longueur, les hauteurs et les pentes d'une ligne, ou la superficie, le volume et la couverture d'une zone. Voir [Mesure](#measure). |
| | **Rayon de trajet** | Des anneaux autour du pointeur : la distance que parcourent les joueurs en un temps donné. Voir [Rayon de trajet](#travel-range). |
| | **Point d'apparition** | Définit où les joueurs apparaissent dans le monde. Voir [Le point d'apparition](#the-spawn-point). |

Les outils nouveaux dans cette version sont signalés dans le panneau jusqu'à ce que vous les essayiez. Dans le panneau **Sculpture 3D**, les mêmes outils fonctionnent en 3D, avec trois qui lui sont propres : **Sculpter**, **Creuser** et **Lisser** (voir [Sculpture 3D](#3d-sculpt)).

![Le panneau Outils, le pointeur sur Pinceau dégradé et sa fiche](images/tools-panel.png)

### Fiches {#cards}

Survolez un outil et sa fiche apparaît : une petite animation en boucle de l'outil au travail sur un bout de terrain dessiné comme la carte — une colline qui monte sous le pinceau, des fleurs qui se répandent, des arbres qui poussent là où on les peint, une rivière tracée point par point et creusée, de l'eau qui monte dans un bassin —, puis ce qu'il fait, ce que fait chaque geste et chaque touche avec lui, et une remarque. La fiche d'un pinceau montre le relief qu'il élève, ombré et marqué de courbes de niveau sur un bloc de sol, tournant lentement d'un côté à l'autre, pour que sa forme se lise facilement. (Comme dans le fork de WorldPainter de l'utilisateur, d'où viennent ces fiches.)

## Pinceaux {#brushes}

Les pinceaux fonctionnent comme dans WorldPainter. Un pinceau a une forme (l'un des douze pinceaux intégrés, un tampon de terrain ou une image), un rayon, une intensité et une rotation :

![Réglages du pinceau avec Limites de hauteur activé : la coupe latérale de la carte montrant la bande sur laquelle agit le pinceau](images/brushes.png)

- **Pinceaux intégrés** : cercle ou carré avec un profil Constante, Linéaire, Sinus, Plateau, Pointe ou Dôme.
- **Tampons de terrain** : des pinceaux de carte des hauteurs générés pour des formes de relief ; utilisez-les avec Élever pour tamponner un sommet, avec Abaisser pour creuser une vallée.
- **Pinceaux personnalisés** : des images en niveaux de gris (le blanc peint, le noir non), étirées sur le pinceau. Massif lit son propre dossier `brushes` (chaque sous-dossier est un groupe) et les dossiers de pinceaux de WorldPainter, sur place.

Les opérations de pinceau s'exécutent tuile par tuile en parallèle, si bien que même un pinceau de 8 000 blocs de large reste réactif et léger en mémoire.

Le contour sur la carte est exact : en zoomant, il suit bloc par bloc les blocs que le pinceau va changer ; en dézoomant, un pinceau personnalisé est détouré à travers chaque pixel de son image. À l'intérieur, le pinceau montre la force avec laquelle il appuie : la carte est plus claire là où il appuie davantage, avec une ligne là où sa force vaut un quart, une moitié et trois quarts — les anneaux d'un pinceau rond doux, les sommets d'un tampon de terrain.

Les **options du pinceau** (dans Réglages du pinceau) limitent l'endroit où agit chaque pinceau, d'après ce que montre la carte :

- **Limites de hauteur** : à ou au-dessus, à ou en dessous, entre ou hors de deux hauteurs, avec en option un fondu sur 4 blocs. Une image montre la carte de côté, coupée d'ouest en est par son point le plus haut, avec la mer en bleu et les hauteurs sur une échelle à côté : le terrain aux hauteurs sur lesquelles agit le pinceau, entre les lignes des limites, est dans la couleur d'accent. Chaque limite est une ligne horizontale, à faire glisser vers le haut ou le bas (Maj : finement) ou à taper. En dessous, la part de la carte sur laquelle agit le pinceau.
- **Seulement sur / sauf sur** : terrains, biomes, eau ou terre ferme, et calques : couverts du sol (fougères, hautes herbes, Frost…), calques d'arbres et d'objets, calques sous les arbres, poches souterraines et annotations. Comme dans WorldPainter, **seulement sur** exige tous les types listés à la fois : un couvert du sol et un terrain (fétuque des prés et terre) veut dire ce couvert sur ce terrain, nulle part ailleurs ; deux éléments d'un même type qui ne peuvent pas partager une colonne (deux terrains, deux biomes, deux couverts du sol) veulent dire l'un ou l'autre. **Sauf sur** évite tout ce qu'il liste. **Ajouter** ouvre une liste à parcourir, par nom ou par type, triée de trois façons : **Sur la carte** (ce que contient la carte d'abord, puis le reste), **Récents** (ce que les filtres ont reçu dernièrement d'abord) ou **A–Z**. La **pipette** à côté prélève sur la carte, comme le « select on map » de WorldPainter : cliquez dessus, puis sur un endroit de la carte 2D ou de la vue 3D ; ce qui s'y trouve — son terrain, son biome, l'eau ou la terre et chaque calque — s'affiche près du pointeur, et celui sur lequel on clique devient le filtre. Elle ne sert qu'une fois : le pinceau revient en main ensuite, et Échap repose la pipette.
- **Pente** : au-dessus ou en dessous d'un angle. Les pentes sont la tendance du versant (un plan ajusté sur 9 × 9 colonnes), pas les marches entre blocs isolés ; le mode Pente de la carte et des vues 3D utilise la même mesure (en 3D, les parois d'une colonne prennent aussi sa couleur, comme en mode Hauteur et Biome).
- **Orientation** : seulement les pentes tournées dans une direction donnée, à un angle près — le côté qu'éclaire le soleil, le côté à l'ombre. Une boussole règle la direction (le nord en haut, comme sur la carte) ; **Soleil** et **Ombre** la prennent d'après la lumière de la carte. Un sol plat n'est orienté nulle part. De la neige sur les versants nord, de la mousse à l'ombre, de la roche blanchie au soleil : un coup de pinceau chacun.
- **Courbure** : des creux ou des bosses, plus profonds qu'un certain nombre de blocs par rapport aux colonnes alentour.

Les options sont lues par carrés de 4 × 4 tuiles en parallèle, chacun avec l'anneau de colonnes autour dont ses tests ont besoin, si bien qu'un pinceau de n'importe quelle taille prend peu de mémoire ; les pentes sont ajustées à partir de sommes le long des rangées, puis le long des colonnes, quelques additions par colonne au lieu des 81 du carré.

### Crayon {#pencil}

**Crayon** (Réglages du pinceau) dessine comme le Pencil de WorldPainter : un trait dur, à pleine force, qui suit la souris bloc après bloc, sans trou si vite qu'elle bouge, avec n'importe quel outil en main — terrain, calque, biome, hauteur. D'un bloc de large, ses blocs se rejoignent par leurs côtés, jamais seulement par un coin (un trait « continu », comme le veulent les routes et les murs) ; **Largeur** le rend large de 3, 5 blocs ou plus.

La molette règle la taille du pinceau ; **Alt** et la molette le font tourner, comme dans WorldPainter (⌘ et la molette aussi sur Mac, Ctrl + Maj ailleurs), 5° par cran, 1° avec Maj ; Ctrl et la molette zooment la carte.

## Sélections {#selections}

Comme dans WorldPainter et les éditeurs d'images, une sélection marque la partie de la carte que changent les outils. La rangée **Sélectionner** du panneau Outils contient quatre outils :

![Une sélection au lasso tracée autour d'une colline, les réglages des outils de sélection à côté de la carte](images/select-tools.png)

- **Sélection rectangulaire** et **Sélection elliptique** : faites glisser sur la carte.
- **Sélection au lasso** : tracez le tour d'une zone ; en relâchant, elle se ferme.
- **Pinceau de sélection** : peignez la sélection avec le pinceau actuel ; le bouton droit (ou Alt) en retire. Le bord doux du pinceau adoucit ce qu'il peint.

Maj ou ⌘ (Ctrl sous Windows et Linux) pendant le glissement ajoute la forme à la sélection, Alt ou le bouton droit la retire, les deux ne gardent que ce que les deux contiennent. Sans touche, la forme fait ce que disent les boutons **Nouveau · Ajouter · Soustraire · Intersection** de Réglages de l'outil (Nouveau par défaut). Pour effacer la sélection, faites un clic droit sur la carte, appuyez sur Échap, ou appuyez sur **Effacer** à côté de ces boutons (⌘D aussi) ; en mode Nouveau, un clic sans glisser l'efface aussi. Échap abandonne d'abord une forme en cours de tracé. Les touches qui ajoutent et retirent se changent dans Réglages ▸ Clavier.

Dès que quelque chose est sélectionné, tout ce qui modifie la carte s'y tient : chaque pinceau (sculpture, peinture, couverts, objets, eau, niveaux, les outils 3D utilisés sur la carte), le remplissage d'Inonder (il s'arrête au bord de la sélection), **Biome auto** et **Peinture auto** sur toute la carte, la peinture par bruit sur toute la carte, et **Édition ▸ Toute la carte** (érosion, rivières, terrasses…). Rien ne change en dehors ; un coup de pinceau entièrement à l'extérieur ne fait rien du tout, et un mot bref au pied de la fenêtre le signale une fois par coup de pinceau, avec le moyen d'agir de nouveau partout (Échap avec un outil de sélection, ou Édition ▸ Désélectionner).

**Adoucissement.** Une sélection pèse chaque colonne, d'entièrement dedans à entièrement dehors. **Adoucir** dans Réglages de l'outil fait s'estomper les nouvelles formes sur autant de blocs de part et d'autre de leur bord (jusqu'à 64), et **L'adoucir** adoucit la sélection existante. Un pinceau agit sur un bord adouci autant que le dit son poids : élever de 10 blocs élève le milieu du bord d'environ 5. Une peinture qui fixe une valeur (un terrain, un biome) la fixe sur cette part des colonnes, de façon dispersée.

**Sélectionner par** prend des colonnes sur toute la carte, comme les lisent les filtres du pinceau : un terrain (celui choisi dans Terrain ou Blocs), une bande de hauteurs, ou des pentes plus raides ou plus douces qu'un angle. Il se combine avec la sélection comme le disent les boutons de mode, si bien que « l'herbe entre 70 et 90 » est une sélection par Terrain, puis une par Hauteur avec Intersection.

**Tous**, **Inverser** et **Désélectionner** sont dans Réglages de l'outil et dans le menu Édition (⌘A, ⇧⌘I, ⌘D ; Ctrl sous Windows et Linux). Chaque changement de la sélection est une étape à annuler.

La carte montre la sélection par un contour en pointillés dont les tirets défilent ; avec Réglages ▸ Accessibilité ▸ Réduire les animations, ils restent immobiles. La sélection est enregistrée dans le fichier `.massif`, dans une section que les anciennes versions ignorent. **Exporter** propose **Seulement la sélection** quand il y en a une : seules les tuiles de 128 × 128 blocs qu'atteint la sélection sont écrites, et les joueurs apparaissent à l'intérieur, un moyen rapide d'essayer une partie d'une grande carte dans le jeu.

## Sculpter le terrain {#sculpting-the-land}

Le groupe **Sculpter le terrain** façonne la hauteur du sol, avec le pinceau choisi dans **Pinceaux** et réglé dans **Réglages du pinceau** :

- **Élever / Abaisser** : le bouton gauche élève le sol sous le pinceau, le bouton droit l'abaisse, selon l'intensité et la forme du pinceau. Avec un tampon de terrain du panneau Pinceaux, un clic tamponne un sommet (ou creuse une vallée avec le bouton droit).
- **Lisser** : égalise le sol, bloc par bloc. Sa force et sa portée sont dans Réglages de l'outil.
- **Aplanir** : met le terrain à niveau à la hauteur où commence le coup de pinceau (ci-dessous).
- **Fixer la hauteur** : met le sol à la **hauteur cible** de Réglages de l'outil (la pipette à côté prend la hauteur sous le curseur).
- **Rendre rugueux** : rend le sol rugueux ; le bouton droit le lisse.
- **Route** : une route nivelée dans le terrain (voir [Routes](#roads)).

Chaque coup de pinceau est une étape à annuler. Les pinceaux s'exécutent tuile par tuile en parallèle, si bien qu'un pinceau de milliers de blocs de large reste fluide. Les mêmes outils sculptent en 3D dans le panneau Sculpture 3D, où Élever / Abaisser pousse la surface le long de sa pente jusqu'à former des surplombs (voir [Sculpture 3D](#3d-sculpt)).

[![Élever / Abaisser avec le contour d'un pinceau personnalisé sur le terrain et sa carte des hauteurs visible à droite.](assets/workspaces/raise-lower.webp)](assets/workspaces/raise-lower.webp)

Avec **Élever / Abaisser** sélectionné, le contour blanc montre l'empreinte du pinceau. Maintenez le bouton gauche de la souris pour élever le sol, ou le bouton droit pour l'abaisser.

### Aplanir {#flatten}

Aplanir met le terrain à niveau à la hauteur où commence le coup de pinceau, comme dans WorldPainter. Ses options dans Réglages de l'outil :

- **Dans les deux sens** (par défaut) élève ce qui est sous cette hauteur et abaisse ce qui est au-dessus.
- **Seulement élever** comble les creux jusqu'à cette hauteur et laisse le terrain au-dessus tel quel ; **Seulement abaisser** rabote le terrain au-dessus de cette hauteur et laisse les creux.
- **Appliquer le thème** repeint le terrain qu'il aplanit avec le terrain qu'appelle sa nouvelle hauteur (du sable au bord de la mer, de l'herbe, de la roche et de la neige plus haut), comme le fait Peindre le terrain avec Alt.

## Peindre le terrain {#painting-terrain}

Un **terrain** est ce dont est fait le dessus du sol : herbe, sable, pierre, un mélange de blocs, ou n'importe quel bloc du jeu ou d'un mod. **Peindre le terrain** en peint un. Réglages de l'outil indique comment :

- **Un terrain** : celui affiché en haut de ses réglages, choisi à cet endroit, dans le panneau **Terrain**, dans le panneau **Blocs**, ou par Alt-clic sur la carte.
- **Bruit** : plusieurs terrains ou blocs à la fois, mélangés par un bruit (voir [Peinture par bruit](#noise-painting)).
- **Zones** : chaque colonne prend le terrain qu'appellent sa hauteur, sa pente et son eau (ci-dessous).
- **Dégradé** : des terrains fondus à travers une limite (voir le Pinceau dégradé ci-dessous).

Le bouton droit ramène le sol au terrain propre à la carte. **Peindre le biome** peint de la même façon un biome du panneau **Biomes**, son bouton droit ramenant à l'automatique.

![L'espace de travail Peinture avec Peindre le terrain en main](images/painting-workspace.png)

### Choisir le terrain {#picking-the-terrain}

Le terrain que pose Peindre le terrain est affiché en haut de ses Réglages de l'outil, avec son image : un clic dessus ouvre une liste à parcourir, avec d'abord les terrains choisis dernièrement, puis les terrains de la carte, puis tous les blocs entiers du jeu (un bloc devient un terrain de la carte la première fois qu'il est choisi). Les panneaux Terrain et Blocs le choisissent aussi, et un Alt-clic prend celui qui est sous le curseur sur la carte.

**Les catégories du panneau Terrain sont les vôtres.** Ses terrains sont listés par catégorie (Herbe et terre, Pierre, l'Importé d'un monde WorldPainter…), chacune se repliant d'un clic sur son titre. Faites glisser un terrain sur une autre catégorie, ou faites un clic droit dessus ▸ **Déplacer vers**, pour l'y ranger, ou dans une **Nouvelle catégorie…** nommée aussitôt. Faites un clic droit sur une catégorie pour la renommer (ou double-cliquez sur son titre), la monter ou la descendre, masquer ses terrains, ou la supprimer (ses terrains vont dans Autres ; aucun n'est retiré). **Masquer de la liste** sort un terrain des listes sans toucher à la carte : il est listé sous **Masqués**, à la fin, où **Afficher dans la liste** le fait revenir. Faites glisser un terrain sur un autre pour le placer avant ou après lui (selon la moitié sur laquelle il est relâché, une ligne de couleur d'accent montre où), dans sa catégorie ou une autre, en une étape à annuler ; l'ordre ne change que les listes, jamais l'export. Clic droit sur un terrain ▸ **Couleur sur la carte** pour choisir sa couleur sur la carte 2D et dans ses vignettes ; **Auto** lui rend sa propre couleur, celle de ses blocs. La carte garde ses catégories, leur ordre, l'ordre et les couleurs des terrains, et les terrains masqués.

**Réglages du terrain.** Clic droit sur un terrain ▸ **Réglages…** (ou double-clic dessus) ouvre ses réglages, comme la boîte de dialogue Custom Material de WorldPainter, pour n'importe quel terrain, y compris ceux qu'a apportés un monde WorldPainter : son **Nom**, sa **Couleur sur la carte**, et la façon dont se mélangent les blocs de sa surface — **Bruit** (chaque bloc indépendamment, selon son nombre), **Taches** (le bloc le plus courant tout autour, chacun des autres en taches arrondies aussi nombreuses que le demande son nombre ; **Taille des taches** en blocs, **Variation** pour les rendre plus grandes ici et plus petites là, **Rugosité** pour effilocher leurs bords) ou **Calques** (des bandes selon la hauteur, chaque bloc épais d'autant de blocs que son nombre, à partir de Y 0 ; **Répéter** les répète, inclinées d'un **Angle X** et d'un **Angle Z**) — et la **Profondeur** de la surface. En dessous, ses blocs avec leur **Nombre** (leur **Épaisseur** en mode Calques) et leur part ; ✕ en retire un, et un identifiant de bloc ou une recherche parmi les blocs du jeu et des mods en ajoute un. L'**Aperçu** montre le mélange de dessus et de côté à mesure que vous le changez. **Appliquer** définit le terrain, en une étape à annuler ; les couches sous la surface restent telles quelles.

**Les blocs de votre jeu et de vos mods, comme terrains.** Sous les terrains de la carte, **De votre jeu et de vos mods** liste les blocs qui font du sol, par source et par catégorie (Minecraft · Pierre, Conquest Reforged · Terre, sable et neige…), chaque groupe replié au départ : des cubes entiers et opaques de pierre, de terre, de bois ou de construction, pas de verre, de lampes, de meubles, de portes, de dalles ni de plantes. Cliquez sur l'un d'eux pour peindre avec : il devient un terrain de la carte, dans la catégorie de son groupe, et figure désormais parmi les terrains (un bloc déjà terrain de la carte n'est pas listé deux fois). **Chaque bloc** liste aussi les autres, et une recherche parcourt tous les blocs. Quand les mods sont lus, les terrains **Importé** d'un monde WorldPainter se rangent en un clic (**Ranger … terrains importés par mod et par sorte**, en haut du panneau) dans les catégories de leurs blocs ; ceux dont le bloc n'est pas lu restent dans Importé. Le panneau Blocs liste toujours tous les blocs, pour qui veut le catalogue complet.

**Un monde WorldPainter fait des blocs d'un mod.** Le rapport d'import nomme les mods dont sont faits les blocs du monde et qui ne sont pas encore lus, et propose de les lire d'abord (depuis une instance trouvée sur cet ordinateur, ou **Jeu et mods…**) : leurs vraies couleurs, le rangement des terrains importés et les couverts des calques rendus propres au sol sous forme des blocs du mod.

### Dépeindre {#unpainting}

Le bouton droit de Peindre le terrain ramène le terrain au terrain propre à la carte : celui dont une nouvelle carte a été remplie (**Un terrain** dans les réglages de la nouvelle carte), ou, sur une carte faite avant que Massif le conserve, celui qui couvre presque toute sa terre ferme. Réglages de l'outil ▸ **Bouton droit** l'affiche ; un clic dessus ouvre la liste des terrains et des blocs pour en choisir un autre, conservé avec la carte. Sur une carte dont les terrains viennent de sa hauteur, ou avec **Par la hauteur**, le bouton droit remet ce qu'appellent les zones de la carte (voir [Zones](#zones)). Dans Sculpture 3D, l'inverse de Peindre fait de même.

### Quand la peinture ne se voit pas {#when-the-paint-does-not-show}

Certaines parties de la carte peuvent garder leur aspect sous un coup de pinceau. Une fois le coup de pinceau terminé, un mot au pied de la fenêtre indique quelle part ne montre aucun changement, et pourquoi :

- **Un couvert du sol recouvre le terrain.** Un couvert qui pose des blocs sur le sol (sable, gravier, couches : les couverts du sol personnalisés d'une carte WorldPainter arrivent ainsi) reste par-dessus le terrain peint en dessous, quel qu'il soit, sur la carte et dans le jeu. Le terrain est tout de même peint. Gommez le couvert avec le bouton droit de **Couvert du sol**, ou masquez-le dans le panneau Calques pour voir le terrain en dessous.
- **Un niveau se trouve au-dessus de celui qui est peint.** Choisissez ce niveau dans le panneau Niveaux pour le peindre.
- **Un calque est verrouillé.** Couvert du sol et Objets laissent tels quels les blocs d'un calque verrouillé : déverrouillez-le dans le panneau Calques.
- **Le filtre du pinceau** (Seulement sur, Sauf sur, les hauteurs, les pentes) laisse de côté les colonnes qu'il ne laisse pas passer.
- **Le calque est masqué** sur la carte : il est peint, et se voit une fois réaffiché.

Le panneau Infos dit la même chose de la colonne sous le curseur, pour l'outil en main.

### Remplacer un terrain {#replace-terrain}

**Édition ▸ Remplacer un terrain…** peint chaque colonne d'un terrain avec un autre, sur toute la carte, ou seulement dans la sélection quand il y en a une (selon son poids). Choisissez le terrain à remplacer et celui qu'il devient, chacun dans une liste par catégorie avec une recherche ; **Remplacer** passe sur la carte et constitue une étape à annuler. C'est ainsi que deux terrains faits du même bloc (l'Importé d'un monde WorldPainter et celui d'un mod) n'en font plus qu'un : le terrain remplacé reste parmi les terrains de la carte, à masquer des listes du panneau Terrain. Clic droit sur un terrain dans le panneau Terrain ▸ **Le remplacer…** ouvre la même fenêtre avec ce terrain choisi.

### Zones {#zones}

Les **Zones** de Peindre le terrain (parmi **Un terrain**, **Bruit**, **Zones**, **Dégradé**) peignent chaque colonne avec le terrain qu'appelle sa zone : selon la hauteur de son bloc supérieur, sa pente et l'eau au-dessus. Le bouton droit avec **Par la hauteur** remet la même chose. Les zones s'affichent sous **Zones** dans Réglages de l'outil, chacune avec l'endroit où elle s'applique (`y 140–200 · under 50°`, `under water, 4–6 deep`), lues de haut en bas : la première zone qui prend une colonne la peint, et une colonne qu'aucune zone ne prend garde son terrain. **Bords irréguliers** casse les lignes entre zones, de quelques blocs vers le haut et vers le bas.

Des préréglages pour commencer :

- **Classique** : comme est peinte une nouvelle carte : herbe, sable le long de l'eau, roche sur les falaises, sol rocailleux puis neige en altitude.
- **Plaines** : herbe, terre stérile sur les pentes plus raides, roche sur les falaises.
- **Montagne** : herbe en bas, gravier sur les pentes raides, pierre sur les falaises et au-dessus de la limite des arbres, neige sur les sommets.
- **Mesa** : sable rouge sur le plat, bandes de terre cuite de toutes les couleurs le long des pentes, terre stérile sur les hauts plateaux.
- **Désert** : sable, grès sur les pentes et sous l'eau.
- **Taïga** : podzol, gravier le long de l'eau, terre stérile sur les pentes, pierre sur les falaises, neige en altitude.
- **Côte** : sable le long de l'eau, gravier et pierre sur les falaises marines, herbe à l'intérieur des terres.

**Modifier ces zones** fait du préréglage celui de la carte (**Personnalisé**) : cliquez sur une zone pour changer son terrain (la même liste que plus haut), si elle est sur la terre ferme ou sous l'eau, ses hauteurs (Y sur la carte) ou sa profondeur sous l'eau, et sa pente en degrés ; montez-la ou descendez-la, retirez-la, ou **Ajouter une zone**. Les zones sont enregistrées avec la carte ; le bouton disquette les enregistre sous un nom dans les réglages, pour peindre d'autres cartes avec (**Enregistré**).

Sous l'eau, rien de ce qui ne pousse qu'à l'air libre n'est jamais peint — herbe, podzol, mycélium, mousse, neige —, quoi que dise une zone : les zones faites pour le dessous de l'eau s'en chargent, ou sinon les fonds du jeu selon la profondeur : sable, puis argile, terre, et gravier en profondeur. Un lac au-dessus de la mer est sous l'eau lui aussi. Sous une mer de lave, roche noire et basalte. (L'export pose déjà de la terre au lieu d'herbe, de podzol ou de mycélium partout où de l'eau les recouvre.)

### Pinceau dégradé {#gradient-brush}

![L'éditeur du Pinceau dégradé sur le dégradé du croquis des terraformeurs : mousse, terre stérile, podzol et herbe sur une barre avec leurs textures, les arrêts et points médians en dessous, le repère du bord au-dessus, une transition en taches choisie, un carré et une bande montrant le résultat](assets/renders/gradient-editor.jpg)

![Les Réglages de l'outil du Pinceau dégradé à côté de la carte](images/gradient-brush.png)

Le **Pinceau dégradé** (dans les outils Peindre, à côté de Peindre le terrain : une vignette qui s'estompe, marquée d'un point jusqu'à ce qu'on l'essaie ; ou **Dégradé** en haut des Réglages de l'outil de Peindre le terrain, à côté de **Un terrain** et **Bruit**) fond deux terrains sur leur limite au lieu de laisser une ligne nette. Peignez d'abord les terrains de base — des plaques de roche dans l'herbe, une fosse sombre —, puis faites glisser le Pinceau dégradé sur la limite : la roche, puis une bordure d'autres blocs, puis l'herbe.

Un dégradé est une liste de terrains en **bandes** de tant de blocs, A → B → C → D, et entre chacune une **transition** :

- **Coupure nette** : une ligne franche.
- **Bruit** : un bord irrégulier, chaque terrain empiétant sur l'autre. **Intensité** règle jusqu'où, **Échelle** la taille de ses doigts.
- **Taches** : des taches du terrain suivant, de toutes tailles, de plus en plus denses jusqu'à se rejoindre, avec des taches du premier laissées dedans. **Densité** règle leur nombre, **Taille des taches** la taille des plus grandes.

Chaque transition a aussi un **point médian**, comme entre deux arrêts du dégradé d'un éditeur d'images : là où les deux terrains sont moitié-moitié. Déplacé vers le premier terrain, le suivant s'y avance davantage ; vers le suivant, le premier s'étend plus loin. Une bande peut être n'importe quel terrain de la carte, un mélange de terrains, ou n'importe quel bloc du jeu ou des mods lus dans Blocs (ceux de Conquest Reforged, par exemple) : un bloc devient un terrain la première fois qu'il est choisi.

**Sur un bord**, le mode principal du pinceau, chaque colonne prend la bande qu'indique sa distance à la limite. Les bandes avant le **bord** se trouvent du côté du premier terrain du dégradé, celles d'après du côté de son dernier ; par défaut, le bord tombe dans la première transition, si bien que le premier terrain garde son sol et que les autres l'entourent. La limite est cherchée à portée du pinceau, entre le premier terrain du dégradé et son dernier, telle qu'elle était avant que le pinceau peigne là, et seuls ces deux terrains sont peints : ses terrains intermédiaires sont la transition qu'il a posée, et un terrain qu'il ne peint pas (une plage, un champ) reste tel quel, de même que le sol sous l'eau (le dégradé s'arrête au bord de l'eau). Cliquer à nouveau sur le même bord peint la même chose : le pinceau se souvient de la limite trouvée jusqu'à ce que le sol soit changé par autre chose, et un pinceau doux ne fait que compléter la bordure que son premier clic a laissée à moitié peinte. Au-delà des extrémités du dégradé, le sol est laissé tel quel. **Variation** élargit et resserre les bandes le long du bord, pour qu'une bordure soit large ici et mince là comme sur un vrai sol ; le bord lui-même reste où il est. Avec une sélection, le dégradé part plutôt du bord de la sélection. **Depuis le centre** le pose du centre du pinceau (son début) à son pourtour (sa fin) : une plaque avec un cœur et des anneaux. Le bouton droit peint le dégradé dans l'autre sens.

![Une fosse sombre dans l'herbe, puis entourée d'andésite et de gravier qui se fondent dans l'herbe après un clic du Pinceau dégradé](assets/renders/gradient-patch.jpg)

Il respecte la sélection, les filtres du pinceau, son intensité et ses bords doux, et un coup de pinceau est une étape à annuler. Le dégradé est posé en coordonnées du monde, à partir de la graine de la carte et de la sienne : le même coup de pinceau peint le même sol, et des coups côte à côte se rejoignent sans raccord. Un pinceau de milliers de blocs de large est calculé par carrés de 1 024 blocs à la fois.

**Modifier…** ouvre l'éditeur du dégradé. Les **Préréglages** en haut sont les dégradés intégrés, les vôtres et ceux de la carte : un clic part de l'un d'eux. La barre montre les bandes et les transitions avec les vraies textures des blocs et leur largeur en blocs. Faites glisser un arrêt sous la barre pour faire passer des blocs d'un segment à son voisin ; cliquez sous la barre entre deux arrêts pour en ajouter un à cet endroit, ce qui divise la bande ; faites glisser le losange d'une transition pour déplacer son point médian, et le repère au-dessus de la barre pour déplacer le bord. Cliquez sur un segment pour choisir son terrain, taper sa largeur ou choisir sa transition et ses réglages. Un carré et une bande le long d'un bord montrent le résultat à mesure qu'il change. **Enregistrer** garde le dégradé parmi les vôtres (dans toutes les cartes) et dans la carte, qui garde chaque dégradé avec lequel elle est peinte. **Exporter…** l'écrit sous forme de `.massifpack` avec les terrains dont il a besoin ; **Importer…** en lit un. Les dégradés intégrés sont un point de départ : Rock to grass (une bordure vert doré de mousse autour de la roche), Pit to grass (deux gris autour d'une fosse sombre), Deciduous forest to grass (une coupure nette, un bruit et des taches sur 30 blocs) et Rivage. Les dégradés voyagent aussi dans les packs : **Fichier ▸ Exporter un pack…** propose les dégradés de la carte, et un dégradé choisi dans le panneau Packs ajoute ses terrains à la carte et peint avec.

### La pipette {#the-eyedropper}

La **Pipette** (⌥Y, dans le groupe Navigation) prend ce qui est sous le curseur pour peindre avec, comme celle de WorldPainter : un clic liste, près du pointeur, le terrain, le biome et chaque calque à cet endroit ; celui qu'on choisit est mis en main avec son outil (là où il n'y a qu'un terrain, il est pris aussitôt). **Maj + clic** prend à la fois le terrain, la hauteur et l'eau, et revient à l'outil précédent. Elle fonctionne aussi dans les vues 3D. **Alt + clic** avec Peindre le terrain prend le terrain sous le curseur sans changer d'outil, et la petite pipette à côté d'un filtre de pinceau ou d'un champ de hauteur prélève pour ce seul champ.

### Mesure {#measure}

L'outil **Mesure** (dans le groupe Navigation) mesure la carte, un bloc valant un mètre comme dans le jeu. Choisissez **Trait** ou **Zone** dans Réglages de l'outil.

- **Trait** : faites glisser sur la carte, ou cliquez de point en point et double-cliquez (ou appuyez sur Entrée) pour finir ; le pointeur tient lieu de point suivant en attendant, et Retour arrière reprend le dernier. Une étiquette sur le trait indique sa longueur, son dénivelé du début à la fin (↑ en montée, ↓ en descente, en blocs) et sa pente moyenne, par exemple « 21.06 km · ↓54 blocks · slope 10 % » ; pointez l'étiquette pour savoir combien de temps prend le trajet. Le panneau Infos donne sa **Distance** sur la carte, sa longueur **Le long du sol** (en montant et descendant les pentes), sa **Hauteur** à chaque extrémité, les blocs gravis et descendus le long d'un chemin de points, sa **Pente moyenne** et sa **Pente max** (sur 4 blocs), en pourcentage et en degrés, et le **profil** du terrain en dessous, l'eau figurée au-dessus du sol : pointez le profil et la carte marque l'endroit. En dessous, son **Temps de trajet, en ligne droite**, pour chaque façon de se déplacer dans le jeu (voir plus bas), avec les jours Minecraft qu'il prend une fois au-delà d'un (un jour dure 20 minutes).
- **Zone** : faites glisser autour d'une partie de la carte (un lasso), ou cliquez ses coins et cliquez de nouveau le premier (ou appuyez sur Entrée) pour la fermer. Le panneau Infos donne sa **Zone** (en m², en km² au-delà d'un million), son **Périmètre**, ses hauteurs la plus basse, la plus haute et moyenne, les blocs de sol **au-dessus** d'un niveau et l'espace **dessous** — ce que l'aplanir enlèverait ou apporterait —, comptés depuis son **Sol le plus bas**, le **Niveau de la mer** ou **Une hauteur** de votre choix (Réglages de l'outil ▸ Volume compté depuis), la part qui est sous l'eau, et ce qui la couvre : ses terrains, ses biomes et ses calques, chacun avec sa part. Une zone de millions de blocs est lue une colonne sur plusieurs, et le signale.

Les mesures fonctionnent aussi dans les vues 3D : chaque clic ajoute un point sur le terrain, un double-clic ou Entrée termine. Une mesure n'est jamais enregistrée avec la carte. Elle s'affiche tant que l'outil est en main ; **Garder à l'écran** la laisse sur la carte et dans le panneau Infos avec les autres outils. **Échap**, un clic droit ou **Effacer** l'efface.

### Rayon de trajet {#travel-range}

L'outil **Rayon de trajet** (dans le groupe Navigation) dessine des anneaux autour du pointeur sur la carte, et sur le terrain dans les vues 3D : la distance que parcourent les joueurs en un temps donné, pour leur concevoir une carte (à quelle distance peuvent se trouver les villages, une base et ses ressources). Chaque anneau porte son temps, sa façon de se déplacer et son rayon. Les distances sont droites et à plat, à vol d'oiseau, si bien qu'un anneau est le plus loin qu'on aille, à moins qu'il ne suive le terrain. Cliquez pour épingler les anneaux à cet endroit ; Échap, un clic droit ou **Détacher** les libère.

Réglages de l'outil liste les anneaux (deux au départ : un et deux jours Minecraft à pied), chacun avec un temps en **minutes** ou en **jours MC** (un jour Minecraft dure 20 minutes), une façon de se déplacer et sa portée ; **Ajouter** en ajoute un, jusqu'à huit. **Distances** affiche les distances en mètres et kilomètres (un bloc vaut un mètre) ou en pieds et miles, et les vitesses des façons de se déplacer en km/h ou en mph.

**Suivre le relief**, pour la marche, le sprint, le sprint sauté, le cheval et le bateau, plie un anneau au terrain : il devient la limite de ce qu'on atteint en son temps depuis le centre, par le chemin le plus rapide. À pied ou à cheval, le chemin est plus lent en montée (une pente de un sur deux prend deux fois plus de temps), plus lent en descendant un sol très raide, arrêté par les falaises (une montée de plus d'un bloc pour un bloc de distance, une chute de plus de trois) et l'eau se traverse à la nage à 2,2 blocs par seconde ; un bateau reste sur l'eau. Le terrain est lu sur une grille d'environ 512 cellules de côté au plus autour du centre (une cellule d'un bloc de large pour un anneau de 256 blocs, de 32 blocs de large pour une journée de marche), à l'écart de l'interface : l'anneau suit le pointeur un instant plus tard, et le dernier reste affiché jusqu'à ce que le suivant soit prêt. Élytres, wagonnets et bateaux sur la glace restent des cercles. Les vitesses, d'après le Minecraft Wiki (Java Edition), en blocs par seconde :

| Façon de se déplacer | Vitesse |
|---|---|
| À pied | 4.317 |
| Au sprint | 5.612 |
| Sprint sauté | 7.127 |
| Cheval rapide | 9.5 (les chevaux vont de 4.8 à 14.2) |
| Bateau sur l'eau | 8 |
| Bateau sur la glace | 40 (glace compactée) |
| Wagonnet | 8 (rails de propulsion) |
| Élytres et fusées | 33.5 (vol en palier) |

### Le point d'apparition {#the-spawn-point}

L'outil **Point d'apparition** (dans le groupe Navigation), comme l'outil Spawn de WorldPainter, définit où les joueurs apparaissent la première fois qu'ils rejoignent le monde. Cliquez sur la carte 2D ou sur une vue 3D : le point d'apparition se place sur le sol de cette colonne, ou sur l'eau au-dessus, en une étape à annuler. Une épingle le marque sur la carte et dans les vues 3D (dans la couleur d'accent tant que l'outil est en main) ; faites-la glisser sur la carte pour le déplacer. Avec l'outil Déplacer ou celui-ci, un clic droit sur la carte ouvre un menu avec **Placer l’apparition ici**. Le point d'apparition est dans l'Overworld ; **Fichier ▸ Informations sur le monde…** affiche et règle ses coordonnées, et le **Point d'apparition** de l'export peut toujours en définir un autre pour un seul export.

## Peinture par bruit {#noise-painting}

Peindre le terrain peut poser plusieurs terrains ou blocs à la fois, mélangés par un bruit (Réglages de l'outil ▸ **Bruit**), comme le font les peintres à bruit d'Axiom et d'autres éditeurs : de l'herbe avec des plaques de terre stérile et de podzol, de la pierre veinée de gravier, de la terre racinée dans de l'andésite, un patchwork de champs. Le bruit a une **forme** — **taches**, **filons**, **taches**, **cellules** ou **bandes** ondulantes —, un type (bruit **simplex**, **Perlin** ou **valeur**), une **taille**, des **octaves**, une **lacunarité** et un **gain** pour son détail, un **étirement** et une **direction** pour l'allonger en traînées ou en bandes, des bords doux ou nets et une graine.

![Peindre le terrain en mode Bruit : trois terrains et leurs parts](images/noise-painting.png)

Les blocs forment une liste, dans l'ordre — les voisins dans la liste se rencontrent sur le sol, comme dans un dégradé —, chacun avec sa **part du sol** : les parts font toujours 100 %, et chaque bloc couvre sa part quel que soit le bruit (le motif apprend sa propre répartition et peint par rang). Faites glisser l'icône d'un bloc pour le déplacer dans la liste ; cliquez sur son nom pour mettre un autre bloc à sa place ; **Ajouter un bloc** propose les terrains de la carte et tous les blocs entiers du jeu installé (un bloc devient un terrain la première fois). Des images montrent le sol qu'il peint, son bruit, et la façon dont les valeurs du bruit se répartissent entre les blocs ; survolant la carte, le pinceau montre ce qu'il peindrait avant le premier coup. Des préréglages (Prairie, Sol de forêt, Sol rocheux, Chemins de gravier, Rochers enneigés, Dunes, Champs) sont un point de départ, et tout motif peut être enregistré sous un nom.

Il peint avec le pinceau de chaque outil — sa forme, sa taille (jusqu'à un rayon de 4 096 blocs, 10 000 avec **Réglages ▸ Expérimental ▸ Pinceaux plus grands** : tapez-la dans Réglages du pinceau, ou faites défiler), son intensité et ses options —, et **Peindre toute la carte** le pose sur chaque colonne du niveau actif en arrière-plan, là où les options du pinceau le permettent (seulement sur l'herbe, une bande de hauteurs, une pente…), en une étape à annuler. Le motif est posé en coordonnées du monde : des coups côte à côte se rejoignent sans raccord, et repeindre un endroit donne les mêmes blocs.

**Fondu** fait de la liste un dégradé ordonné : les voisins dans la liste sont tramés l'un dans l'autre, bloc par bloc, à travers leurs parts. À 0, les blocs se rencontrent en bandes nettes (avec le bord irrégulier que donne **Bords doux**) ; à 100 %, chaque bloc se fond dans le suivant sur toute l'étendue de leurs parts, si bien que terre 30 %, terre stérile 30 % et herbe 40 % vont de la terre à l'herbe en passant par la terre stérile sans ligne nette, et jamais de terre à côté d'herbe. Le tramage est lui aussi semé par la position dans le monde : les coups se rejoignent toujours.

Le même mélange est un nœud du graphe de terrain, **Noise paint** (une sortie) : son bruit, ses blocs dans l'ordre avec leurs parts, et les préréglages — ceux intégrés et ceux enregistrés depuis le pinceau ou depuis le nœud, une seule liste pour les deux, si bien qu'un mélange fait avec le pinceau peut être posé par un graphe et inversement. Son entrée de masque indique où il peint (tramé là où le masque est entre 0 et 1) ; sans masque, il peint partout. Les sorties placées sous lui dans le graphe peignent par-dessus.

## Biomes et peinture automatiques {#automatic-biomes-and-paint}

Deux outils du groupe Peindre travaillent à partir de ce qu'est déjà la carte,
au pinceau (avec ses options) ou sur toute la carte d'un coup :

![Biome auto en main au-dessus de la carte](images/auto-biome.png)

- **Biome auto** lit le terrain et lui donne des biomes. Chaque colonne est
  l'un de vingt types de terrain, reconnu à son eau (profonde, peu profonde,
  ou bordée d'une rive proche des deux côtés : une rivière), à sa hauteur
  au-dessus de la mer (plaine basse, collines, montagnes, sommets), à sa pente
  (les falaises sont de la roche, quoi qu'il y pousse) et à la matière de son
  sol (herbe, sable, sable rouge, neige, mousse, boue, mycélium, podzol,
  pierre) ; le sable au bord de l'eau est une plage, et le sable loin de l'eau
  n'est un désert que là où le sable est partout autour (sept dixièmes du sol
  sec dans un rayon de 48 blocs) : une tache de sable dans une plaine reste la
  plaine. Chaque type a un biome. Une colonne garde le biome qu'elle a quand
  son sol s'accorde avec lui : un désert sur du sable (tel que le peint le
  climat du Générateur de terrain), des badlands sur du sable rouge, une savane,
  une taïga ou une jungle sur de l'herbe, des biomes enneigés sur de la
  neige ; repeinte autrement (de l'herbe sur un désert), elle est relue. Une
  carte remplie de roche est lue d'après la forme de son terrain à cet
  endroit : son remplissage n'en dit rien. Une carte faite surtout de sable
  est un désert, de neige une terre enneigée. Les Réglages de l'outil
  indiquent ce que représentent les couleurs de l'aperçu : chaque biome que
  donnent les règles, avec les types de terrain qui le reçoivent.
- **Peinture auto** va dans l'autre sens : chaque biome a un terrain pour son
  sol, un pour ses falaises et un pour ce qui se trouve sous son eau. Là où
  aucun biome n'est défini, le sol est peint selon le terrain qu'il est :
  au-dessus de la hauteur des sommets (140 blocs au-dessus de la mer),
  l'herbe, le sol forestier et la roche deviennent des sommets gelés, de la
  neige avec la pierre du jeu là où c'est trop raide pour la neige (55° et
  plus) ; en dessous, la roche raide des montagnes est de la pierre. Son
  **Style**, en haut des Réglages de l'outil, est **Suivre le biome** par
  défaut ; les autres styles peignent selon la seule forme du terrain, quels
  que soient les biomes, de sorte qu'un désert peut être peint comme une
  jungle : **Forêt tempérée**, **Jungle**, **Montagne**, **Désert**,
  **Badlands**, **Taïga**, **Enneigé**, **Savane**, **Côte** et **Marais**
  donnent chacun un terrain au rivage, au sol sous les collines, aux
  collines, aux montagnes, aux sommets, aux falaises et à ce qui se trouve
  sous l'eau (les hauteurs et pentes des **Règles…**). **Personnalisé** les
  règle un par un (une partie laissée sur **Dessous** prend celle du
  dessous), en partant du style affiché ; **Enregistrer comme préréglage** le
  garde sous un nom de votre choix, dans le menu avec les autres, et
  **Supprimer** l'en retire. **Changer…** fait un style personnalisé de
  celui qui est affiché.

Édition ▸ **Peinture auto : toute la carte…** demande d'abord le style : un
menu **Style** qui les propose tous (Suivre le biome, ceux de Massif, vos
préréglages, et Personnalisé dès qu'il a des terrains), réglé sur celui de
l'outil, avec une ligne sur ce que peint celui qui est choisi ; **Peindre**
peint toute la carte dans ce style, et l'outil le prend aussi, de sorte que le
pinceau continue dans le style où la carte a été peinte. **Toute la carte**,
dans les Réglages de l'outil, peint dans le style choisi juste au-dessus,
sans rien demander.

Sur toute la carte (**Toute la carte** dans les Réglages de l'outil, ou
Édition ▸ Biome auto : toute la carte et Peinture auto : toute la carte…), ils
tournent en arrière-plan, avec une barre de progression et un bouton Annuler
devant la carte, et leur résultat est une seule étape à annuler ; la carte est
lue par carrés de 4 × 4 tuiles et jamais décodée en entier (une carte de
44 544 × 33 536 blocs prend environ 15 secondes). Survolant la carte, tous
deux montrent ce qu'ils changeraient avant que rien ne soit peint : sous le
pinceau, les colonnes qui changeraient, dans leur nouvelle couleur, et celles
qui ont déjà ce que le terrain demande (peintes par un coup précédent, ou
ainsi depuis le départ) hachurées, de sorte que tout le pinceau apparaît ;
une barre sous la carte nomme ce que deviennent les colonnes, avec leurs
couleurs, et quelle part du pinceau reste telle quelle. Les biomes ne
s'affichent pas sur la carte en mode Terrain : son mode Biome les montre. Un
coup change chaque colonne du cœur du pinceau (tout le pinceau à 100 %
d'intensité, avec un bord fondu en dessous), et indique combien il en a
changé — ou que le terrain suit déjà les règles.

Ce que le terrain demande est calculé une tuile à la fois, par carrés de
tuiles lus chacun avec sa marge, et conservé : tant que la carte ne change
pas, l'aperçu qui suit le pointeur et les touches d'un coup lisent chaque
tuile une seule fois (un coup de Biome auto rend à l'aperçu ce qu'il a lu),
et un pinceau de n'importe quelle taille prend peu de mémoire. L'aperçu est
dessiné à raison d'une colonne par pixel. Avec un pinceau de 4 000 blocs de
large sur une carte WorldPainter de 5 888 blocs, le pointeur se déplace à
30 ms par image et un coup à environ 100 ; à 300 blocs, tous deux sous les
10 ms.

### Biomes des mods et des packs de données {#biomes-of-mods-and-data-packs}

Une fois les blocs d'un mod lus (panneau Blocs), Massif lit aussi les biomes
que définissent le jeu, ses mods et ses packs de données
(`data/<namespace>/worldgen/biome/*.json`) : les jars des mods, les packs de
données ajoutés avec **Ajouter des mods…** (un `.zip`, ou un pack laissé sous
forme de dossier), et ceux qu'une instance donne à chaque monde (ses dossiers
`datapacks`, `global_packs` et `openloader`), ainsi que les mods qui ajoutent
des biomes sans aucun bloc. Le panneau **Biomes** les liste après ceux du
jeu, sous le nom de chaque mod avec le nombre qu'il en compte ; sa recherche
trouve un biome par son nom, son identifiant ou le nom de son mod. Un biome
est ajouté à la carte quand il est choisi pour la première fois, et
enregistré avec elle ; les biomes du jeu qui manquaient à la liste intégrée
(ceux du Nether et de l'End, Pics de glace, Badlands érodées…) arrivent de la
même façon une fois le jeu lu.

Chacun a une couleur sur la carte : celle de son herbe (l'eau, pour un océan,
une rivière ou un lac), mêlée à une couleur propre tirée de son identifiant,
pour que des biomes à l'herbe identique restent distincts. Dans la vue 3D,
l'herbe et les feuilles prennent les couleurs que le biome leur donne dans le
jeu : ses propres `grass_color` et `foliage_color`, sinon les cartes de
couleurs du jeu selon sa température et ses précipitations, l'herbe d'un
marais ou d'une forêt noire modifiée comme le fait le jeu.

**N'importe quel biome par son identifiant.** Tapez `namespace:biome` dans la
recherche du panneau (`terralith:moonlight_grove`), puis **Utiliser** : pour
un mod ou un pack de données qui n'est pas lu ici. Il est nommé d'après son
identifiant et reçoit une couleur propre ; l'export l'écrit tel qu'il a été
tapé.

L'export écrit chaque biome par son identifiant dans les palettes de biomes
des chunks : ouvrez le monde avec le mod ou le pack de données qui les
définit installé. Les **Règles…** de Biome auto les proposent pour chaque
type de terrain, et un terrain dont le profil de mod nomme un biome pour son
bloc (voir *Profils de mods*) prend ce biome là où le biome est laissé en
automatique. Avant la 1.18, quand les biomes étaient des nombres, le biome
d'un mod est écrit comme plaines.

**Règles…** (dans les Réglages de l'outil, ou Édition ▸ Règles
automatiques…) ouvre les deux tables : les profondeurs, hauteurs et pentes
avec lesquelles le terrain est lu, le biome de chaque type de terrain, les
trois terrains de chaque biome. Elles sont conservées avec les réglages. Les
forêts sont reconnues au sol pour l'instant (podzol, terre stérile) ; les
arbres compteront quand les calques existeront.

## Calques {#layers}

Ce que WorldPainter appelle des calques — ses calques de plantes
personnalisés, ses calques d'objets personnalisés et ses mélanges de terrains
personnalisés — sont dans Massif les **couverts du sol**, les **calques
d'objets** et les **mélanges de terrains**. Le panneau **Calques** les liste
tous en un seul endroit : les **calques combinés** d'abord, puis les autres
selon l'emplacement d'un bloc qu'ils peignent — mélanges de terrains,
couverts du sol, arbres et objets, sous les arbres, poches souterraines,
tailles d'arbres, annotations (il se trouve sous le panneau Terrain ;
n'importe quelle zone peut l'afficher, depuis Peindre dans le sélecteur de la
zone). La façon dont ils s'assemblent est décrite dans
[Calques](layers.md).

![Le panneau Calques listant les calques de la carte](images/layers-panel.png)

- un **clic** en choisit un pour peindre, avec son outil — Couvert du sol,
  Objets, ou Peindre le terrain avec son bruit — et les Réglages de l'outil
  affichent ses réglages, à modifier ;
- un **double-clic** le renomme ;
- son **œil** le masque sur la carte et dans la vue 3D, pour voir le sol
  dessous ; l'export l'écrit quand même, et la carte s'en souvient ;
- son **cadenas** (à droite de la ligne quand on la pointe, et dans son menu)
  protège les blocs d'un couvert du sol, d'un calque d'arbres ou d'un calque
  de poches : aucun pinceau ne peint par-dessus un autre calque du même
  emplacement, ni ne les efface, jusqu'à ce qu'il soit déverrouillé ;
- son menu (bouton droit) ouvre ses **Réglages…** dans une fenêtre, peint
  avec lui, le **trouve** — la carte va à l'endroit le plus proche où il est
  peint, la vue 3D avec elle quand elle suit la carte, et **Trouver** à
  nouveau va à l'endroit suivant, revenant au premier après le dernier
  (chaque tache de tuiles peintes est un endroit ; ce que contient chaque
  tuile est conservé d'un Trouver à l'autre, une tuile n'étant relue qu'une
  fois modifiée, si bien que c'est rapide sur les plus grandes cartes) —, le
  renomme, le **duplique**, le déplace **vers le haut** ou **vers le bas** de
  sa section, le verrouille ou le **retire** ;
- **Nouveau combiné**, **Nouveau couvert**, **Importer des objets…**,
  **Nouvelles poches** et **Nouveau mélange** en ajoutent un. Un mélange se
  règle dans Peindre le terrain ▸ Bruit et s'y enregistre sous un nom.
- en dessous, les quinze couleurs des **annotations** : un clic peint avec
  cette couleur.

Une colonne a au plus un couvert et un calque d'objets ; en peindre un autre
par-dessus prend la place du premier.

**Frost et Lave** sont des couverts fournis avec chaque nouvelle carte, comme
WorldPainter les a. **Frost** pose de la neige sur le sol et change la surface
de l'eau en glace là où il est peint ; **Lave** change l'eau en lave là où il
est peint (un lac de lave dans un monde d'eau). N'importe quel couvert peut
faire l'un ou l'autre : **L'eau**, dans ses réglages, est **Tel quel**,
**Gelée** ou **Lave**. Une carte créée auparavant les trouve dans Packs ▸
Plants & ground cover et Water plants. La carte montre la glace en blanc et
la lave en orange, et la vue 3D de même.

**Les annotations** (l'outil **Annotations**, dans le groupe Peindre)
marquent la carte en couleur, comme celles de WorldPainter — où va une ville,
une route à construire, une rivière à creuser — pour planifier une carte.
Elles sont dessinées par-dessus la carte dans tous les modes d'affichage,
quel que soit le niveau en cours d'édition, et sur le terrain des vues 3D, et
ne sont jamais exportées. Le bouton droit les efface.

- **Couleurs** : les quinze de WorldPainter, et toute autre : le bouton
  **Couleur** des réglages de l'outil ouvre un sélecteur de couleur. Ouvert
  depuis l'une des quinze, il ajoute une couleur propre à la carte (conservée
  avec la carte, jusqu'à 240, affichées après les quinze) ; ouvert depuis
  l'une des couleurs propres à la carte, il la change, et les marques peintes
  avec elle changent aussi.
- **Opacité** : chaque couleur a la sienne (75 % sauf réglage contraire),
  dans les réglages de l'outil.
- **Les afficher ou les masquer toutes**, sur la carte comme en 3D : l'œil
  dans les réglages de l'outil et à côté des couleurs du panneau Calques, le
  bouton stylo dans l'en-tête de la carte, ou **Affichage ▸ Afficher les
  annotations**.
- **Courbes** : **Courbe**, en haut des réglages de l'outil, à la place de
  **Pinceau**, dessine les annotations sous forme de courbes, comme l'outil
  Path d'Axiom : cliquez pour placer des points, faites glisser un point pour
  le déplacer, faites glisser la courbe pour y ajouter un point, cliquez droit
  sur un point (ou Delete, pour celui qui est choisi) pour le retirer. Elle
  suit le mode **Lisser** (une spline de Catmull-Rom passant par chaque
  point), **Bézier** (le point choisi montre deux poignées, en miroir ;
  faites-en glisser une pour courber la ligne à cet endroit) ou **Droite**
  (d'un point à l'autre). Elle est dessinée comme le ruban qu'elle peindra,
  de sa **Largeur de départ** à sa **Largeur de fin**, dans la couleur
  choisie. Elle reste une courbe modifiable jusqu'à ce que **Peindre la
  courbe** (Enter) la peigne, en une étape à annuler ; dès lors c'est une
  annotation comme une autre, effacée de la même façon. Escape l'abandonne.

La courbe est une forme à part entière dans le cœur de Massif
(`massif_core::curve`), distincte des annotations : les outils Rivière et
Route sont destinés à en suivre une plus tard, une rivière ou une route
posée le long d'une courbe dessinée d'abord.

### Calques de base, sous-étage et tailles d'arbres {#base-layers-sub-canopy-and-tree-sizes}

La façon dont tous les calques s'assemblent — types, emplacements d'un bloc,
masques, ordre, visibilité et verrouillage — est décrite dans
[Calques](layers.md).

Un bloc a un calque de plantes **de base** (son couvert du sol) et un calque
d'arbres **de base** (son calque d'objets) : en peindre un autre par-dessus
prend la place du premier, si bien que deux plantes ou deux essences d'arbres
ne poussent jamais sur un même bloc. WorldPainter laisse les calques
s'empiler sur un bloc ; Massif les garde séparés de lui-même.

Un calque d'objets peut aussi être un calque de **sous-étage** (**Étage ▸
Sous-étage** dans ses réglages) : il est peint à côté du calque d'arbres de
base d'un bloc, pas à sa place, et ses objets poussent sous les arbres de ce
calque — noisetier, houx, cornouiller, buissons. Un bloc a aussi un seul
calque de sous-étage. Dans l'export et la vue 3D, les arbres du calque de
base se dressent d'abord et ceux du sous-étage ne poussent que dans l'air
qu'ils laissent (et dans l'eau et les plantes) : jamais à travers un tronc ou
une couronne. Les **Buissons** et **Buissons d'azalée** de Packs ▸ Arbres sont
des calques de sous-étage. Passer un calque en sous-étage, ou le remettre en
base, emporte ce qui en est peint, en une étape à annuler. Dans le panneau
Calques, un calque de sous-étage l'indique à côté de son nombre d'objets.

**Les tailles d'arbres** (l'outil **Tailles d'arbres**, dans le groupe Décor,
et les quatre pastilles sous les calques d'objets dans le panneau Calques)
marquent où poussent les **buissons**, les **petits arbres**, les **arbres
moyens** et les **grands arbres**. Peignez-les d'abord, puis peignez une
essence par-dessus le tout — Grands chênes, par exemple — et chaque endroit
prend les objets de cette essence à la taille marquée : ses plus petits là où
Buissons est peint, ses plus hauts là où c'est Grands arbres. Les objets d'un
calque sont répartis selon leur hauteur en quatre tailles, un quart chacune
(les seize sortes d'arbres de Packs existent en huit tailles, deux pour
chacune) ; là où un calque n'a aucun objet de la taille demandée, le plus
proche qu'il a se dresse. Les réglages d'un calque d'objets montrent la
taille de chacun de ses objets. Les tailles s'affichent par-dessus la carte,
en quatre verts, tant que l'outil est en main, ou en permanence avec l'œil de
leur section dans le panneau Calques ; le bouton droit repeint n'importe
quelle taille.

### Calques combinés {#combined-layers}

Un **calque combiné** (l'outil **Calque combiné**, dans le groupe Décor, et la
première section du panneau Calques) peint plusieurs calques à la fois, comme
les calques combinés de WorldPainter : l'herbe d'une chênaie, son biome de
forêt, ses fougères et ses chênes en un seul coup. Ses réglages nomment le
calque de chaque emplacement qu'il peint — **Terrain**, **Biome**,
**Couverture**, **Arbres**, **Sous-étage**, **Taille d'arbre** et **Poches**,
ou **Aucun** — et la part des colonnes peintes que chacun prend : des fougères
sur 60 % d'entre elles, par exemple, les mêmes colonnes chaque fois que le
pinceau repasse dessus. Chaque calque va à son emplacement comme son propre
outil le peint, verrous compris, si bien qu'un bloc ne porte toujours qu'un
calque de chaque emplacement ; modifier un calque combiné change ce qu'il
peindra ensuite, pas ce qu'il a peint. Un coup est une étape à annuler. Le
bouton droit efface ce qu'il peint : sa couverture, ses arbres, sa taille et
ses poches disparaissent, le biome revient en automatique, le terrain est
remis comme le remet le bouton droit de Peindre le terrain. Ses poches vont
dans la roche du sol, quel que soit le niveau en cours d'édition.

### Poches souterraines {#underground-pockets}

**Les poches souterraines** (l'outil de ce nom, dans le groupe Décor) posent
des amas d'autres blocs dans la roche sous le sol, comme le calque
WorldPainter du même nom : gravier, argile, granite, la pierre d'un mod.
Chaque calque de poches est fait de blocs de votre choix, avec leurs poids, et
prend sa **part** de la roche là où il est peint (de 5 % à la totalité), en
poches d'environ sa **taille** de large, entre ses hauteurs **la plus basse**
et **la plus haute**. Les poches n'atteignent jamais les strates du terrain
du sol — l'herbe et la terre au-dessus de la roche restent telles quelles —
ni les grottes ou l'eau. **Nouvelles poches** (dans les Réglages de l'outil
ou le panneau Calques) en crée un : gravier, terre, argile, andésite, diorite,
granite ou tuf, ou n'importe quel bloc plein du jeu ou d'un mod. Les poches
s'affichent par-dessus la carte, hachurées dans la couleur du calque, tant
que l'outil est en main ; le bouton droit les efface. Les minerais prennent
la place des blocs d'une poche là où ce sont des roches que prend un minerai
(andésite, diorite, granite, tuf), comme dans le reste de la roche, jamais
celle du gravier ou de l'argile ; l'export, la vérification survie et la
coupe de la fenêtre Minerais concordent bloc pour bloc, si bien qu'une poche
de blocs de diamant est repérée comme des richesses qui traînent.

### Lisser le terrain {#smooth-terrain}

**Édition ▸ Lisser le terrain…** bâtit le dessus du terrain en blocs partiels
lors de l'export, pour qu'il suive sa hauteur précise plutôt que des blocs
entiers — ce que faisaient les demi-blocs de WorldPainter et les plugins qui
utilisaient toute la gamme de modèles d'un mod, sans calque à tenir à jour à
la main avec le terrain. Un seul interrupteur, **Lisser toute la carte**,
l'active ; chaque colonne prend alors les pièces du bloc qui y est peint, et
repeindre de l'herbe en sable fait suivre le lissage.

- **Calques** (des huitièmes de bloc, comme ceux de la neige) : la hauteur du
  terrain entre deux blocs choisit combien, à la place du bloc du dessus ou
  par-dessus.
- **Dalles** : une demi-marche, à la même hauteur — par huitièmes pour les
  dalles d'un mod qui en ont (celles de Conquest Reforged). Un bloc dont la
  dalle va par huitièmes mais qui n'a pas de couches (la mousse brune et la
  boue sombre de Conquest) prend sa dalle là où des couches sont demandées.
- **Escaliers** : au pied d'une marche d'un bloc, un escalier tourné vers
  elle ; dans un angle rentrant un escalier intérieur, à un angle saillant un
  escalier extérieur.
- **Dalles verticales**, au pied d'une falaise de deux blocs ou plus, contre
  elle ; **Coins**, des pièces d'angle aux angles saillants des marches.

Sur une pente raide, là où le terrain à côté d'une colonne est plus haut de
deux blocs ou plus, son pied est comblé comme à une marche d'un bloc (un
demi-bloc de couches, ou un escalier tourné vers la pente), sauf si les
dalles verticales sont autorisées.

La page liste les terrains peints sur la carte (**Tous les terrains** les
montre tous), chacun avec les pièces qu'il peut utiliser : une case par
type, grisée là où son bloc du dessus n'en a aucune dans le jeu ou les mods
lus. Celles que vous changez sont en gras ; les autres prennent les valeurs
par défaut de leur bloc, venues du jeu (dalles et escaliers pour la pierre,
les briques et les planches, couches pour la neige) et des profils des mods —
celui de Conquest Reforged donne des couches à ses sols, sables et graviers,
et toute la gamme à ses roches et maçonneries. Un bloc qu'aucune règle ne
nomme prend sa hauteur en couches ou en dalles, là où il en a. **Revenir aux
réglages par défaut** oublie les changements ; **Appliquer** est une étape à
annuler.

Les pièces sont trouvées par leur nom, comme le panneau Blocs trouve les
formes d'un bloc, parmi les blocs de la version visée par l'export et ceux
des mods lus : le profil d'un mod ajoute ses suffixes sous forme de données
(`_layer`, `_vertical_slab`, `_corner_slab`…), dans son propre espace de noms
ou pour les blocs du jeu (le `grass_block_layer` de Conquest pour l'herbe du
jeu). Les recettes de tailleur de pierre des mods disent le reste : de quel
bloc chaque forme est taillée, de sorte qu'une forme qu'un mod nomme
autrement est trouvée aussi — Conquest appelle la pierre du jeu Limestone et
la taille en `limestone_slab`, sa terre cuite noire est Black Hardened Clay
avec une `black_hardened_clay_slab`. Une dalle par huitièmes issue d'elles
l'emporte sur la demi-dalle du jeu (la pierre est lissée par huitièmes de
dalle de limestone quand Conquest est lu). Seules comptent les formes propres
à un bloc : une recette qui taille du sable en couches d'herbe et de sable
fait un autre bloc, pas des couches de sable. Un bloc sans pièce reste
entier. Une pièce ne va que dans l'air ou dans l'eau immobile au-dessus du
bloc du dessus (dans l'eau, elle est immergée), jamais sous un objet. Sous
les plantes d'un couvert du sol (ou la neige), le terrain garde sa hauteur en
couches ou en dalles et les plantes se tiennent dessus, comme sur les
calques de WorldPainter.

Le pinceau **Lissage** (groupe Décor) peint par-dessus le réglage de la
carte : **Oui** ici, **Non** ici, ou **Une dalle** de votre choix aux
marches avec ses escaliers, quel que soit le bloc ; le bouton droit rend le
réglage de la carte. Ce qu'il a peint s'affiche hachuré tant qu'il est en
main. La Vue 3D montre les pièces comme des boîtes de leur hauteur (escaliers
aux trois quarts, dalles verticales et coins à moitié). Les exports vers la
1.12 et plus anciennes n'ont pas de pièces.

### Les calques de WorldPainter dans Massif {#worldpainters-layers-in-massif}

| WorldPainter | Dans Massif | Depuis un `.world` |
|---|---|---|
| Deciduous, Pine, Jungle, Swamp | Calques d'objets des arbres du pack : grands chênes et bouleaux ; grands épicéas, épicéas élancés et sapins ; géants de la forêt tropicale et buissons ; saules | Convertis, aussi denses que peints (WorldPainter éclaircit ses forêts selon le carré de leur intensité, et l'import fait de même) |
| Le pack d'arbres de WorldPainter Modernised (Big oaks, Firs, Tall spruces…) | Les mêmes arbres, dans Packs ▸ Arbres | Convertis vers le même calque d'objets |
| Calques d'objets personnalisés | Calques d'objets | Convertis : leurs objets (Sponge `.schem`, MCEdit `.schematic`, structures, Bo2) sont lus dans le monde lui-même, avec leur décalage, leur fréquence, leur rotation aléatoire et leur densité |
| Calques de plantes personnalisés | Couverts du sol | Convertis : les mêmes plantes dans les mêmes proportions, sur chaque colonne peinte, seulement sur les blocs valides si le calque le demandait |
| Frost | Le couvert Frost | Converti |
| Lava (inonder de lave) | Le couvert Lave | Converti |
| Void | Des colonnes de vide : abaisser le terrain jusqu'au plancher du monde | Converti : rien dans ces colonnes |
| Annotations | Annotations | Converties, couleur pour couleur |
| Biomes, terrains personnalisés | Biomes, terrains | Convertis : chaque terrain personnalisé devient un terrain de ses blocs, posé comme WorldPainter pose son mélange — le bruit comme chaque bloc pour lui-même, les amas comme des amas de la taille de WorldPainter (son échelle et celle de ses lignes, les tailles différentes des lignes devenant la variation des amas), les couches par hauteur depuis Y 0 (répétées et inclinées comme réglé ; leur variation est laissée de côté) ; clic droit sur l'un d'eux dans le panneau Terrain ▸ **Réglages…** pour le modifier |
| Caverns, Chasms, Caves | Calques de grottes (l'outil Grottes, Édition ▸ Toute la carte ▸ Grottes) | Convertis : un calque de grottes pour chaque mélange d'entre eux peint ensemble — Caverns en salles, Chasms en ravins, Caves en tunnels et nouilles —, aussi dense qu'ils étaient peints en moyenne, peint là où ils l'étaient ; fermés sous le sol, sans lacs (à régler dans le calque) |
| Resources | Édition ▸ Minerais | Massif pose ses propres minerais |
| Tunnels, calques flottants | Niveaux : Carve et Solid | Convertis : un niveau Carve chacun (un niveau Solid pour un calque flottant), son sol et son plafond là où WorldPainter les place (à une hauteur, à telle profondeur sous le sol, inversé, à telle hauteur au-dessus du plancher, dans leurs limites), inondé jusqu'à son niveau ; leur bruit et leurs matériaux de sol, de paroi et de plafond sont laissés de côté (le sol garde le terrain du sol) |
| Calques de couverture du sol personnalisés | Terrains avec strates | Convertis : un terrain des blocs de la couverture sur chaque terrain où elle repose (« Snow Block on Grass »), le terrain rehaussé de l'épaisseur de la couverture, ou le dessus du terrain remplacé pour une épaisseur négative ; ses bords sont abrupts |
| Calques combinés | Calques combinés | Convertis : un calque combiné des mêmes calques (son terrain, son biome, ses couverts, ses arbres et ses poches) à leurs facteurs, pour peindre avec ; là où il était peint, les calques qu'il contient, chacun aussi fort que son facteur, et son terrain et son biome là où il était peint à mi-intensité ou plus |
| Underground pockets | Poches souterraines | Converties : un calque de poches des mêmes blocs (son matériau, son matériau mélangé, ou les blocs de son terrain), aussi fréquentes et aussi grandes, entre les mêmes hauteurs |
| River | Une rivière creusée dans le sol | Convertie : creusée là où elle est peinte comme la creuse l'export de WorldPainter (son eau deux blocs sous le sol, son lit quatre à sept blocs sous l'eau, moins profond vers les bords de la zone peinte, et sous une eau déjà présente seulement son lit), rejoignant un lac ou la mer à moins de dix blocs à son niveau ; son lit est celui des rivières de Massif (gravier, sable dans les hauts-fonds, argile par endroits) plutôt que le mélange d'herbe, de gravier, d'argile et de pierre de WorldPainter, avec le biome rivière. Exportés, son sol et son eau correspondent à l'export de WorldPainter au bloc près dans 78 colonnes sur 80 vérifiées, les deux autres à un bloc d'écart |
| Populate, Read Only | — (Massif écrit des chunks finis, et n'en fusionne aucun) | Laissés de côté |

Le rapport de l'import indique ce que sont devenus les calques, et liste
ceux qu'il a laissés de côté avec le nombre de tuiles que chacun couvrait.

**Fichiers de calques WorldPainter** (expérimental) : un calque personnalisé
exporté depuis WorldPainter (Export dans son menu, un fichier `.layer`) entre
avec **Importer un calque WorldPainter…** en haut du panneau Calques,
plusieurs à la fois, ou déposé sur la fenêtre. Les calques de plantes, les
calques d'objets personnalisés (Bo2, schematics, structures, leurs objets lus
dans le fichier), les couvertures du sol, les poches souterraines et les
calques combinés (avec un terrain personnalisé écrit avec eux) deviennent des
calques de Massif, comme depuis un `.world` ; les calques de tunnel, flottants
et d'annotation personnalisés ne sont pas repris. Un rapport indique ce
qu'est devenu chaque fichier et ce qu'il contenait que Massif a laissé de
côté — les réglages d'objets que Massif n'a pas (collision, dépérissement des
feuilles, fondations…), les bords et le bruit d'une couverture du sol. Les
calques de la carte ne sont jamais modifiés : un calque du fichier portant le
nom d'un calque de la carte entre comme un calque à part.
[Calques](layers.md) donne la table complète.

## Annotations {#annotations}

**Les annotations** (l'outil **Annotations**, dans le groupe Peindre) marquent la carte en couleur, comme celles de WorldPainter : où va une ville, une route à construire, une rivière à creuser. Elles sont dessinées par-dessus la carte dans tous les modes d'affichage et sur le terrain des vues 3D, et ne sont **jamais exportées**. Le bouton droit les efface.

- **Couleurs** : les quinze de WorldPainter, puis les **calques d'annotation** propres à la carte. Le bouton **Couleur** des réglages de l'outil ouvre un sélecteur de couleur : ouvert depuis l'une des quinze, il ajoute une couleur propre à la carte (conservée avec la carte, jusqu'à 240, affichées après les quinze) ; ouvert depuis l'une des couleurs propres à la carte, il change cette couleur, et les marques peintes avec elle changent aussi. Chaque couleur peint dans sa propre couleur.
- **Calques d'annotation** : **+** à côté d'Annotations dans le panneau **Calques** en crée un, avec son propre nom et sa propre couleur, comme les calques d'annotation personnalisés de WorldPainter. Les quinze couleurs se remplacent l'une l'autre sur un bloc ; les calques d'annotation, non : chacun est un calque à part, par-dessus les couleurs et par-dessus les autres calques, de sorte que plusieurs marquent les mêmes blocs, comme des masques (biomes, tailles d'arbres, lignes d'écoulement, couleurs du terrain). Le pinceau et les courbes peignent celui qui est choisi par-dessus ce qui est là ; le bouton droit efface celui-là seul. La carte et la vue 3D dessinent chacun dans sa couleur et son opacité, l'un sur l'autre ; le panneau **Infos** les liste tous ; le **seulement sur** d'un filtre trouve chacun où qu'il soit. Chacun est listé par son nom sous les couleurs, ou dans sa palette : les calques d'annotation sont rangés dans des palettes avec les autres calques, et l'œil et le solo d'une palette les montrent et les masquent aussi. Un clic peint avec l'un d'eux, un double-clic le renomme, son œil le montre ou le masque seul (ses marques sont conservées), et son menu règle sa couleur et son opacité, le trouve sur la carte, le montre seul (Solo), le déplace vers le haut ou le bas ou vers une autre palette (ou faites-le glisser sur un autre calque d'annotation pour le placer au-dessus ou en dessous, comme les autres calques), et **Retirer** le supprime avec ses marques (une étape à annuler ; les autres calques gardent leurs numéros). Un calque rangé dans une palette n'est listé que là, pas parmi les couleurs, et l'œil de sa palette le montre ou le masque même quand toutes les annotations sont masquées ; l'œil de toutes les annotations montre ou masque les couleurs et les calques qui ne sont dans aucune palette. Comme dans WorldPainter, le calque avec lequel vous commencez à peindre est affiché, quel que soit l'œil qui l'avait masqué. Les calques d'annotation d'un monde WorldPainter s'importent comme tels, chevauchements conservés, chacun dans la palette où il était rangé, et il en va de même d'un calque WorldPainter réglé pour **ne pas être exporté** (un repère marquant où va quelque chose) : il entre comme un calque d'annotation de son nom, marqué là où il était peint, plutôt que comme les plantes ou les blocs qu'il contient.
- **Opacité** : chaque couleur a la sienne (75 % sauf réglage contraire), dans les réglages de l'outil.
- **Les afficher ou les masquer toutes**, sur la carte et en 3D : l'œil dans les réglages de l'outil et à côté des couleurs du panneau Calques, le bouton stylo dans l'en-tête de la carte, ou **Affichage ▸ Afficher les annotations**.
- **Courbes** : **Courbe**, en haut des réglages de l'outil, à la place de **Pinceau**, dessine les annotations sous forme de courbes, comme l'outil Path d'Axiom : cliquez pour placer des points, faites glisser un point pour le déplacer, faites glisser la courbe pour ajouter un point, cliquez droit sur un point (ou Delete) pour le retirer. **Lisser** (une spline passant par chaque point), **Bézier** (deux poignées sur le point choisi) ou **Droite**. Elle est dessinée comme le ruban qu'elle peindra, de sa **Largeur de départ** à sa **Largeur de fin**, jusqu'à ce que **Peindre la courbe** (Enter) la peigne en une étape à annuler. Escape l'abandonne.
- **Importer un masque** peint des annotations à partir d'une image en couleur, chaque pixel prenant la couleur la plus proche (voir [Importer un masque](#import-mask)), et les scripts les lisent et les écrivent (voir [Scripts](#scripting)).

![L'outil Annotations : les couleurs de WorldPainter, une annotation peinte sur la carte](images/annotations-tool.png)

## Packs {#packs}

**Packs** est la bibliothèque d'éléments prêts à peindre, pour habiller une
nouvelle carte sans rien régler, comme dans WorldPainter Modernised. C'est le
deuxième onglet du panneau Calques (**Cette carte** · **Packs**), et un
éditeur à part entière dans le sélecteur de zone. Un clic sur un élément
l'ajoute à la carte et le choisit pour peindre, avec son outil ; un clic sur
un élément que la carte a déjà (marqué d'un point) le choisit à nouveau. Un
champ de recherche les filtre.

![Le panneau Packs et ses catégories](images/packs-panel.png)

| Section | Contient | Devient |
|---|---|---|
| Arbres | Grands épicéas, épicéas élancés, sapins, mélèzes, séquoias géants, grands chênes, chênes pâles, bouleaux, cerisiers, acacias, saules, géants de la forêt tropicale, palmiers, arbres morts, buissons, buissons d'azalée — huit de chaque, de tailles et de formes différentes, et huit plus petits (buissons et petits arbres) qui ne se dressent que là où les Tailles d'arbres les demandent | Un calque d'objets (buissons et buissons d'azalée : un calque de sous-étage) |
| Flowers | Prairie de fleurs sauvages, mélange de fleurs, champ de tulipes, champ de tournesols, roses et lilas, fleurs de printemps, pétales roses, fleurs de marais | Un couvert du sol |
| Plants & ground cover | Herbe et fleurs, herbe dense, fougères forestières, sol forestier, buissons à baies, herbe sèche, plantes du désert, sous-bois de jungle, jardin pâle, taches de champignons, citrouilles et pastèques | Un couvert du sol |
| Water plants | Herbes marines et varech, jardin de corail, canne à sucre | Un couvert du sol |
| Mixes | Herbe, terre et sol, pierre, sable et rivage, strates de falaise, neige, glace et roche volcanique, surfaces construites | Un terrain |

Les arbres sont faits par Massif, toujours de la même façon, comme les fait
le pack d'arbres de WorldPainter Modernised ; leurs feuilles ne dépérissent
jamais. Les mélanges posent leurs blocs un par un, en **taches** de quelques
blocs de large, ou, pour les strates de falaise, en **bancs** : des bandes
horizontales qui se répètent vers le haut, chaque bloc aussi épais que sa
part, légèrement inclinées et ondulantes, à travers le terrain pour que les
falaises les montrent. Une fois ajouté, chacun est un calque comme un autre :
ses réglages dans les Réglages de l'outil, à modifier à votre guise.

Un export pour une version plus ancienne du jeu remplace ce qu'elle n'a pas
par ce qu'elle a de plus proche : les cerisiers deviennent des bouleaux, les
chênes pâles des chênes noirs, les feuilles de palétuvier des saules des
feuilles de chêne, en gardant l'orientation de leurs bûches et la persistance
de leurs feuilles.

### Partager des packs {#sharing-packs}

Des packs peuvent être créés à partir d'une carte et partagés, pour que la
communauté puisse échanger les arbres, plantes et mélanges qu'elle a réglés.

**Fichier ▸ Exporter un pack…** crée un pack à partir des calques de la
carte. Sa fenêtre liste les calques d'objets de la carte, ainsi que ses
couverts du sol et mélanges de terrains qui ne sont pas ceux qu'a chaque
nouvelle carte ; cochez ceux que contient le pack. Donnez-lui un **nom**, un
**auteur** (mémorisé pour la fois suivante) et une **description**. Son
**image** est dessinée à partir de ce qu'il contient, côte à côte, ou
**Choisir…** en prend une (un PNG ou un JPEG, ajusté dans 512 × 512).
**Exporter…** écrit le fichier `.massifpack`.

Un pack est ajouté à **Your packs** par l'un des moyens suivants :

- **Fichier ▸ Importer un pack…**, ou le bouton **Importer…** du panneau
  Packs ;
- en déposant le fichier sur la fenêtre de Massif, sur l'écran d'accueil ou
  sur une carte ;
- en l'ouvrant depuis le Finder ou l'Explorateur (un double-clic : Massif
  gère le type `.massifpack`, comme il gère `.massif`).

Vos packs viennent en premier dans le panneau Packs, chacun sous son image,
son nom et son auteur (« by Nedgar · 3 things » ; sa description s'affiche
au survol). Leurs éléments sont des tuiles comme celles de Massif : un clic
en ajoute un à la carte et le choisit pour peindre. Si la carte a un calque
de ce nom qui n'est pas identique, celui du pack entre sous le nom « Nom
(Pack) », celui de la carte restant tel quel. La recherche trouve un pack par
son nom ou son auteur. Le menu **⋯** de chaque pack propose **Exporter une
copie…**, pour le transmettre, et **Retirer…** ; les cartes gardent les
calques qu'elles ont pris dans un pack retiré.

Importer un pack dont le nom est déjà celui de l'un des vôtres demande s'il
faut le **Remplacer** ou **Garder les deux**, le nouveau sous un autre nom.

**Ce que contient un fichier de pack.** Un `.massifpack` est une archive
zip : `manifest.json` (son format, `massif-pack`, et la version de ce format,
puis son nom, son auteur, sa description et la version de Massif qui l'a
écrit) ; `content.json` (ses couverts, terrains, calques d'objets et objets,
chaque bloc décrit par son état, comme `minecraft:oak_log[axis=y]`) ;
`objects/<n>.bin` (les blocs de chaque objet) ; et `preview.png`. Un Massif
plus récent lit toutes les versions antérieures du format ; un plus ancien
indique quand un pack demande un Massif plus récent.

**Sécurité.** Un pack vient de quelqu'un d'autre, donc Massif le vérifie
entièrement avant de l'ajouter, et le refuse en bloc quand quoi que ce soit
cloche : un fichier de plus de 64 MB, plus de 2048 entrées, une entrée qui
se décompresse au-delà de 32 MB (160 MB en tout) ou à une autre taille que
celle annoncée, une somme de contrôle fausse, une entrée chiffrée ou d'un
type inconnu, une entrée nommée avec `..`, une racine, un lecteur ou une
barre oblique inverse, un état de bloc qui n'en est pas un, un objet de plus
de 16 millions de blocs ou nommant des blocs qu'il n'a pas, une image de plus
de 1024 × 1024. Un pack ne contient que des blocs et des réglages : rien de
ce qu'il contient n'est jamais exécuté, et aucun nom qu'il contient ne
devient jamais un chemin. Massif écrit sa propre copie de chaque pack qu'il
ajoute dans son dossier (Application Support, ou AppData), nommée d'après le
pack.

## Couverts du sol {#ground-covers}

L'outil **Couvert du sol** (groupe Peindre) peint ce qui pousse sur le sol :
herbe, hautes herbes, fleurs, fougères, champignons, buissons morts, neige,
herbes marines, givre et lave sont fournis avec chaque monde, et **Nouveau
couvert** en crée un à vous. Un couvert est un mélange de blocs avec leurs
poids — les fleurs d'une prairie, ou n'importe quel bloc, tapé ou choisi
parmi les blocs du jeu — avec sa couleur sur la carte et l'**opacité** à
laquelle il s'affiche, une **densité** (la part du sol peint où quelque chose
pousse), une **hauteur** (canne à sucre et cactus de 1 à 3 blocs),
**seulement sur la terre** (herbe, terre, podzol, mousse, boue : dans le jeu,
les plantes sautent du sable et de la pierre) et **sous l'eau** (herbes
marines, corail). Le bouton droit retire un couvert. Le pinceau, son
intensité et ses options (tranche de hauteur, pente, seulement sur un
terrain…) s'appliquent comme pour toute peinture ; la pipette prend le
couvert sous le curseur.

![Les réglages d'un couvert du sol : ses plantes et leurs proportions](images/ground-cover.png)

Les couverts poussent sur la surface la plus haute d'une colonne — le sol, le
dessus d'une île flottante, le plancher qu'ouvre un creusement — jamais sous
un surplomb. L'endroit où pousse chaque plante est décidé colonne par colonne
à partir de la graine du monde, si bien que la carte, la vue 3D et l'export
concordent. De près, la carte montre la couleur du couvert à son opacité dans
chaque colonne où quelque chose pousse, et plus claire (aux deux cinquièmes)
là où le sol reste nu ; de loin, la moyenne des deux : plus un couvert pousse
dense, plus sa couleur se voit, et à 0 % son sol peint reste visible. La vue
3D montre chaque plante dans sa propre couleur (pissenlits jaunes, coquelicots
rouges, bleuets bleus…). Les plantes hautes sont écrites en leurs deux
moitiés ; les versions du jeu qui n'ont pas une plante reçoivent la plus
proche qu'elles ont (l'herbe courte est de l'herbe avant la 1.20.3, les
bleuets sont des orchidées bleues avant la 1.14, et avant la 1.13 les plantes
sont numérotées, les hautes en plantes doubles).

## Objets personnalisés {#custom-objects}

L'outil **Objets** (dans Décor, à côté de Couvert du sol) peint là où se
dressent des objets. **Importer des objets…** dans ses réglages — ou des
fichiers déposés sur la fenêtre — les lit depuis :

![Les réglages d'un calque d'objets : ses objets, leurs tailles et leur façon de se dresser](images/object-layer.png)

| Fichier | Provenance |
|---|---|
| `.schem` | WorldEdit et FAWE (schematics Sponge, versions 1 à 3) |
| `.schematic` | MCEdit, Schematica et l'ancien WorldEdit (blocs numérotés d'avant la 1.13, convertis en ceux d'aujourd'hui : bûches et leur axe, feuilles, fleurs, dalles, escaliers…) |
| `.bp` | Blueprints d'Axiom |
| `.litematic` | Litematica (toutes ses régions en un seul objet) |
| `.nbt` | Blocs de structure |

L'air et les vides de structure sont laissés de côté ; un objet se tient sur
sa couche la plus basse qui n'est ni de la terre ni des plantes pendantes —
le pied d'un tronc — et la terre avec laquelle un arbre a été copié va dans
le sol. Des fichiers importés ensemble forment un calque, et chaque calque a
ses objets avec leurs poids, un **espacement** (le côté des carrés de sa
grille : un objet au plus dans chacun), une **densité** (la part des carrés
qui en reçoivent un), une **rotation** et un **miroir** aléatoires (leurs
blocs suivent : les bûches se couchent selon le nouvel axe, escaliers et
lianes se tournent dans le nouveau sens), **seulement sur la terre**, **sous
l'eau**, un **enfoncement** (la profondeur à laquelle ils entrent dans le
sol) et **remplacer le sol** (sinon leurs blocs ne prennent que la place de
l'air, de l'eau et des plantes). Le bouton droit retire un calque ; Ajouter
des objets… lit d'autres fichiers dans un calque.

### Faire pousser des arbres {#growing-trees}

**Faire pousser des arbres…**, dans les réglages de l'outil Objets et à côté
d'Ajouter des objets… dans ceux d'un calque, fait pousser des arbres à partir
de quelques réglages plutôt que de les lire dans des fichiers. Partez d'une
sorte (Chêne, Épicéa, Bouleau, Cerisier, Palmier, Saule, Acacia, Arbre mort,
et deux géants : Séquoia géant, d'une centaine de blocs de haut, et Grand
chêne) et changez ce qui la compose :

| Réglage | Ce qu'il fait |
|---|---|
| Hauteur, Largeur du tronc | La taille de l'arbre, jusqu'à 128 blocs de haut et 9 de large ; chaque graine la fait un peu varier |
| Branches maîtresses | Combien de branches maîtresses partent du tronc, en spirale (en verticilles pour un cône) |
| Affaissement, Vers le soleil | À quel point les branches ploient sous leur poids, et se redressent vers la lumière |
| Crown | Cône, Rond, Parasol (touffes plates), Pleureur (rideaux de feuilles), Palmier (palmes) |
| Taille des touffes, Densité | Les touffes de feuilles au bout des rameaux ; 0 % pour un arbre nu |
| Bois, Feuilles | Les blocs |
| Compatible survie | Seulement des bûches et des feuilles, les blocs qu'a un arbre du jeu |
| Plus de réglages | L'évasement du tronc, la hauteur jusqu'où il monte, l'endroit où partent les branches maîtresses, les niveaux de branches (1 à 4), leur angle, leur longueur et leur tortuosité |

Le tronc s'évase en racines à son pied, adouci par des escaliers et des
dalles ; le bois épais est fait de bûches couchées selon leur axe, les
branches plus fines de murets (de la pierre la plus proche de l'écorce), les
plus fines de barrières (des planches les plus proches de celle-ci) qui se
perdent dans les feuilles, dont les touffes laissent des trous où l'on voit
le bois ; chaque feuille est persistante et à portée de bois selon les règles
du jeu (les palmes d'un palmier vont plus loin). Rien ne flotte : chaque bloc
tient au tronc. L'image montre l'arbre de la graine, et ceux des quatre
graines suivantes en dessous ; un clic sur l'un d'eux prend sa graine.
**Ajouter … arbres à un nouveau calque** crée un calque d'objets d'autant de
variantes que l'indique Arbres, chacune poussée à partir de la graine
suivante ; **Ajouter à** les ajoute au calque choisi. Des buissons et des
petits arbres pour les Tailles d'arbres poussent avec eux, de poids 0, comme
pour les arbres des packs. Les mêmes réglages et la même graine font toujours
pousser le même arbre. Un arbre trop haut pour tenir sous le sommet du monde
là où il est peint y est laissé de côté plutôt que coupé, sur la carte, dans
la vue 3D comme dans l'export. Faire pousser un géant de 120 blocs prend
environ 30 ms.

L'endroit où se tient chaque objet est décidé à partir de la graine du monde,
carré par carré, là où le calque est peint sur le dessus du terrain : la
carte dessine les objets vus de dessus avec leurs ombres quand on zoome, la
vue 3D bloc par bloc dans leurs couleurs (celles du jeu quand ses blocs sont
chargés), et l'export les écrit en entier, à travers chunks et tuiles, pour
chaque version où les blocs existent. Les entités de bloc (contenu des
coffres, texte des panneaux) et les entités ne sont pas conservées.

## Eau {#water}

Le groupe **Eau** contient trois outils, qui fonctionnent à n'importe quelle hauteur : le niveau de la mer n'est pas une limite.

- **Pinceau d'eau** : pose de l'eau sous le pinceau, à la hauteur qu'indiquent les Réglages de l'outil ; le bouton droit la retire.
- **Inonder** : un clic remplit d'eau le bassin en dessous, comme le ferait un seau, jusqu'à l'endroit où il déborderait ; un clic sur de l'eau la monte d'un bloc, le bouton droit la baisse d'un bloc, **Shift + clic droit** l'assèche entièrement. Maintenez pour répéter.
- **Rivière** : cliquez sur une source, et l'eau trouve d'elle-même son chemin jusqu'à la mer (voir [Rivières](#rivers)).

Le réglage **lave** d'une nouvelle carte, et le couvert du sol **Lave**, donnent de la lave à la place de l'eau. L'eau écrite dans le monde tient comme le jeu la fait tenir (voir [L'eau dans le jeu](#water-in-the-game)).

![Inonder en main : ses Réglages de l'outil à côté de la carte](images/flood-tool.png)

### Inonder et assécher {#flood-and-drain}

Le groupe Eau a trois outils : le **Pinceau d'eau**, **Inonder** et l'outil
**Rivière**. Ils fonctionnent à n'importe quelle hauteur, où que vous les
utilisiez ; le niveau de la mer n'est pas une limite.

![Un lac inondé dans un creux, vu dans la Vue 3D](images/flood-lake.png)

**Hauteur de l'eau.** Le Pinceau d'eau et Inonder prennent chacun la hauteur
de l'eau d'un choix dans les Réglages de l'outil, avec une ligne en dessous
qui dit en termes simples ce qui va se passer :

Pour Inonder, cette hauteur est le niveau d'un nouveau remplissage, sur la
terre ferme : un clic sur de l'eau la monte toujours d'un bloc, quel que soit
le choix.

- **Où je commence** (Pinceau d'eau) : chaque coup remplit jusqu'à la
  hauteur où il commence, la surface de l'eau à cet endroit, ou un bloc
  au-dessus du sol. **Où je clique** (Inonder, et ce sur quoi il est réglé
  jusqu'à ce que vous en choisissiez un autre) : l'eau versée là où vous
  cliquez descend la pente jusqu'au creux en contrebas, et le remplit
  jusqu'au point le plus bas de son bord, là où elle déborderait ; un lac
  qui s'y trouve déjà compte comme son fond. Cliqué dans un creux, c'est le
  creux cliqué.
- **Niveau de la mer (63)** : l'eau est posée jusqu'au niveau de la mer de
  la carte.
- **Fixe** : jusqu'à un niveau de votre choix, réglé dans le champ
  **Niveau** affiché dans ce mode. C'est le niveau de l'eau, pas une
  limite : le Pinceau d'eau laisse au sec le sol à ce niveau ou au-dessus,
  et le signale. Inonder, cliqué sur un terrain aussi haut que ce niveau ou
  plus haut, remplit plutôt le creux où l'eau descend, comme le fait Où je
  clique, et le signale près du curseur (**Au-dessus de y 63 : remplit
  plutôt ce creux, jusqu'à y 118**) et une fois l'opération faite.

Au-dessus de la carte, une étiquette près du curseur indique ce que l'outil
ferait à cet endroit : **Remplit jusqu'à y 74** (le Pinceau d'eau),
**Remplir jusqu'à y 63**, **Descend dans un creux : le remplit jusqu'à y
104** (avec un anneau sur le creux et une ligne pointillée qui y mène) ou
**Monter cette eau à y 64** (Inonder), **Hauteur limite y 80 atteinte**, ou
pourquoi le sol reste sec (**Reste sec : le terrain est au niveau de y 62 ou
au-dessus.**), pour qu'un niveau ne soit jamais une surprise. Les réglages
enregistrés par une version plus ancienne sont repris : From the click on
devient Où je commence, off devient Fixe au niveau qui était réglé, pour le
Pinceau d'eau ; la hauteur de l'eau d'Inonder revient à Où je clique jusqu'à
ce que vous en choisissiez une.

**Inonder.**

- Cliqué sur la terre ferme, il y met de l'eau : dans le creux cliqué, ou,
  sur une pente ou au sommet d'une colline, dans le creux où l'eau descend,
  jusqu'à l'endroit où elle déborderait (avec Niveau de la mer ou Fixe sous
  le terrain cliqué, la zone cliquée, partout où le terrain est plus bas).
  Les flaques de moins d'une douzaine de colonnes en chemin sont dépassées.
  Le message dit où elle est allée : **230 colonnes inondées jusqu'à 104**,
  ou **L'eau est descendue dans un creux : 230 colonnes inondées jusqu'à
  104**. Si elle arrive dans un lac qui n'est pas plein, elle le monte
  jusqu'à son bord. Là où l'eau s'échapperait (dans la mer, hors de la
  carte, plus de 256 blocs plus bas, ou sur un large terrain plat), il
  remplit plutôt le creux le plus proche à moins de 64 blocs du clic (**Pas
  de creux ici : le plus proche a été rempli, 140 colonnes jusqu'à 96**).
  Ce n'est que lorsqu'aucun creux n'est proche qu'il demande d'abord :
  forcée de rester un bloc au-dessus de l'endroit, l'eau s'étendrait
  partout où le terrain est plus bas, et la question dit sur combien de
  colonnes et jusqu'à quel niveau ; **Inonder quand même** inonde (une étape
  à annuler, seulement à l'intérieur de la sélection quand il y en a une),
  **Annuler** laisse la carte telle qu'elle était. Avec **Avertir avant
  d'inonder au-delà d'un creux** désactivé, il inonde tout de suite.
- Cliqué sur de l'eau, quelle que soit la hauteur de l'eau choisie, il monte
  cette étendue d'eau d'un bloc : elle couvre la rive un bloc au-dessus
  d'elle, aussi loin qu'elle s'étend. Un lac à y 63 cliqué avec Fixe à y 63
  passe à y 64. Au bord de son creux, là où un bloc de plus déborderait, il
  demande d'abord, comme ci-dessus. À la hauteur limite, quand elle est
  activée, il s'arrête et indique **Hauteur limite y 80 atteinte**.
- Son **bouton droit** baisse d'un bloc l'étendue d'eau cliquée : sa couche
  du dessus disparaît, et la rive qu'elle découvre reste telle qu'était le
  sol. Quand la dernière couche disparaît, l'eau n'est plus là. **Shift +
  clic droit** assèche toute l'étendue d'un coup. (Inonder a remplacé
  l'outil Assécher : un Assécher enregistré dans vos réglages devient
  Inonder.)
- **Maintenu enfoncé**, l'un ou l'autre bouton continue, un bloc à la fois,
  au rythme réglé par **Vitesse au maintien** dans les Réglages de l'outil
  (6 blocs par seconde par défaut) : jusqu'au bord du creux (ou au-delà avec
  Avertir avant d'inonder au-delà d'un creux désactivé), jamais au-dessus de
  la hauteur limite ou du sommet du monde, jusqu'au fond. La carte 2D et les
  vues 3D suivent au fur et à mesure, et tout l'appui est une seule étape à
  annuler.
- Une inondation change **67 108 864 colonnes au plus** (un carré d'environ
  8 000 blocs de côté), toutes ou aucune : une inondation qui en couvrirait
  plus, une étendue d'eau aussi grande baissée ou asséchée, ou de l'eau
  montée d'un bloc au-delà du point où elle s'étendrait aussi loin, est
  laissée telle quelle, et le message dit pourquoi (**Trop d'eau pour une
  seule inondation : elle couvrirait plus de 67 108 864 colonnes. Rien n'a
  été inondé.**). Arrêtée à mi-chemin, l'eau resterait coupée net là où elle
  s'est arrêtée, un mur d'eau au-dessus du terrain et de la mer au-delà.

**Pinceau d'eau.** Il pose de l'eau sous le pinceau à la hauteur de l'eau
choisie ; le bouton droit retire l'eau.

**Hauteur limite.** Repliée sous les autres réglages, son état dans son titre
(**Non**, ou la limite), **Limiter la hauteur de l'eau** est la seule chose
qui plafonne l'eau : chaque outil d'eau s'arrête au niveau **Le plus haut**
réglé là, quelle que soit la hauteur de l'eau, et le signale quand la limite
est sous l'endroit utilisé.

Tous restent dans la sélection, et chaque clic, appui ou coup est une étape à
annuler.

## Rivières {#rivers}

L'outil **Rivière** (groupe Eau) trace une rivière à partir de sa source :

![L'outil Rivière en main : ses Réglages de l'outil à côté de la carte](images/river-tool.png)

- **Cliquez** sur le terrain : la rivière y prend sa source, et son eau
  trouve d'elle-même son chemin vers le bas — en descendant la pente, un bloc
  à la fois ; un creux qu'elle rencontre se remplit jusqu'à déborder, et elle
  repart de là — jusqu'à la mer, dans une eau déjà présente, ou hors de la
  carte. Avant le clic, le survol montre où irait l'eau.
- **Cliquez ailleurs** : un point de plus, exactement là où vous avez cliqué,
  et la rivière s'y termine ; chaque clic sur le terrain ensuite ajoute un
  point à la fin, les points déjà posés restant où ils sont. Le chemin d'un
  point au suivant est calculé sur le terrain, comme l'eau le prendrait : le
  long des vallées, en montant le moins possible, dans l'eau qu'elle
  rencontre, en restant près de la ligne entre les deux. Les points sont
  numérotés dans l'ordre où la rivière les traverse : la source en bleu, la
  fin en foncé.
- **Cliquez sur la rivière**, ou faites-la glisser, n'importe où le long de
  son cours pour la courber : un point par lequel elle doit passer, entre
  les deux points que relie ce tronçon. Faites glisser un point (sa poignée,
  le cercle numéroté) pour le déplacer : lui seul bouge, d'autant que le
  pointeur, et un clic sur une poignée sans la faire glisser ne déplace rien.
  **Clic droit** sur un point pour le retirer : les autres restent, le point
  avant la fin devient la fin, et celui après la source la source.
- **Creuser la rivière** (ou Enter) la creuse, en une étape à annuler ;
  **Annuler** (ou Esc) l'abandonne. La barre au-dessus de la carte indique
  sa longueur et où elle va.

Ses réglages : **Largeur** à la source, **Débit** (combien elle grandit vers
l'aval : jusqu'à cinq fois plus large et deux fois et demie plus profonde à
son embouchure ; en chemin, à mesure que grandit le terrain qui s'y draine,
selon la façon dont l'eau trouve son chemin sur le sol autour : elle
s'élargit sur une trentaine de blocs là où une vallée la rejoint, peu le long
d'un tronçon qui ne recueille rien), **Profondeur**, **Érosion** (combien
elle use le terrain à côté de son lit : une vallée plus large), **Berges**,
**Lacs** (quels creux se remplissent : les profonds seulement, tous, ou
aucun — à travers les autres elle taille une gorge), le terrain de son lit et
un biome rivière sur son eau.

- Le cours est rendu naturel avant d'être affiché et creusé. Là où il revient
  à moins d'une largeur de là où il était auparavant (l'eau qui remplit un
  creux peu profond en fait le tour), il passe plutôt tout droit, sauf si
  cela le ferait monter ; ses tronçons alignés sur la grille (les chemins
  trouvés à travers les creux et sur le terrain vont de cellule en cellule)
  sont adoucis sur environ sa largeur, sans remonter une pente ; et sur un
  terrain doux (une pente de moins d'un bloc sur vingt) il méandre : une onde
  en travers de son chemin, longue d'une dizaine de fois sa largeur et
  jusqu'à la moitié de sa largeur de chaque côté, plus petite là où il
  sortirait de sa vallée, nulle près de ses extrémités et des points par
  lesquels vous l'avez fait passer. Rien de tout cela ne l'écarte de plus de
  la moitié de sa largeur du chemin trouvé, ni ne le fait se croiser ou
  revenir sur lui-même : un tronçon entre deux points qui le ferait est
  laissé tel que trouvé. Puis une courbe lisse passe par tout cela, par
  chaque point par lequel vous l'avez fait passer et jusqu'à la fin que vous
  avez cliquée : ce qui est creusé est ce qui était affiché. Pendant qu'on
  fait glisser un point, son chemin est calculé grossièrement ; une fois
  relâché, finement, le long du chemin affiché plutôt que par une autre
  vallée.
- L'eau coule de la source vers le bas. Son niveau le long de la rivière est
  le plus bas que le terrain permette jusque-là, un peu sous les berges : il
  ne monte jamais vers l'aval, quelles que soient les bosses.
- Là où le terrain est vraiment raide (la rivière descendrait de sept blocs
  ou plus sur les 24 suivants, une pente d'environ 30 %), elle tombe de
  bassin en bassin au lieu de descendre d'un bloc tous les quelques blocs :
  son eau reste à niveau dans un bassin creusé dans la pente, puis tombe de
  trois à cinq blocs dans le suivant, d'autant plus haut que c'est raide,
  avec une marmite creusée sous chaque chute, arrondie un quart plus large.
  Sur un terrain plus doux (dans une vallée à 10 ou 20 % aussi), elle
  descend d'un bloc à la fois, en rapides. À travers un lac ou une rivière
  sur son chemin, elle garde leur niveau, et ne tombe jamais sous l'eau où
  elle se termine.
- Sa forme suit le terrain. Sur un terrain doux, la rivière est un peu plus
  large, sur un lit plat aux flancs arrondis ; là où le terrain est raide
  (une pente de 12 % ou plus sur 16 blocs de part et d'autre), elle est plus
  étroite et un quart moins profonde, taillée en V. Sa largeur varie
  d'environ un dixième sur une cinquantaine de blocs, comme celle d'une
  vraie rivière.
- Le lit a une profondeur de `depth` au milieu et remonte jusqu'au bord de
  l'eau ; les berges remontent doucement jusqu'au sol, sur au moins la
  largeur choisie, et sur deux fois et demie la profondeur de la rivière sous
  le terrain autour (48 blocs au plus) : une vallée qui descend vers l'eau,
  pas les parois d'une tranchée. Les berges suivent le niveau de la rivière
  adouci sur une vingtaine de blocs de part et d'autre, comme une seule
  vallée : après une chute elles descendent en rampe plutôt qu'en marche, et
  aucune rangée de corniches ne les borde. Seul le sol est abaissé, sauf une
  berge qui remonte vers le sol qu'elle avait pour retenir l'eau.
- Là où l'eau coule lentement, sur un terrain doux, le lit a des taches
  d'argile parmi son gravier.
- Un cours qui commence sur une rivière est un bras, qui la quitte à son
  niveau ; un cours qui se termine sur une rivière ou un lac est un
  affluent, qui le rejoint à son niveau. Deux bras qui se rejoignent forment
  un cours divisé.
- Le lit reçoit un terrain (du gravier par défaut), l'eau un biome rivière.
  Ses hauts-fonds sont de sable : les bords du lit, l'intérieur de ses
  méandres, là où le courant est lent, avec une bande de plage au pied de la
  berge à ces endroits.
- Dans la mer, la rivière ne s'élargit pas : son chenal continue sous l'eau,
  taillé dans le fond marin et le long de sa pente, de moins en moins
  profond jusqu'à se fondre dans le fond (ou au bout de six fois sa
  largeur), s'évasant d'un tiers au plus ; son fond est de sable, avec un
  éventail de sable là où il se termine, et le biome de la rivière se fond
  dans celui de la mer. Son eau ne descend jamais sous la surface de la mer,
  même là où elle atteint la mer par une plage au niveau de l'eau.
- Les lacs et les rivières où elle se jette gardent leur fond, leur terrain
  et leur eau.

Le niveau de l'eau est un bloc entier par colonne, si bien qu'il forme des
marches le long de la rivière. La Vue 3D et la Sculpture 3D dessinent chaque
marche comme le fait le jeu : de l'eau qui coule, versée sur l'eau plus
basse, sa surface descendant depuis l'eau du dessus (une chute : un rideau
d'eau jusqu'à l'eau du dessous), pas un mur d'eau. L'eau reste dans son lit :
là où une berge a été creusée plus bas que l'eau à côté, la berge remonte
vers le sol qu'elle avait pour la retenir, et là où elle ne le peut pas,
l'eau de la rivière elle-même descend à la hauteur de la berge. L'eau qui
était sur la carte avant la rivière (peinte à la main, ou venue de
WorldPainter) n'est jamais abaissée. Édition ▸ Toute la carte ▸ Rivières
retient son eau de la même façon.

### L'eau dans le jeu {#water-in-the-game}

Minecraft laisse immobile l'eau d'un monde exporté jusqu'à ce qu'un bloc
voisin change : alors chaque bloc d'eau à côté duquel il y a de l'air libre
s'y écoule. Deux sources à côté d'un même bloc forment une nouvelle source,
si bien qu'un bassin une marche sous un autre monte au niveau supérieur, puis
au suivant, jusqu'à ce que l'eau déborde de ses berges. Sur une carte
WorldPainter avec rivières et lacs de 5 888 blocs de côté, près de 400 000
blocs d'eau apparaîtraient ainsi, dont 157 000 sur la terre ferme.

L'export écrit l'eau telle que le jeu la laisse une fois chacun de ses blocs
mis à jour, calculée avec les propres règles du jeu : une rangée d'eau
courante au bord de chaque marche, de l'eau qui tombe là où elle chute. Ce
n'est que là où deux sources en formeraient une nouvelle, et où un bassin
monterait, que les sources à côté sont écrites plutôt comme de l'eau
courante, qui sur une autre eau ne se répand jamais. Le jeu ne trouve alors
plus rien à changer : aucun bassin ne monte, rien ne déborde. L'eau peinte
sur un terrain plus bas qu'elle (sur une pente, par exemple) descend ce
terrain dans l'export comme elle le ferait dans le jeu. Les blocs des objets
personnalisés qui se tiennent dans de l'eau immobile et peuvent la contenir
(barrières, dalles, escaliers, feuilles…) sont écrits immergés, sans poche
d'air. Un monde de lave est écrit comme avant.

## Routes {#roads}

L'outil **Route** (groupe Sculpter le terrain) trace une route par des points
cliqués sur la carte 2D et l'intègre au terrain :

![L'outil Route en main : ses Réglages de l'outil à côté de la carte](images/road-tool.png)

- **Cliquez** sur la carte : là où la route commence ; chaque clic suivant
  ajoute un point à sa fin. Une courbe lisse passe par tous.
- **Faites glisser un point** pour le déplacer ; **faites glisser la route**
  n'importe où entre deux points pour y en ajouter un et le déplacer.
  **Clic droit** sur un point, ou appuyez sur **Delete** (le dernier point
  saisi), pour le retirer.
- **Construire la route** (ou Enter) la construit, en une étape à annuler ;
  **Annuler** (ou Esc) l'abandonne. La barre au-dessus de la carte indique sa
  longueur, sa montée la plus raide et quelle part est sur des ponts.

Ses réglages, dans les Réglages de l'outil : **Largeur** de la voie plane,
**Berges** (jusqu'où ses côtés se fondent dans le terrain), **Pente
maximale** (en pour cent : 12 % monte d'un bloc tous les huit), **Surface**
et **Ponts au-dessus de l'eau** avec le **Tablier** dont ils sont faits.

- La route suit le terrain là où il est doux. Là où il est plus raide que la
  limite, la route tranche les bosses et comble les creux, à mi-hauteur, de
  sorte qu'elle ne monte jamais plus raide que la limite. Ses deux extrémités
  rejoignent le terrain tel qu'il est.
- Sur sa largeur la route est plane ; au-delà, les berges se fondent dans le
  terrain.
- **Surface** : un chemin battu, un mélange de gravier, un mélange de pierre,
  des briques de pierre ou un plancher de bois (ajoutés aux terrains de la
  carte quand une route est construite avec eux), n'importe quel terrain de
  la carte, le bruit de l'outil Peindre, ou le sol laissé tel quel. Rien ne
  pousse sur la route (son couvert du sol disparaît), et aucun objet ne se
  tient dessus ni le long de ses bords.
- **Au-dessus de l'eau**, avec les ponts, la route traverse sur un tablier
  d'un bloc d'épaisseur, un bloc au-dessus de la surface de l'eau, posé sur
  un niveau à part nommé **Bridges** (ajouté avec le premier pont) ; l'eau
  et le lit restent dessous, et la route descend à la hauteur du tablier sur
  chaque rive. Sans ponts, la route est surélevée d'un bloc au-dessus de
  l'eau.
- Une **sélection** retient la route : seul ce qui est sélectionné change,
  en fondu le long d'un bord adouci. Les **filtres du pinceau** choisissent
  où sa surface est peinte (seulement sur l'herbe, pas au-dessus d'une
  hauteur…) ; le terrassement les ignore.

## Niveaux {#levels}

Le sol de la carte est une hauteur pour chaque colonne. Les **niveaux** ajoutent de la roche par-dessus ou en creusent, entre un dessous et un dessus qui leur sont propres, pour ce qu'une seule hauteur ne peut pas contenir : surplombs, arches, îles flottantes, tunnels, puits. Le panneau **Niveaux** les liste :

- **Monde** en haut, avec le **Nom**, la **Graine**, le **Niveau de la mer** et l'**Apparition** de la carte.
- Le **Sol**, puis chaque niveau, avec son type, son nom et le nombre de tuiles qu'il couvre (double-clic pour renommer). **Plein** ajoute de la roche, **Creuser** en retire ; un niveau plus haut l'emporte sur un plus bas. Les boutons ajoutent un niveau **Plein** ou **Creuser** ; chaque niveau a **Afficher** / **Masquer**, **Monter**, **Décaler vers le bas** et **Supprimer**.
- Cliquez sur un niveau pour en faire le **niveau actif**.

Les outils **Niveaux** peignent sur le niveau actif, qui doit être un niveau Plein ou Creuser : **Tamponner une dalle** y ajoute (le bouton droit efface), **Effacer une dalle** l'efface (le bouton droit ajoute). Les Réglages de l'outil règlent l'**Épaisseur** de la dalle et l'endroit où se trouve son **Centre** (**Au-dessus du sol**, d'un **Décalage**, négatif sous terre ; ou **À une hauteur**), et ce que modifie un coup : la **Surface** du niveau, son **Haut** ou son **Dessous**. Les niveaux se voient le mieux dans la vue 3D. Peindre le terrain et les autres outils de peinture peignent le dessus du niveau actif quand ce n'est pas le Sol. Le Terrain Generator écrit les îles flottantes et les surplombs comme des niveaux Plein à part, et les calques de tunnel et flottants de WorldPainter s'importent comme des niveaux Creuser et Plein.

![Le panneau Niveaux : Plein, Creuser et le Sol](images/levels-panel.png)

## Grottes {#caves}

Les grottes sont un calque peint sur la carte, creusé comme Minecraft les
creuse depuis la 1.18 partout où il est peint. Un **calque de grottes** dit
ce que sont ses grottes :

![Édition ▸ Toute la carte ▸ Grottes… : salles, tunnels, nouilles et ravins](images/caves-dialog.png)

- **Salles** : de grandes salles où restent debout de fins piliers de roche,
  les grottes « fromage » du jeu.
- **Tunnels** : de longs tunnels sinueux, ses grottes « spaghetti ».
- **Nouilles** : des tunnels fins, nombreux, dans la moitié de la roche.
- **Ravins** : des entailles longues, profondes et étroites aux parois
  raides, plus étroites vers leur fond.

Chacun a sa **Densité** (la part de la roche qu'il prend, de rien au
maximum), sa **Taille** (1× : comme le jeu les creuse) et les hauteurs entre
lesquelles il reste (**Le plus haut**, **Le plus bas**) ; il s'amenuise vers
les extrémités de ses hauteurs plutôt que de s'arrêter net. Les grottes
gardent un **Toit** de roche sous la surface du sol, sauf là où elles sont
**ouvertes sur le ciel** : la part de la terre ferme où elles peuvent percer,
jamais à moins de trois blocs de l'eau, pour qu'aucun lac ni aucune mer ne
s'y déverse.

**Les aquifères** remplissent les grottes d'eau, et de lave en profondeur, à
des niveaux qui leur sont propres, comme ceux du jeu : la roche est découpée
en zones d'une cinquantaine de blocs de large, chacune sèche ou contenant de
l'eau jusqu'à son propre niveau (**Lacs** : la part des zones qui en
contiennent ; **Lacs de lave** : la part de celles situées sous **Lave sous**
qui contiennent de la lave), et là où des zones de niveaux différents se
rencontrent, un mur de roche reste entre elles. **Fond de lave** remplit de
lave chaque grotte sous une hauteur, comme le jeu sous y −54. L'eau et la
lave ne coulent jamais une fois que le jeu met à jour un bloc à côté d'elles :
aucun fluide ne se trouve à côté de l'air libre ou au-dessus d'une grotte,
les grottes gardent un bloc sous le fond de tout lac ou mer voisin, et
l'export change en roche les quelques blocs qui laisseraient encore couler un
fluide (la salle d'un creusement ou un creux sculpté à côté d'un lac, par
exemple).

L'outil **Grottes** (groupe Souterrain) peint un calque là où vont ses
grottes ; le bouton droit l'efface. Ses réglages, dans les Réglages de
l'outil, changent les grottes partout où le calque est peint, à tout moment :
rien n'est creusé définitivement. **Nouveau calque de grottes** en crée un
comme celles du jeu. Les bords d'un calque s'estompent : les grottes
s'amenuisent sur les derniers blocs peints.

**Édition ▸ Toute la carte ▸ Grottes…** peint un calque — un nouveau, ou un
de la carte avec ses réglages modifiés — sur toute la carte, ou sur la
sélection selon son poids, en une étape à annuler. Avant que rien ne soit
fait, il montre les grottes de deux tuiles au milieu de la carte : un plan
des grottes à une hauteur de votre choix, et une coupe à travers le terrain,
leur eau et leur lave dans leurs couleurs.

Les grottes sont calculées à mesure que la carte est dessinée et exportée, à
partir du seul calque, du sol et de la graine, une tuile à la fois (36 ms de
temps processeur par tuile, 5,6 s pour une carte de 4 096 blocs de côté sur
un Mac à dix cœurs) : elles ne prennent pas de place dans le fichier, et les
dernières tuiles calculées sont gardées en mémoire (384 MB au plus). La carte
2D et les vues 3D montrent les grottes ouvertes sur le ciel ; **Souterrain**
sur la carte 2D et **Rayons X** dans les vues 3D montrent les autres. La
Sculpture 3D creuse et construit dedans comme partout : un cube de 16³ blocs
sculpté part des grottes à cet endroit, avec leur eau et leur lave, et les
garde telles qu'elles étaient au moment où il a été sculpté.

### Couche par couche {#layer-by-layer}

L'outil **Couche**, le premier du groupe Souterrain, modifie la carte bloc
par bloc, une couche à la fois — la façon de réparer une grotte à la main,
d'ouvrir une entrée, d'isoler un lac par un mur ou de creuser une mine.

![L'outil Couche : la carte coupée à une hauteur, indiquée dans l'en-tête de la carte](images/layer-tool.png)

- **Voir une couche.** Avec l'outil en main, la carte 2D est coupée à une
  hauteur : le bouton **Souterrain** dans l'en-tête de la carte active et
  désactive la coupe, son curseur et son champ règlent la hauteur, et
  **PageUp** / **PageDown** la déplacent d'une couche (avec **Shift**, de 8
  couches). La carte montre cette couche : la roche en gris (plus foncée
  sous y 0), la couleur de la terre à moins de quatre blocs du dessus du sol
  et la couleur propre d'un bloc là où l'un a été rempli, les grottes en
  sombre (d'autant plus sombres que leur fond est profond), l'eau en bleu, la
  lave en orange, les biomes de grotte teintés, le terrain au-dessus de la
  coupe estompé. Chaque tuile est composée une fois à chaque hauteur et
  conservée tant que la carte reste coupée, si bien que parcourir les
  couches ne redessine que l'image.
- **La modifier.** **Creuser** fait de l'air, **Remplir** remplit avec la
  roche de la colonne ou avec le terrain choisi dans le panneau Terrain,
  **Eau** et **Lave** versent de l'eau ou de la lave immobile, **Biome**
  peint un biome de grotte. **Layers under** et **Layers over** atteignent
  autant de couches autour de la coupe ; avec **Rond**, chaque touche est une
  boule (un ellipsoïde sous un pinceau qui n'est pas rond), si bien qu'un
  pinceau rond creuse une boule, sinon un cylindre. Le bord du pinceau est
  net, bloc par bloc, et la sélection le limite comme tout pinceau. Le bouton
  droit remplit à nouveau avec la roche de la colonne. Chaque coup est une
  étape à annuler.
- **Avec le graphe de terrain.** Les grottes faites par le Cave System et les
  volumes d'un graphe s'affichent sur la couche comme celles qui sont
  peintes. Ce qui est modifié ici est conservé quand le graphe est appliqué à
  nouveau : les blocs que le graphe a creusés auparavant suivent ses nouveaux
  réglages, les blocs modifiés à la main restent tels quels.

### Biomes par hauteur et biomes de grotte {#biomes-by-height-and-cave-biomes}

L'outil **Biome par hauteur** (groupe Souterrain) peint un biome à certaines
hauteurs seulement. Ses boutons contiennent les biomes de grotte du jeu,
**Grottes luxuriantes**, **Grottes de spéléothèmes** et les **Abîmes** ;
tout autre biome, y compris celui d'un mod, se choisit dans le panneau
**Biomes** tant que l'outil est en main. Il peint au choix :

- **Entre deux hauteurs** : de **Le plus bas** à **Le plus haut**, quoi que
  fasse le sol : un biome de grotte sous le terrain, par exemple.
- **Au-dessus du sol** : de **À partir du sol** blocs au-dessus du sol sous
  le pinceau à **Jusqu’au-dessus du sol** blocs au-dessus de lui, en suivant
  le terrain sur les collines et les vallées : un biome de forêt dans la cime
  des arbres au-dessus d'un désert, pour que leurs feuilles soient vertes
  tandis que le sable reste celui d'un désert.

Le jeu garde un biome pour chaque cellule de 4 × 4 × 4 blocs, et la peinture
aussi (au-dessus du sol, à partir de la première cellule entière au-dessus de
la hauteur demandée), si bien qu'un biome peut se trouver sous un autre ou
au-dessus de celui de la surface. Ce que voit le joueur suit les règles du
jeu : l'herbe, les feuilles, l'eau et les lianes prennent la couleur du biome
où elles se trouvent, bloc par bloc ; le ciel, le brouillard, la pluie ou la
neige et la musique suivent le biome où se trouve le joueur, si bien que
voler à travers une forêt peinte au-dessus d'un désert fait passer le ciel et
le brouillard à ceux de la forêt. Un biome au-dessus du sol coûte de la
mémoire pour chaque cellule peinte : peignez-le aussi haut que nécessaire (40
blocs par défaut), pas jusqu'au sommet du monde.

L'export écrit les biomes de grotte, et décore leurs grottes comme le fait le
jeu :

- **Grottes luxuriantes** : de la mousse sur le sol et le plafond, des tapis
  de mousse, de l'herbe, des azalées et des azalées en fleurs, des lianes des
  grottes chargées de baies lumineuses, des fleurs de spores, de la terre
  racinée avec des racines pendantes, et de petits bassins d'eau bordés
  d'argile, où se dressent de grandes et petites foliotropes.
- **Grottes de spéléothèmes** : des blocs de spéléothème par plaques sur les
  sols, les murs et les plafonds, des stalactites pendantes et des
  stalagmites dressées, en spéléothèmes pointus épais à leur base et fins à
  leur pointe (fusionnés là où ils se rencontrent).
- **Abîmes** : du sculk sur le sol, les murs et le plafond, des veines de
  sculk accrochées à la roche autour, des capteurs sculk, des hurleurs
  sculk (qui peuvent appeler le Warden, comme ceux du jeu) et des
  catalyseurs sculk, chacun avec son entité de bloc.
- Autres grottes : du lichen lumineux çà et là sur les murs et les plafonds.

Ce que reçoit un bloc de la surface d'une grotte suit sa place : un sol, un
mur ou un plafond, la planéité du sol, l'espace libre au-dessus ou en
dessous. La décoration est la même à chaque fois, quelle que soit la partie
de la carte exportée. Le sculk demande la 1.19 ou plus récente ; les
versions plus anciennes reçoivent ce qu'elles ont.

### Rayons X dans les vues 3D {#x-ray-in-the-3d-views}

**Rayons X** dans l'en-tête de la Vue 3D et de la Sculpture 3D (l'œil qui
scrute) dessine à travers le sol les sols et plafonds des grottes qui sont
dessous, en transparence, chauds près de la surface et froids en profondeur :
où creusent les calques de grottes, à quelle profondeur, comment courent les
réseaux. Marcher ou voler dans le terrain (le Joueur, son Fantôme) montre
chaque grotte telle qu'elle est, pour y entrer.

### Les objets et leur densité dans les vues 3D {#objects-and-their-density-in-the-3d-views}

**Objets** dans l'en-tête des vues 3D (l'arbre) affiche ou masque les arbres,
buissons et rochers que placent les calques d'objets ; les structures placées
restent. **Densité** (la grille) colore le terrain selon le nombre d'objets
que ses calques placeront autour de chaque colonne, compté sur des cellules
de 8 blocs et affiché en objets pour 100 blocs², de peu (bleu) à beaucoup
(rouge), avec son échelle en bas à gauche. Le terrain où rien n'est placé
garde ses couleurs, et les objets s'effacent tant que la densité est
affichée, pour que l'on voie avant l'export la densité de chaque forêt,
fourré ou éboulis.
### Souterrain sur la carte 2D {#underground-on-the-2d-map}

**Souterrain** dans l'en-tête de la carte 2D (le carré coupé) coupe la carte
à une hauteur : la roche en gris (l'ardoise des abîmes plus foncée), les
grottes en sombre, éclairées par le relief de leur fond et teintées par leur
biome de grotte, leur eau et leur lave dans leurs couleurs, le terrain
au-dessus de la coupe estompé. Réglez la hauteur à côté.

## Structures et villages {#structures-and-villages}

L'outil **Structures** (groupe **Décor**) place des villages et les structures du jeu lui-même, lues dans votre propre Minecraft et vos mods, et assemblées comme le jeu le fait. Dans **Réglages de l'outil**, choisissez ce qu'il faut placer : sous **Villages**, un thème (plaines, désert, savane, taïga ou neige du jeu, ou un pack de bâtisseur ajouté avec **Ajouter un pack…**) ; sous **Les structures du jeu**, un avant-poste de pillards, les temples du désert et de la jungle, une cabane de sorcière, un igloo, une épave, des ruines sous-marines, une cité antique, des chambres des épreuves, un fort, des ruines de sentiers, un vestige de bastion. Cliquez ensuite sur la carte pour la placer à cet endroit ou, pour un village, tracez un rectangle qu'il remplira. Avec une sélection, **Remplir la sélection** y construit un village.

Cliquez sur une structure placée pour la sélectionner : faites-la glisser pour la déplacer, faites glisser ses coins pour redimensionner un village, changez son thème, sa graine, ses routes, ses murs et sa densité dans **Réglages de l'outil** ; le bouton droit la retire. Les villages posent leurs routes dans le terrain, aplanissent leurs parcelles et peuvent être entourés de murs.

L'outil **Bâtiment** modifie un bâtiment d'un village placé depuis un pack : un clic le sélectionne (son contour, ses poignées et son nom sur la carte, son image, son fichier et sa taille dans **Réglages de l'outil**), un glisser le déplace et trace un chemin de sa porte jusqu'à la route la plus proche, **R** le tourne d'un quart de tour, **Delete** le retire (une ferme avec son champ), et **Réglages de l'outil** met à sa place un autre bâtiment du pack, choisi dans un menu d'images vues du dessus, en tire un autre de son type, ou le remet tel qu'il avait été tiré. Chaque modification s'annule en une étape et est conservée avec le village quand celui-ci est reconstruit.

L'histoire complète, avec chaque réglage, se trouve dans [Structures et villages](structures.md) ; [Packs de villages](village-packs.md) explique comment faire un pack de vos propres constructions.

![L'outil Structures en main : ses Réglages de l'outil à côté de la carte](images/structures-tool.png)

![L'outil Bâtiment : une maison d'un village de pack sélectionnée, ses Réglages de l'outil à côté de la carte](images/building-tool.png)

## Toute la carte d'un coup {#the-whole-map-at-once}

**Édition ▸ Toute la carte** applique l'un des filtres du graphe de terrain à toute la
carte, sans ouvrir le graphe :

![Édition ▸ Toute la carte ▸ Érosion… : ses réglages et la carte avant et après](images/erosion-dialog.png)

- **Érosion** : la pluie ruisselle le long des pentes et emporte la terre des hauteurs
  vers les vallées — ravines, flancs usés, cônes de limon (le nœud Erosion :
  pluie, érosion, dépôt, capacité, évaporation, pinceau, graine).
- **Érosion thermique** : la roche meuble glisse partout où une pente est plus raide
  qu'elle ne peut tenir — éboulis au pied des falaises, crêtes adoucies.
- **Rivières** : tracées là où l'eau de toute la carte s'écoule, creusées au
  fond des vallées, plus larges vers l'aval, avec leurs lacs, en respectant
  l'eau déjà présente sur la carte. Elles sont façonnées comme celles de l'outil **Rivière** : dans
  les vallées raides, elles tombent de bassin en bassin, plus étroites et en V ; sur un terrain
  en pente douce, elles coulent plus larges sur un lit plat ; leur largeur varie un peu ; leurs
  berges s'ouvrent en vallée là où elles coulent profondément sous le terrain ; et dans
  la mer, leur chenal se prolonge sous l'eau en s'estompant dans le fond.
  Sous leur eau, le lit est en gravier, en sable dans les hauts-fonds (sous un
  bloc d'eau) et dans les chenaux sous la mer ; les berges gardent
  leur sol, tout comme un lit que l'eau laisse à sec. L'endroit où passe une rivière
  dépend de la quantité de terrain qui s'y draine : une part du terrain de la carte ou, sur une
  très grande carte, dont chaque vallée ne rassemble qu'une petite part, un
  bassin versant d'environ 900 blocs de côté avec le réglage par défaut (de 200 à
  4 000, de nombreuses rivières à peu). **Largeur** est la largeur de la plus grande
  rivière ; les autres sont plus étroites à mesure qu'elles rassemblent moins d'eau, jusqu'au
  quart de celle-ci, et un affluent qui serait plus étroit encore est omis.
  L'eau tient comme le jeu la fait tenir, bloc par bloc : le lit sous une
  marche reste sous l'eau qui la surplombe (pas de barrage de terre en travers d'une rivière), un
  bloc de terre resté seul dans l'eau passe dessous, et un lac se tient
  au plus un bloc au-dessus de l'eau voisine. Un lac couvre au plus un 64e du
  terrain (quatre fois plus avec **Lacs** au maximum, quatre fois
  moins presque à zéro) : un creux plus large en contient un dans son fond.
- **Lacs** : l'eau remplit les creux jusqu'à leur point de débordement, bloc par bloc :
  chaque lac se tient au niveau de son bord ou en dessous, de tous côtés, à un seul niveau. Aucun
  lac ne couvre plus d'un 64e du terrain (ou 64 blocs de côté) : l'eau
  d'un creux plus large se tient plus bas, en lac dans son fond (un creux
  presque plat partout reste entier). Son
  fond est creusé en cuvette, un bloc plus profond tous les trois blocs depuis sa
  rive, jusqu'à 2 à 10 blocs selon sa taille ; du sable sous ses hauts-fonds,
  du gravier plus profond, une plage de sable là où sa rive est plate (avec **Remplir**, leur
  sol monte à la place).
- **Lisser**, **Accentuer**, **Terrasses** (des paliers plats sur toute la hauteur
  de la carte) et **Strates** (des corniches de roche le long des pentes).
- **Mise à l'échelle et élévation** : le relief mis à l'échelle autour du niveau de la mer (deux fois plus
  haut, deux fois moins haut…), puis déplacé vers le haut ou vers le bas d'un nombre de blocs.

Chacun s'ouvre dans une fenêtre avec ses réglages — ceux de son nœud — et la carte
en petit, avant et après, recalculée un instant après chaque changement. **Appliquer
à toute la carte** travaille sur une copie de la carte en arrière-plan, avec sa
progression et un bouton **Annuler**, et met le résultat en place en une étape à annuler.
La surface de la carte est lue comme le nœud Map la lit, le filtre la modifie,
et seul le changement retourne dans le sol : sa peinture reste (sauf pour
les lits des rivières), tout comme la roche de ses autres niveaux et ce qui a été
sculpté en 3D par-dessus. Jusqu'à 4096 blocs de large, chaque bloc est lu ; une
carte plus grande est lue par un échantillon tous les quelques blocs et le changement est réparti sur
les blocs intermédiaires, de sorte que le sol garde son propre détail. Sur une carte WorldPainter
de 5 888 blocs de côté, l'érosion prend une vingtaine de secondes, les autres
deux ou trois, les terrasses et le lissage moins d'une demi-seconde.

### Chute de neige {#snowfall}

**Édition ▸ Toute la carte ▸ Chute de neige…** dépose de la neige sur la carte par une petite
simulation, comme le vent et les pentes la laisseraient :

![Édition ▸ Toute la carte ▸ Chute de neige… : ses réglages et la neige qu'elle déposerait](images/snowfall-dialog.png)

- **Intensité** : la quantité de neige qui tombe, en blocs, avant qu'elle ne se déplace.
- **Le plus bas**, **Le plus haut** et **Fondu** : la bande de hauteurs où elle tombe,
  s'amincissant sur autant de blocs au-delà de chaque extrémité.
- **Le plus profond** : le maximum de neige en un endroit, en couches de neige (8 font un bloc).
- **Accumulation** : la part de neige qui se dépose là où elle tombe ; le reste
  est emporté par le vent.
- **Pente maximale** : les pentes plus raides que celle-ci perdent leur neige, qui glisse
  à leur pied.
- **Vent ▸ Force** (jusqu'où il emporte la neige, en blocs ; 0 pour aucun) et
  **De** (0° nord, 90° est) : le vent dénude les pentes qui lui font face et le
  terrain découvert, et dépose la neige sous le vent des crêtes et dans les creux, où
  s'amassent les congères.
- **Itérations** : les passes de la simulation ; davantage donne des congères plus lisses.
- **Seulement sous Frost et les couverts de neige** : de la neige seulement là où Frost ou un couvert de
  couches de neige est peint.

L'image à côté des réglages montre la carte vue du dessus avec la neige qu'elle
déposerait, recalculée à chaque changement, avec la part du terrain sous la neige
et la congère la plus profonde. **Qu'il neige** la dépose en arrière-plan, en une étape à
annuler, dans la sélection s'il y en a une : chaque colonne monte de la profondeur
de la neige en huitièmes de bloc — les couches de neige de Minecraft, de 1 à 8, puis des blocs de neige
entiers en dessous —, prend le terrain Snow, et est lissée (quoi que dise
l'interrupteur **Lisser le terrain** de la carte) pour que l'export écrive les couches. Un
couvert Frost ou de neige peint à cet endroit est retiré de la colonne, sa neige faisant désormais partie
du sol ; l'eau et la glace de Frost restent telles quelles.

## Les vues 3D {#the-3d-views}

**Vue 3D** montre toute la carte en 3D, bloc par bloc, avec les textures du jeu. Placez-la dans n'importe quelle zone ; chaque zone **Vue 3D** a son propre mode, sa propre eau et sa propre caméra.

- Le glisser gauche fait tourner la vue, le glisser droit la déplace. La molette vole vers le terrain sous le curseur et en revient ; Alt + molette rapproche la vue autour du point autour duquel elle tourne, Shift + molette déplace la vue. Un double-clic regarde le point sous le curseur.
- **W A S D** ou les flèches survolent la carte, **Q** et **E** descendent et montent (Shift : plus vite).
- L'en-tête choisit le mode (**Terrain**, **Hauteur**, **Pente**, **Biome**, **Relief**, **Vraies couleurs**), **Afficher l'eau**, **X-ray** (les grottes sous le sol dessinées à travers lui, chaudes près de la surface, froides en profondeur), **Objets** (les arbres, buissons et rochers des calques, affichés ou masqués) et **Densité** (le terrain coloré selon le nombre d'objets que ses calques placeront, de peu en bleu à beaucoup en rouge), **Shaders** (le soleil : l'aspect d'un pack de shaders Minecraft, avec les ombres du soleil projetées par les collines et les arbres, de l'ombre là où les blocs se resserrent, une lumière du soleil plus chaude et les couleurs AgX du côté **Rendu** ; mémorisé d'une session à l'autre), et des boutons pour regarder le milieu de la vue de la carte ou afficher toute la carte.
- Dans l'aspect **Terrain**, chaque bloc affiche sa texture issue du jeu et des mods et packs de ressources lus dans le panneau **Blocs**. **Réglages ▸ Graphismes ▸ Textures du jeu dans les vues 3D** le désactive.
- Les grandes cartes sont dessinées plus grossièrement au loin et bloc par bloc près des yeux ; **Réglages ▸ Graphismes** règle la quantité que les vues chargent (voir [Réglages](#settings)).

Le panneau **Sculpture 3D** est une vue 3D dotée des outils (ci-dessous), et son mode **Joueur** parcourt le terrain à pied comme dans le jeu. Le **Diorama** montre la carte vue d'aplomb comme le jeu la montrerait. Le côté **Rendu** la calcule par lancer de chemins (path tracing).

![L'espace de travail 3D du côté Monde : la Vue 3D au-dessus de la carte](images/view3d.png)

![La Vue 3D avec X-ray activé : les grottes qui luisent à travers le sol](images/xray.png)

## Sculpture 3D {#3d-sculpt}

[![Espace de travail Sculpture 3D annoté, avec les réglages du pinceau, les niveaux, et les cartes des pentes et des hauteurs.](assets/workspaces/3d-sculpt.webp)](assets/workspaces/3d-sculpt.webp)

Utilisez les réglages du pinceau pour ajuster le trait, et les cartes des pentes et des hauteurs pour lire le sol alentour. [Voir en taille réelle](assets/workspaces/3d-sculpt.webp).

![Le mode Joueur de Sculpture 3D, les touches listées en bas](images/player-ghost.png)

Sculpter en 3D a son propre éditeur, **Sculpture 3D** (son espace de travail se trouve à côté
de 3D ; le bouton **Sculpter** de la **Vue 3D** l'ouvre) : une vue 3D qui fonctionne avec
l'outil choisi dans le panneau **Outils**, comme la carte, avec ses **Réglages de
l'outil** et le pinceau qu'utilise la carte : celui choisi dans le panneau **Pinceaux**,
sa forme (images personnalisées comprises, tournées telles qu'elles sont), sa taille, son intensité
et sa rotation étant celles de **Réglages du pinceau**. Un pinceau choisi là, ou une taille
réglée là, vaut aussitôt pour **Sculpture 3D**. Son espace de travail montre le panneau **Outils**,
**Réglages de l'outil** et **Réglages du pinceau** à gauche, la carte, le panneau **Pinceaux**
et les niveaux à droite ; le haut de la vue nomme l'outil en main,
le pinceau avec sa taille et son intensité (un clic dessus affiche le panneau **Pinceaux**,
souligné un instant, et l'ajoute à l'espace de travail s'il n'y est pas),
et indique ce que font les boutons. (Un espace de travail **Sculpture 3D** disposé par une
version antérieure reçoit ces panneaux une fois ; un espace auquel on a donné le panneau **Outils** à la main
est laissé tel quel. **Sculpture 3D** avait son propre pinceau avant la 0.4 : il cède la place
au pinceau partagé.)

- **Élever / Abaisser** sculpte en 3D : il pousse la surface vers l'extérieur (le bouton
  gauche) ou vers l'intérieur (le droit) sous le pinceau, le long de sa pente, une couche à
  la fois — à sa **Vitesse** dans **Réglages de l'outil**, en blocs par seconde à pleine
  force —, la forme du pinceau fixant jusqu'où va chaque point : un clic
  ajoute une bosse, le maintenir la fait grandir, et sur une falaise il construit vers l'extérieur, en
  surplombs, ou y creuse des grottes.
- **Lisser** lisse les colonnes sous le pinceau exactement comme sur
  la carte — même noyau, même force et mêmes passes, la forme du pinceau (un
  tampon aussi) ne façonnant que son atténuation — : un trait en 3D et un trait sur la carte
  au même endroit laissent les mêmes hauteurs. (Smooth3d, par son
  raccourci, fait toujours fondre la matière sculptée en 3D, par le lissage de Taubin.)
- **Peindre le terrain** peint le terrain choisi dans **Terrain** ou **Blocs**, ou un
  bruit de plusieurs, sur les colonnes sous le pinceau et sur la matière
  sculptée à cet endroit ; le bouton droit remet le terrain propre de la carte. Sur la
  carte aussi, **Peindre le terrain**, le **Pinceau dégradé** et **Peinture auto** repeignent la
  matière sculptée au-dessus des colonnes qu'ils peignent.
- Les autres pinceaux de la carte — **Aplanir**, **Fixer la hauteur**, **Rendre rugueux**, le **Pinceau
  dégradé**, **Peindre le biome**, **Peinture auto** et **Biome auto**, couverts du sol, objets,
  tailles d'arbres, poches, calques combinés, le **Pinceau d'eau**, les dalles — agissent sur
  les colonnes autour du point sous le curseur, comme sur la carte ;
  la **Pipette** et **Inonder** agissent là où
  pointe le clic. Un outil propre à la carte — les sélections, **Déplacer**, **Route**,
  **Rivière**, les annotations — l'indique en haut de la vue, où le bouton gauche
  fait alors tourner la vue et le droit la déplace.
- Le pinceau s'oriente comme le terrain sur toute sa surface — la moyenne
  des faces entre sol et air dans son rayon (jusqu'à 16 blocs),
  chacune comptant pour sa surface, moins vers le bord —, et non selon la face du
  bloc sous le curseur : sur une pente en marches d'un bloc, les marches et les
  contremarches s'additionnent pour donner la pente, à quelques degrés près (2,4° au plus sur une
  pente de 22°, là où la face sous le curseur s'en écartait de 52°), et il glisse
  en douceur d'une image à l'autre à mesure que le curseur bouge. **Élever / Abaisser** travaille
  verticalement sur les pentes jusqu'à 25°, sur les mêmes colonnes que l'**Élever** de la carte,
  et le long de la surface à partir de 40° (falaises, parois et plafonds de grottes, en
  **Fantôme** aussi), en passant progressivement de l'un à l'autre.
- Le pinceau des outils qui agissent sur des colonnes (**Peindre le terrain**, **Lisser** et
  les pinceaux de la carte) montre exactement les colonnes qu'il prend : son contour, aussi large en
  blocs que sur la carte, posé sur le terrain colonne par colonne, et dans la
  vue du joueur, les blocs de ces colonnes marqués à n'importe quelle hauteur, falaises
  comprises. Les outils qui façonnent en 3D montrent le pinceau posé le long de la pente.
- Shift + glisser déplace la vue, Alt + glisser (ou le bouton du milieu) la fait tourner.
  La molette vole vers le terrain sous le curseur, jusqu'à quelques blocs
  au-dessus, sur une carte de n'importe quelle taille, et la vue tourne autour de ce point
  dès lors ; Alt + molette rapproche la vue autour de ce autour de quoi elle
  tourne ; Shift + molette avance au-dessus du terrain ; ⌘ (Ctrl) + molette
  règle la taille du pinceau. En 3D, un pinceau
  sculpte 64 blocs alentour au plus : le travail d'une touche croît comme le cube
  de sa taille — une touche d'**Élever / Abaisser** prend environ 18 ms à 64, 50 ms à
  96 et 145 ms à 128, le lissage de la matière sculptée 32, 200 et 310 ms —, donc
  un pinceau plus grand travaille comme un de 64 pour les outils qui façonnent ou peignent la matière
  (**Élever / Abaisser**, **Peindre le terrain**), le haut de la vue affichant sa taille dans
  la couleur d'accent et **Réglages du pinceau** l'indiquant sous **Taille** ; les
  pinceaux de la carte vont aussi loin que sur la carte.
- **Joueur** se déplace dans la vue comme dans Minecraft avec Axiom, pour voir et
  sculpter le terrain à hauteur de joueur : il descend là où regarde le milieu
  de la vue, avec le corps de Minecraft (0,6 × 1,8 bloc, ses yeux à
  1,62) et son champ de vision.
  - Il ressemble au jeu : les textures des blocs du jeu lui-même (lues
    dans le Minecraft installé sur l'ordinateur, comme le fait le panneau **Blocs**),
    la lumière du jeu — dessus en pleine lumière, côtés selon z et x plus sombres,
    coins où les blocs se resserrent ombrés comme le fait son éclairage doux —, son
    ciel bleu au soleil carré, ses nuages à 192 et son brouillard, dans lequel
    le terrain lointain s'efface. L'eau profonde assombrit son fond d'un niveau de lumière par bloc.
    Les blocs que prend le pinceau sont marqués du lavande d'Axiom, plus vif
    le long du bord de ce qu'il prend, et le bloc sous le curseur (ou le
    réticule) est entouré comme le fait le jeu. Sans Minecraft installé,
    les blocs gardent leurs couleurs. En **Hauteur**, **Pente**, **Biome** et **Relief**, la
    vue garde son propre aspect.
  - Curseur libre, il fonctionne comme l'éditeur d'Axiom : le bouton gauche regarde
    autour (tout comme les flèches), le droit utilise l'outil sous le
    curseur (Alt + droit : son inverse, **Creuser** pour **Sculpter**), celui du milieu prélève
    le bloc sous le curseur pour **Peindre** ; Ctrl (⌘) + gauche tourne autour du
    point sous le curseur, Ctrl + droit déplace la vue, Ctrl + milieu
    règle la taille du pinceau, et la molette règle la vitesse de vol (de 10 à 800 %,
    aussi dans la barre du bas, qui liste ce que font les boutons et les touches).
  - Un clic prête la souris à la vue, comme dans le jeu : elle regarde alors autour
    à mesure que la souris bouge, le réticule vise, le bouton droit utilise l'outil
    (construit) et le gauche son inverse (casse) ; Esc rend la souris.
    Le clic qui prend la souris ne sculpte rien.
  - Les touches du jeu : W A S D pour marcher, Ctrl (ou W deux fois) pour sprinter, Space pour sauter
    — en maintenant, de nouveau à l'atterrissage —, deux fois rapidement pour voler (Space pour monter, Shift ou Q
    pour descendre ; deux fois encore, ou descendre en vol jusqu'au sol, pour atterrir), Shift (ou Q)
    pour s'accroupir, et un joueur accroupi ne tombe pas d'un rebord ; marcher contre une
    marche d'un bloc fait sauter dessus (le saut automatique de Minecraft). Tourner ou
    déplacer la vue avec Ctrl fait voler.
  - **Fantôme**, choisi en bas à droite de la vue (**À pied**,
    **En vol**, **Fantôme**) ou avec G (sa touche se change dans **Réglages ▸
    Clavier**), vole à travers tout, comme le mode spectateur du jeu :
    dans les grottes, sous les surplombs, le long des tunnels, pour y sculpter ou y peindre.
    Space monte, Shift (ou Q) descend, Ctrl va plus vite, à la vitesse de vol. Avec
    les yeux dans le sol, la vue voit à travers — ses bords assombris,
    **Dans le sol** indiqué dans la barre — jusqu'à l'air au-delà et à ce qui s'y
    trouve, les parois et le sol d'une grotte, et le curseur et le pinceau travaillent sur cette
    surface, celle qui est montrée. G de nouveau, ou **En vol**, sort du mode **Fantôme** en volant ; à l'intérieur
    du sol, le joueur remonte jusqu'au premier air au-dessus.
  - L'eau ralentit et permet de nager, et en dessous le monde devient bleu et sombre,
    comme dans le jeu ; la matière sculptée sous le joueur le soulève, et une chute
    hors de la carte le ramène là où il se tenait en dernier. Le mode **Joueur** désactivé, la
    caméra orbitale revient depuis les yeux du joueur.

La matière sculptée est conservée par cubes de 16 blocs, chacun valant pour tout son
cube. Un pinceau sur la carte qui déplace le sol sous elle l'emporte avec lui : dans
les colonnes que le pinceau déplace, ce qui a été sculpté garde sa forme et suit
le sol, vers le haut ou vers le bas, du nombre de blocs entiers dont le sol s'est déplacé à cet endroit, et le
sol que le pinceau a déplacé apparaît autour (une étape à annuler avec celle du pinceau).
Un surplomb reste un surplomb sous un léger **Élever**, **Abaisser** ou **Lisser** à côté de
lui, sur la carte ou dans **Sculpture 3D**. Les traits en 3D ne gardent que les cubes qu'ils
modifient, et une carte ouverte abandonne les cubes qui ne contiennent rien en propre —
les versions précédentes en créaient sur toute la portée du pinceau, et le sol
modifié ensuite sous eux n'y apparaissait pas —, en indiquant combien.

Le pinceau est posé sur la pente sous le curseur, lue dans la matière
alentour lissée sur cinq blocs, de sorte qu'il glisse sur les marches du terrain
sans trembler, et qu'un pinceau personnalisé garde sa forme sur un flanc de colline. Là où
cette pente lissée et la face visée ne s'accordent pas — au pied d'une
falaise, sur une arête, dans un creux —, la face l'emporte, de sorte que le pinceau
travaille toujours vers l'œil, jamais dans la matière ni le long d'elle. La **Vue 3D** ordinaire ne fait que montrer le monde
(sa molette fonctionne de la même façon).

De près, chaque bloc se lit par une teinte qui lui est propre et un fin trait le long de ses
arêtes (qui s'estompe à quelques dizaines de blocs), et l'eau qui descend par paliers — les
niveaux d'une rivière qui dévale une pente — montre ses chutes.

La façon dont la matière sculptée est stockée est décrite dans [le fonctionnement interne](internals.md#sculpted-volumes).

## Diorama {#diorama}

Le **Diorama** (bêta) est une vue de la carte d'aplomb, comme le
jeu la montrerait depuis le ciel : bloc par bloc, avec les textures du jeu
(et celles des mods et packs de ressources lus dans le panneau **Blocs**), les
arbres, plantes, maisons et autres objets que l'export placerait, l'eau
au-dessus des hauts-fonds laissant voir leur fond, et une lumière venue du nord-ouest
qui fait ressortir pentes, falaises et vallées, chaque arbre et chaque bâtiment projetant
son ombre vers le sud-est. C'est un éditeur comme la carte et la **Vue 3D**,
dans la section **Affichage** du sélecteur d'une zone : placez-le à côté de la carte 2D pour
peindre sur l'une et voir le résultat sur l'autre, détachez-le ou donnez-lui toute
la fenêtre. Il suit les modifications de la carte : les tuiles modifiées sont
reconstruites, les anciennes restant affichées jusque-là. Plusieurs zones **Diorama** peuvent être ouvertes à
la fois, comme plusieurs **Vues 3D** : chacune a son propre emplacement, son zoom, son orientation et son mode **Surface**
ou **Grottes**, conservés avec la disposition (chacune construit ses propres tuiles, donc deux prennent
deux fois la mémoire d'une seule).

![Le Diorama au-dessus d'un village, chaque bloc texturé](images/diorama.png)

![Le Diorama avec Grottes activé : le sol des grottes sous une hauteur](images/diorama-caves.png)

- Faites glisser pour vous déplacer, la molette (ou un pincement) pour zoomer, jusqu'aux blocs,
  **Space** pour revenir au milieu de la carte.
- **R** tourne la vue d'un quart de tour dans le sens horaire (**Shift + R** en arrière) : nord,
  est, sud ou ouest en haut. Le petit **N** en bas à droite indique le nord.
- **Grottes** (le bouton dans l'en-tête de la zone, ou **C**) montre ce qui se trouve
  sous une hauteur : le sol des grottes, des ravins et des lacs souterrains, dans leurs
  propres blocs, plus sombres à mesure qu'ils sont plus loin en dessous, et la roche presque
  noire. **Page Up** et **Page Down** déplacent la hauteur d'un bloc (**Shift** : 8
  blocs) ; les réglages ont un curseur. Au-dessus du terrain, il montre la surface.
- Le bandeau du haut indique ce qui est affiché, le bloc sous le pointeur
  (x, y, z : y est le dessus du bloc vu), combien de chunks sont visibles et
  quelle direction est en haut ; sa roue dentée contient les réglages : **Surface** ou **Grottes**, la
  hauteur, quelle direction est en haut et la force du relief. Le bandeau du
  bas liste les touches.

Les tuiles sont construites par l'exportateur lui-même, en arrière-plan, les plus proches de la
vue d'abord, de sorte que ce qui s'affiche est ce qu'un export écrirait. De chaque colonne,
seul ce qui peut être vu du dessus est conservé : là où quelque chose se trouve sous l'air ou
l'eau, avec ce qui se tient dessus. Une carte de 1024 × 1024 blocs est construite en
environ un quart de seconde sur un M4, et une image prend environ 2 ms de la
carte graphique. De loin, chaque tuile est une petite image ; de près, chaque bloc
est dessiné avec sa texture. Le sol des tuiles vues le moins récemment est
abandonné au-delà de 384 Mo, et reconstruit quand on le regarde.

## Vraies couleurs {#true-colour}

> 📷 **Capture d'écran :** la même partie d'une carte côte à côte dans deux zones de carte (l'espace de travail **Cartes**) : le mode **Terrain** à gauche, **Vraies couleurs** à droite, avec un pack de ressources lu.

**Vraies couleurs** montre la carte telle qu'elle apparaîtra dans le jeu une fois exportée,
plutôt que dans les couleurs propres à Massif : le dessus de chaque bloc a la couleur de sa
texture, et l'herbe, les feuilles, les lianes et l'eau prennent la teinte que le jeu leur donne
dans le biome où elles se trouvent, peint ou automatique, lue dans les cartes de couleurs
du jeu selon la température et les précipitations du biome (ou les couleurs que le
biome désigne lui-même : badlands, marais, océans chauds). Un biome River peint en
bleu en mode **Biome** a ici de l'herbe verte, comme dans le jeu. Les plantes des couverts
et les blocs des arbres s'affichent aussi dans leurs propres couleurs, tout comme les blocs
des mods, d'après leurs textures. Les vues 3D ont le même mode : leurs
textures teintées de la même façon.

Les couleurs viennent des blocs lus dans le panneau **Blocs** : ceux du jeu,
puis chaque mod, puis chaque pack de ressources ajouté là, dans leur ordre, le dernier
pack l'emportant comme le fait un pack placé plus haut dans la liste du jeu (clic droit sur la puce d'un
pack pour le lire plus tôt ou plus tard). Comme dans le jeu, chaque pack passe par-dessus chaque
mod, quel que soit l'ordre dans lequel ils ont été ajoutés : un pack qui retexture ou
recolore les blocs d'un mod (ArdaCraft par-dessus les herbes et feuilles de Conquest Reforged)
montre son propre aspect, ses textures, ses modèles et ses cartes de couleurs. Les fichiers `colormap/grass.png` et
`foliage.png` d'un pack remplacent ceux du jeu, et les packs faits pour OptiFine (ou MCPatcher)
donnent aux blocs leurs propres cartes de couleurs : `optifine/colormap/*.properties` avec
leurs `blocks=`, lues selon la température et les précipitations (`format=vanilla`), selon le
biome et la hauteur (`format=grid`, une colonne par biome selon les numéros d'OptiFine, une
ligne par bloc de hauteur à partir de `yOffset`) ou comme une seule couleur (`format=fixed`),
ainsi que `water.png`, `pine.png`, `birch.png`, `swampgrass.png`,
`swampfoliage.png` et `palette.block.*` dans `color.properties`. Les packs laissés
sous forme de dossiers dans le `resourcepacks` d'une instance sont lus aussi. Une note en
bas à gauche de la carte indique de qui viennent les couleurs affichées. Le côté **Rendu** teinte
ses blocs avec les mêmes cartes.

La vue est dessinée tuile par tuile en arrière-plan, comme les autres modes, et
de nouveau là où la carte est modifiée, ou quand d'autres blocs ou packs sont lus.

## Mods et packs de ressources {#mods-and-resource-packs}

Massif peint avec tous les blocs de votre jeu, et des mods et packs de ressources que vous lui donnez. **Fichier ▸ Jeu et mods…** (aussi **Jeu et mods…** en haut du panneau **Blocs**) les choisit :

- **Minecraft** : la version du jeu lue, trouvée parmi les installations du launcher. **Choisir…** lit **le fichier jar client d'une autre version**.
- **Mods** : **Ajouter des mods…** prend les jars de mods qui ont des blocs (depuis le dossier `mods` de votre instance), les packs de ressources (`.zip`) qui leur donnent leurs textures, et les listes de blocs faites pour WorldPainter (`.csv`) qui donnent leurs états : leurs blocs sont peints et exportés comme ceux du jeu. **Instance…** prend d'un coup l'instance d'un modpack (CurseForge, Prism, Modrinth…) : ses mods avec des blocs, ses packs de ressources et ses listes de blocs, par-dessus la version du jeu qu'elle utilise.
- Chaque mod ou pack est une puce : clic droit dessus pour **Lire avant** ou **Lire après (l'emporte)**, comme un pack placé plus haut dans la liste du jeu l'emporte, ou pour le **Retirer**.

Une fois lus, les blocs d'un mod se trouvent dans le panneau **Blocs** et parmi les terrains, ses biomes dans le panneau **Biomes** (voir [Biomes des mods et des data packs](#biomes-of-mods-and-data-packs)), ses textures dans les vues 3D et dans [Vraies couleurs](#true-colour), et ses structures parmi celles de l'outil **Structures**. Un pack de ressources lu change les textures et les couleurs que Massif affiche, par-dessus celles des mods. L'export écrit les blocs des mods par leurs identifiants : ouvrez le monde avec ces mods installés. La fenêtre d'export avertit quand la version choisie ne convient pas aux mods de la carte.

![Fichier ▸ Jeu et mods… : la version de Minecraft trouvée, les mods et les instances](images/game-and-mods.png)

### Palettes de blocs {#block-palettes}

Une palette de blocs indique de quoi sont faits les terrains d'une carte : l'herbe,
la roche, le sable, le gravier et la neige que le générateur pose selon la hauteur et la pente (ainsi que le
basalte et la pierre noire le long d'une mer de lave), les autres terrains naturels (terre,
podzol, mousse, boue, argile, glace…), et la roche en dessous, où les grottes sont
creusées et les minerais posés. **Lacs**, **Rivières**, la peinture automatique et les pinceaux
peignent les mêmes terrains, si bien que leurs plages et leurs lits suivent aussi la palette.
Un terrain qu'une palette laisse de côté est celui du jeu ; vos propres terrains ne sont
jamais touchés.

![La fenêtre des palettes de blocs](images/palettes.png)

**Vanilla**, les blocs du jeu, est fournie avec Massif. Un mod peut aussi avoir une palette
de ses blocs, proposée seulement une fois les blocs de ce mod lus (voir
[Blocs des mods](#blocks-from-mods)) : les menus listent Vanilla, les palettes
des mods lus pour cette carte, et les vôtres. Massif ne connaît aucun mod dans son
code : la palette d'un mod est une donnée, un *profil de mod* fourni avec Massif
(`crates/massif-core/assets/mods/<namespace>/` : le nom du mod, la version
du jeu pour laquelle il est fait, et sa palette), et n'importe quel mod peut en avoir un.

Le profil de Conquest Reforged, par exemple, a une palette faite à partir des listes
que Conquest écrit pour WorldPainter (`conquest_wp.csv`) : ses blocs d'herbe,
terre limoneuse et terre brune, sols forestiers pour le podzol, sphaigne, boues,
calcaires gris et moussus, petites pierres et rochers sur les sols rocailleux, sable
beige sur les plages, graviers et galets dans les lits de rivières et de lacs, neige sur
calcaire glacé, glace de glacier et basalte altéré, plusieurs blocs se partageant
chaque surface par plaques. La roche en dessous reste la pierre du jeu, si bien que les
minerais sont ceux du jeu.

**En choisir une.** **Blocs** dans les réglages de **Nouvelle carte** choisit la palette d'une
nouvelle carte ; son aperçu la montre, et la ligne sous les réglages nomme la
version à laquelle elle est destinée : celle que nomme le profil de son mod. Quand une palette utilise
les blocs d'un mod pas encore lu mais installé dans une instance de cet ordinateur,
**Créer la carte** (et **Blocs** dans le panneau **Infos**) lit cette instance comme le fait
**Utiliser** du panneau **Blocs**. Plus tard, **Blocs** dans le panneau **Infos** (**Monde**)
fait passer toute la carte à une autre palette d'un coup, en une étape à annuler : rien
n'est repeint, les terrains sont seulement faits d'autres blocs. La carte garde
sa palette dans son fichier.

**Les vôtres.** **Modifier les palettes…** en bas de l'un ou l'autre menu ouvre les
palettes. Vanilla et les palettes des mods lus sont affichées telles quelles : **Dupliquer** en fait une
à vous à partir de n'importe laquelle, **Depuis cette carte** une à partir des blocs des
terrains de la carte ouverte. Choisissez un terrain (ceux du générateur d'abord, puis les autres, un
point marquant ceux que la palette définit), puis chacune de ses couches depuis la
surface vers le bas : sa profondeur, si ses blocs sont disposés par plaques et de quelle
taille, et ses blocs, chacun avec un poids (sa part est affichée à côté).
Cliquez sur une couche pour la choisir, puis sur un bloc dans la grille en dessous (ceux du jeu et
des mods lus dans **Blocs**, avec une recherche) ou tapez n'importe quel identifiant avec ses propriétés
(`mod:block[axis=x]`), pour un bloc d'un mod ou d'un pack de ressources non lu ici.
**+ Layer** en ajoute une sous les autres, **Revenir à celui du jeu** rend le
terrain au jeu. **Roche sous les terrains** définit la roche au-dessus et
en dessous de Y 0. Vos palettes sont conservées avec les réglages de Massif ; une palette modifiée depuis
qu'elle a été donnée à une carte lui est redonnée en la choisissant dans **Blocs**.

### Blocs des mods {#blocks-from-mods}

Massif peint avec les blocs de n'importe quel mod comme avec ceux du jeu : les 17 000 blocs
de Conquest Reforged, Chipped, Macaw's et consorts, faits pour Forge,
NeoForge, Fabric ou Quilt. Aucun mod n'est traité à part : ce que Massif lit de
l'un (son jar, son instance, sa liste pour WorldPainter), il le lit de tous.

> 📷 **Capture d'écran :** le panneau **Blocs** avec les blocs d'un mod listés sous son nom, la recherche en trouvant un, **Toutes les formes** activé.

**Jeu et mods.** Le panneau **Blocs** liste les blocs avec lesquels peindre ; le
jeu et les mods dont ils viennent se règlent dans **Fichier ▸ Jeu et mods…**, qu'ouvre aussi
le bouton en haut du panneau **Blocs** : la version de Minecraft
(trouvée à côté de chaque instance et partout où le launcher officiel, CurseForge
sur n'importe quel disque, l'application Modrinth, Prism, MultiMC, ATLauncher ou GDLauncher
la gardent ; **Choisir…** pour un autre jar), les mods et les instances. Le
panneau **Terrain** contient les terrains propres à la carte.

**En une étape, depuis l'instance du modpack.** Massif parcourt les
instances installées sur cet ordinateur (CurseForge, Prism, MultiMC, Modrinth ou le
launcher officiel, sur n'importe quel disque) à la recherche de mods avec des blocs, quels que soient ces mods.
Ceux dont les blocs ne sont pas encore lus sont listés dans **Fichier ▸ Jeu et mods…**
(aussi le bouton en haut du panneau **Blocs**) sous
**Mods avec des blocs dans vos instances Minecraft** : chaque instance sur une ligne,
avec son chargeur, la version du jeu qu'elle utilise et le nombre de mods avec
des blocs qu'elle contient, et **Utiliser** la lit. Cliquez sur une ligne pour déplier ses mods, un par
ligne, par nom : le nom que le mod se donne (dans `mods.toml`,
`fabric.mod.json` ou `mcmod.info`), sinon le nom de fichier de son jar sans ses
versions ni son chargeur, puis son identifiant et son nombre de blocs ; survolez un mod
pour voir le nom de fichier de son jar. Quand il y en a beaucoup, une recherche au-dessus de la liste trouve
instances et mods par nom, identifiant ou nom de fichier, et déplie les instances sur
les mods qu'elle trouve. Les instances avec des listes de blocs pour WorldPainter
viennent en premier. **Instance…** lit n'importe quel autre modpack : choisissez son dossier (celui qui contient
`mods`, ou celui de l'instance elle-même). Lire une instance :

- lit ses mods qui ont des blocs (les autres, Sodium, Iris et consorts,
  sont laissés de côté), sa liste de blocs faite pour WorldPainter (voir plus bas), et
  les packs de ressources qu'elle a activés dans le jeu ;
- lit les blocs que créent ses scripts KubeJS, comme un mod nommé KubeJS : ceux
  que ses scripts de démarrage enregistrent (`StartupEvents.registry('block', …)`, ou
  `onEvent('block.registry', …)` avant KubeJS 6), avec le nom, le type
  (un cube, une dalle, des escaliers, une barrière, un muret, une culture) et les textures que le script
  leur donne (`displayName`, `textureAll`, `texture('up', …)`, `model`), les
  textures de son dossier `kubejs/assets`, comme KubeJS lui-même les crée au
  démarrage du jeu ; ainsi que les états, modèles et textures écrits dans ce
  dossier, qui l'emportent sur ce que Massif tire d'un script. Massif lit les
  scripts, il ne les exécute pas : un bloc dont l'identifiant est construit par du code (dans une
  boucle, à partir d'une variable) n'est pas connu ;
- les lit par-dessus la version du jeu qu'utilise l'instance, quand cette version est installée sur cet ordinateur ;
  sinon par-dessus la version lue à ce moment, et le panneau l'indique.

**Un fichier à la fois.** **Ajouter des mods…** prend les jars de mods (depuis le
dossier `mods` d'une instance), des packs de ressources (`.zip`, lus après les mods :
les textures d'un pack remplacent celles de son mod) et des listes de blocs pour WorldPainter
(`.csv`). Chacun s'affiche comme une puce ; cliquer dessus le retire. Ils sont
mémorisés, et relus à chaque démarrage de Massif.

**Textures connectées.** Fusion dessine une texture à travers plusieurs blocs
(continue), selon la position (aléatoire) ou jointe aux blocs voisins
(connectée), à partir d'une planche de tuiles que décrit son `.png.mcmeta` ;
OptiFine (et Continuity, qui lit ses fichiers) fait de même à partir de
`optifine/ctm/**/*.properties` : `method=ctm` (47 tuiles), `ctm_compact`,
`horizontal`, `vertical`, `repeat` et `random`, pour les textures
(`matchTiles`) ou les blocs (`matchBlocks`) qu'ils nomment, sur les faces qu'ils nomment.
Le panneau **Blocs** montre chaque bloc avec la tuile d'un bloc seul, à la
taille d'un bloc. Dans la vue **Vraies couleurs**, de près, chaque dessus montre les tuiles
que lui donnent ses voisins : un bloc se joint à ceux du même bloc à la même
hauteur à côté de lui.

**Les blocs.** Les blocs d'un mod viennent après ceux du jeu, dans ses propres onglets
créatifs quand il en donne (`assets/<namespace>/groups/*.txt` : les 36 de Conquest
Reforged, Cobble and Brick, Advanced Masonry, Roofing…), avec leurs vraies textures et leurs vrais noms, sinon par
famille. Une famille que le nom d'un bloc n'indique pas est déduite de la façon dont le
bloc est dessiné : une croix de deux plans, une culture ou des feuilles font une plante (les
`amaranth`, `cattail`, `barley` d'un mod), des planches ou une bûche font du bois (ses
barrières, portes, panneaux), des briques, de la pierre taillée ou de la roche un bloc de construction. Une plante
dessinée avec un modèle qui lui est propre (lentilles d'eau, trèfle, litière de
feuilles, lierre, pompons de Regions Unexplored) est reconnue par les tags de plantes du jeu où le mod la place
(fleurs, pousses, feuilles, cultures, ce que les arbres traversent en poussant, ce qui
s'escalade), un pot qui la contient ne l'est pas. Les blocs de sol d'un mod (`silt_grass_block`,
`peat_dirt`, `volcanic_ash`, et ceux qui ne sont pas tout à fait entiers, `peat_dirt_path`,
`silt_farmland`) vont avec les sols. Les blocs entiers, les plantes et les blocs du
sol s'affichent d'abord ; **Toutes les formes** ajoute toutes les autres formes (les
onglets d'un mod listent chaque bloc une fois, et ses formes le suivent) : dalles, escaliers,
arches, chapiteaux, dalles verticales, barrières, portes… La recherche parcourt
chaque bloc et chaque forme, coché ou non. Un bloc
entier devient un terrain et tout autre (une plante, une forme) un couvert du sol, comme
ceux du jeu. Les terrains d'un mod se mélangent, se posent en motifs et en lits, et
servent la peinture automatique comme les autres. Les grandes plantes d'un mod (ses lilas,
pivoines…) poussent en leurs deux moitiés, et ses plantes poussent
sur son propre sol : son herbe, sa mousse, ses sols forestiers, ses terres, ses sols, ses limons,
ses boues et sa tourbe comptent comme sol.

**N'importe quel bloc par son identifiant.** Pour un bloc que rien dans le panneau ne trouve, tapez son identifiant
dans le champ sous la recherche, avec ses propriétés s'il en a :
`regions_unexplored:redwood_log[axis=x]`. **En terrain** le peint comme
sol, **En couvert** le fait pousser sur le sol. Un bloc parmi ceux qui ont été lus
garde ses textures ; un autre est écrit tel que tapé et dessiné en gris, et le
jeu a besoin de son mod pour l'avoir. Un identifiant ou une propriété mal tapés indiquent ce qui ne va pas,
et une propriété que la liste d'un mod pour WorldPainter ne donne pas est refusée.

**La liste d'un mod pour WorldPainter.** Certains mods écrivent une liste de leurs blocs
pour WorldPainter, au format des matériaux personnalisés de WorldPainter (`<mod>_wp.csv`,
que WorldPainter lit dans le dossier `materials` de ses réglages :
Conquest Reforged écrit `conquest_wp.csv`), et certains, à côté, la liste
de tous les blocs que le jeu enregistre (`blocks-pls.txt`). Massif les lit pour
n'importe quel mod, depuis l'instance ou depuis le dossier de WorldPainter, de sorte qu'un
utilisateur de WorldPainter retrouve les mêmes blocs : la liste donne chaque propriété de chaque bloc
et les valeurs qu'elle prend ; la liste du registre distingue les vrais blocs des
fichiers de blocs du jar que le jeu n'enregistre jamais (79 dans celui de Conquest), que
Massif laisse de côté. Les objets (schematics) faits de blocs à formes d'un mod gardent des états valides quand ils sont
tournés ou mis en miroir : une arche orientée nord–sud passe en est–ouest, les formes gauche et
droite s'échangent dans un miroir.

**Profils de mods : une palette pour n'importe quel mod.** Ce que Massif sait d'un mod au-delà
de son jar est une donnée, un dossier par mod dans `crates/massif-core/assets/mods/`,
nommé d'après l'espace de noms de ses blocs. Massif fournit des profils pour Conquest
Reforged (`conquest`), Biomes O' Plenty (`biomesoplenty`), Regions
Unexplored (`regions_unexplored`) et Oh The Biomes We've Gone
(`biomeswevegone`) ; un profil n'est utilisé qu'une fois les blocs de son mod lus.
N'importe qui peut en écrire un pour un autre mod, sans code :

- `profile.json` : le nom du mod tel que son jar le donne, son espace de noms, et la
  version du jeu pour laquelle il est fait :

  ```json
  { "name": "Regions Unexplored", "namespace": "regions_unexplored", "minecraft": "1.21.1" }
  ```

- `biomes` dans `profile.json` (facultatif) : le biome qu'appelle chacun des blocs
  du mod. Un terrain fait de ce bloc (depuis le panneau **Blocs**) le prend
  là où le biome est laissé en automatique : **Biome auto**, le mode **Biome** de la carte
  et l'export lui donnent ce biome, comme le sable d'un désert donne le
  désert. La boue de tourbe de Regions Unexplored donne son bayou, son podzol limoneux sa
  forêt d'érables automnale :

  ```json
  { "name": "Regions Unexplored", "namespace": "regions_unexplored", "minecraft": "1.21.1",
    "biomes": { "regions_unexplored:peat_mud": "regions_unexplored:bayou" } }
  ```

- `palette.json` (facultatif) : une palette de blocs faite des blocs du mod, ceux du
  jeu mêlés à votre guise. `terrains` associe un terrain intégré (`Grass`,
  `Dirt`, `Coarse Dirt`, `Podzol`, `Moss`, `Mud`, `Clay`, `Rocky`, `Sand`,
  `Red Sand`, `Gravel`, `Snow`, `Ice`, `Basalt`…) à ses couches depuis la
  surface vers le bas : des blocs avec leurs poids, une plage de profondeur en blocs, et
  `patches`, la largeur des plaques de ses blocs. `colors` donne la couleur de chaque
  bloc du mod, pour la carte avant que le jeu ne soit lu. La façon la plus simple
  d'en écrire une : faire la palette dans **Modifier les palettes…** avec le mod lu,
  puis la copier depuis les réglages de Massif.

  ```json
  { "name": "Regions Unexplored", "colors": { "regions_unexplored:peat_mud": [67, 56, 45] },
    "terrains": { "Mud": { "strata": [ { "blocks": [["minecraft:mud", 2], ["regions_unexplored:peat_mud", 2]],
                                         "depth": [2, 4], "patches": 4 } ] } } }
  ```

Recompilez Massif et le profil est intégré. `MASSIF_MOD_JARS=<the mod's jar>
cargo test -p massif-assets mod_profiles_match_their_mods` le vérifie par rapport
au mod : son nom, chaque bloc un bloc entier avec sa texture et un état que le
mod donne, et les couleurs (il affiche les bonnes). Les préréglages du pinceau dégradé
n'ont besoin de rien par mod : ils peignent les terrains intégrés, dont la
palette d'un mod fait des blocs de ce mod.

**Exporter pour le mod.** Un mod est fait pour une version du jeu :
celui de Conquest Reforged pour Minecraft 1.20.1, comme le dit son jar. Quand la carte utilise
les blocs d'un mod, **Exporter** choisit cette version et le dossier `saves` de l'instance,
et liste chaque mod sous **Mods** avec le nombre de ses blocs que la carte
utilise. Il avertit, en rouge, quand une autre version est choisie (le jeu risque de ne pas
charger les blocs du mod ; **Exporter pour** cette version la rétablit), quand un bloc
vient d'un mod que Massif n'a pas lu, et quand un état ne fait pas partie de ceux
du jeu d'après la liste du mod. Les blocs sont écrits par leurs propres identifiants et états
(`conquest:travertine_brick_small_arch[direction=eastwest,waterlogged=false]`),
alors ouvrez le monde avec les mêmes mods dans le jeu. Avant Minecraft 1.13,
où les blocs sont numérotés, les blocs d'un mod sont écrits comme de la pierre.

**Vérifié avec le jeu.** Une carte peinte avec 150 des blocs de Conquest
Reforged (terrains, mélanges, motifs, plantes, et objets tournés
dans tous les sens) est exportée pour 1.20.1 et relue par un lecteur indépendant :
chaque état de bloc écrit fait partie des 726 881 que le jeu enregistre.
Le jar de 222 Mo de Conquest Reforged est lu avec Minecraft 1.20.1 en une demi-seconde
environ, et ses blocs occupent environ 70 Mo de mémoire.

## Vrais blocs {#real-blocks}

Massif lit les blocs du jeu dans votre propre installation : le jar
client d'une version publiée, trouvé là où le launcher officiel, CurseForge,
Prism ou l'application Modrinth les gardent (sur n'importe quel disque, sous Windows, macOS et
Linux), ou choisi à la main. Rien du jeu n'est
copié dans Massif ni dans le dépôt ; le jar est lu sur place, en une
fraction de seconde, à chaque démarrage de Massif.

![Le panneau Blocs](images/blocks-panel.png)

- Chaque fichier d'états de bloc donne un bloc ; son modèle, suivi à travers ses
  parents, donne les textures de son dessus, de ses côtés et de son dessous ; l'herbe, les feuilles
  et l'eau sont teintées comme dans le jeu (couleurs des plaines).
- Les blocs et les terrains du monde ouvert prennent les vraies couleurs de leurs
  textures, sur la carte et dans la vue 3D.
- Le panneau **Terrain** dessine chaque terrain avec les textures de son bloc principal.
- Le panneau **Blocs** liste tous les blocs du jeu par famille (sol,
  pierre, minerais, bois, plantes, blocs de construction, blocs colorés, Nether,
  End), avec un champ de recherche et la version à lire. Cliquer sur un bloc
  entier en fait un terrain du monde (herbe, podzol et mycélium sur de la
  terre, comme dans le jeu ; les autres blocs sur quelques blocs de profondeur au-dessus de la roche naturelle) et
  le peint. Cliquer sur tout autre bloc (une fleur, de l'herbe, un tapis, du corail…)
  en fait un couvert du sol qui le fait pousser, et peint celui-ci.
- **Mods** dans le panneau **Blocs** ajoute les blocs des mods : voir
  [Blocs des mods](#blocks-from-mods).

## Importer {#importing}

Massif fait entrer ce que vous avez déjà :

- **Un monde WorldPainter** (`.world`) : **Fichier ▸ Importer un monde WorldPainter…**, l'écran d'accueil, ou déposez-le sur la fenêtre. Ses terrains, hauteurs, eau, biomes, calques (couverts, arbres, objets personnalisés, poches, annotations, tunnels et calques flottants), sélections et réglages sont importés ; **Fichier ▸ Rapport d'import…** indique ce qui a été importé, ce qui a été laissé de côté, et propose d'intégrer au sol lui-même les couverts de blocs de calque que posent certaines cartes (celles de Conquest Reforged). Où sont passés chacun des outils de WorldPainter : [Venir de WorldPainter](coming-from-worldpainter.md) ; ses calques : [Les calques de WorldPainter dans Massif](#worldpainters-layers-in-massif).
- **Un monde Minecraft Java** : **Fichier ▸ Importer un monde Minecraft…** : son terrain, son eau, ses biomes et ses plantes, et ce qui s'y dresse, depuis n'importe quelle version que Massif exporte. Voir [Importer un monde Minecraft](import-minecraft.md).
- **Une carte des hauteurs** : une image en niveaux de gris transformée en nouveau monde, ou exportée en retour. Voir [Cartes des hauteurs](#height-maps).
- **Un lieu réel** : le relief d'un lieu de la Terre, en nouveau monde ou dans la carte. Voir [Lieux réels](#real-places).
- **Des masques** : des images peintes sur la carte comme annotations, calque, terrain, biome, eau ou hauteur. Voir [Importer un masque](#import-mask).
- **Des images de référence** : une image au-dessus ou en dessous de la carte pour décalquer, jamais exportée. Voir [Images de référence](#reference-images).
- **Une copie ou une région de cette carte**, modifiée ailleurs : **Fichier ▸ Fusionner une carte Massif…**. Voir [Travailler à plusieurs](#working-together).
- **Des packs** : **Fichier ▸ Importer un pack…** ajoute un `.massifpack` que quelqu'un a partagé. Voir [Packs](#packs).

![Le Rapport d'import d'un monde WorldPainter](images/import-report.png)

## Cartes des hauteurs {#height-maps}

- **Fichier ▸ Nouveau monde depuis une carte des hauteurs…** crée un monde à partir d'une image en niveaux de gris
  — un PNG 16 bits issu de Gaea, de World Machine ou d'un éditeur d'images (JPEG,
  OpenEXR, et les `.r16` / `.r32` bruts carrés sont lus aussi) : la hauteur que représentent le noir
  et le blanc, le nombre de blocs que couvre un pixel, le niveau de la mer ;
  les terrains sont peints selon la hauteur et la pente. L'écran d'accueil le propose
  aussi.
- Les cartes des hauteurs **OpenEXR** (`.exr`) gardent leurs flottants intacts, en 16 ou 32 bits :
  Massif lit leur canal `Y` (ou la luminance de `R`, `G` et `B`),
  affiche les valeurs la plus basse et la plus haute du fichier, et démarre avec le noir et le
  blanc à ces hauteurs mêmes (dans les limites du monde), de sorte que des hauteurs
  en blocs reviennent là où elles étaient ; un EXR de fractions de 0 à 1
  démarre aux hauteurs habituelles.
- **Fichier ▸ Partager une image…** dessine des images de la carte prêtes à publier sur
  Discord ou Reddit, et les montre sous forme de carrousel où choisir (les flèches,
  les miniatures ou ← →) : **Diorama**, toute la carte comme un bloc avec ses
  côtés, sur un fond doux ; **Relief**, une vue rasante du relief le plus
  spectaculaire de la carte, le soleil bas et de côté ; **Carte**, la carte vue du dessus
  dans les couleurs que le jeu donne à ses blocs (dans les couleurs de ses terrains quand
  les blocs du jeu ne sont pas lus),
  avec une échelle et une flèche du nord ; **Carte et relief**, les deux côte à côte. Un
  bandeau en bas donne le nom de la carte, sa taille et la version de
  Minecraft, avec la marque de Massif ; il peut être omis, clair ou sombre. Les
  images sont en 16:9 (1920 × 1080), carrées (1080 × 1080) ou en 4K, dessinées en
  quelques secondes à partir d'une copie de la carte ; **Copier** met celle choisie dans le
  presse-papiers, **Enregistrer en PNG…** l'enregistre.
- **Fichier ▸ Exporter une carte des hauteurs…** enregistre la surface de la carte (avec ses niveaux et
  ce qui a été sculpté) en PNG 16 bits, le noir étant le bas du monde, le blanc
  son sommet, ou, avec le format **OpenEXR** choisi dans la fenêtre, en EXR
  d'un seul canal flottant 32 bits `Y` contenant la hauteur de chaque colonne en blocs,
  pour Gaea, World Machine ou Houdini.
- Dans un graphe, le nœud **Fichier en entrée** fait entrer un fichier comme relief : une
  carte des hauteurs (étirée sur le terrain, le noir et le blanc réglés à n'importe quelle hauteur), un
  `.world` de WorldPainter ou un `.massif` (ajusté au terrain, ou lu à
  sa propre place). Ses sorties Height, Water et Colour fonctionnent comme celles du nœud
  Map, et le fichier est relu quand il change. La flèche à côté de
  **Appliquer à la carte** de la Visionneuse du générateur enregistre ce que produit un graphe en carte des hauteurs PNG 16 bits,
  ou en OpenEXR de ses hauteurs en blocs (**Height map: Save…**), un
  bloc par échantillon, sans l'écrire dans la carte.
- Le nœud **Heightmap** du Générateur de terrain lit aussi l'OpenEXR, sa valeur la plus basse
  comme noir et sa plus haute comme blanc ; à côté du fichier, les deux valeurs
  sont affichées, et un clic dessus en fait **Bas** et **Haut**.

![La page Depuis une carte des hauteurs de l'écran d'accueil, avec un PNG 16 bits choisi](images/from-height-map.png)

## Lieux réels {#real-places}

Un monde, ou une partie de monde, à partir du relief d'un lieu réel de la Terre.

> 📷 **Capture d'écran :** Fichier ▸ Nouveau monde depuis un lieu réel… avec une chaîne de montagnes trouvée par son nom, le contour orange de la carte sur la petite carte, et l'image du sol qu'elle produit en dessous.

- **Fichier ▸ Nouveau monde depuis un lieu réel…** (aussi **Depuis un lieu réel** sur
  l'écran d'accueil) en fait un nouveau monde ; **Édition ▸ Relief d'un lieu réel…**
  l'écrit dans la carte ouverte, dans la sélection (selon son poids, en s'estompant
  le long d'un bord adouci) ou sur toute la carte. L'un comme l'autre écrit les
  hauteurs, met la mer sous le niveau de la mer (et la retire du terrain
  au-dessus) et peint le sol avec la peinture automatique ; dans la carte, c'est
  une étape à annuler.
- **Terrains.** Dans la carte, **Terrains** de la section **Carte** indique
  ce que devient la peinture. **Repeindre** (par défaut) peint le nouveau terrain
  d'après le lieu réel, comme pour un nouveau monde (du sable le long de l'eau seulement, de la roche
  sur les falaises, de la neige au-dessus de la limite des neiges), et retire les biomes, couverts
  du sol et calques d'objets peints là, pour que les fosses de sable et les
  biomes de l'ancienne carte ne se retrouvent pas au hasard sur le nouveau relief. **Garder** n'écrit que
  les hauteurs et l'eau, les terrains et tout ce qui est peint restant en place.
- **Blocs.** La palette de blocs, comme dans la fenêtre **Nouvelle carte** : Vanilla, vos
  propres palettes, et celles des mods dont les blocs sont lus (celle de Conquest
  Reforged, par exemple). Un nouveau monde en est fait. Dans la carte, elle démarre sur
  la palette de la carte ; une autre change la palette de la carte avec le
  relief, ses terrains faits des blocs de cette palette sur toute la carte, dans
  la même étape à annuler.
- **Taille de la carte.** Sur toute la carte (sans sélection), la section **Carte** de la fenêtre
  dit clairement que le terrain de la carte est remplacé, et sa **Taille**
  peut être gardée ou changée : **Le changer** prend une nouvelle largeur et profondeur en
  blocs, arrondies à des tuiles entières de 128 une fois tapées, jusqu'à 32 768 de côté (la
  chaîne entre elles les garde égales tant qu'on ne clique pas dessus, comme pour toute
  taille de carte : **Nouvelle carte**, un nouveau monde d'un lieu réel). La
  carte est rognée ou agrandie autour de son milieu, et les hauteurs du lieu la remplissent
  entièrement, nouveau sol compris. Les autres niveaux et le sol sculpté
  (et, avec **Garder**, les biomes, couverts et objets peints) restent là où
  la nouvelle taille couvre la carte, et disparaissent en dehors. Une note donne la taille, où elle commence et
  à peu près combien de mémoire elle prend, et avertit d'une carte qui sera lente
  (plus de 16 384 blocs de côté) ou qui pourrait ne pas tenir dans la
  mémoire de l'ordinateur. Taille et relief forment une seule étape : annuler remet la carte telle qu'elle était,
  taille comprise. (Dans le Générateur de terrain, **Terrain size** du graphe
  dans **Propriétés du nœud** règle quelle part du monde le terrain couvre.)
- **Source.** **Terrain Tiles** sont les hauteurs de toute la Terre, espacées d'environ
  30 m (plus finement là où de meilleures données existent), fonds océaniques compris,
  téléchargées au besoin. **Un fichier** en lit un que vous avez téléchargé : un GeoTIFF
  (16 ou 32 bits, la taille de ses pixels lue dans ses tags), un PNG 16 bits ou
  un `.r16` / `.r32` brut, pour lequel vous indiquez combien de mètres couvre un pixel
  et les hauteurs que représentent le noir et le blanc. Un fichier est centré sur la carte.
- **Lieu.** Tapez le nom d'un lieu et appuyez sur Enter pour le chercher (avec
  Nominatim d'OpenStreetMap ; seulement quand vous cherchez), ou tapez sa latitude
  et sa longitude (`45.83, 6.86`, `33.9S 18.4E`), ou ses limites nord, sud,
  ouest et est. La petite carte à côté montre le relief de la Terre,
  la zone que couvre la carte entourée en orange : faites-la glisser pour la déplacer, utilisez la molette pour
  zoomer.
- **Échelle.** **Blocs par mètre** est l'échelle horizontale : 1 fait d'un bloc
  un mètre, 0.1 dix mètres. Un nouveau monde a la **Largeur** et la **Profondeur**
  que vous lui donnez, jusqu'à 32 768 blocs de côté, la zone suivant (arrondie
  à des tuiles entières de 128 blocs, chacune lue dans les données) ; dans une carte, la
  zone est celle de la carte (ou de la sélection) et l'échelle règle quelle part de
  la Terre elle couvre. Un monde de 16 384 blocs de côté prend environ une demi-minute
  et 650 Mo de mémoire à créer, un de 32 768 environ deux minutes
  et 600 Mo ; au-delà de quelque 30 km, les données sont lues un peu plus grossièrement (au plus
  1 024 tuiles), leurs pixels étant alors plus grands qu'un bloc.
- **Données nettoyées.** Les hauteurs qu'aucun lieu de la Terre n'a (les trous des données)
  et les pics et creux isolés larges d'un pixel sont écartés, comblés à partir des
  hauteurs alentour, qu'ils rejoignent sans marche ; une crête ou une ravine aussi
  étroite reste. Une tuile que le serveur n'envoie pas est redemandée, puis
  construite à partir de la tuile d'un zoom plus grossier qui la couvre, courbée sur ses bords pour rejoindre
  ses voisines ; la barre d'état et le journal indiquent combien de tuiles n'ont pas pu
  être obtenues.
- **Côtes.** Les données près de la mer viennent de sources de toutes
  résolutions, et oscillent de part et d'autre de 0 m le long d'une côte : le trait de côte
  suit une ligne lisse à travers elles, et non les carrés des données, si bien que les côtes basses
  et les lagunes n'ont pas de bassins carrés. Là où la partie fine des données se trouve en
  rectangles sur un remplissage grossier (comme le long des côtes de la Suède), le remplissage
  voisin prend leur côte, et les raccords le long des rectangles sont
  lissés. Le fond marin s'approfondit depuis le rivage aussi loin que le dit
  la bathymétrie, lissé sur ses propres cellules pour qu'aucun rectangle de ses
  sources n'apparaisse (une trentaine de mètres de profondeur au plus là où rien ne l'indique, loin de là où
  quelque chose l'indique). Un lac que les données donnent plat au-dessus du niveau de la mer est
  de l'eau à son propre niveau, son fond s'approfondissant depuis ses rives.
- **Peinture et biomes.** Le sol est peint d'après le lieu réel : du sable
  le long de l'eau seulement (une plage d'environ 30 m, pas plus de 12 blocs),
  de la roche sur les pentes raides, de la neige au-dessus de la limite des neiges de la latitude (environ
  3 000 m dans les Alpes, 5 000 m sous les tropiques), et non selon les hauteurs de
  blocs que l'échelle et l'exagération déplacent. Les biomes suivent : la
  mer est un océan (océan profond là où elle est profonde), chaud sous les tropiques et froid vers
  les pôles ; les lacs et les rivières sont des rivières ; le sable le long de l'eau une plage.
- **Hauteurs.** À une **Exagération** de 1, le relief garde la même échelle
  en hauteur qu'en largeur. **Niveau de la mer** est celui de la carte, et **Hauteur réelle à cet endroit**
  la hauteur réelle qui s'y trouve (0, celle de la mer ; pour un lieu à l'intérieur des terres, le
  fond de sa vallée, le terrain en dessous étant alors inondé). Le sol reste entre
  **Le plus bas** et **Le plus haut** (de −64 à 320 pour Minecraft, ceux d'un monde plus haut, ou
  ceux de la carte elle-même) ; **Ramener dans la plage** ramène ce qui la dépasserait
  à l'intérieur, au-dessus et en dessous de la mer séparément, de sorte que le sommet se tient en haut
  et la mer là où elle est, plutôt que de le couper.
- **Lisser la côte.** Les données d'altitude arrivent en carrés (espacés d'environ 30 m,
  plus finement par endroits), et lues telles quelles, leurs côtes seraient des marches d'autant
  de blocs. Les hauteurs sont lues entre les échantillons avec une courbe
  lisse, et près du niveau de la mer le trait de côte est arrondi sur jusqu'à
  30 m : **Lisser la côte** règle dans quelle mesure, de 0 % (les données telles quelles,
  marches comprises) à 100 % ; la valeur par défaut, 50 %, supprime les marches et
  garde les criques étroites. Les rives des lacs et le sable le long de
  l'eau suivent la même courbe.
- **Aperçu.** L'image sous la petite carte montre le sol produit,
  et la ligne sous les hauteurs les hauteurs réelles lues et les
  hauteurs en blocs qu'elles deviennent.
- **Téléchargements.** Les tuiles viennent des données ouvertes d'Amazon, quelques-unes à la fois, en
  arrière-plan avec leur progression et un bouton **Annuler**, et sont conservées sur le disque
  (`~/Library/Caches/Massif`, `%LOCALAPPDATA%\Massif\cache`,
  `~/.cache/massif` ; jusqu'à 2 Go, les plus anciennes supprimées en premier) : un lieu vu
  une fois fonctionne hors ligne. Massif n'envoie rien à votre sujet, seulement son nom et sa
  version. Hors ligne, un lieu jamais vu ne peut pas être obtenu, et Massif le dit
  plutôt que d'écrire un trou.
- **Crédits.** Elevation: Terrain Tiles by Mapzen (Tilezen), on AWS Open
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
  courtesy of the U.S. Geological Survey. Place search: Nominatim, ©
  OpenStreetMap contributors (ODbL). Quand vous partagez une carte faite à partir de ces données,
  créditez-les aussi.

## Importer un masque {#import-mask}

**Édition ▸ Importer un masque…** peint une image sur la carte, comme le fait Import mask
de WorldPainter : un plan dessiné dans un éditeur d'images, un masque de forêt issu
d'un autre outil, une carte des biomes, une carte des hauteurs d'une partie de la carte. Massif lit
le PNG (8 ou 16 bits, en gris, en couleur ou en palette, avec ou sans alpha), le TIFF
(entiers ou flottants 8, 16 ou 32 bits, en bandes ou en tuiles), le BMP (de 1 à 32
bits), le JPEG et l'OpenEXR (en gris, ses flottants tels quels ; le noir et le blanc
d'une hauteur démarrent alors à ses valeurs la plus basse et la plus haute). L'image est lue
une fois en arrière-plan, pour la plage de ses valeurs et un aperçu,
puis la fenêtre s'ouvre.

![Édition ▸ Importer un masque… avec deux images : ce que peint la première, ses niveaux et son seuil](images/import-mask.png)

**Ce qu'il peint** :

- **Annotations** : une image en couleur donne à chaque pixel la plus proche des 15
  couleurs des annotations (**La plus proche des 15**), ou **Une couleur**
  partout où l'image est allumée ; une image en gris peint la couleur choisie.
- **Couche** : n'importe quel couvert du sol, calque d'arbres (comme arbres ou sous les arbres),
  calque de poches, ou une taille d'arbres.
- **Terrain**, **Biome** : celui choisi.
- **Eau** : de l'eau jusqu'à la surface réglée (le niveau de la mer pour commencer).
- **Hauteur** : le sol, comme carte des hauteurs : le noir donne la **Hauteur du
  noir** (le décalage), le blanc la **Hauteur du blanc**, les gris celles
  d'entre les deux (l'échelle est la différence). Il travaille sur la carte telle qu'elle est,
  là où un nouveau monde depuis une carte des hauteurs en crée un nouveau.

**Où elle se pose** : **À l'origine du monde** met son coin supérieur gauche en
x 0, z 0, un bloc par pixel ; **Ajustée à la carte** la rend aussi grande que la carte
le permet, en son milieu (une image de la taille de la carte s'y pose, bloc pour
bloc). **Échelle** et **Décalage** la déplacent à partir de là : l'échelle autour du
milieu de l'image, d'un huitième de l'échelle qui ajuste à la carte jusqu'à quatre fois
celle-ci (100 % correspond à un bloc par pixel), les décalages d'un bloc par pas, depuis là où
l'image touche tout juste le bord ouest ou nord de la carte jusqu'à là où elle touche son
bord est ou sud ; toute valeur tapée est conservée exactement. En dessous, la carte
en petit, l'image par-dessus là où elle se pose, colorée comme elle peindra : faites glisser
l'image à cet endroit pour la déplacer, ou utilisez les flèches, un bloc par appui (avec
Shift, 16).
Plus grande qu'un bloc par pixel, les gris entre les pixels sont fondus ; plus petite,
chaque bloc prend la moyenne de ses pixels (couleurs : celle du milieu).

**Lecture des valeurs** : **Allumé dès un seuil** peint là où le gris
est au niveau du seuil ou au-dessus ; **Force, dispersée** peint cette part des
colonnes (un gris de 30 % environ 30 % d'entre elles), comme le fait un aérosol, les mêmes
colonnes à chaque fois. La **Plage** va du noir au blanc, ou de la
valeur la plus basse de l'image à sa plus haute (les images en virgule flottante démarrent ainsi).
**Inverser** la retourne ; **Le noir laisse la carte telle quelle** ignore les pixels
noirs (et les quasi-noirs d'un JPEG), pour que seul ce qui est dessiné compte.
Les pixels transparents laissent toujours la carte telle quelle.

**Avec ce qui est là** : **Remplacer** laisse l'image seule décider de l'endroit où il
se trouve, effaçant le calque là où elle est éteinte (un terrain reste, une colonne
en a toujours un) ; **Ajouter** et **Max** peignent là où elle est allumée et gardent ce qui était
peint (pour un calque, qui est dans une colonne ou non, les deux reviennent au même) ;
**Min** ne garde le calque que là où il était peint et où l'image est allumée. Pour
la hauteur, ils ajoutent au sol, l'élèvent jusqu'à l'image ou l'abaissent jusqu'à
l'image. Seules les tuiles que possède la carte sont peintes, dans la sélection
s'il y en a une ; un calque **verrouillé** garde ses colonnes.

**Plusieurs images** entrent d'un coup : choisissez-les ensemble, ou **Ajouter des images…** dans
la fenêtre. Chacune a son onglet, avec ce qu'elle peint et comment ; elles se posent toutes au
même endroit, et **Importer** les fait toutes entrer en une étape à annuler, les
cartes des hauteurs d'abord pour que les masques qui les suivent lisent le nouveau sol. Le ✕
à côté des onglets en retire une.

**Fondre les bords des hauteurs sur** (affiché dès qu'une image peint la hauteur)
fond une carte des hauteurs d'une partie de la carte dans le terrain alentour : sur ce
nombre de blocs vers l'intérieur depuis les bords de l'image, le sol passe en douceur de sa propre
hauteur à celle de l'image, pour qu'il n'y ait pas de falaise au raccord (16 blocs pour
commencer ; 0 pour aucun).

**Importer** s'exécute en arrière-plan, avec sa progression et un bouton **Annuler**, et
s'annule en une étape. L'image est lue en flux : une bande de 128 rangées de la
carte à la fois, les rangées suivantes décodées pendant ce temps, jamais l'image entière en
mémoire (sauf le JPEG et le BMP compressé, décodés entièrement en 8 bits). Sur un
M4, un PNG en niveaux de gris de 16 384 × 16 384 sur une carte de même taille est lu en
1,7 s et peint en 2,2 à 2,6 s, l'ensemble du processus restant sous 0,5 Go.

**Garder l'image comme image de référence** (activé au départ) laisse l'image
sur la carte 2D comme [image de référence](#reference-images), exactement là où elle
se pose (son milieu, son échelle), à l'opacité réglée, pour que vous voyiez la
source sous ce qu'elle a peint. Elle est conservée avec la carte et jamais exportée ;
le bouton **Images de référence** de la carte l'affiche, l'estompe, la déplace ou la retire comme
n'importe quelle autre. Avec plusieurs images, celle affichée au moment où l'on appuie sur **Importer**
reste.

### La fenêtre du masque {#the-mask-window}

Là où la fenêtre a la place (1100 × 640 points ou plus), **Importer un masque** s'ouvre comme
la **fenêtre du masque** : la carte en grand à gauche, les réglages à droite,
**Importer** et **Annuler** en dessous. **Réduire** revient à la fenêtre de dialogue,
et **Fenêtre du masque** dans la fenêtre de dialogue y ramène.

Sur la carte, ce qu'elle montre :

- **Sur la carte** : l'image dans la couleur qu'elle peint, par-dessus la carte.
- **Masque** : l'image seule, en gris telle que ses valeurs sont lues (niveaux,
  tons moyens, flou et seuil appliqués), la carte assombrie en dessous.
- **Avant** : ce que la carte contient maintenant de ce que l'image peint : ses terrains,
  ses biomes, le calque, son eau ou ses hauteurs.
- **Après** : la même chose, telle que l'import la laisse.
- **Avant | Après** : avant à gauche d'une ligne, après à sa droite ;
  faites glisser la ligne.
- **Changements** : après, les colonnes qui changent éclairées, le reste assombri.

**Incrustation** règle avec quelle force l'image, ou ce qu'elle peint, se superpose à la
carte, de 0 % (la carte seule) à 100 %. Le bouton gauche fait glisser l'image, la
molette (ou un pincement) zoome autour du pointeur, le bouton droit ou celui du milieu déplace la vue,
**Ajuster** remontre la carte et l'image en entier ; les flèches déplacent
l'image d'un bloc, de 16 avec Shift. Sous le canevas, la fenêtre indique à peu près combien
de colonnes l'import modifie, et quelle part de la carte.

**Ce que peint chaque valeur** est la légende : à partir de quel gris la cible est
peinte et ce qui se passe en dessous (effacé ou laissé tel quel, comme le dit **Avec
ce qui est là**), la densité à laquelle pousse un calque dispersé, les hauteurs que représentent le noir
et le blanc, ou, pour une image en couleur, chaque couleur d'annotation qu'elle
contient et en quelle quantité.

**Niveaux** montre l'histogramme de l'image, ses gris du noir au blanc, avec
la courbe par laquelle passent ses valeurs : **Point noir** et **Point blanc** (qu'on peut aussi
faire glisser sur l'histogramme) étirent les gris compris entre eux sur toute la
plage, **Tons moyens** les éclaircit (au-dessus de 1) ou les assombrit, et **Flou**
adoucit l'image sur ce nombre de blocs avant qu'un seuil ne la découpe, pour des
bords doux, ou lisse une carte des hauteurs. **Réinitialiser les niveaux** les rétablit.
Ils s'appliquent à l'import lui-même, tel que les vues le montrent.

Les vues sont calculées à partir de la carte lue une fois avec l'image (une colonne
tous les quelques blocs, 512 de large au plus) et de l'aperçu de l'image, quelle que soit
leur taille : déplacer, mettre à l'échelle ou changer un réglage les redessine aussitôt.
L'import lui-même lit chaque pixel et peint chaque colonne.

### Une région, aller et retour {#a-region-out-and-back}

**Fichier ▸ Exporter une région…** écrit une partie de la carte en images
d'un pixel par bloc, pour la travailler dans un autre outil (World Machine,
Gaea, un éditeur d'images) puis la rapporter : la **sélection** (son
rectangle englobant), **toute la carte**, ou **ces blocs** (un coin
supérieur gauche et une taille). Dans un dossier à part, nommé d'après la
carte et le coin de la région, vont `height.png` (16 bits : noir pour le
fond du monde, blanc pour son sommet), une image pour chaque terrain et
chaque calque qui s'y trouve (`terrain Grass.png`, `cover Tall grass.png`,
`trees Big oaks.png`, `under the trees …`, `pockets …`, `tree size
medium.png` : blanc là où il est, noir ailleurs), et, sur demande, une pour
chaque biome, l'eau et les annotations (dans leurs couleurs, s'il y en a).
À côté, `region.txt` indique où se trouve la région et à quelles hauteurs
correspondent le noir et le blanc :

```text
x = -512
z = -512
width = 1024
depth = 1024
black = -64
white = 320
```

**Édition ▸ Importer un masque…**, à qui l'on donne ces images (toutes à la
fois, ou celles qui reviennent de l'autre outil), lit le `region.txt` posé
à côté et les remet à leur place (**Où le dit region.txt** ; une image
agrandie ou réduite entre-temps est mise à l'échelle de la région), chacune
peignant ce que dit son nom, les hauteurs entre le noir et le blanc du
fichier. Seul un nom que l'autre outil a conservé est compris ; toute autre
image reçoit une cible à choisir, comme d'habitude. Les rangées sont écrites
au fil de la lecture, une rangée de tuiles à la fois : une région de
16 384 × 16 384 blocs, sa carte des hauteurs et un terrain, s'écrit en
2 s environ sur un M4.

Avec **L'examiner à son retour** activé (ce qu'il est, sauf si vous le
désactivez), Exporter une région garde aussi une version de la carte et
écrit `zone.json` à côté des images. Au retour, les images sont alors
peintes sur cette version, et ce qu'elles changent s'affiche sur la carte
pour être accepté ou refusé, comme une contribution : voir
[Une zone via un autre outil](versioning.md#a-zone-through-another-tool).

**Carte Massif** (plutôt qu'Images) écrit plutôt la région dans un `.massif` à part, avec
une bordure de tuiles entières autour, pour que quelqu'un la travaille dans
Massif ; Fichier ▸ Fusionner une carte Massif… rapporte son travail : voir
[Une région de la carte pour quelqu'un d'autre](versioning.md#a-region-of-the-map-for-someone-else).

### Une partie de la carte en schematic {#a-part-of-the-map-as-a-schematic}

**Fichier ▸ Exporter la sélection en schematic…** (ou **Exporter en
schematic…** sous la sélection, dans les réglages d'un outil de sélection)
écrit les colonnes sélectionnées en schematic, pour coller une montagne, un
village ou une forêt avec WorldEdit, ou pour s'en servir de modèle de
construction avec Litematica. Il contient les blocs que l'export vers
Minecraft y écrit, construits de la même façon : le sol et ses strates,
l'eau telle que l'export la stabilise, les grottes, les plantes des
couverts, les arbres et autres objets, les structures avec leurs coffres et
leurs panneaux.

- **Format** : **WorldEdit .schem** (schematic Sponge version 3 :
  WorldEdit 7.3 et suivants, FAWE, Axiom), **WorldEdit 7.2 .schem**
  (version 2, biomes par colonne) ou **Litematica** (`.litematic`, sans
  biomes).
- **Jusqu'à** : un nombre de blocs **sous le sol le plus bas** de la
  sélection (8 pour commencer), ou **le fond du monde**. La boîte monte
  jusqu'au bloc le plus haut de la sélection.
- **Arbres et objets**, **Structures**, **Biomes** : laissés de côté
  lorsqu'ils sont désactivés.
- **Garder l'air** : au collage, l'air efface ce qui se trouve là (le
  `//paste -a` de WorldEdit le laisse de côté). Désactivé, les blocs vides
  sont des blocs de vide structurel, que Litematica et Massif laissent tels
  quels ; WorldEdit les pose comme des blocs, gardez donc l'air pour lui.
- **Origine** : le milieu du pied de la boîte, ou son coin : l'endroit d'où
  part la boîte, à partir du bloc sur lequel se tient le joueur qui la colle.

Les blocs sont construits en arrière-plan dès l'ouverture de la boîte de
dialogue, puis de nouveau quand un réglage dont ils dépendent change
(**Arrêter** l'interrompt), et le fichier est fait à partir d'eux : avant
que quoi que ce soit ne soit enregistré, la boîte de dialogue montre la
taille et les hauteurs de la boîte, le nombre de blocs qu'elle contient, la
taille du fichier, les **matériaux** (chaque bloc par son nom, les plus
nombreux d'abord, avec son icône) et les **arbres et objets** de chaque
calque d'objets. **Copier en texte** copie la taille et les matériaux, une
ligne chacun. Une boîte peut contenir 64 millions de blocs ; au-delà de
16 millions elle est signalée comme grande, car WorldEdit et Litematica la
collent lentement et l'import d'objets de Massif lui-même la refuse. Une
sélection de 256 × 256 colonnes de collines boisées est construite et
écrite en 1 s environ.

Dans la liste d'objets d'un calque d'objets, **Export as .schem…** écrit
les objets choisis en schematics Sponge, leur ancre pour origine : un par
fichier, ou plusieurs dans un dossier, un fichier chacun. **Faire pousser
des arbres…** écrit ses arbres de la même façon.

## Nouveaux mondes et export {#new-worlds-and-export}

Une carte se crée sur l'écran d'accueil et s'écrit en monde Minecraft par l'export. Cette page présente les réglages d'une nouvelle carte, chaque option de la boîte de dialogue d'export, les versions du jeu qu'elle écrit et les règles du monde.

### Une nouvelle carte {#a-new-map}

Une nouvelle carte (l'écran d'accueil) prend un nom, une taille (largeur ×
profondeur, en multiples de 128 blocs, jusqu'à 65 536 : tapez n'importe
quel nombre, et dès que vous appuyez sur Entrée ou quittez le champ il
devient le multiple le plus proche, une note en dessous le signalant —
5000 devient 4 992), sa **hauteur** — celle de Minecraft (−64 à 320) ou
plus grande, jusqu'à 512, 1024 ou 2032 (le maximum que Minecraft permet),
et jusqu'à −2032 en profondeur —, son relief — une topographie (plat,
plaines, collines, montagnes, îles) avec sa hauteur de relief (jusqu'à
quinze fois celle du modelé dans un monde haut ; les sommets se resserrent
vers le haut du monde au lieu d'être tranchés à plat), sa taille des
formes et son niveau du sol, ou un modèle du générateur de terrain (chaîne
alpine, continents, archipel…), dont la carte s'ouvre alors côté Terrain
avec ses nœuds —, le niveau de l'eau, de la lave au lieu de l'eau (opaque
et lumineuse, ses rives en basalte et en roche noire calcinés, jamais en
sable), des plages (du sable le long de l'eau, jusqu'à six blocs de
celle-ci : les terres basses plus à l'intérieur restent en herbe), des
terrains automatiques (herbe, sable, roche et neige selon la hauteur et la
pente) ou un seul, et une graine ; un aperçu de toute la carte se met à
jour à mesure que vous les changez. Une carte faite à partir d'une carte
des hauteurs prend aussi une hauteur.

### La boîte de dialogue d'export {#the-export-dialog}

**Fichier ▸ Exporter vers Minecraft…** (⌘E) ouvre la boîte de dialogue d'export. Ses trois onglets, le long de son côté droit, règlent le même export ; passez de l'un à l'autre avant de choisir **Exporter**.

#### Général {#general}

- **Où l'enregistrer** : le **Dossier saves** (vos sauvegardes Minecraft, trouvé tout seul ; **Choisir le dossier** pour un autre) et le **Nom** du monde dans Minecraft.
- **Minecraft** : la version pour laquelle écrire, de la 1.7.10 à la 26.3 et toute version plus récente installée (les versions installées sont signalées). Une ligne indique ce que contiennent les chunks de cette version (Y −64 à 320 pour les chunks actuels, 0 à 255 avant la 1.18). Avec des mods sur la carte, une note signale quand la version ne leur convient pas, avec un bouton pour exporter vers la leur.
- **Jeu** : **Autoriser les commandes**, **Structures au-delà de la carte** (Minecraft génère villages, forteresses et autres dans les terres qu'il crée autour de la carte), et **Seulement la sélection** quand il y en a une (seules les tuiles de 128 × 128 blocs qu'elle atteint sont écrites).
- **Bordure du monde** : son **Centre** et sa **Taille**, et **Ajuster à la carte** pour la centrer sur la carte, juste assez grande.
- **Packs de données** : des zips ou des dossiers copiés dans le monde et activés (**Ajouter des packs de données**, **Ajouter un dossier de pack de données**, **Retirer**).

[![Onglet Général montrant le dossier saves, le nom du monde, la version de Minecraft, la bordure du monde et les packs de données.](assets/workspaces/export-general.webp)](assets/workspaces/export-general.webp)

#### Monde {#world}

- **Autour de la carte** : ce qu'un joueur trouve au-delà des bords : **Terrain vanilla tiré de la graine du monde**, ou **Rien : la carte flotte dans le vide**.
- **Minerais** : **Poser des minerais** dans la roche comme Minecraft les pose (Minecraft n'en ajoute aucun aux chunks finis de la carte) ; où, combien et de quelle taille se règle dans **Édition ▸ Minerais…** (voir [Minerais](#ores)).
- **Point d'apparition** : là où les joueurs apparaissent la première fois, pour cet export.

[![Onglet Monde avec le terrain tiré de la graine choisi, la pose de minerais activée et les coordonnées du point d'apparition.](assets/workspaces/export-world.webp)](assets/workspaces/export-world.webp)

#### Règles {#rules}

**Mode de jeu** (Survie, Créatif, Aventure, Spectateur), **Difficulté** (Paisible, Facile, Normal, Difficile), **Hardcore**, et les **Règles du monde** : un préréglage ou chaque règle (voir [Règles du monde](#world-rules)).

[![Onglet Règles montrant le mode Créatif, la difficulté Normal et le préréglage de règles du monde Vanilla.](assets/workspaces/export-rules.webp)](assets/workspaces/export-rules.webp)

#### Export de test {#test-export}

**Export d'essai…** écrit une partie de la carte dans un monde à part à côté de l'export (« *nom* test »), pour l'essayer rapidement en jeu : **La sélection**, **Autour de la vue** (384 × 384 blocs autour du milieu de la vue de la carte), **Ces blocs** (un coin, une largeur et une profondeur saisis), ou **Régions** : **Choisir sur la carte…** affiche la grille et les noms des fichiers de région par-dessus la carte ; un clic prend une région de 512 × 512 blocs, un glisser en prend ou en laisse plusieurs, et **Terminé** fait revenir. **Arrondir aux régions** arrondit les autres choix aux fichiers de région entiers. La boîte de dialogue liste les fichiers de région qu'elle va écrire (`r.0.-1.mca`…), et **Exporter le test** les écrit.

![L'Export de test de la boîte de dialogue d'export, Régions choisi et les fichiers de région listés](images/export-test-regions.png)

### Versions du jeu {#versions-of-the-game}

**Fichier ▸ Exporter** écrit le monde dans un dossier saves de Minecraft
pour la version du jeu que vous choisissez — la plus récente installée sur
l'ordinateur pour commencer — avec ses commandes, ses structures au-delà de
la carte, sa bordure du monde, son point d'apparition, ce qui entoure la
carte (terrain vanilla ou vide), ses packs de données (copiés et activés),
et, dans son onglet **Règles**, son mode de jeu, sa difficulté, le mode
hardcore et les règles du monde (voir [Règles du monde](#world-rules)).
Les versions antérieures à la 1.18 contiennent 256 blocs de hauteur : la
carte est coupée sous 0 et au-dessus de 255, et la boîte de dialogue le
signale. L'eau est écrite de sorte que le jeu la laisse telle quelle (voir
[L'eau dans le jeu](#water-in-the-game)). **Export d'essai…** demande
quelle partie de la carte essayer : la sélection (tracez d'abord un
rectangle, une ellipse ou un lasso avec les outils de sélection), les
384 × 384 blocs autour du milieu de la vue de la carte, ou des blocs
saisis ; les tuiles de 128 blocs qu'elle atteint sont écrites dans un
monde à part à côté de l'export (« … test »), pour vérifier rapidement le
résultat en jeu. **Régions** teste des fichiers de région entiers, comme le
fait l'export de test de WorldPainter : **Choisir sur la carte…** laisse la
place à la carte, avec la grille et les noms des fichiers de région
par-dessus ; un clic prend une région de 512 × 512 blocs (un autre la
laisse), un glisser continue de les prendre ou de les laisser, et
**Terminé** au pied de la fenêtre ramène à la boîte de dialogue (Esc
annule). Pour les autres choix, **Arrondir aux régions** les étend aux
fichiers de région entiers qu'ils atteignent, comme les veut la fusion de
cartes région par région. Dans tous les cas, la boîte de dialogue liste
les fichiers de région qu'elle va écrire (`r.0.-1.mca`…), et le monde de
test contient ces fichiers et aucun autre.

Les versions proposées vont de la 1.7.10 à la 26.3, plus toute version plus
récente installée sur l'ordinateur. À partir de la 1.18.2 (1.19, 1.20,
1.21 jusqu'à la 1.21.11, 26.1, 26.2, 26.3), les chunks sont écrits comme
cette version les écrit elle-même, avec sa propre version de données : le
jeu les ouvre tels quels, sans les convertir d'abord, si bien que le
premier chargement est plus rapide et que rien ne se perd dans une
conversion. Un bloc ou un biome que la version n'a pas encore devient le
plus proche qu'elle possède — une bûche de cerisier ou de chêne pâle, une
bûche de bouleau ou de chêne noir ; un bosquet de cerisiers, une prairie ;
un jardin pâle, une forêt noire ; un bloc sans équivalent est retiré des
arbres et des plantes, et devient de la pierre dans le sol — et un bloc
renommé depuis prend le nom de la version (l'herbe courte est de l'herbe
avant la 1.20.3, une chaîne en fer une chaîne avant la 1.21.9). Les blocs
des mods sont écrits tels quels.

Les réglages du monde sont eux aussi ceux de cette version : `level.dat`
prend la forme que la version lui donne (le point d'apparition et la
bordure comme la 1.21.9 les écrit, la bordure dans un fichier à part à
partir de la 1.21.11), et pour la 26.1 et les suivantes le monde est
organisé comme la 26.1 l'organise — les régions sous
`dimensions/minecraft/overworld/`, la génération du monde, la météo,
l'heure et la bordure dans des fichiers à part. Le jeu ouvre le monde tel
quel, sans question « faire une sauvegarde » et sans rien convertir.

### Règles du monde {#world-rules}

L'onglet **Règles** de la boîte de dialogue d'export règle ce qui se passe
tout seul dans le monde, écrit dedans pour qu'il s'ouvre comme réglé : plus
de `/gamerule` à taper après chaque export.

![Les Règles de la boîte de dialogue d'export, Créatif / Figé choisi, les règles grisées là où la version ne les a pas](images/export-rules.png)

- **Jeu** : le mode de jeu, la difficulté, le mode hardcore.
- **Préréglage** : **Créatif / Figé** (rien n'apparaît, ne se propage, ne
  pousse ni ne se dégrade : ni créatures, ni patrouilles, ni marchand
  ambulant, ni phantoms, ticks aléatoires à 0, feu qui ne se propage pas,
  créatures qui ne cassent aucun bloc, ni météo ni jours qui passent, midi
  pour toujours — pour parcourir une carte telle qu'elle a été construite),
  **Survie sûre** (le feu ne se propage pas et les créatures ne cassent
  aucun bloc, le reste comme le jeu le prévoit) et **Vanilla** (les règles
  du jeu lui-même). Sous **Les vôtres**, les préréglages que vous avez
  enregistrés : changez une règle et **Enregistrer comme préréglage…**
  garde les règles sous un nom de votre choix. **Réglages ▸ Exporter** les
  liste, pour les renommer ou les retirer.
- **Créatures** : apparition des créatures, patrouilles de pillards,
  marchand ambulant, phantoms, créatures qui modifient les blocs (creepers,
  endermen…).
- **Blocs et joueurs** : propagation du feu, **Ticks aléatoires** (les
  blocs mis à jour au hasard dans chaque section de chunk à chaque tick de
  jeu, 3 dans le jeu : les cultures et l'herbe poussent, les feuilles se
  dégradent, la glace fond ; 0 arrête tout cela), conservation de
  l'inventaire.
- **Heure et météo** : le jour et la nuit passent, l'heure à laquelle le
  monde commence (ou reste : matin, midi, coucher du soleil, nuit), la
  météo change, et la météo de départ (ou permanente : temps clair, pluie,
  orage).

Les règles sont écrites comme chaque version les conserve : en `GameRules`
dans `level.dat` jusqu'à la 1.21.10 (`doMobSpawning`, `randomTickSpeed`…),
sous les nouveaux noms à partir de la 1.21.11 (`minecraft:spawn_mobs`,
`minecraft:random_tick_speed`, la propagation du feu en
`minecraft:fire_spread_radius_around_player`…), et dans
`data/minecraft/game_rules.dat` à partir de la 26.1. Une règle qu'une
version n'a pas (les patrouilles et le marchand ambulant avant la 1.15.2,
les phantoms avant la 1.15, le cycle météo avant la 1.11) est grisée, et
laissée hors de son monde ; seules les règles qui diffèrent de celles du
jeu sont écrites. La carte garde les règles, le mode de jeu et la
difficulté de son dernier export, et la boîte de dialogue les propose de
nouveau.

## Minerais {#ores}

L'export écrit les chunks de la carte finis, si bien que Minecraft n'y
ajoute aucun minerai : l'export pose les siens, dans la roche, comme le jeu
les pose depuis la 1.18. **Édition ▸ Minerais…** les règle — pour chaque
minerai, des bandes de hauteurs où ses filons commencent : peu aux
extrémités d'une bande, le plus sur son pic (un trapèze : un triangle
quand le pic est une seule hauteur, une répartition égale quand il couvre
toute la bande), tant de filons par chunk, tant de blocs par filon.

![Édition ▸ Minerais… : la coupe à travers la carte avec les bougies de chaque bande, et le graphique](images/ores-dialog.png)

- **En haut**, chaque minerai avec ce que la carte devrait en contenir (un
  clic le choisit ; un entonnoir signale un minerai limité à certains
  biomes), et la carte en petit : cliquez ou faites glisser dessus pour
  choisir la rangée par laquelle la carte est coupée. Le **+** au bout
  rajoute un minerai retiré, ou un minerai de n'importe quel bloc (voir
  plus bas).
- **La coupe** : la carte le long de cette rangée, sa roche, son eau et
  son ciel, avec les minerais exactement là où l'export les posera, et
  par-dessus une **bougie** pour chaque bande — la mèche de la hauteur la
  plus basse à la plus haute, le corps sur le pic, sa largeur la taille
  d'un filon. Faites glisser les bouts de la mèche ou les bords du corps
  pour déplacer ces hauteurs, le corps pour déplacer toute la bande, son
  côté pour agrandir ou réduire les filons ; la molette sur un corps règle
  les filons par chunk. Faire glisser ailleurs parcourt la coupe.
- **Le graphique** : le minerai attendu à chaque hauteur de la carte,
  minerai par minerai, en **Blocs**, sur une échelle **Log**, ou en
  **Part** du sol solide à cette hauteur (la roche de la carte lue à raison
  d'une colonne sur seize) ; sous le pointeur, la quantité de chaque
  minerai à cette hauteur.
- **En bas**, les détails du minerai choisi, sa couleur sur leur côté :
  les biomes auxquels il se limite (voir plus bas), ses bandes en chiffres
  (de, le plus de … à, jusqu'à, filons par chunk, blocs par filon),
  **Ajouter une bande**, **Posé** pour laisser ce minerai de côté, et
  **Retirer**. La bande choisie est entourée de la couleur d'accent, comme
  sa bougie dans la coupe ; la bande dont la bougie est sous le pointeur
  s'éclaire, et pointer la rangée d'une bande éclaire sa bougie.

**Supprimer** (Backspace sur un clavier Mac) retire le minerai choisi,
comme le fait **Retirer**, et le suivant est choisi ; **⌘Z** (Ctrl+Z)
remet ce qui a été retiré — un minerai ou une bande — là où il était,
quoi qu'on ait changé depuis. Pendant la saisie d'un nombre, les touches
modifient le nombre. Le **+** rajoute un minerai tel qu'il était quand il
a été retiré, ou tel que le préréglage pour les hauteurs de la carte le
prévoit.

**Minerais de n'importe quel bloc.** **+ ▸ Minerai d'un bloc
quelconque…** ajoute un minerai d'un bloc de votre choix — celui d'un mod
(`create:zinc_ore`, un minerai d'étain ou d'argent) ou du jeu (un bloc du
panneau Blocs, ou un bloc de la carte) —, posé comme ceux du jeu : en
filons, dans ses propres bandes, biomes et tailles, ne remplaçant que la
roche. La recherche parcourt les blocs du jeu et des mods et packs que
**Jeu et mods…** a lus (les minerais d'abord ; sans rien de tapé, les
minerais seuls) ; **Dans l'ardoise des abîmes et le tuf** est le bloc
qu'il y pose, trouvé comme le jeu nomme les siens (`deepslate_zinc_ore`
pour `zinc_ore`), ou **Le même bloc**. Il commence par une bande autour de
y 16, six filons par chunk de huit blocs, à régler comme n'importe quelle
autre. Il est enregistré avec la carte, compté dans les quantités, la
coupe et le contrôle survie (une rangée à part sous les minerais du jeu),
et écrit avec l'identifiant de son bloc : le jeu doit avoir le mod pour
qu'il apparaisse. Sans un tel minerai, une carte et son export sont les
mêmes qu'avant.

**Biomes.** Un minerai peut être posé **Seulement dans** certains biomes,
ou dans tous les biomes **Sauf dans** certains, comme un pinceau se limite
à ce qui est sur la carte : cochez la case, puis **Ajouter** ouvre les
biomes (avec une recherche) à cocher et décocher, chaque biome coché
s'affichant comme une puce qu'un clic retire. Seulement dans sans aucun
biome coché ne pose le minerai nulle part. Le biome est celui que l'export
écrit au bloc — celui de sa cellule de 4 × 4 × 4 (avant la 1.15, de sa
colonne). Les filons sont tracés comme avant, leurs blocs simplement non
posés hors de ces biomes, si bien que les autres minerais restent là où
ils étaient (et prennent la roche laissée libre) ; la coupe le montre, et
les quantités et le graphique ne comptent que la roche de ces biomes. Sans
choix, un export est le même qu'avant.

**Minecraft 1.18+** (par défaut pour toute carte, nouvelle ou ouverte)
suit les filons et hauteurs du jeu lui-même, les nombres réglés pour que
la part de chaque minerai dans la roche à chaque hauteur soit proche de
celle des mondes que fait le jeu — du charbon sur toute la hauteur, surtout
en haut ; du fer à 16 et dans les montagnes ; du cuivre autour de 48 ; de
l'or, de la redstone, du lapis et des diamants en profondeur, les diamants
surtout dans l'ardoise des abîmes ; des émeraudes haut dans les montagnes
seulement. **Avant la 1.18** les pose comme le faisaient les anciennes
versions, de 0 à 128. Ce sont des approximations du jeu, pas son
générateur exact. **Richesse** multiplie les filons de chaque bande ;
**Poser des minerais** les désactive tous. **Grands filons** ajoute les
grands filons de minerai du jeu depuis la 1.18 : des rubans de minerai de
cuivre dans le granite entre y 0 et 50, de minerai de fer dans le tuf
entre y −60 et −8, avec de temps en temps un bloc de métal brut ; les
nouvelles cartes les ont, les cartes faites avant eux gardent leurs
minerais tels qu'ils étaient tant qu'il n'est pas activé.

Les minerais ne remplacent que la roche naturelle — pierre, granite, diorite
et andésite ; l'ardoise des abîmes et le tuf reçoivent les minerais des
abîmes — et jamais un bloc à l'air libre (sans sol solide juste au-dessus) :
aucun en surface, même si les falaises et les grottes en montrent quelques-uns,
comme dans le jeu. Un filon commence dans un chunk et peut s'étendre au
suivant ; le premier filon qui atteint un bloc le garde. Les filons
découlent de la graine, du chunk et de la bande : l'export, la coupe et le
contrôle survie concordent bloc pour bloc. Les versions antérieures à la
1.17 reçoivent des minerais ordinaires à la place des minerais des abîmes
(et du fer à la place du cuivre). Les réglages sont enregistrés avec la
carte ; l'onglet Monde de l'export peut laisser les minerais de côté pour
un export, tout comme `massif-cli export --no-ores`.

## Contrôle survie {#survival-check}

**Édition ▸ Analyser la carte…** vérifie toute la carte pour une partie en
survie. Chaque bloc est compté tel que l'export l'écrit — les couches du
terrain de chaque colonne, la pierre et l'ardoise des abîmes en dessous, le
fond de bedrock, l'eau, l'eau et la lave des grottes (la lave d'un calque
Grottes compte comme lave pour un portail du Nether), les plantes des
couverts, les blocs des objets — et le terrain est mesuré : la hauteur où
se tiennent les joueurs, la marche entre chaque colonne et ses voisines,
l'eau au-dessus, son biome, le terrain autour du point d'apparition. Sur
une carte WorldPainter de 5 888 blocs de côté (4,3 milliards de blocs),
cela prend quelques secondes, en arrière-plan. Les minerais sont comptés
là où l'export les pose, bloc pour bloc.

![Édition ▸ Analyser la carte… : les constats du contrôle survie](images/survival-check.png)

Ce qu'il trouve se présente en trois tons, comme un joueur de survie le
lirait :

- **Rouge, casse la survie** : des richesses qui traînent (blocs de
  diamant, d'émeraude ou de netherite, minerais en surface, ou un minerai
  bien plus courant que ce que Minecraft en fait sous terre), de la bedrock
  au-dessus des cinq couches du fond ou en surface, des blocs qu'aucun
  joueur ne peut casser (barrières, blocs de commande), des trous vers le
  vide, aucun bois, pas de pierre pour les outils, un point d'apparition
  dans la lave ou au-dessus du vide.
- **Ambre, manquant** : des minerais — l'export écrit les chunks de la
  carte finis, si bien que Minecraft n'y ajoute ni minerai, ni arbre, ni
  village, ni forteresse ; les minerais sont ceux que pose l'export (voir
  [Minerais](#ores)), et la carte y mène —, de la lave pour un portail du
  Nether, de l'eau, de l'herbe (les animaux n'apparaissent que dessus), des
  arbres près du point d'apparition, des feuilles pour faire repousser du
  bois, un point d'apparition dans l'eau ou hors de la carte, des sommets
  tranchés à plat par le haut du monde, de nombreuses chutes de 23 blocs ou
  plus (une chute qui tue en pleine santé).
- **Ce qui tient** : les arbres, les minerais à miner, l'eau, l'herbe, le
  fond, le point d'apparition et ses alentours.

Au-dessus, le déroulé d'une partie : bois, pierre, fer, diamants, le Nether
(dix blocs d'obsidienne, coulés à partir de lave avec un seau d'eau ou
minés avec une pioche en diamant). En dessous, **Comment corriger**
rassemble ce qu'il faut faire pour chacun. **Relief** trace les hauteurs
où se tiennent les joueurs sur la terre ferme, la mer signalée (les
colonnes sous l'eau sont laissées de côté, leur part indiquée sous le
graphique, pour que la mer n'aplatisse pas le terrain), et les marches
entre colonnes : aucune, un bloc (on marche), deux ou trois (on grimpe),
4 à 22 (une chute qui blesse), 23 et plus (une chute qui tue) ; l'eau et
la forme du terrain (surplombs, air sous la surface, colonnes au sommet du
monde ou ouvertes sur le vide). **Blocs** liste les minerais (blocs, blocs
de stockage, à l'air libre, par chunk), les blocs en surface et dans le
sol, les plantes et les objets ; **Biomes**, les biomes tels que l'export
les donne. La fiche à côté résume : minerais, arbres, eau, lave, herbe,
point d'apparition ; les chunks de la carte, ses hauteurs et sa part
praticable ; sa surface.

**Voir sur la carte** fait glisser la carte jusqu'à l'endroit d'un constat
(le plus proche du point d'apparition) et le désigne. **Copier le
rapport** copie tout le contrôle en Markdown, à coller là où l'on parle de
la carte ; le menu **…** l'enregistre dans un fichier. Fermé puis rouvert
sur la même carte, le contrôle revient aussitôt. En ligne de commande,
`massif-cli analyse <map.massif>` affiche le même rapport.

## Rendu {#render}

[![Rendu annoté d'un village avec les commandes de caméra, les réglages du soleil et du ciel, et une timeline d'animation.](assets/workspaces/render.webp)](assets/workspaces/render.webp)

Cadrez le village avec la caméra, réglez la lumière sous Soleil et ciel, puis servez-vous de la timeline pour préparer un mouvement de caméra. [Voir en taille réelle](assets/workspaces/render.webp).

Le côté **Rendu** (Bêta, en haut à gauche après Terrain et Monde) dessine
la carte ouverte en path tracing sur la carte graphique : la lumière du
soleil et du ciel rebondit sur le terrain, les ombres sont douces, l'eau
reflète le ciel et laisse voir le fond marin dans les hauts-fonds, et les
blocs lumineux (pierre lumineuse, lanternes, torches, lave…) éclairent ce
qui les entoure. La carte est construite comme le jeu la recevrait d'un
export (ses niveaux, couverts, arbres et objets, minerais et eau), avec les
textures et modèles du jeu, le plus proche de la vue d'abord : l'image se
remplit du milieu vers l'extérieur. Tant que la vue reste immobile, elle
ajoute un échantillon par pixel à chaque image et devient nette ; en
mouvement, elle dessine un quart des pixels et recommence.

Ses panneaux sont des éditeurs comme les autres, dans la section **Rendu**
du sélecteur d'une zone : **Vue du rendu**, **Soleil et ciel**,
**Caméra**, **Sortie du rendu** et **Timeline**. **Image fixe** montre la
vue avec le ciel, la caméra et la sortie à côté ; **Animation**, la vue
au-dessus de la timeline. Les zones se divisent, s'échangent, flottent et
changent comme sur les autres côtés. Une seule zone dessine la vue à la
fois ; une deuxième indique où elle se trouve.

- Le côté Rendu charge la carte autour de la caméra, jusqu'à la distance
  d'affichage des vues (Réglages) : une carte qui tient dedans est chargée
  entière une fois et le reste quelle que soit l'orientation de la
  caméra ; sur une carte plus grande, quand la caméra s'éloigne, la partie
  qui l'entoure est construite en arrière-plan pendant que le terrain déjà
  là reste affiché, et prend sa place une fois complète.
- Un **glisser** saisit le terrain : la caméra se déplace au-dessus, à
  niveau, le point sous le pointeur au début du glisser restant dessous,
  comme une carte qu'on fait glisser. Le **bouton du milieu**, ou **Alt**
  avec le bouton gauche, tourne autour de ce point, comme dans Blender ;
  **Shift-glisser** fait coulisser la vue, le point saisi suivant le
  pointeur ; la **molette** (ou un pincement) rapproche du point sous le
  pointeur, d'une part du chemin à chaque cran, si bien que deux blocs
  au-dessus de l'herbe et deux kilomètres au-dessus de la carte restent
  tous deux maniables. Un **double-clic** (ou **.**) s'approche tout près
  du point visé ; sur le ciel, de toute la carte. **Numpad 1, 3, 7**
  regardent de face, de droite, de dessus (avec **Ctrl**, du côté opposé) ;
  **Shift-clic** fait la mise au point de l'objectif à cet endroit. Le
  glisser gauche déplace la caméra quoi qu'il soit activé par ailleurs :
  en marchant, avec la caméra déverrouillée, après un double-clic ou en
  regardant autour. Déplacer la caméra à la main arrête la lecture d'un
  trajet de caméra.
- Le bouton **carte** en haut à droite de la vue affiche une mini-carte de
  toute la carte (mémorisée) : la caméra dessus avec ce qu'elle voit, et le
  trajet de la Timeline. Un clic dessus place la caméra au-dessus de cet
  endroit, sa hauteur et sa direction conservées ; un glisser la fait
  coulisser. Elle n'est pas dessinée pendant l'enregistrement d'une image
  ou d'une animation.
- Marchez comme avec la navigation en marche de Blender : maintenez le
  **bouton droit** pour regarder autour depuis l'endroit où se tient la
  caméra, **W A S D** (selon leur emplacement : Z Q S D sur un clavier
  AZERTY) pour avancer là où vous regardez, **E** ou **Space** pour
  monter et **Q** ou **C** pour descendre, comme en vol dans le jeu, à une
  vitesse fonction de la distance de ce qui est devant, **Shift** quatre
  fois plus vite, **Alt** quatre fois plus lentement, la **molette** avec
  le bouton droit maintenu pour la régler. Lorsqu'une Timeline est
  affichée, **Space** lance et met en pause à la place ; un champ en cours
  de saisie garde ses touches.
  La vue reste débruitée à la moitié de sa résolution pendant qu'elle bouge.
- **Caméra** ▸ **Position** : la **Position** de l'œil au dixième de bloc,
  sa **Rotation** et son **Inclinaison**. **Verrouiller la caméra sur la
  vue** (activé au départ) : désactivé, la vue bouge seule, et les images
  fixes, les images-clés et la vidéo s'en tiennent à la caméra ; **Aligner
  la caméra sur la vue** (Ctrl+Alt+Numpad 0) la place là où est la vue,
  **Voir par la caméra** (Numpad 0) place la vue là où elle est.
- **Soleil et ciel** : une **Ambiance** de départ (Midi clair, Beau temps,
  Heure dorée, Heure bleue, Matin brumeux, Nuit, Brume de vallée : une fine
  brume claire dans les bas-fonds au lever du soleil, l'air limpide
  au-dessus ; le brouillard et la brume reposent au fond des vallées de la
  carte, mesurés d'après la scène, quelle que soit la hauteur de la carte),
  puis l'**Heure**, le **Jour** de l'année et la **Latitude** placent le
  soleil ; **Nord** fait tourner la carte en dessous. **Soleil** et
  **Ciel** règlent leur lumière. La nuit, une lune.
- Une **Ambiance** règle tout ce qui lui revient dans le ciel : l'heure,
  l'intensité du soleil et du ciel, l'air, la brume, le brouillard, les
  nuages et l'exposition (l'Heure bleue et la Nuit exposées pour leur
  faible lumière, comme le serait un appareil photo) ; l'objectif, les
  rebonds et l'herbe restent tels qu'ils étaient. Toucher ensuite l'un de
  ses réglages fait passer l'ambiance en **Personnalisé**. Quand le trajet
  de caméra a des images-clés, une ambiance ou l'**Heure** modifiée à la
  main décale leurs heures d'autant, pour que le trajet ne remette pas
  l'ancienne heure.
- Pendant que la vue bouge, elle est dessinée à la moitié de la résolution
  et débruitée à chaque image ; sur un écran Retina, la vue dessine un
  pixel par point, comme la taille de pixel automatique de Blender, soit un
  quart des rayons ; la carte graphique reçoit un échantillon à la fois, et
  aucun quand Massif est en arrière-plan, pour que le reste de l'app reste
  fluide.
- **Atmosphère** : le bleu de l'**Air**, la **Brume**, un **Brouillard**
  (réglé par sa **Visibilité**, la distance à laquelle on voit à travers,
  de 40 à 4000 blocs) qui remplit d'abord les bas-fonds (sa **hauteur** et
  la vitesse à laquelle il **s'estompe** au-dessus), des **Rayons de
  lumière** à travers lui, et une **Mer autour de la carte** jusqu'à
  l'horizon.
- **Nuages** : leur **Couverture** (0 : aucun), **Hauteur**,
  **Épaisseur**, **Densité**, **Taille**, et la distance dont le **Vent**
  les a déplacés ; ils font de l'ombre au terrain.
- **Caméra** ▸ **Lentille** : l'**Angle** de champ, l'**Ouverture** (0 :
  tout est net) et la distance de **Mise au point**, pour une profondeur de
  champ. **Position** : le point qu'elle **regarde**, sa **Rotation**, son
  **Inclinaison** et sa **Distance**, et **Cadrer toute la carte**.
- **Image** : l'intensité de la **Lueur** des blocs lumineux, les
  **Rebonds** de la lumière, **Limite indirecte** (le plus de lumière qu'un
  rebond apporte, 10 au départ : les rares chemins très lumineux sont
  réduits, si bien que l'image se stabilise plus vite avec moins de points
  brillants, pour un peu moins de lumière ; 0 pour aucune limite), et
  **Débruiter**.
- **Gestion des couleurs**, comme dans Blender : le **Périphérique
  d'affichage** (sRGB), la **Transformation de vue** (Standard, Khronos
  PBR Neutral, **AgX** au départ, Filmic, Filmic Log, False Color, Raw),
  son **Ambiance** (AgX : Aucun, Punchy, Greyscale et sept contrastes de
  Very High à Very Low ; Filmic : ses contrastes), l'**Exposition** en
  diaphragmes et le **Gamma** de l'écran. AgX et Filmic font passer chaque
  couleur par une courbe en S sur 16,5 diaphragmes de lumière, pour que
  les ombres restent douces et que les couleurs vives tendent vers le
  blanc au lieu de brûler en une teinte ; Khronos PBR Neutral garde les
  couleurs telles quelles et ne compresse que les plus claires ; False
  Color montre l'exposition en bandes (le gris est le gris moyen, le vert
  un diaphragme en dessous, le jaune deux au-dessus, le rouge le plus
  clair). Écrit d'après les descriptions publiques des transformations.
- **Débruiter** (activé au départ) lisse le grain des premiers
  échantillons à mesure qu'ils s'accumulent, comme le débruitage de la vue
  de Cycles : un filtre qui préserve les contours, guidé par ce que
  rencontrent d'abord les rayons de chaque pixel (sa couleur, son
  orientation, sa distance), ce qui garde nettes les textures et les arêtes
  des blocs. Les échantillons eux-mêmes sont conservés tels quels : le
  filtre ne fait que dessiner à partir d'eux l'image affichée, et plus il y
  a d'échantillons, moins il lisse, jusqu'à ce qu'au-delà de quelque 128
  échantillons par pixel il les laisse en l'état. **Open Image Denoise**
  d'Intel (le débruiteur qu'utilise Cycles de Blender, version 2.5.1,
  Apache-2.0, sa licence et les mentions des tiers dans le dossier de
  l'app) est fourni avec les builds de Massif (sur Mac, pour Apple silicon
  seulement : les Mac à puce Intel gardent le filtre ci-dessus, ou
  utilisent la copie de Blender quand Blender est installé) ; il
  prend le relais à mesure que les échantillons se stabilisent : après 1,
  4, 16, 64, 256 et 1024 échantillons et sur le dernier, sans ralentir la
  vue, et il débruite l'image enregistrée. Mesuré sur une carte
  vallonnée en fin de journée, par rapport à 1024 échantillons : 1
  échantillon passé par lui est plus proche du résultat final que 4 bruts
  (une erreur de 0,026 contre 0,043) ; il prend environ 0,2 s en
  1920 × 1080.
- L'image est anticrénelée comme Cycles filtre un pixel, les textures sont
  moyennées là où elles sont plus petites qu'un pixel (les pixels nets du
  jeu conservés de près), et les feuilles et le verre au loin comptent
  pour la part d'eux qui est pleine, pour que les bois vus de loin se
  posent lisses au lieu de scintiller en un motif de pixels.
- **Herbe** (en premier dans Sortie du rendu) : comme les **Blocs** du
  jeu, ou en **Brins** d'herbe : sur chaque bloc d'herbe (non enneigé), à
  la place de l'herbe courte et des fougères, une prairie de brins fins
  créés au fil du dessin de l'image. Le champ est peigné, comme par le
  vent, dans le sens que dicte un large bruit propre à l'endroit, et pousse
  plus ou moins haut par plaques ; les hautes herbes et les grandes
  fougères deviennent des brins plus hauts. Chaque brin se courbe jusqu'à
  une pointe fine, arrondi en travers, plus sombre et plus froid au pied et
  plus clair et plus jaune vers la pointe, chacun un peu de sa propre
  nuance, quelques-uns secs parmi eux ; le soleil les traverse par
  derrière, et le sol entre eux prend la teinte de l'herbe, pas ses pixels.
  Les fleurs restent telles quelles. **Densité** : brins par bloc (45 au
  départ) ; **Hauteur** (0,8 bloc au départ). Au loin, des brins moins
  nombreux et plus larges couvrent autant. Les brins coûtent du temps : un
  échantillon à hauteur de l'herbe a pris environ quatre fois plus de
  temps qu'avec l'herbe du jeu sur ce Mac. Passer de Blocs à Brins ou
  inversement reconstruit la scène.
- **Image à enregistrer** : une **Taille** (celle de la vue, HD, 4K ou
  8K), les **Échantillons par pixel** (plus : plus net et plus lent) et
  **Débruiter** (pour une image à peu d'échantillons : au-delà de quelque
  128 il ne change rien), puis **Enregistrer l'image…**
  demande où et dessine l'image une bande de rangées à la fois, la vue la
  montrant au fur et à mesure, avec sa progression et **Annuler** ; elle
  est écrite en PNG, ou en **OpenEXR** quand ce format est choisi dans la
  boîte de dialogue : la lumière telle que tracée, linéaire et avant la
  vue, l'ambiance et l'exposition de la Gestion des couleurs, en demi-flottants
  (`R`, `G`, `B`, `A`), au-dessus de 1 là où elle est plus claire que le
  blanc, avec les guides du débruiteur comme calques du même fichier :
  `Depth.Z` (blocs depuis la caméra, 32 bits), `Normal.X/Y/Z` et
  `Albedo.R/G/B`. Elle est débruitée par Open Image Denoise quand
  **Débruiter** est activé et qu'il est présent. Une taille plus grande
  que ce que la carte graphique peut dessiner est refusée.
- **Scène** : les tuiles construites, les chunks, le temps qu'ils ont pris,
  la mémoire graphique, et les échantillons par seconde.

- **Timeline** : des images-clés de la caméra (où elle se tient, ce
  qu'elle regarde, son angle) et de l'heure, au fil du temps. Placez la
  tête de lecture quelque part (cliquez ou faites glisser le long de la
  piste), placez la caméra, puis **Ajouter une image-clé** (sur une
  image-clé : **Mettre à jour l'image-clé**) ; **Retirer** enlève celle qui
  est choisie. Faites glisser une image-clé pour la déplacer dans le
  temps. Entre les images-clés, la caméra suit un trajet lisse qui passe
  par elles, l'angle et l'heure passent en douceur de l'une à la suivante
  (minuit franchi par le plus court). Déplacer la tête de lecture y place
  la vue ; **Jouer** la lance (pas avec moins d'animations : faites
  défiler à la main à la place) ; les boutons à côté vont au début, à
  l'image-clé précédente ou suivante, à la fin. **Durée** et **Images par
  seconde** disent comment l'animation sera dessinée. Les images-clés sont
  enregistrées avec la carte.
- Les réglages s'animent par clés comme dans Blender : un petit losange à
  côté du soleil, du ciel, de l'air, de la brume, du brouillard, des nuages
  (couverture, hauteur, densité, taille, vent), de l'heure, de
  l'exposition, de l'ouverture et de la mise au point de l'objectif ; un
  clic dessus, ou **I** avec le pointeur sur le réglage, garde sa valeur à
  la tête de lecture (le losange se remplit), un clic sur un losange plein
  ou **Alt+I** retire la clé ; un losange en contour indique que le
  réglage est animé. Entre ses clés, un réglage passe en douceur d'une
  valeur à la suivante ; avant la première et après la dernière, il reste
  fixe ; déplacer la tête de lecture y place les valeurs, et la vidéo les
  dessine. Leurs clés apparaissent sur la Timeline en petits losanges sous
  ceux de la caméra.
- Les panneaux du Rendu sont dans les sections de Blender, chacune repliée
  d'un clic sur son titre : **Échantillonnage** (les **Échantillons de la
  vue** auxquels la vue s'arrête, **Débruiter**, **Limite indirecte**),
  **Chemins lumineux** (rebonds, lueur), **Gestion des couleurs**,
  **Herbe**, **Sortie : image** et **Sortie : animation**.
- La Timeline répond aux touches de Blender (sauf pendant la saisie d'un
  champ) : **Space** lance et met en pause, **I** (ou **K**) garde une
  image-clé à la tête de lecture, **Alt+I** retire celle qui s'y trouve,
  **←** et **→** reculent ou avancent d'une image, **↓** et **↑** vont à
  l'image-clé précédente ou suivante, **Shift+←** et **Shift+→** au début
  ou à la fin, **Home** cadre toute la carte.
- **Animation à enregistrer** (Sortie du rendu) : **Rendre l'animation…**
  dessine image par image le trajet de caméra de la Timeline, chaque image
  une image fixe de la **Taille** réglée pour les images et de tant
  d'**Échantillons par image**, débruitée comme les images fixes, et
  l'enregistre en **Vidéo MP4** (H.264, via l'encodeur propre à macOS ;
  sous Windows et Linux, images PNG seulement pour l'instant) ou en
  **Images PNG** dans un dossier de votre choix (`name_00001.png` et
  suivantes). La progression montre les images faites et le temps
  restant ; **Annuler** arrête, en gardant les images déjà dessinées : un
  MP4 refermé sur elles, et des images PNG redemandées dans le même dossier
  reprennent à la première manquante.

Une carte plus grande que les tampons de la carte graphique est dessinée
en partie, et le signale. Avec moins d'animations (Réglages ▸
Accessibilité), la vue s'arrête à 64 échantillons par pixel.

![L'espace de travail Image fixe du côté Rendu : la Vue du rendu avec Soleil et ciel, Caméra et Sortie du rendu](images/render-still.png)

## Points de sauvegarde {#save-points}

Un point de sauvegarde garde la carte telle qu'elle est maintenant sous un
nom — « avant les rivières », « version 2 » — pour y revenir, l'ouvrir ou
y comparer la carte plus tard. **Fichier ▸ Point de sauvegarde…**, ou
**Point de sauvegarde…** en haut du panneau **Versions** (sous Monde dans
la liste des éditeurs d'une zone), demande son nom.

![Le panneau Versions avec trois points de sauvegarde](images/versions-panel.png)

Le panneau Versions liste les points de la carte, les plus récents d'abord,
chacun avec une petite image vue de dessus, son nom et sa date de création :

- **Restaurer** remet la carte telle qu'elle était alors : son terrain, ses
  niveaux, ses chunks sculptés, sa sélection, ses blocs et ses réglages
  (elle garde son nom et ses points). C'est une seule étape à annuler : ⌘Z
  ramène la carte telle qu'elle était avant.
- **Comparer** dessine par-dessus la carte 2D là où la carte et le point
  diffèrent : dans la couleur d'accent là où le terrain est plus haut ou
  plus bas, d'autant plus fort qu'il y a de blocs d'écart ; en gris là où
  seule la peinture diffère (terrain, biome, couvert du sol, objets ou
  eau). Sous le point, le panneau compte les colonnes plus hautes, plus
  basses et peintes différemment, et le maximum dont le terrain s'est
  élevé et affaissé. La comparaison suit la carte à mesure que vous la
  modifiez. **Arrêter la comparaison** la retire.
- Dans le menu **…** d'un point, **Ouvrir en copie** ouvre le point comme une carte à part,
  jamais enregistrée, à modifier et enregistrer sous un autre nom ;
  **Ouvrir en lecture seule** l'ouvre pour le regarder : toute modification
  est aussitôt annulée, et **Enregistrer sous…** en fait une carte à part.
  L'un comme l'autre ferme la carte ouverte, en demandant d'abord si elle a
  des changements à enregistrer. **Renommer…** et **Supprimer…** font ce
  qu'ils disent.

Les points de sauvegarde sont gardés dans le fichier `.massif` de la carte,
si bien qu'ils l'accompagnent quand le fichier est copié, envoyé ou
sauvegardé, et la sauvegarde auto les garde aussi. Ils prennent peu de
place : un point partage chaque tuile qu'il a en commun avec la carte et
avec les autres points, si bien qu'il ne coûte que les tuiles changées
depuis sa création (128 × 128 blocs chacune, compressées) : sur une carte
de 8 192 blocs de côté (un fichier de 50 Mo), trente points séparés chacun
par un changement de quelques centaines de blocs ont ajouté 4 Mo, et
l'enregistrement a pris autant de temps que sans eux. Créer un point, en
renommer ou en supprimer un est un changement à enregistrer ; en supprimer
un retire ses tuiles du fichier au prochain enregistrement. Les versions de
Massif antérieures à la 0.6 ouvrent un fichier contenant des points de
sauvegarde comme la carte seule, et l'enregistrer depuis elles supprime les
points. Les points de sauvegarde ne sont pas exportés.

Les points de sauvegarde sont aussi les **versions** de la carte : chacun
connaît celui dont il est issu et qui l'a créé, pour que les copies de la
carte envoyées à d'autres personnes puissent être réunies. Pour travailler
à plusieurs sur une carte, ou pour rapporter une zone modifiée dans un
autre outil, voir [Travailler ensemble sur une carte](versioning.md)
(bêta).

## Sauvegarde auto {#autosave}

Tant que la carte a des changements non enregistrés, Massif en garde une
copie : une fois qu'elle a eu des changements pendant la durée réglée dans
**Réglages ▸ Sauvegarde auto** (5 minutes par défaut), puis de nouveau
après chaque même durée. La copie va dans un dossier propre à Massif,
jamais par-dessus votre fichier : `Autosave`, à côté de `startup.log`
(`~/Library/Logs/Massif/Autosave` sur Mac, `%LOCALAPPDATA%\Massif\Autosave`
sous Windows, `~/.local/state/massif/Autosave` sous Linux). Elle est prise
entre deux coups de pinceau et écrite en arrière-plan, sur des threads qui
cèdent la place au reste de Massif : sur une carte de 44 544 × 33 536 blocs
(91 176 tuiles, un fichier de 1 Go), l'éditeur s'arrête 3 à 8
millisecondes pour la prendre, et les images gardent leur rythme pendant
son écriture (5 à 12 secondes).

![La fenêtre Restaurer les changements non enregistrés ? après un arrêt forcé](images/restore-unsaved.png)

Si Massif se ferme sans enregistrer — un plantage, un arrêt forcé, une
coupure de courant —, il affiche au démarrage suivant **Restaurer les
changements non enregistrés ?** : chaque carte laissée ainsi, par son nom,
le moment où sa copie a été prise, son fichier et sa taille. **Restaurer**
ouvre la copie comme cette carte, avec des changements à enregistrer (⌘S
l'enregistre dans son propre fichier ; une carte jamais enregistrée
demande où) ; **Abandonner** supprime la copie ; **Plus tard** la garde
pour la proposer au prochain démarrage.

Si Massif rencontre une erreur pendant que vous travaillez, il garde la
carte sur-le-champ : il en écrit aussitôt une copie, quelle que soit la
durée réglée, et affiche **Massif a rencontré une erreur**, avec l'erreur.
**Enregistrer sous…** enregistre la carte sous un nom de votre choix ;
**Continuer** reprend le travail ; **Quitter** ferme Massif et garde la
copie, proposée de nouveau au prochain démarrage comme après un plantage.
Une erreur dans une tâche en arrière-plan (ouverture, enregistrement,
export, creusement de grottes…) n'arrête que cette tâche, la carte restant
telle qu'elle était.

L'enregistrement n'abîme jamais le fichier déjà présent : Massif écrit
dans un nouveau fichier à côté et ne le met en place qu'une fois complet et
sur le disque. Un disque plein, un dossier où l'on ne peut pas écrire, ou
un fichier retenu par OneDrive, un antivirus ou un outil de sauvegarde
laisse l'ancien fichier tel qu'il était, et le message dit de quoi il
s'agissait et quoi faire. Les exports, les packs, les cartes des hauteurs,
les images et les propres réglages de Massif sont écrits de la même façon.

Enregistrer la carte supprime sa copie, tout comme la fermer : en
quittant, ou en ouvrant ou créant une autre carte, que ses changements
aient été enregistrés ou abandonnés. Au plus 5 copies sont gardées, de 4 Go
au plus en tout, les plus anciennes supprimées d'abord ; une copie que
garde un Massif ouvert dans une autre fenêtre n'est jamais supprimée.

## Travailler ensemble {#working-together}

Plusieurs personnes peuvent travailler sur une même carte, et une partie d'une carte peut passer par un autre outil et revenir :

- **Les points de sauvegarde sont des versions.** Chaque point de sauvegarde connaît celui dont il est issu et qui l'a créé (voir [Points de sauvegarde](#save-points)) ; le panneau **Versions** les dessine en chronologie, avec la ligne de la carte et une voie pour chaque branche.
- **Une région pour quelqu'un d'autre** : **Fichier ▸ Exporter une région…** écrit une partie de la carte en carte des hauteurs et en masques (ou en carte à part), à travailler dans un autre outil ou par quelqu'un d'autre ; **Fichier ▸ Fusionner une carte Massif…** rapporte le travail fait sur une copie ou une région de cette carte, examiné sur la carte avant que rien ne change.
- **Contributions** : un contributeur travaille sur une copie et renvoie ses changements dans un petit fichier `.massifpatch` ; le propriétaire voit sur la carte ce que change chaque contribution, l'accepte ou la refuse zone par zone, règle les endroits où tous deux ont modifié le même terrain, et l'applique en une seule étape à annuler et une nouvelle version.
- **Une zone via un autre outil** : Exporter une région avec **L'examiner à son retour** écrit un `zone.json` à côté des images ; les modifier dans World Machine ou Gaea puis les réimporter (**Importer une contribution…** dans le panneau Versions) les examine comme une contribution.
- **Un dossier partagé** (Dropbox, un lecteur réseau) peut contenir les versions pour tout le monde.

Tout cela se trouve dans [Travailler ensemble sur une carte](versioning.md) (bêta).

![L'examen d'une contribution : sa zone modifiée et le conflit sur la carte, le panneau Versions à côté](images/review.png)

## Scripts {#scripting}

**Fichier ▸ Exécuter un script…** exécute un script sur la carte ouverte, et `massif-cli script` en exécute un depuis la ligne de commande. Massif exécute trois sortes de texte :

- **Les scripts JavaScript de WorldPainter** (`.js`), tels quels : l'API `wp`, ses arguments et paramètres, le descripteur du script. Les scripts écrits pour WorldPainter tournent sans modification, dans un moteur JavaScript moderne ; tout ce que Massif ne sait pas encore faire arrête le script en indiquant sa ligne, jamais en silence.
- **L'API propre à Massif, en Lua** (`.lua`) : lit et écrit des rectangles de colonnes d'un coup (hauteurs, eau, terrains, biomes, calques, annotations, tailles d'arbres, la sélection), peint des masques à partir d'images, lance les passes de Toute la carte, ouvre, crée, enregistre et exporte des cartes.
- **MassifScript** (`.mscript`), autre chose : le graphe de nœuds du Générateur de terrain écrit en texte, dans le volet **Script** du graphe. Avec **Copier pour l'IA**, il donne à n'importe quel chat d'IA ce qu'il lui faut pour écrire un graphe pour vous.

La boîte de dialogue d'Exécuter un script… montre les paramètres du script (tirés de son descripteur), l'exécute avec une barre de progression et **Arrêter**, et montre ce qu'il affiche. Un script ne lit et n'écrit que des fichiers de son propre dossier et ceux que vous lui donnez, et n'a pas accès au réseau. Chaque exécution est une seule étape à annuler.

- [Scripts](scripting.md) : la boîte de dialogue, les scripts de WorldPainter, et chaque fonction de l'API Lua, avec des exemples.
- [MassifScript](massifscript.md) : le langage, l'éditeur, Copy for AI, et [la référence de chaque nœud](massifscript-reference.md).
- Un **serveur MCP** pour MassifScript, pour qu'un assistant IA puisse construire et modifier des graphes directement dans Massif, est prévu mais pas encore livré : aujourd'hui, Copy for AI puis recoller la réponse est la marche à suivre.

![Fichier ▸ Exécuter un script… : le paramètre d'un script Lua et sa sortie après une exécution](images/run-script.png)

## Ligne de commande {#command-line}

`massif-cli`, fourni dans les archives des versions à côté de l'app, fait depuis un terminal ce que fait l'app, pour les traitements par lots, les serveurs et les scripts. Lancez-le sans arguments pour la liste complète.

| Commande | Ce qu'elle fait |
|---|---|
| `massif-cli new <out.massif> [--size WxD] [--landform NAME] [--seed N] [--name TEXT] [--limits MIN..MAX] [--relief BLOCKS]` | Une nouvelle carte (taille en tuiles de 128 blocs, 8x8 par défaut ; modelé flat, plains, hills, mountains ou islands). |
| `massif-cli info <world.massif>` | Ce que contient la carte. |
| `massif-cli verify <world.massif>` | Vérifie le fichier. |
| `massif-cli export <world.massif> <folder> [--version V] [--void] [--survival] [--no-ores] [--overwrite] [--rules frozen\|survival-safe\|vanilla\|map] [--regions x,z:x,z]` | Exporte vers Minecraft (1.18.2 par défaut). |
| `massif-cli rules <preset> [--version V]` | Affiche les règles du jeu qu'écrit un préréglage. |
| `massif-cli import <old.world> <out.massif>` | Importe un monde WorldPainter. |
| `massif-cli import-minecraft <world folder> <out.massif> [--above keep\|trees\|drop] [--area X0,Z0,X1,Z1] [--nether\|--end] [--mixes] [--caves] [--no-covers]` | Importe un monde Minecraft. |
| `massif-cli probe <world.massif> [<x> <z>…] [--random N]` | Ce que l'export écrit dans des colonnes, en JSON. |
| `massif-cli analyse <world.massif>` | Le contrôle survie, sous forme de rapport. |
| `massif-cli water`, `rivers`, `lakes`, `spring` | L'eau : un rapport, des rivières et des lacs sur toute la carte, une rivière depuis une source. |
| `massif-cli crop <world.massif> <out.massif> <x0> <z0> <x1> <z1>` | Une partie de la carte comme carte à part. |
| `massif-cli caves <world.massif> <out.massif> [--biomes] [--seed N] [--keep]` | Des grottes sur toute la carte. |
| `massif-cli cut <world.massif> <y> <out.png> [--rect …]` | Une image de la carte coupée à une hauteur. |
| `massif-cli structure …`, `village …` | Place une structure ou un village. |
| `massif-cli village-check <pack>`, `village-pack-from-world <world> <dir>` | Vérifie un pack de village ; en découpe un dans un monde. |
| `massif-cli script [--world <map>] [--out <map.massif>] [--allow <folder>] [--param name=value] <script> [arguments…]` | Exécute un script WorldPainter `.js` ou un script Massif `.lua`. |
| `massif-cli terrain schema\|catalog\|validate\|patch\|render\|stream\|migrate\|build` | Travaille sur les graphes du Générateur de terrain (JSON) : leur schéma, chaque nœud, vérifications, modifications, images, construction en carte. |
| `massif-cli mscript guide\|build\|check\|decompile` | MassifScript : le guide pour une IA, d'un script à un graphe, vérifications, d'un graphe à un script. |

## Réglages {#settings}

Les **Réglages** (⌘, — dans le menu **Massif**, le premier, sur tous les
systèmes — ou la barre latérale de l'écran d'accueil) comptent dix sections,
dans une fenêtre à part :

- **Apparence** : le thème (**Suivre le système**, par défaut, **Clair**
  ou **Sombre** ; aussi dans le menu **Affichage**), la couleur d'accent (celle
  de ce qui est choisi, des boutons principaux et de l'illustration de l'écran
  d'accueil : huit couleurs, ou n'importe quelle autre), l'**Indicateur de
  chargement** affiché pendant que Massif travaille (huit grilles de points
  qui s'allument selon des motifs — Orbite, Ondes, Balayage, Pluie, Barres,
  Spirale, Balayage circulaire, Scintillement — chacune animée dans sa case,
  immobile avec Réduire les animations ; les barres de progression sont deux
  rangées des mêmes points, qui se remplissent dans la couleur d'accent avec
  la part faite à côté, quelques-uns scintillant au bord, ou une vague qui les
  parcourt tant que la fin n'est pas connue, un simple remplissage avec
  Réduire les animations), les **Icônes des outils** (**Trait**, par défaut,
  dans le style des autres icônes de l'interface, ou **Classique**, les
  premiers dessins de Massif), le **Réticule** de la vue joueur : un
  **Point**, une **Croix** (par défaut : quatre petits traits autour d'un
  centre ouvert), un **Cercle**, un simple plus façon **Minecraft**, ou
  **Aucun**, avec sa **Taille** (6 à 32 points) et son **Opacité**, à côté
  d'un aperçu sur fond clair et sur fond sombre. Il est dessiné en blanc avec
  un léger contour sombre, pour se voir sur la neige comme sur l'eau profonde,
  plus nettement en contraste élevé. La carte 2D le dessine aussi au milieu de
  la carte (le milieu de son étendue, l'origine pour une carte créée autour
  d'elle), fixé à la carte : il bouge quand la carte est déplacée ou zoomée,
  et n'est pas dessiné tant que le milieu est hors de la vue ; le pointeur
  garde le réticule du système, avec un point blanc. Enfin, le **Fond de
  l'accueil** (**Arêtes**, **Vagues**, **Pixels** ou **Prisme**, animé dans
  une image au-dessus de ses quelques réglages, et **Animer l'arrière-plan** ;
  voir [l'écran d'accueil](#the-home-screen)).
- **Accessibilité** : **Contraste élevé** — texte noir ou blanc, texte
  secondaire au-delà de 7 pour 1 sur les cartes, lignes et bords des
  contrôles au-delà de 3 pour 1, l'accent assombri ou éclairci jusqu'à être
  lisible, liens soulignés, et les arêtes de l'écran d'accueil réduites à
  leurs crêtes, aucune derrière ses textes ; **Réduire les animations** — la
  carte et les vues 3D s'arrêtent là où on les lâche et vont droit là où on
  les envoie (sans glisser sur leur élan, sans inertie, sans adoucissement),
  les arêtes de l'écran d'accueil et les cartes des outils et des pinceaux
  restent immobiles, les interrupteurs basculent d'un coup (la taille de
  l'interface se trouve dans Apparence). Sur macOS, les deux premiers suivent
  le système par défaut (Réglages Système ▸ Accessibilité ▸ Affichage :
  Augmenter le contraste, Réduire les animations), et peuvent être désactivés
  ou activés quoi qu'il dise.
- **Police** : celle de l'interface — celle du système (SF Pro sur macOS,
  Segoe UI sur Windows), ou l'une des quatre intégrées à Massif : **Inter**,
  dessinée pour les écrans, **Geist**, une grotesque géométrique nette,
  **IBM Plex Sans**, d'allure technique, et **Manrope**, ouverte et arrondie.
  Toutes sont des polices variables sous SIL Open Font License, si bien que
  le medium et le demi-gras des titres et des valeurs sont de vraies
  graisses. Chacune est présentée dans sa propre police, et un clic y met
  toute l'interface, aussitôt.
- **Sons** : de petits sons, synthétisés au moment où ils jouent — maillets
  doux, clics et souffle, comme les fait [Cuelume](https://cuelume.dev/),
  si bien que l'application ne contient aucun fichier son : trois notes
  montantes quand une longue tâche se termine, deux quand la carte est
  enregistrée, une paire grave quand quelque chose échoue, une note
  vacillante quand quelque chose est refusé ou arrêté ; avec **Tous**, de
  légers tics pour les choix, les interrupteurs, l'ouverture et la fermeture
  des fenêtres, les espaces de travail. **Non**, **Essentiels** (ce qui se
  termine et ce qui échoue) ou **Tous**, un volume, et chaque son à écouter.
  La sortie audio n'est ouverte que pendant qu'un son joue (et deux secondes
  après) : en silence, Massif ne retient ni les haut-parleurs ni un casque
  sans fil, qui peut passer à un autre appareil.
- **Notifications** : celles du système (le Centre de notifications, une
  notification toast sur Windows, celles du bureau sur Linux) quand une tâche
  de plus de deux secondes se termine — un export, un import, une
  conversion, un passage sur toute la carte — : jamais, quand Massif n'est
  pas au premier plan, ou toujours ; et un bouton pour essayer.
- **Mémoire** : une limite (automatique, 1, 2, 4 ou 8 Go) pour ce qui est
  gardé décodé — trois cinquièmes pour les tuiles de la carte, mesurées à la
  taille qu'elles occupent, le reste pour les données de colonnes et les
  images de la vue de la carte —, au-delà de laquelle ce qui a le moins servi
  est mis de côté, compressé ; et ce qui est utilisé en ce moment.
- **Sauvegarde auto** : activée ou non, et à quelle fréquence : toutes les
  1, 2, 5 (par défaut), 10 ou 15 minutes de modifications non enregistrées
  (voir [Sauvegarde auto](#autosave)).
- **Mises à jour** : **Chercher les nouvelles versions**, activé par défaut
  (voir [Nouvelles versions](#new-versions)), et la version ignorée, pour en
  être de nouveau averti.
- **Graphismes** : ce qu'on demande à la carte graphique. **Bas**, **Moyen**
  et **Haut** règlent tout d'un coup ; toute modification d'un réglage le
  fait passer en **Personnalisé**, et chaque modification s'applique
  aussitôt, sans redémarrage. Les vues 3D : leur **Échelle de rendu**
  (dessinées à 50, 67, 85 ou 100 % de leurs pixels puis étirées pour remplir :
  ce qui économise le plus, près de la moitié du temps à 67 %), les **Bords
  lissés** (quatre échantillons par pixel ; une fois la vue immobile un
  instant, le sol tracé est redessiné avec un rayon par échantillon, les bords
  de ses marches lissés aussi, pour environ trois fois le temps de cette
  image), le **Brouillard**, les **Reflets de l'eau**, les **Textures du jeu
  dans les vues 3D** (chaque bloc dessiné avec sa texture du jeu ou de son
  mod, dans la Vue 3D et la Sculpture 3D comme dans la vue joueur ;
  désactivé, une couleur unie par bloc, comme les dessine Bas ; quand aucun
  Minecraft n'est trouvé, ou que la carte graphique ne peut pas les dessiner,
  les vues dessinent les couleurs unies et une ligne sous l'interrupteur dit
  pourquoi, écrit aussi dans `startup.log`), et la part de la carte que la vue
  3D garde sur la carte graphique (environ 320 Mo, 800 Mo ou 2 Go) : une carte
  plus grande est dessinée avec une colonne tous les 2, 4 ou 8 blocs, en
  entier, plus grossièrement — sur une très grande carte avec beaucoup d'eau,
  bien plus vite qu'avec chaque bloc. Descendez au ras du terrain (à moins de
  1 500 blocs), et les vues 3D dessinent chaque bloc, texturé, sur environ
  3 km autour des yeux, construits en dehors des images en une seconde
  environ et reconstruits à mesure que les yeux avancent, le terrain plus
  lointain comme avant ; la ligne d'état le signale (chaque bloc près des
  yeux). L'eau y est dessinée comme sur une carte plus petite, plus claire
  au-dessus des hauts-fonds, alors que plus loin c'est une simple surface.
  **Charger** : **Autour de la vue** (par défaut) ou **Toute la carte**.
  Autour de la vue, une vue 3D construit chaque bloc dans la **Distance de
  vue** de sa caméra (512, 1 024, 2 048, 4 096 ou 8 192 blocs ; 512 pour un
  ordinateur plus lent), les plus proches d'abord, et le reste de la carte en
  anneaux de détail plus grossier jusqu'à son bord, comme le fait le mod
  Distant Horizons dans le jeu : une colonne tous les 2 blocs jusqu'à deux
  fois la distance de vue, tous les 4 jusqu'à quatre fois, puis 8, 16, 32 et
  64. Chaque anneau coûte à peu près autant que celui qu'il entoure, si bien
  que toute la carte se dresse à l'horizon pour à peine plus que le terrain
  autour de la caméra (sur une carte de 108 000 tuiles, en quelque
  12 secondes). Chaque bloc dans la distance de vue est construit d'abord, les
  plus proches en premier, sans rien de plus grossier à sa place avant ; les
  anneaux viennent ensuite. Ce qui est construit reste : une tuile n'est
  reconstruite que lorsqu'elle change, ou plus finement quand la caméra
  s'approche, jamais plus grossièrement quand elle s'éloigne, si bien que le
  terrain ne saute pas d'un niveau de détail à l'autre pendant que vous volez.
  Avec le **Brouillard** activé, le terrain au-delà de la distance de vue
  s'estompe un peu dans la brume (dans la vue joueur aussi, et avec les
  Shaders), toujours visible jusqu'au bord de la carte. Le Diorama construit
  les tuiles visibles et un quart de la vue autour d'elles, dans la distance
  de vue de son centre, et montre toutes les autres tuiles de la carte sous
  forme d'une petite image de leurs colonnes. Le Rendu ne garde et ne
  construit que la partie de la carte dans la distance de vue du point que
  regarde sa caméra, et la reconstruit autour du nouvel endroit une fois que
  la caméra s'est éloignée de la moitié de la distance (pour une trajectoire
  de caméra qui va loin, choisissez toute la carte) ; il ne dessine aucun
  terrain plus grossier au-delà : ce qu'il rend est la carte telle qu'elle
  est. Une fois ce qu'elles montrent construit, elles se reposent, et un
  déplacement construit le nouvel endroit. Sur une très grande carte, elles
  sont prêtes bien plus tôt, et le processeur se repose. Toute la carte
  construit chaque tuile, comme avant la 1.2, pour la survoler en entier
  longuement.
  La Vue Terrain : ses **Lumière et ombres** (les pas de ses ombres, de ses
  nuages et de la lumière du ciel ; les images enregistrées prennent toujours
  le maximum) et ses **Nuages**, ce qui y coûte le plus. Puis les images de la
  vue de la carte gardées sur la carte graphique (128 Mo, 512 Mo ou 2 Go) et
  le nombre d'images par seconde que la fenêtre dessine quand rien n'est
  touché mais que quelque chose bouge (20, 30, 60 ou sans limite). À son tout
  premier démarrage, Massif choisit le préréglage selon la carte graphique
  qu'il trouve (Bas sous OpenGL, sur une puce graphique intégrée ancienne ou
  un rendu logiciel ; Moyen sur une puce intégrée récente ; Haut sur une
  carte graphique dédiée) après avoir dessiné quelques images de la vue 3D à
  titre d'essai, et note ce choix dans `startup.log` ; un préréglage que vous
  choisissez n'est jamais changé. Quand les vues 3D restent lentes un moment
  pendant que vous les déplacez (pas pendant que leurs tuiles sont encore en
  construction), une note discrète propose le préréglage d'un cran plus bas,
  avec un bouton qui l'applique ; son × arrête la suggestion pour de bon.
- **Exporter** : **Noms de fichier**, le nom sous lequel chaque export est
  proposé (mondes, schematics, cartes de hauteur, images et animations de
  rendu, images de Partager une image) : un modèle fait de jetons — `{name}`
  (celui de la carte), `{kind}` (World, Render, Height map…), `{date}`,
  `{time}`, `{timestamp}`, `{counter}` (le nombre d'exports faits jusqu'ici,
  `007`), `{size}` (`1920x1080`, en pixels ou en blocs) et `{version}` (celle
  de Massif) — tapé ou choisi parmi les **Modèles prêts**, `{name} {kind}`
  au départ. La **Date** s'écrit au format ISO (2026-11-27, par défaut),
  européen (27-11-2026) ou américain (11-27-2026) ; l'**Heure** sur 24 h
  (14.05) ou 12 h (2.05 PM). En dessous, le nom qu'un rendu recevrait
  maintenant. Les caractères que Windows ou macOS refusent deviennent un
  tiret, et la boîte d'enregistrement s'ouvre dans le dossier du dernier
  export avec un nom libre à cet endroit (sinon suivi de `-2`, `-3`). En
  dessous, les règles de monde enregistrées comme préréglages, à renommer ou
  supprimer.
- **Développeur** : le mode développeur ajoute un panneau **Développeur** au
  menu de chaque zone, comme les pinceaux ou les calques : les images par
  seconde et le temps de chacune (et la part de travail propre à Massif), la
  mémoire que le système compte pour Massif et le temps processeur, dans des
  graphiques en direct ; puis ce qui est gardé décodé, la carte, les tâches
  en cours, la carte graphique, et pourquoi Massif redessine.
  **Images par seconde** règle la façon dont la fenêtre dessine : **Vsync**
  (par défaut) suit le rythme de l'écran ; 60, 120, 144 ou 240 images par
  seconde au plus, ou **Sans limite**, affichent chaque image dès qu'elle est
  dessinée (le mode Immediate de la carte graphique, sinon Mailbox ; si elle
  n'a ni l'un ni l'autre, l'écran impose toujours le rythme). **Dessiner
  chaque image** fait dessiner la fenêtre même quand rien ne change, pour que
  les graphiques montrent combien d'images l'ordinateur produit. Les deux
  s'appliquent aussitôt, et seulement en mode développeur.
- **Expérimental** : des fonctions qui marchent mais ne sont pas encore
  rapides ou éprouvées sur tous les ordinateurs. **Cartes plus grandes**
  permet à une nouvelle carte de mesurer jusqu'à 262 144 blocs de côté au
  lieu de 65 536. Une carte prend environ 12 Ko de mémoire par tuile de
  128 × 128 blocs, compressée : 131 072 blocs de côté font environ 12 Go,
  262 144 environ 47 Go. Sous la taille, l'écran d'accueil indique ce que la
  carte occupera, en rouge quand c'est plus de la moitié de la mémoire de
  l'ordinateur. La créer prend des minutes, et la vue de la carte, la vue 3D
  et l'export sont plus lents dessus ; les cartes enregistrées ainsi
  s'ouvrent, s'enregistrent et s'exportent comme les autres. Une fois
  l'option désactivée, une taille au-delà de 65 536 y revient. **Pinceaux
  plus grands** permet un rayon de pinceau jusqu'à 10 000 blocs au lieu de
  4 096, et une **Vitesse** d'Élever / Abaisser jusqu'à 2 000 blocs par
  seconde au lieu de 120. Un pinceau aussi grand modifie quelque 300 millions
  de colonnes à chaque mouvement : sur une carte de 24 576 blocs de large, un
  tiers de seconde à chaque fois et 1,7 Go de mémoire en plus sur un trait.
  Un pinceau dont l'application prend plus d'une image est appliqué toutes
  les quelques images plutôt qu'à chacune, dès que le temps de maintien vaut
  le double de ce qu'il prend, pour tout ce temps et tout le chemin depuis
  sa dernière application : la carte reste fluide entre-temps (environ neuf
  images sur dix libres avec un rayon de 10 000), le pinceau suit le pointeur
  par à-coups, et un trait élève, lisse, aplanit ou peint autant en une
  seconde qu'un petit pinceau ; le reste est appliqué quand le bouton est
  relâché. Une fois l'option désactivée, la molette ramène le pinceau à
  4 096 au plus.

![Réglages ▸ Graphismes : les préréglages Bas · Moyen · Haut au-dessus des réglages des vues 3D](images/settings-graphics.png)

## Commandes {#controls}

Massif suit les réglages par défaut de WorldPainter. Voici les touches telles
qu'elles sont d'origine ; **Réglages ▸ Clavier** permet de changer chacune
d'elles.

![Réglages ▸ Clavier : les raccourcis en groupes repliables, et la recherche](images/settings-keyboard.png)

### Vos propres raccourcis {#your-own-shortcuts}

[![Réglages du clavier avec le préréglage Massif sélectionné. La ligne Enregistrer de Général montre ⌘S et un bouton plus.](assets/workspaces/keyboard-massif.webp)](assets/workspaces/keyboard-massif.webp)

Pour changer **Enregistrer**, cliquez sur son raccourci **⌘S** (**Ctrl+S** sur Windows et Linux), puis appuyez sur les touches que vous voulez utiliser. Cliquez sur **+** sur cette ligne pour garder le raccourci d'origine et en ajouter un second.

[![Réglages du clavier avec WorldPainter sélectionné sous Partir de. Rétablir montre ⌘Y en premier.](assets/workspaces/keyboard-worldpainter.webp)](assets/workspaces/keyboard-worldpainter.webp)

Sélectionnez **WorldPainter** sous **Partir de** pour utiliser ses raccourcis : sur macOS, le préréglage Massif affiche **⇧⌘Z** en premier pour **Général ▸ Rétablir**, le préréglage WorldPainter **⌘Y**.

Réglages ▸ Clavier liste tous les raccourcis par groupes — les outils tels
que le panneau Outils les regroupe (Sculpter le terrain, Peindre,
Sélectionner, Décor, Eau, Souterrain, Niveaux, Navigation), Sculpture 3D,
puis Général, Carte, Pinceaux, Vue 3D, Joueur — disposés sur autant de
colonnes que la fenêtre le permet.

- Cliquez sur le nom d'un groupe pour le replier. **Rechercher** trouve une
  action par son nom, ses touches ou le nom de son groupe, et ouvre tous les
  groupes pendant la recherche ; **Avec touches seulement** masque les
  actions qui n'ont pas de touches. Le nom de chaque groupe indique combien
  de ses actions ont des touches.
- Les touches que partagent deux actions écoutées en même temps sont en
  rouge, et le nom du groupe porte un ⚠ : le pointeur sur les touches nomme
  l'autre action.

- Cliquez sur un raccourci, puis appuyez sur les nouvelles touches. Une
  action peut en avoir deux ; le `+` à côté de ses touches en ajoute un, un
  clic droit en retire un. Pour ce qui se maintient (Déplacer la carte, voler,
  marcher, ajouter à une sélection), les modificateurs seuls comptent :
  appuyez sur Shift et relâchez.
- Des touches qu'une autre action a déjà, là où les deux sont écoutées,
  font d'abord l'objet d'une question : **Remplacer** les lui retire,
  **Annuler** laisse les deux comme elles étaient. W est Avancer à la fois
  dans la vue 3D et dans Joueur, qui ne sont jamais écoutées en même temps.
- **Partir de** les touches de Massif ou de WorldPainter : là, ⌘Y rétablit
  en premier, et ⌘ avec +, − et 0 zoome la carte plutôt que l'interface (⌃
  avec elles règle la taille de l'interface sur un Mac). Vos modifications
  restent par-dessus le préréglage choisi ; ↺ à côté d'une action, ou **Tout
  réinitialiser**, les annule.
- **Exporter…** écrit tous les raccourcis dans un fichier de raccourcis
  (JSON, le même sur macOS, Windows et Linux : `Cmd` est ⌘ sur un Mac et
  Ctrl ailleurs) ; **Importer…** en lit un. Une action que le fichier ne
  nomme pas garde les touches du préréglage ; un nom que Massif ne connaît
  pas est laissé de côté.
- Les menus, la barre des menus de macOS aussi, affichent les touches
  telles qu'elles sont maintenant.
- Pendant la saisie dans un champ de texte, les raccourcis attendent, sauf
  ceux avec ⌘ (Ctrl) dont la saisie n'a pas l'usage : Nouveau, Ouvrir,
  Enregistrer, Enregistrer sous, Exporter, Réglages, Aide et la taille de
  l'interface.
- La souris garde les siens : la molette et ses modificateurs, les boutons.

### D'origine {#out-of-the-box}

| Entrée | Action |
|---|---|
| Bouton gauche / droit | Appliquer l'outil / son inverse (abaisser, effacer, assécher…) |
| Alt + clic | Prélever ce qui est sous le curseur : le terrain, ou le biome, la couverture du sol ou le calque d'objets de l'outil en main (en 3D aussi) |
| Outil Pipette (⌥Y), clic | Ce qui est sous le curseur pour peindre avec, comme celle de WorldPainter : son terrain, son biome ou un calque, dans une liste près du pointeur ; celui choisi sert à peindre, avec son outil en main (s'il n'y a qu'un terrain : choisi aussitôt). Shift + clic : le terrain, la hauteur et l'eau à la fois, puis retour à l'outil précédent (en 3D aussi) |
| Molette | Taille du pinceau (Shift : un bloc à la fois) |
| Alt + molette | Tourner le pinceau, comme dans WorldPainter, de 5° par cran (Shift : 1°) ; ⌘ + molette aussi sur un Mac, Ctrl + Shift + molette sur Windows et Linux |
| Ctrl + molette, pincement | Zoomer la carte |
| Bouton du milieu, Espace + glisser | Déplacer la carte |
| Home, Affichage ▸ Voir toute la carte, le bouton près du zoom | Toute la carte dans la vue (une carte ouverte est cadrée ainsi d'elle-même) |
| `−` `+` (`=` aussi) | Taille du pinceau, un dixième à la fois, les mêmes paliers dans les deux sens (Shift : un bloc) |
| `1` … `9`, `0` | Intensité 10 % … 100 % |
| `[` `]` | Tourner le pinceau |
| `R` `L` | Tourner l'éclairage de la carte |
| ⌥H ⌥A ⌥S ⌥P ⌥R ⌥F ⌥Y | Hauteur, Aplanir, Lisser, Peindre, Spray, Inonder, Pipette |
| ⌘Z / ⇧⌘Z, ⌘S, ⌘O, ⌘N, ⌘E | Annuler / rétablir, enregistrer, ouvrir, nouveau, exporter |
| ⌘A, ⌘D, ⇧⌘I | Sélectionner toute la carte, désélectionner, inverser la sélection |
| ⌘+ (⌘=), ⌘−, ⌘0 | Une interface plus grande, plus petite ; retour à sa taille (⌃ aussi sur un Mac) |
| Ctrl + Espace | Remplir la fenêtre avec la zone sous le pointeur |
| Shift ou ⌘ (Ctrl) / Alt + glisser (outils Sélectionner) | Ajouter à la sélection / en retirer (les deux : intersection) |
| Clic droit, Échap (outils Sélectionner) | Effacer la sélection |
| Échap | Annuler le trait ou la sélection en cours de tracé |

Dans la vue 3D :

| Entrée | Action |
|---|---|
| Glisser gauche / glisser droit | Tourner / déplacer la vue |
| Molette, pincement | Se rapprocher / reculer |
| W A S D ou flèches, Q / E | Survoler la carte, descendre / monter (Shift : plus vite) |
| Double-clic | Regarder le point sous le curseur |
| Boutons de l'en-tête | Regarder le milieu de la vue de la carte ; montrer toute la carte |
| Le point sur la carte 2D | L'endroit où est la vue 3D (le point autour duquel elle tourne, ou le joueur, entouré), avec un secteur dans la direction où elle regarde ; il suit la vue en direct, et le faire glisser déplace la vue 3D là. Avec la grille affichée, un petit plus pâle marque l'origine du monde, x 0, z 0 |
| En Sculpture 3D, avec l'outil du panneau Outils | Gauche l'utilise là où pointe le curseur, droite l'inverse ; glisser avec le bouton du milieu ou Alt + glisser tourne, Shift + glisser avec le bouton du milieu déplace |
| **Joueur** de la Sculpture 3D, curseur libre (l'éditeur d'Axiom) | Glisser gauche regarde autour ; droite utilise l'outil sous le curseur (Alt : l'inverse) ; le bouton du milieu prélève le bloc ; Ctrl (⌘) + gauche tourne autour du point, Ctrl + droite déplace, Ctrl + milieu règle la taille du pinceau ; la molette règle la vitesse de vol |
| **Joueur** de la Sculpture 3D, souris capturée (un clic) | La souris regarde autour ; droite utilise l'outil au réticule, gauche l'inverse ; Échap rend la souris |
| **Joueur** de la Sculpture 3D, touches | W A S D pour marcher, Ctrl ou W deux fois pour sprinter, Espace pour sauter (deux fois : voler, monter), Shift ou Q pour s'accroupir (en vol : descendre), G active et désactive Fantôme (vole à travers le sol) |

### Des mouvements fluides {#moving-smoothly}

La carte et la vue 3D sont faites pour suivre la main :

- Une vue 3D que l'espace de travail ne montre plus (un autre espace de
  travail, ou sa zone donnée à un autre éditeur) arrête aussitôt de
  construire ses tuiles, et après 20 secondes hors de vue rend ses tuiles et
  la mémoire qu'elle occupe sur la carte graphique ; affichée de nouveau,
  elle les reconstruit. Ouverte sur une grande carte, elle la montre d'abord
  tout entière d'un coup à partir de ce que la carte 2D a lu de chaque tuile
  (quelques colonnes par tuile), puis lit chaque colonne, les plus proches
  d'abord ; une partie pas encore construite n'est jamais dessinée en noir.
  Ses fils d'exécution pour les tuiles sont 16 au plus, sous la priorité de
  l'interface sur Windows.
- Une carte qu'on fait glisser et qu'on lâche en mouvement glisse sur son
  élan, ralentissant en un quart de seconde (n'importe quel clic l'arrête) ;
  les boutons et touches de zoom et **Voir toute la carte** glissent jusqu'à
  leur destination en 150 ms environ, autour du milieu de la vue, et y
  arrivent exactement.
- En 3D, une rotation ou un déplacement lâché en mouvement continue un
  instant, le vol avec W A S D démarre et s'arrête en un dixième de seconde,
  un double-clic et le bouton *regarder la vue de la carte* de l'en-tête y
  glissent.
- Pendant que la vue 3D bouge, elle est dessinée à 60 % de sa taille sur un
  écran Retina (80 % ailleurs) puis étirée, et redevient nette 150 ms après
  son arrêt : tracer des millions de pixels par image était ce qui rendait
  les rotations lourdes.
- Les images de la carte sont faites quelques tuiles à la fois, dans un
  budget par image — 5 ms pendant qu'une vue bouge, 12 ms sinon, les images
  plus grossières tenant lieu en attendant — et pendant qu'une vue bouge, la
  vue 3D remet à plus tard la construction de ses tuiles (une tuile peut
  prendre plus d'une image) jusqu'à ce qu'elle s'arrête. Sur une carte
  WorldPainter de 5 888 blocs de côté, à 60 images par seconde sur un écran
  Retina, zoomer la carte est passé de 32 ms de travail par image à 6, et la
  déplacer de 12 à 2.

**Réglages ▸ Développeur** montre en direct les images par seconde, le temps
de chaque image et celui de son travail.

## Nouvelles versions {#new-versions}

Une fois par jour au plus, un moment après son démarrage et sans le
retarder, Massif demande à GitHub quelle est la dernière version de Massif.
La requête porte la version de Massif et rien d'autre : rien sur vous, votre
ordinateur ou vos cartes. La réponse est gardée un jour dans `update.json`, à
côté de `startup.log` ; hors ligne, ou si GitHub ne répond pas, Massif ne dit
rien.

Quand la dernière version est plus récente que celle qui tourne, une petite
pastille, **0.6.1 est sortie**, s'affiche à droite de la barre du haut, et une
ligne, **Massif 0.6.1 est sorti**, au-dessus de **Réglages** sur l'écran
d'accueil. L'une comme l'autre ouvre les notes de la version : les nouveautés
de chaque version depuis la vôtre. **Ouvrir la page de la version** l'ouvre
dans votre navigateur, pour télécharger la nouvelle version et l'installer
comme vous avez installé celle-ci ; Massif ne télécharge ni n'installe jamais
rien lui-même. **Ignorer cette version** cesse de signaler celle-là (une plus
récente est de nouveau signalée), et **Plus tard** garde la pastille.
**Réglages ▸ Mises à jour** désactive la vérification, ou signale de nouveau
une version ignorée.

## Dans le Finder et l'Explorateur {#in-the-finder-and-explorer}

Un fichier `.massif` a pour icône sa carte : Massif garde une petite image de
la carte dans le fichier, que le système lit sans ouvrir la carte — comme le
fait le fork de WorldPainter pour les fichiers `.world`.

- **macOS** : l'extension Coup d'œil fournie avec l'application
  (`tools/macos`) la dessine, dans le Finder et dans Coup d'œil. Un
  double-clic sur un `.massif` l'ouvre dans Massif ; Ouvrir avec ▸ Massif
  importe un `.world` de WorldPainter.
- **Windows** : `MassifThumbnails.dll`, à côté de `Massif.exe`
  (`crates/massif-thumbnails`), la dessine dans l'Explorateur. Massif
  l'enregistre pour l'utilisateur courant à chaque démarrage (pas
  d'installateur, pas de droits d'administrateur), avec les fichiers
  `.massif` qui s'ouvrent dans Massif sur un double-clic ; déplacer son
  dossier et le relancer déplace l'enregistrement.

Les cartes enregistrées avant cela n'ont pas d'image tant qu'elles ne sont
pas enregistrées de nouveau.

## Signaler un problème {#reporting-a-problem}

**Aide ▸ Signaler un problème…** crée un seul fichier `.zip` à nous envoyer
quand Massif plante ou est lent : dans `#bug-reports` sur [le Discord de Massif](https://discord.gg/2dP7xJb655), ou dans
une [issue sur GitHub](https://github.com/M-U-C-K-A/Massif/issues). Rien n'est
envoyé depuis Massif : vous enregistrez le fichier où vous voulez et
l'envoyez vous-même. La boîte de dialogue renvoie vers les deux. Il contient :

![Aide ▸ Signaler un problème… : ce qui est joint](images/report-problem.png)

- `report.txt` : ce qui s'est passé, avec vos mots si vous en écrivez ; la
  version de Massif et le commit à partir duquel elle a été compilée ; le
  système, le processeur et ses fils d'exécution, la mémoire, la carte
  graphique, son API graphique et son pilote, la taille et l'échelle de la
  fenêtre ; les réglages qui changent la façon dont Massif dessine (thème,
  police, échelle de l'interface, accessibilité, mémoire, un `WGPU_BACKEND`
  s'il est défini) ; la taille, les hauteurs et les niveaux de la carte ; et
  les chiffres du panneau Développeur sur la dernière minute (images par
  seconde, temps des images, mémoire, processeur, ce que Massif garde) ;
- `startup.log`, `startup.previous.log` et `graphics.txt` (voir plus bas) ;
- `last-minute.csv` : chaque image de la dernière minute, avec la mémoire et
  le processeur ;
- `map.massif`, la carte telle qu'elle est maintenant, seulement si
  **Inclure la carte** est activé.

La boîte de dialogue liste chaque fichier avec sa taille, et **Afficher**
ouvre chacun tel qu'il sera écrit. Votre dossier personnel est écrit `~` dans
tous, et les noms se trouvant dans le dossier de tout autre compte sont
omis. **Copier le résumé** met quelques lignes dans le presse-papiers pour un
message : la version, l'ordinateur, la carte graphique, le déroulement de la
dernière minute et la dernière erreur du journal.

L'**Enregistrement des performances** sert pour ce qui est lent :
**Démarrer l'enregistrement**, faites la chose lente, puis **Arrêter** dans la
pastille en haut de la fenêtre (il s'arrête de lui-même après dix minutes).
Le rapport contient alors aussi `recording/`, les fichiers d'un
enregistrement des performances (voir plus bas).

## Enregistrer les performances {#recording-performance}

Quand Massif saccade, **Aide ▸ Enregistrer les performances…** (aussi
**Enregistrer…** dans **Réglages ▸ Développeur**) l'enregistre pour nous.
**Démarrer l'enregistrement**, puis utilisez Massif comme lorsqu'il ralentit :
déplacez la carte, sculptez, peignez, ouvrez les vues qui saccadent. Un point
rouge et le temps enregistré s'affichent à droite de la barre du haut ;
cliquez dessus, ou sur **Aide ▸ Arrêter l'enregistrement des performances**,
pour arrêter. L'enregistrement est sauvegardé sur votre bureau sous
`Massif performance <date>.zip`, montré dans le Finder (l'Explorateur sur
Windows), à envoyer dans `#bug-reports`. Il s'arrête de lui-même après dix
minutes, et coûte trop peu pour se faire sentir pendant qu'il tourne.

Il contient :

- `summary.txt` : les images, les plus lentes d'entre elles et ce qui a pris
  leur temps, où est passé le temps de l'interface sur tout
  l'enregistrement, le travail des autres fils d'exécution, et pourquoi des
  images ont été dessinées quand rien ne se passait ;
- `frames.csv` : chaque image, son temps, combien de temps elle a occupé
  l'interface et le travail propre de l'application dedans, le temps de ses
  parties principales (la carte 2D et ses tuiles, les vues 3D, le Diorama, le
  côté Rendu, les panneaux, la mise en page, la tessellation, le dessin,
  l'attente de l'écran), la mémoire, le processeur, les tuiles décodées, la
  mémoire de la carte graphique, l'outil en main, les entrées, pourquoi elle
  a été dessinée et les tâches en cours ;
- `trace.json` : une chronologie de chaque partie de chaque image sur chaque
  fil d'exécution, ceux de Massif et de ses bibliothèques (egui, wgpu), avec
  les entrées, la mémoire et le processeur, à ouvrir dans `chrome://tracing`
  ou [ui.perfetto.dev](https://ui.perfetto.dev) ;
- `inputs.jsonl` : le pointeur, les touches et l'outil en main, image par
  image : ce que vous avez fait, pour le rejouer sur la même carte ;
- `system.txt` : la version de Massif, l'ordinateur, sa carte graphique et
  son pilote, les réglages qui changent la façon dont Massif dessine
  (préréglage graphique, images par seconde), la taille et les niveaux de la
  carte, ce que Massif garde, les espaces de travail et leurs zones, panneaux
  flottants compris ;
- `layout.json` : les espaces de travail, pour la relecture.

Jamais la carte elle-même, ni ce que vous tapez (seulement le nombre de
caractères), ni l'emplacement de vos fichiers : le dossier personnel est
écrit `~`.

La relecture rejoue un enregistrement sur une carte, hors écran, et
chronomètre ses images comme le fait l'enregistreur (voir [le
développement](development.md#performance)).

Après une fermeture de Massif sans enregistrement, la boîte de dialogue qui
propose de restaurer votre carte comporte aussi **Signaler le problème…**.

## Si Massif ne démarre pas {#if-massif-does-not-start}

Massif note chaque étape de son démarrage dans un journal à part, avec le
temps de chacune, la carte graphique trouvée, et toute erreur ou tout
plantage, sans rien envoyer nulle part :

| Système | Journal |
|---|---|
| Windows | `%LOCALAPPDATA%\Massif\startup.log` |
| macOS | `~/Library/Logs/Massif/startup.log` |
| Linux | `~/.local/state/massif/startup.log` |

Le journal du démarrage précédent est gardé à côté sous le nom
`startup.previous.log`, si bien que relancer après un démarrage bloqué ne le
perd pas. Si Massif redémarre, **Aide ▸ Signaler un problème…** met les deux
dans un seul fichier à envoyer, avec l'ordinateur et la carte graphique (voir
plus haut) ; sinon, envoyez les deux journaux : la dernière ligne dit où
Massif s'est arrêté.

Un démarrage qui échoue avant que la fenêtre apparaisse le dit dans une
boîte de message, avec l'emplacement du journal : aucune carte graphique
utilisable par DirectX 12, Vulkan ou OpenGL, ou un plantage (dans un pilote
graphique, par exemple). Sur Windows, Massif n'a besoin de rien d'installé à
côté, pas même du Visual C++ Redistributable : s'il n'affiche rien du tout et
n'écrit aucun `startup.log`, c'est que Windows ne l'a pas laissé s'exécuter
(un antivirus, ou un zip pas entièrement extrait).

- Les premières images sont suivies pas à pas jusqu'à ce que l'une soit à
  l'écran : l'interface mise en page, partie par partie (les arêtes de
  l'écran d'accueil, sa barre latérale, les réglages de la nouvelle carte),
  ses formes et textures envoyées à la carte graphique, l'image que la
  fenêtre fournit pour dessiner (`get_current_texture`), l'image dessinée et
  présentée. Une image pour laquelle la fenêtre ne fournit pas de surface est
  notée avec la raison.
- Si Massif ne peut pas démarrer (aucune carte graphique utilisable, un
  pilote qui refuse), ou s'arrête sur une erreur, un message le dit avec
  l'emplacement du journal. Sur Windows, un plantage, dans un pilote
  graphique par exemple, est noté avec son exception et le fichier d'où il
  vient.
- La fenêtre reste masquée jusqu'à ce que sa première image soit dessinée,
  pour ne pas clignoter en blanc ; sur Windows, elle est affichée avant, car
  dessiner dans une fenêtre jamais affichée est ce que certains pilotes
  gèrent le plus mal.
- Quand le démarrage reste 12 secondes dans une étape de la carte graphique
  (l'ouvrir, prendre les formes et textures de l'image, fournir l'image de la
  fenêtre, la présenter), le pilote graphique est bloqué : l'API graphique
  avec laquelle Massif dessinait est mise de côté sur cet ordinateur, et les
  démarrages suivants dessinent avec une autre — sur Windows DirectX 12 après
  Vulkan, puis OpenGL. Sur Windows, un message propose de relancer tout de
  suite avec elle. Un démarrage mort sans un mot dans une telle étape est
  détecté par le suivant, qui met son API de côté de la même façon. Les API
  mises de côté sont listées dans `graphics.txt` à côté du journal :
  supprimez le fichier pour laisser Massif les réessayer (après une mise à
  jour du pilote, par exemple).
- Un démarrage lent dans son propre travail (la mise en page de l'interface,
  par exemple) est seulement noté dans le journal, avec la partie où il se
  trouve : une autre API graphique ne l'aiderait pas. Les images de l'écran
  d'accueil, l'aperçu de la nouvelle carte et les dates des cartes récentes
  sont faits sur leurs propres fils d'exécution, et les pinceaux et les
  textures du jeu se chargent sur des fils réservés, pour que la première
  image n'attende rien de tout cela. Massif 0.5.1 mettait toutes les API de
  côté quand sa première image était retardée par eux ; ces lignes de
  `graphics.txt` (elles se terminent par « the first frame did not come »)
  sont retirées, et les API réessayées.
- La fenêtre de Massif continue de répondre pendant le démarrage : rien de
  ce qu'il fait en chemin n'attend le disque, le réseau ou l'Explorateur. Le
  journal est écrit par un fil d'exécution à part, le dossier des copies
  gardées pendant que vous travaillez est lu en arrière-plan (la proposition
  d'en restaurer une arrive dès qu'il est lu), les types de fichier
  `.massif` sont enregistrés en parallèle du démarrage, et le travail de
  l'écran d'accueil et des chargements tourne sous la priorité de la
  fenêtre, pour qu'un ordinateur avec peu de cœurs la dessine quand même. La
  construction de l'application est notée partie par partie, avec le temps
  de chacune.
- Tant que Massif tourne, une image qui l'occupe plus de cinq secondes
  (quand Windows dirait que la fenêtre « ne répond pas ») est notée dans le
  journal, avec l'endroit où se trouve Massif ; sur Windows, le code où il
  est, par fichier et emplacement (`massif.exe+0x…`, ou le fichier d'un
  pilote). C'est noté de nouveau après 15 secondes, une minute et trois, et
  une fois que la fenêtre répond de nouveau, le temps que cela a pris.
- Massif dessine avec Vulkan, DirectX 12 ou OpenGL sur Windows, Metal sur
  macOS, et Vulkan ou OpenGL sur Linux. Mettre à jour le pilote graphique
  aide souvent. Pour en choisir une, définissez `WGPU_BACKEND` à `dx12`,
  `vulkan` ou `gl` là où Massif est lancé ; `WGPU_POWER_PREF=low` choisit la
  puce graphique intégrée d'un portable plutôt que la carte dédiée. Sur
  Windows, tapez `cmd` dans la barre d'adresse du dossier de Massif, puis
  dans la fenêtre qui s'ouvre :

  ```
  set WGPU_BACKEND=dx12
  Massif.exe
  ```

  Massif lancé ensuite depuis l'Explorateur ne la voit pas. Le journal dit
  quelle API lui a été demandée.
