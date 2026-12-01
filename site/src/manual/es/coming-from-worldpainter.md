<!-- source: 6bd256e24eae55740c46985f2de1add1a23c999f -->
# Si vienes de WorldPainter {#coming-from-worldpainter}

[← Guía](guide.md)

Massif está hecho para tomar el relevo de WorldPainter: abre tus archivos `.world`
y tus archivos `.layer`, lee tus pinceles personalizados donde están y ejecuta
tus scripts. La mayoría de las herramientas de WorldPainter están aquí con el mismo nombre o
uno parecido. Esta página dice dónde está cada una.

## Empezar como en WorldPainter {#start-as-in-worldpainter}

La primera vez que se inicia, Massif pregunta **¿Vienes de WorldPainter?**

- **Sí, como en WorldPainter** abre el espacio de trabajo **WorldPainter**.
  El mapa 2D ocupa el centro en grande, las herramientas están a la izquierda
  (con Ajustes de herramienta y Ajustes del pincel debajo), y Terreno, Capas
  y Pinceles están a la derecha. También cambia los atajos de teclado a los
  de WorldPainter. En cuanto hay un mapa abierto, una breve visita de ocho pasos muestra
  dónde están tus herramientas.
- **No, ambos son nuevos para mí** mantiene la disposición propia de Massif y su visita.

Puedes cambiar cualquiera de las dos elecciones en cualquier momento:

- la pestaña **WorldPainter**, al final de los espacios de trabajo del lado Mundo,
  muestra el espacio de trabajo;
- **Ajustes ▸ Teclado ▸ WorldPainter** establece los atajos;
- **Ayuda ▸ ¿Dónde están mis herramientas de WorldPainter?** vuelve a mostrar la visita.

Las fichas de las herramientas también dicen cómo llama WorldPainter a cada herramienta («In
WorldPainter: Height, Raise Mountain, Raise Pyramid»).

No se quita nada. La vista 3D y el grafo de nodos siguen a un clic:
elígelos como editor de una zona, o cambia al lado **Terreno** arriba
a la izquierda.

## Dónde está cada cosa {#where-each-thing-is}

| WorldPainter | Massif | Dónde |
|---|---|---|
| Open a `.world` | **Abrir…** (`⌘O`) o **Importar mundo de WorldPainter…** | Menú Archivo, barra superior, pantalla de inicio. El `.world` solo se lee: guarda tu trabajo como `.massif` |
| New World | **Mundo nuevo…** (`⌘N`) | Menú Archivo, pantalla de inicio |
| Import ▸ Height map | **Mundo nuevo desde un mapa de alturas…** | Menú Archivo, pantalla de inicio |
| Import ▸ Existing Minecraft map | **Importar mundo de Minecraft…**: ver [Importar un mundo de Minecraft](import-minecraft.md) | Menú Archivo, pantalla de inicio |
| Height (`⌥H`), Raise Mountain (`⌥M`), Raise Pyramid | **Subir / Bajar**; el pincel da la forma | Herramientas ▸ Esculpir terreno; formas en Pinceles |
| Smooth (`⌥S`), Flatten (`⌥A`) | **Suavizar**, **Aplanar** | Herramientas ▸ Esculpir terreno |
| Path | **Carretera** | Herramientas ▸ Esculpir terreno |
| Pencil (`⌥P`), Spray Paint (`⌥R`) con un terreno | **Pintar terreno** | Herramientas ▸ Pintar; el terreno en el panel Terreno, cada bloque en Bloques |
| Fill | Selecciona la zona y luego píntala; o **Pintura auto** para todo el mapa según reglas | Herramientas ▸ Seleccionar, menú Editar |
| Paint a biome; Automatic Biomes | **Pintar bioma**; **Bioma auto** | Herramientas ▸ Pintar; panel Biomas |
| La paleta Layers (Frost, árboles, plantas, Resources…) | El panel **Capas** y las herramientas de Decoración: Cubierta del suelo, Objetos, Tamaños de árboles, Bolsas subterráneas, Capa combinada | A la derecha del espacio de trabajo WorldPainter |
| Custom layers, Import layer (`.layer`) | **Importar capa de WorldPainter…** | Arriba del panel Capas |
| Terrenos y materiales personalizados | Cada bloque del juego y de tus mods; paletas de bloques; los ajustes de un terreno (Ruido, Manchas, Capas) | Panel Bloques; panel Terreno ▸ clic derecho ▸ Ajustes…; Ajustes para los mods |
| Brushes, carpeta de pinceles personalizados | **Pinceles**, **Pinceles propios** (las carpetas de pinceles de WorldPainter se leen donde están) | Panel Pinceles |
| Intensidad del pincel `1`–`0`, rotación `⌥3` `⌥4` `⌥9` | Las mismas teclas | Ajustes del pincel |
| Flood (`⌥F`) | **Inundar** | Herramientas ▸ Agua |
| Sponge | **Inundar** con `Shift` y el botón derecho, o el botón derecho del **Pincel de agua** | Herramientas ▸ Agua |
| Capa River | **Río**, y **Editar ▸ Todo el mapa ▸ Ríos** | Herramientas ▸ Agua, menú Editar |
| Select, Select with Brush | **Rectangle**, **Ellipse**, **Lasso** y **Pincel de selección**; `⌘A`, `⌘D` | Herramientas ▸ Seleccionar, menú Editar |
| Text, Annotations | **Anotaciones** | Herramientas ▸ Pintar |
| Capas Caverns, Chasms, Tunnel | **Cuevas…**, y niveles | Menú Editar, panel Niveles |
| Global Operations | **Todo el mapa** | Menú Editar |
| Propiedades del mundo y de la dimensión | Nombre, semilla, nivel del mar y tamaño | Panel Info |
| 3D View | Los editores **Vista 3D** y **Esculpir 3D** | Espacios de trabajo 3D y Esculpir 3D |
| Export (`⌘E`) | **Exportar a Minecraft…** | Menú Archivo, barra superior |
| Export ▸ Height map | **Exportar mapa de alturas…** | Menú Archivo |
| Scripts | **Run Script…**: los `.js` de WorldPainter tal cual, o el Lua de Massif | Menú Archivo ([Scripts si vienes de WorldPainter](coming-from-worldpainter-scripts.md)) |
| Undo `⌘Z`, Redo `⌘Y`, zoom `⌘+` `⌘−` `⌘0`, luz `R` `L` | Las mismas teclas con los atajos de WorldPainter | Ajustes ▸ Teclado |

En Windows y Linux, `⌘` es `Ctrl` y `⌥` es `Alt`.

## En qué se convierten tus capas {#what-your-layers-become}

Un `.world` mantiene separados sus terrenos y sus capas, como hace WorldPainter.
Tus terrenos, incluidos los personalizados, siguen siendo los terrenos del mapa, y cada capa
se convierte en una capa del panel Capas, pintada donde estaba:

- **Las cubiertas del suelo personalizadas** (un bloque de agua, capas de nieve, las capas de
  hierba de Conquest Reforged…) se convierten en cubiertas del suelo de sus bloques, tan altas como
  gruesas son. Una que ocupa el lugar de la parte superior de la tierra descansa sobre el
  suelo rebajado bajo ella. Una cubierta con **Smooth** en WorldPainter se
  exporta como lo hace WorldPainter: su grosor sobre la altura precisa del suelo,
  sus bloques de capas terminando en los octavos de esa altura (los demás
  bloques de su mezcla quedan enteros), así que las pendientes son rampas en lugar de escalones.
- **Cada capa de un bloque se queda en él**, con su propia intensidad, como
  las conserva WorldPainter: un bloque con un bosque al 50 %, arbustos al 15 %
  y tres cubiertas del suelo los conserva todos. Las cubiertas se superponen como
  las pone WorldPainter (las cubiertas del suelo personalizadas sobre el suelo, las plantas sobre
  ellas, la escarcha encima de todo), y la exportación hace crecer cada una por turno; cada
  capa de árboles pone sus árboles aclarados según su intensidad allí. El panel Info
  las enumera todas; borrar una deja las demás, y pintar una
  capa sobre el bloque sustituye todas las de esa ranura.
- **Las coberturas de capas** —cubiertas del suelo cuyos bloques son las capas de un
  bloque (`conquest:grass_block_layer[layers=3]`, capas de nieve, cubiertas que mezclan
  varias de ellas)— se convierten en suelo al importar el mundo.
  Antes de leer el mundo, la importación pregunta por los mods que usa (la
  versión del juego, los jar de los mods o la instancia de un modpack, que recuerda para
  la próxima vez), con **Convertir las coberturas de capas en suelo** (activado) y
  **Suavizar terreno** (activado, y siempre con el primero): el mapa se abre con
  sus coberturas de capas ya convertidas en suelo. Si se dejan desactivados, aparecen primero
  en el informe de importación, marcadas, se lea o no Conquest Reforged en
  el panel Bloques (los bloques propios del mapa son conocidos). **Convertirlas en
  suelo** convierte las
  que dejes marcadas en la propia tierra: las capas de la cobertura ocupan el lugar
  de la parte superior de la tierra, digan lo que digan los `layers` de sus bloques, y el suelo
  conserva su altura precisa, y su parte superior pasa a ser
  el bloque completo del que son capas, según dicen las recetas y los nombres de los mods
  (las losas por octavos de Conquest, `*_slab[layers=N]`, también cuentan) (su terreno
  se queda cuando su parte superior ya tiene todos los bloques de la cobertura). Una cobertura de las
  capas de varios bloques forma un terreno de esos bloques, mezclados según los
  pesos de la cobertura, sobre los estratos del terreno sobre el que más descansa: un
  terreno por cobertura, nunca uno por cada cobertura y terreno sobre el que descansa ni uno
  por bloque. Donde se pusieron dos coberturas de capas sobre los mismos bloques, la
  última puesta forma el suelo, como en WorldPainter, y ninguna queda
  a su lado. Las capas o losas de hojas, ramas y madera (las
  `dead_cypress_leaves_slab` caídas en un sotobosque) descansan sobre el suelo: su
  cobertura sigue siendo una cobertura. Suavizar terreno pone entonces capas en todo el
  mapa, también en el suelo sin cobertura (medias losas sobre un bloque que no tiene
  capas, como la terracota verde de las pendientes empinadas), para que el suelo que tenía cobertura y
  el que no la tenía se junten a nivel, sin una costura de un bloque de alto donde
  terminaba la cobertura (WorldPainter pone la cobertura sobre el suelo, un bloque más alta
  que el suelo de al lado); el mapa, la vista 3D, los
  pinceles y el suavizado lo siguen. Se deshace en un solo paso. Las capas de
  un bloque que no tiene bloque completo propio (`grass_and_sand_layer`) usan
  ocho de ellas como bloque completo; los demás bloques de una mezcla (piedrecitas)
  siguen siendo una cobertura, y las plantas o la escarcha pintadas sobre las capas se quedan. **Editar ▸
  Coberturas de capas a suelo…** hace lo mismo en cualquier momento.
- **Los bosques, las capas de paquetes de árboles y las capas de objetos personalizadas** se convierten en capas de
  árboles y de objetos con más o menos tantos árboles como pone la exportación de WorldPainter:
  la importación reproduce la colocación de WorldPainter con las formas propias de tus objetos
  y fija la separación y la densidad que coinciden, en cada intensidad que
  pintaste.
- **Las capas de plantas, Escarcha, Lava, Void, Anotaciones, bolsas, capas
  combinadas, cuevas, túneles y River** llegan como se describe en
  [Capas](layers.md).

Tus **imágenes superpuestas** (View ▸ Overlays) se convierten en imágenes de referencia, en el
mismo lugar, escala y opacidad. Sus archivos se buscan donde WorldPainter
los tenía, y luego por nombre junto al `.world`; una que no se encuentra conserva su lugar,
y **Buscar su archivo…** en sus ajustes la vuelve a enlazar.

**Los biomas personalizados** entran como biomas del mapa, pintados donde estaban
y exportados por sus nombres, que son sus ids
(`terralith:alpine_highlands`): el juego los muestra con el paquete de datos o el
mod que los define. Uno con otro nombre conserva su nombre, y su id se forma a partir
de él. Haz clic derecho en un bioma del mapa en el panel Biomas para renombrarlo o
ajustar sus colores (en el mapa, y los de la hierba y las hojas en la vista 3D y
Color real). **Las capas de anotaciones personalizadas** se convierten en capas de anotaciones del
mapa, con su nombre y su color, cada una una capa propia que se superpone a las
demás como en WorldPainter (un bloque marcado por tres conserva las tres), en la
paleta de WorldPainter en la que estaban ordenadas, cada una mostrada u ocultada por separado.
Lo mismo ocurre con las capas configuradas para no exportarse (marcadores): se convierten en
capas de anotaciones con su nombre, que tampoco se exportan nunca. Cada capa personalizada conserva el color con que la muestra
WorldPainter (en el mapa y en el panel Capas), y una cubierta del suelo, su opacidad.

El informe de importación enumera cualquier capa que no se haya trasladado, y cualquier
imagen superpuesta no encontrada. Se guarda con el mapa: **Archivo ▸ Informe de
importación…** lo vuelve a mostrar, incluidas sus coberturas de capas.

## Lo que añade Massif {#what-massif-adds}

- **Una vista 3D** del mundo tal como estará en el juego, redibujada mientras
  pintas, y **Esculpir 3D** para construir, excavar y caminar por él.
- **El lado Terreno**: un grafo de nodos que hace crecer el relieve y lo erosiona,
  y luego lo envía al mapa ([Grafos de terreno](terrain-graphs.md)).
- **Suavizar terreno**: losas, escaleras y capas sobre la tierra
  (**Editar ▸ Suavizar terreno…**).
- **Scripts en Lua** con la API propia de Massif, junto a los de WorldPainter
  ([Scripts](scripting.md)).
- Espacios de trabajo que organizas tú mismo, puntos de guardado, una comprobación de supervivencia del
  mapa, el relieve de lugares reales y más: ver la [Guía](guide.md).
