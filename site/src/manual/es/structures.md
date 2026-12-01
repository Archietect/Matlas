<!-- source: 8fb992c78516c8e44b001d87e6ac61453926a5a9 -->
# Estructuras {#structures}

La herramienta **Estructuras** (grupo Decoración) coloca aldeas y las estructuras propias
del juego: una aldea del juego o del pack de un constructor, una Ciudad antigua
con su Warden, unas Cámaras de desafío, una fortaleza con su portal del End, un
naufragio. Massif lee las del juego desde **tu propio juego** —el jar que instaló el
launcher y los jars de tus mods— y las ensambla como lo hace el
juego. Massif no incluye nada de Minecraft.

## Colocar una {#placing-one}

1. Elige **Estructuras** en el grupo Decoración.
2. En Ajustes de herramienta, elige qué colocar: en **Aldeas**, un tema (los
   del juego: llanuras, desierto, sabana, taiga, nevado, o el de un pack: **Añadir un
   pack…**); en **Las estructuras del juego**, un puesto de saqueadores, los templos
   del desierto y de la jungla, una cabaña de bruja, un iglú, un naufragio, ruinas
   oceánicas, una Ciudad antigua, unas Cámaras de desafío, una fortaleza, ruinas de senderos,
   unos restos de bastión.
3. En el mapa:
   - **haz clic** para colocarla allí: una aldea del tamaño elegido, centrada en
     el clic;
   - o, para una aldea, **arrastra un rectángulo**: la aldea lo llena.
   Con una selección en el mapa, **Llenar la selección** construye una aldea en
   ella, como hacía el pincel de aldeas.

No hace falta ninguna selección. Cada colocación es un paso que se puede deshacer.

## Cambiar una ya colocada {#changing-one-placed}

Haz clic en una aldea o una estructura colocada: queda **seleccionada** —su contorno
en el color de acento, las cuatro esquinas de una aldea como tiradores— y sus
ajustes aparecen en **Seleccionado**, en Ajustes de herramienta.

- **Arrástrala** para moverla: se vuelve a construir donde la sueltes.
- **Arrastra una esquina de una aldea** para redimensionarla: se vuelve a construir sobre el nuevo
  rectángulo con la misma densidad, con más casas sobre más terreno y menos
  sobre menos.
- Cambia el **Tamaño**, las **Casas**, los **Caminos** (tierra, grava, piedra o
  los propios del pack), la **Cerca** o la **Tirada** de una aldea: se vuelve a construir un momento después
  de que dejes de cambiarlos.
- Haz clic en otro **tema** de la lista de Aldeas con una aldea seleccionada:
  se vuelve a construir con ese tema, en su sitio.
- **Volver a tirar** (en una estructura del juego) pone otra tirada en su
  sitio.
- **Quitarla**, o un clic derecho sobre ella, la elimina.

Cada uno es un paso que se puede deshacer. Una aldea reconstruida o quitada devuelve el
terreno tal como lo encontró: la nivelación bajo sus edificios se va con ella.
Las aldeas y estructuras colocadas antes de 1.2 se pueden quitar pero no mover
(no se guardaron con lo que las creó).

| Ajuste | Qué hace |
|---|---|
| **Tamaño** | Lo juntas que están sus casas: las pocas y separadas de una aldea pequeña, las muchas y juntas de una grande. Un clic coloca un cuadrado de 112, 192 o 320 bloques (unas 3, 12 y 48 casas); sobre cualquier rectángulo, el número de casas sigue a su superficie con esa densidad. |
| **Casas** | Cuántas casas tiene la aldea, calculadas a partir de su superficie y su tamaño. Escribe un número para fijarlo a mano: entonces se mantiene tal cual al redimensionar la aldea, hasta que el botón de al lado lo hace seguir de nuevo a la superficie. |
| **Caminos** | Los bloques de sus calles. |
| **Cerca** | Lo que rodea los edificios de la aldea, a unos bloques de ellos, elegido en un menú con una imagen de cada uno: nada, una valla de madera, una valla de abeto, postes y travesaños, un seto, un seto florido, un muro bajo de piedra, un muro de piedra seca, piedra y valla, una empalizada, o las murallas del tema con torres. Cada uno está hecho con bloques del propio juego, con algo de variedad a lo largo de su recorrido (postes, faroles, piedras musgosas, troncos más altos), y una puerta donde lo cruza un camino: una puerta de valla atravesando el camino, un arco de hojas sobre él, una viga sobre el de una empalizada. Las aldeas colocadas antes de 1.2.1 conservan sus murallas. |
| **Altura** | Para las que se colocan en profundidad (Ciudad antigua, Cámaras de desafío, fortaleza): la altura de su inicio, por defecto la del juego; las salas de una Ciudad antigua quedan entonces entre y −52 e y −22. |
| **Girar** | Cualquiera (al azar), o el cuarto de vuelta que elijas. |
| **Tirada** | La tirada a partir de la que se ensambla: la misma tirada en el mismo sitio da la misma estructura. El botón del dado hace otra tirada. |
| **Allanar el terreno bajo sus edificios** | Puestos, templos, iglús: el terreno bajo cada edificio se eleva o se recorta hasta su suelo. |

La lista **Colocadas** nombra cada estructura del mapa, con dónde está; un
clic en una la selecciona.

**Todavía no:** el `/locate` del juego y los ojos de ender solo encuentran las
estructuras que coloca el propio juego: las busca donde las pone la semilla
de su mundo. Colocar las tuyas donde el juego buscaría queda para una versión posterior.
Las mansiones del bosque y los monumentos oceánicos aún no se ofrecen.

## Cambiar un edificio {#changing-one-building}

La herramienta **Edificio** (grupo Decoración, junto a Estructuras) cambia un edificio
de una aldea colocada a partir de un pack, dejando los demás como están:

- **Haz clic** en un edificio para seleccionarlo: su contorno en el color de acento, con
  tiradores en sus esquinas y su nombre. Su imagen, su archivo y su tamaño aparecen
  en **Seleccionado**, en Ajustes de herramienta.
- **Arrástralo** para moverlo. Si su puerta ya no da a un camino, se traza
  un sendero desde su puerta hasta el camino más cercano, rodeando los demás edificios.
- **R** (o **Girar**) lo gira un cuarto de vuelta sobre su centro; un sendero lleva
  hasta su puerta, mire adonde mire después la puerta.
- **Delete** (o **Quitarla**) lo elimina; una granja se lleva su campo con
  ella.
- **Otro edificio** pone otro edificio del pack en su sitio, de cualquier
  tipo, elegido en un menú de los edificios del pack con una imagen de cada uno
  vista desde arriba y su tamaño al lado. Su puerta se queda en el mismo camino.
- **Volver a tirar** pone otro edificio de su tipo en su sitio.
- **Como salió** lo devuelve a como lo colocó la tirada de la aldea.

Cada cambio es un paso que se puede deshacer, y se guarda con la aldea: al reconstruirse
(movida, redimensionada, con otro tema o con otra cerca), la aldea hace
los mismos cambios a los mismos edificios mientras su tirada los coloque. Un
cambio cuyo edificio ya no está en la tirada (después de cambiar el número
de casas, por ejemplo) lo espera, y la herramienta lo indica. Solo las aldeas de un pack
colocadas con 1.2 o posterior se pueden cambiar edificio a edificio; las aldeas propias
del juego las ensambla pieza a pieza su sistema de jigsaw, y se cambian enteras.

## Lo que viene con ellas {#what-comes-with-them}

- **Cofres con sus tablas de botín**, que el juego llena al abrirlos por primera vez,
  como en un mundo que él generó. Los generadores, los generadores de desafío y las bóvedas conservan sus
  ajustes; la arena y la grava sospechosas conservan los hallazgos de sus arqueólogos.
- **Aldeanos, animales, piglins**: las entidades que contienen las plantillas del juego
  (aldeas, puestos, bastiones, el sótano del iglú, una bruja y su gato).
- **El Warden de la Ciudad antigua.** Sus manchas de sculk hacen crecer chilladores como
  los hace crecer el juego, con `can_summon=true`: solo los chilladores propios del mundo
  invocan al Warden, y estos lo son. La ciudad se excava en la
  roca, y trae consigo la oscuridad profunda (su bioma sobre la altura de la ciudad).
- **Las Cámaras de desafío** quedan tapiadas con roca donde pasa una cueva, como
  hace el juego.

## Aldeas {#villages}

El **Pincel de aldeas** (grupo Decoración) llena la selección con una aldea de su
tamaño: un caserío alrededor de un pozo para unos 100 × 100 bloques, una aldea alrededor de su
plaza para 300 × 300, un pueblo de varios barrios para 1000 × 1000. Cada
barrio tiene su plaza; los caminos principales los unen y salen de la aldea,
buscando su paso por el terreno (primero pendientes suaves y tierra seca, tablones
sobre el agua); de ellos salen caminos secundarios; los edificios se alinean a lo largo de ambos,
con la puerta hacia el camino, sobre suelo nivelado a la altura de su piso, con aldeanos
en las casas. **Cerca** pone una valla, un seto, un muro bajo, una empalizada o
murallas a su alrededor (el menú de al lado), unos bloques por dentro del borde
de la selección, con una puerta donde la cruza un camino.

Sus temas son las aldeas propias del juego (llanuras, desierto, sabana, taiga,
nevado: cada barrio es una aldea ensamblada por el motor de jigsaw, ceñida a la
selección), o el pack de un constructor, añadido con **Añadir un pack…**: una carpeta de
schematics por tema y tipo con un pequeño manifiesto, descrita en
[Packs de aldeas](village-packs.md).

La aldea de un pack tiene más cosas: granjas con un campo de cultivos detrás, un
mercado de puestos alrededor de la plaza, un molino junto al agua o hacia el borde,
casas señoriales en terreno alto, y elementos decorativos: farolas y bancos a lo largo de los caminos,
paja y carros junto a las granjas, vallas alrededor de los campos. **Casas** inclina
la aldea hacia edificios pequeños o grandes, **Props** fija cuántos elementos decorativos hay,
y **Caminos** traza los caminos con los bloques del tema, tierra, grava, piedra (con
losas donde suben un bloque) o tablones.

La aldea se construye en seis etapas —el emplazamiento (sus plazas en terreno llano
y seco), los caminos, la cerca, las parcelas a lo largo de los caminos, los edificios, los
elementos decorativos—, cada una un paso propio, que el Village Generator del grafo de terreno mostrará
como nodos. Desde la línea de comandos, `massif-cli village` acepta los mismos
ajustes y más (`--houses`, `--size-bias`, `--road`, `--density`,
`--spread`, `--props`, `--fields`, `--mill`, `--enclosure` con uno de
`wooden-fence`, `spruce-fence`, `post-and-rail`, `hedge`, `flowering-hedge`,
`low-stone-wall`, `dry-stone-wall`, `stone-and-fence`, `palisade`,
`ramparts`). En el grafo de terreno, Village walls tiene el mismo **Estilo**, y
el Village Generator lo expone como **Wall style**.

## Bajo tierra {#underground}

Una Ciudad antigua, unas Cámaras de desafío o una fortaleza excavan sus propias salas: la
exportación escribe su aire sobre la roca. Las cuevas (Editar ▸ Cuevas…) mantienen su
agua y su lava a un bloque de ellas, para que no entre nada. No
aparecen en el mapa 2D, que muestra el terreno que tienen encima; su contorno sí,
mientras tienes en la mano la herramienta Estructuras.

## Comprobarlo en el juego {#checking-in-the-game}

`tools/minecraft_check.py --structures` exporta un mapa, arranca sobre él el servidor
propio del juego y hace que el juego confirme los bloques de las estructuras, que sus
cofres conservan sus tablas de botín y que el juego conoce esas tablas, que los
chilladores de la Ciudad antigua pueden invocar al Warden, y que los aldeanos llegaron
con ellas (ejecutar el servidor supone aceptar el EULA de Mojang).

```bash
tools/minecraft_check.py --world my.massif --version 1.21.11 --structures --accept-eula
```

## Desde la línea de comandos {#from-the-command-line}

```bash
massif-cli structure in.massif out.massif ancient_city 0 0 --seed 4
```

coloca una como lo hace la herramienta (`--y` para su altura, `--turn`, `--jar` para un
jar de tu elección, `--keep-land` para no allanar). `massif-cli
structure-checks` enumera lo que el juego debería encontrar de ellas.

## Para desarrolladores {#for-developers}

El motor es el crate `massif-structures`:

- `library` lee `data/<namespace>/worldgen/template_pool`, `structure`
  (o `structures` antes de 1.21), `processor_list`, `configured_feature`,
  `placed_feature` y las etiquetas de bloques del jar del juego y de los jars de los mods,
  ganando el archivo de un mod con la misma ruta.
- `jigsaw` ensambla como el `JigsawPlacement` del juego: el pool inicial y
  su jigsaw con nombre, la profundidad (`size`), `max_distance_from_center`, los jigsaws
  emparejados por nombre, destino y unión (rollable o aligned), las prioridades, los alias
  de pools, las habitaciones de espacio libre (la caja propia de cada pieza para las piezas unidas
  dentro de ella), las piezas rígidas a la altura de su jigsaw y las que se ajustan al terreno
  sobre el terreno, el truco de expansión de las aldeas, las tiradas con semilla.
- `processor` implementa `rule` (con `append_loot`, `append_static`,
  `clear`; pruebas de bloque, de estado, de etiqueta y aleatorias; pruebas lineales de posición),
  `block_rot`, `block_ignore`, `gravity`, `protected_blocks`, `capped`,
  `jigsaw_replacement`, `block_age`, `blackstone_replace` y
  `lava_submerged_block`; cualquier otro se señala como desconocido y deja los
  bloques como están.
- `build` coloca las piezas (los elementos de pool legacy dejan el terreno donde su
  plantilla tiene aire, como hacen los del juego), excava las piezas `beard_box`, tapia
  las `encapsulate`, allana bajo las `beard_thin`; `features` hace crecer
  árboles, montones, manchas y manchas de sculk a partir de los archivos de features del juego.
- `vanilla` es el catálogo de estructuras de un clic; el iglú, los naufragios
  y las ruinas oceánicas se ensamblan a partir de sus plantillas como lo hace el código
  del juego; `code` construye los templos, la cabaña de bruja y la fortaleza con
  código propio de Massif.

Una estructura colocada es una `massif_core::structures::Structure` en
`Dimension::structures`: sus bloques por sección de 16³, sus entidades de bloque y
sus entidades como NBT, las cajas de sus piezas. Tiene una sección propia en el
archivo `.massif` (`STRC`, `VSTR` en los puntos de guardado) y una pre-imagen en cada paso
del historial. La exportación estampa sus bloques después de los objetos, escribe sus
entidades de bloque en cada chunk, sus entidades en los archivos de entidades a partir de 1.17
(antes, en el chunk), y el bioma que trae como sustitución de las
celdas de bioma de 4³ del chunk.
