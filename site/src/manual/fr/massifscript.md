<!-- source: 6c409afa69bbf61cf70229a2fa14abe051e47727 -->
# MassifScript {#massifscript}

MassifScript est le graphe de terrain écrit sous forme de texte. Un script construit exactement ce que construit l'éditeur du Générateur de terrain — nœuds, liens, réglages, cadres, composites, réglages exposés et entrées de la sortie de carte — et le résultat s'ouvre dans l'éditeur comme un graphe ordinaire, à déplacer, modifier et étendre à la main. Tout graphe peut être réécrit sous forme de script.

Ce n'est pas le scripting Lua de **Fichier ▸ Exécuter un script…** (voir [scripting.md](scripting.md)), qui agit sur la carte. MassifScript ne fait que décrire le graphe de nœuds qui fabrique le terrain.

```text
project "Alpine Mountains" {
    seed = 4268;

    group "Base Terrain" {
        color = #347a52;
        base = FractalNoise(scale: 2600, height: 700, base: 40, octaves: 9);
        ridges = RidgedNoise(scale: 1400, height: 500, seed: 7);
        mountains = Add(base, ridges, strength: 0.8);
    }

    group "Geology" {
        eroded = StreamErosion(Warp(mountains));
    }

    slope = SlopeMask(eroded);
    output height = eroded;
    output mask.steep = slope;
}
```

## Dans l'éditeur {#in-the-editor}

Le bouton **script** en haut à droite du graphe (une page avec `<>`) affiche le panneau **Script** à côté du graphe (à sa place quand la fenêtre est étroite).

- Il commence par le graphe écrit sous forme de script, et suit le graphe tant que vous n'y avez rien tapé.
- Ce que vous tapez est vérifié au fil de la frappe : les erreurs sont soulignées en rouge, les avertissements en gris, chacun listé sous le texte avec sa ligne et sa colonne.
- **Appliquer** fabrique le graphe à partir du script, en une seule étape à annuler. Les nœuds déjà présents gardent leur place ; les nouveaux sont disposés de gauche à droite, chaque groupe dans un cadre à lui.
- **Graphe → script** (la flèche circulaire) écrit le graphe tel qu'il est maintenant, en remplaçant ce qui est tapé.
- **Copier pour l'IA** (les étincelles) copie un guide à coller dans n'importe quel chat d'IA (ChatGPT, Claude, Mistral…) : ce qu'est MassifScript, sa grammaire, chaque nœud avec ses entrées, ses sorties et ses réglages, des exemples, et le graphe ouvert en ce moment sous forme de script. Collez-le, puis dites ce que vous voulez (« une chaîne alpine autour d'une vallée glaciaire, avec des rivières ») ; collez le script qu'il vous répond dans le panneau et cliquez sur Appliquer.
- Le menu fichier du panneau ouvre et enregistre les fichiers `.mscript`. Un script qui en importe d'autres (`import "lib.mscript";`) les lit à côté de lui.

## Le langage {#the-language}

### Projet et terrain {#project-and-terrain}

Un script est un unique `project "Name" { … }` ; les instructions peuvent aussi se trouver au premier niveau, sans lui. À l'intérieur, `seed = 4268;` est la graine du terrain, `size = 8192;` son côté en blocs (celui de la carte s'il est omis) et `sea_level = 62;` son niveau de la mer.

Les commentaires s'écrivent `// to the end of the line` et `/* between these */`.

### Nœuds {#nodes}

```text
name = NodeType(input, other_input, setting: value, …);
```

- Les **entrées** viennent d'abord, dans l'ordre où le catalogue les liste, ou par leur nom (`mask: m`).
- Les **réglages** sont toujours nommés. Ceux qui sont omis gardent leur valeur par défaut.
- **`name`** devient l'id du nœud. Les autres nœuds le prennent comme entrée : `eroded` (sa première sortie), ou `eroded.flow` pour une autre de ses sorties.
- Un nœud peut s'écrire à l'intérieur des arguments d'un autre : `forest = Blend(a, b, mask: InvertMask(slope));`. Il est nommé d'après les deux : `forest_invert_mask`.
- Un réglage qu'un champ peut piloter (marqué * dans le catalogue) prend un nœud : `FractalNoise(height: mountains_mask)`.
- Des attributs après l'appel donnent au nœud un nom affiché dans l'éditeur, une note, ou le court-circuitent :

  ```text
  soft = Blur(hills) { name: "Soft hills"; note: "for the coast"; bypass: true; };
  ```

Chaque nœud du registre a un nom en CamelCase, tiré du catalogue en vigueur : `FractalNoise` (noise.fbm), `Erosion`, `SlopeMask`, `Levels`, `MountainRange`, `AlpineRange` (le composite de Massif)…

Les alias se lisent comme les mots qu'on emploie couramment. Certains fixent leurs propres réglages :

- `Multiply`, `Add`, `Max`… sont Mélange dans ce mode.
- `RidgedNoise` est FractalNoise dans son style ridged.
- `Remap` est Niveaux ; `DomainWarp` est Distorsion ; `HydraulicErosion` et `StreamErosion` sont Érosion.

Un type peut toujours être appelé par son id (`noise.fbm(…)`, `"massif:mountain"(…)`), et un appel crée la dernière version d'un type : une version plus ancienne s'appelle avec `@`, comme `Erosion@1(…)` (le Stream erosion de la 1.2) ou `Transform@1(…)`, et le panneau de script l'écrit ainsi.

### Valeurs {#values}

- **Nombres**, avec arithmétique : `+ - * / % ^`, parenthèses, comparaisons, `&& || !`, `c ? a : b`. Les fonctions sont `min max abs sqrt floor ceil round pow clamp lerp sin cos tan exp ln`, et `pi`.
- **Textes** : `"ridged"`, concaténés avec `+`.
- **Booléens** : `true` et `false`.
- **Couleurs** : `#347a52`.
- **Listes** (`[1, 2, 3]`) et **objets** (`{ x: 0.3, z: 0.6 }`). Les points et les courbes sont des listes d'objets dont `x` et `z` sont des fractions du côté du terrain, de 0 à 1.

Chaque calcul est fait une seule fois, quand le script est appliqué : le graphe en garde les résultats.

### Variables, conditions et boucles {#variables-conditions-and-loops}

```text
const ranges = 3;
let height = 400;
for i in 0..ranges {
    ridge[i] = MountainRange(height: height, seed: i);
    height = height + 150;
}
if ranges > 2 { tallest = Max(ridge[1], ridge[2]); } else { tallest = Blur(ridge[0]); }
```

- Les valeurs `const` ne peuvent pas changer ; les valeurs `let` changent avec `name = …;`.
- `for v in 0..4` et `for v in [a, b, c]` répètent leur bloc. Dans une boucle, les nœuds sont nommés avec un indice : `ridge[i]` crée `ridge_0`, `ridge_1`… et `ridge[i - 1]` lit l'un d'eux.
- Les boucles et les conditions ne décident que de ce qui est construit. Le graphe n'a pas de boucles à lui.

### Groupes {#groups}

```text
group "Geology" {
    color = #8a6a3a;
    description = "Erosion and rivers";
    …
}
```

Un groupe est un cadre autour des nœuds écrits à l'intérieur. Les groupes s'imbriquent. Un groupe peut être réécrit plus bas avec son id (`group geology "Geology" { … }`) pour lui ajouter des nœuds ; les ids sont tirés des titres (`geology`, `base_terrain`).

### Sorties {#outputs}

`output height = eroded;` alimente la Hauteur de la sortie de carte. La carte prend :

- `height` et `water` ;
- `albedo`, `terrain`, `biome`, `temperature` et `humidity` ;
- `cover`, `objects`, `understory`, `pockets`, `caves`, `cave_biomes` et `annotations` ;
- `structures` et `roads` ;
- `volume.carve` et `volume.add` ;
- n'importe quel masque sous la forme `mask.<name>`.

Quelques mots courants sont aussi compris : `terrain` auquel on donne un relief est la hauteur, `vegetation` les objets.

### Composants {#components}

Un composant est un nœud composite écrit dans le script :

```text
component MountainGenerator(relief: height?, seed: seed = 42, height: float = 800, roughness: float = 0.5) {
    label = "Mountain generator";
    summary = "Two noises, the higher of each.";
    expose height { label: "Mountain height"; min: 0; max: 2000; unit: "blocks"; }

    base = FractalNoise(seed: seed, height: height, roughness: roughness);
    ridges = RidgedNoise(seed: seed, scale: 900);
    terrain = Max(base, ridges);
    output terrain;
}

west = MountainGenerator(height: 900, seed: 1);
```

- Les paramètres typés comme une prise sont ses **entrées** : height, mask, color, vector, terrain, biome, layer, points, splines, footprints, instances, density. Un `?` en rend une facultative.
- Les paramètres typés `float`, `int`, `bool`, `seed`, `choice`, `string` ou `value` sont des **réglages** qu'il expose. Ses nœuds les prennent comme valeurs. Un même réglage peut alimenter les réglages de plusieurs nœuds, comme `seed` ci-dessus.
- `expose name { … }` indique comment un réglage s'affiche : `label`, `help`, `min`, `max`, `soft` (la plage du curseur, `[0, 500]`), `unit`, `control`, `category`, `advanced`, `default`. Sur une entrée, il donne le libellé et l'aide de l'entrée.
- `label`, `category`, `summary` décrivent le composant dans la bibliothèque.
- `output name;` (ou `output name = node;`) lui donne une sortie. Utilisez-le comme n'importe quel nœud, et lisez une autre sortie avec `west.name`.

Il devient un composite du document (`project:MountainGenerator`), que l'éditeur ouvre et modifie comme un composite fait avec ⌘G.

### Imports {#imports}

`import "lib.mscript";` exécute d'abord un autre script, relatif à celui qui l'importe : ses composants, constantes et nœuds deviennent ceux de ce script. Un fichier n'est lu qu'une fois, quel que soit le nombre de fois où il est importé.

## Erreurs {#errors}

Les erreurs disent où elles se trouvent et ce qui était voulu :

```text
3:12: unknown node “FractalNoize” (did you mean “FractalNoise”?)
5:30: Levels has no setting “gama” (did you mean “gamma”?)
7:15: wrong type: “layers” gives a terrain, but Blur's input “in” takes a height
9:1: expected “;” at the end of the statement, found “b”
```

Un réglage hors de sa plage donne un avertissement : il y est ramené, comme le fait l'éditeur.

## Le même graphe à chaque fois {#the-same-graph-every-time}

Le même script fabrique toujours le même graphe : les ids des nœuds sont les noms du script, et les nœuds créés dans des arguments ou des boucles sont nommés d'après l'endroit où ils sont écrits. Écrire un graphe sous forme de script puis appliquer ce script redonne le même graphe : ses nœuds, réglages, liens, noms, notes, cadres et composites. Un script écrit à la main peut utiliser des boucles, des constantes et des imports : le graphe qu'il fabrique en garde les résultats, et réécrire ce graphe donne un script sans eux.

## En ligne de commande {#on-the-command-line}

```text
massif-cli mscript guide [--graph graph.json]   # the guide to paste into an AI chat
massif-cli mscript guide --reference            # the language and the catalogue alone
massif-cli mscript build in.mscript out.json    # a script made into a terrain graph
massif-cli mscript check in.mscript             # what is wrong in a script, line:column
massif-cli mscript decompile graph.json         # a graph written as a script
```

[massifscript-reference.md](massifscript-reference.md) est la référence que contient le guide : chaque nœud sous son nom de script, écrite à partir du registre.

## Pour les outils {#for-tools}

`massif_terrain::mscript` est conçu pour être appelé par d'autres programmes. Un **serveur MCP** qui permettrait à un assistant d'IA de lire, construire et modifier directement le graphe ouvert dans Massif est prévu, pas encore livré : pour l'instant, la marche à suivre est **Copier pour l'IA** puis coller la réponse dans le panneau Script, et `massif-cli mscript` sert les outils en ligne de commande. Ce qu'un tel serveur appellera existe déjà :

- `compile` donne le graphe, les étapes qui le composent, et les erreurs avec leur ligne et leur colonne.
- `decompile` donne le texte d'un graphe.
- `guide` et `reference` donnent la documentation.
- `names` fait correspondre les noms en CamelCase aux types de nœuds, et inversement.

Les étapes sont les opérations d'édition de `massif_terrain::format::Op` qu'utilisent l'éditeur et `massif-cli terrain patch`, si bien qu'un script, l'éditeur et un modèle modifient tous le même graphe de la même façon.
