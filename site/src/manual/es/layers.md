<!-- source: b019e67dd3bd6e8e9b02253624e7115fd9d7c2bd -->
# Capas {#layers}

Todo lo que se pinta sobre el terreno en Massif es una **capa**: el terreno, el
bioma, las plantas, la escarcha y la lava, los árboles y objetos, los tamaños de árbol, las
bolsas en la roca y las anotaciones. Todas las capas funcionan igual:

- elígela en el panel **Capas** y píntala con cualquier pincel —las formas,
  tus propios pinceles, el pincel de degradado para terrenos— y los filtros del pincel
  (solo sobre hierba, una franja de alturas, una pendiente…);
- mírala en el mapa y en la vista 3D, u ocúltala con su **ojo**;
- **bloquéala**, para que ningún pincel pinte sobre sus bloques ni la borre;
- abre sus **ajustes** en un diálogo, **duplícala**, **elimínala**, o
  muévela arriba y abajo dentro de su sección;
- guárdala con el mapa, compártela en un paquete, tráela de WorldPainter
  y expórtala.

Una **capa combinada** pinta varias a la vez (ver más abajo).

## Tipos y lugares {#kinds-and-slots}

Un bloque contiene **una capa de cada lugar**. Pintar otra capa del
mismo lugar sobre un bloque sustituye a la que había, así que dos terrenos,
dos plantas o dos especies de árbol nunca se amontonan en un bloque.

| Tipo | Qué pinta | Lugar |
|---|---|---|
| Terreno | Los bloques del suelo: un terreno, una mezcla por ruido, un degradado | Suelo |
| Bioma | El bioma | Bioma |
| Plantas | Hierba, flores, cualquier bloque que crezca sobre el suelo | Cobertura |
| Frost, Lava | Nieve sobre la tierra y hielo sobre el agua; agua convertida en lava | Cobertura |
| Árboles y objetos | Árboles, rocas, ruinas, de schematics o de los paquetes | Árboles |
| Sotobosque | Arbustos, avellanos, acebos que crecen bajo los árboles | Bajo los árboles |
| Bolsas subterráneas | Grava, arcilla, la piedra de un mod: masas de otros bloques en la roca | Subsuelo |
| Tamaños de árboles | Dónde crecen arbustos y árboles pequeños, medianos o grandes | Tamaño |
| Anotaciones | Marcas de color (las quince de WorldPainter y las propias del mapa), pintadas o dibujadas como curvas, para planificar el mapa | Notes |

El lugar **Árboles** es el «base tree» de WorldPainter y el lugar **Cobertura** su
«base plant», tal como los usa el equipo de Conquest Reforged: un bloque tiene uno de
cada. El lugar **Bajo los árboles** está junto al lugar Árboles: una capa de
sotobosque crece bajo el dosel de la capa de árboles del bloque, en el aire que dejan sus
árboles, nunca a través de un tronco o una copa. Frost y Lava comparten el
lugar Cobertura con las plantas: un estanque helado no tiene flores. El
lugar **Subsuelo** está en la roca, bajo los estratos del terreno del
suelo: una capa de bolsas nunca toca los bloques del suelo, su cobertura ni sus
árboles.

Un mapa traído de WorldPainter conserva en cambio lo que WorldPainter permite:
**varias capas de un lugar en un bloque**, cada una con su propia intensidad
(tres cubiertas del suelo, un bosque al 50 % y arbustos al 15 %). Sus cubiertas
se superponen como las pone WorldPainter —las cubiertas del suelo personalizadas sobre
el suelo, las plantas encima, la escarcha y la lava sobre todo— y la
exportación hace crecer cada una por turno; cada una de sus capas de árboles coloca sus árboles
aclarados según su intensidad en ese punto. El panel Info las enumera todas. Borrar una
con el botón derecho quita solo esa (la cubierta de debajo vuelve a verse);
pintar una capa del lugar sobre el bloque sustituye a
todas ellas, ya que un lugar contiene una. Un mapa sin tales bloques se guarda como
antes.

El agua en sí no es una capa: Inundar, la herramienta Río y el pincel de Agua
le dan forma. Los niveles y el esculpido 3D tampoco son capas: dan forma a
la tierra sobre la que descansan las capas.

## Máscaras {#masks}

Una **máscara** es una capa que leen otras capas. **Tamaños de árboles** marca dónde
crecen arbustos y árboles pequeños, medianos y grandes —o tamaños propios—; una capa de
árboles pintada encima toma sus objetos del tamaño marcado: pinta primero los
tamaños, y luego un pincel de una especie sobre todo. Las máscaras nunca se
exportan, y las anotaciones tampoco.

### Tamaños de árboles {#tree-sizes}

Todo mapa tiene cuatro tamaños, Arbustos, árboles Pequeños, Medianos y Grandes; los
ajustes de la herramienta Tamaños de árboles añaden tamaños propios (Tiny, Forest, Open-grown…),
los renombran, les cambian el color y quitan los propios (donde estaba pintado,
vale cualquier tamaño). Cada objeto de una capa tiene su tamaño: fijado a mano en la
lista de objetos de la capa (**Tamaño de árbol**), o **Auto**, deducido de su altura
entre los demás objetos de la capa que están en Auto (el cuarto más bajo, arbustos,
luego árboles pequeños, medianos y grandes). Donde una capa no tiene ningún objeto del
tamaño marcado, se coloca el tamaño más cercano que tenga.

Una capa puede espaciarse **por copa** (así lo están las capas nuevas de objetos importados)
o **en cuadrícula**. En cuadrícula, como mucho un objeto se coloca en cada
cuadrado de la separación de la capa, sea cual sea su tamaño, como los coloca
WorldPainter: una separación lo bastante amplia para copas anchas deja los árboles estrechos muy
separados. **Por copa**, cada objeto tiene el radio de su copa: medido
a partir de sus hojas (hasta dónde llegan, desde el centro de las hojas, las columnas
que contienen hojas, dejando fuera la décima parte más lejana, para que no cuenten una rama suelta o
el tronco; un objeto sin hojas se mide por todos sus
bloques), o fijado a mano en la lista de objetos (**Dosel**). Dos vecinos
quedan al menos tan separados como la suma de sus radios, de modo que a densidad completa
sus copas se tocan sin solaparse, mezclando árboles estrechos y anchos, y
nunca más cerca que la **Separación mínima** de la capa entre troncos. Las copas
más anchas se colocan primero y las estrechas llenan lo que dejan, como
bajo un dosel real. Medido en un bosque de árboles estrechos (radio 1–2) y anchos
(5–6) a densidad completa: el 61 % del terreno bajo una copa y ningún
claro de más de 4,4 bloques, frente al 32 % y 10,2 bloques en una cuadrícula
de 14. Lo mismo vale a través de los bordes de las teselas, según lo pintado en
el suelo allí.

Cada capa tiene una **densidad de cada tamaño**, una parte de su densidad: 40 %
arbustos, 100 % árboles grandes… Por copa, la densidad aclara los árboles que
se colocan, dejando claros en vez de espacio para otros. Por ahora las copas son
círculos; las formas irregulares podrían llegar más adelante.

**Editar ▸ Importar máscara…** pinta cualquiera de estas a partir de una imagen, como Import mask
de WorldPainter: las anotaciones (el más cercano de los 15 colores para cada píxel, o un
color donde la imagen está activa), una capa de cualquier lugar (una cubierta del suelo, árboles,
bajo los árboles, bolsas, un tamaño de árbol), un terreno, un bioma, el agua o la
altura. Un píxel gris es una intensidad: activo a partir de un umbral, o una parte de las
columnas pintadas, dispersas. Con **Sustituir**, **Añadir**, **Máx** y **Mín**
se combina con lo pintado; las capas bloqueadas conservan sus columnas. **Archivo ▸
Exportar región…** escribe cada terreno y capa de una parte del mapa como una
imagen así, para trabajarla en otro sitio e importarla de vuelta en su lugar. Consulta Importar máscara en
la guía.

## Capas combinadas {#combined-layers}

Una **capa combinada** es un pincel de varias capas, como las capas
combinadas de WorldPainter: una capa de cada lugar que nombra —un terreno, un bioma, una
cubierta del suelo, una capa de árboles, una capa de sotobosque, un tamaño de árbol, una capa
de bolsas— cada una sobre su **parte** de las columnas pintadas. No tiene lugar
ni bloques propios: un trazo escribe cada una de sus capas en su
lugar, como lo hace la herramienta propia de esa capa (bloqueos incluidos), en un solo paso que deshacer;
así que un bloque sigue conteniendo una capa de cada lugar, y cambiar una capa
combinada cambia lo que pintará, no lo que pintó. Una parte se sortea
una vez para siempre: pintar de nuevo sobre los mismos bloques pinta las mismas
columnas. El botón derecho borra lo que pinta: los lugares que nombra
se vacían, el bioma vuelve a automático y el terreno se repone como lo repone
el botón derecho de Pintar terreno. Sus bolsas van a la roca del
suelo, sea cual sea el nivel que se edita. Una capa combinada de WorldPainter entra
como una sola, con sus capas a sus factores.

### Más adelante: objetos un bloque más arriba {#later-objects-one-block-up}

Los árboles de Conquest Reforged están hechos para colocarse un bloque por encima del suelo, de modo
que se pueda pintar una capa (musgo, raíces, una cubierta del suelo propia) debajo de
ellos. Las reglas propias de un objeto ya pueden elevarlo (**Elevado** 1); un
ajuste para toda la capa, o un preajuste de Conquest que eleve sus árboles y deje crecer una
cubierta bajo ellos, queda para más adelante.

## Orden, visibilidad y bloqueo {#order-visibility-and-lock}

El panel enumera primero las capas combinadas, y luego las capas por lugar, en
el orden en que las pone la exportación: mezclas de terreno (el suelo), cubiertas
del suelo, árboles y objetos, bajo los árboles, bolsas subterráneas; y después
los tamaños de árboles y las anotaciones. Los biomas se pintan desde
el panel Bioma. Dentro de una sección, el orden lo decides tú: arrastra una capa sobre
otra de su lista y suéltala en la mitad superior de esa fila para ponerla
encima, en su mitad inferior para ponerla debajo (una línea en el color de acento muestra
dónde irá); o **Subir** y **Mover hacia abajo** en su menú. Cada movimiento
es un paso que deshacer, guardado con el mapa. Como un bloque contiene una capa de cada
lugar, el orden cambia la lista, no el mundo: la exportación es la misma.

El **ojo** oculta una capa en el mapa y en la vista 3D, para ver lo que hay
debajo; la exportación la escribe igualmente. El **candado** (al pasar el puntero, una
fila lo muestra a su derecha; también en su menú) protege los bloques de una cubierta del suelo, de una
capa de árboles o de una capa de bolsas: los pinceles ni pintan otra capa de su lugar sobre
ellos ni los borran, hasta que se desbloquea. Los terrenos se protegen como
los protege WorldPainter, con los filtros del pincel (**Salvo en** un terreno).

## Paletas {#palettes}

Las **paletas** ordenan las capas como lo hacen las paletas de WorldPainter: grupos con nombre
de capas de cualquier tipo, mostrados en la parte superior del panel Capas, cada uno plegable
bajo su título. **Nueva paleta** crea una; una capa entra en una cuando se
arrastra sobre ella, o desde su menú (▸ **Paleta**), y entonces aparece en ella
en vez de en su sección, sin que cambie lo que es ni lo que hace: su lugar,
su orden en la exportación, su candado y su ojo. Arrastrada sobre el título de una sección,
o con ▸ Paleta ▸ **Volver a su sección**, vuelve. El menú de una paleta
la renombra, la sube o la baja, o la elimina: sus capas vuelven a
sus secciones, no se quita ninguna. Dentro de una paleta, una capa arrastrada sobre
otra de su tipo va encima o debajo de ella, como en una sección; arrastrada sobre
una capa de otra paleta, entra en esa paleta en ese lugar. Las paletas
son una forma de enumerar capas, no de pintarlas: nunca cambian los
bloques del mapa.

El **ojo** de una paleta, a la izquierda de su título, oculta o muestra todas sus
capas a la vez en el mapa y en las vistas 3D, tanto cubiertas del suelo como capas de
objetos, como lo hace el ojo propio de cada capa (la exportación nunca cambia).
Cuando algunas de sus capas están ocultas y otras visibles, es medio ojo, y
un clic las muestra todas. **Alt-clic** en el ojo, o ▸ **Mostrar solo esta
paleta** en su menú, para mostrar esa paleta sola, como el solo de
WorldPainter: todas las demás capas de cobertura y de objetos se ocultan; al repetirlo, las capas se
muestran como estaban.

Una sola capa también tiene su **solo**: **Alt-clic** en su ojo, o ▸ **Solo**
en su menú, y es la única capa de cobertura o de objetos dibujada en el mapa y
en las vistas 3D (el terreno se sigue dibujando); una capa combinada muestra la
cobertura y los árboles que pinta. Su ojo pasa al color de acento, y la cabecera
del mapa muestra **Solo: su nombre**. Alt-clic en el ojo de nuevo, ▸ **Mostrar todas las
capas**, o la etiqueta de la cabecera del mapa, y cada capa se muestra u
oculta exactamente como antes del solo. El mapa conserva un solo cuando se guarda,
con la visibilidad a la que volver.

El mapa guarda sus paletas y qué capa está en cuál; una mezcla de terreno,
guardada con los ajustes de la aplicación y no con el mapa, también conserva su paleta.
Un mundo de WorldPainter o un archivo `.layer` trae cada capa personalizada a la
paleta en la que WorldPainter la ordenó, en su sitio dentro de ella; una paleta
oculta en WorldPainter sigue oculta, y una en solo sigue sola.

Tus propios **pinceles** tienen paletas propias: los grupos del
panel Pinceles, cada uno una carpeta de la carpeta de pinceles de Massif. Se pliegan,
se renombran y se eliminan (sus pinceles pasan a Pinceles propios), y un pincel pasa
a otro grupo cuando se arrastra allí o desde su menú.

## Ajustes {#settings}

Los ajustes de una cubierta del suelo o de una capa de árboles se abren en un diálogo propio
(**Ajustes…** en su menú), y en Ajustes de herramienta mientras se pinta: su
nombre y color (el de una cubierta del suelo, con la opacidad con la que se ve en el mapa),
y lo que necesita su tipo: las plantas de una capa de plantas, su densidad
y lo que hace con el agua (Frost, Lava); los objetos de una capa de árboles y
sus tamaños y copas, la separación (por copa o en cuadrícula), la densidad y la densidad de cada tamaño, el giro y el lugar (Base o Sotobosque); los
bloques de una capa de bolsas, su parte de la roca, su tamaño y sus alturas; la capa de cada lugar
de una capa combinada y su parte. Un doble clic renombra una capa.
Cada sección tiene su botón para añadir una: Nueva combinada, Mezcla nueva, Cubierta
nueva, Importar objetos…, Nuevas bolsas.

## Estados de bloque de una cubierta del suelo {#block-states-of-a-ground-cover}

Los bloques de una cubierta del suelo (**Crece**) se editan con sus estados, como
el selector de bloques de WorldPainter: un clic en una fila, o un bloque recién añadido con
**Añadir un bloque**, muestra bajo la lista cada propiedad de su bloque
—`layers`, `facing`, `half`, `waterlogged`, `age`…— con los valores que
admite, leídos de los archivos de estados del juego y de los mods (también los bloques de
KubeJS) o de una lista de bloques hecha para WorldPainter. Dos o tres valores
son un control segmentado, más son una lista; **Por defecto** omite la propiedad,
y el juego le da la suya. El estado que resulta se escribe debajo
(`conquest:muddy_autumnal_forest_floor_layer[layers=8,waterlogged=true]`),
y cada fila indica sus propiedades tras su nombre. **Al azar**, junto a una
propiedad que una cubierta puede variar (`facing`, `rotation`, `age`, `axis`, pétalos y
pepinos de mar), la hace crecer de todas las formas: una fila por cada valor, con el peso de la fila
repartido entre ellas.

## Ajustes de objetos {#object-settings}

Una capa de árboles u objetos enumera sus objetos uno por fila, como el diálogo de
capa de objetos de WorldPainter: un clic elige uno, **Shift+Click** o
**Shift+↑/↓** una serie de ellos, **⌘/Ctrl+Click** añade o quita uno,
**⌘/Ctrl+A** todos. Los ajustes bajo la lista son los de los
objetos elegidos: un cambio se aplica a cada uno, y un ajuste que no comparten
indica *mixed*. Un objeto que comparten dos capas se copia antes de que una de ellas
lo cambie, para que la otra lo conserve como estaba.

La ventana propia de una capa de árboles u objetos (**Ajustes…** en su menú) es ancha,
para capas de cientos de schematics: a la izquierda, la lista alta de sus
objetos, con un buscador (por nombre o archivo) y un orden (**Importado**,
**Nombre**, **Altura**, **Frecuencia**), cada fila con su imagen, sus
medidas, su tamaño de árbol y su parte de la capa; **Añadir objetos…** encima de
ella. A la derecha, los ajustes de la capa, y debajo los de los
objetos elegidos, con **Take out of the layer**. La selección funciona como arriba,
según el orden mostrado. Cada panel se desplaza por su cuenta; arrastra la
esquina de la ventana para hacerla más grande o más pequeña, y se vuelve a abrir con ese tamaño.

Los tamaños propios se crean donde se usan: **Nuevo tamaño…** al final de
la lista **Tamaño de árbol** de un objeto añade uno y se lo da a los objetos
elegidos, y **Nuevo tamaño** bajo **Densidad de cada tamaño** añade uno al
mapa. Renómbralos, y píntalos, con la herramienta Tamaños de árboles.

Cada objeto tiene su **frecuencia** respecto a los demás y su **origen**,
el bloque de él que se pone en el punto sobre el suelo. Con **Reglas propias**,
tiene todos los atributos del diálogo de objetos de WorldPainter, en lugar del giro,
el reflejo, Bajo el agua y Sustituir el suelo de su capa (Solo sobre tierra y Hundir
de la capa siguen valiendo):

| Ajuste | Qué hace |
|---|---|
| Girado, Reflejado | Al azar, o siempre como se fije |
| Altura, Elevado, Variación | Sobre el suelo o a una altura fija; esa cantidad de bloques más alto; hasta esa cantidad más alto o más bajo, al azar |
| En tierra, Bajo el agua, Sobre el agua, Bajo la lava, Sobre la lava | Dónde puede colocarse: suelo seco, el fondo o la superficie del agua y de la lava |
| En el aire | A una altura fija sobre el suelo, flota en vez de omitirse |
| Choca con el fondo | Sobre el agua, sus bloques bajo el agua se detienen en el fondo |
| Extiende sus cimientos | Sus bloques más bajos continúan hacia abajo hasta el suelo donde flotaría |
| Choca con | Sobre el suelo, solo sustituye al aire (All), al aire, el agua y las plantas (Solid), o a cualquier cosa (None) |
| Reemplaza bajo tierra | Todos sus bloques en el suelo lo sustituyen, solo los sólidos, o ninguno (solo rellenan el aire) |
| Hojas | Como están, hechas para pudrirse, o para no pudrirse nunca |
| Anegados | Por el agua en la que está, o como los tiene el objeto |
| Une vallas y cristales | Sus vallas, paneles de vidrio, barrotes y muros se unen a sus vecinos dentro de él |
| Colocado como aire | Un bloque suyo escrito como aire: un hueco en el suelo |

El mapa y la vista 3D muestran dónde se coloca cada objeto, girado y elevado
como dicen sus reglas; las reglas de sus bloques (colisiones, hojas, uniones, aire) son
de la exportación. Los objetos sin reglas propias se exportan byte a byte como antes.

## Guardado, paquetes, WorldPainter y exportación {#saving-packs-worldpainter-and-export}

- El mapa guarda cada capa, sus ajustes y lo que está pintado, y sus
  capas combinadas.
- Un paquete (`.massifpack`) lleva terrenos, capas de plantas y capas de árboles con
  sus ajustes y su lugar, para compartir; lo pintado se queda en el mapa.
- Un `.world` de WorldPainter trae sus capas como capas de Massif: consulta la tabla de
  la guía (Capas ▸ Las capas de WorldPainter en Massif).
- Un `.layer` de WorldPainter (una capa personalizada exportada desde su menú) también entra
  como capas de Massif, de forma experimental: ver más abajo.
- La exportación escribe el suelo, luego el bioma, las bolsas en la roca
  bajo los estratos del suelo, la cobertura, los árboles y luego el sotobosque,
  cada bloque con una capa de cada lugar.

## Archivos de capa de WorldPainter (experimental) {#worldpainter-layer-files-experimental}

**Importar capa de WorldPainter…**, en la parte superior del panel Capas, lee
archivos `.layer`, varios a la vez; soltarlos sobre la ventana hace lo mismo.
Cada uno se convierte en capas del mapa, con la misma correspondencia que los de un `.world`, y la
primera creada queda elegida para pintar. Un informe dice en qué se convirtió cada uno y
qué no se trasladó.

| `.layer` de WorldPainter | En Massif |
|---|---|
| Capa de plantas | Una cubierta del suelo con las mismas plantas, en las mismas proporciones, solo sobre bloques válidos si lo pedía |
| Capa de objetos personalizados (Bo2, schematics, estructuras) | Una capa de objetos con sus objetos, leídos del archivo, con su desplazamiento, frecuencia, densidad y cuadrícula, y cada atributo de cada objeto como sus reglas propias (ver Ajustes de objetos); los árboles del paquete de árboles de WorldPainter, los del propio paquete |
| Capa de cubierta del suelo | Puesta sobre la tierra: una cubierta del suelo de sus bloques, tan alta como gruesa es. Sustituyendo la parte superior de la tierra: un terreno de sus bloques, con esa profundidad (en un `.world`, una cubierta del suelo sobre el suelo rebajado esa profundidad) |
| Capa de bolsas subterráneas | Bolsas subterráneas de los mismos bloques, igual de frecuentes y de grandes, entre las mismas alturas |
| Capa combinada | Una capa combinada: su terreno (uno personalizado a partir del material escrito con ella), su bioma, y la primera capa de cada lugar que contiene, a su factor; las demás que contiene son capas aparte |
| Capas de túneles y flotantes | No se trasladan: Massif excava y eleva la tierra con Excavar y los niveles Sólido |
| Capas de anotación personalizadas | No se trasladan desde un archivo `.layer`; un `.world` las trae como capas de anotación, superpuestas, en sus paletas |

Tampoco se trasladan, y el informe lo dice: las entidades de los objetos de una
capa de objetos personalizados (un objeto solo de aire o de entidades queda
vacío) y la forma antigua de su Replace with air; la forma del borde y el ruido
de una cubierta del suelo; la tierra de cultivo bajo los cultivos. Una
capa del mapa nunca se cambia: una con el nombre de una capa del archivo
pero otros ajustes se queda como está, y la del archivo se convierte en una capa aparte
(«Meadow 2»); una capa de plantas importada dos veces es una sola cubierta del suelo.

## Para desarrolladores {#for-developers}

- Cada lugar es un plano de la tesela: `terrain`, `biome`, `cover`, `objects`
  (Árboles), `understory` (Bajo los árboles), `pockets` (Subsuelo), `sizes`
  (Tamaño) y `annotations` (Notes); un plano contiene 0 para ninguna, o el
  número de la capa en el registro (`TerrainId`, `BiomeId`,
  `Registry::covers`, `Registry::object_layers`, `Registry::pockets`; para
  las anotaciones de 1 a 15, los colores de WorldPainter, y luego los propios del mapa en
  `Registry::annotations`, hasta 255, cada uno con su opacidad). Las capas de
  anotación (los colores propios del mapa con un nombre) se superponen, así que no están en
  el plano sino en las capas apiladas de la columna (`Tile::stacked`, entradas de
  `layer_stack::Kind::Note`); `Tile::notes` da todas las anotaciones de una
  columna, primero la del plano. Un plano solo se escribe donde contiene
  algo, así que los mapas sin él no cambian, y una versión que no
  conoce un plano lo conserva tal como lo leyó.
- Cada lugar se pinta con `ops::paint_plane`: el pincel, su pincelada, los
  filtros y la selección se aplican a todos. `History::locks`
  (`registry::Locks::of`, fijado por la herramienta antes de pintar) contiene las
  cubiertas, capas de objetos y capas de bolsas bloqueadas; `paint_plane` se salta una columna cuya
  capa en ese plano está bloqueada, al pintar o al borrar.
- `order` (cubiertas, capas de objetos, capas de bolsas) es el puesto de una capa en su sección del
  panel; `locked` su bloqueo; `hidden` su ojo. Ninguno cambia la
  exportación.
- Los bloques de una capa de bolsas son los del registro (`BlockId`), como los de un terreno.
  `pockets::Pockets` dice qué bloque de una columna es de una bolsa, lo mismo
  para la exportación, la comprobación de supervivencia y el corte de la ventana Minerales
  (`ores::rock_at` toma las bolsas de la columna), para que coincidan bloque
  a bloque, minerales incluidos.
- `objects::tile_placements` coloca primero los objetos del lugar Árboles y
  después los del lugar Bajo los árboles, con el objeto del tamaño que pide el plano Tamaño
  (`ObjectLayerDef::pick`); la exportación pone los bloques del sotobosque
  solo en aire, agua y plantas.
- Los paquetes llevan `CoverDef` (con `frost` y `lava`), `TerrainDef` y
  `ObjectLayerDef` (con `understory`).
- `massif_legacy::layer_file::read_layer_file` lee un `.layer` (gzip, y luego
  un flujo Java de un `CustomLayer`) con el `Converter` de la importación de `.world`
  en una copia del registro del mapa, restaura cualquier capa del
  mapa que la conversión sustituyó por nombre, y devuelve lo que se creó
  (`Made`) y lo que se dejó fuera (`LeftOut`). Muestras: `crates/massif-legacy/tests/data/layers`,
  escritas por `tools/wp-layers/MakeLayers.java` con las clases de WorldPainter;
  `MASSIF_WP_LAYERS=<folder>` lee más (objetos de terceros).
- Una capa combinada (`combined::CombinedDef`, en `Registry::combined`)
  contiene `Component`s, uno de cada `Part`, con el número de la capa en su
  lugar y su parte. `CombinedDef::to_paint` los lee frente al
  registro (una capa quitada se deja fuera, una capa de árboles en el lugar en que está
  ahora) y `ops::paint_parts` los pinta mediante `paint_plane`, siendo la
  parte una máscara de las columnas sorteada a partir de una semilla de la parte.

## Etapas {#steps}

1. **Lugares para árboles, tamaños y el resto de capas de WorldPainter**
   (integrado): los lugares Árboles y Bajo los árboles, la máscara Tamaño y su
   herramienta, los cuatro tamaños de cada tipo de árbol de los paquetes; cuevas, túneles,
   cubiertas del suelo personalizadas y capas combinadas desde un `.world`.
2. **Un único panel Capas y el bloqueo**: las secciones por lugar (mezclas
   de terreno, cubiertas del suelo, árboles y objetos, bajo los árboles, tamaños de árboles,
   anotaciones), cada fila con su ojo y su candado, un menú con
   Ajustes…, Pintar, Renombrar, Duplicar, Subir y Mover hacia abajo, Bloquear, Ocultar y
   Quitar, y un diálogo con los ajustes de una cubierta o una capa de árboles;
   los pinceles se saltan los bloques de una capa bloqueada (integrado).
3. **Bolsas subterráneas**: el lugar Subsuelo y su herramienta, capas de
   bolsas de cualquier bloque con su parte de la roca, tamaño y alturas
   (`PocketDef::block_at`, los mismos bloques para la exportación y cada recuento),
   y las bolsas subterráneas de WorldPainter desde un `.world`.
4. **Capas combinadas**: una capa que pinta varias a la vez (un
   terreno, un bioma, una cubierta, una capa de árboles, bolsas), cada una sobre su propia
   parte, con un editor propio; las capas combinadas de WorldPainter
   se convierten en una.
