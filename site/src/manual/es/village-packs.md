<!-- source: 58c048805bc3f0cbc233e4ce1395ba32edda3b8e -->
# Packs de aldeas {#village-packs}

El **pincel de aldeas** llena una selección con una aldea: edificios de un
tema, caminos que siguen el terreno y los unen, elementos decorativos a lo largo de los caminos,
campos junto a las granjas, y una cerca si la quieres. Funciona sin ningún pack
—sus temas integrados son las aldeas propias del juego (llanuras, desierto,
sabana, taiga, nevado), leídas de tu juego— y con packs que hacen
los constructores: carpetas de schematics y un pequeño manifiesto.

Esta página es para los constructores que hacen packs.

## Un pack es una carpeta {#a-pack-is-a-folder}

```
Plains/                         the pack (here a pack of one theme)
  village.json                  its manifest (optional, see below)
  house/                        a type of building
    small_1.schem … small_8.schem
    medium_1.schem … medium_6.schem
  manor/                        large houses, farmhouses, manors
    farmhouse_1.schem
    manor_1.schem
  church/
    chapel.schem
    church.schem
  forge/
    blacksmith_1.schem
  tavern/
    inn_1.schem
  watchtower/
    tower_1.schem
  farm/                         barns: each may keep a field beside it
    barn_1.schem … barn_4.schem
  mill/
    windmill.schem
    watermill.schem             stands by water (see "Mills")
  well/
    well_1.schem
  market/                       stalls, set round the square
    stall_1.schem … stall_4.schem
  props/                        small things along the roads and by buildings
    lamppost_1.schem
    bench_1.schem
    hay_bales_1.schem
    cart_1.schem
  walls/                        the pieces of the walls (optional)
    tower.schem
    gate.schem
```

Un pack también puede contener varios temas, cada uno una carpeta de carpetas de tipo
(`Medieval Towns/Countryside/house/…`, `Medieval Towns/Winter/house/…`),
con el `village.json` del pack aplicándose a todos ellos y el propio de un tema a ese
tema.

Un schematic puede ser un `.schem` de Sponge, un `.schematic` de MCEdit, un `.nbt` de un
bloque de estructuras, un `.litematic` de Litematica o un `.bp` de Axiom. Un tipo es cualquier
nombre de carpeta: el pincel conoce `house`, `manor`, `church`, `forge`,
`watchtower`, `tavern`, `farm`, `stable`, `mill`, `well`, `market`,
`props` y `walls`, y acepta cualquier otro (un `bakery`, un `guild_hall`) como
tipo propio, colocado como una casa salvo que el manifiesto diga otra cosa.
Funciona cualquier número de variantes por tipo; con una basta para empezar.

## Tamaños {#sizes}

El tamaño de un edificio se lee de su planta, de su lado mayor:

| Clase | Lado mayor | Tipos habituales |
|---|---|---|
| small | hasta 11 bloques | casas pequeñas |
| medium | de 12 a 16 | casas medianas, tabernas, herrerías |
| large | de 17 a 24 | casas señoriales, casas de labranza, graneros |
| huge | más de 24 | una iglesia de hasta 24 × 40, un castillo |

El ajuste **Casas** del pincel (más pequeñas ↔ más grandes) y el *Small ↔ large* del
Village Generator mueven la aldea entre estas clases: hacia
pequeñas dibuja sobre todo casas pequeñas, hacia grandes más casas medianas y grandes
y más casas señoriales. Las parcelas lejos de la plaza tienden a ser algo más grandes. El
`sizes` del manifiesto cambia los límites.

La **comprobación del pack** compara cada schematic con los tamaños que la lista de
construcciones de Plains da a cada tipo (una atalaya de 5 × 5 a 9 × 9, un pozo o un
puesto de 3 × 3 a 5 × 5, una taberna de 12 × 12 a 18 × 18…) y avisa cuando uno queda
fuera de ellos; el edificio se usa tal cual de todos modos.

## Convenciones para los schematics {#conventions-for-the-schematics}

- **La entrada mira al sur** (+Z, hacia la parte de abajo del mapa en
  Massif). El pincel gira cada edificio para que su entrada mire al
  camino en el que está. Pon la puerta —la mitad inferior de una puerta, o una puerta de valla—
  en la pared sur, al nivel del suelo. Un edificio cuya entrada está en
  otro lado lo indica en el manifiesto (`"entrance": "east"`, para su tipo
  o para un archivo).
- **Cimientos: 3 o 4 capas** bajo el suelo, de piedra, roca o
  algo parecido. La puerta está sobre el suelo, así que las capas bajo la puerta son
  los cimientos: el pincel las hunde en el terreno y nivela el
  terreno alrededor del edificio a la altura de su suelo; en una pendiente se ven como un
  muro de terraza. Los elementos decorativos se apoyan en el terreno y no tienen cimientos.
- **Vacíos estructurales alrededor** del edificio, no aire: el terreno se ve a través
  de ellos. El aire excava: úsalo solo dentro de las habitaciones.
- **Ninguna entidad suelta**: los aldeanos y los animales van en el manifiesto
  (`"villagers"`), no en el schematic.
- Los cofres pueden conservar su contenido, o nombrar una tabla de botín (el juego los llena
  al abrirlos por primera vez). Los carteles, estandartes y marcos se conservan.
- Mantén cada edificio dentro de 48 × 48 bloques; un castillo puede ser más grande, y se
  coloca entonces donde el terreno tiene sitio para él.

## El manifiesto {#the-manifest}

`village.json`, en la carpeta del pack (para todos sus temas) o en la carpeta de un
tema (para ese tema), dice lo que el pincel no puede adivinar. Todos los campos son
opcionales.

```json
{
  "name": "Plains",
  "author": "A builder",
  "description": "Half-timbered cottages, a chapel, a smithy.",
  "sizes": { "small": [7, 11], "medium": [11, 16], "large": [16, 24] },
  "types": {
    "house":      { "share": 0.55 },
    "manor":      { "share": 0.05, "max": 2, "prefer": "high_ground" },
    "church":     { "share": 0.04, "max": 1, "centre": true },
    "forge":      { "share": 0.05, "max": 2, "near": "market" },
    "tavern":     { "share": 0.04, "max": 1, "near": "market",
                    "files": { "inn_2.schem": { "entrance": "east", "weight": 2 } } },
    "watchtower": { "share": 0.03, "max": 2, "edge": true },
    "farm":       { "share": 0.12, "edge": true,
                    "field": { "size": [12, 24], "crops": ["wheat", "carrots", "potatoes"] } },
    "mill":       { "max": 1, "edge": true, "files": { "watermill.schem": { "water": true } } },
    "well":       { "max": 2, "centre": true },
    "market":     { "max": 4 }
  },
  "props": {
    "along_roads": ["lamppost", "bench"],
    "near": { "farm": ["hay_bales", "cart"], "market": ["cart"] }
  },
  "roads": {
    "main": { "width": 3, "blocks": { "minecraft:dirt_path": 4, "minecraft:coarse_dirt": 1 } },
    "side": { "width": 2, "blocks": { "minecraft:dirt_path": 3, "minecraft:grass_block": 1 },
              "edges": { "minecraft:coarse_dirt": 1 } }
  },
  "foundation": 3,
  "villagers": 1,
  "walls": { "height": 6, "block": "minecraft:stone_bricks", "towers": 40 }
}
```

| Campo | Qué dice |
|---|---|
| `sizes` | Los límites de las clases de tamaño (arriba). |
| `types.<type>.share` | Su proporción de los edificios: 0.55 hace que cerca del 55 % de ellos sean casas. |
| `types.<type>.max` | Como mucho esta cantidad en un barrio (una iglesia, un pozo). |
| `types.<type>.centre` | Colocado cerca del centro de su barrio. |
| `types.<type>.edge` | Colocado hacia el borde de la aldea (granjas, atalayas, molinos). |
| `types.<type>.near` | Colocado cerca de un edificio de ese tipo (una herrería cerca del mercado). Se ignora si el pack no tiene ese tipo. |
| `types.<type>.prefer` | `"high_ground"`: en las parcelas más altas (una casa señorial). |
| `types.<type>.field` | Cada uno tiene un campo detrás, lejos del camino: su lado mínimo y máximo, en bloques, y los cultivos entre los que se elige (`wheat`, `carrots`, `potatoes`, `beetroots`). |
| `types.<type>.entrance` | El lado en el que está la entrada de sus schematics, si no es el sur. |
| `types.<type>.files.<file>` | El `entrance` propio de un schematic, su `weight` (con qué frecuencia sale, 1 por defecto) y, para un molino, `water`. |
| `props.along_roads` | Los elementos decorativos que se ponen a lo largo de los caminos, el primero el más frecuente (farolas). |
| `props.near` | Los elementos decorativos que se ponen junto a los edificios de un tipo. |
| `roads.main`, `roads.side` | Los bloques de los caminos principales y secundarios con sus pesos, los bloques de sus `edges` si son distintos, y su anchura. Por defecto: el camino de tierra del juego, de 3 y 2 de ancho. |
| `foundation` | Las capas bajo el suelo de un edificio en el que no se encuentra puerta, si no son 3. |
| `villagers` | Aldeanos por casa (0 para ninguno). |
| `walls` | Una cerca sin piezas propias: su altura, su bloque, una torre cada tantos bloques. |

## Mercados, elementos decorativos y campos {#markets-props-and-fields}

- **Los puestos del mercado** (`market/`) se colocan alrededor de la plaza de cada barrio, mirando
  hacia ella, hasta el `max` del tipo (4 por defecto). Da a `market` un `share` para
  que se coloquen a lo largo de las calles como casas.
- **Los elementos decorativos** (`props/`) se nombran por su archivo, quitando el número tras el último
  `_`: `lamppost_1` y `lamppost_2` son ambos farolas. Sin un
  elemento de un nombre, Massif construye uno sencillo propio (una farola de
  valla y farol, un banco de escaleras, balas de paja, un carro). El ajuste **Props**
  fija cuántos: ninguno, unos pocos, muchos.
- **Los campos** son tierra de cultivo con una fila de agua cada nueve, sembrados y
  vallados (cuando los elementos decorativos están activados) con una puerta hacia la granja.

## Molinos {#mills}

Un molino (`mill/`) se coloca hacia el borde de la aldea, uno como mucho. Un
schematic con `water` (o con *water* en su nombre: `watermill.schem`)
se coloca a menos de diez bloques del agua; los demás son molinos de viento. El ajuste *Mill*
del Village Generator elige uno: auto (un molino de agua cuando hay agua
cerca, si no uno de viento), viento, agua o ninguno.

## Cerca {#walls}

Con **Cerca** en **Murallas**, la aldea recibe una muralla a su alrededor,
por dentro de su borde: torres en las esquinas donde gira, una torre cada `towers` bloques
a lo largo, una puerta donde la cruza un camino. Sigue el terreno. Los otros
estilos (vallas, setos, muros bajos, una empalizada) son propios de Massif, hechos con
bloques del juego, y no toman nada del pack.

La muralla en sí es del bloque del manifiesto (ladrillos de piedra salvo que diga
otra cosa), almenada. Sus torres y puertas salen de la carpeta
`walls/` del tema cuando las tiene:

- `tower.schem`: una torre, con su centro sobre la línea de la muralla.
- `gate.schem`: una puerta, por la que el camino pasa de norte a sur.

Sin ellas, torres del bloque de la muralla, de cinco bloques de ancho, con un suelo
arriba y una escalera de mano para subir, y puertas que son un arco sobre el camino.

## Caminos {#roads}

El ajuste **Caminos** del pincel traza los bloques de camino propios del pack (*Theme's*),
o uno de cuatro estilos: camino de tierra, grava (camino de tierra y grava, tierra gruesa
en los bordes), piedra (roca, andesita, ladrillos de piedra, losas donde el
camino sube un bloque) o tablones. Sobre agua estrecha, los caminos cruzan con tablones.

## Comprobar un pack {#checking-a-pack}

Cuando se añade un pack al pincel, Massif lo lee y enumera lo que está mal
en él en **notas sobre los packs**, archivo por archivo:

- un edificio sin puerta en el lado de su entrada (su entrada se pone entonces
  en el centro de ese lado);
- una puerta en la capa más baja: sin cimientos;
- un edificio mucho más grande o más pequeño de lo que suele ser su tipo;
- entidades guardadas en un schematic;
- aire alrededor de un edificio donde deberían ir vacíos estructurales;
- la misma construcción guardada dos veces;
- un tipo que el manifiesto nombra sin carpeta;
- un archivo o un manifiesto que no se puede leer (se deja fuera).

`massif-cli village-check <pack>` muestra lo mismo, con lo que Massif leyó
de cada tipo (cuántas variantes de cada tamaño). `massif-cli
village-test-pack <dir>` escribe un pack Plains de cajas simples con los tamaños
de arriba, para probar el pincel antes de que las construcciones reales estén listas.

## Tamaños de aldeas {#sizes-of-villages}

El pincel dimensiona la aldea según la selección: unos 100 × 100 bloques dan
un caserío de un puñado de edificios alrededor de un pozo; 300 × 300, una aldea alrededor de
su plaza; 1000 × 1000, un pueblo de varios barrios, cada uno alrededor de su propia
plaza, unidos por caminos principales.
