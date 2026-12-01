<!-- source: 8fb992c78516c8e44b001d87e6ac61453926a5a9 -->
# Structures {#structures}

L'outil **Structures** (groupe Décor) place des villages et les structures du
jeu lui-même : un village du jeu ou du pack d'un bâtisseur, une cité antique
avec son Warden, des chambres d'épreuve, un fort avec son portail de l'End, une
épave. Massif lit celles du jeu dans **votre propre jeu** — le jar que le
launcher a installé, et les jars de vos mods — et les assemble comme le fait
le jeu. Rien de Minecraft n'est fourni avec Massif.

## En placer une {#placing-one}

1. Choisissez **Structures** dans le groupe Décor.
2. Dans Réglages de l'outil, choisissez quoi placer : sous **Villages**, un thème (les
   plaines, le désert, la savane, la taïga ou l'enneigé du jeu, ou celui d'un pack : **Ajouter un
   pack…**) ; sous **Les structures du jeu**, un avant-poste de pillards, les
   temples du désert et de la jungle, une cabane de sorcière, un igloo, une épave, des
   ruines sous-marines, une cité antique, des chambres d'épreuve, un fort, des ruines de piste, des
   vestiges de bastion.
3. Sur la carte :
   - **cliquez** pour la placer là — un village de la taille choisie, centré sur
     le clic ;
   - ou, pour un village, **tracez un rectangle** : le village le remplit.
   Avec une sélection sur la carte, **Remplir la sélection** y construit un village,
   comme le faisait la brosse de villages.

Aucune sélection n'est nécessaire. Chaque placement est une étape à annuler.

## Modifier une structure placée {#changing-one-placed}

Cliquez sur un village ou une structure placés : il est **sélectionné** — son contour
dans la couleur d'accent, les quatre coins d'un village comme poignées — et ses
réglages s'affichent sous **Sélectionné** dans Réglages de l'outil.

- **Faites-le glisser** pour le déplacer : il est reconstruit là où vous le lâchez.
- **Faites glisser un coin d'un village** pour le redimensionner : il est reconstruit sur le nouveau
  rectangle à la même densité, avec plus de maisons sur plus de terrain et moins
  sur moins.
- Changez la **Taille**, les **Maisons**, les **Routes** (terre, gravier, pierre ou
  celles du pack), l'**Enceinte** ou le **Tirage** d'un village : il est reconstruit un instant après
  que vous avez cessé de les changer.
- Cliquez sur un autre **thème** dans la liste Villages pendant qu'un village est sélectionné :
  il est reconstruit dans ce thème, à sa place.
- **Nouveau tirage** (pour une structure du jeu) met un autre tirage à sa
  place.
- **La retirer**, ou un clic droit dessus, la supprime.

Chacune est une étape à annuler. Un village reconstruit ou retiré rend le
terrain tel qu'il l'a trouvé : le nivellement sous ses bâtiments part avec lui.
Les villages et structures placés avant 1.2 peuvent être retirés mais pas déplacés
(ils n'étaient pas gardés avec ce qui les a produits).

| Réglage | Ce qu'il fait |
|---|---|
| **Taille** | À quel point ses maisons sont proches : celles d'un petit village, peu nombreuses et éloignées, celles d'un grand, nombreuses et serrées. Un clic place un carré de 112, 192 ou 320 blocs (environ 3, 12 et 48 maisons) ; sur n'importe quel rectangle, le nombre de maisons suit sa surface à cette densité. |
| **Maisons** | Combien de maisons compte le village, calculé à partir de sa surface et de sa taille. Saisissez un nombre pour le fixer à la main : il reste alors tel que saisi quand le village est redimensionné, jusqu'à ce que le bouton à côté le laisse de nouveau suivre la surface. |
| **Routes** | Les blocs de ses rues. |
| **Enceinte** | Ce qui fait le tour des bâtiments du village, à quelques blocs d'eux, choisi dans un menu avec une image de chacun : aucune, une clôture en bois, une clôture en sapin, poteaux et lisses, une haie, une haie fleurie, un muret de pierre, un mur de pierres sèches, pierre et clôture, une palissade, ou les remparts à tours du thème. Chacune est faite de blocs du jeu, avec un peu de variété le long de son tracé (poteaux, lanternes, pierres moussues, bûches plus hautes), et une porte là où une route la traverse : un portillon en travers de la route, une arche de feuilles au-dessus, une poutre au-dessus de celle d'une palissade. Les villages placés avant 1.2.1 gardent leurs remparts. |
| **Hauteur** | Pour celles placées en profondeur (cité antique, chambres d'épreuve, fort) : la hauteur de leur départ, celle du jeu par défaut — les salles d'une cité antique se trouvent alors entre y −52 et y −22. |
| **Rotation** | Au hasard (tirée), ou un quart de tour de votre choix. |
| **Tirage** | Le tirage à partir duquel elle est assemblée : le même tirage au même endroit donne la même structure. Le bouton dé en tire un autre. |
| **Aplanir le terrain sous ses bâtiments** | Avant-postes, temples, igloos : le terrain sous chaque bâtiment est relevé ou entaillé jusqu'à son plancher. |

La liste **Placées** nomme chaque structure de la carte, avec son emplacement ; un
clic sur l'une d'elles la sélectionne.

**Pas encore :** le `/locate` du jeu et les yeux de l'Ender ne trouvent que les
structures que le jeu place lui-même — il les cherche là où la graine de son monde
les met. Placer les vôtres là où le jeu chercherait est pour une version ultérieure.
Les manoirs et les monuments sous-marins ne sont pas encore proposés.

## Modifier un bâtiment {#changing-one-building}

L'outil **Bâtiment** (groupe Décor, à côté de Structures) modifie un bâtiment
d'un village placé à partir d'un pack, en laissant les autres tels quels :

- **Cliquez** sur un bâtiment pour le sélectionner : son contour dans la couleur d'accent, avec
  des poignées à ses coins et son nom. Son image, son fichier et sa taille s'affichent
  sous **Sélectionné** dans Réglages de l'outil.
- **Faites-le glisser** pour le déplacer. Si sa porte ne donne plus sur une route, un chemin est
  tracé de sa porte jusqu'à la route la plus proche, en contournant les autres bâtiments.
- **R** (ou **Rotation**) le fait tourner d'un quart de tour autour de son milieu ; un chemin mène
  à sa porte, quelle que soit alors son orientation.
- **Delete** (ou **La retirer**) le supprime ; une ferme emporte son champ avec
  elle.
- **Un autre bâtiment** met un autre bâtiment du pack à sa place, de n'importe quel
  type, choisi dans un menu des bâtiments du pack avec une image de chacun
  vu de dessus, sa taille à côté. Sa porte reste sur la même route.
- **Nouveau tirage** met un autre bâtiment de son type à sa place.
- **Comme tiré** le remet tel que le tirage du village l'avait placé.

Chaque modification est une étape à annuler, et elle est gardée avec le village : reconstruit
(déplacé, redimensionné, dans un autre thème ou avec une autre enceinte), le village applique
les mêmes modifications aux mêmes bâtiments tant que son tirage les place. Une
modification dont le bâtiment n'est plus dans le tirage (après avoir changé le nombre
de maisons, par exemple) l'attend, et l'outil le signale. Seuls les villages d'un pack
placés avec 1.2 ou plus récent peuvent être modifiés bâtiment par bâtiment ; les villages
du jeu lui-même sont assemblés pièce par pièce par son jigsaw, et se modifient d'un bloc.

## Ce qui vient avec elles {#what-comes-with-them}

- **Des coffres avec leurs tables de butin**, remplis par le jeu à la première ouverture,
  comme dans un monde qu'il a généré. Les générateurs de monstres, générateurs d'épreuve et coffres-forts gardent leurs
  réglages ; le sable et le gravier suspects gardent les trouvailles de leurs archéologues.
- **Villageois, animaux, piglins** : les entités que contiennent les modèles du jeu
  (villages, avant-postes, bastions, le sous-sol de l'igloo, une sorcière et son chat).
- **Le Warden de la cité antique.** Ses plaques de sculk font pousser des hurleurs comme
  le jeu les fait pousser, avec `can_summon=true` : seuls les hurleurs du monde
  lui-même invoquent le Warden, et ceux-ci en sont. La cité est creusée dans la
  roche, avec les abîmes qu'elle apporte (leur biome sur la hauteur de la cité).
- **Les chambres d'épreuve** sont emmurées de roche là où une grotte passe à côté, comme le fait
  le jeu.

## Villages {#villages}

La **Brosse de villages** (groupe Décor) remplit la sélection d'un village dimensionné par
elle : un hameau autour d'un puits pour environ 100 × 100 blocs, un village autour de sa
place pour 300 × 300, une ville de plusieurs quartiers pour 1000 × 1000. Chaque
quartier a sa place ; des routes principales les relient et sortent du village,
en trouvant leur chemin sur le terrain (pentes douces et terre ferme d'abord, planches
sur l'eau) ; des routes secondaires en partent ; les bâtiments se dressent le long des deux,
porte sur la route, sur un sol nivelé à leur plancher, avec des villageois
dans les maisons. **Enceinte** fait courir autour une clôture, une haie, un muret, une palissade ou
des remparts (le menu à côté), à quelques blocs à l'intérieur du bord de la
sélection, avec une porte là où une route la traverse.

Ses thèmes sont les villages du jeu lui-même (plaines, désert, savane, taïga,
enneigé : chaque quartier est un village assemblé par le moteur de jigsaw, contenu dans la
sélection), ou le pack d'un bâtisseur, ajouté avec **Ajouter un pack…** : un dossier de
schematics par thème et par type avec un petit manifeste, décrit dans
[Packs de villages](village-packs.md).

Le village d'un pack a davantage : des fermes avec un champ de cultures derrière, un
marché d'étals autour de la place, un moulin au bord de l'eau ou vers la lisière,
des manoirs sur les hauteurs, et des accessoires — lampadaires et bancs le long des routes,
foin et charrettes près des fermes, clôtures autour des champs. **Maisons** fait pencher le
village vers de petits ou de grands bâtiments, **Props** règle le nombre d'accessoires,
et **Routes** pose les routes dans les blocs du thème, en terre, gravier, pierre (avec
des dalles là où elles montent d'un bloc) ou planches.

Le village est construit en six étapes — le site (ses places sur un terrain plat et
sec), les routes, l'enceinte, les parcelles le long des routes, les bâtiments, les
accessoires — chacune son étape propre, que le Village Generator du graphe de terrain
montrera sous forme de nœuds. En ligne de commande, `massif-cli village` prend les mêmes
réglages et d'autres (`--houses`, `--size-bias`, `--road`, `--density`,
`--spread`, `--props`, `--fields`, `--mill`, `--enclosure` avec l'un de
`wooden-fence`, `spruce-fence`, `post-and-rail`, `hedge`, `flowering-hedge`,
`low-stone-wall`, `dry-stone-wall`, `stone-and-fence`, `palisade`,
`ramparts`). Dans le graphe de terrain, Village walls a le même **Style**, et
le Village Generator l'expose en **Wall style**.

## Sous terre {#underground}

Une cité antique, des chambres d'épreuve ou un fort creusent leurs propres salles :
l'export écrit leur air par-dessus la roche. Les grottes (Édition ▸ Grottes…) gardent leur
eau et leur lave à un bloc d'elles, pour que rien n'y coule. Elles ne
s'affichent pas sur la carte 2D, qui montre le terrain au-dessus d'elles ; leur contour, si,
tant que l'outil Structures est en main.

## Vérifier dans le jeu {#checking-in-the-game}

`tools/minecraft_check.py --structures` exporte une carte, lance dessus le propre
serveur du jeu et fait confirmer par le jeu les blocs des structures, que leurs
coffres gardent leurs tables de butin et que le jeu connaît ces tables, que les
hurleurs de la cité antique peuvent invoquer le Warden, et que les villageois sont
bien venus (lancer le serveur implique d'accepter l'EULA de Mojang).

```bash
tools/minecraft_check.py --world my.massif --version 1.21.11 --structures --accept-eula
```

## En ligne de commande {#from-the-command-line}

```bash
massif-cli structure in.massif out.massif ancient_city 0 0 --seed 4
```

en place une comme le fait l'outil (`--y` pour sa hauteur, `--turn`, `--jar` pour un
jar de votre choix, `--keep-land` pour ne pas aplanir). `massif-cli
structure-checks` liste ce que le jeu devrait en trouver.

## Pour les développeurs {#for-developers}

Le moteur est la crate `massif-structures` :

- `library` lit `data/<namespace>/worldgen/template_pool`, `structure`
  (ou `structures` avant 1.21), `processor_list`, `configured_feature`,
  `placed_feature` et les tags de blocs dans le jar du jeu et ceux des mods, le
  fichier d'un mod au même chemin l'emportant.
- `jigsaw` assemble comme le `JigsawPlacement` du jeu : le pool de départ et
  son jigsaw nommé, la profondeur (`size`), `max_distance_from_center`, les jigsaws
  appariés par nom, cible et joint (rollable ou aligned), les priorités, les alias de
  pool, les volumes d'espace libre (la boîte propre de chaque pièce pour les pièces jointes
  à l'intérieur), les pièces rigides à la hauteur de leur jigsaw et celles qui épousent le terrain
  sur le sol, l'astuce d'expansion des villages, des tirages à graine.
- `processor` implémente `rule` (avec `append_loot`, `append_static`,
  `clear` ; tests de bloc, d'état, de tag et aléatoires ; tests de position linéaires),
  `block_rot`, `block_ignore`, `gravity`, `protected_blocks`, `capped`,
  `jigsaw_replacement`, `block_age`, `blackstone_replace` et
  `lava_submerged_block` ; tout autre est signalé comme inconnu et laisse les
  blocs tels quels.
- `build` pose les pièces (les éléments de pool legacy laissent le terrain là où leur
  modèle a de l'air, comme ceux du jeu), creuse les pièces `beard_box`, emmure
  celles en `encapsulate`, aplanit sous celles en `beard_thin` ; `features` fait pousser
  arbres, tas, plaques et plaques de sculk à partir des fichiers de features du jeu.
- `vanilla` est le catalogue des structures en un clic ; l'igloo, les épaves
  et les ruines sous-marines sont assemblés à partir de leurs modèles comme le fait le code du
  jeu ; `code` construit les temples, la cabane de sorcière et le fort avec
  le propre code de Massif.

Une structure placée est une `massif_core::structures::Structure` dans
`Dimension::structures` : ses blocs par section de 16³, ses entités de bloc et
ses entités en NBT, les boîtes de ses pièces. Elle a une section à elle dans le
fichier `.massif` (`STRC`, `VSTR` dans les points de sauvegarde) et une pré-image dans chaque étape
de l'historique. L'export appose ses blocs après les objets, écrit ses
entités de bloc dans chaque chunk, ses entités dans les fichiers d'entités à partir de 1.17
(dans le chunk avant), et le biome qu'elle apporte en remplacement des
cellules de biome de 4³ du chunk.
