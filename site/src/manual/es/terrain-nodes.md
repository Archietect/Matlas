<!-- source: c12aa02b0e4ebe8e9f336a1353fca093dd02389d -->
# Nodos de los grafos de terreno {#terrain-graph-nodes}

<!-- Written by massif-terrain (format::catalog_markdown); do not edit by hand: `MASSIF_WRITE_DOCS=1 cargo test -p massif-terrain --test format` writes it again. -->

Todos los tipos de nodo que puede usar un grafo de terreno de Massif, con sus entradas, sus salidas, sus ajustes y un ejemplo. El JSON Schema de los grafos es `terrain-graph.schema.json`, junto a este archivo.

## Cómo se construye un grafo {#how-a-graph-is-built}

- Un grafo es un objeto JSON: `{ "format": "massif.terrain-graph", "version": 3, "terrain": { … }, "nodes": { … } }`. Solo `nodes` es obligatorio; `terrain` puede dar el tamaño del terreno, `size` (bloques de lado; si se omite, el del mapa), su semilla `seed` y su nivel del mar `sea_level`.
- Cada nodo tiene un id propio (letras, dígitos, `_` y `-`), con el que los demás lo nombran y que nunca cambia, y un `type` de este catálogo. `name` es lo que muestra el editor, y puedes cambiarlo libremente. Su orden no importa.
- Una entrada nombra lo que la alimenta: el nombre de un nodo (su primera salida), o `name.output` para otra de sus salidas. Una entrada opcional omitida vale lo que dice el catálogo; una obligatoria omitida hace fallar el nodo, y todo lo que le sigue.
- Los ajustes omitidos toman su valor por defecto; un número fuera del rango de un ajuste se devuelve a él, con un aviso.
- Las posiciones (puntos, curvas) son fracciones del lado del terreno, de 0 (oeste, norte) a 1 (este, sur). Las distancias, anchuras y alturas van en bloques, y un bloque equivale a un metro. Las alturas son absolutas: el mar está al nivel del mar del mundo (62 salvo que el mapa diga otra cosa), y Minecraft permite construir de y −64 a 320. Un mapa de 16k mide 16384 bloques de lado.
- Un nodo `output.map`, el Map Output, dice lo que recibe el mapa: su altura y, si quieres, su agua, su albedo, sus terrenos, sus biomas, su temperatura, su humedad, su vegetación, sus cuevas, sus capas y cualquier máscara (`mask.<name>`). Cada entrada que se deja vacía conserva lo que el mapa tiene, como dice el catálogo.
- Los conectores tienen tipos: altura (bloques), máscara (de 0 a 1), color, vector, terreno y bioma. Una altura y una máscara se alimentan entre sí tal cual; un color alimenta un número con su luminosidad, un número alimenta un color como un gris; un terreno o un bioma solo alimenta su propio tipo.
- Un ajuste marcado como controlable puede seguir un campo: conecta una altura o una máscara a la entrada `@<setting>`, y cada lugar toma el valor que el campo tiene allí.
- Las simulaciones (erosión, lluvia, humedad…) trabajan sobre todo el terreno a la resolución de las simulaciones; las vistas más finas llevan el cambio que hicieron.
- Una semilla omitida sale del id del nodo, de modo que dos nodos nunca se repiten entre sí; `terrain.seed` las cambia todas.
- Un compuesto es un nodo que contiene un grafo: `massif:<name>` (incluido con Massif, como `massif:mountain`) o `project:<name>` (definido bajo los `components` del documento, cada uno con su `label`, sus `inputs`, sus `outputs`, sus ajustes expuestos `exposed` y sus `nodes`; dentro, `in.<name>` nombra su entrada). Sus `params` son los ajustes que expone. `"bypass": true` deja un nodo fuera, y lo que alimenta toma su primera entrada.
- Los `frames` agrupan nodos bajo un título y un color (`#rrggbb`), y se anidan (`parent`); nunca cambian el terreno.
- `massif-cli terrain validate graph.json` dice lo que está mal, cada error con su ruta (`nodes.hills.params.hieght`) y el nombre que probablemente se quería. `massif-cli terrain patch` cambia un grafo paso a paso: `add`, `set`, `link`, `unlink`, `remove`, `rename` (el nombre mostrado), `bypass`, `frame`, `unframe`, `group` (nodos en un nuevo compuesto), `ungroup`, `expose`, `unexpose`, `inside` (pasos dentro de un compuesto), `port`, `unport`, `output`, `unoutput` (las entradas y salidas de un compuesto), `fork` (una copia editable de un compuesto incluido), o un JSON Patch.

## Conectores {#sockets}

| Tipo | Lleva | Alimenta |
|---|---|---|
| `height` | Alturas del suelo, en bloques. | `height`, `mask`, `color` |
| `mask` | Un valor de 0 a 1 en cada lugar: dónde está algo, y cuánto. | `height`, `mask`, `color` |
| `color` | Un color en cada lugar. | `height`, `mask`, `color` |
| `vector` | Una dirección y su fuerza en cada lugar: el viento, el sentido en que fluye el agua. | `vector` |
| `terrain` | Un terreno (el material de los bloques) en cada lugar. | `terrain` |
| `biome` | Un bioma del juego en cada lugar. | `biome` |
| `layer` | Una capa pintada del mundo en cada lugar (cobertura del suelo, objetos, bolsas, cuevas, anotaciones), y con qué intensidad. | `layer` |
| `points` | Dónde están las cosas: puntos con un giro, una escala, un tipo y números propios. | `points` |
| `splines` | Líneas a través del terreno: caminos, ríos, muros, cada una con una anchura y un tipo. | `splines` |
| `footprints` | El suelo que ocupan las cosas: rectángulos de columnas, con el lado al que miran y su entrada. | `footprints` |
| `instances` | Lo que hay allí: un edificio de un pack, una estructura del juego, un objeto, cada uno colocado y girado. | `instances` |
| `density` | Un campo en el volumen, negativo dentro de la materia: cuevas, arcos, salientes. | `density` |

## Entradas {#inputs}

### Mapa — `input.map` {#map--inputmap}

El mapa tal como está: su suelo, su agua, sus terrenos y biomas, leídos de nuevo cada vez que el mapa cambia. Parte del mapa que pintaste o importaste: pásale la erosión, pon ríos en sus valles, coloréalo según su relieve, conserva sus terrenos donde lo diga una máscara. Agua vale 1 donde el agua cubre el suelo, Nivel es la superficie del agua. Los niveles que escribe el propio grafo quedan fuera.

Lee el mapa tal como está, y lo sigue cuando cambia.

Salidas:

- `height` (altura) — La altura del suelo.
- `water` (máscara) — 1 donde el agua cubre el suelo.
- `level` (altura) — La superficie del agua donde hay agua, la del suelo en el resto.
- `terrain` (terreno) — El terreno de cada columna.
- `biome` (bioma) — El bioma de cada columna.
- `color` (color) — Los colores de los terrenos.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "map": { "type": "input.map" },
    "out": { "type": "output.map", "inputs": { "height": "map" } }
  }
}
```

### Heightmap — `input.heightmap` {#heightmap--inputheightmap}

Una imagen de mapa de alturas convertida en relieve: negro en Bajo, blanco en Alto, colocada sobre un rectángulo del terreno. Elige el archivo (PNG, TIFF, JPEG, BMP, OpenEXR o un RAW cuadrado de muestras de 16 bits; los grises de 16 bits y los flotantes de EXR conservan su precisión, el valor más bajo de un EXR en negro y el más alto en blanco), y luego dónde se coloca: X, Z, Ancho y Profundidad como fracciones del terreno, Rotación, y cómo se ajusta su forma. Fuera de ella, el relieve es Bajo (o la imagen se repite cuando Tile está activado); la salida Máscara dice dónde está la imagen, desvaneciéndose a lo largo de Edge fade, para mezclar varios mapas de alturas o un mapa de alturas con un relieve generado.

Lee los archivos que nombran sus ajustes, y los sigue cuando cambian.

Salidas:

- `height` (altura) — El relieve que da la imagen.
- `mask` (máscara) — 1 donde está la imagen, desvaneciéndose en sus bordes.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `file` | archivo | — | .png, .tif, .tiff, .jpg, .jpeg, .bmp, .raw, .r16, .exr | El mapa de alturas: una imagen (los grises de 16 bits conservan su precisión), un OpenEXR de flotantes (su valor más bajo en negro, el más alto en blanco) o un RAW cuadrado de muestras de 16 bits. |
| `low` | número | 40 | -2048 a 4096 bloques | La altura que representa el negro, en bloques. Normalmente de -64 a 320. |
| `high` | número | 200 | -2048 a 4096 bloques | La altura que representa el blanco, en bloques. Normalmente de -64 a 320. |
| `x` | número | 0 | -4 a 4 fracción del lado del terreno | Dónde está el borde oeste de la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de -0.5 a 1.5. |
| `z` | número | 0 | -4 a 4 fracción del lado del terreno | Dónde está el borde norte de la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de -0.5 a 1.5. |
| `width` | número | 1 | 0.001 a 16 fracción del lado del terreno | Qué ancha es la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de 0.01 a 2. |
| `depth` | número | 1 | 0.001 a 16 fracción del lado del terreno | Qué profunda (de norte a sur) es la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de 0.01 a 2. |
| `rotation` | número | 0 | -180 a 180 grados | Cuánto gira la imagen alrededor de su centro, en grados. |
| `fit` | opción | `stretch` | `stretch`, `contain`, `cover` | Cómo encaja la forma de la imagen con la del rectángulo. `stretch`: la imagen llena el rectángulo, estirada si su forma es distinta. `contain`: la imagen entera dentro del rectángulo, conservando su forma. `cover`: el rectángulo lleno, conservando la forma de la imagen, con sus bordes recortados. |
| `edge` | número | 0 | 0 a 16000 bloques | Hasta qué distancia dentro de sus bordes se desvanece la máscara de la imagen, en bloques. Normalmente de 0 a 1000. |
| `tile` | booleano | false |  | Repite la imagen más allá de su rectángulo. |
| `invert` | booleano | false |  | Lee el blanco como bajo y el negro como alto. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "heightmap": { "type": "input.heightmap", "params": { "file": "heightmap.png" } },
    "out": { "type": "output.map", "inputs": { "height": "heightmap" } }
  }
}
```

### Image — `input.image` {#image--inputimage}

Una imagen leída como máscara (uno de sus canales, sobre un rango) y como colores: un mapa de temperatura o de lluvia, una máscara pintada, un mapa de colores por satélite. Elige el archivo y dónde se coloca, como para un mapa de alturas. Channel elige cuál de sus valores se convierte en la máscara, Bajo y Alto los valores que se leen como 0 y 1 (un mapa de temperatura guardado de −30 a 45 °C se lee con Bajo −30 y Alto 45 en una máscara de temperatura). La salida Color da sus colores, para el Albedo del Map Output.

Lee los archivos que nombran sus ajustes, y los sigue cuando cambian.

Salidas:

- `mask` (máscara) — El canal leído, de 0 a 1.
- `color` (color) — Los colores de la imagen.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `file` | archivo | — | .png, .tif, .tiff, .jpg, .jpeg, .bmp, .exr | La imagen: un mapa del clima, una máscara pintada, un mapa de colores. |
| `channel` | opción | `luminance` | `luminance`, `red`, `green`, `blue`, `alpha` | Cuál de los valores de la imagen forma la máscara. `luminance`: el brillo de la imagen. `red`: el canal rojo. `green`: el canal verde. `blue`: el canal azul. `alpha`: el canal alfa (opacidad). |
| `low` | número | 0 | -1000 a 1000 | El valor que se lee como 0. Normalmente de 0 a 1. |
| `high` | número | 1 | -1000 a 1000 | El valor que se lee como 1. Normalmente de 0 a 1. |
| `invert` | booleano | false |  | Invierte la máscara. |
| `x` | número | 0 | -4 a 4 fracción del lado del terreno | Dónde está el borde oeste de la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de -0.5 a 1.5. |
| `z` | número | 0 | -4 a 4 fracción del lado del terreno | Dónde está el borde norte de la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de -0.5 a 1.5. |
| `width` | número | 1 | 0.001 a 16 fracción del lado del terreno | Qué ancha es la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de 0.01 a 2. |
| `depth` | número | 1 | 0.001 a 16 fracción del lado del terreno | Qué profunda (de norte a sur) es la imagen, como fracción del terreno. En fracción del lado del terreno. Normalmente de 0.01 a 2. |
| `rotation` | número | 0 | -180 a 180 grados | Cuánto gira la imagen alrededor de su centro, en grados. |
| `fit` | opción | `stretch` | `stretch`, `contain`, `cover` | Cómo encaja la forma de la imagen con la del rectángulo. `stretch`: la imagen llena el rectángulo, estirada si su forma es distinta. `contain`: la imagen entera dentro del rectángulo, conservando su forma. `cover`: el rectángulo lleno, conservando la forma de la imagen, con sus bordes recortados. |
| `tile` | booleano | false |  | Repite la imagen más allá de su rectángulo. |
| `outside` | número | 0 | 0 a 1 | El valor de la máscara fuera de la imagen. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "image": { "type": "input.image", "params": { "file": "heightmap.png" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "image" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### World file (1.2) — `legacy.file_input` {#world-file-12--legacyfile_input}

Un mundo importado (el .world de WorldPainter, el .massif de Massif): su superficie, su agua y sus colores. Path es el archivo del mundo; Ajustar lo estira sobre el terreno, o lo coloca a sus propios bloques. Bajo y Alto son las alturas que representan el negro y el blanco de un mapa de alturas (Heightmap los lee mejor).

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Lee los archivos que nombran sus ajustes, y los sigue cuando cambian.

Salidas:

- `height` (altura) — La superficie del mundo.
- `water` (máscara) — Dónde hay agua.
- `colour` (color) — El color de su suelo.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `path` | archivo | — | .world, .massif, .png, .r16, .r32 | El archivo. |
| `low` | número | 40 | -4096 a 4096 bloques | La altura que representa el negro. En bloques. |
| `high` | número | 220 | -4096 a 4096 bloques | La altura que representa el blanco. En bloques. |
| `fit` | booleano | true |  | Estirado sobre el terreno, o a sus propios bloques. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "file_input": { "type": "legacy.file_input", "params": { "path": "heightmap.png" } },
    "out": { "type": "output.map", "inputs": { "height": "file_input" } }
  }
}
```

## Primitivas {#primitives}

### Constante — `pattern.constant` {#constant--patternconstant}

La misma altura en todas partes. Un suelo plano a una altura: un punto de partida sobre el que construir, o un nivel que combinar con otro relieve.

Salidas:

- `height` (altura) — La altura, en todas partes.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `value` | número | 64 | -2048 a 4096 bloques | La altura del suelo en todas partes, en bloques. Normalmente de -64 a 320. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "constant": { "type": "pattern.constant" },
    "out": { "type": "output.map", "inputs": { "height": "constant" } }
  }
}
```

### Ruido — `noise.fbm` {#noise--noisefbm}

Ruido fractal: relieve a todas las escalas, desde sus mayores formas hasta el detalle fino. La base de la mayoría de los paisajes. Escala es el tamaño de las formas mayores; cada octava añade detalle la mitad de grande (lacunaridad) y más débil (rugosidad). Ondulado da colinas, Afilado crestas de montaña, Billowy montículos redondeados. Altura es la distancia entre los puntos más bajos y los más altos, Base dónde están los más bajos.

Salidas:

- `height` (altura) — El relieve, de Base a Base + Altura.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `style` | opción | `fbm` | `fbm`, `ridged`, `billow` | Cómo se suman las octavas. `fbm`: octavas sumadas: colinas y valles suaves. `ridged`: octavas plegadas en crestas afiladas, con crestas más finas que se ramifican donde las más gruesas son altas: cordilleras. `billow`: octavas plegadas al revés: montículos hinchados y redondeados con pliegues entre ellos. |
| `scale` | número | 1000 | 2 a 65536 bloques | Bloques que miden las formas mayores. Normalmente de 16 a 8000. |
| `height` | número | 200 | 0 a 4096 bloques | La distancia entre los puntos más bajos y los más altos, en bloques. Normalmente de 0 a 1000. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 40 | -2048 a 4096 bloques | La altura de los puntos más bajos, en bloques. Normalmente de -64 a 320. Un campo conectado a la entrada `@base` lo controla lugar por lugar. |
| `octaves` | entero | 8 | 1 a 16 | Octavas sumadas: cada una añade detalle el doble de fino. |
| `roughness` | número | 0.5 | 0.05 a 0.95 | Qué fuerte es cada octava respecto a la anterior: cuanto más alto, más rugoso. |
| `lacunarity` | número | 2 | 1.2 a 4 | Cuánto más fina es cada octava que la anterior. |
| `offset_x` | número | 0 | -1000000 a 1000000 bloques | Desplaza el ruido hacia el este, en bloques. Normalmente de -10000 a 10000. |
| `offset_z` | número | 0 | -1000000 a 1000000 bloques | Desplaza el ruido hacia el sur, en bloques. Normalmente de -10000 a 10000. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "fbm": { "type": "noise.fbm" },
    "out": { "type": "output.map", "inputs": { "height": "fbm" } }
  }
}
```

### Eroded noise — `noise.eroded` {#eroded-noise--noiseeroded}

Ruido fractal cuyo detalle fino se desvanece en las pendientes y se concentra en las alturas: laderas suaves, valles ramificados, el aspecto de un relieve erosionado sin simularlo. Cada octava se debilita donde las más gruesas tienen pendiente (según Iñigo Quilez), de modo que las pendientes quedan suaves y el detalle permanece en las crestas y en las hondonadas. Erosión es con qué fuerza. Una base rápida para colinas y montañas viejas, o una máscara que sigue la estructura del relieve.

Salidas:

- `height` (altura) — El relieve, de Base a Base + Altura.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `scale` | número | 1200 | 2 a 65536 bloques | Bloques que miden las formas mayores. Normalmente de 16 a 8000. |
| `height` | número | 120 | 0 a 4096 bloques | La distancia entre los puntos más bajos y los más altos, en bloques. Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 62 | -2048 a 4096 bloques | La altura de los puntos más bajos, en bloques. Normalmente de -64 a 320. Un campo conectado a la entrada `@base` lo controla lugar por lugar. |
| `erosion` | número | 1.5 | 0 a 6 | Con qué fuerza las pendientes suavizan las octavas más finas. |
| `roughness` | número | 0.5 | 0.05 a 0.95 | Qué fuerte es cada octava respecto a la anterior. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "eroded": { "type": "noise.eroded" },
    "out": { "type": "output.map", "inputs": { "height": "eroded" } }
  }
}
```

### Celdas — `noise.cells` {#cells--noisecells}

Ruido celular (Voronoi): puntos repartidos uno por celda, y un valor según dónde cae una muestra entre ellos: hoyos, almohadas, crestas a lo largo de los bordes o un mosaico. Escala es la distancia entre los puntos, Irregularidad cuánto se apartan de una cuadrícula. Distancia hace hoyos redondos alrededor de los puntos, Bordes crestas entre celdas (barro seco, roca agrietada), Celdas un mosaico de piezas planas (terrazas, campos). Altura y Base colocan el resultado en bloques; para una máscara, 1 y 0.

Salidas:

- `height` (altura) — Las celdas, de Base a Base + Altura.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `mode` | opción | `edges` | `f1`, `f2`, `edges`, `cells` | Qué valor toma una muestra. `f1`: la distancia al punto más cercano: hoyos redondos alrededor de cada punto, alto entre ellos. `f2`: la distancia al segundo punto más cercano: celdas suaves, como almohadas. `edges`: la distancia al borde entre dos celdas: crestas a lo largo de los bordes (grietas al invertirlo). `cells`: un valor por celda: un mosaico de piezas planas. |
| `scale` | número | 300 | 2 a 65536 bloques | La distancia entre los puntos, en bloques. Normalmente de 8 a 4000. |
| `jitter` | número | 0.9 | 0 a 1 | Cuánto se apartan los puntos de una cuadrícula. |
| `height` | número | 1 | -4096 a 4096 bloques | La distancia entre los valores más bajos y los más altos (1 para una máscara). En bloques. Normalmente de 0 a 200. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 0 | -2048 a 4096 bloques | El valor más bajo (0 para una máscara). En bloques. Normalmente de -64 a 320. Un campo conectado a la entrada `@base` lo controla lugar por lugar. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "cells": { "type": "noise.cells" },
    "out": { "type": "output.map", "inputs": { "height": "cells" } }
  }
}
```

### Degradado — `pattern.gradient` {#gradient--patterngradient}

Un valor que sube de un punto a otro, en línea recta o alrededor del primero: inclina un relieve, desvanece una máscara hacia una costa, levanta una cúpula. Coloca los dos extremos en el visor: el valor es 0 en el primero y 1 en el segundo (Radial: 0 en el primero, 1 a la distancia del segundo), con la forma que le da el Profile; Altura y Base lo colocan en bloques. Multiplica un relieve por él para que se desvanezca, o súmalo para inclinar la tierra hacia el mar.

Salidas:

- `value` (máscara) — De Base en el primer punto a Base + Altura en el segundo.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `kind` | opción | `linear` | `linear`, `radial` | En línea recta, o alrededor del primer punto. `linear`: del primer punto al segundo, en línea recta. `radial`: desde el primer punto hacia fuera, llegando a 1 a la distancia del segundo. |
| `ends` | puntos | ninguno | hasta 2; cada uno `x`, `z` | Dónde el valor es 0, y luego dónde es 1, colocados en el visor. |
| `profile` | perfil | `[[0.0,0.0],[1.0,1.0]]` |  | Cómo sube el valor desde el primer punto (izquierda) hasta el segundo (derecha). |
| `height` | número | 1 | -4096 a 4096 bloques | El valor en el segundo punto, sobre Base (1 para una máscara). En bloques. Normalmente de -200 a 200. |
| `base` | número | 0 | -2048 a 4096 bloques | El valor en el primer punto (0 para una máscara). En bloques. Normalmente de -64 a 320. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "gradient": { "type": "pattern.gradient", "params": { "ends": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.value": "gradient" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Forma — `pattern.shape` {#shape--patternshape}

Una forma geométrica como máscara: un disco, un cuadrado, un polígono o una estrella, con el borde tan suave como quieras. Coloca su centro en el visor; Radio es su tamaño, Softness hasta dónde se desvanece su borde (0, nítido), Ángulo la gira. Úsala para mantener algo dentro de una zona, para levantar una plataforma, para cortar una hondonada como un cráter.

Salidas:

- `mask` (máscara) — 1 dentro de la forma, 0 fuera.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `shape` | opción | `circle` | `circle`, `square`, `polygon`, `star` | La forma. `circle`: un disco. `square`: un cuadrado, girado según Ángulo. `polygon`: un polígono regular de Sides lados. `star`: una estrella de Sides puntas. |
| `center` | puntos | ninguno | hasta 1; cada uno `x`, `z` | Dónde está el centro de la forma, colocado en el visor. |
| `radius` | número | 1000 | 1 a 65536 bloques | Hasta dónde llega la forma desde su centro, en bloques. Normalmente de 10 a 8000. |
| `softness` | número | 200 | 0 a 16000 bloques | Hasta dónde se desvanece el borde, en bloques. Normalmente de 0 a 2000. |
| `sides` | entero | 6 | 3 a 32 | Cuántos lados (o puntas) tiene un polígono (o una estrella). |
| `angle` | número | 0 | -180 a 180 grados | Cuánto gira la forma, en grados. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "shape" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "shape": { "type": "pattern.shape", "params": { "center": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Rocks (1.2) — `legacy.rocks` {#rocks-12--legacyrocks}

Detalle rocoso en torno a 0, para añadir a un relieve. Escala es el tamaño de las rocas, Altura cuánto se elevan, Nitidez de rocas redondeadas (0) a peñascos afilados (1). Añádelo a un relieve con Fundir.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Salidas:

- `out` (altura) — Las rocas, en torno a 0.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `scale` | número | 90 | 2 a 8000 bloques | El tamaño de las rocas. En bloques. |
| `height` | número | 12 | 0 a 1000 bloques | Cuánto se elevan. En bloques. |
| `sharpness` | número | 0.6 | 0 a 1 | De rocas redondeadas (0) a peñascos afilados (1). |
| `seed` | entero | 10 | 0 a 4294967295 | Otra semilla las coloca de otra manera. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rocks" } },
    "rocks": { "type": "legacy.rocks" }
  }
}
```

## Formas {#shapes}

### Montaña — `mountain.single` {#mountain--mountainsingle}

Una montaña en el centro del terreno, una cumbre con aristas que bajan por sus laderas: ligera, rápida y una base para la erosión. Escala es lo ancha que es la montaña en su pie, Altura lo alto que sube su cumbre; Estilo le da su carácter y Bulk lo maciza que es. Se alza en el centro del terreno y sube desde 0: muévela, gírala y cópiala con Transformar, pon varias una junto a otra con Combinar (Máx), y dale sus valles con la erosión. Reduce details deja fuera el relieve más fino, para una vista previa más rápida o para que lo cree la erosión.

Salidas:

- `height` (altura) — La montaña, desde 0 en su pie.
- `mask` (máscara) — 1 en la montaña, desvaneciéndose hasta 0 en su pie.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `scale` | número | 1500 | 32 a 65536 bloques | Lo ancha que es la montaña en su pie, en bloques. Normalmente de 128 a 8000. |
| `height` | número | 240 | 0 a 4096 bloques | Lo alto que sube su cumbre, en bloques. Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `style` | opción | `basic` | `basic`, `eroded`, `old`, `alpine`, `strata` | El carácter de la montaña. `basic`: una cumbre con aristas que bajan de ella. `eroded`: barrancos entre las aristas, como los desgastaría el agua. `old`: desgastada: una cima redondeada y hombros anchos. `alpine`: crestas afiladas y paredes empinadas alrededor de una cumbre puntiaguda. `strata`: dispuesta en estratos de roca: repisas a lo largo de sus laderas. |
| `bulk` | opción | `medium` | `low`, `medium`, `high` | Lo maciza que es, de un pico esbelto a un macizo ancho. `low`: un pico esbelto: las laderas caen desde la cumbre. `medium`: entre ambos. `high`: una montaña maciza: alta hasta sus bordes. |
| `reduce_details` | booleano | false |  | Deja fuera el relieve más fino: más rápido, y más suave para que trabaje la erosión. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "single" } },
    "single": { "type": "mountain.single" }
  }
}
```

### Alpine mountains — `mountain.alpine` {#alpine-mountains--mountainalpine}

Montañas jóvenes y afiladas: cumbres piramidales, aristas como cuchillas y valles profundos, como los Alpes o el Himalaya. Montañas sobre una zona: cumbres separadas más o menos por Peak spacing, unidas por aristas, con valles entre ellas y el relieve de tamaño Detalle en sus laderas. Conecta una máscara a Zona para decir dónde se alzan (una zona pintada, la tierra de una costa), o deja que Cobertura las reparta. Altura es la altura de las cumbres sobre Base; el Profile da forma al macizo desde sus bordes hasta su corazón. Pasa la erosión después para tener valles excavados por el agua.

Entradas:

- `area` (máscara, opcional) — Dónde se alzan las montañas, de 0 a 1 (donde dice Cobertura, si no está conectada).

Salidas:

- `height` (altura) — Las montañas sobre Base.
- `mask` (máscara) — 1 en las montañas, desvaneciéndose hasta 0 en su pie.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `height` | número | 220 | 0 a 4096 bloques | Lo alto que suben las cumbres sobre Base, en bloques (un mundo de Minecraft acaba en 320 salvo que un paquete de datos lo suba). Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo al pie de las montañas, en bloques (0 para añadirlas a otro relieve). Normalmente de -64 a 320. |
| `peak_spacing` | número | 500 | 64 a 16000 bloques | La distancia entre las cumbres, en bloques. Normalmente de 200 a 4000. |
| `coverage` | número | 0.55 | 0 a 1 | Cuánto del terreno cubren las montañas cuando Zona no está conectada. |
| `profile` | perfil | `[[0.0,0.0],[0.3,0.08],[0.65,0.5],[1.0,1.0]]` |  | La forma de las laderas, desde el pie (izquierda) hasta la cresta (derecha). |
| `sharpness` | número | 0.8 | 0 a 1 | 0 da crestas redondeadas y valles suaves, 1 aristas como cuchillas. |
| `roughness` | número | 0.55 | 0 a 1 | Cuánto relieve pequeño llevan las laderas. |
| `detail` | número | 160 | 16 a 8000 bloques | El tamaño del mayor relieve en las laderas (aristas, barrancos), en bloques. Normalmente de 32 a 2000. |
| `warp` | número | 0.35 | 0 a 1 | Cuánto se apartan de la recta las líneas de las montañas. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "alpine": { "type": "mountain.alpine" },
    "out": { "type": "output.map", "inputs": { "height": "alpine" } }
  }
}
```

### Rounded mountains — `mountain.rounded` {#rounded-mountains--mountainrounded}

Montañas viejas y desgastadas: cumbres redondeadas, hombros anchos y valles suaves, como los Apalaches o los Vosgos. Montañas sobre una zona: cumbres separadas más o menos por Peak spacing, unidas por aristas, con valles entre ellas y el relieve de tamaño Detalle en sus laderas. Conecta una máscara a Zona para decir dónde se alzan (una zona pintada, la tierra de una costa), o deja que Cobertura las reparta. Altura es la altura de las cumbres sobre Base; el Profile da forma al macizo desde sus bordes hasta su corazón. Pasa la erosión después para tener valles excavados por el agua.

Entradas:

- `area` (máscara, opcional) — Dónde se alzan las montañas, de 0 a 1 (donde dice Cobertura, si no está conectada).

Salidas:

- `height` (altura) — Las montañas sobre Base.
- `mask` (máscara) — 1 en las montañas, desvaneciéndose hasta 0 en su pie.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `height` | número | 120 | 0 a 4096 bloques | Lo alto que suben las cumbres sobre Base, en bloques (un mundo de Minecraft acaba en 320 salvo que un paquete de datos lo suba). Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo al pie de las montañas, en bloques (0 para añadirlas a otro relieve). Normalmente de -64 a 320. |
| `peak_spacing` | número | 800 | 64 a 16000 bloques | La distancia entre las cumbres, en bloques. Normalmente de 200 a 6000. |
| `coverage` | número | 0.6 | 0 a 1 | Cuánto del terreno cubren las montañas cuando Zona no está conectada. |
| `profile` | perfil | `[[0.0,0.0],[0.3,0.3],[0.7,0.82],[1.0,1.0]]` |  | La forma de las laderas, desde el pie (izquierda) hasta la cresta (derecha). |
| `sharpness` | número | 0.12 | 0 a 1 | 0 da crestas redondeadas y valles suaves, 1 aristas como cuchillas. |
| `roughness` | número | 0.4 | 0 a 1 | Cuánto relieve pequeño llevan las laderas. |
| `detail` | número | 260 | 16 a 8000 bloques | El tamaño del mayor relieve en las laderas (aristas, barrancos), en bloques. Normalmente de 32 a 2000. |
| `warp` | número | 0.35 | 0 a 1 | Cuánto se apartan de la recta las líneas de las montañas. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rounded" } },
    "rounded": { "type": "mountain.rounded" }
  }
}
```

### Cordillera — `mountain.range` {#mountain-range--mountainrange}

Una cordillera a lo largo de una línea dibujada en el terreno: una cresta de cumbres y collados, con aristas laterales que bajan hasta su pie. Dibuja la Spine en el visor: la cresta la sigue, con cumbres separadas más o menos por Peak spacing y collados entre ellas (Saddles: qué profundos), y aristas laterales (Spurs) bajan por las laderas cada Spur spacing, con valles entre ellas. Ancho es la anchura de la cordillera de pie a pie; cada punto de la línea puede hacerla más alta o más ancha allí. Asymmetry hace un lado más empinado (positivo: la izquierda del sentido en que va la línea). Combínala con una costa o una llanura con Máx, o con Añadir con Base 0.

Salidas:

- `height` (altura) — La cordillera sobre Base.
- `mask` (máscara) — 1 en las montañas, desvaneciéndose hasta 0 en su pie.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `spine` | curva | ninguna | cada uno `x`, `z`, `height`, `width` | La línea que sigue la cresta, dibujada en el visor; cada punto puede hacer la cordillera más alta o más ancha allí. |
| `height` | número | 230 | 0 a 4096 bloques | Lo alto que suben las cumbres sobre Base, en bloques (un mundo de Minecraft acaba en 320 salvo que un paquete de datos lo suba). Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo al pie de las montañas, en bloques (0 para añadirlas a otro relieve). Normalmente de -64 a 320. |
| `width` | número | 1800 | 64 a 32000 bloques | Lo ancha que es la cordillera de pie a pie, en bloques. Normalmente de 300 a 10000. |
| `profile` | perfil | `[[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]` |  | La forma de las laderas, desde el pie (izquierda) hasta la cresta (derecha). |
| `peak_spacing` | número | 450 | 32 a 16000 bloques | La distancia entre las cumbres a lo largo de la cresta, en bloques. Normalmente de 100 a 4000. |
| `saddles` | número | 0.45 | 0 a 1 | Cuánto baja la cresta entre las cumbres. |
| `spurs` | número | 0.6 | 0 a 1 | Con qué fuerza bajan las aristas laterales por las laderas, con valles entre ellas. |
| `spur_spacing` | número | 260 | 32 a 8000 bloques | La distancia entre las aristas laterales, en bloques. Normalmente de 100 a 2000. |
| `asymmetry` | número | 0 | -1 a 1 | Hace una ladera más ancha y suave, y la otra más empinada: un valor positivo ensancha la izquierda del sentido en que va la línea. |
| `sharpness` | número | 0.75 | 0 a 1 | 0 da crestas redondeadas y valles suaves, 1 aristas como cuchillas. |
| `roughness` | número | 0.5 | 0 a 1 | Cuánto relieve pequeño llevan las laderas. |
| `detail` | número | 150 | 16 a 8000 bloques | El tamaño del mayor relieve en las laderas (aristas, barrancos), en bloques. Normalmente de 32 a 2000. |
| `warp` | número | 0.35 | 0 a 1 | Cuánto se apartan de la recta las líneas de las montañas. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "range" } },
    "range": { "type": "mountain.range", "params": { "spine": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Cumbres — `mountain.peaks` {#peaks--mountainpeaks}

Cumbres colocadas a mano, cada una con su altura y su alcance: cuernos con aristas que bajan desde la cima. Coloca las cumbres en el visor; cada una tiene su propia altura y su propio radio. Arêtes es cuántas aristas principales bajan de cada cumbre (3 o 4 para un cuerno como el Cervino), Arête strength qué tan hondas se excavan las caras entre ellas. Donde se juntan cumbres gana la más alta, con un collado entre ellas. Añádelas a una cordillera o a un macizo para tener la montaña que todos deben reconocer.

Salidas:

- `height` (altura) — Las cumbres sobre Base.
- `mask` (máscara) — 1 en las montañas, desvaneciéndose hasta 0 en su pie.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `peaks` | puntos | ninguno | hasta 64; cada uno `x`, `z`, `height`, `radius` | Las cumbres, colocadas en el visor, cada una con su altura y su radio. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo al pie de las montañas, en bloques (0 para añadirlas a otro relieve). Normalmente de -64 a 320. |
| `profile` | perfil | `[[0.0,0.0],[0.25,0.14],[0.6,0.62],[1.0,1.0]]` |  | La forma de las laderas, desde el pie (izquierda) hasta la cresta (derecha). |
| `aretes` | entero | 4 | 2 a 8 | Cuántas aristas principales bajan de cada cumbre. |
| `arete_strength` | número | 0.7 | 0 a 1 | Qué tan hondas se excavan las caras entre las aristas: 0 un cono redondo, 1 aristas afiladas sobre circos profundos. |
| `sharpness` | número | 0.8 | 0 a 1 | 0 da crestas redondeadas y valles suaves, 1 aristas como cuchillas. |
| `roughness` | número | 0.5 | 0 a 1 | Cuánto relieve pequeño llevan las laderas. |
| `detail` | número | 120 | 16 a 8000 bloques | El tamaño del mayor relieve en las laderas (aristas, barrancos), en bloques. Normalmente de 32 a 2000. |
| `warp` | número | 0.35 | 0 a 1 | Cuánto se apartan de la recta las líneas de las montañas. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "peaks" } },
    "peaks": { "type": "mountain.peaks", "params": { "peaks": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Volcán — `mountain.volcano` {#volcano--mountainvolcano}

Volcanes colocados a mano: estratovolcanes empinados, volcanes en escudo anchos, calderas o conos de ceniza, con un cráter, cárcavas por sus laderas y conos más pequeños sobre ellas. Coloca cada volcán en el visor con su altura y su radio. El tipo fija su perfil; Cráter es la anchura del cráter como fracción del radio (la de una caldera es mayor), Profundidad del cráter cuánto por debajo del borde está su fondo. Las Cárcavas son los canales que las antiguas coladas excavaron por las laderas; Conos añade bocas más pequeñas sobre ellas. En una isla, toma el Máx con el fondo marino.

Salidas:

- `height` (altura) — Los volcanes sobre Base.
- `mask` (máscara) — 1 en la forma del relieve, 0 a su alrededor.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `volcanoes` | puntos | ninguno | hasta 16; cada uno `x`, `z`, `height`, `radius` | Los volcanes, colocados en el visor, cada uno con su altura y su radio. |
| `kind` | opción | `strato` | `strato`, `shield`, `caldera`, `cinder` | El tipo de volcán: su perfil y su cráter. `strato`: empinado y cóncavo, con un pequeño cráter en la cima: el Fuji, el Etna. `shield`: ancho y suave, con la cima como una cúpula amplia con un pozo: el Mauna Loa. `caldera`: un volcán cuya cima se hundió: un cráter ancho de fondo plano rodeado de acantilados: Crater Lake. `cinder`: un cono pequeño de lados rectos con un cráter profundo. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo a su alrededor, en bloques (0 para añadirlo a otro relieve). Normalmente de -64 a 320. |
| `crater` | número | 0.1 | 0 a 0.6 | Qué ancho es el cráter, como fracción del radio (el de una caldera es de al menos 0.3). |
| `crater_depth` | número | 35 | 0 a 1024 bloques | Cuánto por debajo del borde está el fondo del cráter, en bloques. Normalmente de 0 a 200. |
| `gullies` | número | 0.5 | 0 a 1 | Qué tan hondo cortan los canales las laderas. |
| `gully_count` | entero | 14 | 3 a 96 | Cuántos canales bajan por cada volcán. |
| `cones` | entero | 3 | 0 a 16 | Cuántos conos más pequeños hay en las laderas de cada volcán. |
| `roughness` | número | 0.4 | 0 a 1 | Cuánto relieve pequeño lleva. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "volcano" } },
    "volcano": { "type": "mountain.volcano", "params": { "volcanoes": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } }
  }
}
```

### Mesas and buttes — `plateau.mesa` {#mesas-and-buttes--plateaumesa}

Mesetas de cima plana cortadas por acantilados: mesas, cerros testigo aislados, paredes escalonadas por los estratos de roca, derrubios a su pie. Cobertura es la fracción del suelo que queda alta, Escala el tamaño de las mesas: las pequeñas quedan aisladas como cerros testigo. Cliff es lo verticales que son sus paredes, Capas cuántos escalones forman en ellas los estratos de roca, Talus hasta dónde se extienden los derrubios a su pie. Dissection corta cañones en las mesetas. Conecta una máscara a Zona para decir dónde se alzan.

Entradas:

- `area` (máscara, opcional) — Dónde se alzan las mesetas, de 0 a 1 (Cobertura las reparte si no está conectada).

Salidas:

- `height` (altura) — Las mesetas sobre Base.
- `mask` (máscara) — 1 en la forma del relieve, 0 a su alrededor.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `height` | número | 60 | 0 a 2048 bloques | Lo alto que están las cimas sobre Base, en bloques. Normalmente de 0 a 200. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo a su alrededor, en bloques (0 para añadirlo a otro relieve). Normalmente de -64 a 320. |
| `scale` | número | 900 | 32 a 32000 bloques | El tamaño de las mesas, en bloques. Normalmente de 100 a 4000. |
| `coverage` | número | 0.45 | 0 a 1 | La fracción del suelo que queda alta. |
| `cliff` | número | 0.85 | 0 a 1 | Lo verticales que son las paredes. |
| `layers` | entero | 3 | 0 a 16 | Cuántos escalones forman los estratos de roca en las paredes. |
| `talus` | número | 0.5 | 0 a 1 | Hasta dónde se extienden los derrubios al pie de las paredes. |
| `dissection` | número | 0.35 | 0 a 1 | Cuánto cortan los cañones las mesetas. |
| `roughness` | número | 0.4 | 0 a 1 | Cuánto relieve pequeño lleva. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "mesa": { "type": "plateau.mesa" },
    "out": { "type": "output.map", "inputs": { "height": "mesa" } }
  }
}
```

### Cañón — `valley.canyon` {#canyon--valleycanyon}

Un cañón cortado en el relieve: a lo largo de una línea dibujada en el terreno, o una red de ellos que serpentea por él, con un fondo plano y paredes escalonadas. Dibuja el Path en el visor para un cañón (cada punto puede hacerlo más profundo o más ancho allí), o déjalo vacío para una red de cañones, separados por Escala, que serpentean por el terreno con cañones laterales (Branches). Ancho es la anchura del cañón en el borde, Floor la fracción de ella que es fondo plano, Escalones cuántas repisas forman los estratos de roca en sus paredes. Aliméntalo con una meseta (un nodo Mesas, una Constante) a través de Altura.

Entradas:

- `height` (altura, opcional) — El relieve en el que cortar (un suelo a Base si no está conectada).

Salidas:

- `height` (altura) — El relieve con el cañón cortado en él.
- `mask` (máscara) — 1 en el fondo del cañón, desvaneciéndose al subir por sus paredes.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `path` | curva | ninguna | cada uno `x`, `z`, `depth`, `width` | El recorrido del cañón, dibujado en el visor; una red si no se dibuja. |
| `depth` | número | 55 | 0 a 2048 bloques | Qué profundo es el cañón, en bloques. Normalmente de 0 a 200. Un campo conectado a la entrada `@depth` lo controla lugar por lugar. |
| `width` | número | 260 | 4 a 16000 bloques | Qué ancho es el cañón en su borde, en bloques. Normalmente de 10 a 2000. |
| `floor` | número | 0.22 | 0 a 0.95 | La fracción de la anchura que es fondo plano. |
| `steps` | entero | 3 | 0 a 16 | Cuántas repisas forman las paredes. |
| `meander` | número | 0.4 | 0 a 1 | Cuánto serpentea el cañón. |
| `scale` | número | 1600 | 64 a 32000 bloques | La distancia entre los cañones de una red, en bloques. Normalmente de 200 a 8000. |
| `branches` | número | 0.4 | 0 a 1 | Cuántos cañones laterales tiene una red. |
| `base` | número | 140 | -2048 a 4096 bloques | La altura del suelo que se corta cuando Altura no está conectada, en bloques. Normalmente de -64 a 320. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "canyon": { "type": "valley.canyon", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } },
    "out": { "type": "output.map", "inputs": { "height": "canyon" } }
  }
}
```

### Glacial valley — `valley.glacial` {#glacial-valley--valleyglacial}

Un valle en U excavado por un glaciar, a lo largo de una línea dibujada en el terreno: un fondo plano y ancho que desciende suavemente entre paredes empinadas. Dibuja el Path en el visor (cada punto puede hacerlo más ancho allí). Floor height es la altura de su fondo plano donde empieza el recorrido, Drop cuánto más bajo queda al final; Ancho es la anchura del valle de borde a borde, Floor la fracción de ella que es plana, Steepness lo verticales que son sus paredes. Córtalo en unas montañas a través de Altura para un valle como Yosemite o Lauterbrunnen; un fondo bajo el nivel del mar forma un fiordo.

Entradas:

- `height` (altura, opcional) — El relieve en el que cortar (un suelo a Base si no está conectada).

Salidas:

- `height` (altura) — El relieve con el valle excavado.
- `mask` (máscara) — 1 en el fondo del valle, desvaneciéndose al subir por sus paredes.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `path` | curva | ninguna | cada uno `x`, `z`, `width` | El recorrido del valle, dibujado en el visor. |
| `floor_height` | número | 75 | -2048 a 4096 bloques | La altura del fondo plano del valle donde empieza el recorrido, en bloques. Normalmente de -64 a 320. Un campo conectado a la entrada `@floor_height` lo controla lugar por lugar. |
| `drop` | número | 20 | -2048 a 2048 bloques | Cuánto más bajo está el fondo al final del recorrido que al principio, en bloques. Normalmente de -50 a 150. |
| `width` | número | 700 | 16 a 16000 bloques | Qué ancho es el valle de borde a borde, en bloques. Normalmente de 50 a 4000. |
| `floor` | número | 0.35 | 0 a 0.95 | La fracción de la anchura que es fondo plano. |
| `steepness` | número | 0.75 | 0 a 1 | Lo verticales que son las paredes. |
| `meander` | número | 0.2 | 0 a 1 | Cuánto serpentea el valle. |
| `base` | número | 140 | -2048 a 4096 bloques | La altura del suelo que se corta cuando Altura no está conectada, en bloques. Normalmente de -64 a 320. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "glacial": { "type": "valley.glacial", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } },
    "out": { "type": "output.map", "inputs": { "height": "glacial" } }
  }
}
```

### Fault — `fault.scarp` {#fault--faultscarp}

Una falla a lo largo de una línea dibujada en el terreno: el suelo de un lado levantado, y un escarpe entre ambos. Dibuja la línea de la falla en el visor. Throw es cuánto más alto queda el lado izquierdo (según el sentido en que va la línea); un salto negativo levanta el lado derecho. Ancho es la anchura del escarpe, Ragged lo roto que está su frente. Aliméntalo con el relieve que romper a través de Altura.

Entradas:

- `height` (altura, opcional) — El relieve en el que cortar (un suelo a Base si no está conectada).

Salidas:

- `height` (altura) — El relieve con la falla.
- `mask` (máscara) — 1 en el frente del escarpe.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `path` | curva | ninguna | cada uno `x`, `z` | La línea de la falla, dibujada en el visor. |
| `throw` | número | 30 | -1024 a 1024 bloques | Cuánto más alto queda el lado izquierdo, en bloques (negativo: el lado derecho). Normalmente de -100 a 100. Un campo conectado a la entrada `@throw` lo controla lugar por lugar. |
| `width` | número | 40 | 1 a 4000 bloques | Qué ancho es el escarpe, en bloques. Normalmente de 2 a 300. |
| `ragged` | número | 0.4 | 0 a 1 | Lo rotos que están el frente y la línea del escarpe. |
| `base` | número | 140 | -2048 a 4096 bloques | La altura del suelo que se corta cuando Altura no está conectada, en bloques. Normalmente de -64 a 320. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "scarp" } },
    "scarp": { "type": "fault.scarp", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Dunas — `land.dunes` {#dunes--landdunes}

Arena modelada por el viento: crestas transversales, cordones lineales, barjanes en media luna o dunas estrelladas, con ondulaciones encima. Dirección es hacia dónde sopla el viento (0 este, 90 sur); Wavelength la distancia entre las crestas; Altura lo altas que son. Irregularity rompe y curva las crestas. Conecta una máscara a Arena para decir dónde hay arena (las dunas se desvanecen donde hay menos). Ripples añade las pequeñas ondas del viento donde las muestras son lo bastante finas para recogerlas.

Entradas:

- `sand` (máscara, opcional) — Dónde hay arena, de 0 a 1 (en todas partes si no está conectada).

Salidas:

- `height` (altura) — Las dunas sobre Base.
- `mask` (máscara) — 1 en la forma del relieve, 0 a su alrededor.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `kind` | opción | `transverse` | `transverse`, `linear`, `barchan`, `star` | El tipo de dunas. `transverse`: crestas largas perpendiculares al viento, con una subida suave y una bajada empinada: mares de arena. `linear`: cordones largos en la dirección del viento (seifs), crestas afiladas entre pasillos. `barchan`: medias lunas dispersas sobre suelo duro, con los cuernos apuntando a sotavento. `star`: pirámides de arena con brazos en tres direcciones, donde el viento gira. |
| `direction` | número | 20 | -180 a 180 grados | Hacia dónde sopla el viento, en grados desde el este (90: sur). |
| `wavelength` | número | 140 | 8 a 8000 bloques | La distancia entre las crestas, en bloques. Normalmente de 20 a 800. |
| `height` | número | 14 | 0 a 512 bloques | Lo altas que son las dunas, en bloques. Normalmente de 0 a 60. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo a su alrededor, en bloques (0 para añadirlo a otro relieve). Normalmente de -64 a 320. |
| `irregularity` | número | 0.5 | 0 a 1 | Cuánto se curvan, se rompen y varían las crestas. |
| `ripples` | número | 0.3 | 0 a 1 | Qué fuertes son las pequeñas ondas del viento. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "dunes": { "type": "land.dunes" },
    "out": { "type": "output.map", "inputs": { "height": "dunes" } }
  }
}
```

### Karst — `land.karst` {#karst--landkarst}

Caliza disuelta por el agua: torres empinadas sobre una llanura, conos apiñados alrededor de hondonadas, o una llanura salpicada de dolinas. Separación es la distancia entre las torres, los conos o las dolinas, Altura lo altas que son las torres (o lo hondas que son las dolinas). Steepness hace verticales las paredes de las torres. Cobertura es la fracción de lugares que tienen una. Ponlo sobre una costa para un karst sumergido como la bahía de Ha Long.

Salidas:

- `height` (altura) — El karst sobre Base.
- `mask` (máscara) — 1 en la forma del relieve, 0 a su alrededor.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `kind` | opción | `towers` | `towers`, `cockpit`, `sinkholes` | El tipo de karst. `towers`: pilares empinados de caliza que se alzan sobre una llanura: Guilin, la bahía de Ha Long. `cockpit`: colinas cónicas apiñadas alrededor de hondonadas en forma de estrella: el Cockpit Country de Jamaica. `sinkholes`: una llanura salpicada de hondonadas redondas donde la roca se disolvió por debajo. |
| `spacing` | número | 160 | 8 a 8000 bloques | La distancia entre las torres, los conos o las dolinas, en bloques. Normalmente de 30 a 1000. |
| `height` | número | 70 | 0 a 1024 bloques | Lo altas que son las torres (lo hondas que son las dolinas), en bloques. Normalmente de 0 a 200. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo a su alrededor, en bloques (0 para añadirlo a otro relieve). Normalmente de -64 a 320. |
| `steepness` | número | 0.85 | 0 a 1 | Lo verticales que son las paredes de las torres. |
| `coverage` | número | 0.6 | 0 a 1 | La fracción de lugares que tienen una torre, un cono o una dolina. |
| `roughness` | número | 0.4 | 0 a 1 | Cuánto relieve pequeño lleva. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "karst": { "type": "land.karst" },
    "out": { "type": "output.map", "inputs": { "height": "karst" } }
  }
}
```

### Cráteres — `crater.field` {#craters--craterfield}

Cráteres de impacto: una cuenca con un borde elevado y sus eyecciones, y un pico central en los grandes; colocados a mano o dispersos, muchos pequeños y pocos grandes. Coloca cráteres en el visor (cada uno con su radio y su profundidad) o deja que Cantidad los disperse, de El más pequeño a El más grande. Conecta un relieve a Altura para excavarlos en él; si no, quedan sobre un suelo a Base. Los cráteres grandes (por encima de Tamaño de los picos) tienen un pico central y un fondo plano.

Entradas:

- `height` (altura, opcional) — El relieve en el que excavarlos (un suelo a Base si no está conectada).

Salidas:

- `height` (altura) — El relieve con sus cráteres.
- `mask` (máscara) — 1 en la forma del relieve, 0 a su alrededor.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `craters` | puntos | ninguno | hasta 64; cada uno `x`, `z`, `radius`, `depth` | Cráteres colocados a mano, cada uno con su radio y su profundidad. |
| `count` | entero | 30 | 0 a 2000 | Cuántos cráteres se dispersan. |
| `smallest` | número | 20 | 4 a 8000 bloques | El radio de los cráteres dispersos más pequeños, en bloques. Normalmente de 4 a 400. |
| `largest` | número | 400 | 4 a 16000 bloques | El radio de los cráteres dispersos más grandes, en bloques. Normalmente de 20 a 3000. |
| `depth_ratio` | número | 0.18 | 0 a 1 | Qué profundos son los cráteres dispersos, como fracción de su radio. |
| `rim` | número | 0.35 | 0 a 1 | Lo alto que es el borde, como fracción de la profundidad. |
| `peak_size` | número | 250 | 8 a 16000 bloques | Los cráteres más anchos que esto tienen un pico central y un fondo plano, en bloques. |
| `base` | número | 70 | -2048 a 4096 bloques | La altura del suelo a su alrededor, en bloques (0 para añadirlo a otro relieve). Normalmente de -64 a 320. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "field": { "type": "crater.field", "params": { "craters": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "field" } }
  }
}
```

### Isla — `coast.island` {#island--coastisland}

Una isla que surge del mar: una costa recortada, una playa, una plataforma poco profunda a su alrededor, y la tierra que sube hacia el interior. Coloca su centro en el visor. Radio es su tamaño, Altura lo alto que sube su centro sobre el mar, Coast roughness lo recortada que es la orilla. Shelf y Profundidad dan forma al mar a su alrededor. Pon montañas sobre ella con Máx (o con Añadir con su Base a 0) a través de su máscara Land.

Salidas:

- `height` (altura) — La isla y el fondo marino a su alrededor.
- `land` (máscara) — 1 en tierra, 0 en el mar, suave a lo largo de la orilla.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `center` | puntos | ninguno | hasta 1; cada uno `x`, `z` | Dónde está el centro de la isla, colocado en el visor. |
| `radius` | número | 1400 | 16 a 32000 bloques | Hasta dónde llega la isla desde su centro, en bloques. Normalmente de 100 a 8000. |
| `height` | número | 70 | 0 a 4096 bloques | Lo alto que sube el centro de la isla sobre el mar, en bloques. Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `elongation` | número | 0.3 | 0 a 0.9 | Cuánto más larga que ancha es la isla. |
| `angle` | número | 30 | -180 a 180 grados | En qué dirección va su longitud, en grados desde el este. |
| `profile` | perfil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | La forma de la tierra desde la orilla (izquierda) hasta el centro (derecha). |
| `beach` | número | 40 | 0 a 2000 bloques | Qué ancha es la orilla baja y plana, en bloques. Normalmente de 0 a 300. |
| `shelf` | número | 400 | 0 a 16000 bloques | Hasta dónde llega el mar poco profundo desde la orilla, en bloques. Normalmente de 0 a 3000. |
| `depth` | número | 40 | 0 a 1024 bloques | Qué profundo es el mar en el borde de la plataforma, en bloques (sigue hundiéndose más allá). Normalmente de 0 a 200. |
| `roughness` | número | 0.5 | 0 a 1 | Lo recortada que es la costa: cabos y bahías, pequeños y grandes. |
| `outline_scale` | número | 600 | 16 a 16000 bloques | El tamaño de los cabos y bahías más grandes, en bloques. Normalmente de 50 a 4000. |
| `hills` | número | 0.35 | 0 a 1 | Cuánto relieve ondulado lleva la tierra. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "island": { "type": "coast.island", "params": { "center": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "island" } }
  }
}
```

### Archipiélago — `coast.archipelago` {#archipelago--coastarchipelago}

Un conjunto de islas dispersas en el mar, muchas pequeñas y unas pocas grandes, por todo el terreno o a lo largo de una línea. Se dispersan Cantidad islas por el terreno, o a lo largo de la Chain cuando se dibuja una (un arco de islas), con tamaños entre El más pequeño y El más grande (la mayoría pequeñas). Coloca islas a mano como Islas para fijar cada una tú mismo; se añaden a las demás. Shelf y Profundidad dan forma al mar a su alrededor, de modo que las islas cercanas comparten sus bajíos.

Salidas:

- `height` (altura) — Las islas y el fondo marino a su alrededor.
- `land` (máscara) — 1 en tierra, 0 en el mar, suave a lo largo de la orilla.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `count` | entero | 14 | 0 a 400 | Cuántas islas se dispersan. |
| `smallest` | número | 70 | 16 a 16000 bloques | El radio de las islas más pequeñas, en bloques. Normalmente de 32 a 2000. |
| `largest` | número | 700 | 16 a 32000 bloques | El radio de las islas más grandes, en bloques. Normalmente de 100 a 6000. |
| `height` | número | 60 | 0 a 4096 bloques | Lo alto que suben las islas más grandes sobre el mar, en bloques (las más pequeñas, menos). Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `chain` | curva | ninguna | cada uno `x`, `z` | Una línea a lo largo de la cual se agrupan las islas (un arco de islas); por todo el terreno si no se dibuja. |
| `spread` | número | 1500 | 0 a 32000 bloques | Cuánto se apartan las islas de la Chain, en bloques. Normalmente de 0 a 6000. |
| `islands` | puntos | ninguno | hasta 128; cada uno `x`, `z`, `radius`, `height` | Islas colocadas a mano, además de las dispersas. |
| `profile` | perfil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | La forma de la tierra desde la orilla (izquierda) hasta el centro (derecha). |
| `beach` | número | 40 | 0 a 2000 bloques | Qué ancha es la orilla baja y plana, en bloques. Normalmente de 0 a 300. |
| `shelf` | número | 400 | 0 a 16000 bloques | Hasta dónde llega el mar poco profundo desde la orilla, en bloques. Normalmente de 0 a 3000. |
| `depth` | número | 40 | 0 a 1024 bloques | Qué profundo es el mar en el borde de la plataforma, en bloques (sigue hundiéndose más allá). Normalmente de 0 a 200. |
| `roughness` | número | 0.5 | 0 a 1 | Lo recortada que es la costa: cabos y bahías, pequeños y grandes. |
| `hills` | número | 0.35 | 0 a 1 | Cuánto relieve ondulado lleva la tierra. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "archipelago": { "type": "coast.archipelago", "params": { "chain": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }], "islands": [{ "x": 0.35, "z": 0.4 }, { "x": 0.65, "z": 0.6 }] } },
    "out": { "type": "output.map", "inputs": { "height": "archipelago" } }
  }
}
```

### Coastline — `coast.coastline` {#coastline--coastcoastline}

Tierra y mar por todo el terreno: continentes y mares, una costa recortada con cabos y bahías, playas, una plataforma y, si quieres, fiordos. Land es la fracción del terreno por encima del mar, Escala el tamaño de las masas de tierra. Dibuja un Outline para decir por dónde va la costa (una línea cerrada: tierra dentro), o conecta una máscara a Forma (un mapa de tierras importado o pintado); si no, decide el ruido. Inland es la distancia que tarda la tierra en subir hasta Altura. Fjords corta ensenadas largas y profundas en la costa. La salida Land es la máscara a través de la cual poner montañas, bosques y playas.

Entradas:

- `shape` (máscara, opcional) — Dónde está la tierra, de 0 a 1 (deciden el ruido o el Outline si no está conectada).

Salidas:

- `height` (altura) — La tierra y el fondo marino.
- `land` (máscara) — 1 en tierra, 0 en el mar, suave a lo largo de la orilla.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `land` | número | 0.5 | 0 a 1 | La fracción del terreno que es tierra, cuando decide el ruido. |
| `scale` | número | 5000 | 64 a 65536 bloques | El tamaño de las masas de tierra, en bloques. Normalmente de 500 a 20000. |
| `height` | número | 80 | 0 a 4096 bloques | Lo alto que sube la tierra en el interior, en bloques sobre el mar. Normalmente de 0 a 600. Un campo conectado a la entrada `@height` lo controla lugar por lugar. |
| `inland` | número | 1500 | 16 a 32000 bloques | A qué distancia de la orilla alcanza la tierra su altura, en bloques. Normalmente de 100 a 8000. |
| `outline` | zona | ninguna | cada uno `x`, `z` | La costa, dibujada en el visor como una línea cerrada: tierra dentro. |
| `profile` | perfil | `[[0.0,0.0],[0.35,0.18],[0.75,0.7],[1.0,1.0]]` |  | La forma de la tierra desde la orilla (izquierda) hasta Inland (derecha). |
| `beach` | número | 40 | 0 a 2000 bloques | Qué ancha es la orilla baja y plana, en bloques. Normalmente de 0 a 300. |
| `shelf` | número | 400 | 0 a 16000 bloques | Hasta dónde llega el mar poco profundo desde la orilla, en bloques. Normalmente de 0 a 3000. |
| `depth` | número | 40 | 0 a 1024 bloques | Qué profundo es el mar en el borde de la plataforma, en bloques (sigue hundiéndose más allá). Normalmente de 0 a 200. |
| `fjords` | número | 0 | 0 a 1 | Cuántas ensenadas largas y profundas se cortan en la costa. |
| `fjord_size` | número | 350 | 16 a 8000 bloques | La distancia entre los fiordos, en bloques. Normalmente de 50 a 2000. |
| `roughness` | número | 0.5 | 0 a 1 | Lo recortada que es la costa: cabos y bahías, pequeños y grandes. |
| `hills` | número | 0.35 | 0 a 1 | Cuánto relieve ondulado lleva la tierra. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, sale del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "coastline": { "type": "coast.coastline", "params": { "outline": [{ "x": 0.5, "z": 0.25 }, { "x": 0.74, "z": 0.42 }, { "x": 0.65, "z": 0.7 }, { "x": 0.35, "z": 0.7 }, { "x": 0.26, "z": 0.42 }] } },
    "out": { "type": "output.map", "inputs": { "height": "coastline" } }
  }
}
```

### Floating islands (1.2) — `legacy.floating_islands` {#floating-islands-12--legacyfloating_islands}

Islas de roca flotando en el aire: una cima ondulada sobre lados verticales, encima de una parte inferior que cuelga hasta una punta. Altitud es la altura de sus centros y Dispersión cuánto varía; Tamaño el radio de la mayor; Cobertura cuántos de los lugares donde podría flotar una tienen una; Profundidad hasta dónde cuelga la parte inferior, como múltiplo del radio. Arriba y Abajo alimentan una capa del Map Output.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Salidas:

- `top` (altura) — La cima de las islas (la parte inferior donde no hay ninguna).
- `bottom` (altura) — Su parte inferior.
- `islands` (máscara) — Dónde están.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `altitude` | número | 230 | -64 a 4096 bloques | La altura de sus centros. En bloques. |
| `spread` | número | 25 | 0 a 1000 bloques | Cuánto varía su altitud. En bloques. |
| `size` | número | 70 | 4 a 4000 bloques | El radio de la mayor. En bloques. |
| `coverage` | número | 0.5 | 0 a 1 | Cuántos de los lugares donde podría flotar una tienen una. |
| `depth` | número | 1.3 | 0 a 10 | Hasta dónde cuelga la parte inferior, como múltiplo del radio. |
| `seed` | entero | 11 | 0 a 4294967295 | Otra semilla las coloca de otra manera. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "floating_islands": { "type": "legacy.floating_islands" },
    "out": { "type": "output.map", "inputs": { "height": "floating_islands" } }
  }
}
```

### Tectonic plates (1.2) — `legacy.tectonic` {#tectonic-plates-12--legacytectonic}

Relieve a partir de placas tectónicas: continentes y océanos, montañas donde chocan las placas, rifts donde se separan. Placas son las placas de 1.2, en JSON. Relieve es la altura de las cordilleras más altas, Ancho lo anchas que son las franjas a lo largo de los límites, Rugosidad cuánto serpentean los límites, Mar el nivel del mar bajo el que quedan los océanos.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Salidas:

- `height` (altura) — El relieve.
- `ranges` (máscara) — Dónde chocan las placas.
- `faults` (máscara) — Dónde se separan.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `plates` | texto | `[]` |  | Las placas, tal como las escribió 1.2 (JSON). |
| `relief` | número | 170 | 0 a 4096 bloques | La altura de las cordilleras más altas. En bloques. |
| `width` | número | 260 | 1 a 20000 bloques | Lo anchas que son las franjas a lo largo de los límites. En bloques. |
| `roughness` | número | 0.6 | 0 a 1 | Cuánto serpentean los límites. |
| `sea` | número | 63 | -64 a 320 bloques | El nivel del mar bajo el que quedan los océanos. En bloques. |
| `seed` | entero | 7 | 0 a 4294967295 | Otra semilla varía los límites. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "tectonic" } },
    "tectonic": { "type": "legacy.tectonic" }
  }
}
```

## Ajustar {#adjust}

### Niveles — `adjust.levels` {#levels--adjustlevels}

Lleva un rango de alturas a otro, a lo largo de una curva. Lo que está entre In low e In high se reparte entre Out low y Out high; lo que queda fuera se mantiene en los extremos. Gamma curva el camino entre ellos: por encima de 1 levanta el terreno bajo (cimas redondeadas, valles anchos), por debajo de 1 lo aplana (llanuras bajo picos afilados). También funciona con máscaras, con valores de 0 a 1.

Entradas:

- `in` (altura) — El relieve (o la máscara) que ajustar.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `in_low` | número | 0 | -4096 a 4096 bloques | La altura que se toma como el fondo del rango. En bloques. Normalmente de -64 a 512. |
| `in_high` | número | 256 | -4096 a 4096 bloques | La altura que se toma como el tope del rango. En bloques. Normalmente de -64 a 512. |
| `out_low` | número | 0 | -4096 a 4096 bloques | Adónde va el fondo del rango. En bloques. Normalmente de -64 a 512. |
| `out_high` | número | 256 | -4096 a 4096 bloques | Adónde va el tope del rango. En bloques. Normalmente de -64 a 512. |
| `gamma` | número | 1 | 0.05 a 20 | Por encima de 1 levanta el centro del rango, por debajo de 1 lo baja. Normalmente de 0.2 a 5. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "levels": { "type": "adjust.levels", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "levels" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Curva — `adjust.curve` {#curve--adjustcurve}

Remodela un relieve a lo largo de una curva dibujada desde sus valores bajos hasta los altos: aplana los valles, afila los picos, levanta una meseta. Los valores de In low a In high pasan por la Curva (izquierda: In low, derecha: In high; abajo: Out low, arriba: Out high). Una curva que se hunde bajo la diagonal aplana el terreno bajo y hace más empinadas las cumbres; una que se abomba por encima redondea las cimas y levanta las llanuras. También funciona con máscaras, con valores de 0 a 1.

Entradas:

- `in` (altura) — El relieve (o la máscara) que ajustar.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `curve` | perfil | `[[0.0,0.0],[0.5,0.35],[1.0,1.0]]` |  | Cómo se remodelan los valores, de In low (izquierda) a In high (derecha). |
| `in_low` | número | 62 | -4096 a 4096 bloques | El valor a la izquierda de la curva. En bloques. Normalmente de -64 a 320. |
| `in_high` | número | 300 | -4096 a 4096 bloques | El valor a la derecha de la curva. En bloques. Normalmente de -64 a 320. |
| `out_low` | número | 62 | -4096 a 4096 bloques | Lo que representa la parte de abajo de la curva. En bloques. Normalmente de -64 a 320. |
| `out_high` | número | 300 | -4096 a 4096 bloques | Lo que representa la parte de arriba de la curva. En bloques. Normalmente de -64 a 320. |
| `range` | opción | `given` | `given`, `own` | Si la curva va de In low a In high, o sobre el rango propio de la entrada (sus extremos representan entonces los puntos más bajo y más alto de la entrada). `given`: entre las alturas fijadas. `own`: del punto más bajo de la entrada a su punto más alto, medidos sobre todo el terreno. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "curve": { "type": "adjust.curve", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "curve" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Terrazas — `adjust.terrace` {#terraces--adjustterrace}

Escalones tallados en un relieve entre dos alturas: rellanos planos unidos por contrahuellas, como los que forman los bancos de roca o las terrazas de arroz. Escalones es cuántos rellanos hay entre Bajo y Alto; Nitidez, lo abruptas que son las contrahuellas (0 una rampa suave, 1 un muro). Fuera de Bajo y Alto, el relieve se queda como está.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `steps` | entero | 8 | 1 a 256 | Cuántos rellanos hay entre Bajo y Alto. |
| `sharpness` | número | 0.7 | 0 a 1 | Lo abruptas que son las contrahuellas. |
| `low` | número | 62 | -4096 a 4096 bloques | Dónde empiezan los escalones, en bloques. Normalmente -64 a 320. |
| `high` | número | 300 | -4096 a 4096 bloques | Dónde terminan, en bloques. Normalmente -64 a 320. |
| `strength` | número | 1 | 0 a 1 | Cuánto sustituyen los escalones a la pendiente: 0 deja el relieve como está. |
| `range` | opción | `given` | `given`, `own` | Si los escalones van de Bajo a Alto, o del punto más bajo de la entrada a su punto más alto. `given`: entre las alturas indicadas. `own`: del punto más bajo de la entrada a su punto más alto, medidos sobre todo el terreno. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "terrace" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "terrace": { "type": "adjust.terrace", "inputs": { "in": "relief" } }
  }
}
```

### Estratos — `adjust.stratify` {#strata--adjuststratify}

Capas de roca de grosor desigual talladas en un relieve: cornisas en las laderas, como las que deja la meteorización de la roca sedimentaria. Capas es en cuántos bancos, de grosores variables, se corta el rango del relieve; Fuerza, lo planas que son sus cornisas; Inclinación inclina los bancos a lo largo del terreno, de oeste a este. Trabaja sobre el rango propio de la entrada.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `layers` | entero | 14 | 1 a 200 | En cuántos bancos se corta el rango. |
| `strength` | número | 0.7 | 0 a 1 | Lo planas que son sus cornisas. |
| `tilt` | número | 6 | -60 a 60 grados | Cuánto se inclinan los bancos, de oeste a este. En grados. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "stratify" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "stratify": { "type": "adjust.stratify", "inputs": { "in": "relief" } }
  }
}
```

### Limitar — `adjust.clamp` {#clamp--adjustclamp}

Un relieve mantenido entre dos alturas: nada por debajo de Mín, nada por encima de Máx. Corta las cimas en Máx (mesetas planas, el remate de una mesa) y rellena los fondos hasta Mín (un fondo marino, el llano de un valle).

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `min` | número | -64 | -4096 a 4096 bloques | Lo más bajo que llega el relieve, en bloques. Normalmente -64 a 320. |
| `max` | número | 320 | -4096 a 4096 bloques | Lo más alto que llega, en bloques. Normalmente -64 a 320. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "clamp": { "type": "adjust.clamp", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "clamp" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Plegar — `adjust.fold` {#fold--adjustfold}

Refleja hacia abajo lo que sube por encima de un nivel: crestas plegadas en cumbres y depresiones. Todo lo que queda por encima de Nivel se refleja por debajo, como si el relieve se doblara ahí: una colina suave se convierte en un anillo de crestas y el ruido en cumbres afiladas. Fuerza mezcla el pliegue con el relieve original.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `level` | número | 120 | -4096 a 4096 bloques | Dónde se pliega el relieve, en bloques. Normalmente -64 a 320. |
| `strength` | número | 1 | 0 a 1 | Cuánto del pliegue se toma. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "fold": { "type": "adjust.fold", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "fold" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Invertir — `adjust.invert` {#invert--adjustinvert}

Pone un relieve del revés dentro de su propio rango: su punto más alto donde estaba el más bajo. Los valles se vuelven crestas y las cumbres hoyos, entre las mismas alturas mínima y máxima, medidas sobre todo el terreno. Para una máscara, Invertir de Máscaras da 1 − la máscara.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "invert": { "type": "adjust.invert", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "invert" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Normalizar — `adjust.normalize` {#normalize--adjustnormalize}

Estira un relieve para que su punto más bajo quede en Bajo y el más alto en Alto. Mide todo el relieve y lleva sus puntos más bajo y más alto a Bajo y Alto: un relieve de cualquier rango se convierte en uno de alturas conocidas, o en una máscara de 0 a 1. Las alturas se miden a la resolución de la simulación, así que las cumbres más finas pueden tocar los extremos un poco antes; se mantienen ahí.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `low` | número | 0 | -4096 a 4096 bloques | Adónde va el punto más bajo (0 para una máscara). En bloques. Normalmente -64 a 512. |
| `high` | número | 1 | -4096 a 4096 bloques | Adónde va el punto más alto (1 para una máscara). En bloques. Normalmente -64 a 512. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "normalize": { "type": "adjust.normalize", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "normalize" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Desenfocar — `adjust.blur` {#blur--adjustblur}

Suaviza un relieve: el detalle más pequeño que Radio desaparece y las formas más grandes se quedan. Un desenfoque gaussiano de Radio bloques de ancho. Los desenfoques amplios se calculan a un nivel de detalle más grueso y se devuelven nítidos, de modo que un desenfoque de mil bloques cuesta tan poco como uno de diez. Úsalo para suavizar un ruido antes de usarlo como máscara, para redondear terrazas o para crear grandes elevaciones a partir de formas detalladas.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `radius` | número | 32 | 0 a 8192 bloques | Hasta dónde llega el suavizado, en bloques. Normalmente 1 a 512. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "blur": { "type": "adjust.blur", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "blur" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Acentuar — `adjust.sharpen` {#sharpen--adjustsharpen}

Realza el detalle de un relieve: lo que sobresale de su entorno sube y lo que queda por debajo se hunde. Se vuelve a sumar el relieve menos su desenfoque sobre Radio, multiplicado por Cantidad: las crestas y las cárcavas de unos Radio bloques de ancho destacan más. Con cantidades grandes, el relieve parece tallado.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `radius` | número | 24 | 1 a 1024 bloques | El tamaño del detalle que se realza, en bloques. Normalmente 2 a 256. |
| `amount` | número | 0.8 | 0 a 8 | Cuánto se realza. Normalmente 0 a 3. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "sharpen" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sharpen": { "type": "adjust.sharpen", "inputs": { "in": "relief" } }
  }
}
```

### Deformar — `adjust.warp` {#warp--adjustwarp}

Empuja un relieve con un ruido: las líneas rectas serpentean, las formas redondas se retuercen y todo parece menos artificial. Cada lugar toma la altura que se encuentra hasta a Cantidad bloques de distancia, en una dirección que cambia suavemente a lo largo de Escala. Las cantidades pequeñas quitan regularidad a las formas; las grandes las arremolinan como roca bajo presión.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `amount` | número | 60 | 0 a 4096 bloques | Cuánto se empuja el relieve, en bloques. Normalmente 0 a 600. |
| `scale` | número | 400 | 4 a 65536 bloques | El tamaño de los empujes, en bloques. Normalmente 32 a 4000. |
| `octaves` | entero | 3 | 1 a 8 | Cuántos giros más finos tienen los empujes. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "warp" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "warp": { "type": "adjust.warp", "inputs": { "in": "relief" } }
  }
}
```

### Transformar — `adjust.transform@2` {#transform--adjusttransform2}

Mueve, gira, escala y deforma un relieve sobre el terreno, con todo el detalle. Una Escala mayor que 1 agranda el relieve alrededor del centro del terreno, Estirar lo hace más ancho de este a oeste que de norte a sur; Rotate lo gira, en grados en el sentido de las agujas del reloj; Desplazamiento lo mueve, en fracciones del terreno. Deform lo empuja con un ruido suave del tamaño de Deform size, para que una forma hecha una sola vez parezca menos artificial. Coloca una Montaña, un Volcán o un Cráter, luego Transforma copias suyas y Combínalas.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `offset_x` | número | 0 | -1 a 1 fracción del lado del terreno | Cuánto se mueve hacia el este, en fracción del terreno. |
| `offset_z` | número | 0 | -1 a 1 fracción del lado del terreno | Cuánto se mueve hacia el sur, en fracción del terreno. |
| `rotate` | número | 0 | -360 a 360 grados | Cuánto se gira, en el sentido de las agujas del reloj. En grados. |
| `scale` | número | 1 | 0.05 a 20 | Cuánto más grande se dibuja el relieve. Normalmente 0.25 a 4. |
| `stretch` | número | 1 | 0.1 a 10 | Cuánto más ancho de este a oeste que de norte a sur, antes de girarlo. Normalmente 0.25 a 4. |
| `deform` | número | 0 | 0 a 2048 bloques | Cuánto se empuja el relieve, en bloques. Normalmente 0 a 400. |
| `deform_size` | número | 600 | 16 a 65536 bloques | El tamaño de los empujes, en bloques. Normalmente 64 a 4000. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "transform" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "transform": { "type": "adjust.transform@2", "inputs": { "in": "relief" } }
  }
}
```

### Remolino — `adjust.swirl` {#swirl--adjustswirl}

Retuerce un relieve alrededor de un punto, al máximo en el centro y nada en Radio. Ángulo es cuánto gira el centro, en grados; Radio, hasta dónde llega la torsión, en fracción del terreno; X y Z, dónde está su centro. Se calcula sobre todo el terreno a la resolución de las simulaciones.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `in` (altura) — El relieve (o la máscara) que se ajusta.

Salidas:

- `out` (altura) — El relieve ajustado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `angle` | número | 120 | -1080 a 1080 grados | Cuánto gira el centro. En grados. |
| `radius` | número | 0.5 | 0.01 a 2 fracción del lado del terreno | Hasta dónde llega la torsión, en fracción del terreno. |
| `x` | número | 0.5 | -1 a 2 fracción del lado del terreno | Dónde está su centro, de oeste a este. En fracción del lado del terreno. |
| `z` | número | 0.5 | -1 a 2 fracción del lado del terreno | Dónde está su centro, de norte a sur. En fracción del lado del terreno. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "swirl" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "swirl": { "type": "adjust.swirl", "inputs": { "in": "relief" } }
  }
}
```

### Saliente (1.2) — `legacy.overhang` {#overhang-12--legacyoverhang}

Bordes que sobresalen de lo alto de los acantilados sobre el vacío de debajo: una losa de roca, dada por su parte de arriba y su parte de abajo. Alcance es cuánto sobresalen los bordes; Grosor, lo gruesos que son donde salen del acantilado; Drop, el desnivel mínimo que forma un acantilado; Variación, lo desigual que sobresalen a lo largo de él. Arriba y Abajo alimentan una capa del Map Output.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `in` (altura) — El relieve sobre el que trabaja.

Salidas:

- `top` (altura) — La parte de arriba de los bordes (la de abajo donde no hay ninguno).
- `bottom` (altura) — Su cara inferior.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `reach` | número | 10 | 0 a 200 bloques | Cuánto sobresalen los bordes. En bloques. |
| `thickness` | número | 8 | 1 a 200 bloques | Lo grueso que es un borde donde sale del acantilado. En bloques. |
| `drop` | número | 24 | 1 a 400 bloques | El desnivel mínimo que forma un acantilado. En bloques. |
| `variation` | número | 0.6 | 0 a 1 | Lo desigual que sobresalen los bordes a lo largo de los acantilados. |
| `seed` | entero | 12 | 0 a 4294967295 | Otra semilla los varía de otra forma. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "overhang" } },
    "overhang": { "type": "legacy.overhang", "inputs": { "in": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Simular {#simulate}

### Erosión — `erosion.stream@3` {#erosion--erosionstream3}

Los ríos excavan valles que se ramifican hasta cada ladera y dejan entre ellos crestas afiladas; las laderas reptan y se deslizan, y lo que arrastra el agua se asienta en los fondos de los valles y en abanicos a sus pies. La erosión que hace que las montañas parezcan montañas, calculada de lo grueso a lo fino sobre todo el terreno, con los grandes valles serpenteando como lo hacen los ríos: el agua se reúne en ríos que excavan su cauce por potencia fluvial (cuanta más agua y más pendiente, más hondo), arrastran lo que excavan y lo depositan donde se frenan, mientras las laderas entre ellos reptan y se deslizan hasta el ángulo de talud. Úsala después de las formas y los ruidos: Duration es cuánto tiempo se ha erosionado el terreno; Downcutting, cuánto excavan los ríos en profundidad en lugar de desgastar el terreno a lo ancho; Erosion scale, el tamaño de los valles más pequeños; Sediment removal, cuánto de lo excavado sale del terreno en lugar de rellenar los valles; Rock softness, con qué facilidad cede la roca. Hardness mantiene en pie parte de la roca; Rainfall da más agua donde cae. Las máscaras Caudal, Wear y Sedimentación sirven para colorear ríos, cárcavas y aluviones.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que se erosiona.
- `hardness` (máscara, opcional) — La roca que resiste: 1 se desgasta veinte veces más despacio que 0. Si se deja vacía: roca blanda en todas partes.
- `rainfall` (máscara, opcional) — Cuánta lluvia cae en cada sitio: un mapa de precipitaciones, una sombra pluviométrica. Si se deja vacía: la misma lluvia en todas partes.

Salidas:

- `height` (altura) — El relieve erosionado.
- `flow` (máscara) — Por dónde corre el agua: 1 en los ríos más grandes, desvaneciéndose hacia los regueros más pequeños.
- `wear` (máscara) — Dónde el agua ha desgastado el suelo, más donde más ha excavado: cauces de ríos, cárcavas.
- `deposition` (máscara) — Dónde se ha asentado lo desgastado: abanicos, fondos de valle, deltas.
- `sediment` (máscara) — Cuánto sedimento lleva el agua al final: ríos fangosos, lechos de grava.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `duration` | número | 1 | 0 a 20 | Cuánto tiempo se ha erosionado el terreno: más tiempo, valles más hondos que penetran más en el terreno. Normalmente 0 a 4. |
| `downcutting` | número | 0.35 | 0 a 1 | Cuánto excavan en profundidad los grandes ríos en lugar de retroceder las laderas: alto, valles hondos y estrechos y crestas afiladas; bajo, valles anchos y colinas redondeadas. |
| `scale` | número | 64 | 4 a 4096 bloques | Lo anchos que son los valles y los ríos más pequeños: por debajo, el suelo solo repta y se desliza. Más ancho también calcula más grueso, y más rápido. En bloques. Normalmente 8 a 512. |
| `removal` | número | 0.2 | 0 a 1 | Cuánto de lo que excavan los ríos sale del terreno: 0 rellena los fondos de los valles y extiende abanicos; 1 se lo lleva todo. |
| `softness` | número | 0.5 | 0 a 1 | Con qué facilidad cede la roca ante el agua y repta. |
| `base` | número | -64 | -64 a 512 bloques | La altura por debajo de la cual el agua se ha ido: no se excava nada por debajo (el mar, si está más alto). En bloques. |
| `talus` | número | 42 | 10 a 80 grados | La mayor pendiente que aguantan las laderas: más bajo, valles más anchos y crestas más redondeadas. En grados. |
| `steps` | entero | 24 | 4 a 400 | Pasos en cada nivel de la simulación: más, un resultado más fino, más lento. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "stream" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "stream": { "type": "erosion.stream@3", "inputs": { "height": "relief" } }
  }
}
```

### Microerosión — `erosion.micro` {#micro-erosion--erosionmicro}

Finos regueros y cárcavas excavados por cada ladera, uno junto a otro y ramificándose, con sus detritos depositados al pie de las laderas: la última textura de un relieve erosionado. Da a un relieve erosionado su textura fina: en cada ladera la lluvia se reúne en regueros separados unos pocos bloques que bajan en línea recta, se unen y excavan cárcavas, mientras lo que desgastan se asienta donde la pendiente se suaviza. Deja los grandes valles como están, así que úsala después de Erosión (o sobre cualquier relieve ya modelado). Escala es lo separadas que están las cárcavas; Fuerza, lo hondo que excavan; Detritos, cuánto de lo que excavan se queda al pie de las laderas en lugar de bajar por los ríos. Hardness mantiene lisa parte de la roca; Máscara indica dónde actúa.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que se texturiza, ya erosionado.
- `hardness` (máscara, opcional) — La roca que resiste: 1 se desgasta veinte veces más despacio que 0. Si se deja vacía: roca blanda en todas partes.
- `mask` (máscara, opcional) — Dónde se excavan las cárcavas: 0 en ningún sitio. Si se deja vacía: en todas partes.

Salidas:

- `height` (altura) — El relieve con sus cárcavas.
- `flow` (máscara) — Por dónde corre el agua: 1 en los ríos más grandes, desvaneciéndose hacia los regueros más pequeños.
- `wear` (máscara) — Dónde excavaron los regueros y las cárcavas, más en las más hondas.
- `deposition` (máscara) — Dónde se asentó lo que excavaron: el pie de las laderas, las hondonadas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `strength` | número | 1 | 0 a 10 | Lo hondo que excavan las cárcavas. Normalmente 0 a 3. |
| `scale` | número | 16 | 2 a 256 bloques | Lo separadas que corren las cárcavas, y lo ancha que es la más pequeña: por debajo del doble de la muestra de la simulación, es eso. En bloques. Normalmente 4 a 64. |
| `debris` | número | 0.5 | 0 a 1 | Cuánto de lo que excavan las cárcavas se asienta al pie de las laderas: 0 se lo lleva todo. |
| `talus` | número | 50 | 10 a 80 grados | La mayor pendiente que aguantan las paredes de las cárcavas: más bajo, cárcavas más anchas y suaves. En grados. |
| `steps` | entero | 12 | 1 a 100 | Pasos de la simulación: más, cárcavas más unidas y ramificadas, más lento. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "micro": { "type": "erosion.micro", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "micro" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Desprendimiento — `erosion.rockslide` {#rock-slide--erosionrockslide}

Las paredes empinadas sueltan roca por sus canales y quedan desnudas y afiladas sobre faldones y conos de pedrera en el ángulo de reposo. Lo que la helada y la gravedad hacen a las montañas: las pendientes más empinadas que Ángulo de acantilado son roca desnuda que se desprende, más por los huecos de las paredes (canales) que por sus nervios. La roca cae mientras el suelo es más empinado que el ángulo de talud y luego se acumula al pie de las paredes en faldones y conos que se sostienen en ese ángulo, enterrando el pie de los acantilados. Cantidad es cuánta roca sueltan las paredes, en bloques de retroceso; Alcance, hasta dónde puede extenderse la pedrera. Úsalo después de Erosión y Microerosión; colorea las máscaras Pedrera y Roca como grava y piedra.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve cuyas paredes se desprenden.
- `hardness` (máscara, opcional) — La roca que aguanta: 1 no suelta nada. Si se deja vacía: la misma roca en todas partes.

Salidas:

- `height` (altura) — El relieve, con sus paredes retrocedidas sobre su pedrera.
- `scree` (máscara) — Dónde está la pedrera, según su espesor (la mitad a un bloque y medio).
- `rock` (máscara) — Las paredes desnudas más empinadas que Ángulo de acantilado.
- `wear` (máscara) — Dónde las paredes soltaron más roca.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `amount` | número | 6 | 0 a 200 bloques | Cuánta roca sueltan las paredes más empinadas, en bloques que retroceden. Normalmente 0 a 32. |
| `angle` | número | 40 | 15 a 85 grados | Las pendientes más empinadas que esto son roca desnuda que se desprende. En grados. |
| `talus` | número | 32 | 10 a 80 grados | El ángulo de reposo en que se sostiene la pedrera: más bajo, faldones más anchos. En grados. |
| `chutes` | número | 0.6 | 0 a 1 | Cuánto más sueltan los huecos de las paredes que sus nervios: más alto, canales más hondos entre nervios más afilados. |
| `removal` | número | 0.8 | 0 a 1 | Cuánto de la roca que cae en un río o arroyo se lleva este: 0 deja conos en los cauces de los valles. |
| `reach` | número | 160 | 8 a 2048 bloques | Hasta dónde puede extenderse la pedrera desde las paredes: más lejos, más lento. En bloques. Normalmente 32 a 512. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rockslide" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "rockslide": { "type": "erosion.rockslide", "inputs": { "height": "relief" } }
  }
}
```

### Valles glaciares — `ice.valleys` {#glacial-valleys--icevalleys}

Los valles que drenaron suficiente hielo quedan excavados en artesas en forma de U: fondos anchos, paredes empinadas, espolones truncados y valles laterales colgados. Convierte los valles en V que excavan los ríos en las artesas que dejan los glaciares, de una vez en lugar de simular el hielo (eso lo hace Glaciares, despacio): cada valle que drena al menos Glaciar más pequeño se rebaja Profundidad bloques el más grande, menos los más pequeños, y se ensancha en U alrededor de su eje, con Ancho bloques de un lado a otro el más grande. Donde las artesas se juntan gana la más baja, así que los espolones entre ellas quedan cortados, los valles laterales cuelgan sobre el principal y los fondos son regulares, atravesando hondonadas y bajo el mar como fiordos. Línea de nieve reserva el hielo a los valles altos; Nieve, si está conectada, indica dónde se acumula el hielo. Úsalo después de Erosión, antes de Microerosión y Desprendimiento.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve cuyos valles excava el hielo, ya erosionado por los ríos.
- `snow` (máscara, opcional) — Dónde la nieve se acumula en hielo: los valles drenan más hielo cuanta más hay. Si se deja vacía: la misma nieve en todas partes.

Salidas:

- `height` (altura) — El relieve, con sus valles excavados en artesas.
- `ice` (máscara) — Dónde excavó el hielo, más en los fondos de las artesas.
- `wear` (máscara) — Dónde el agua ha desgastado el suelo, más donde más ha excavado: cauces de ríos, cárcavas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `depth` | número | 40 | 0 a 1000 bloques | Lo hondo que se excava la artesa más grande bajo el cauce del río; las más pequeñas menos, y quedan colgadas. En bloques. Normalmente 0 a 160. |
| `width` | número | 160 | 8 a 8192 bloques | Lo ancho que es el fondo de la artesa más grande; las más pequeñas, más estrechas. En bloques. Normalmente 16 a 1000. |
| `smallest` | número | 400 | 8 a 8192 bloques | El lado de la superficie mínima que debe drenar hacia un valle para que el hielo lo llene: más alto, menos artesas, solo los grandes valles. En bloques. Normalmente 64 a 2048. |
| `shape` | número | 0.5 | 0 a 1 | 0 artesas redondeadas; 1 fondos planos que se unen bruscamente a sus paredes. |
| `walls` | número | 40 | 10 a 80 grados | Lo empinadas que suben las paredes de las artesas desde sus fondos. En grados. |
| `ela` | número | -64 | -64 a 2000 bloques | Los valles por debajo contienen cada vez menos hielo: -64, todos los valles. En bloques. Normalmente -64 a 320. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "valleys" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "valleys": { "type": "ice.valleys", "inputs": { "height": "relief" } }
  }
}
```

### Particle erosion — `erosion.particle` {#particle-erosion--erosionparticle}

Las gotas de lluvia bajan por las laderas, desgastando cárcavas y regueros donde aceleran y depositando suelo donde frenan. El detalle fino de la erosión: cada gota de lluvia corre cuesta abajo, recoge suelo donde gana velocidad y lo suelta donde se frena, en las hondonadas y al pie de las laderas. Úsalo después de Stream erosion, o por sí solo en colinas y acantilados, para cárcavas, regueros, abanicos de pedrera y fondos de valle suaves. Más Lluvia excava más hondo; Capacidad es cuánto lleva una gota; Radio, lo ancho que desgasta.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que se erosiona.
- `hardness` (máscara, opcional) — La roca que resiste: 1 se desgasta veinte veces más despacio que 0. Si se deja vacía: roca blanda en todas partes.
- `rainfall` (máscara, opcional) — Cuánta lluvia cae en cada sitio: un mapa de precipitaciones, una sombra pluviométrica. Si se deja vacía: la misma lluvia en todas partes.

Salidas:

- `height` (altura) — El relieve erosionado.
- `flow` (máscara) — Por dónde corre el agua: 1 en los ríos más grandes, desvaneciéndose hacia los regueros más pequeños.
- `wear` (máscara) — Dónde el agua ha desgastado el suelo, más donde más ha excavado: cauces de ríos, cárcavas.
- `deposition` (máscara) — Dónde se ha asentado lo desgastado: abanicos, fondos de valle, deltas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `rain` | número | 1 | 0.05 a 16 | Gotas de lluvia por cada muestra de la simulación: más, cárcavas más hondas, más lento. Normalmente 0.1 a 4. |
| `erosion` | número | 0.3 | 0 a 1 | Lo rápido que una gota recoge suelo donde puede llevar más. |
| `deposition` | número | 0.3 | 0 a 1 | Lo rápido que una gota deposita lo que lleva por encima de lo que puede. |
| `capacity` | número | 4 | 0 a 32 | Cuánto suelo puede llevar una gota rápida en una pendiente empinada. Normalmente 0.5 a 16. |
| `evaporation` | número | 0.02 | 0 a 0.5 | Cuánta de su agua pierde una gota en cada paso: más alto, cárcavas más cortas. |
| `radius` | número | 6 | 1 a 64 bloques | Lo ancho que desgasta una gota el suelo a su alrededor. En bloques. |
| `inertia` | número | 0.05 | 0 a 0.95 | Cuánto mantiene una gota su camino en lugar de girar cuesta abajo: más alto, cárcavas más rectas y largas. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "particle" } },
    "particle": { "type": "erosion.particle", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Erosión térmica — `erosion.thermal` {#thermal-erosion--erosionthermal}

La roca suelta se desliza por las pendientes más empinadas que su ángulo de reposo y se acumula a sus pies como pedrera. Hace retroceder los acantilados y llena el pie de las laderas de derrubios, como hacen la helada y la gravedad: lo que es más empinado que Talus angle cede material a los vecinos más bajos hasta quedar estable. Más iteraciones se acercan más a ese ángulo; Fuerza es cuánto se mueve en cada una; Hardness mantiene en pie los acantilados de roca dura mientras los bancos blandos se desmoronan. La salida Talus es donde se ha asentado el material: pedrera, grava, cascajo.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que se desgasta.
- `hardness` (máscara, opcional) — La roca que aguanta: 1 nunca se desmorona, 0 se desmorona según indique Fuerza. Si se deja vacía: la misma roca en todas partes.

Salidas:

- `height` (altura) — El relieve desgastado.
- `talus` (máscara) — Dónde se ha asentado el material, según la cantidad (1 para 2 bloques o más).

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `angle` | número | 35 | 5 a 80 grados | La mayor pendiente en la que se sostiene el material suelto. En grados. |
| `iterations` | entero | 50 | 1 a 1000 | Cuántas veces se desliza el material: más, más cerca del ángulo de talud. |
| `strength` | número | 0.5 | 0.01 a 1 | Cuánto de lo que es demasiado empinado se mueve en cada iteración. |
| `strata` | número | 0 | 0 a 128 bloques | El grosor de los bancos de roca: los bancos duros se mantienen como acantilados mientras los blandos de entre medias se desmoronan en bancales, una escalera de terrazas. 0: una sola roca en todo. En bloques. Normalmente 0 a 32. |
| `strata_hardness` | número | 0.85 | 0 a 1 | Cuánto resisten los bancos duros: 1 nunca se desmorona. |
| `strata_share` | número | 0.4 | 0.05 a 0.95 | Qué parte de cada par de bancos es roca dura: más, acantilados más altos y bancales más estrechos. |
| `strata_warp` | número | 0.3 | 0 a 2 | Cuánto ondulan los bancos arriba y abajo a lo largo del terreno, en bancos. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "thermal" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "thermal": { "type": "erosion.thermal", "inputs": { "height": "relief" } }
  }
}
```

### Sediment — `sediment.deposit` {#sediment--sedimentdeposit}

La roca suelta y el suelo que desprenden las laderas empinadas bajan con el agua y se asientan donde esta se frena: abanicos al pie de las montañas, valles y cuencas rellenados, deltas en el mar. Deposita lo que desprenden las montañas, sin excavar nada: las laderas empinadas de Fuente aportan Cantidad bloques de material a lo largo de la ejecución, el agua lo lleva por sus caminos y lo suelta donde se allanan, extendiendo abanicos aluviales en la boca de los valles, fondos planos en los valles y las cuencas, y deltas donde los ríos llegan al mar. Úsalo después de Stream erosion, o sobre cualquier cordillera, para suavizar sus pies hacia las llanuras.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que desprende y acumula.
- `source` (máscara, opcional) — De dónde viene el material suelto (siempre solo de sus laderas empinadas). Si se deja vacía: todas las laderas empinadas.

Salidas:

- `height` (altura) — El relieve con su sedimento depositado.
- `deposition` (máscara) — Dónde se ha asentado lo desgastado: abanicos, fondos de valle, deltas.
- `wear` (máscara) — De dónde vino el material.
- `sediment` (máscara) — Cuánto sedimento lleva el agua al final: ríos fangosos, lechos de grava.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `amount` | número | 6 | 0 a 200 bloques | Bloques de material que desprenden las laderas más empinadas a lo largo de la ejecución. Normalmente 0 a 40. |
| `deposition` | número | 0.7 | 0 a 1 | Con qué facilidad suelta el agua lo que lleva: más alto, abanicos más cortos y empinados; más bajo, material llevado lejos valle abajo y hasta el mar. |
| `iterations` | entero | 150 | 10 a 2000 | Pasos en cada nivel de la simulación: más, abanicos que se extienden más lejos. |
| `creep` | número | 0.05 | 0 a 1 | Cuánto repta y se alisa el suelo suelto. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "deposit": { "type": "sediment.deposit", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "deposit" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Glaciares — `ice.glacier` {#glaciers--iceglacier}

El hielo se acumula por encima de la línea de nieve, baja por los valles y los excava en forma de U, con circos en su cabecera, fiordos bajo el mar y morrenas en su extremo. La nieve por encima de la línea de equilibrio (ELA) se convierte en hielo, que fluye cuesta abajo y se funde por debajo de la línea. Donde se desliza desgasta su lecho: los valles fluviales en V se convierten en anchas artesas en U, sus cabeceras en circos en forma de sillón, los valles laterales quedan colgados, y los valles que el hielo llevó por debajo del mar se convierten en fiordos. Se depositan morrenas a lo largo de sus bordes y donde termina. Baja la línea o sube Acumulación para tener glaciares más grandes; Fuerza es lo hondo que excavan.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que cubre el hielo.
- `snow` (máscara, opcional) — Dónde cae la nieve (un mapa de nieve o de precipitaciones): 0 no crece hielo. Si se deja vacía: la misma nieve en todas partes.

Salidas:

- `height` (altura) — El relieve excavado por el hielo, con sus morrenas depositadas.
- `ice` (máscara) — Dónde queda el hielo al final, según su espesor (1 para 30 bloques o más).
- `wear` (máscara) — Dónde el agua ha desgastado el suelo, más donde más ha excavado: cauces de ríos, cárcavas.
- `deposition` (máscara) — Dónde depositó el hielo sus morrenas, a lo largo de sus bordes y donde termina.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `ela` | número | 170 | -64 a 320 bloques | La línea de equilibrio: por encima, la nieve se acumula en hielo; por debajo, el hielo se funde. En bloques. Normalmente 60 a 300. |
| `accumulation` | número | 1 | 0 a 10 | Lo rápido que se acumula el hielo por encima de la línea y se funde por debajo: más alto, glaciares más gruesos que bajan más. Normalmente 0 a 4. |
| `strength` | número | 1 | 0 a 10 | Lo hondo que excava el hielo su lecho. Normalmente 0 a 4. |
| `iterations` | entero | 800 | 10 a 10000 | Pasos de la simulación: más, una glaciación más antigua, artesas más hondas. |
| `moraines` | número | 3 | 0 a 32 bloques | Lo altas que son las crestas de escombros a lo largo de los bordes del hielo. En bloques. |
| `flow` | número | 1 | 0 a 10 | Con qué facilidad fluye y se desliza el hielo: más alto, glaciares más finos y rápidos. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "glacier": { "type": "ice.glacier", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "glacier" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Wind — `wind.erosion` {#wind--winderosion}

El viento sopla la arena suelta formando dunas, en crestas donde hay mucha arena y en medialunas donde escasea, y desgasta la roca desnuda que le hace frente. Extiende Arena bloques de arena suelta (donde lo indica la máscara Arena) y deja que el viento la trabaje: levanta arena al descubierto, la lleva un salto a sotavento y la suelta al abrigo de cada elevación, de modo que las dunas crecen con lomos suaves de cara al viento y caras de avalancha empinadas al otro lado. Mucha arena forma crestas transversales; poca forma barjanes. Abrasion desgasta la roca expuesta al viento en crestas aerodinámicas (yardangs). Conecta un vector de viento (el viento de Clima) para que el viento cambie de dirección sobre el terreno.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El suelo bajo la arena.
- `sand` (máscara, opcional) — Dónde hay arena suelta al principio. Si se deja vacía: arena en todas partes.
- `wind` (vector, opcional) — La dirección del viento en cada lugar. Si se deja vacío: el ajuste Dirección en todas partes.

Salidas:

- `height` (altura) — El suelo con sus dunas.
- `sand` (máscara) — El espesor de la arena (1 para 8 bloques o más).
- `wear` (máscara) — Dónde el agua ha desgastado el suelo, más donde más ha excavado: cauces de ríos, cárcavas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `direction` | número | 0 | 0 a 360 grados | Hacia dónde sopla el viento: 0° este, 90° sur. En grados. |
| `sand_depth` | número | 6 | 0 a 64 bloques | Bloques de arena suelta que el viento mueve: mucha, crestas transversales; poca, medialunas. Normalmente 0 a 24. |
| `hop` | número | 12 | 1 a 128 bloques | Lo lejos que vuela un grano en un salto: más largo, dunas más grandes y más separadas. En bloques. Normalmente 4 a 48. |
| `iterations` | entero | 400 | 10 a 10000 | Pasos de la simulación: más, dunas más grandes y regulares. |
| `strength` | número | 1 | 0 a 5 | Cuánta arena levanta el viento en cada paso. |
| `abrasion` | número | 0 | 0 a 5 | Lo rápido que la arena arrastrada desgasta la roca desnuda expuesta al viento. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "erosion": { "type": "wind.erosion", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "erosion" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Caudal — `water.flow` {#flow--waterflow}

Por dónde escurre la lluvia, como máscara: brillante en los ríos, desvaneciéndose hacia cada reguero. Sigue la lluvia relieve abajo, a través de hondonadas y llanos hasta el mar o el borde del terreno, y mide cuánta superficie drena por cada lugar. Úsalo para pintar cauces de ríos, fondos de valle húmedos y cárcavas, o para guiar la vegetación. Small streams muestra más regueros junto a los ríos.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve sobre el que corre el agua.
- `rainfall` (máscara, opcional) — Cuánta lluvia cae en cada sitio: un mapa de precipitaciones, una sombra pluviométrica. Si se deja vacía: la misma lluvia en todas partes.

Salidas:

- `flow` (máscara) — Por dónde corre el agua: 1 en los ríos más grandes, desvaneciéndose hacia los regueros más pequeños.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `spread` | número | 0.5 | 0 a 1 | Cuánto se ven los arroyos pequeños junto a los grandes ríos. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "flow": { "type": "water.flow", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.flow": "flow" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Ríos — `water.rivers` {#rivers--waterrivers}

Ríos allí donde drena suficiente superficie, con sus cauces y orillas excavados en el relieve, más anchos y hondos aguas abajo, y que forman lagos en las hondonadas profundas. Sigue la lluvia hasta el mar o el borde del terreno y traza un río dondequiera que drene suficiente superficie: un hilo en su nacimiento, más ancho y hondo a medida que se le une el agua. Su agua solo baja, cortando los bordes de las hondonadas poco profundas y llenando de lagos las profundas. Umbral fija cuántos ríos hay; Ancho y Profundidad, los del más grande; Orillas, con qué suavidad baja el terreno hasta ellos. El agua que ya hay en el mapa (conectada a Agua) se conserva, y los ríos terminan donde la alcanzan.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve por el que corren los ríos.
- `water` (altura, opcional) — El agua que ya hay (los ríos y lagos de un mapa): se conserva, y los ríos terminan en ella. Si se deja vacía: todavía no hay agua.

Salidas:

- `height` (altura) — El relieve con los cauces y las orillas de los ríos excavados.
- `rivers` (máscara) — 1 en los cauces de los ríos, desvaneciéndose sobre sus orillas.
- `water` (altura) — La superficie del agua donde la hay, en bloques; muy por debajo del suelo en el resto.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `threshold` | número | 0.55 | 0 a 1 | Cuánta superficie debe drenar hacia un lugar para que pase un río por él: más alto, ríos menos numerosos y más grandes. |
| `width` | número | 14 | 1 a 256 bloques | El ancho del río más grande; los más pequeños tienen la cuarta parte. En bloques. Normalmente 2 a 64. |
| `depth` | número | 5 | 0.5 a 64 bloques | La profundidad del río más grande. En bloques. Normalmente 1 a 16. |
| `banks` | número | 1 | 0 a 8 | Hasta dónde bajan las orillas hacia el agua, en anchos de río. Normalmente 0 a 4. |
| `meander` | número | 0.5 | 0 a 3 | Cuánto serpentean los ríos alrededor del camino del agua, en anchos de río: 0 lo sigue recto. Normalmente 0 a 1.5. |
| `lakes` | número | 0.5 | 0 a 1 | Qué hondonadas forman lagos en lugar de quedar cortadas: 0 ninguna, 1 cada hondonada de un bloque de profundidad. |
| `sea` | número | 62 | -64 a 320 bloques | Los ríos terminan donde el suelo queda por debajo. En bloques. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rivers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "rivers": { "type": "water.rivers", "inputs": { "height": "relief" } }
  }
}
```

### Lagos — `water.lakes` {#lakes--waterlakes}

Cada hondonada se llena hasta donde rebosa: de agua o de suelo. Encuentra cada hondonada del relieve, donde se acumularía la lluvia, y la llena hasta el nivel en que se desborda. Cantidad 0 las convierte en lagos; 1 las llena de suelo, como haría el sedimento, alisando el terreno; entre medias, ambas cosas. Lo que queda por debajo del nivel del mar es del mar, no un lago.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve cuyas hondonadas se llenan.

Salidas:

- `height` (altura) — El relieve, con sus hondonadas llenas de suelo tanto como indique Cantidad.
- `lakes` (máscara) — Dónde están los lagos, según su profundidad (1 para un bloque y medio o más).
- `water` (altura) — La superficie del agua donde la hay, en bloques; muy por debajo del suelo en el resto.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `amount` | número | 0 | 0 a 1 | Qué parte de cada hondonada se llena de suelo en lugar de agua: 0, lagos; 1, suelo llano. |
| `sea` | número | 62 | -64 a 320 bloques | Por debajo, las hondonadas son del mar: las hondonadas desaguan en él. En bloques. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "lakes": { "type": "water.lakes", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "lakes" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Mar — `water.sea` {#sea--watersea}

El mar hasta un nivel, por donde el borde del terreno lo deja entrar, y la costa a su alrededor. Inunda el relieve hasta Nivel desde el borde del terreno: el terreno bajo detrás de terreno más alto queda seco salvo que Connected esté desactivado. Su máscara Orilla sigue la costa, una franja de altura alrededor del nivel, para playas y pies de acantilados.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que inunda el mar.

Salidas:

- `height` (altura) — El relieve, tal cual.
- `water` (altura) — La superficie del agua donde la hay, en bloques; muy por debajo del suelo en el resto.
- `shore` (máscara) — Una franja a lo largo de la costa, de Orilla bloques de altura a cada lado del nivel.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `level` | número | 62 | -64 a 320 bloques | La superficie del mar. En bloques. |
| `shore` | número | 4 | 0.5 a 64 bloques | Cuántos bloques de altura a cada lado del nivel ocupa la costa. Normalmente 0.5 a 16. |
| `connected` | booleano | true |  | Solo donde el mar entra desde el borde del terreno; desactivado, todo lugar por debajo del nivel es mar. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "sea" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sea": { "type": "water.sea", "inputs": { "height": "relief" } }
  }
}
```

### Erosión (1.2) — `legacy.erosion` {#erosion-12--legacyerosion}

El agua que baja por las laderas lleva suelo de las alturas a los valles: cárcavas, laderas suavizadas, abanicos aluviales. Lluvia es cuántas gotas caen en cada muestra; Erosión y Sedimentación, cuánto suelo toma y deja una gota; Capacidad, cuánto puede llevar; Evaporación, lo rápido que se seca; Radio, el pincel con el que desgasta una gota, en bloques.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `in` (altura) — El relieve sobre el que trabaja.

Salidas:

- `height` (altura) — El relieve desgastado.
- `flow` (máscara) — Por dónde corrió el agua.
- `deposits` (máscara) — Dónde se asentó el suelo.
- `wear` (máscara) — De dónde se tomó el suelo.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `rain` | número | 1 | 0 a 20 | Gotas en cada muestra. |
| `erosion` | número | 0.3 | 0 a 1 | Cuánto suelo toma una gota. |
| `deposition` | número | 0.3 | 0 a 1 | Cuánto suelo deja una gota. |
| `capacity` | número | 4 | 0 a 64 | Cuánto suelo puede llevar una gota. |
| `evaporation` | número | 0.02 | 0 a 0.5 | Lo rápido que se seca una gota. |
| `radius` | número | 6 | 1 a 64 bloques | El pincel con el que desgasta una gota. En bloques. |
| `seed` | entero | 5 | 0 a 4294967295 | Otra semilla hace caer la lluvia de otra forma. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "erosion": { "type": "legacy.erosion", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "erosion" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Ríos (1.2) — `legacy.rivers` {#rivers-12--legacyrivers}

Ríos trazados por donde corre el agua de todo el terreno, más anchos y hondos aguas abajo, excavados en sus valles, con lagos en las hondonadas que atraviesan. Umbral es cuánta superficie debe drenar hacia un lugar para que pase un río por él (más alto: ríos menos numerosos y más grandes); Profundidad y Ancho, los del más grande; Mar, el nivel donde terminan los ríos; Orillas, hasta dónde bajan las orillas, en anchos de río; Lagos, qué hondonadas forman lagos.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `in` (altura) — El relieve sobre el que trabaja.
- `water_level` (altura, opcional) — El agua que ya hay (ríos de otro nodo).

Salidas:

- `height` (altura) — El relieve con los ríos excavados.
- `rivers` (máscara) — Por dónde corren.
- `water` (altura) — El nivel del agua.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `threshold` | número | 0.55 | 0 a 1 | Cuánta superficie debe drenar hacia un lugar para que pase un río por él. |
| `depth` | número | 5 | 0 a 100 bloques | La profundidad del río más grande. En bloques. |
| `width` | número | 14 | 1 a 400 bloques | El ancho del río más grande. En bloques. |
| `sea` | número | 63 | -10000 a 320 bloques | El nivel del mar, donde terminan los ríos (−10000: sin mar). En bloques. |
| `banks` | número | 1 | 0 a 10 | Hasta dónde bajan las orillas hacia el agua, en anchos de río. |
| `lakes` | número | 0.5 | 0 a 1 | Qué hondonadas atravesadas por los ríos forman lagos. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "rivers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "rivers": { "type": "legacy.rivers", "inputs": { "in": "relief" } }
  }
}
```

### Lagos (1.2) — `legacy.lakes` {#lakes-12--legacylakes}

Las hondonadas que llenaría el agua, llenas: lagos y fondos de valle planos. Cantidad va de nada (0) a todas las hondonadas llenas (1); Mar es el nivel por debajo del cual una hondonada es del mar, no un lago.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `in` (altura) — El relieve sobre el que trabaja.

Salidas:

- `height` (altura) — El relieve.
- `lakes` (máscara) — Dónde están los lagos.
- `water` (altura) — El nivel de los lagos.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `amount` | número | 1 | 0 a 1 | De nada a todas las hondonadas llenas. |
| `sea` | número | 63 | -10000 a 320 bloques | El nivel del mar (−10000: sin mar). En bloques. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "lakes": { "type": "legacy.lakes", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "lakes" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Mar (1.2) — `legacy.sea` {#sea-12--legacysea}

Un nivel del mar: dónde el suelo queda bajo el agua, y su costa. Nivel es la altura del mar; Orilla, lo ancha que es la costa, en bloques de altura a su alrededor.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `in` (altura) — El relieve sobre el que trabaja.

Salidas:

- `height` (altura) — El relieve.
- `water` (máscara) — Dónde está el mar.
- `shore` (máscara) — Su costa.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `level` | número | 62 | -64 a 320 bloques | La altura del mar. En bloques. |
| `shore` | número | 4 | 0 a 100 bloques | Lo ancha que es la costa, en bloques de altura. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "sea" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sea": { "type": "legacy.sea", "inputs": { "in": "relief" } }
  }
}
```

### Caudal (1.2) — `legacy.flow` {#flow-12--legacyflow}

Por dónde corre y se acumula el agua del terreno. Dispersión es cuánto se ven los regueros pequeños junto a los grandes ríos.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `in` (altura) — El relieve sobre el que trabaja.

Salidas:

- `mask` (máscara) — Por dónde corre el agua, 1 en los ríos más grandes.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `spread` | número | 0.5 | 0 a 1 | Cuánto se ven los regueros pequeños junto a los grandes ríos. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "flow": { "type": "legacy.flow", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "flow" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Clima {#climate}

### Temperatura — `climate.temperature` {#temperature--climatetemperature}

Lo cálido que es cada lugar: más cálido hacia un lado del terreno, más frío con la altura, más templado junto al mar. Toward es el lado cálido (90 para el sur, como en el hemisferio norte); la temperatura va de Cold en el lado opuesto a Warm en ese. Lapse resta grados por cada 100 bloques sobre el mar, para que las cumbres se hielen; Sea moderation acerca el mar a unos templados 12 °C. Variación añade zonas lentas más cálidas y más frías. Alimenta con ella Biomas y la Temperatura del Map Output.

Entradas:

- `height` (altura, opcional) — El relieve (plano al nivel del mar si no está conectado).

Salidas:

- `temperature` (máscara) — 0 para −30 °C, 1 para +45 °C.
- `celsius` (altura) — La temperatura en °C.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `toward` | número | 90 | -360 a 360 grados | El lado cálido, en grados (0 este, 90 sur). |
| `warm` | número | 28 | -30 a 45 °C | La temperatura en el borde cálido, en °C. Un campo conectado a la entrada `@warm` la controla lugar por lugar. |
| `cold` | número | -8 | -30 a 45 °C | La temperatura en el borde frío, en °C. Un campo conectado a la entrada `@cold` la controla lugar por lugar. |
| `lapse` | número | 5 | 0 a 30 °C | Cuántos grados más frío por cada 100 bloques sobre el mar. En °C. |
| `sea_moderation` | número | 0.3 | 0 a 1 | Cuánto acerca el mar la temperatura a unos templados 12 °C. |
| `variation` | número | 2 | 0 a 20 °C | Cuánto la hacen variar las zonas lentas más cálidas y más frías, en °C. |
| `variation_scale` | número | 3000 | 32 a 65536 bloques | El tamaño de esas zonas, en bloques. Normalmente 200 a 10000. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "temperature": "temperature" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "temperature": { "type": "climate.temperature" }
  }
}
```

### Wind — `climate.wind` {#wind--climatewind}

El viento dominante sobre el terreno, desviado alrededor de las zonas altas. Dirección es hacia dónde sopla el viento (0 este, 90 sur): los vientos del oeste de Europa soplan hacia el este. Deflection es cuánto lo desvía el relieve en lugar de dejarlo subir. La salida es una dirección y una intensidad en cada lugar, para dunas, lluvia y erosión eólica.

Entradas:

- `height` (altura, opcional) — El relieve (plano al nivel del mar si no está conectado).

Salidas:

- `wind` (vector) — Hacia dónde sopla el viento, y con qué fuerza.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `direction` | número | 0 | -360 a 360 grados | Hacia dónde sopla el viento, en grados (0 este, 90 sur). |
| `strength` | número | 1 | 0 a 10 | Lo fuerte que es. |
| `deflection` | número | 0.5 | 0 a 1 | Cuánto lo desvía el relieve. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "wind": { "type": "climate.wind" }
  }
}
```

### Rainfall — `climate.rainfall` {#rainfall--climaterainfall}

Dónde cae la lluvia: el aire lleva la humedad del mar a sotavento y la pierde al subir, de modo que las laderas de cara al viento son húmedas y la tierra tras las montañas, seca. Dirección es hacia dónde sopla el viento. Moisture es lo húmedo que llega el aire; Orographic, cuánta lluvia suelta el aire al subir (alto: sombras pluviométricas profundas tras las cordilleras); Refill, lo rápido que el aire recupera humedad sobre el mar; Drying, lo rápido que se queda sin lluvia sobre terreno llano. Se calcula sobre todo el terreno a la resolución de las simulaciones; el resultado va de 0 (lo más seco) a 1 (lo más húmedo).

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve que atraviesa el aire.

Salidas:

- `rain` (máscara) — Cuánta lluvia cae, de 0 a 1.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `direction` | número | 0 | -360 a 360 grados | Hacia dónde sopla el viento, en grados (0 este, 90 sur). |
| `moisture` | número | 1 | 0 a 4 | Lo húmedo que llega el aire. |
| `orographic` | número | 1 | 0 a 10 | Cuánta lluvia suelta el aire al subir. |
| `refill` | número | 0.5 | 0 a 10 | Lo rápido que el aire recupera humedad sobre el mar. |
| `drying` | número | 0.5 | 0 a 10 | Lo rápido que se queda sin lluvia sobre terreno llano. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.rain": "rainfall" } },
    "rainfall": { "type": "climate.rainfall", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Humedad — `climate.humidity` {#humidity--climatehumidity}

Lo húmedo que es cada lugar: húmedo junto al mar, más seco tierra adentro, más húmedo donde cae la lluvia. Inland es hasta qué distancia del mar se mantiene húmedo el aire. Conecta Rainfall para tener sombras pluviométricas y laderas húmedas a barlovento; Rain weight es cuánto pesa frente a la cercanía del mar. Variación añade zonas lentas; Irregularity deja que la franja húmeda de la costa se ensanche y se estreche a lo largo de ella, para que los bosques no sigan la orilla con un ancho fijo. Alimenta con ella Biomas y la Humedad del Map Output.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (altura) — El relieve: lo que queda por debajo del nivel del mar es mar.
- `rainfall` (máscara, opcional) — Cuánta lluvia cae (solo la cercanía del mar, si no está conectada).

Salidas:

- `humidity` (máscara) — De 0 (seco) a 1 (húmedo).

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `inland` | número | 1500 | 1 a 65536 bloques | Hasta qué distancia del mar se mantiene húmedo el aire, en bloques. Normalmente 100 a 8000. |
| `rain_weight` | número | 0.6 | 0 a 1 | Cuánto pesan las precipitaciones frente a la cercanía del mar. |
| `variation` | número | 0.1 | 0 a 1 | Cuánto la hacen variar las zonas lentas. |
| `irregularity` | número | 0.5 | 0 a 1 | Cuánto se ensancha y se estrecha la franja costera húmeda a lo largo de la costa en lugar de mantener un ancho fijo. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "humidity": { "type": "climate.humidity", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "humidity": "humidity" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Biomas — `climate.biomes` {#biomes--climatebiomes}

Los biomas del juego a partir del clima: océanos según su temperatura, playas, ríos, cumbres y praderas según la altura, y en tierra una tabla de temperatura frente a humedad. Conecta Temperatura y Humedad (y Altura y Agua para océanos, playas, ríos y cumbres). Por encima de Cumbres bloques sobre el mar están los picos helados, los picos irregulares o los picos pedregosos, con praderas y arboledas justo debajo; a menos de Playa bloques del nivel del mar, playas. En tierra: llanuras nevadas y taiga en el frío, llanuras y bosques en lo templado, sabana y pantano en lo cálido, desierto, badlands y jungla en lo caluroso. La salida Bioma va al Map Output; la salida Color los muestra como lo hacen los mapas.

Entradas:

- `temperature` (máscara) — La temperatura, tal como la da un nodo Temperatura.
- `humidity` (máscara) — La humedad, de 0 a 1.
- `height` (altura, opcional) — El relieve, para océanos, playas y cumbres (tierra en todas partes si no está conectado).
- `water` (altura, opcional) — La superficie del agua, para ríos y lagos.

Salidas:

- `biome` (bioma) — El bioma de cada lugar.
- `color` (color) — El color de cada bioma, tal como lo muestran los mapas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `peaks` | número | 170 | 0 a 4096 bloques | A qué altura sobre el mar empiezan las cumbres, en bloques. Normalmente 0 a 300. |
| `beach` | número | 3 | 0 a 64 bloques | Hasta qué altura sobre el mar llegan las playas, en bloques. |
| `wiggle` | número | 0.5 | 0 a 1 | Cuánto serpentean las fronteras entre biomas en lugar de seguir las líneas suaves del clima. |
| `wiggle_scale` | número | 300 | 16 a 16000 bloques | El tamaño de las ondulaciones de las fronteras, en bloques. Normalmente 50 a 2000. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variación de los mismos ajustes. Si se omite, se obtiene del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "biomes": { "type": "climate.biomes", "inputs": { "humidity": "slopes", "temperature": "slopes" } },
    "out": { "type": "output.map", "inputs": { "biome": "biomes", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

## Máscaras {#masks}

### Altura — `mask.height` {#height--maskheight}

Dónde está el suelo entre dos alturas: 1 de «De» a «A», desvaneciéndose a lo largo de Softness a cada lado. Selecciona franjas de altitud: las cumbres nevadas («De» alto, «A» en la cima), las tierras bajas junto al mar, una franja de bosque. Las alturas van en bloques, como las del relieve; Softness difumina los bordes para que lo que se pinta a través de ella se mezcle.

Entradas:

- `height` (altura) — El relieve que se mide.

Salidas:

- `mask` (máscara) — 1 entre «De» y «A».

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `from` | número | 90 | -2048 a 4096 bloques | La parte baja de la franja, en bloques. Normalmente -64 a 320. |
| `to` | número | 200 | -2048 a 4096 bloques | La parte alta de la franja, en bloques. Normalmente -64 a 320. |
| `softness` | número | 10 | 0 a 1024 bloques | Hasta dónde se difuminan los bordes, en bloques. Normalmente 0 a 60. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "height": { "type": "mask.height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "height" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Pendiente — `mask.slope` {#slope--maskslope}

Dónde el suelo es empinado: 0 por debajo de «De» grados, 1 por encima de «A», con un escalón suave entre medias (y de vuelta a 0 por encima de Upper, si se indica). Selecciona las laderas por su inclinación: acantilados para la roca, terreno suave para la hierba y la nieve (invertida). Upper conserva solo una franja de pendientes (pedrera entre 30° y 40°, por ejemplo). La pendiente se mide entre muestras vecinas, así que una vista previa gruesa muestra pendientes algo más suaves que la construcción final.

Entradas:

- `height` (altura) — El relieve que se mide.

Salidas:

- `mask` (máscara) — 1 donde es empinado.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `from` | número | 25 | 0 a 90 grados | Las pendientes más suaves que esto valen 0. En grados. |
| `to` | número | 45 | 0 a 90 grados | Las pendientes más empinadas que esto valen 1. En grados. |
| `upper` | número | 90 | 0 a 90 grados | Las pendientes más empinadas que esto vuelven a valer 0 (90: ninguna). En grados. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "slope" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slope": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Curvatura — `mask.curvature` {#curvature--maskcurvature}

Dónde el suelo se abomba en crestas o se hunde en valles, a la escala pedida. Compara el relieve con su propio suavizado sobre Escala bloques: más alto que su entorno es una cresta; más bajo, una hondonada. Una escala pequeña encuentra cárcavas y cumbres; una grande, valles y espolones. Sensitivity indica lo leve que puede ser un abombamiento o una hondonada para llegar a 1. Las crestas reciben roca y viento; las hondonadas, suelo, agua y ventisqueros.

Entradas:

- `height` (altura) — El relieve que se mide.

Salidas:

- `mask` (máscara) — 1 en las crestas o en las hondonadas, según indique el modo.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `mode` | opción | `convex` | `convex`, `concave`, `both` | Crestas, hondonadas o ambas. `convex`: donde el suelo se abomba: cumbres, crestas, bordes de acantilados. `concave`: donde el suelo se hunde: valles, cárcavas, pies de laderas. `both`: 0.5 en terreno regular, hacia 1 en las hondonadas y hacia 0 en las crestas. |
| `scale` | número | 32 | 2 a 8192 bloques | El tamaño de las crestas y hondonadas que se buscan, en bloques. Normalmente 4 a 512. |
| `sensitivity` | número | 0.5 | 0 a 1 | Lo leve que basta que sea un abombamiento o una hondonada para llegar a 1. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "curvature": { "type": "mask.curvature", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "curvature" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Orientación — `mask.facing` {#facing--maskfacing}

Dónde las laderas miran hacia una dirección: 1 en las laderas orientadas hacia ella, desvaneciéndose dentro de Dispersión grados, 0 en terreno llano. Dirección es hacia dónde miran las laderas (0 este, 90 sur, 180 oeste, 270 norte). Las laderas orientadas al norte conservan la nieve y el musgo en el hemisferio norte; las orientadas al sur son secas y soleadas; las laderas de cara al viento dominante reciben su lluvia. El terreno más llano que Min slope no mira hacia ningún lado.

Entradas:

- `height` (altura) — El relieve que se mide.

Salidas:

- `mask` (máscara) — 1 en las laderas que miran hacia Dirección.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `direction` | número | 270 | -360 a 360 grados | Hacia dónde miran las laderas, en grados (0 este, 90 sur, 270 norte). |
| `spread` | número | 90 | 1 a 180 grados | Hasta qué distancia de Dirección sigue contando una ladera, en grados. |
| `min_slope` | número | 5 | 0 a 45 grados | El terreno más llano que esto no mira hacia ningún lado. En grados. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "facing": { "type": "mask.facing", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "facing" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Sunlight — `mask.exposure` {#sunlight--maskexposure}

Cuánta luz solar recibe el suelo de un sol con una dirección y una altura dadas: 1 de cara a él, 0 de espaldas. Azimuth es dónde está el sol (0 este, 90 sur, 180 oeste); Elevation, a qué altura sobre el horizonte. El terreno llano recibe el seno de la elevación. Las laderas soleadas se secan y pierden la nieve primero; las sombrías conservan el musgo, el hielo y los bosques que prefieren el frío.

Entradas:

- `height` (altura) — El relieve que se mide.

Salidas:

- `mask` (máscara) — La parte de la luz solar plena.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `azimuth` | número | 90 | -360 a 360 grados | Dónde está el sol, en grados (0 este, 90 sur). |
| `elevation` | número | 35 | 0 a 90 grados | A qué altura sobre el horizonte está el sol, en grados. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "exposure": { "type": "mask.exposure", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "exposure" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Openness — `mask.occlusion` {#openness--maskocclusion}

Lo abierto al cielo que está el suelo: 1 en las cumbres y las llanuras, menos en gargantas, cárcavas y al pie de los acantilados. Mira alrededor de cada lugar en Directions direcciones hasta Radio bloques, y toma lo alto que sube el horizonte. Los valles estrechos, las grietas y el pie de las paredes quedan oscuros; en la oscuridad se conservan el musgo, las plantas de sombra y la nieve vieja. Los radios amplios se calculan a un nivel más grueso.

Entradas:

- `height` (altura) — El relieve que se mide.

Salidas:

- `mask` (máscara) — 1 abierto al cielo, menos donde sube el horizonte.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `radius` | número | 64 | 2 a 4096 bloques | Hasta qué distancia alrededor de cada lugar se busca el horizonte, en bloques. Normalmente 4 a 512. |
| `directions` | entero | 8 | 4 a 32 | En cuántas direcciones se mira. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "occlusion": { "type": "mask.occlusion", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "occlusion" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Nieve — `mask.snow` {#snow--masksnow}

Dónde cuaja la nieve: por encima de una línea de nieve, más abajo en las laderas orientadas al norte y en las hondonadas donde se acumula, nunca en pendientes demasiado empinadas para sostenerla. Línea es la altura por encima de la cual la nieve cuaja en terreno abierto, Softness lo gradual que aparece. North bias baja la línea en las laderas orientadas al norte (la umbría), Drift llena las hondonadas, Breakup deshilacha el borde en manchas. Max slope deja los acantilados desnudos. Profundidad, cuando es mayor que 0, también eleva la salida Altura en el grosor de la nieve.

Entradas:

- `height` (height) — El relieve que se mide.

Salidas:

- `mask` (mask) — 1 bajo la nieve.
- `height` (height) — El relieve con el grosor de la nieve encima.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `line` | número | 180 | -2048 a 4096 bloques | La altura por encima de la cual la nieve cuaja en terreno abierto, en bloques. Normalmente de -64 a 320. Un campo conectado a la entrada `@line` la controla punto por punto. |
| `softness` | número | 20 | 0 a 512 bloques | Lo gradual que aparece la nieve alrededor de la línea, en bloques. Normalmente de 0 a 100. |
| `max_slope` | número | 40 | 0 a 90 grados | Las pendientes más empinadas que esto quedan desnudas. En grados. |
| `north_bias` | número | 20 | 0 a 512 bloques | Cuánto baja la línea en las laderas orientadas al norte, en bloques. Normalmente de 0 a 100. |
| `drift` | número | 0.5 | 0 a 1 | Cuánta nieve se acumula en las hondonadas. |
| `breakup` | número | 0.3 | 0 a 1 | Cuánto se deshilacha en manchas el borde de la nieve. |
| `depth` | número | 0 | 0 a 64 bloques | El grosor de la nieve en la salida Altura, en bloques. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "snow" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "snow": { "type": "mask.snow", "inputs": { "height": "relief" } }
  }
}
```

### Wetness — `mask.wetness` {#wetness--maskwetness}

Dónde el suelo se mantiene húmedo: donde se junta mucha agua y es llano (con una máscara de caudal), o en hondonadas llanas. Con una máscara Caudal de una erosión conectada, es el índice topográfico de humedad: cuanta más agua pasa por un lugar y más llano es, más húmedo. Sin ella, cuentan como húmedas las hondonadas llanas de Scale bloques. El suelo húmedo recibe musgo, barro, juncos, pantanos y bosque denso.

Entradas:

- `height` (height) — El relieve que se mide.
- `flow` (mask, optional) — Cuánta agua pasa por cada lugar, de una erosión (si no está conectada, deciden las hondonadas).

Salidas:

- `mask` (mask) — 1 donde el suelo se mantiene húmedo.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `scale` | número | 32 | 2 a 512 bloques | El tamaño de las hondonadas que cuentan, en bloques (sin Caudal). Normalmente de 4 a 256. |
| `sensitivity` | número | 0.5 | 0 a 1 | Qué poca agua o qué poco hundimiento basta para contar como húmedo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "wetness" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "wetness": { "type": "mask.wetness", "inputs": { "height": "relief" } }
  }
}
```

### Distancia — `mask.distance` {#distance--maskdistance}

A qué distancia está cada lugar de donde hay una máscara: 1 sobre la máscara, desvaneciéndose hasta 0 a Alcance bloques, y la propia distancia en bloques. Dale dónde hay algo —el mar, los ríos, un camino, una zona pintada— y obtendrás una franja a su alrededor: playas y juncos junto al agua, un margen a lo largo de un acantilado, bosques que se aclaran al alejarse de los ríos. Umbral indica dónde cuenta la máscara como presente. Se calcula sobre todo el terreno a la resolución de las simulaciones.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `mask` (mask) — La máscara sobre la que se trabaja.

Salidas:

- `mask` (mask) — 1 sobre la máscara, 0 a Alcance bloques de ella.
- `distance` (height) — La distancia a la máscara, en bloques.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `threshold` | número | 0.5 | 0 a 1 | Dónde cuenta la máscara como presente. |
| `reach` | número | 200 | 1 a 65536 bloques | A qué distancia de la máscara la primera salida llega a 0, en bloques. Normalmente de 4 a 2000. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "distance": { "type": "mask.distance", "inputs": { "mask": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "distance" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Umbral — `mask.threshold` {#threshold--maskthreshold}

Una máscara vuelta nítida: 1 por encima de At, 0 por debajo, a lo largo de Softness. Convierte una máscara suave (o cualquier campo) en una nítida. Softness 0 da un borde duro; un poco de suavidad evita que se escalone.

Entradas:

- `mask` (mask) — La máscara sobre la que se trabaja.

Salidas:

- `mask` (mask) — 1 por encima de At.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `at` | número | 0.5 | -4096 a 4096 | El valor en el que la máscara pasa de 0 a 1. Normalmente de 0 a 1. |
| `softness` | número | 0.05 | 0 a 4096 | Lo ancha que es la transición. Normalmente de 0 a 0.5. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "threshold" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } },
    "threshold": { "type": "mask.threshold", "inputs": { "mask": "slopes" } }
  }
}
```

### Invertir — `mask.invert` {#invert--maskinvert}

Una máscara dada la vuelta: 1 donde era 0, 0 donde era 1. Todo lo que la máscara no es: terreno suave a partir de una máscara de pendiente, terreno abierto a partir de una máscara de bosque, tierra firme a partir de una máscara de mar.

Entradas:

- `mask` (mask) — La máscara sobre la que se trabaja.

Salidas:

- `mask` (mask) — 1 − la máscara.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "invert": { "type": "mask.invert", "inputs": { "mask": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "invert" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Grow or shrink — `mask.expand` {#grow-or-shrink--maskexpand}

Una máscara ampliada hacia fuera en Radio bloques, o reducida hacia dentro con un radio negativo. Amplía una máscara de río hasta sus orillas, un camino hasta sus arcenes; reduce una máscara de tierra para alejarla de la costa, un bosque para alejarlo de su linde. Los radios grandes se calculan a un nivel más grueso y vuelven suaves.

Entradas:

- `mask` (mask) — La máscara sobre la que se trabaja.

Salidas:

- `mask` (mask) — La máscara ampliada o reducida.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `radius` | número | 8 | -4096 a 4096 bloques | Cuánto crece la máscara, en bloques (negativo: se reduce). Normalmente de -128 a 128. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "expand": { "type": "mask.expand", "inputs": { "mask": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "expand" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

## Colores {#colours}

### SatMap — `color.satmap` {#satmap--colorsatmap}

Colorea el suelo como lo hacen las fotos de satélite de las montañas: según la altura y la pendiente, más oscuro en las cárcavas y por donde corre el agua, sedimentos en los valles, a partir de una paleta. Conecta el relieve a Altura; conecta también las máscaras Caudal, Wear y Sedimentación de un nodo Erosión o Microerosión, y Pedrera y Roca de un Desprendimiento, para tener colores que sigan sus cárcavas, conos, pedregales y paredes. La paleta da los colores del suelo según la altura (tierra, hierba, nieve) y los de la roca: las pendientes más empinadas que Roca desde toman los de la roca, con el borde deshilachado por Variación. Las hondonadas y los caminos del agua se oscurecen hacia el color de las cárcavas y las crestas se aclaran (Cavity, Caudal), el suelo desgastado deja ver la roca (Wear), los depósitos toman el color del sedimento (Sedimentación), los pedregales una roca rota más pálida (Pedrera) y las paredes desnudas los de la roca (Acantilados). Detalle oscurece y aclara los regueros y nervios más finos; Tones da a la roca estratos y grano, y a los colores manchas más cálidas y más frías. Auto reparte la paleta desde el punto más bajo del relieve hasta el más alto. Personalizado usa los degradados y colores de Custom palette: parte de una paleta que te guste y cámbialos. Conéctalo a Albedo del Map Output: cuando Terreno se deja vacío, se eligen los bloques más cercanos a los colores. La salida Roca es una máscara de dónde se ve la roca, para Terrain layers.

Entradas:

- `height` (height) — El relieve que se colorea.
- `flow` (mask, optional) — Por donde corre el agua (el Caudal de un nodo Erosión): oscurecido hacia el color de las cárcavas.
- `wear` (mask, optional) — Donde el suelo se ha desgastado (el Wear de un nodo Erosión): se ve la roca.
- `deposition` (mask, optional) — Donde se ha depositado el sedimento (la Sedimentación de un nodo Erosión): el color del sedimento.
- `scree` (mask, optional) — Donde hay pedregal (la Pedrera de un Desprendimiento): roca rota, más pálida que las paredes.
- `cliffs` (mask, optional) — Paredes desnudas (la Roca de un Desprendimiento): los colores de la roca, sea cual sea la pendiente.

Salidas:

- `color` (color) — Los colores.
- `rock` (mask) — 1 donde se ven los colores de la roca.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `palette` | opción | `alpine` | `alpine`, `olive`, `ochre`, `desert`, `badlands`, `highlands`, `tundra`, `volcanic`, `stone`, `tropical`, `custom` | Los colores, tomados de fotos de satélite de cordilleras reales, o Personalizado. `alpine`: valles verdes, praderas oliva y marrones, roca gris, nieve en las cumbres. `olive`: hierba oliva en las pendientes suaves, roca gris en las empinadas. `ochre`: suelo ocre seco, roca marrón oscura en las cárcavas y en los acantilados. `desert`: arena pálida en los llanos, roca roja en las laderas. `badlands`: franjas de roca roja, naranja y crema según la altura. `highlands`: colinas verdes, páramos oliva, peñascos grises. `tundra`: musgo oliva, piedra gris, nieve. `volcanic`: basalto negro y ceniza, laderas color óxido. `stone`: piedra gris desnuda, más oscura en las cárcavas. `tropical`: arena blanca, verdes intensos, roca oscura. `custom`: los degradados y colores de Custom palette. |
| `auto` | booleano | true |  | Reparte la paleta desde el punto más bajo del relieve hasta el más alto. |
| `low` | número | 62 | -4096 a 4096 bloques | La altura que toma los primeros colores de la paleta, cuando Auto está desactivado. En bloques. Normalmente de -64 a 320. |
| `high` | número | 300 | -4096 a 4096 bloques | La altura que toma sus últimos colores, cuando Auto está desactivado. En bloques. Normalmente de -64 a 320. |
| `shift` | número | 0 | -1 a 1 | Mueve todos los colores ladera arriba (negativo) o ladera abajo: la nieve más baja, la hierba más alta. |
| `rock_from` | número | 32 | 0 a 90 grados | La pendiente en la que empieza a verse la roca. En grados. |
| `rock_to` | número | 48 | 0 a 90 grados | La pendiente a partir de la cual solo se ve roca. En grados. |
| `cavity` | número | 0.8 | 0 a 2 | Cuánto se oscurecen las hondonadas y se aclaran las crestas. |
| `cavity_size` | número | 10 | 1 a 64 bloques | El tamaño de las hondonadas y crestas medidas. En bloques. |
| `detail` | número | 0.6 | 0 a 2 | Cuánto se oscurecen y aclaran las hondonadas y crestas más finas, de uno o dos bloques de ancho: cada reguero y cada nervio. |
| `flow_strength` | número | 0.6 | 0 a 1 | Lo oscuros que son los caminos del agua, según la entrada Caudal. |
| `wear_strength` | número | 0.5 | 0 a 1 | Cuánta roca deja ver el suelo desgastado, según la entrada Wear. |
| `deposition_strength` | número | 0.7 | 0 a 1 | Cuánto toman los depósitos el color del sedimento, según la entrada Sedimentación. |
| `scree_strength` | número | 0.7 | 0 a 1 | Cuánto toma el pedregal su color más pálido, según la entrada Pedrera. |
| `variation` | número | 0.4 | 0 a 1 | Cuánto varían de un lugar a otro los colores y el borde de la roca. |
| `variation_size` | número | 96 | 8 a 1024 bloques | El tamaño de las manchas en las que varían los colores. En bloques. |
| `tones` | número | 0.5 | 0 a 1 | Cuántos tonos toman la roca y el suelo: estratos a lo largo de las paredes, un grano fino, manchas más cálidas y más frías. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |
| `ground` | degradado | `[{"at":0.0,"color":"#4a5a2c"},{"at":0.3,"color":"#66693a"},{"at":0.55,"color":"#7a7158"},{"at":0.74,"color":"#8b8780"},{"at":0.82,"color":"#dfe3e7"},{"at":1.0,"color":"#f4f6f8"}]` |  | Los colores del suelo según la altura, cuando Paleta es Personalizado. |
| `rock` | degradado | `[{"at":0.0,"color":"#5c5850"},{"at":0.5,"color":"#74716a"},{"at":0.8,"color":"#8a8883"},{"at":1.0,"color":"#b4b7bb"}]` |  | Los colores de la roca según la altura, cuando Paleta es Personalizado. |
| `sediment` | color | `#8b8170` |  | El color de los depósitos, cuando Paleta es Personalizado. |
| `gully` | color | `#36332e` |  | El color hacia el que se oscurecen las hondonadas y los caminos del agua, cuando Paleta es Personalizado. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "albedo": "satmap", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "satmap": { "type": "color.satmap", "inputs": { "height": "relief" } }
  }
}
```

### Colour ramp — `color.ramp` {#colour-ramp--colorramp}

Colorea el suelo según su altura, de un color en Bajo a otro en Alto. El coloreado más sencillo: un color para el terreno bajo y otro para el alto, fundidos entre ambos. Conéctalo a Albedo del Map Output, o mezcla varios mediante máscaras.

Entradas:

- `height` (height) — El relieve que se colorea.

Salidas:

- `color` (color) — Los colores.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `low` | número | 60 | -2048 a 4096 bloques | La altura que toma el color bajo. En bloques. Normalmente de -64 a 320. |
| `high` | número | 250 | -2048 a 4096 bloques | La altura que toma el color alto. En bloques. Normalmente de -64 a 320. |
| `color_low` | color | `#5c7a3a` |  | El color del terreno bajo. |
| `color_high` | color | `#e8e8ea` |  | El color del terreno alto. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "albedo": "ramp", "height": "relief" } },
    "ramp": { "type": "color.ramp", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Degradado — `color.gradient` {#gradient--colorgradient}

Colores a partir de un valor —una altura, una máscara— llevado de Bajo a Alto sobre un degradado: uno tomado de la naturaleza o uno propio. La entrada, de Bajo a Alto, elige un color a lo largo del degradado (Auto toma los valores más bajo y más alto de la propia entrada). Los preajustes dan degradados tomados de la naturaleza; Personalizado usa las paradas de Degradado. Dale una altura para tener franjas de altitud, una máscara de pendiente para tener roca en el terreno empinado, un ruido de estratos para unas badlands. Variación altera un poco los colores para que las zonas grandes no se vean planas.

Entradas:

- `in` (height) — El valor que elige el color: una altura o una máscara.

Salidas:

- `color` (color) — Los colores.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `preset` | opción | `alpine` | `custom`, `alpine`, `desert`, `tropical`, `tundra`, `volcanic`, `badlands` | Un degradado tomado de la naturaleza, o Personalizado. `custom`: las paradas de Degradado. `alpine`: pradera, bosque, roca marrón y gris, nieve. `desert`: de arena pálida a roca roja. `tropical`: arena blanca, verdes de selva, roca oscura. `tundra`: musgo oliva, piedra gris, nieve. `volcanic`: ceniza negra y basalto, laderas color óxido. `badlands`: franjas de roca roja, naranja y crema. |
| `gradient` | degradado | `[{"at":0.0,"color":"#3d5a2a"},{"at":0.5,"color":"#7d7259"},{"at":1.0,"color":"#f2f5f7"}]` |  | Las paradas, cuando Preajuste es Personalizado. |
| `low` | número | 62 | -4096 a 4096 bloques | El valor que toma el primer color del degradado. En bloques. Normalmente de -64 a 320. |
| `high` | número | 300 | -4096 a 4096 bloques | El valor que toma su último color. En bloques. Normalmente de -64 a 320. |
| `auto` | booleano | false |  | Toma los valores más bajo y más alto de la propia entrada como Bajo y Alto. |
| `reverse` | booleano | false |  | Recorre el degradado en sentido contrario. |
| `variation` | número | 0.05 | 0 a 1 | Cuánto se alteran los colores. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "gradient": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "gradient", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Color sólido — `color.solid` {#solid-colour--colorsolid}

Un único color en todas partes. Un color para mezclar mediante una máscara: blanco nieve donde lo diga la máscara de nieve, roca gris en los acantilados.

Salidas:

- `color` (color) — Los colores.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `color` | color | `#7f7f7f` |  | El color. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "albedo": "solid", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "solid": { "type": "color.solid" }
  }
}
```

### Mezclar colores — `color.mix@2` {#mix-colours--colormix2}

Coloreados combinados mediante máscaras: B sobre A, C sobre ambos y así sucesivamente, cada uno donde su máscara vale 1, según un modo. La forma de poner color de roca en los acantilados (una máscara de pendiente), luego nieve en las cumbres (una máscara de nieve) y luego arena en las playas, en un solo nodo: conecta los coloreados a A, B y los siguientes —aparece una nueva entrada vacía en cuanto se conecta la última— y a cada entrada después de A su máscara. Cada una usa el Modo del nodo salvo que tenga uno propio; Fuerza atenúa todas las entradas después de A.
- `in.<name>` (color, optional) — Colores que se mezclan, en el orden de las letras.
- `mask.<name>` (mask, optional) — Dónde se mezcla la entrada de la misma letra (en todas partes si no está conectada).

Salidas:

- `color` (color) — Los colores.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `mode` | opción | `mix` | `mix`, `multiply`, `screen`, `overlay` | Cómo se combina cada entrada con las de encima, salvo que tenga un modo propio. `mix`: B sobre A a través de la máscara. `multiply`: A oscurecido por B: sombras, suelo mojado. `screen`: A aclarado por B: polvo, escarcha. `overlay`: B acentúa el contraste de A: tiñe conservando el detalle. |
| `strength` | número | 1 | 0 a 1 | Cuánto se toma de cada entrada después de A: 0 deja A. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "colours": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "mix": { "type": "color.mix@2", "inputs": { "in.1": "colours", "in.2": "colours", "mask.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "albedo": "mix", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Adjust colours — `color.adjust` {#adjust-colours--coloradjust}

Colores girados de tono, más o menos vivos, más claros u oscuros, con más o menos contraste. Tono gira cada color alrededor del círculo cromático; Saturación 0 da grises, 2 duplica la viveza; Brillo y Contraste, como en un editor de fotos.

Entradas:

- `color` (color) — Los colores que se ajustan.

Salidas:

- `color` (color) — Los colores.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `hue` | número | 0 | -180 a 180 grados | Cuánto gira cada color alrededor del círculo cromático. En grados. |
| `saturation` | número | 1 | 0 a 3 | Lo vivo: 0 gris, 1 tal cual. |
| `brightness` | número | 1 | 0 a 3 | Lo claro: 1 tal cual. |
| `contrast` | número | 1 | 0 a 3 | Cuánto se alejan los colores del gris medio: 1 tal cual. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "adjust": { "type": "color.adjust", "inputs": { "color": "colours" } },
    "colours": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "adjust", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Terrain layers — `terrain.layers@2` {#terrain-layers--terrainlayers2}

El terreno (material de los bloques) de cada lugar, a partir de máscaras: un terreno base y capas encima donde lo digan sus máscaras, tantas como hagan falta. Base es el terreno en todas partes (o Abajo, si está conectado); cada capa pone su terreno donde su máscara supera Umbral, las capas posteriores encima de las anteriores (roca en las pendientes, luego grava en los pedregales, luego arena en las playas, luego nieve). Conecta una máscara a la última Capa, vacía, y aparece una nueva; elige el terreno de cada capa en los ajustes del nodo. Dither deshilacha los bordes para que los terrenos se mezclen bloque a bloque. Los terrenos se nombran como en la lista de terrenos del mundo (Grass, Rock, Gravel, Sand, Snow…). Conéctalo a Terreno del Map Output.

Entradas:

- `under` (terrain, optional) — Los terrenos donde no se pone ninguna capa (los del propio mapa, a través de una entrada Mapa). Si se deja vacía: Base en todas partes.
- `layer.<name>` (mask, optional) — Dónde está el terreno de esta capa, en el orden de los números.

Salidas:

- `terrain` (terrain) — El terreno de cada lugar.
- `color` (color) — El color de cada terreno, para las vistas previas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `base` | texto | `Grass` |  | El terreno en todas partes donde no hay capa. |
| `threshold` | número | 0.5 | 0 a 1 | Dónde pone su terreno la máscara de una capa. |
| `dither` | número | 0.3 | 0 a 1 | Cuánto se deshilachan los bordes, bloque a bloque. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "layers": { "type": "terrain.layers@2", "inputs": { "layer.1": "slopes", "layer.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "terrain": "layers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Select terrain — `terrain.select` {#select-terrain--terrainselect}

Una máscara de dónde hay un terreno: 1 donde el terreno es el nombrado. Saca un terreno de un mapa de terrenos (de Terrain layers, o el del propio mapa a través de una entrada Mapa), para poner plantas solo sobre la hierba o para elevar la nieve donde hay nieve.

Entradas:

- `terrain` (terrain) — Los terrenos.

Salidas:

- `mask` (mask) — 1 donde el terreno es Nombre.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `name` | texto | `Grass` |  | El terreno elegido, por su nombre. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "select" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "select": { "type": "terrain.select", "inputs": { "terrain": "terrains" } },
    "terrains": { "type": "terrain.layers" }
  }
}
```

### Color auto (1.2) — `legacy.auto_color` {#auto-colour-12--legacyauto_color}

Colores naturales a partir del relieve solo: valles, praderas, roca en las pendientes empinadas, nieve en los picos. Paleta son los colores del terreno; Línea de nieve, dónde empieza la nieve, en bloques; Rock slope, la pendiente en la que se ve la roca, en grados.

Una simulación: trabaja sobre todo el terreno a la resolución de las simulaciones.

Entradas:

- `height` (height) — El relieve que se colorea.

Salidas:

- `colour` (color) — Sus colores.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `palette` | opción | `temperate` | `temperate`, `alpine`, `desert`, `arctic`, `volcanic`, `tropical`, `lunar`, `martian` | Los colores del terreno. `temperate`: praderas, bosques, roca gris, nieve. `alpine`: praderas de altura, pedregales, nieve. `desert`: arena y roca roja. `arctic`: tundra, hielo, nieve. `volcanic`: ceniza y basalto. `tropical`: selva y roca oscura. `lunar`: los grises de la luna. `martian`: polvo y roca color óxido. |
| `snow_line` | número | 200 | -64 a 4096 bloques | Dónde empieza la nieve. En bloques. |
| `rock_slope` | número | 38 | 0 a 90 grados | La pendiente en la que se ve la roca. En grados. |
| `seed` | entero | 1 | 0 a 4294967295 | Otra semilla varía los colores. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "auto_color": { "type": "legacy.auto_color", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "auto_color", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Combinar {#combine}

### Combinar — `combine.layers` {#combine--combinelayers}

Combina cualquier número de relieves o máscaras en uno según un modo, cada entrada a través de su propia máscara. Conecta los relieves a In 1, In 2 y las siguientes: aparece una nueva entrada vacía en cuanto se conecta la última. In 1 es la base; cada entrada posterior se combina con lo que tiene encima según el modo, tanto como diga su máscara (en todas partes si su máscara no está conectada) y Fuerza. Una máscara Constante da a una entrada un peso propio. Máx coloca formas del relieve una junto a otra, Añadir las eleva sobre una llanura, Fundir con máscaras inserta un paisaje dentro de otro.
- `in.<name>` (height, optional) — Un relieve o una máscara que se combina, en el orden de los números.
- `mask.<name>` (mask, optional) — Dónde se combina la entrada del mismo número, y cuánto (en todas partes si no está conectada).

Salidas:

- `height` (height) — Las entradas combinadas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `mode` | opción | `max` | `blend`, `add`, `subtract`, `max`, `min`, `multiply`, `average`, `difference`, `screen`, `overlay`, `power` | Cómo se combina cada entrada con las anteriores. `blend`: cada entrada se pone sobre las anteriores a través de su máscara: donde la máscara vale 1, la entrada. `add`: cada entrada se eleva encima de las anteriores. `subtract`: cada entrada se excava en las anteriores. `max`: la más alta de las entradas: formas del relieve una junto a otra. `min`: la más baja de las entradas: un relieve recortado por los demás. `multiply`: las entradas multiplicadas: máscaras que se recortan entre sí. `average`: la media de las entradas, cada una ponderada por su máscara. `difference`: cuánto se aleja cada entrada de las anteriores. `screen`: 1 − (1 − A)(1 − B), para máscaras: cualquiera de ellas. `overlay`: para máscaras: cada entrada acentúa el contraste de las anteriores. `power`: para máscaras: las anteriores elevadas a la potencia de cada entrada, lo que las oscurece donde esta es alta. |
| `strength` | número | 1 | 0 a 1 | Cuánto se toma de cada entrada después de la primera: 0 deja In 1. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "layers": { "type": "combine.layers", "inputs": { "in.1": "relief", "in.2": "relief", "mask.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "layers" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

### Fundir — `combine.blend@2` {#blend--combineblend2}

Combina relieves, A, B, C y los siguientes, según un modo, cada uno a través de su propia máscara cuando la tiene. Conecta los relieves a A, B y los siguientes: aparece una nueva entrada vacía en cuanto se conecta la última. A es la base; cada entrada posterior se combina con lo que tiene encima según su modo (el Modo del nodo, salvo que la entrada tenga uno propio), tanto como diga su máscara (en todas partes si no está conectada) y Fuerza. Añadir eleva montañas sobre una llanura, Máx coloca formas del relieve una junto a otra, Sustituir con una máscara pone un paisaje dentro de otro.
- `in.<name>` (height, optional) — Un relieve que se combina, en el orden de las letras.
- `mask.<name>` (mask, optional) — Dónde se combina la entrada de la misma letra, y cuánto (en todas partes si no está conectada).

Salidas:

- `height` (height) — Las entradas combinadas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `mode` | opción | `add` | `add`, `subtract`, `multiply`, `max`, `min`, `average`, `difference`, `screen`, `overlay`, `replace` | Cómo se combina cada entrada con las de encima, salvo que tenga un modo propio. `add`: A + B: B elevado encima de A. `subtract`: A − B: B excavado en A. `multiply`: A × B: con una máscara, A donde la máscara vale 1 y 0 donde vale 0. `max`: el más alto de A y B: dos formas del relieve una junto a otra. `min`: el más bajo de A y B: un relieve recortado por otro. `average`: a medio camino entre A y B. `difference`: cuánto se separan A y B. `screen`: 1 − (1 − A)(1 − B), para máscaras: una u otra. `overlay`: para máscaras: B acentúa el contraste de A. `replace`: B: con una máscara, B donde la máscara vale 1 y A en el resto. |
| `strength` | número | 1 | 0 a 1 | Cuánto se toma de cada entrada después de A: 0 deja A. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "blend": { "type": "combine.blend@2", "inputs": { "in.1": "relief", "in.2": "relief", "mask.2": "slopes" } },
    "out": { "type": "output.map", "inputs": { "height": "blend" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```

## Geometría {#geometry}

### Dispersar — `points.scatter` {#scatter--pointsscatter}

Puntos repartidos por el terreno, tantos como pida una máscara de densidad, nunca más cerca que una separación. Como mucho un punto en cada cuadrado de Separación bloques, en un sitio propio dentro de él: se conserva donde un sorteo al azar cae por debajo de la densidad en ese lugar. Árboles, rocas, ruinas o los lugares donde pueden empezar las aldeas: dale la máscara de dónde pueden estar y el relieve para la altura de los puntos.

Crea geometría sobre todo el terreno de una vez, leyendo relieves y máscaras a la resolución de las simulaciones.

Entradas:

- `density` (mask, optional) — Lo probable que es un punto en cada lugar, de 0 a 1. Si se deja vacía: 1 en todas partes.
- `height` (height, optional) — El relieve sobre el que están los puntos: su altura. Si se deja vacía: el nivel del mar.

Salidas:

- `points` (points) — Los puntos, cada uno sobre el relieve, girado al azar.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `spacing` | número | 64 | 2 a 16384 bloques | El tamaño de los cuadrados en los que se sortean los puntos: no hay dos puntos mucho más cerca que la mitad de esto. En bloques. Normalmente de 4 a 1024. |
| `jitter` | número | 0.8 | 0 a 1 | Cuánto se desvía un punto dentro de su cuadrado: 0 los alinea en una cuadrícula. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "scatter": { "type": "points.scatter" }
  }
}
```

### Points to mask — `points.mask` {#points-to-mask--pointsmask}

Una máscara de discos alrededor de puntos: 1 a menos de Radio de uno, desvaneciéndose hasta 0 a lo largo de Softness. Dónde están los puntos, como máscara: mantén el bosque fuera de los lugares que ocupa una aldea, eleva un montículo bajo cada ruina, pinta el suelo alrededor de cada árbol.

Entradas:

- `points` (points) — Los puntos.

Salidas:

- `mask` (mask) — 1 cerca de los puntos.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `radius` | número | 8 | 0 a 4096 bloques | Hasta qué distancia alrededor de cada punto vale 1 la máscara, en bloques (por la escala del punto). Normalmente de 0 a 128. |
| `softness` | número | 4 | 0 a 4096 bloques | A qué distancia más allá de Radio se desvanece hasta 0, en bloques. Normalmente de 0 a 64. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "mask": { "type": "points.mask", "inputs": { "points": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "mask.mask": "mask" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Village site — `village.site` {#village-site--villagesite}

Dónde van las plazas de una aldea: en tierra llana y seca de la zona, una por cada barrio. La primera etapa de una aldea. Las plazas se sitúan donde el terreno es más llano y seco cerca del centro de la zona, tanto como pida Flat ground; una aldea de más de cuarenta casas recibe más barrios, cada uno alrededor de su propia plaza. Casas, Densidad y Dispersión fijan hasta dónde llega la aldea, y los caminos lo siguen.

Crea geometría sobre todo el terreno de una vez, leyendo relieves y máscaras a la resolución de las simulaciones.

Entradas:

- `height` (height, optional) — El relieve sobre el que está la aldea. Si se deja vacía: el nivel del mar.
- `area` (mask, optional) — Dónde puede ir la aldea: por encima de la mitad. Como mucho 4096 × 4096 bloques. Si se deja vacía: todo el terreno.

Salidas:

- `squares` (points) — Las plazas, lo primero de la aldea.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `houses` | entero | 18 | 3 a 120 | Cuántas casas (sin contar pozos, puestos, molinos y torres): la aldea se extiende tanto como necesite para albergarlas. |
| `density` | número | 0.6 | 0.2 a 1 | De holgada (0.2) a apretada (1): lo seguidas que van las parcelas a lo largo de los caminos. |
| `spread` | número | 0.5 | 0 a 1 | De una aldea compacta (0) a una aldea alargada a lo largo de sus caminos (1). |
| `flat` | número | 0.7 | 0 a 1 | Cuánto prefieren las plazas el terreno llano frente al centro de la zona. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "site": { "type": "village.site" }
  }
}
```

### Village roads — `village.roads` {#village-roads--villageroads}

Los caminos de una aldea: caminos principales que siguen el terreno entre sus plazas y hacia fuera de ella, y caminos secundarios que salen de ellos. Los caminos principales se abren paso entre las plazas y hacia el borde de la zona, eligiendo pendientes suaves y tierra seca; los secundarios se ramifican de ellos cada pocas decenas de bloques, más largos cuanto mayor es Dispersión. Type son los bloques con los que se trazan al aplicar el mapa; Ancho, el ancho de los caminos principales (0: el del paquete).

Crea geometría sobre todo el terreno de una vez, leyendo relieves y máscaras a la resolución de las simulaciones.

Lee los archivos que nombran sus ajustes y los sigue cuando cambian.

Entradas:

- `height` (height, optional) — El relieve sobre el que está la aldea. Si se deja vacía: el nivel del mar.
- `area` (mask, optional) — Dónde puede ir la aldea: por encima de la mitad. Como mucho 4096 × 4096 bloques. Si se deja vacía: todo el terreno.
- `squares` (points) — Las plazas, de Village site.

Salidas:

- `roads` (splines) — Los caminos: principales, secundarios y las plazas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `pack` | texto | `` |  | La carpeta del paquete de aldea: sus schematics por tipo (house/, church/, farm/…) y su village.json. |
| `road` | opción | `theme` | `theme`, `dirt`, `premium`, `stone`, `planks` | Los bloques con los que se trazan los caminos. `theme`: los bloques que el village.json del paquete da a sus caminos. `dirt`: camino de tierra y un poco de tierra infértil. `premium`: camino de tierra y grava, tierra infértil en los bordes. `stone`: roca, andesita y ladrillos de piedra, losas donde suben. `planks`: tablones de abeto y de roble. |
| `spread` | número | 0.5 | 0 a 1 | De una aldea compacta (0) a una aldea alargada a lo largo de sus caminos (1). |
| `width` | entero | 0 | 0 a 9 | El ancho de los caminos principales en bloques; 0 conserva el del paquete. |
| `theme` | texto | `` |  | Qué tema del paquete, cuando tiene varios: el primero si se deja vacío. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "roads": "roads" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "roads": { "type": "village.roads", "inputs": { "squares": "places" } }
  }
}
```

### Village walls — `village.walls` {#village-walls--villagewalls}

Lo que rodea una aldea, tres bloques dentro de su zona: una valla, un seto, un muro bajo o murallas con torres, y una puerta donde cruza un camino principal. La línea del muro sigue el contorno de la zona; los caminos secundarios se detienen antes de llegar a ella y los principales pasan por sus puertas (Roads out son los caminos así cortados). Con Cerca desactivado, no dibuja ningún muro y deja pasar los caminos tal como están.

Crea geometría sobre todo el terreno de una vez, leyendo relieves y máscaras a la resolución de las simulaciones.

Lee los archivos que nombran sus ajustes y los sigue cuando cambian.

Entradas:

- `height` (height, optional) — El relieve sobre el que está la aldea. Si se deja vacía: el nivel del mar.
- `area` (mask, optional) — Dónde puede ir la aldea: por encima de la mitad. Como mucho 4096 × 4096 bloques. Si se deja vacía: todo el terreno.
- `roads` (splines) — Los caminos, de Village roads (o de Village walls).
- `squares` (points, optional) — Las plazas, de Village site: los muros rodean el alcance de la aldea en torno a ellas. Si se deja vacía: alrededor de toda la zona.
- `buildings` (instances, optional) — Los edificios, de Village buildings: los muros los rodean, a ocho bloques.
- `fields` (footprints, optional) — Los campos, que también quedan dentro de los muros.

Salidas:

- `walls` (splines) — La línea del muro, cerrada.
- `towers` (points) — Sus esquinas, torres y puertas.
- `roads` (splines) — Los caminos, con los secundarios cortados en el muro, y las líneas del muro: lo que reciben los caminos del Map Output.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `on` | booleano | true |  | Si la aldea tiene muros. |
| `style` | opción | `wooden-fence` | `wooden-fence`, `spruce-fence`, `post-and-rail`, `hedge`, `flowering-hedge`, `low-stone-wall`, `dry-stone-wall`, `stone-and-fence`, `palisade`, `ramparts` | Lo que la rodea. `wooden-fence`: una valla de roble, con un poste de roble de vez en cuando, algunos con un farol. `spruce-fence`: una valla de abeto sobre postes de abeto. `post-and-rail`: travesaños de abedul entre postes descortezados. `hedge`: un seto de hojas de roble de dos bloques de alto, con un arco sobre sus puertas. `flowering-hedge`: un seto de azalea, florecido aquí y allá. `low-stone-wall`: un muro de roca de un bloque de alto, musgoso en algunos tramos. `dry-stone-wall`: piedras amontonadas de una o dos de alto. `stone-and-fence`: una hilada de roca con una valla encima. `palisade`: troncos de abeto de tres o cuatro de alto, con una viga sobre sus puertas. `ramparts`: las murallas del tema: almenas, torres en las esquinas y a lo largo de ellas. |
| `pack` | texto | `` |  | La carpeta del paquete de aldea: sus schematics por tipo (house/, church/, farm/…) y su village.json. |
| `theme` | texto | `` |  | Qué tema del paquete, cuando tiene varios: el primero si se deja vacío. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } },
    "walls": { "type": "village.walls", "inputs": { "roads": "streets" } }
  }
}
```

### Village plots — `village.plots` {#village-plots--villageplots}

Parcelas a ambos lados de los caminos de una aldea, cada una del tamaño de edificio que le convendría y con su puerta hacia el camino. Una parcela cada 9 a 15 bloques a lo largo de cada camino, menos cuanto más baja Densidad; primero las más cercanas a las plazas. Sus tamaños tienden a pequeños o grandes según pida Small ↔ large, y algo mayores lejos de las plazas.

Crea geometría sobre todo el terreno de una vez, leyendo relieves y máscaras a la resolución de las simulaciones.

Lee los archivos que nombran sus ajustes y los sigue cuando cambian.

Entradas:

- `squares` (points) — Las plazas, de Village site.
- `roads` (splines) — Los caminos, de Village roads (o de Village walls).

Salidas:

- `plots` (footprints) — Las parcelas: cada una con su puerta, su orientación y su clase de tamaño.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `density` | número | 0.6 | 0.2 a 1 | De holgada (0.2) a apretada (1): lo seguidas que van las parcelas a lo largo de los caminos. |
| `size_bias` | número | 0 | -1 a 1 | De casas pequeñas (−1) a casas grandes y mansiones (+1). |
| `pack` | texto | `` |  | La carpeta del paquete de aldea: sus schematics por tipo (house/, church/, farm/…) y su village.json. |
| `theme` | texto | `` |  | Qué tema del paquete, cuando tiene varios: el primero si se deja vacío. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "plots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

### Village buildings — `village.buildings` {#village-buildings--villagebuildings}

Un edificio del paquete en cada parcela que tenga sitio para él, con la puerta hacia el camino: casas, la iglesia junto a la plaza, granjas con sus campos hacia el borde. Cada parcela sortea un tipo según las proporciones y reglas del paquete (la iglesia y los pozos cerca de la plaza, las herrerías y tabernas cerca del mercado, las granjas y torres hacia el borde, las mansiones en las alturas) y luego un schematic del tamaño que le conviene a la parcela, girado hacia el camino; uno más pequeño cuando no hay sitio. Las granjas conservan un campo detrás, tan a menudo como pida Campos. Se detiene al llegar a Casas casas.

Crea geometría sobre todo el terreno de una vez, leyendo relieves y máscaras a la resolución de las simulaciones.

Lee los archivos que nombran sus ajustes y los sigue cuando cambian.

Entradas:

- `height` (height, optional) — El relieve sobre el que está la aldea. Si se deja vacía: el nivel del mar.
- `area` (mask, optional) — Dónde puede ir la aldea: por encima de la mitad. Como mucho 4096 × 4096 bloques. Si se deja vacía: todo el terreno.
- `squares` (points) — Las plazas, de Village site.
- `roads` (splines) — Los caminos, de Village roads (o de Village walls).
- `walls` (splines, optional) — La línea de los muros, de Village walls: se deja libre.
- `plots` (footprints) — Las parcelas, de Village plots.

Salidas:

- `buildings` (instances) — Los edificios: los schematics del paquete colocados y girados.
- `fields` (footprints) — Los campos de las granjas, cada uno con su cultivo.
- `roads` (splines) — Los caminos, con los secundarios cortados tras su último edificio (en el resto no se abre ninguna puerta).

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `pack` | texto | `` |  | La carpeta del paquete de aldea: sus schematics por tipo (house/, church/, farm/…) y su village.json. |
| `houses` | entero | 18 | 3 a 120 | Cuántas casas (sin contar pozos, puestos, molinos y torres): la aldea se extiende tanto como necesite para albergarlas. |
| `size_bias` | número | 0 | -1 a 1 | De casas pequeñas (−1) a casas grandes y mansiones (+1). |
| `fields` | número | 1 | 0 a 1 | La proporción de granjas que conservan un campo. |
| `mill` | opción | `auto` | `auto`, `wind`, `water`, `none` | Qué molino tiene la aldea. `auto`: un molino de agua cuando hay agua cerca y el paquete tiene uno; si no, un molino de viento. `wind`: un molino de viento, hacia el borde. `water`: un molino de agua junto al agua. `none`: ningún molino. |
| `max_slope` | entero | 10 | 1 a 32 | Lo máximo que puede subir el terreno de una parcela de un lado a otro, en bloques. |
| `margin` | entero | 1 | 0 a 8 | Bloques que se dejan libres alrededor de cada edificio, como mínimo. |
| `theme` | texto | `` |  | Qué tema del paquete, cuando tiene varios: el primero si se deja vacío. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "buildings": { "type": "village.buildings", "inputs": { "plots": "lots", "roads": "streets", "squares": "places" } },
    "lots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "structures": "buildings" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

### Village props — `village.props` {#village-props--villageprops}

El atrezo de una aldea: puestos de mercado alrededor de la plaza, farolas y bancos a lo largo de los caminos, heno y carros junto a las granjas, vallas alrededor de los campos. El atrezo propio del paquete (sus carpetas props/ y market/) cuando lo tiene, y si no, el sencillo de Massif; Props fija cuánto, y los puestos del mercado se mantienen diga lo que diga. Everything son los edificios y el atrezo juntos, para el mapa.

Crea geometría sobre todo el terreno de una vez, leyendo relieves y máscaras a la resolución de las simulaciones.

Lee los archivos que nombran sus ajustes y los sigue cuando cambian.

Entradas:

- `height` (height, optional) — El relieve sobre el que está la aldea. Si se deja vacía: el nivel del mar.
- `area` (mask, optional) — Dónde puede ir la aldea: por encima de la mitad. Como mucho 4096 × 4096 bloques. Si se deja vacía: todo el terreno.
- `squares` (points) — Las plazas, de Village site.
- `roads` (splines) — Los caminos, de Village roads (o de Village walls).
- `walls` (splines, optional) — La línea de los muros, de Village walls: se deja libre.
- `buildings` (instances) — Los edificios, de Village buildings.
- `fields` (footprints, optional) — Los campos, de Village buildings.

Salidas:

- `props` (instances) — El atrezo.
- `all` (instances) — Los edificios, el atrezo y los campos: lo que reciben las estructuras del Map Output.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `pack` | texto | `` |  | La carpeta del paquete de aldea: sus schematics por tipo (house/, church/, farm/…) y su village.json. |
| `props` | número | 0.5 | 0 a 1 | Cuánto atrezo: nada (0) a mucho (1). |
| `theme` | texto | `` |  | Qué tema del paquete, cuando tiene varios: el primero si se deja vacío. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "houses": { "type": "village.buildings", "inputs": { "height": "relief", "plots": "lots", "roads": "streets", "squares": "places" } },
    "lots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "structures": "props" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "props": { "type": "village.props", "inputs": { "buildings": "houses", "roads": "streets", "squares": "places" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

### Village ground — `village.ground` {#village-ground--villageground}

El relieve nivelado bajo los edificios y campos de una aldea, y una máscara de lo que ocupa la aldea. El suelo de cada edificio se rebaja o se eleva hasta su planta, con una pendiente que vuelve al terreno en cuatro bloques; el de cada campo, hasta el suyo. La máscara vale 1 bajo los edificios, los campos y los caminos: úsala para mantener el bosque y las vetas de mineral fuera de la aldea.

Entradas:

- `height` (height, optional) — El relieve. Si se deja vacía: el nivel del mar.
- `buildings` (instances) — Los edificios (y el atrezo), de la aldea.
- `fields` (footprints, optional) — Los campos.
- `roads` (splines, optional) — Los caminos.

Salidas:

- `height` (height) — El relieve nivelado bajo la aldea.
- `mask` (mask) — 1 donde está la aldea.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "ground": { "type": "village.ground", "inputs": { "buildings": "houses" } },
    "houses": { "type": "village.buildings", "inputs": { "height": "relief", "plots": "lots", "roads": "streets", "squares": "places" } },
    "lots": { "type": "village.plots", "inputs": { "roads": "streets", "squares": "places" } },
    "out": { "type": "output.map", "inputs": { "height": "ground" } },
    "places": { "type": "points.scatter", "inputs": { "height": "relief" }, "params": { "spacing": 256 } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "streets": { "type": "village.roads", "inputs": { "height": "relief", "squares": "places" } }
  }
}
```

## Volúmenes {#volumes}

### Relief to volume — `volume.from_height` {#relief-to-volume--volumefrom_height}

El suelo de un relieve como volumen: materia bajo sus alturas, aire encima. Donde empiezan los volúmenes: se le recortan cuevas, se le añaden arcos y salientes, y Volume to relief vuelve a leer su parte superior. Su valor es la altura sobre el suelo en bloques, negativa por debajo.

Entradas:

- `height` (height) — El relieve.

Salidas:

- `volume` (density) — Negativo bajo el suelo; en el resto, la altura sobre él.

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "from_height": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "from_height" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Sphere — `volume.sphere` {#sphere--volumesphere}

Una bola, o una alrededor de cada punto: una sala que excavar, una roca que añadir. Una bola de Radio bloques en un lugar del terreno y a una altura; si se le dan puntos, una en cada uno (con su radio por la escala del punto, Profundidad bloques por debajo de él): cámaras donde las puso Dispersar. Su valor es la distancia a su superficie, negativa dentro.

Entradas:

- `points` (points, optional) — Dónde están las bolas. Si se deja vacía: una bola, en el lugar de los ajustes.

Salidas:

- `volume` (density) — Negativo dentro de las bolas.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `x` | número | 0.5 | -1 a 2 fracción del lado del terreno | Dónde está, de oeste a este a lo largo del terreno. En fracción del lado del terreno. Normalmente de 0 a 1. |
| `z` | número | 0.5 | -1 a 2 fracción del lado del terreno | Dónde está, de norte a sur a lo largo del terreno. En fracción del lado del terreno. Normalmente de 0 a 1. |
| `y` | número | 20 | -2048 a 4096 bloques | La altura de su centro, en bloques. Normalmente de -64 a 320. |
| `radius` | número | 16 | 0 a 4096 bloques | En bloques. Normalmente de 0 a 128. |
| `squash` | número | 1 | 0.1 a 4 | Su altura respecto a su anchura: por debajo de 1, una sala achatada. |
| `depth` | número | 0 | 0 a 4096 bloques | Si se dan puntos, a qué distancia por debajo de ellos quedan los centros de las bolas. En bloques. Normalmente de 0 a 256. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "sphere" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "sphere": { "type": "volume.sphere" }
  }
}
```

### Box — `volume.box` {#box--volumebox}

Una caja de aristas redondeadas: una habitación, una galería, un bloque de roca. Una caja de Ancho × Altura × Length bloques en un lugar del terreno y a una altura, girada sobre la vertical y redondeada en sus aristas. Su valor es la distancia a su superficie, negativa dentro.

Salidas:

- `volume` (density) — Negativo dentro de la caja.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `x` | número | 0.5 | -1 a 2 fracción del lado del terreno | Dónde está su centro, de oeste a este a lo largo del terreno. En fracción del lado del terreno. Normalmente de 0 a 1. |
| `z` | número | 0.5 | -1 a 2 fracción del lado del terreno | Dónde está su centro, de norte a sur a lo largo del terreno. En fracción del lado del terreno. Normalmente de 0 a 1. |
| `y` | número | 20 | -2048 a 4096 bloques | La altura de su centro, en bloques. Normalmente de -64 a 320. |
| `width` | número | 32 | 0 a 4096 bloques | De oeste a este, en bloques. Normalmente de 0 a 256. |
| `height` | número | 16 | 0 a 4096 bloques | De abajo arriba, en bloques. Normalmente de 0 a 256. |
| `length` | número | 32 | 0 a 4096 bloques | De norte a sur, en bloques. Normalmente de 0 a 256. |
| `turn` | número | 0 | -180 a 180 grados | Giro sobre la vertical. En grados. |
| `rounding` | número | 2 | 0 a 4096 bloques | El radio de sus aristas redondeadas. En bloques. Normalmente de 0 a 32. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "box": { "type": "volume.box" },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "box" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Tube — `volume.tube` {#tube--volumetube}

Un túnel a lo largo de líneas: una cueva que sigue un trazado dibujado, un tubo de lava, una mina. Un túnel redondo de Radio bloques a lo largo de cada línea (su anchura, cuando Radio es 0), Profundidad bloques por debajo de los puntos de la línea, más ancho y más estrecho a lo largo de su recorrido según Variación. Dibuja el trazado, o dale las splines de un río o de un camino para excavar debajo. Su valor es la distancia a la pared del túnel, negativa dentro.

Entradas:

- `splines` (splines, optional) — Las líneas que seguir. Si se deja vacía: la línea dibujada en Path.

Salidas:

- `volume` (density) — Negativo dentro de los túneles.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `path` | curva | none | cada `x`, `z` | La línea que sigue el túnel, cuando no se dan splines (x y z a lo largo del terreno). |
| `y` | número | 20 | -2048 a 4096 bloques | La altura del trazado dibujado. En bloques. Normalmente de -64 a 320. |
| `radius` | número | 4 | 0 a 4096 bloques | En bloques; 0: la mitad del ancho de cada línea. Normalmente de 0 a 32. |
| `depth` | número | 0 | 0 a 4096 bloques | A qué distancia por debajo de los puntos de las líneas discurre el túnel. En bloques. Normalmente de 0 a 256. |
| `variation` | número | 0.3 | 0 a 1 | Cuánto se ensancha y se estrecha a lo largo de su recorrido. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "tube" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "tube": { "type": "volume.tube", "params": { "path": [{ "x": 0.2, "z": 0.55 }, { "x": 0.5, "z": 0.45 }, { "x": 0.8, "z": 0.5 }] } }
  }
}
```

### Noise volume — `volume.noise` {#noise-volume--volumenoise}

Manchas de ruido 3D que ocupan una parte del espacio: bolsas, roca esponjosa, islas flotantes. Ruido de gradiente 3D de tres octavas, cortado para que el volumen ocupe Proporción del espacio, en manchas de unos Escala bloques de ancho (más achatadas cuanto más baja Squash). Limítalo a una franja de alturas o a una máscara con Limit volume, excávalo en el suelo o añádelo encima.

Salidas:

- `volume` (density) — Negativo dentro de las manchas, aproximadamente en bloques.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `share` | número | 0.2 | 0 a 1 | La parte del espacio que ocupan las manchas. |
| `scale` | número | 48 | 0 a 4096 bloques | El tamaño aproximado de una mancha, en bloques. Normalmente de 0 a 256. |
| `squash` | número | 0.6 | 0.1 a 4 | Su altura respecto a su anchura. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "noise": { "type": "volume.noise" },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "noise" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Cave noise — `volume.caves` {#cave-noise--volumecaves}

Las cuevas de ruido del juego como volumen —cámaras con pilares, túneles sinuosos, fideos— entre dos alturas, donde diga una máscara. El ruido con el que el juego excava sus cuevas desde la 1.18, como volumen al que seguir dando forma: cámaras «queso» con pilares, túneles «espagueti» y «fideos», cada uno con su densidad y su tamaño, que se desvanecen hacia Lo más bajo y Lo más alto y donde la máscara baja. A diferencia de una Cave layer, no tiene techo, acuíferos ni decoración: combínalo con otros volúmenes (mantenlo bajo un relieve con Combinar ▸ Intersecar, excávalo a lo largo de una franja de estratos con una máscara) y luego excávalo a través de Volume carve del Map Output.

Entradas:

- `mask` (mask, optional) — Dónde van las cuevas, de 0 a 1. Si se deja vacía: 1 en todas partes.

Salidas:

- `volume` (density) — Negativo en las cuevas, aproximadamente en bloques.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `cheese` | número | 0.5 | 0 a 1 | Cuánta roca ocupan las cámaras. |
| `spaghetti` | número | 0.5 | 0 a 1 | Cuántos túneles sinuosos. |
| `noodles` | número | 0.3 | 0 a 1 | Cuántos túneles finos. |
| `low` | número | -56 | -2048 a 4096 bloques | La altura más baja a la que llegan las cuevas. En bloques. Normalmente de -64 a 320. |
| `high` | número | 48 | -2048 a 4096 bloques | La altura más alta a la que llegan. En bloques. Normalmente de -64 a 320. |
| `size` | número | 1 | 0.5 a 2 | Lo grandes que son (1: como las excava el juego). |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "caves": { "type": "volume.caves" },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "caves" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Combine volumes — `volume.combine@2` {#combine-volumes--volumecombine2}

Volúmenes como uno solo: su unión, uno sin los otros o lo que comparten, con una costura suave si se pide. Las operaciones booleanas de sólidos, sobre tantos volúmenes como haga falta: conéctalos a A, B y los siguientes —aparece una nueva entrada vacía en cuanto se conecta la última—. Cada entrada después de A se combina con lo que tiene encima según la Operación del nodo, o una propia: Union une cuevas en una sola red; Restar recorta (una cueva en el suelo, una puerta en un muro); Intersecar conserva solo lo que comparten. Smoothness redondea donde se encuentran, a lo largo de ese número de bloques.
- `in.<name>` (density, optional) — Un volumen, en el orden de las letras.

Salidas:

- `volume` (density) — Los volúmenes combinados.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `op` | opción | `union` | `union`, `subtract`, `intersect` | Cómo se combina cada entrada con las de encima, salvo que tenga una operación propia. `union`: ambos: lo que está dentro de cualquiera de ellos. `subtract`: A sin B: B recortado de A. `intersect`: solo lo que está dentro de ambos. |
| `smooth` | número | 0 | 0 a 4096 bloques | A lo largo de cuántos bloques se redondean las costuras. Normalmente de 0 a 32. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "combine": { "type": "volume.combine@2", "inputs": { "in.1": "ground", "in.2": "ground" } },
    "ground": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "combine" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Shape volume — `volume.shape` {#shape-volume--volumeshape}

Un volumen ampliado o reducido, y vuelto rugoso: paredes de roca que no sean lisas. Grow empuja la superficie hacia fuera ese número de bloques (negativo: hacia dentro); Rugosidad la mueve hacia dentro y hacia fuera hasta ese número de bloques con un ruido 3D de Roughness scale, para que las salas y túneles excavados tengan las paredes irregulares de las cuevas reales.

Entradas:

- `volume` (density) — El volumen.

Salidas:

- `volume` (density) — Ampliado y vuelto rugoso.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `grow` | número | 0 | -64 a 64 bloques | Bloques que la superficie se desplaza hacia fuera (hacia dentro si es negativo). |
| `roughness` | número | 2 | 0 a 4096 bloques | Cuánto desplaza el ruido la superficie, en bloques. Normalmente de 0 a 16. |
| `scale` | número | 8 | 0 a 4096 bloques | El tamaño de los relieves, en bloques. Normalmente de 0 a 64. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "ground": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "shape" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "shape": { "type": "volume.shape", "inputs": { "volume": "ground" } }
  }
}
```

### Limit volume — `volume.limit` {#limit-volume--volumelimit}

Un volumen mantenido entre dos alturas, o bajo el suelo, y donde diga una máscara. Mantiene un volumen entre Lo más bajo y Lo más alto y donde la máscara supera la mitad, desvaneciéndolo a lo largo de Transición bloques; con Bajo el suelo y un relieve, también al menos Cobertura bloques por debajo de su superficie, para que las cuevas nunca la atraviesen.

Entradas:

- `volume` (density) — El volumen.
- `mask` (mask, optional) — Dónde se mantiene. Si se deja vacía: en todas partes.
- `height` (height, optional) — El relieve, para Bajo el suelo. Si se deja vacía: ninguno.

Salidas:

- `volume` (density) — El volumen, mantenido donde se pide.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `low` | número | -64 | -2048 a 4096 bloques | La altura más baja a la que llega. En bloques. Normalmente de -64 a 320. |
| `high` | número | 320 | -2048 a 4096 bloques | La altura más alta a la que llega. En bloques. Normalmente de -64 a 320. |
| `fade` | número | 4 | 0 a 4096 bloques | A lo largo de cuántos bloques se desvanece en sus límites. Normalmente de 0 a 32. |
| `under` | booleano | true |  | Lo mantiene bajo el relieve dado. |
| `cover` | número | 4 | 0 a 4096 bloques | Bloques de suelo que se mantienen por encima de él, bajo el relieve. Normalmente de 0 a 64. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "ground": { "type": "volume.from_height", "inputs": { "height": "relief" } },
    "limit": { "type": "volume.limit", "inputs": { "volume": "ground" } },
    "out": { "type": "output.map", "inputs": { "height": "relief", "volume.carve": "limit" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Cave layer — `caves.layer` {#cave-layer--caveslayer}

Cuevas como las excava el juego desde la 1.18 —cámaras, túneles, fideos, barrancos, agua y lava— donde diga una máscara. Una de las capas de cuevas del mapa, hecha por el grafo: sus ajustes son los de la herramienta Cuevas, y la máscara indica dónde van sus cuevas (se aclaran donde baja). Conéctala a Cuevas del Map Output; Aplicar añade o actualiza la capa, marcada como del grafo, y el mapa la excava como excava las cuevas pintadas: acuíferos sellados, lava bajo el fondo de lava, biomas de cuevas y decoración al exportar. Varias capas pasan por Merge cave layers.

Entradas:

- `mask` (mask, optional) — Dónde van las cuevas, de 0 a 1. Si se deja vacía: 1 en todas partes.

Salidas:

- `layer` (layer) — La capa de cuevas, y cuánto ocupa de cada lugar.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `amount` | número | 1 | 0 a 1 | Qué parte de la zona enmascarada recibe la capa: más bajo, sus cuevas son menos y más dispersas. Un campo conectado a la entrada `@amount` lo controla punto por punto. |
| `cheese` | booleano | true |  | Grandes cámaras con pilares de roca en su interior (las cuevas «queso» del juego). |
| `cheese_density` | número | 0.5 | 0 a 1 | Cuánta roca ocupan las cámaras. |
| `spaghetti` | booleano | true |  | Túneles largos y sinuosos (las cuevas «espagueti» del juego). |
| `spaghetti_density` | número | 0.5 | 0 a 1 | Cuántos túneles. |
| `noodles` | booleano | true |  | Túneles finos, muchos. |
| `noodles_density` | número | 0.5 | 0 a 1 | Cuántos fideos. |
| `ravines` | booleano | true |  | Cortes largos, profundos y estrechos. |
| `ravines_density` | número | 0.3 | 0 a 1 | Cuántos barrancos. |
| `low` | número | -56 | -2048 a 4096 bloques | La altura más baja a la que llegan las cuevas, en bloques. Normalmente de -64 a 320. |
| `high` | número | 319 | -2048 a 4096 bloques | La altura más alta a la que llegan túneles y fideos; el techo los mantiene bajo el suelo. En bloques. Normalmente de -64 a 320. |
| `chambers_high` | número | 54 | -2048 a 4096 bloques | La altura más alta a la que llegan cámaras y barrancos: por debajo del nivel del mar, como en el juego. En bloques. Normalmente de -64 a 320. |
| `roof` | entero | 6 | 0 a 64 | Bloques de roca que se mantienen sobre las cuevas bajo la superficie del suelo, salvo en las entradas. |
| `openings` | número | 0.15 | 0 a 1 | La parte del terreno donde las cuevas pueden abrirse al cielo. |
| `cheese_size` | número | 1 | 0.5 a 2 | Lo grandes que son las cámaras (1: como las excava el juego). |
| `spaghetti_size` | número | 1 | 0.5 a 2 | Lo anchos y largos que son los túneles. |
| `noodles_size` | número | 1 | 0.5 a 2 | Lo anchos que son los fideos. |
| `ravines_size` | número | 1 | 0.5 a 2 | Lo largos y profundos que son los barrancos. |
| `aquifers` | booleano | true |  | Lagos de agua y de lava a sus propios niveles, separados entre sí por paredes de roca como los separa el juego. |
| `aquifer_density` | número | 0.35 | 0 a 1 | La proporción de zonas de la roca que contienen agua o lava. |
| `aquifer_size` | número | 1 | 0.5 a 2 | Lo grande que es una zona de un mismo nivel (1: 48 bloques de ancho, 24 de alto). |
| `water_high` | número | 56 | -2048 a 4096 bloques | El nivel más alto hasta el que se llena un acuífero. En bloques. Normalmente de -64 a 320. |
| `lava` | número | 0.35 | 0 a 1 | La proporción de zonas inundadas por debajo de Lava bajo que contienen lava en lugar de agua. |
| `lava_under` | número | 0 | -2048 a 4096 bloques | Lagos de lava solo por debajo de esta altura. En bloques. Normalmente de -64 a 320. |
| `lava_floor` | booleano | true |  | Las cuevas por debajo de la altura del fondo de lava están llenas de lava, sea cual sea su zona (la lava del juego bajo y −54). |
| `lava_floor_y` | número | -54 | -2048 a 4096 bloques | La parte superior del fondo de lava. En bloques. Normalmente de -64 a 320. |
| `seed` | semilla | — | 0 a 4294967295 | Otra semilla da otra variante de los mismos ajustes. Si se omite, se toma del nombre del nodo. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "layer": { "type": "caves.layer" },
    "out": { "type": "output.map", "inputs": { "caves": "layer", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Cave biome — `caves.biome` {#cave-biome--cavesbiome}

Un bioma de cueva —cuevas frondosas, cuevas de espeleotemas u oscuridad profunda— entre dos alturas, donde indica una máscara. Pinta un bioma de cueva en la roca entre Lo más bajo y Lo más alto donde indica la máscara, como lo pinta la herramienta Cave biome: las cuevas que haya ahí reciben su decoración al exportar (musgo y enredaderas, espeleotemas, sculk). Conéctalo a la entrada Cave biomes del Map Output; si hay varios, pasan por Merge cave layers. Aplicar añade el bioma donde el grafo lo da y deja el resto de los biomas de cueva del mapa como están.

Entradas:

- `mask` (máscara, opcional) — Dónde va el bioma, de 0 a 1. Si se deja vacía: 1 en todas partes.

Salidas:

- `layer` (capa) — El bioma, y qué parte de cada lugar ocupa.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `biome` | opción | `lush` | `lush`, `dripstone`, `deep_dark` | El bioma de cueva. `lush`: musgo, azaleas, enredaderas de cueva con bayas luminosas, plantaformas sobre charcas de arcilla, flores de esporas. `dripstone`: bloques de espeleotema, estalactitas y estalagmitas. `deep_dark`: sculk, sensores, chilladores y catalizadores (Minecraft 1.19 y posteriores). |
| `low` | número | -64 | -2048 a 4096 bloques | La altura más baja que llena, en bloques. Normalmente de -64 a 320. |
| `high` | número | 40 | -2048 a 4096 bloques | La altura más alta que llena, en bloques. Normalmente de -64 a 320. |
| `amount` | número | 1 | 0 a 1 | Qué parte de la zona enmascarada lo recibe. Un campo conectado a la entrada `@amount` lo controla lugar por lugar. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "biome": { "type": "caves.biome" },
    "out": { "type": "output.map", "inputs": { "cave_biomes": "biome", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

### Merge cave layers — `caves.merge@2` {#merge-cave-layers--cavesmerge2}

Capas de cuevas (o biomas de cueva) reunidas en una sola: cada lugar toma la más fuerte o, en el caso de los biomas de cueva, todas a sus propias alturas. Para un mapa con varios tipos de cuevas (túneles poco profundos por todas partes, grandes cámaras profundas bajo las montañas) o varios biomas de cueva: conéctalos a A, B y siguientes —aparece una nueva entrada vacía en cuanto se conecta la última— y lleva el resultado a las entradas Cuevas o Cave biomes del Map Output. Una columna contiene una sola capa de cuevas; con Both, los biomas de cueva a distintas alturas se apilan en una columna.
- `in.<name>` (capa, opcional) — Una capa de cuevas o un bioma de cueva, todos del mismo tipo.

Salidas:

- `layer` (capa) — La más fuerte en cada lugar.

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `mode` | opción | `stronger` | `stronger`, `both` | Cómo se fusionan las capas dadas en un mismo lugar. `stronger`: cada lugar toma la más fuerte de las dos, B donde son iguales: para las capas de cuevas, y para los biomas de cueva a las mismas alturas. `both`: solo biomas de cueva: donde se dan los dos, se pintan los dos, cada uno entre sus propias alturas (la oscuridad profunda abajo, las cuevas frondosas encima). |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "caves": { "type": "caves.layer" },
    "merge": { "type": "caves.merge@2", "inputs": { "in.1": "caves", "in.2": "caves" } },
    "out": { "type": "output.map", "inputs": { "caves": "merge", "height": "relief" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } }
  }
}
```

## Salidas {#outputs}

### Map output — `output.map` {#map-output--outputmap}

Lo que el grafo da al mapa: su suelo, agua, superficie, clima, vida, subsuelo y máscaras, con cada entrada opcional. Es el nodo final del grafo, como un material output en Blender: un único nodo con una entrada para cada cosa que el mapa puede recibir. Conecta solo lo que el grafo produce; una entrada que se deja vacía conserva lo que tiene el mapa (o toma el valor por defecto que muestra). Un grafo puede tener varios Map Output para comparar variantes: se usa la marcada como Activa.

Entradas:

- `height` (altura, opcional) — La altura del suelo, en bloques. Si se deja vacía: el suelo del mapa tal como está.
- `water` (altura, opcional) — La superficie de ríos y lagos, en bloques: donde queda por encima del suelo, el agua llena hasta ella. Si se deja vacía: ninguna, solo el mar del mundo.
- `albedo` (color, opcional) — El color del suelo: se eligen los bloques más parecidos a él cuando Terreno se deja vacía. Si se deja vacía: ninguno.
- `terrain` (terreno, opcional) — El terreno (el material de bloques) de cada columna. Si se deja vacía: a partir de Albedo cuando se da, si no, los terrenos del mapa.
- `biome` (bioma, opcional) — El bioma del juego de cada columna. Si se deja vacía: a partir de Temperatura y Humedad cuando se dan, si no, los biomas del mapa.
- `temperature` (máscara, opcional) — La temperatura del clima: 0 es −30 °C, 1 es +45 °C. Si se deja vacía: ninguna.
- `humidity` (máscara, opcional) — Lo húmedo que es el clima, de 0 a 1. Si se deja vacía: ninguna.
- `level.1.top` (altura, opcional) — La cima de un nivel de roca sobre el suelo (un nivel Sólido propio): islas flotantes, salientes, arcos. Si se deja vacía: ninguna.
- `level.1.bottom` (altura, opcional) — La cara inferior de ese nivel: donde está por encima del suelo, el vacío queda entre ambos. Si se deja vacía: ninguna.
- `level.1.color` (color, opcional) — El color de la roca de ese nivel: se eligen los bloques más parecidos a él, de la paleta de Albedo. Si se deja vacía: el color de la roca.
- `level.2.top` (altura, opcional) — La cima de un nivel de roca sobre el suelo (un nivel Sólido propio): islas flotantes, salientes, arcos. Si se deja vacía: ninguna.
- `level.2.bottom` (altura, opcional) — La cara inferior de ese nivel: donde está por encima del suelo, el vacío queda entre ambos. Si se deja vacía: ninguna.
- `level.2.color` (color, opcional) — El color de la roca de ese nivel: se eligen los bloques más parecidos a él, de la paleta de Albedo. Si se deja vacía: el color de la roca.
- `level.3.top` (altura, opcional) — La cima de un nivel de roca sobre el suelo (un nivel Sólido propio): islas flotantes, salientes, arcos. Si se deja vacía: ninguna.
- `level.3.bottom` (altura, opcional) — La cara inferior de ese nivel: donde está por encima del suelo, el vacío queda entre ambos. Si se deja vacía: ninguna.
- `level.3.color` (color, opcional) — El color de la roca de ese nivel: se eligen los bloques más parecidos a él, de la paleta de Albedo. Si se deja vacía: el color de la roca.
- `level.4.top` (altura, opcional) — La cima de un nivel de roca sobre el suelo (un nivel Sólido propio): islas flotantes, salientes, arcos. Si se deja vacía: ninguna.
- `level.4.bottom` (altura, opcional) — La cara inferior de ese nivel: donde está por encima del suelo, el vacío queda entre ambos. Si se deja vacía: ninguna.
- `level.4.color` (color, opcional) — El color de la roca de ese nivel: se eligen los bloques más parecidos a él, de la paleta de Albedo. Si se deja vacía: el color de la roca.
- `cover` (capa, opcional) — La capa de cobertura del suelo de cada columna (hierba, flores, musgo…), por su número entre las coberturas del mundo, y con qué intensidad. Si se deja vacía: la del mapa.
- `objects` (capa, opcional) — La capa de objetos de cada columna (árboles, rocas…), y con qué densidad. Si se deja vacía: la del mapa.
- `understory` (capa, opcional) — La capa de sotobosque de cada columna (arbustos, helechos…), y con qué densidad. Si se deja vacía: la del mapa.
- `pockets` (capa, opcional) — La capa de bolsas de cada columna (minerales, arcilla, grava en la roca), y con qué intensidad. Si se deja vacía: la del mapa.
- `caves` (capa, opcional) — Las cuevas de cada columna, de nodos Cave Layer: su primer plano es la clave de los ajustes de un nodo Cave Layer (no un número entre las capas del mapa), el segundo, qué parte de la zona ocupa la capa. Aplicar convierte la capa de cada nodo en una de las del mapa, marcada como del grafo. Si se deja vacía: las del mapa.
- `cave_biomes` (capa, opcional) — Biomas de cueva (cuevas frondosas, de espeleotemas, oscuridad profunda) entre sus alturas, de nodos Cave Biome: su primer plano es la clave de los ajustes de un nodo Cave Biome (o de dos fusionados con Both), el segundo, qué parte de la zona los recibe. Si se deja vacía: los del mapa.
- `annotations` (capa, opcional) — El color de anotación de cada columna. Si se deja vacía: el del mapa.
- `structures` (instancias, opcional) — Edificios, aldeas y estructuras del juego que colocar, cada uno construido sobre el suelo generado; volver a aplicar sustituye los que colocó el grafo, nunca los colocados a mano. Si se deja vacía: ninguno.
- `roads` (splines, opcional) — Caminos y senderos trazados a lo largo de sus líneas, con su anchura y tipo. Si se deja vacía: ninguno.
- `volume.carve` (densidad, opcional) — Un volumen recortado del suelo: donde su valor (aproximadamente la distancia a su superficie, en bloques) es negativo, aire, escrito en los bloques esculpidos del mapa. Si se deja vacía: ninguno.
- `volume.add` (densidad, opcional) — Un volumen de roca añadido: donde su valor (aproximadamente la distancia a su superficie, en bloques) es negativo, roca del terreno de la columna (arcos, salientes, roca flotante), escrita en los bloques esculpidos del mapa. Si se deja vacía: ninguno.
- `mask.flow` (máscara, opcional) — Por dónde corre el agua, escrito en el mapa como la máscara «flow». Si se deja vacía: ninguna.
- `mask.wear` (máscara, opcional) — Dónde se ha desgastado el suelo, escrito como la máscara «wear». Si se deja vacía: ninguna.
- `mask.deposition` (máscara, opcional) — Dónde se ha depositado sedimento, escrito como la máscara «deposition». Si se deja vacía: ninguna.
- `mask.snow` (máscara, opcional) — Dónde hay nieve, escrito como la máscara «snow». Si se deja vacía: ninguna.
- `mask.<name>` (máscara, opcional) — Cualquier otra máscara, escrita en el mapa con su nombre (mask.moss escribe «moss»).

| Ajuste | Tipo | Por defecto | Rango | Efecto |
|---|---|---|---|---|
| `active` | booleano | true |  | Si el mapa toma esta salida, cuando el grafo tiene varias. |
| `albedo_palette` | opción | `natural` | `natural`, `rock`, `desert`, `snowy`, `every` | Los bloques en los que se convierten Albedo y los colores de los niveles. `natural`: suelos, piedra, arena, nieve: los bloques de un paisaje natural. `rock`: solo piedras. `desert`: arenas, areniscas, terracotas. `snowy`: nieve, hielo, piedra clara. `every`: todos los bloques completos del juego. |
| `paint_biomes` | booleano | false |  | Pinta el suelo según los biomas: arena en los desiertos, nieve en la tundra. |

```json
{
  "terrain": { "seed": 0, "size": 4096 },
  "nodes": {
    "colours": { "type": "color.gradient", "inputs": { "in": "relief" } },
    "out": { "type": "output.map", "inputs": { "albedo": "colours", "height": "relief", "mask.rock": "slopes" } },
    "relief": { "type": "noise.fbm", "params": { "height": 250, "scale": 1500 } },
    "slopes": { "type": "mask.slope", "inputs": { "height": "relief" } }
  }
}
```
