<!-- source: 0dc1d59a35676fabee53d174a999262557c8a19f -->
# Grafos de terreno {#terrain-graphs}

[← Volver al README](../README.md)

El lado **Terreno** de Massif crea paisajes a partir de nodos, en el espíritu de Gaea y World Machine: formas, erosión, ríos, clima, cuevas y aldeas conectados en un grafo, vistos iluminados en un visor y luego escritos en el mapa. Cambia a él arriba a la izquierda de la ventana.

Su espacio de trabajo **Generador** contiene el **Generador de terreno** de la 1.2, cuatro paneles que funcionan juntos: la **Biblioteca de nodos**, el **Visor del generador**, el **Grafo del generador** y **Propiedades del nodo**. Las primeras páginas de abajo tratan de él. Un grafo también puede escribirse como texto, en [MassifScript](massifscript.md).

El Generador de terreno es el único generador de Massif. Un mapa hecho con el generador de versiones anteriores, el grafo clásico, se abre con ese grafo convertido al del Generador de terreno, nodo por nodo (consulta [Grafos de versiones anteriores](#graphs-of-earlier-versions)).

Todos los nodos y todos los ajustes aparecen en [terrain-nodes.md](terrain-nodes.md).

## El Generador de terreno {#the-terrain-generator}

El lado Terreno se abre en el espacio de trabajo **Generador**, con sus paneles marcados como **Experimental** mientras el generador encuentra su camino. Los ejemplos y las plantillas de la pantalla de inicio se abren ahí, con su grafo y su vista previa, y el lado Mundo solo cuando vas a él (Aplicar, o el selector de lado).

[![Generador anotado con una vista previa alpina sobre los nodos de terreno conectados.](assets/workspaces/terrain-generator.webp)](assets/workspaces/terrain-generator.webp)

Sigue las conexiones bajo la vista previa para ver cómo contribuye cada nodo al terreno alpino. [Ver a tamaño completo](assets/workspaces/terrain-generator.webp).

Los cuatro paneles están dispuestos como uno solo y, como todos los paneles de Massif, cada uno puede moverse, intercambiarse, ponerse en pestañas, sacarse a una ventana propia o cerrarse, y volver a elegirse desde el selector de paneles de cualquier área, en su sección **Terreno**:

- **Biblioteca de nodos**, a la izquierda: los nodos del generador por categoría, para buscarlos y añadirlos. Un nodo en el que haces clic aparece en el centro de la vista del grafo; si lo arrastras, donde lo sueltas. Los compuestos aparecen en **Compuestos**.
- **Visor del generador**, arriba en el centro: el terreno del nodo seleccionado, o el del Map Output, iluminado, en 2D o 3D, con **En directo** y **Aplicar al mapa** (consulta [El Visor del generador](#the-generator-viewer)).
- **Grafo del generador**, debajo: los nodos y sus cables, con el panel **Script** (MassifScript) y una línea de estado al pie: qué se está calculando, cuánto tardó la última imagen, la tarjeta gráfica, la caché (consulta [El grafo del generador](#the-generator-graph)).
- **Propiedades del nodo**, a la derecha: los ajustes del nodo seleccionado, o los del propio grafo cuando no hay ningún nodo seleccionado (consulta [Ajustes de los nodos](#node-settings)).

Funcionan juntos estén donde estén: seleccionar un nodo en el grafo muestra sus ajustes y su terreno, y deshacer sobre cualquiera de ellos deshace el último cambio del grafo. El grafo se guarda con el mundo.

![El espacio de trabajo Generador del lado Terreno: Biblioteca de nodos, Visor, Grafo y Propiedades del nodo, con el compuesto Alpine Range seleccionado](images/generator-workspace.png)

### Qué crea un grafo {#what-a-graph-makes}

Un grafo termina en un **Map Output**, como el Material Output de Blender: un único nodo con una entrada para cada cosa que el mapa puede recibir: Altura, Agua, Albedo (el color del suelo), Terreno, Bioma, Temperatura y Humedad, Vegetation, Cuevas, cuatro capas de roca (con sus colores) y cualquier máscara (`mask.snow`, `mask.flow`, `mask.<name>`). Cada entrada es opcional y dice qué la sustituye si se deja vacía. Los conectores tienen tipos, en colores: alturas, máscaras (de 0 a 1), colores, vectores (viento), terrenos y biomas; una altura y una máscara se alimentan entre sí, un color alimenta un número por su luminosidad, y un número, un color como un gris.

### Nodos {#nodes}

Formas de las que se compone un mapa de montaña (cordilleras a lo largo de una cresta dibujada, picos colocados a mano, macizos alpinos y redondeados, volcanes, mesetas, cañones, valles glaciares, escarpes de falla, dunas, karst, cráteres, islas, archipiélagos a lo largo de una cadena, costas), ajustes (niveles, curvas, terrazas, estratos, pliegues, deformaciones, afilado, transformaciones), simulaciones (erosión térmica y fluvial, flujo de agua), clima (temperatura, viento, lluvia con sombras pluviométricas, humedad, los biomas del juego), máscaras de lo que es el relieve (pendiente, altura, curvatura, orientación, luz solar, apertura, nieve, humedad, distancia), colores (degradados tomados de la naturaleza, mezclas) y terrenos (capas por máscaras). Las posiciones son fracciones del terreno; las distancias y alturas, bloques. Todos los nodos y ajustes aparecen en [terrain-nodes.md](terrain-nodes.md).

### Primitivas ligeras, Transformar y Combinar {#light-primitives-transform-and-combine}

Como en Gaea, un paisaje puede construirse a partir de unas pocas piezas ligeras en lugar de un nodo pesado. **Montaña** crea una montaña en el centro del terreno a partir de seis ajustes: **Escala** (su anchura en la base), **Altura**, **Estilo** (Básicos, Erosionado, Old, Alpino, Estratos), **Bulk** (de Bajo, un pico esbelto, a Alto, un macizo), **Reduce details** (deja el relieve más fino a la erosión y acelera la vista previa) y **Semilla**. Cuesta aproximadamente la mitad que Alpine mountains (10,5 frente a 23,4 ms por tesela de 256² a detalle completo en un núcleo). **Transformar** mueve, gira, escala, estira y deforma un relieve, a detalle completo, tesela a tesela (su primera versión trabajaba a la resolución de las simulaciones y se mantiene para los grafos hechos con ella). **Combinar** reúne cualquier número de relieves: conecta **In 1** y aparece un **In 2** vacío, y así sucesivamente; cada entrada después de la primera tiene una **Máscara** propia, y se combinan en el orden de sus números mediante un modo (Fundir, Añadir, Restar, Máx, Mín, Multiplicar, Media, Diferencia, Trama, Superponer, Power) y una **Fuerza**. En MassifScript las entradas se dan en orden, `Mixer(a, b, c, mode: "max")`, y una máscara por su nombre entre comillas invertidas (`` `mask.2`: m ``); en el JSON de un grafo son `in.1`, `in.2`… y `mask.2`, `mask.3`….

**Fundir**, **Mezclar colores**, **Terrain layers**, **Merge cave layers** y **Combine volumes** crecen de la misma manera desde la 1.3: Fundir recibe **A**, **B**, **C** y siguientes, y aparece una nueva entrada vacía en cuanto se conecta la última, de modo que un solo Fundir · Máx sustituye a una cadena de ellos. Cada entrada después de A tiene su propia máscara y, en los ajustes del nodo bajo **Por entrada**, su propio modo (el Modo del nodo, salvo que se elija otro): B sumada, C tomada por Máx, D restada, en un solo nodo. Mezclar colores superpone cualquier número de coloraciones, cada una con su máscara y su modo; Terrain layers recibe tantas capas como haga falta (Layer 1, Layer 2…), cada una con su terreno bajo Por entrada; Merge cave layers y Combine volumes reciben cualquier número de entradas, y un volumen con una operación propia si se pide. Los grafos hechos antes conservan sus nodos como eran (Fundir con A, B y Máscara, Terrain layers con seis capas): se cargan y calculan sin cambios, y los nodos nuevos son las nuevas versiones. En el JSON de un grafo las entradas son `in.1`, `in.2`… (`layer.1`… para Terrain layers) y el ajuste de una entrada se escribe tras su número: `"mode.3": "subtract"`, `"terrain.2": "Sand"`.

### Erosión {#erosion}

**Erosión** (en la familia Simular, una nueva versión de Stream erosion) convierte bultos en cordilleras drenadas por valles reales. El agua se reúne en ríos que excavan su cauce por potencia fluvial (cuanta más agua y más pendiente, más hondo), transportan lo que excavan y lo depositan donde se frenan, mientras las laderas entre ellos se deslizan y retroceden hasta el ángulo de talud. Trabaja de lo grueso a lo fino sobre todo el terreno, de modo que un río continúa de un valle al siguiente, y aplicar ventana a ventana da lo mismo que una sola aplicación: no hay costuras. Sus ajustes son los de Gaea: **Duration** (cuánto tiempo se ha erosionado el terreno), **Downcutting** (valles hondos y estrechos y crestas afiladas, o valles anchos y colinas redondeadas), **Erosion scale** (lo anchos que son los valles más pequeños; más ancho trabaja más grueso y más rápido), **Sediment removal** (0 rellena el fondo de los valles y extiende abanicos, 1 lo evacúa todo), **Rock softness**, **Base level** (no se excava nada por debajo de él, ni por debajo del mar), con **Talus angle**, **Pasos** y **Semilla** más abajo. Las máscaras **Hardness** y **Rainfall** varían la roca y la lluvia; sus máscaras **Caudal**, **Wear**, **Sedimentación** y **Sediment** colorean ríos, cárcavas y aluviones. Es unas cien veces más rápida que Stream erosion: 46, 148 y 660 ms para una simulación de 512², 1024² y 2048² muestras, frente a 3,0, 15,4 y 83 s. El mismo grafo da el mismo resultado en cualquier máquina. Los grafos hechos con Stream erosion la conservan (`Erosion@1` en MassifScript), y el compuesto **Alpine Range** usa ahora Erosión (su versión 2: Erosión y Downcutting expuestos, una salida Sedimentación).

La versión 3 de Erosión hace que los grandes valles serpenteen como lo hacen los ríos. El drenaje se sigue calculando de lo grueso a lo fino, pero el cambio de cada nivel se lleva al más fino mediante una deformación suave de alrededor de una muestra gruesa, de modo que los valles ya no discurren en línea recta a lo largo de las ocho direcciones de la cuadrícula gruesa; las deformaciones de todos los niveles se suman en meandros a todas las escalas. Cuesta aproximadamente una quinta parte más (0,69 s en lugar de 0,47 s en un relieve de 2048²). Los grafos hechos antes conservan la versión 2 (`Erosion@2`).

### Erosión fina: Microerosión, Desprendimiento, Valles glaciares {#fine-erosion-micro-erosion-rock-slide-glacial-valleys}

Tres nodos de la familia Simular terminan un relieve que Erosión ha modelado, como lo deja la erosión de Gaea, a la resolución completa de la simulación:

- **Microerosión** excava la textura fina: en cada ladera la lluvia se reúne en regueros que bajan uno junto a otro, se unen y abren cárcavas, y lo que desgastan se asienta donde la pendiente se suaviza. Deja los grandes valles como están. **Escala** es la separación entre las cárcavas, **Fuerza** lo hondo que excavan, **Detritos** cuánto de lo que excavan queda al pie de las laderas; **Hardness** mantiene lisa la roca y **Máscara** indica dónde actúa. Sus máscaras **Cárcavas** y **Detritos** los colorean.
- **Desprendimiento** crea paredes desnudas sobre pedreras: las laderas más empinadas que **Ángulo de acantilado** sueltan roca, más por sus vaguadas (canales) que por sus aristas; la roca cae mientras el suelo es más empinado que **Talus angle**, y luego se acumula en faldas y conos con ese ángulo, enterrando el pie de las paredes. **Cantidad** es cuánto retroceden las paredes, **Arrastre fluvial** cuánto de lo que cae en un arroyo se lleva. Sus máscaras **Pedrera** y **Roca** colorean la grava y la piedra.
- **Valles glaciares** convierte los valles en V que excavan los ríos en las artesas en U que dejan los glaciares, de una vez en lugar de simular el hielo (**Glaciares** lo hace, lentamente): todo valle que drena al menos **Glaciar más pequeño** se rebaja hasta **Profundidad** bloques y se ensancha alrededor de su eje, con un fondo de hasta **Ancho** bloques y paredes que suben con **Ángulo de las paredes**; donde se encuentran las artesas gana la más baja, de modo que los espolones quedan cortados, los valles laterales quedan colgados sobre el principal y los fondos son llanos, bajo el mar como fiordos. **Línea de nieve** limita el hielo a los valles altos.

Úsalos en este orden después de Erosión: Valles glaciares, Microerosión, Desprendimiento. El compuesto **Macizo erosionado** los encadena en un macizo que se lee como un todo: una cumbre principal con sus crestas (tres montañas y un ruido ancho con crestas), una primera Erosión a gran escala que excava unos pocos grandes valles sinuosos entre ellas, una segunda a escala fina para los espolones y los valles laterales, y luego los tres nodos. Se crea entero a 2048 × 2048 bloques, una muestra por bloque, en 6,2 s en un M4 (el mejor de tres). La versión 3 del compuesto **Alpine Range** también los añade, con Glaciares y Cárcavas expuestos; los mapas hechos antes conservan la versión 2.

### SatMap {#satmap}

**SatMap** (en la familia Color) colorea el suelo como lo hacen las imágenes de satélite de montañas, en un solo nodo. Conecta el relieve a Altura, y las salidas **Caudal**, **Wear** y **Sedimentación** de un nodo Erosión a las entradas del mismo nombre: los colores siguen entonces sus cárcavas y abanicos. Una paleta da dos degradados sobre la altura, el del suelo (tierra, hierba, nieve) y el de la roca, y dos colores, el del sedimento y el de las cárcavas. Las laderas más empinadas que **Roca desde** toman los colores de la roca, del todo a **Rock at**, con su borde deshilachado por **Variación** para que la hierba se agarre a algunas repisas y la roca asome en algunos prados. Las hondonadas se oscurecen hacia el color de las cárcavas y las crestas se aclaran (**Cavity**, sobre **Cavity size**), los caminos del agua se oscurecen en las laderas y solo débilmente en el llano (**Caudal**), el suelo desgastado muestra roca (**Wear**), los depósitos toman el color del sedimento (**Sedimentación**), la **Pedrera** de un Desprendimiento, una roca rota más clara, y sus paredes desnudas (**Acantilados**), los colores de la roca. **Detalle** oscurece y aclara los regueros y aristas más finos, de uno o dos bloques de ancho; **Tones** da a la roca estratos y un grano fino, y a los colores manchas más cálidas y más frías. Alimentados por Microerosión y Desprendimiento, cuyas máscaras se crean a la resolución completa de la simulación, los colores siguen cada cárcava.
**Auto** reparte la paleta del suelo más bajo al más alto del relieve; desactívalo para dar **Bajo** y **Alto** en bloques. **Shift** sube o baja todos los colores por las laderas: la nieve más abajo, la hierba más arriba.

Las paletas son Alpino (valles verdes, prados oliva y marrones, roca gris, nieve), Olive ridge (hierba oliva en las pendientes suaves, roca gris en las empinadas), Ochre (suelo ocre seco, roca marrón oscura), Desierto, Badlands (franjas de roca roja, naranja y crema), Tierras altas, Tundra, Volcánico, Piedra y Tropical. **Personalizado** usa los degradados **Suelo** y **Roca** y los colores **Sediment** y **Gully** de Avanzado, para crear una paleta propia.

Alimenta el **Albedo** del Map Output con su Color: el Visor del generador lo muestra iluminado, y Aplicar pinta cada columna con el bloque más parecido a su color (de la paleta **Albedo blocks** del Map Output) cuando Terreno se deja vacía. Su salida **Roca** es una máscara de dónde se ven los colores de la roca, para poner Piedra o Grava mediante **Terrain layers** en su lugar. Colorear un mapa de 2048 × 2048 bloques tarda unos 140 ms.

Cuando la Resolución del Visor del generador es más fina que la Resolución de simulación del grafo, sus simulaciones se ejecutan a la del visor (hasta el tamaño del terreno): una erosión hecha con la mitad de muestras y estirada difuminaría el relieve que muestra.

### Tierra de cañones {#canyon-lands}

El compuesto **Tierra de cañones** excava cañones como los excava el agua, donde el nodo Cañón dibuja uno: a una meseta que desciende suavemente hacia donde salen sus ríos se le da un cauce tenue (el nodo Cañón, de unos pocos bloques de hondo, a lo largo del **Trazado** dibujado o como una red con una **Separación** dada), luego Erosión con un downcutting alto excava las gargantas y sus cañones laterales, Microerosión da textura a las mesas, Erosión térmica con **Estratos** deja los estratos duros en pie como acantilados sobre bancales de los blandos, y Desprendimiento amontona pedreras al pie de los acantilados. Sus salidas dan los cañones, el talud, las pedreras y la roca desnuda como máscaras. Un mapa de 2048 × 2048 bloques se crea en unos 5 s. En el banco de relieves queda a 0,32 del Gran Cañón (drenaje 0,03, crestas 0,03), donde el nodo Cañón solo queda a 1,39.

### El banco de relieves {#the-relief-bench}

`tools/relief_bench.sh fetch` descarga una vez cinco formas de relieve reales (teselas de elevación Copernicus GLO-30, 168 MB, fuera del repositorio: los Alpes berneses, el Monte Perdido, el Gran Cañón, la meseta de los Apalaches y el Pico en las Azores); `tools/relief_bench.sh run` compara cada una con los nodos de Massif en un terreno igual de ancho (16,4 km), con sus alturas llevadas al mismo rango: la distribución de pendientes, la curva hipsométrica, las densidades de drenaje y de crestas y la curvatura del fondo de los valles, con una distancia de 0 (igual) a 1 (lejos) para cada una, y un tablero de sombreados uno junto a otro (`relief-bench.md`, `relief-bench.png`). Las medidas están en `massif_terrain::bench`, para que el trabajo sobre la erosión y las formas se juzgue con números.

### Subsuelo {#underground}

Un nodo **Cave layer** es una de las capas de cuevas del mapa creada por el grafo (cámaras, túneles, fideos y barrancos con sus densidades, tamaños y alturas, el techo, las entradas en superficie, los acuíferos sellados y el suelo de lava), y su máscara indica dónde van sus cuevas; un nodo **Cave biome** pinta cuevas frondosas, cuevas de espeleotemas o la oscuridad profunda entre dos alturas donde indica una máscara. **Merge cave layers** toma la más fuerte de dos o, con **Both**, apila biomas de cueva a sus propias alturas en las mismas columnas. El compuesto **Cave System** los reúne sobre un relieve: las cuevas del juego, cuevas frondosas bajo el suelo húmedo, la oscuridad profunda muy por debajo de las montañas, cuevas de espeleotemas entre medias, con sus densidades, profundidades, agua y lava y biomas como ajustes; ábrelo para cambiar sus reglas. Van a las entradas **Cuevas** y **Cave biomes** del Map Output: Aplicar añade o actualiza la propia capa de cuevas del grafo (marcada como del grafo, eliminada cuando se elimina su nodo), deja las capas pintadas a mano donde el grafo no pone cuevas, y las cuevas se excavan, sellan y decoran al exportar igual que las pintadas.
Los **volúmenes** sirven para lo que las capas de cuevas no pueden hacer: un **Tube** a lo largo de una línea dibujada o de las splines de un río o un camino, una **Sphere** (una sala, o una en cada punto que coloca Dispersar), una **Box**, **Cave noise** (las cuevas de ruido del juego como volumen), un **Noise volume**, combinados con **Combine volumes** (unión, resta, intersección, con una costura suave), rugosos con **Shape volume** y limitados a una franja de alturas, una máscara o bajo el suelo con **Limit volume**. La entrada **Volume carve** del Map Output recorta su volumen del suelo, y **Volume add** llena su volumen de roca: Aplicar los escribe en los bloques esculpidos del mapa, solo donde llega el volumen.

### Ejemplos {#examples}

Cinco grafos para empezar: una cadena alpina con un valle glaciar, acantilados de creta sobre calas, mesetas desérticas sobre dunas, un archipiélago volcánico y un cañón en una meseta alta.

### Grafos de versiones anteriores {#graphs-of-earlier-versions}

Un mapa hecho con el grafo clásico, el generador de Massif antes del Generador de terreno, se abre con ese grafo convertido: cada nodo se convierte en el nodo (o los pocos nodos) que hacen lo mismo, con sus ajustes, conexiones, posición y semilla, y el Map Output toma lo que tomaban sus salidas. Lo que el Generador de terreno no tiene como nodo propio (islas flotantes, salientes, placas tectónicas, la Erosión clásica, ríos, lagos, el mar, Color auto) se convierte en un nodo marcado 1.2, que ejecuta el código antiguo, así que crea el mismo terreno. Los nodos de aritmética simple (Constante, Niveles, Limitar, Combinar, Fundir, Normalizar y similares) también crean las mismas alturas. Los ruidos son los propios del Generador de terreno, así que los nodos basados en ruido (Ruido, Celdas, Montaña, Cordillera, Volcán, Cráteres, Dunas, Cañón, Mesas, Isla, Deformar, Gradient colours y similares) conservan su forma, tamaño y ajustes, pero no sus patrones exactos: una cordillera convertida de 71 a 144 bloques se eleva de 72 a 161 bloques, con su altura media a menos de dos bloques.

Un mapa que ya tiene un grafo propio del Generador de terreno lo conserva para controlar el mapa: los nodos convertidos se añaden debajo, sin conectar, en un marco titulado **From the classic graph**, con su propio Map Output, que no es el activo. Conéctalos al grafo, o haz que su Map Output sea el activo, para usarlos. Al abrir el mapa, un aviso indica cuántos nodos se convirtieron y cuáles son parecidos en lugar de iguales. Al guardarlo, el mapa conserva solo el grafo del Generador de terreno; los archivos antiguos siguen abriéndose.

### Para modelos y scripts {#for-models-and-scripts}

Un grafo es un documento JSON legible (nodos con nombre, entradas que nombran lo que las alimenta). [terrain-graph.schema.json](terrain-graph.schema.json) es su JSON Schema y [terrain-nodes.md](terrain-nodes.md) su catálogo, ambos escritos a partir del propio generador. Desde la línea de comandos: `massif-cli terrain validate` señala cada error por su ruta y el nombre que probablemente se quería decir; `terrain patch` aplica ediciones paso a paso (add, set, link, unlink, remove, rename) o un JSON Patch; `terrain render` dibuja un grafo; `terrain migrate` imprime el grafo de un mundo, migrado; `terrain build` construye un grafo en un mundo.

## El grafo del generador {#the-generator-graph}

- **Añadir un nodo**: haz clic derecho en el grafo, pulsa **Shift A** (o Tab fuera de un compuesto), o usa el **+** de arriba a la derecha del grafo, y escribe unas letras de su nombre: el principio de una palabra (`therm` encuentra Erosión térmica), o sus letras en orden (`mtnrange` encuentra Cordillera). Las flechas eligen y Enter lo añade. Un nodo también puede añadirse haciendo clic en él o arrastrándolo desde la Biblioteca.
- **Selecciona** un nodo haciendo clic en él (Shift o ⌘ lo añade a la selección), o arrastra un recuadro alrededor de los nodos sobre el grafo vacío. Arrastra un nodo para moverlo con el resto de la selección; al soltarlo, se ajusta a la cuadrícula (el imán de arriba a la derecha del grafo coloca los nodos libremente).
- **Ver** un nodo en el visor: pulsa **V**, o haz doble clic en él (un compuesto se abre en su lugar). El ojo en un nodo indica que es el que se está viendo. Si no se ve ninguno, el visor muestra el Map Output activo.
- **Nombrar** un nodo: el ajuste **Nombre** le da un nombre que mostrar. Su id, con el que lo nombran los cables y los scripts, nunca cambia.
- **Omitir** un nodo (**M**, como el mute de Blender, o su menú): queda fuera, y lo que alimenta toma su primera entrada en su lugar. Se muestra atenuado y tachado, con la miniatura de lo que pasa a través de él.
- **Plegar** un nodo hasta su título con el chevrón de su izquierda, o con **H**.
- **Copiar y pegar** nodos (⌘C, ⌘V): pasan por el portapapeles como JSON, con los cables que hay entre ellos, sus marcos y los compuestos de los que están hechos, de modo que también se pueden pegar en otro mundo. **⌘D** duplica junto a ellos; **Shift D** duplica y mueve las copias con el puntero.
- **Quitar y reconectar** (⌘X, como Ctrl X en Blender, o el menú de un nodo): los nodos seleccionados desaparecen, y lo que alimentaban se conecta a lo que los alimentaba, por su primera entrada conectada, cuando lo que transporta encaja.
- **Ordenar**: el botón de la cuadrícula dispone los nodos seleccionados (o todos) en columnas, desde sus fuentes hasta su salida; el menú de un nodo también alinea los bordes izquierdos o superiores de los nodos seleccionados, y los espacia de forma uniforme.
- **Zoom y desplazamiento**: la rueda del ratón o un pellizco hacen zoom alrededor del puntero, desde lo bastante lejos para ver un grafo grande entero hasta lo bastante cerca para leer cada palabra de un nodo; **⌘+** y **⌘−** también hacen zoom, y **⌘0** vuelve al tamaño completo. Dos dedos en un trackpad mueven la vista, como arrastrar con el botón central (o con Space pulsado). **F**, el botón de encuadre o un doble clic en el fondo vacío muestran el grafo entero.
- **Minimapa**: abajo a la izquierda cuando parte del grafo está fuera de la vista, con la parte visible recuadrada. Haz clic en él para ir allí y arrastra el recuadro para mover la vista; la rueda sobre él sigue haciendo zoom en el grafo.
- **Deshacer** y **Rehacer** (⌘Z, ⌘⇧Z) revierten los cambios del grafo mientras el puntero está sobre el área, también dentro de los compuestos; un arrastre o un deslizador movido cuenta como un paso.

Todo cambio en lo que crea el grafo pasa por los pasos de edición propios del grafo (add, set, link, rename, bypass, frame, group, expose…), los mismos que usa un script o un modelo: consulta [Para modelos y scripts](#for-models-and-scripts).

Cada nodo muestra su resultado como miniatura, iluminada como la ilumina el visor, con el rango de sus valores (en bloques para una altura, de 0 a 1 para una máscara) cuando se acerca el zoom del grafo.

![La búsqueda para añadir nodos del Grafo del generador tras escribir therm](images/generator-add-node.png)

### Compuestos {#composites}

Un compuesto es un nodo que contiene un grafo propio, con las entradas, salidas y ajustes que expone. Massif incluye **Alpine Range** (una cadena a lo largo de una cresta dibujada, con sus ríos excavando valles en cada vertiente y nieve por encima de una línea), **Macizo erosionado** (un macizo desgastado de crestas, artesas, cárcavas y pedreras), **Tierra de cañones** (una meseta cortada por sus ríos en cañones escalonados), **Cave System** y **Village Generator**; cualquier grupo de nodos puede convertirse en uno propio del mundo.

- **Crear un compuesto**: selecciona nodos y pulsa **⌘G** (o el botón de compuesto). Pasan al interior de un nuevo compuesto, con un nodo de este en su lugar; los cables que entraban en ellos se convierten en sus entradas, y los que salían, en sus salidas. **⌘⇧G** (o **Desagrupar**) devuelve los nodos de un compuesto a su sitio.
- **Abrir** un compuesto: haz doble clic en él, haz clic en la pila de arriba a la derecha, o en **Abrir** en sus ajustes. El grafo muestra lo que contiene, y una ruta de navegación arriba (`Graph › Alpine Range`) lleva de vuelta, igual que **Esc**. Sus entradas y salidas son dos columnas en los bordes del grafo: conecta desde la columna de entradas, y hacia la columna de salidas para decir qué da cada salida.
- **Los compuestos de Massif** se abren en solo lectura. **Editar una copia** crea la copia propia del mundo, con un nombre nuevo, que pasa a ser el nodo; sus ajustes se conservan.
- **Exponer un ajuste**: dentro de un compuesto del mundo, el **⤴** junto a un ajuste de un nodo lo muestra en el compuesto, con una etiqueta, en un grupo, con su rango, y plegado como avanzado si quieres. Cada nodo del compuesto lo muestra entonces en sus ajustes, como uno propio.
- Sin nada seleccionado dentro, los ajustes muestran el propio compuesto: su nombre, su grupo en la biblioteca, sus entradas y salidas (añádelas o quítalas) y sus ajustes expuestos.

Los compuestos aparecen en la biblioteca en **Compuestos** y la búsqueda los encuentra como a cualquier nodo. Se guardan con el mundo.

![El compuesto Alpine Range abierto: la ruta de navegación Graph › Alpine Range, sus salidas como una columna](images/generator-composite.png)

### Marcos {#frames}

Los marcos reúnen nodos bajo un título, un color y una nota; los marcos pueden ir dentro de marcos. Selecciona nodos y pulsa **⌘J** (o el botón de marco) para enmarcarlos, dentro del marco en el que estén todos. Como en Blender, un marco se **ajusta** a sus nodos: los sigue cuando se mueven, y crece o se encoge cuando entran o salen nodos. Arrastra un marco por su título, o por cualquier hueco vacío de su interior, para moverlo con todo lo que contiene (mantén Shift o ⌘ para dibujar un recuadro de selección dentro de un marco); un nodo que sueltas dentro de un marco se une a él, y si lo arrastras fuera, lo abandona; un marco soltado dentro de otro queda dentro de él. Arrastra sus bordes o esquinas para cambiar su tamaño: su **Ajustar** se desactiva, y conserva el tamaño dado (nunca menor que sus nodos) hasta que Ajustar se vuelve a activar, en sus ajustes o en su menú de clic derecho. El chevrón pliega un marco hasta su barra de título, con sus cables terminando en ella. Haz clic en su título para mostrar sus ajustes (título, color, nota, plegado, Ajustar); doble clic para renombrarlo; clic derecho para su color, Ajustar, o para quitarlo (los nodos se quedan).

### Conectores y cables {#sockets-and-wires}

Lo que transporta un conector se ve en su color y su forma:

| Conector | Transporta | Color |
|---|---|---|
| ● | una altura, en bloques | gris pizarra |
| ● | una máscara, de 0 a 1 | ámbar |
| ● | un color | rosa |
| ● | un vector (viento, la dirección en que fluye el agua) | índigo |
| ■ | un terreno (el material de bloques), uno por columna | verde |
| ■ | un bioma del juego, uno por columna | verde azulado |
| ■ | una capa pintada (su número y su intensidad) | oliva |
| ▶ | puntos (dónde están las cosas) | cian |
| ▶ | líneas (caminos, ríos, muros) | naranja |
| ▶ | huellas (el suelo que ocupan las cosas) | canela |
| ▶ | instancias (lo que hay ahí) | azul cielo |
| ⬢ | un volumen (cuevas, arcos, salientes) | violeta |
| ◆ | un ajuste controlado por un campo (consulta [Ajustes](#node-settings)) | ámbar |

Los círculos transportan valores que varían de forma continua; los cuadrados, categorías; los triángulos, geometría completa; los hexágonos, volúmenes; los rombos, ajustes que varían sobre el mapa. Un conector relleno está conectado; un anillo vacío es una entrada que se ha dejado vacía, que toma el valor por defecto que indica su nodo.

Arrastra de una salida a una entrada para conectarlas; suelta sobre una parte vacía del grafo para añadir un nodo que acepte lo que transporta el cable, ya conectado. Arrastra desde una entrada conectada para llevar su cable a otro sitio. Un cable entre dos tipos distintos (una altura hacia un color, un color hacia una máscara) se convierte por el camino, y un punto en el cable lo indica; las categorías nunca se obtienen de números en un cable: un nodo dice cómo. Una entrada que no puede aceptar lo que transporta el cable se pone roja bajo él, y dice por qué y qué nodo poner entre ambos (puntos hacia una máscara: **Points to mask**). Haz clic derecho (o Alt-clic) en un cable para cortarlo; doble clic para añadir un punto de desvío, que se puede arrastrar y que un clic derecho elimina.

## El Map Output {#the-map-output}

Un grafo termina en un **Map Output**, como un material de Blender termina en su Material Output: un único nodo con una entrada para todo lo que el mapa puede recibir, en grupos que se pliegan (Suelo y Superficie abiertos, y cualquier grupo con una entrada conectada):

Mientras se tiende un cable cerca de él, los grupos plegados del Map Output que contienen una entrada que acepta lo que transporta el cable se abren solos (una capa abre Subsuelo, para las cuevas), y se vuelven a plegar si el cable se va a otra parte; las entradas que lo aceptan se iluminan, en todos los nodos. Plegado, un grupo indica cuántas entradas contiene y cuántas están conectadas. Un grafo sin Map Output lo indica arriba del lienzo, con un botón que añade uno, con su Altura alimentada por el nodo más a la derecha que crea alturas; Aplicar también lo indica.

- **Suelo**: Altura, Agua.
- **Superficie**: Albedo (el color del suelo), Terreno, Bioma.
- **Clima**: Temperatura, Humedad. **Vida**: Vegetation. **Subsuelo**: Cuevas.
- **Roca sobre el vacío**: la cima y la cara inferior de capas de roca sobre el suelo (islas flotantes, arcos).
- **Máscaras**: Caudal, Wear, Sedimentación, Nieve, y máscaras propias: **+ Mask** añade una (haz doble clic en su nombre en el nodo para renombrarla), escrita en el mapa con su nombre.

Todas las entradas son opcionales. Una conectada muestra una pequeña imagen de lo que llega y de dónde; una vacía muestra en gris lo que la sustituye («el suelo del mapa tal como está», «ninguno»). Un grafo puede tener varios Map Output para comparar variantes: el marcado como **Activa** es el que toma el mapa; haz clic en **Inactiva** en otro (o usa su menú) para convertirlo en el activo.

## Ajustes de los nodos {#node-settings}

Los ajustes del nodo seleccionado se crean a partir de la propia descripción del nodo, en grupos: sus ajustes principales, **Forma**, **Detalle**, y **Avanzado** cuando se pide. Cada ajuste tiene su editor: un deslizador con su unidad para un número (el deslizador cubre el rango habitual; se puede escribir un valor fuera de él), un interruptor, una opción, un color, una semilla con un dado para obtener otra, un archivo, puntos y líneas (colocados en el visor o escritos en una tabla), una curva de 0 a 1 (arrastra sus puntos, doble clic para añadir uno, clic derecho para quitar uno) y un degradado (arrastra sus paradas, haz clic en una para darle color, doble clic en la barra para añadir una). Un punto junto a un ajuste cambiado respecto a su valor por defecto lo restablece. El pie del panel dice qué hace el ajuste que está bajo el puntero.

**◇ — ajustes controlados por un campo.** Un número marcado con ◇ puede variar sobre el mapa: haz clic en el ◇ y el nodo obtiene un conector en rombo para él; conecta ahí una máscara y el ajuste toma, en cada lugar, el valor de la máscara en ese lugar (una montaña más alta en el norte, una erosión más fuerte en la roca blanda).

Sin ningún nodo seleccionado, el panel muestra los ajustes de todo el grafo: el tamaño del terreno, su semilla, el nivel del mar y la resolución a la que se ejecutan las simulaciones en las vistas previas.

![Propiedades del nodo de un nodo Cordillera, con su Altura controlada por una máscara conectada a su conector en rombo](images/generator-node-settings.png)

## El Visor del generador {#the-generator-viewer}

El visor muestra el nodo que se está viendo, o el Map Output activo, iluminado como un render: un sol desde el noroeste, sombras suaves, luz del cielo en las hondonadas. **2D** lo muestra desde arriba; **3D**, desde una cámara que gira a su alrededor. **Arcilla** muestra solo la forma, en gris neutro, como hace Gaea; **Colores** muestra los colores del suelo (el Albedo que le llega, o tintes por altura cuando no hay ninguno). Una máscara se muestra en ámbar sobre el relieve del que procede; un color, un terreno o un bioma, como sus colores sobre ese relieve. Una imagen aparece primero tosca y luego nítida.

- 2D: arrastra para moverte, desplaza la rueda para hacer zoom alrededor del puntero, doble clic para volver a ver todo el terreno.
- 3D: arrastra para girar alrededor del terreno, desplaza la rueda para acercarte; girar conserva la distancia de la cámara, solo la rueda la cambia.
- **Shift + arrastrar** gira el sol, en ambos.
- Arriba a la derecha de la imagen tienes a mano los ajustes que más se cambian: **Relieve** (cuánto se exagera), **Máscara** (la opacidad de una máscara sobre su relieve), la **Resolución** y, en 2D, las curvas de nivel.
- Desde dónde mira el visor, en 2D y en 3D, se guarda en el mapa: se abre donde estaba cuando se guardó el mapa.
- Las opciones de **Ver**, los deslizadores junto a 2D/3D y Arcilla/Colores: solo cambian lo que muestra el visor, nunca el mapa. Cuánto se exagera el relieve, las curvas de nivel, la opacidad de la máscara, la altura del sol, el **Fondo** de la vista 3D (**Oscuro** liso, como en Gaea, por defecto, o el **Cielo**), la **Resolución** (Auto: tantas muestras como necesite la imagen, como máximo 1024 por lado; o 1K, 2K, 4K u 8K, las dos últimas pesadas en memoria y lentas, como indican las opciones).
- Que las miniaturas de los nodos se vean en arcilla o en colores es el ajuste del grafo **Miniaturas de los nodos**, en Propiedades del nodo sin ningún nodo seleccionado.
- Los puntos o la línea del nodo seleccionado (el eje de una cordillera, los picos) se muestran sobre la imagen 2D: arrástralos, doble clic para añadir uno, clic derecho para quitar uno.
- Lo que se hace al mapa queda aparte, a la derecha tras una línea: **En directo** muestra el resultado del grafo en el mapa del lado Mundo mientras se edita, sin escribirlo; **Aplicar al mapa** lo escribe, en un paso que se puede deshacer (consulta [Aplicar](#live-and-apply)); la flecha de al lado contiene las otras formas de escribir el terreno.

El visor se abre en **3D**, bajo el cielo. Un mapa hecho a partir de una plantilla, o un ejemplo de la pantalla de inicio, se ve como mejor se ve su plantilla: su sol, nubes, bruma y mar. Con el Map Output a la vista, la vista 3D muestra el resultado completo del mapa: su relieve y sus colores, el agua de sus ríos y lagos (la entrada Agua) y sus capas de roca sobre el suelo (islas flotantes, salientes), tal como los tendrá el mapa. La flecha junto a **Aplicar al mapa** contiene **Conservar el suelo del mapa**, que escribe lo que el grafo excava y eleva en niveles propios, dejando el suelo del mapa como estaba (pueden ocultarse o eliminarse en el panel Niveles), y **Mapa de alturas: Guardar…**, que guarda el terreno, a una muestra por bloque, como un mapa de alturas PNG de 16 bits, con el negro en la Y más baja del mundo y el blanco en la más alta, sin escribirlo en el mapa.

En **3D**, el visor dibuja la salida del generador bajo un cielo con luz suave, nubes, el mar al nivel del mar del mundo y los lados del terreno, con una cámara que giras, mueves y acercas libremente. Su barra al pie abre los ajustes de render (sol, nubes, bruma, exposición), activa y desactiva las nubes y el mar, encuadra el relieve y guarda la vista como imagen. El fondo **Oscuro** muestra un fondo oscuro liso en lugar del cielo.

![El Visor del generador en 3D, con su barra al pie](images/generator-viewer.png)

## En directo y Aplicar {#live-and-apply}

Con En directo activado, el mapa del lado Mundo muestra el grafo mientras se edita, sin escribirlo: primero el área visible, nítida en pocos milisegundos en la tarjeta gráfica, y detrás el resto del mapa; las simulaciones se ejecutan primero rápidas y exactas cuando el grafo queda en reposo. **Aplicar** lo escribe en el mapa en un paso que se puede deshacer, como hace Convert.

**Aplicar al mapa** escribe en el mapa todo lo que lleva el Map Output activo, en un solo paso que ⌘Z revierte entero:

- el suelo (alturas, agua, terrenos, colores como bloques, capas de roca, biomas del clima), creado ventana a ventana de 1024 bloques, de modo que un mapa grande se escribe sin tenerlo nunca entero en memoria;
- lo que va al subsuelo: las capas de cuevas de sus nodos Cave Layer (marcadas como del grafo, actualizadas en la siguiente aplicación, nunca mezcladas con las pintadas a mano), los biomas de cueva y los volúmenes recortados del suelo o añadidos a él;
- sus aldeas: las estructuras y caminos del Map Output, puestos sobre el suelo tal como se escribió. Las aldeas que puso una aplicación anterior se sustituyen; las estructuras colocadas a mano se quedan.

Un diálogo muestra cuánto lleva (el terreno ventana a ventana, luego las cuevas, luego las aldeas); **Cancelar** lo detiene y deja el mapa como estaba. Un mapa de 2048 bloques de lado con una montaña y su erosión se escribe en alrededor de un segundo.

Las miniaturas y el visor muestran todo tipo de salida: puntos, líneas, huellas e instancias dibujados sobre el relieve en el que están, y un volumen como su corte un poco por debajo del nivel del mar, puesto sobre el relieve.

> 📷 **Captura de pantalla:** el mapa del lado Mundo con **En directo** activado, el resultado del grafo dibujado sobre el mapa antes de Aplicar, y el diálogo de progreso de Aplicar.

## MassifScript {#massifscript}

Un grafo puede escribirse como texto, y un texto convertirse en grafo: el botón **script** de arriba a la derecha del Grafo del generador (una página con `<>`) muestra el panel **Script**. **Aplicar** construye el grafo a partir del script (un paso que se puede deshacer), **From graph** escribe el grafo abierto como script, y **Copy for AI** copia una guía para pegar en cualquier chat de IA (ChatGPT, Claude, Mistral…): el lenguaje, todos los nodos, ejemplos y el grafo abierto ahora. Pega en el panel el script que te responda, y pulsa Aplicar. Consulta [MassifScript](massifscript.md) y [su referencia](massifscript-reference.md). Un servidor MCP, para que un asistente de IA pueda trabajar directamente sobre el grafo en Massif, está previsto, pero aún no incluido.

![El panel Script junto al Grafo del generador, con el botón Copy for AI entre sus comandos](images/generator-script.png)

## Teclas del generador {#generator-keys}

Las teclas son las del editor de nodos de Blender: Ctrl funciona como ⌘ en un Mac. Actúan mientras el puntero está sobre el grafo y no se está escribiendo en ningún campo de texto (incluido el del panel Script).

| Tecla | Sobre el grafo |
|---|---|
| Shift A, clic derecho | añadir un nodo en el puntero |
| Tab | abrir el compuesto seleccionado, o salir del abierto (en el nivel superior, sin nada seleccionado: añadir un nodo) |
| doble clic | abrir un compuesto, ver otro nodo |
| Esc | deseleccionar; sin nada seleccionado, salir del compuesto abierto |
| V | ver el nodo |
| ⌘A | seleccionar todos los nodos |
| Alt A, ⌘⇧A, Esc | deseleccionar |
| ⌘I | invertir la selección |
| B | selección por recuadro: arrastra un recuadro desde la siguiente pulsación, también sobre nodos |
| L, Shift L | añadir los nodos que alimentan la selección, o los que ella alimenta |
| G | mover la selección con el puntero: un clic la deja, Esc o un clic derecho la devuelve a su sitio |
| Shift D | duplicar y mover las copias con el puntero |
| ⌘D | duplicar junto a ellos |
| ⌘C, ⌘V | copiar, pegar en el puntero |
| X, Delete, Backspace | quitar los nodos seleccionados (con un marco seleccionado: el marco, y sus nodos se quedan) |
| ⌘X | quitar y reconectar |
| M | omitir los nodos seleccionados, o dejar de omitirlos (el mute de Blender) |
| H | plegar o desplegar los nodos seleccionados |
| ⌘G | crear un compuesto con los nodos seleccionados |
| ⌘⇧G, ⌘⌥G | desagrupar el compuesto |
| ⌘J | enmarcar los nodos seleccionados |
| F, Home, doble clic en el fondo | mostrar el grafo entero |
| . (. del teclado numérico) | mostrar los nodos seleccionados |
| rueda, pellizco, + − 0 | zoom (0: tamaño completo); ⌘+ ⌘− ⌘0 cambian el tamaño de toda la interfaz |
| ⌘Z, ⌘⇧Z | deshacer, rehacer |
