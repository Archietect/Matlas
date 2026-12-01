<!-- source: 87749d897707dacfa4b17f8c3e1d8f35c2f1037b -->
# Si vienes de los scripts de WorldPainter {#coming-from-worldpainter-scripts}

[← Scripts](scripting.md)

Tus scripts de WorldPainter se ejecutan en Massif sin cambios: **Archivo ▸ Run
Script…** en el editor, `massif-cli script your-script.js arguments…` en
la línea de comandos. Esta página dice qué esperar.

## Lo mismo {#the-same}

- **La API.** `wp` y sus operaciones, sus opciones, sus comprobaciones y
  sus mensajes de error son los de WorldPainter: un script que funcionaba en
  WorldPainter funciona aquí, y un script con un error falla con el
  mensaje que da WorldPainter («You forgot to invoke go() on the getLayer()
  operation»). `print(e)` de un error muestra los mismos nombres de
  excepciones de Java.
- **Los resultados.** Massif aplica máscaras, filtros, capas y terrenos como
  lo hace WorldPainter, columna a columna: lo que hace un script es, una vez
  exportado, lo que habría hecho WorldPainter. Medido frente al propio
  WorldPainter con sus scripts de prueba y con scripts de 60 y 600
  máscaras: las mismas alturas, agua, terrenos, biomas, escarcha, bosques y
  anotaciones.
- **Números de terreno.** `applyTerrain(36)`, `toTerrain(0)` y
  `Terrain.VALUES[i]` numeran los terrenos como lo hacen los
  [valores de tipo de terreno](https://www.worldpainter.net/trac/wiki/Scripting/TerrainTypeValues)
  de WorldPainter (36 las playas, 0 la hierba).
- **Imágenes.** Las máscaras se leen como las lee Java: una máscara de 1 bit da 0 y 1, una
  máscara con paleta da los índices de la paleta, un mapa de alturas de 16 bits de 0 a
  65.535. `fromLevels(1, 255)` sobre una máscara en blanco y negro funciona como antes.
- **Rarezas conservadas.** Donde WorldPainter hace algo sorprendente, Massif
  también lo hace, para que los resultados coincidan: el
  `onlyOnLayer(layer).withValue(v)` de un filtro conserva las columnas donde la capa *no*
  tiene ese valor (y `exceptOnLayer(layer).withValue(v)` aquellas
  donde sí lo tiene); un terreno personalizado usado antes de `installCustomTerrain`
  pinta un terreno vacío (Massif avisa); un mapa hecho a partir de un mapa de alturas uno
  a uno queda 0,4375 de bloque más bajo, como lo hace WorldPainter.
- **Las variables.** `world`, `dimension`, `arguments`, `argv`, `argc`,
  `params`, `scriptDir`, `print`, y el descriptor en la cabecera del script.

## Diferente {#different}

- **Guardar.** `wp.saveWorld(world).toFile('map.world')` escribe `map.massif`:
  Massif conserva su propio formato. Lo dice cuando lo hace. Massif abre
  archivos `.world` (`wp.getWorld().fromFile(…)`) como lo hace su importación.
- **Playas.** El terreno Playas de WorldPainter se convierte en hierba con manchas de
  arena, grava y arcilla, como lo exporta WorldPainter: `getTerrainAt()` sobre una
  playa da esa hierba, arena, grava o arcilla, no `Terrain.BEACHES`.
- **Bosques a fuerza parcial.** Un bosque pintado a media fuerza conserva
  la mitad de sus columnas, tantas como el de WorldPainter: cuáles columnas es elección
  propia de Massif (WorldPainter coloca sus árboles al azar al exportar).
  Donde dos bosques se solapan, gana el más fuerte, y donde son igual de
  fuertes, el que WorldPainter conserva primero.
- **Mapas hechos a partir de un mapa de alturas.** Las alturas, el agua y las reglas del tema son
  las de WorldPainter (playas desde dos bloques bajo el agua hasta uno por encima, luego hierba,
  permadirt, mezcla de piedra y nieve profunda según la altura, escarcha en lo alto); donde
  WorldPainter difumina las franjas entre ellas con un ruido que siembra al
  azar, Massif usa su propio ruido, así que los bordes de esas franjas difieren
  de una ejecución de WorldPainter a la siguiente igual que con Massif. Un mapa de
  alturas escalado se lee de forma bilineal (WorldPainter, bicúbica).
- **Archivos.** Un script solo puede usar archivos de su carpeta, los que se le dan
  y las partidas guardadas de Minecraft; consulta [Qué puede tocar un script](scripting.md#what-a-script-may-touch).
- **Deshacer.** En el editor, una ejecución entera es un solo paso que deshacer.
- **Velocidad.** Cientos de máscaras tardan segundos: 600 máscaras sobre un mapa de 4096², 8 s
  frente a 6 minutos.

## Todavía no {#not-yet}

Estos detienen el script con «… is not supported yet»:

- `wp.mergeWorld()` (un TODO también en WorldPainter);
- las dimensiones de techo (`applyToSurfaceCeiling()` y similares);
- `onlyOnAutoBiome(id)` y `exceptOnAutoBiome(id)` (Massif decide los
  biomas automáticos al exportar);
- la capa Resources (Massif reparte sus minerales por todo el mapa: Editar ▸
  Minerales), Half Blocks, y la capa River de WorldPainter (los ríos de Massif:
  Editar ▸ Todo el mapa ▸ Ríos);
- clases de Java distintas de las que usan los scripts para los mapas (`java.io.File`,
  `java.util.*`…): usa las propias de JavaScript (`Math`, arrays, `JSON`);
- algunas llamadas de `dimension` y `world` que los scripts rara vez hacen
  (`getLayersAt`, `getMixedMaterial`…).

Populate y Read Only no hacen nada en Massif, que escribe chunks terminados:
lo dice una vez.

## Para ir más allá {#going-further}

Los scripts nuevos conviene escribirlos para [la API propia de Massif, en Lua](scripting.md#massifs-own-api-in-lua):
lee y escribe rectángulos de columnas de una vez, pinta máscaras en los términos
propios de Massif (sus terrenos, capas y biomas, por nombre), ejecuta las pasadas de
Editar ▸ Todo el mapa, y es la API con la que se escribirán los plugins de Massif.
