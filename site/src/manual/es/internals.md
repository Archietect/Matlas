<!-- source: 8fa0ee2a84d821729b5558bd6b0d21d680441560 -->
# Cómo funciona Massif {#how-massif-works}

[← Volver al README](../README.md)

El modelo del mundo, los volúmenes esculpidos, el formato `.massif`, la importación de WorldPainter,
la exportación a Minecraft, la vista 3D y los mapas muy grandes.

## El modelo del mundo {#the-world-model}

Cada nivel de una dimensión es una cuadrícula dispersa de teselas de 128 × 128 columnas.
Cada columna guarda una altura superior (en 1/256 de bloque), una altura inferior para los
niveles en losa, un terreno, un nivel de fluido, un bioma, una cubierta del suelo y una capa
de objetos. Al componer los niveles de una columna
se obtiene una lista corta de tramos sólidos a lo largo de Y, que es una codificación por longitud de series de
la columna: el exportador convierte los tramos en bloques, la vista 3D en caras, y el
mapa muestra el de arriba.

Cada plano de una tesela es uniforme (sin reserva de memoria), codificado por longitud de series (flujos
separados, búsqueda en O(log n) sin descomprimir) o denso, y se vuelve a compactar
después de las ediciones. Las teselas están *calientes* (decodificadas y editables) o *frías*
(un único bloque comprimido, los mismos bytes que guarda el archivo); solo las teselas tocadas
recientemente se quedan decodificadas. Un mapa de montañas de 16.000 × 16.000 se genera en 5,6 s, ocupa
182 MB en disco (0,74 bytes por columna), y la herramienta que lo genera y lo guarda
llega como máximo a 236 MB de memoria.

## Volúmenes esculpidos {#sculpted-volumes}

Donde esculpes en 3D, la dimensión guarda un chunk de 16³ densidades (0–255,
sólido a partir de 128) que sustituye lo que los niveles componen dentro de ese cubo. Un chunk
nuevo empieza como una copia exacta de la composición, con la altura fraccionaria de la superficie
como densidad de los bloques de arriba —y se vuelve a leer de ellos, con una precisión de
1/255 de bloque—, de modo que esculpir nunca cambia nada fuera del pincel. Los chunks se comparten con copia en escritura, lo que hace que deshacer sea barato.
Cada bloque esculpido puede conservar un terreno propio: la materia empujada hacia fuera (un
saliente extruido, un voladizo, un bulto) toma el terreno de los bloques desde los que se
empujó, así que una pared de arena da un saliente de arena, mientras que el suelo que queda debajo
conserva el suyo: nada se estira desde el suelo hacia arriba. **Pintar** en 3D
también repinta la materia esculpida, igual que pintar el terreno en el mapa
(Pintar terreno, el pincel Degradado, Pintura auto): la materia esculpida sobre
las columnas pintadas vuelve a seguirlas, así que la pintura se ve en ella. La materia que no guarda terreno propio
sigue a la columna: el terreno de su superficie donde está abierta al cielo,
roca bajo cualquier otra cosa.

## El formato `.massif` {#the-massif-format}

Little-endian y pensado para el acceso aleatorio:

```text
header (64 bytes)   magic "MASSIF\x1a\n", format version, oldest reader version,
                    directory offset and CRC32C, file length, header CRC32C
tile frames         one zstd frame per tile, independent of the others
sections            META  world settings, registry and levels (zstd JSON)
                    TIDX  tile index of a level: x, z, offset, length, CRC32C
                    VOXL  sculpted chunks of a dimension (zstd): densities,
                          and the terrain of each block that keeps one
                    THMB  a JPEG picture of the map, for the Finder
directory           32 bytes per section: kind, id, offset, length, CRC32C, flags
```

Cada tesela y cada sección tiene su propia suma de comprobación. Los tipos de sección y los planos de
tesela desconocidos se saltan, de modo que el formato puede crecer sin romper archivos antiguos ni
lectores antiguos. El guardado es atómico (un archivo temporal que se renombra sobre el destino).

## Importación de WorldPainter {#worldpainter-import}

Un archivo `.world` es un flujo gzip (cuya cabecera lleva una miniatura JPEG)
que contiene un `ObjectOutputStream` de Java de un `World2`. Massif lo lee con su
propia implementación del protocolo de serialización de Java y convierte las teselas en
paralelo a medida que las lee. Se importan las alturas, los terrenos (los terrenos personalizados se reconstruyen
a partir de sus materiales mezclados), el agua, los biomas pintados, el Nether y el End,
la semilla, el punto de aparición y los límites de construcción (los mundos que WorldPainter hizo más altos que el
juego, hasta 2032 bloques, conservan su altura). Las
Playas (y Playas desnudas) de WorldPainter llegan tal como él las dibuja —hierba con manchas de
arena y grava, grandes, y de arcilla, pequeñas, a partir de un ruido de escalas
propias— en lugar de arena por todas partes. Las capas (árboles, vegetación, escarcha,
cuevas…), la lava y el techo, el suelo de cuevas y las dimensiones flotantes todavía
no; el informe de importación enumera lo que se dejó fuera.

## Exportación a Minecraft {#minecraft-export}

El exportador escribe `region/r.X.Z.mca` y `level.dat` para una versión del
juego. Los bloques de un chunk se calculan una sola vez y luego se guardan como
lo hace esa versión:

| Versiones | Chunks |
|---|---|
| 1.7.10 – 1.12.2 | Bloques numerados (un id y cuatro bits de datos), un bioma por columna, la luz del cielo calculada; 256 bloques de alto |
| 1.14 – 1.15 | Una paleta de estados de bloque con nombre por sección, índices empaquetados uno tras otro; biomas numerados, en celdas de 4 × 4 × 4 a partir de 1.15 |
| 1.16 – 1.17 | Lo mismo, con índices que ya no se reparten entre dos longs |
| 1.18 – 26.3 y posteriores | La disposición actual: paletas de bloques y de biomas, de −64 a 320, o la altura propia del mapa |

Los bloques y biomas que una versión aún no tiene se convierten en el más parecido que sí tiene
(la pizarra profunda es piedra antes de 1.17, el musgo es hierba, el barro es tierra gruesa…).
Las cubiertas del suelo crecen en lo alto de cada columna, después de sus bloques y de su
agua: en el aire sobre suelo seco, en el agua las que crecen allí,
solo sobre tierra las que la necesitan, donde la planta entera tiene sitio. Después,
los objetos que entran en el chunk, desde su tesela o desde las vecinas, se
colocan en él en un orden fijo, de modo que donde dos se encuentran gana el mismo a
ambos lados del borde de un chunk.
Las versiones más nuevas que la lista integrada se toman del propio juego cuando
está instalado (su jar dice qué versión de datos escribe). `level.dat`
conserva la forma de 1.18.2 para todas las versiones posteriores, que lo ponen al
día al abrir el mundo; 1.13 se deja fuera (ilumina los chunks a su
manera). Las regiones se construyen en paralelo (4.096 chunks en 0,15 s).
Alrededor del mapa, Minecraft genera terreno vanilla a partir de la semilla del mundo
o nada. Un mapa más alto (o más profundo) que el −64 a 320 del juego recibe
sus secciones hasta su techo y un paquete de datos, `massif_build_limits`, activado
en `level.dat`, que da al Overworld esa altura (Minecraft permite de −2032
a 2032; el formato del paquete de datos sigue a la versión). Las pruebas vuelven a leer las regiones de cada época con un
lector Anvil independiente y comparan los bloques con el modelo.

## La vista 3D {#the-3d-view}

La mayoría de las columnas de un mapa son un único tramo de suelo sobre el fondo del mundo: un
campo de alturas. La vista los guarda en texturas de la GPU, páginas de 1024 × 1024
columnas que contienen la altura y los colores de cada columna en 4 bytes, con una
pirámide de máximos (la columna más alta de cada cuadrado de 2 × 2, 4 × 4…). Un trazador de rayos en
el fragment shader baja por la pirámide, saltándose el aire sobre el
suelo, y se detiene en una columna, o en un cuadrado más pequeño que un píxel: todo el
mapa se dibuja bloque a bloque a cualquier distancia, sin nivel de detalle ni
«distancia de visión». Las demás columnas (voladizos, islas flotantes, cuevas abiertas
por un lado) y el agua se mallan por tesela, con las caras de la misma altura
y color fusionadas en instancias de 12 bytes; el trazador y las mallas comparten el búfer
de profundidad. Las teselas solo se reconstruyen donde el mundo cambió, las más cercanas primero.

En un mundo montañoso de WorldPainter de 100 MB y 6.144 × 6.144 bloques, todo el
mapa se construye en un segundo aproximadamente y ocupa 176 MB de memoria de la GPU; mallarlo
en su lugar habría requerido unos 58 millones de caras.

La vista del jugador en Esculpir 3D dibuja el aspecto del juego (`textures.rs`). Cada
cara y cada columna trazada dice también de qué está hecha: un *material*,
el índice de bloque del registro, o después de ellos una entrada de la paleta de un objeto;
el par de colores de una columna nombra su bloque superior y su suelo, y el byte superior
libre de una columna empaquetada guarda la profundidad del agua sobre ella. A partir del jar del
cliente que lee el panel Bloques, un atlas reúne las texturas de cada material
(arriba, lado y abajo, el eje de un tronco) en un único array de 16 × 16 con sus niveles
de detalle, y los shaders lo muestrean según la dirección y la altura de la cara
(la roca bajo el suelo se vuelve pizarra profunda por debajo de y 0). Lo iluminan como
lo hace el juego —su sombreado por cara en su gamma, las esquinas de la iluminación suave
a partir de las ocho columnas de alrededor, un nivel de luz menos por cada bloque bajo el agua—
y dibujan su cielo, su sol cuadrado, sus nubes (el `clouds.png` del jar, de cuatro bloques
de grosor a y 192, atravesadas celda a celda) y su niebla. Los bloques del pincel y el
bloque al que se mira también se marcan en los shaders, bloque a bloque. El aspecto del
juego cuesta unos 0,4 ms por imagen a 1.600 × 1.000 en un M4 (2,3 ms → 2,7).

El aspecto propio de las vistas (la Vista 3D y Esculpir 3D, Terreno) muestrea el mismo
atlas, con su propia luz, con el sombreado de esquinas de la iluminación
suave del juego. Cada aspecto es un shader propio —colores planos, texturizado, el
del juego—, de modo que Bajo no paga nada por texturas que no dibuja. Una cara superior
toma el tinte de lo que crece en ella: el color superior del par sobre el color desnudo
del bloque, y para las caras malladas el color de la cara sobre el propio del material
(una tabla junto al atlas). A lo lejos, un cuadrado de la pirámide de máximos más pequeño
que un píxel toma la media de las texturas de sus columnas (su último nivel de
detalle, que es aquello a lo que se desvanece una textura de cerca), así que el suelo cercano y
el lejano se unen sin costura. En un mapa de 16.384 × 16.384 bloques a
2.560 × 1.440 (M4, mejor de 12), las texturas cuestan de 0,5 a 1,9 ms por imagen mientras
la vista se mueve (Medio 5,2–6,4 → 5,7–7,5 ms, Alto 11,0–14,2 → 12,9–16,2),
y de 1 a 4 ms en la imagen dibujada una sola vez, un rayo por muestra, cuando se detiene; el
atlas ocupa de 0,1 a 0,3 MB de la memoria de la tarjeta.

Cada bloque de un mapa de 60.000 × 50.000 ocuparía unos 13 GB de texturas.
Pasadas 400 páginas (unos 1,9 GB), la vista guarda una columna cada 2, 4, 8 o 16
bloques —la más gruesa que cabe— y sigue dibujando el mapa entero: cada una de
sus teselas contiene otras tantas teselas del mapa, su agua dibujada como una superficie,
y los rayos recorren su cuadrícula más gruesa. La cabecera lo indica. Un mapa de
24.000 × 24.000 bloques (35.000 teselas) se muestra con una columna cada 2 bloques
en 672 MB, construido en 25 segundos, lo más cercano a la cámara primero.

### En OpenGL {#on-opengl}

wgpu dibuja con OpenGL donde ni Vulkan ni DirectX 12 pueden (una Intel HD
Graphics de 2013, una API gráfica descartada tras un arranque bloqueado), y OpenGL
hace menos. Las vistas dibujan en sRGB, que egui muestra como bytes tal cual: donde una
textura no puede verse en otro formato, un pequeño paso copia la imagen
en una textura propia, con los mismos bytes (`view_image.rs`). La
imagen multimuestreada se conserva hasta que se resuelve (el OpenGL de wgpu la descarta
antes, y la imagen salía vacía), una textura leída como array tiene al menos dos
capas (OpenGL toma una de una sola capa por una 2D normal),
la entrada de los fragmentos no lleva `@invariant`, que OpenGL ES rechaza, y
una imagen leída de vuelta se vuelve a esperar cuando OpenGL deja de esperar.

Las pruebas también se ejecutan sobre OpenGL en macOS, a través de ANGLE: la compilación de pruebas tiene
el `angle` de wgpu, y basta con encontrar `libEGL.dylib` y `libGLESv2.dylib` de ANGLE
(los incluyen Chrome y Firefox):

```
WGPU_BACKEND=gl DYLD_LIBRARY_PATH=<their folder> cargo test -p massif-app -- --test-threads=1
```

De una en una: ANGLE se cuelga con varios contextos OpenGL a la vez.

## Mapas muy grandes {#very-large-maps}

Las teselas se guardan comprimidas (frías) y se decodifican cuando hacen falta, así que un
mapa cuesta su tamaño comprimido. Medido en un mapa de colinas de 60.000 × 50.000
bloques (183.379 teselas): generado en 57 segundos con 10 núcleos, 1,2 GB
comprimido y 1,4 GB de memoria como máximo; un pincel de 400 bloques de ancho se aplica
en 2 ms; el mapa entero leído por el nodo Map de un grafo, a 512 × 512, en 2
segundos. Los mundos de WorldPainter se importan como un flujo: cada tesela se
convierte y se libera a medida que se lee.

## Áreas, paneles flotantes y el lado Render {#areas-floating-panels-and-the-render-side}

Un espacio de trabajo (`layout::Workspace`) es un árbol de áreas más `floating`, los
paneles sacados de él: cada uno conserva su id de área (para que una vista de mapa o una vista 3D
conserve su estado), su editor, y su posición y tamaño en puntos. Donde egui
puede abrir ventanas nativas (`!ctx.embed_viewports()`: eframe en macOS,
Windows, X11 y Wayland), cada uno es un viewport inmediato
(`MassifApp::float_window`, `ctx.show_viewport_immediate`), dibujado en la
misma pasada que la ventana principal mediante el mismo `area()` que un área acoplada,
con todo el estado de la aplicación: el único dispositivo wgpu y el único renderizador de eframe sirven
la superficie de cada viewport, así que los paint callbacks del mapa, de las vistas 3D
y del trazador de caminos funcionan allí igual que en la ventana principal. `Floating::screen`
indica entonces que su `pos` es la esquina exterior de la ventana en la pantalla y su
`size` el interior, releídos en cada pasada desde `ViewportInfo`; la posición del
builder se queda en la de apertura (`float_opened`), ya que egui mueve una
ventana cuya posición de builder cambia. Una ventana se abre donde se guardó
cuando su parte superior está en una pantalla existente (`screens::place`, las áreas de trabajo
de las pantallas desde AppKit o `EnumDisplayMonitors`; ninguna conocida en Linux, donde el
gestor de ventanas la coloca), y si no, entera en la pantalla de la ventana principal. Cerrar
la ventana vuelve a acoplar el panel. Las teclas pulsadas en ella pasan por
`shortcuts`, igual que en la ventana principal. Donde egui incrusta los viewports (el arnés
kittest, salvo que una prueba instale un renderizador sustituto), un panel flotante es
un `egui::Area` de orden intermedio sobre el panel central con una esquina para
redimensionarlo, y su posición en la ventana principal; `dock()` convierte las posiciones de
una a otra mediante la esquina interior de la ventana principal. `Layout::detach` y
`Layout::dock_back` mueven un área entre el árbol y `floating`; los paneles
flotantes se serializan con el espacio de trabajo, se renumeran cuando se duplica
y se borran cuando se restablece.

Cada espacio de trabajo pertenece a un lado (`Workspace::side`: `render`, si no
`terrain`, si no el lado Mundo). Los editores del lado Render son
`RenderView`, `RenderSky`, `RenderCamera`, `RenderOutput` y `Timeline`,
todos dibujados desde un único `render_side::RenderSide`; solo un área dibuja el
viewport en cada imagen (la primera), las demás indican dónde está.

### Trayectorias de cámara {#camera-paths}

`massif_core::animation::Animation` (guardado en `WorldMeta::animation`, y por tanto en
el archivo `.massif`) contiene fotogramas clave: un tiempo en segundos y una `Pose` (ojo,
objetivo, campo de visión vertical, hora). `Animation::sample(t)` da la pose
en cualquier momento: el ojo y el objetivo sobre una spline Catmull-Rom centrípeta
que pasa por las claves (con los extremos reflejados), el campo de visión y la hora suavizados
entre claves vecinas (la hora por el camino corto alrededor de la medianoche). El
panel Línea de tiempo la edita; mover su cabezal de reproducción pone la órbita, el
campo de visión y la hora del lado Render en `sample(playhead)`.

Queda por hacer, en orden:

- **Renderizar una secuencia**: para la imagen `n` de `frames()`, `sample(time_of(n))`,
  aplicarlo a la cámara y al sol, dibujar una imagen fija con las muestras pedidas (el
  camino de imagen fija de `RenderSide` lo hace), escribir `name_0001.png`…; progreso
  y Cancelar como para una imagen fija; después MP4/ProRes mediante `ffmpeg` cuando está en el
  PATH. El mismo bucle en `massif-cli` para renderizados por lotes.
- **Velocidad a lo largo de la trayectoria**: parametrización por longitud de arco, para que la
  cámara se mueva a velocidad uniforme, con una curva de suavizado por clave.
- **Claves de orientación**: alabeo, y una orientación independiente del objetivo
  (squad de cuaterniones) para tomas en vuelo libre.
- **Más valores animados**: distancia de enfoque y apertura, día del año,
  viento de las nubes (su deriva), exposición.
- **Deshacer** las ediciones de fotogramas clave, y una trayectoria de cámara dibujada en el viewport
  y en el mapa 2D.
