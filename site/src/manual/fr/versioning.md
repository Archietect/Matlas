<!-- source: 95c4bc354e6785ed402fd6aaef236a49baae7c5a -->
# Travailler à plusieurs sur une carte (bêta) {#working-on-one-map-together-beta}

Plusieurs personnes peuvent travailler sur la même carte et réunir leur travail, comme
les programmeurs réunissent leur code : une personne, le **propriétaire**, garde la carte ; les
autres, les **contributeurs**, partent d'une de ses versions, travaillent sur leur propre
copie et renvoient leurs changements sous forme d'un petit fichier. Le propriétaire voit sur la carte
ce que change chaque contribution, l'accepte ou la refuse zone par zone, et
tranche aux endroits où les deux ont changé le même terrain. Rien ne change dans la
carte tant que le propriétaire n'a pas appliqué ce qu'il a accepté, et l'appliquer est une seule étape
à annuler et une nouvelle version, si bien que la carte peut toujours revenir en arrière.

Le même examen ramène une **zone modifiée dans un autre outil** : une partie de la
carte envoyée à World Machine ou à Gaea sous forme de heightmap et de masques, et ramenée
à sa place.

Tout se passe dans le panneau **Versions** (sous Monde dans la liste des éditeurs
d'une zone). C'est une bêta : les fichiers et les étapes peuvent encore changer
avant Massif 1.1.

## Versions {#versions}

Les points de sauvegarde d'une carte sont ses **versions** (voir [Points de sauvegarde](guide.md#save-points)).
Chaque version connaît la version dont elle est issue, qui l'a faite et quand, pour
que les copies d'une carte envoyées à d'autres personnes puissent être distinguées et réunies
à nouveau. La première version donne à la carte un identifiant propre, le même dans
chacune de ses copies. Les points de sauvegarde faits avec Massif 0.6 à 1.0 deviennent des versions
à l'ouverture de leur carte : chacun repose sur le précédent.

Le panneau Versions dessine les versions sous forme de **frise**, la plus récente en haut :
la ligne propre de la carte à gauche, une voie dans la couleur d'accent pour chaque branche, une
courbe là où une branche quitte une version et là où elle est refusionnée, un anneau
sur une fusion. Chaque version indique qui l'a faite et quand ; **Actuelle** marque
celle sur laquelle repose la carte (la dernière faite ou remise), le nom de sa branche
indiquant la branche où elle se trouve. Cliquez sur une version pour voir son image et ce qu'on peut en
faire : **Restaurer**, **Comparer**, **Ouvrir en copie**, **Ouvrir en lecture seule**,
**Renommer…**, **Supprimer…**.

Le bouton **Versions** à droite de la barre du haut nomme la version sur laquelle repose la
carte (avec sa branche) et ouvre le panneau ; un point dessus indique
qu'une contribution attend dans le dossier partagé de la carte ou est en cours d'examen.

Une carte encore sans version explique ce qu'est le travail à plusieurs, avec
**Créer une version** (sa première version), **Importer une contribution…** et
**Exporter une zone…**.

## Une zone passée par un autre outil {#a-zone-through-another-tool}

1. **Fichier ▸ Exporter une région…** (ou **Exporter une zone…** dans le panneau Versions)
   écrit une partie de la carte sous forme d'images : la heightmap et une image pour chaque
   terrain et chaque couche qui s'y trouvent (voir [Import de masque](guide.md#import-mask)).
   Avec **L'examiner à son retour** activé, comme c'est le cas sauf si vous le désactivez,
   Massif garde aussi une version de la carte telle qu'elle est (si elle a changé depuis sa
   dernière version) et écrit `zone.json` à côté des images : quelle carte, quelle
   version, quels blocs.
2. Modifiez les images dans l'autre outil : de l'érosion dans World Machine, un masque de
   roche ou d'arbres redessiné, en gardant leurs noms et leur taille.
3. Ramenez-les avec **Importer une contribution…** dans le panneau Versions
   (choisissez le `zone.json`, ou n'importe quel fichier du dossier), ou avec
   **Édition ▸ Importer un masque…** et les images. La boîte de dialogue montre les images comme
   le fait Importer un masque, avec **L'examiner comme une contribution** activé : **Examiner…**
   les peint sur la version dont la zone est partie, pas sur la carte, et
   compare le résultat avec cette version.
4. L'examen s'ouvre (voir plus bas). Ce que l'autre outil n'a pas changé revient
   par une heightmap 16 bits décalée d'un cheveu au plus ; ces tuiles sont laissées
   de côté, pour que seul le terrain réellement changé soit montré.

Sans `zone.json`, ou avec l'examen désactivé, Importer un masque peint les
images sur la carte immédiatement, en une seule étape à annuler.

## Une région de la carte pour quelqu'un d'autre {#a-region-of-the-map-for-someone-else}

La façon la plus simple de travailler à plusieurs sur une grande carte ne demande ni liste de
versions partagée ni format de fichier supplémentaire : envoyez à chaque personne la partie sur laquelle elle travaille,
comme une carte à part entière.

1. **Fichier ▸ Exporter une région…**, **Carte Massif** (plutôt qu'Images) : la sélection (ou toute
   la carte, ou des blocs saisis) et une **Bordure** de tuiles de 128 blocs
   autour (1 par défaut) sont écrites dans un `.massif` à part, à
   leurs coordonnées, avec les terrains, couches, objets, réglages et
   versions de la carte, réduits à ces tuiles. Massif garde une version de la carte telle qu'elle est
   (si elle a changé depuis la dernière) : le travail est comparé avec elle à son
   retour. Une région de 1 000 × 1 000 blocs avec sa bordure fait 81
   tuiles, quelques mégaoctets.
2. Le collaborateur l'ouvre comme n'importe quelle carte (Fichier ▸ Ouvrir…), travaille dessus, ajoute
   ses propres terrains, couches ou objets, l'enregistre et renvoie le
   fichier. Son travail n'est jamais exporté vers Minecraft pour cela : le fichier contient
   tous les changements que la carte peut garder.
3. Le propriétaire choisit **Fichier ▸ Fusionner une carte Massif…** et le fichier. L'examen
   s'ouvre dans le panneau Versions (voir plus bas), avec **La carte montre : Avant /
   Après** : Après dessine le terrain du collaborateur sur les tuiles qu'il
   apporterait, chacune entourée de la couleur de ce qu'elle est (vert nouvelle, l'accent
   changée, rouge en conflit là où le propriétaire a changé la même tuile depuis
   le départ de la région). **Appliquer** fusionne ce qui a été accepté en une seule étape à
   annuler et une version, **Fusion depuis** le fichier.

Seules les tuiles de la région reviennent : les tuiles en dehors restent
telles quelles, même si le fichier de la région n'en contient aucune. La bordure est là pour
voir ce qui entoure le travail et y raccorder le terrain ; les tuiles de la
bordure laissées telles quelles ne sont pas des changements.

**Fusionner une carte Massif…** accepte n'importe quel `.massif` :

- une région de la carte, comme ci-dessus ;
- une copie entière de la carte sur laquelle quelqu'un a travaillé : ses changements depuis la plus récente
  version qu'ont les deux cartes, toutes les tuiles, comme une contribution ;
- une autre carte, faite à part : les tuiles où elle diffère de la carte telle qu'elle
  est, aucune en conflit, et aucune retirée.

Les nouveaux terrains, biomes, couvertures du sol, couches et objets de la carte fusionnée
entrent dans la carte avec les tuiles qui les utilisent (pour un nom déjà présent, c'est celui de la
carte qui compte) ; sa palette et ses réglages sont listés à part, chacun avec un interrupteur.

## Contributions venant d'autres copies {#contributions-from-other-copies}

Un contributeur ouvre la carte (une copie du fichier du propriétaire, avec ses versions),
travaille dessus et fait ses propres versions. Ensuite **Exporter mes changements…**
(**Envoyer mes changements…** avec un dossier partagé) écrit un `.massifpatch` : les
tuiles changées depuis une version qu'il choisit (par défaut la dernière faite par quelqu'un
d'autre), chacune avec ce qu'elle était dans cette version, les chunks sculptés au-dessus
d'elles, les réglages changés, les terrains et couches qu'elles utilisent, un nom et un
message. Sur une vraie carte de 5 888 × 5 888 blocs faite dans WorldPainter (un
fichier de 22,6 Mo), terraformer 1 000 × 1 000 blocs a changé 96 tuiles : une
contribution de 2,0 Mo, écrite en 7 ms, lue et classée en 9 ms.

Le propriétaire la fait entrer avec **Importer une contribution…**. Une contribution destinée à
une autre carte est refusée. Les terrains, biomes, couvertures du sol et couches que le
contributeur a ajoutés sont ajoutés à la carte ; pour un nom déjà présent, c'est celui de la carte qui compte.

## L'examen {#the-review}

Le panneau montre la contribution (qui, la version d'où elle part — **Dans
cette carte** quand la carte l'a —, combien de tuiles, le message) et ses
**zones** : les tuiles changées qui se touchent, numérotées à partir du nord.
Sur la carte 2D, ses tuiles sont dessinées en couleur :

- vert : **nouvelle**, là où la carte n'avait rien ;
- l'accent : **changée**, par le contributeur seul, depuis la version d'où il
  est parti ;
- rouge : **en conflit**, changée à la fois par le contributeur et dans la carte
  depuis.

Cliquez sur une zone de la liste pour la voir sur la carte. **Accepter** ou **Refuser** une
zone ; **Tout accepter sauf les conflits** accepte toutes les zones sans conflit.
**Annuler** à côté d'une zone revient sur le choix. **Résoudre…** ouvre une zone en
conflit : trois images, les tuiles de la carte (**La mienne**), celles de la contribution
(**La leur**) et le résultat, et **Garder** : La mienne, La leur, ou **Tuile par tuile**,
un choix pour chaque tuile en conflit. Les autres tuiles de la zone, changées par
le contributeur seul, sont prises aussi sauf si vous les désactivez.

Les réglages de la carte que la contribution change (niveau de la mer, graine, minerais,
dégradés…) sont listés à part, chacun avec son ancienne et sa nouvelle valeur et un interrupteur :
un réglage ne change que si son interrupteur est activé.

**Appliquer** fusionne ce qui a été accepté en une seule étape à annuler, puis crée une
version : **Fusion : message** (avec deux parents, la version de la carte et celle du
contributeur), ou **Zone ramenée**. Si la carte a changé pendant
l'examen, ce qui a été accepté est d'abord classé de nouveau, et l'examen montre
les nouveaux conflits. **Annuler** ou **Fermer** laisse la carte telle qu'elle est.

## Un dossier partagé {#a-shared-folder}

Un dossier partagé avec Google Drive, Dropbox, iCloud ou une copie de travail Git peut
contenir la carte et ses contributions, pour que personne n'envoie de fichiers à la main :

1. Le propriétaire choisit le dossier avec **Dossier partagé ▸ Choisir…** et
   y **Publie** la carte : la carte, avec ses versions, telle que la version
   sur laquelle elle repose (ou une nouvelle, **Publiée**, si elle a changé depuis).
2. Un contributeur ouvre la carte depuis le dossier (Fichier ▸ Ouvrir…). Massif connaît
   le dossier ; son travail est enregistré comme une carte à lui, jamais par-dessus celle du
   propriétaire, et les versions qu'il fait vont sur une branche à son nom (le
   nom avec lequel il signe ses contributions).
   **Envoyer mes changements…** dépose sa contribution dans le dossier.
3. Le propriétaire voit les contributions en attente sous la partie Partage du panneau,
   avec **Examiner** et **Mettre de côté**. Une contribution fusionnée ou mise de côté
   n'attend plus ; elle reste dans le dossier.

Chaque fichier du dossier a un seul auteur : le propriétaire écrit `depot.json` et
la carte, les contributeurs ne font qu'ajouter des fichiers à `contributions/`, et une contribution
n'est jamais réécrite. Un service de synchronisation n'a jamais deux versions d'un même fichier entre lesquelles
choisir. Avec Git, gardez le fichier `.massif` dans Git LFS : il est volumineux, et
Git ne sait pas en réunir deux.

```text
Alpes/                    the shared folder
  depot.json              the map, its owner, the version published, the contributions merged
  Alpes.massif            the map as published
  contributions/
    Jack 3f9a12c0.massifpatch
```

## Les fichiers {#the-files}

- **`.massifpatch`** : une contribution, dans le conteneur du fichier `.massif` :
  les tuiles changées (chacune distincte une seule fois), un manifeste (carte,
  version, auteur, message, réglages), le registre auquel renvoient ses numéros et
  les chunks sculptés. Un fichier abîmé ou falsifié est refusé en entier.
- **`zone.json`** : à côté des images d'une région, la carte, la version, la
  dimension et les blocs d'où elle a été prise.
- **`depot.json`** : dans un dossier partagé.

Chaque tuile est connue par son **empreinte**, 128 bits du hachage BLAKE3 de
ses octets compressés : une contribution enregistre, pour chaque tuile qu'elle change,
l'empreinte de ce qu'elle était. Si la tuile du propriétaire a toujours cette empreinte,
seul le contributeur l'a changée ; sinon, les deux l'ont fait. Les empreintes sont calculées
au besoin, jamais stockées : celles de toutes les tuiles d'une carte de 16 384 ×
16 384 blocs (16 384 tuiles, 105 Mo) prennent 0,014 s sur un M4 (0,13 s de
processeur).

Les chiffres ci-dessus viennent de
`cargo test --release -p massif-format --test patch_perf -- --ignored --nocapture`
(`MASSIF_PATCH_WORLD` désigne le `.massif` d'une vraie carte).

## Limites de la bêta {#limits-of-the-beta}

- Un seul propriétaire fusionne ; les contributeurs ne fusionnent pas le travail les uns des autres.
- Un conflit se règle par tuiles entières (128 × 128 blocs) : la mienne, la leur ou
  tuile par tuile. Le fondu aux raccords, et la réunion des colonnes que chaque côté a
  changées dans une même tuile, viendront plus tard ; un raccord peut être lissé au pinceau.
- Relancer le graphe de terrain change toutes les tuiles : une contribution devrait
  porter des changements faits à la main.
- Les contributeurs ont besoin de cette version de Massif ou d'une plus récente.
