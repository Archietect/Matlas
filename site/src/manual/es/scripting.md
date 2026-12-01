<!-- source: ee945e56ee17654829ccad89bf017dc4fdf1c1ee -->
# Scripts {#scripts}

[← Volver al README](../README.md)

Massif ejecuta scripts sobre un mapa: **los scripts JavaScript de WorldPainter tal
como son**, y scripts escritos para **la API propia de Massif, en Lua**. Un script aplica
cientos de máscaras, hace cálculos sobre alturas y ríos, revisa un mapa antes de
exportarlo, o hace un mapa desde cero: lo que uno hace a mano, repetido.

- [Ejecutar un script](#running-a-script)
- [Scripts de WorldPainter](#worldpainter-scripts)
- [La API propia de Massif, en Lua](#massifs-own-api-in-lua)
- [Ejemplos](#examples)
- [Qué puede tocar un script](#what-a-script-may-touch)
- [Velocidad](#speed)
- [Cómo comprueba Massif que da el mapa de WorldPainter](#how-massif-checks-it-gives-worldpainters-map)

¿Vienes de WorldPainter? [Si vienes de los scripts de WorldPainter](coming-from-worldpainter-scripts.md)
enumera lo que es igual, lo que cambia y lo que Massif aún no hace.

## Ejecutar un script {#running-a-script}

**En Massif: Archivo ▸ Run Script…** elige un script (`.lua` para la API propia
de Massif, `.js` para la de WorldPainter) y lo abre en un diálogo: su nombre y descripción, los parámetros que nombra su descriptor (ver
más abajo), y los argumentos, uno por línea. **Run** lo ejecuta sobre el mapa abierto, en
segundo plano: lo que imprime aparece en el diálogo a medida que llega, los avisos en
gris, los errores en rojo con su **línea y columna**; una barra muestra cuánto lleva,
y **Detener** lo detiene. El script trabaja sobre una copia del mapa: cuando
termina, lo que ha cambiado vuelve como **un solo paso que deshacer** (Editar ▸ Deshacer
revierte la ejecución entera); un script que falla o se detiene deja el mapa
como estaba. **Run again** vuelve a leer el archivo, así que puedes editar un script
junto a Massif y ejecutarlo otra vez.

El mapa abierto es el `world` de un script de WorldPainter, y la dimensión mostrada su
`dimension`, como en Tools ▸ Run Script de WorldPainter; en Lua, es
`massif.map`.

**En la línea de comandos:**

```bash
massif-cli script my-script.lua first-argument second-argument
```

Todo lo que va después del script son sus argumentos (`arguments`, `argv`). Las opciones
van antes del script:

| Opción | Qué hace |
|---|---|
| `--world <map>` | abre un mapa (un `.massif`, o un `.world` de WorldPainter) como el `world` del script |
| `--out <map.massif>` | guarda ese mapa una vez que el script termina bien |
| `--param name=value` | fija un parámetro del descriptor del script (los demás toman su valor por defecto) |
| `--allow <folder>` | permite al script usar también los archivos de esa carpeta |

Imprime lo que imprime el script, los avisos y errores en la salida de error
estándar con la línea, y termina con el `exit(code)` del script, 1 si hay un
error, 0 si no.

### El descriptor {#the-descriptor}

Un script nombra sus parámetros en comentarios en su cabecera, como hacen los de
WorldPainter (`//` en JavaScript, `--` en Lua); el diálogo Run Script los pide:

```js
// script.name=Frost up high
// script.description=Frost over the land above a height.
// script.param.above.type=integer
// script.param.above.default=120
// script.param.above.description=Lowest height with frost
// script.param.mask.type=file
// script.param.mask.optional=true
// script.hideCmdLineParams=true
var high = wp.createFilter().aboveLevel(params['above']).go();
```

Los tipos son `string`, `integer`, `percentage`, `float`, `boolean` y `file`;
cada parámetro puede tener una `description` (mostrada al pasar el puntero), un `displayName`,
un `default` y `optional=true`. `script.hideCmdLineParams=true` oculta la
casilla de argumentos.

## Scripts de WorldPainter {#worldpainter-scripts}

Un script de WorldPainter se ejecuta tal cual: su objeto `wp`, sus operaciones terminadas
en `go()`, y los objetos Java a los que llegan los scripts.

```js
var heightMap = wp.getHeightMap().fromFile('heightmap.png').go();
var world = wp.createWorld().fromHeightMap(heightMap).go();
var frost = wp.getLayer().withName('Frost').go();
wp.applyHeightMap(heightMap)
    .toWorld(world)
    .applyToLayer(frost)
    .fromLevels(0, 119).toLevel(0)
    .fromLevels(120, 255).toLevel(1)
    .go();
var river = wp.getLayer().fromFile('River.layer').go();
var mask = wp.getHeightMap().fromFile('rivermask.png').go();
wp.applyHeightMap(mask).toWorld(world).applyToLayer(river).fromLevels(1, 255).toLevel(1).go();
wp.saveWorld(world).toFile('output.world').go();
```

Lo que Massif tiene de la API de WorldPainter:

| Llamada | En Massif |
|---|---|
| `wp.getHeightMap().fromFile(f)[.selectRedChannel() …].go()` | PNG (cualquier profundidad de bits, paletas como sus índices, como las lee Java), TIFF, BMP, JPEG |
| `wp.applyHeightMap(hm)`, `wp.applyLayer(l)`, `wp.applyTerrain(i)` con `toWorld`, `applyToLayer`, `applyToTerrain`, `fromLevel(s)`, `fromColour`, `toLevel(s)`, `toTerrain`, `setAlways`/`setWhenHigher`/`setWhenLower`, `scale`, `shift`, `withFilter`, `applyToSurface`/`Nether`/`End` | todas, tal como las aplica WorldPainter |
| `wp.createFilter()` con `aboveLevel`, `belowLevel`, `feather`, `aboveDegrees`, `belowDegrees`, `onlyOn…`/`exceptOn…` (terreno, capa, `withValue`, `orHigher`, `orLower`, bioma, biomas automáticos, agua, tierra), `inSelection`, `outsideSelection` | todas salvo `onlyOnAutoBiome(id)` y `exceptOnAutoBiome(id)` |
| `wp.getLayer()` `.withName(n)` (Frost, Lava, Void, Deciduous, Pine, Jungle, Swamp, Annotations, Biomes, Caverns, Chasms, Caves, los árboles del paquete de árboles), `.fromFile(f)` (un `.layer`), `.fromWorld(w).withName(n)` | tal como las crea la importación de un `.world` |
| `wp.getTerrain().fromFile(f)`, `wp.installCustomTerrain(t).toWorld(w)[.inSlot(n)]` | terrenos personalizados |
| `wp.createWorld().fromHeightMap(hm)` con `scale`, `shift`, `fromLevels`, `toLevels`, `withWaterLevel`, `withMapFormat`, `withLowerBuildLimit`, `withUpperBuildLimit` | como el importador de WorldPainter |
| `wp.getWorld().fromFile(f)` | un `.world` de WorldPainter o un `.massif` |
| `wp.saveWorld(w).toFile(f)` | escribe un `.massif` (junto al nombre dado) |
| `wp.exportWorld(w)[.toDirectory(d)]` | exporta a Minecraft |
| `wp.getMapFormat()`, `wp.getBiomeId()`, `wp.version`, `wp.interrupted`, `wp.checkForInterrupt()` | sí |
| `world` y `dimension`: alturas, niveles de agua, terrenos, valores de capa, pendiente, extensión, teselas | las llamadas que hacen los scripts (`getHeightAt`, `setHeightAt`, `getWaterLevelAt`, `getTerrainAt`, `setLayerValueAt`, `getExtent`, `isTilePresent`…) |
| `org.pepsoft.worldpainter.Terrain`, `….layers.Annotations.INSTANCE` y las demás capas estándar, `Java.type(…)` de ellas | sí |
| `print`, `console.log`/`warn`/`error`, `arguments`, `argv`, `argc`, `params`, `scriptDir`, `exit(code)` | sí |

Cualquier otra cosa lo dice cuando el script la llama —`wp.mergeWorld() is not
supported yet`, `dimension.getLayersAt() is not supported yet`, `The Java
class java.io.File is not supported yet`— y detiene el script ahí, con
su línea: nunca nada omitido en silencio.

El lenguaje es JavaScript moderno (QuickJS), que ejecuta los scripts más
antiguos de WorldPainter (escritos para el ECMAScript 5.1 de Nashorn) sin cambios.

## La API propia de Massif, en Lua {#massifs-own-api-in-lua}

Los scripts para el propio Massif se escriben en **Lua** (Luau, el Lua de Roblox:
Lua 5.1 con tipos que puedes añadir, `--!strict`, y algunas comodidades más).
Un script `.lua` se ejecuta como uno `.js`: Archivo ▸ Run Script…, o
`massif-cli script my.lua arguments…`. Donde la API de WorldPainter va columna
a columna, la de Massif lee y escribe **un rectángulo de columnas de una vez**, una
cuadrícula, de modo que un script sobre un mapa entero hace unas pocas llamadas, no millones.

```lua
-- Frost over the high land of the open map.
local map = massif.map
local frost = map:layer("Frost")
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    local cover = map:get("cover", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] and h[i] > 150 then
            cover[i] = frost.id
        end
    end
    map:set("cover", x0, z0, x1, z1, cover)
    if massif.cancelled() then return end
end
```

### Mapas {#maps}

| | |
|---|---|
| `massif.map` | el mapa abierto en Massif (en Archivo ▸ Run Script…), `nil` en la línea de comandos salvo que `--world` dé uno |
| `massif.open(file)` | un `.massif`, o un `.world` de WorldPainter importado |
| `massif.create{ width, depth, landform, seed, seaLevel, minY, maxY, … }` | un mapa nuevo, como lo hace Archivo ▸ Mundo nuevo (`landform`: `"flat"`, `"plains"`, `"hills"`, `"mountains"`, `"islands"`) |
| `map.name`, `map.seed`, `map.sea_level` | se leen y se fijan |
| `map.spawn` | donde aparecen los jugadores, `{ x, y, z }`: se lee y se fija (`map.spawn = { x = 0, y = 80, z = 0 }`) |
| `map:bounds()` | `x0, z0, x1, z1`: los bloques que cubre el mapa, `x1` y `z1` pasado el último |
| `map:tiles()` | para `x0, z0, x1, z1 in map:tiles()`: cada tesela de 128 × 128 bloques |
| `map:dimension("nether")` | el Nether del mismo mapa (o `"end"`, `"surface"`) |
| `map:info()` | una tabla: nombre, semilla, nivel del mar, punto de aparición, dimensiones y sus límites |
| `map:save(file)` | escribe un `.massif` |
| `map:export(folder, { version = "1.21.11" })` | exporta a Minecraft |

### Columnas, por rectángulos {#columns-by-rectangles}

`map:get(kind, x0, z0, x1, z1)` da una **cuadrícula** de las columnas del rectángulo;
`map:set(kind, x0, z0, x1, z1, values)` escribe una de vuelta (una cuadrícula, una tabla de
números, o un número para todas). Una cuadrícula se lee y se escribe como `g[i]` (de 1 a
`#g`, fila tras fila, `x` primero), o `g:at(x, z)` y `g:set(x, z, v)` en
las coordenadas del mapa; `nil` es una columna que el mapa no tiene (y, al
escribir, una que dejar como está). `g.width`, `g.depth`, `g.x0`, `g.z0`; y,
sin un bucle en el script, `g:sum()`, `g:min()`, `g:max()`,
`g:count(v)`, `g:fill(v)`, `g:copy()`.

| Tipo | Valores |
|---|---|
| `"height"` | la y del bloque superior (también fracciones) |
| `"water"` | la y del bloque de agua superior; `nil` donde no hay agua (escribe `-math.huge` para quitar el agua) |
| `"terrain"` | los números de terreno del mapa: `map:terrain_id("Grass")`, `map:terrains()` |
| `"biome"` | números de bioma (0: automático): `map:biome_id("plains")`, `map:biomes()` |
| `"cover"`, `"trees"`, `"understory"`, `"pockets"` | la capa de ese lugar (0: ninguna): `map:layer("Frost")` da `{ kind = "cover", id = … }`, `map:layers()` todas ellas |
| `"annotations"` | de 0 a 15, los colores de WorldPainter |
| `"sizes"` | el tamaño de árbol, de 0 (cualquiera) a 4 |
| `"selection"` | de 0 a 255, solo lectura |

`map:height(x, z)` y `map:set_height(x, z, h)` leen y escriben una columna.

### Terrenos, cubiertas del suelo y capas de objetos {#terrains-ground-covers-and-object-layers}

Un script crea los terrenos y capas propios del mapa, como hacen los paneles Terreno
y Capas. Cada uno se conoce por su nombre: uno con un nombre que el mapa ya tiene se
redefine, conservando su número, y lo que el script omite se queda como estaba.

```lua
local map = massif.map
local floor = map:add_terrain{ name = "Forest floor", group = "Forest", strata = {
    { blocks = { "podzol", { "grass_block", 3 }, "coarse_dirt" }, depth = 1, mix = "patches", size = 6 },
    { blocks = { "dirt" }, depth = { 3, 5 } },
} }
local meadow = map:add_cover{ name = "Meadow", plants = { { "short_grass", 8 }, { "poppy", 1 } }, density = 0.6 }
local oaks = map:add_objects{ name = "Oaks", files = { "trees/oak1.schem", "trees/oak2.schem" }, density = 0.5 }
map:add_objects{ name = "Pine", spacing = 9, density = 0.8 }   -- retunes the map's Pine
local x0, z0, x1, z1 = map:bounds()
map:set("terrain", x0, z0, x1, z1, floor)
map:set("cover", x0, z0, x1, z1, meadow.id)
map:set("trees", x0, z0, x1, z1, oaks.id)
```

Los bloques se nombran por sus ids, con `minecraft:` por defecto cuando no se da ninguno
(`"podzol"`, `"minecraft:snow[layers=2]"`, `"conquest:silt"`), solos (con un
peso de 1) o como `{ block, weight }`. Un color es `{ r, g, b }`.

`map:add_terrain{ … }` da el número del terreno, para `map:set("terrain",
…)`:

| | |
|---|---|
| `name` | su nombre (obligatorio) |
| `strata` | sus capas desde la superficie hacia abajo, cada una `{ blocks = …, depth = n or { least, most }, mix = …, size = … }`; bajo la última viene la piedra natural |
| `mix` | `"grain"` (cada bloque por separado, por defecto), `"patches"` (manchas de unos `size` bloques, 4 por defecto) o `"beds"` (lechos horizontales, cada bloque tan grueso como su peso) |
| `group` | su categoría en el panel Terreno (`"Custom"` por defecto) |
| `color` | su color en el mapa (el de su bloque superior por defecto) |

`map:add_cover{ … }` da `{ kind = "cover", id = … }`, para
`map:set("cover", …)`:

| | |
|---|---|
| `name`, `plants` | su nombre y sus bloques con sus pesos (ambos obligatorios para una nueva) |
| `density` | la proporción de columnas donde crece algo, de 0 a 1 (0.5) |
| `height` | cuánto crece, `{ least, most }` bloques (caña, cactus) |
| `soil_only` | solo sobre tierra, como necesitan las plantas (true) |
| `underwater` | bajo el agua en vez de en el aire (false) |
| `color` | su color en el mapa |

`map:add_objects{ … }` da `{ kind = "trees", id = … }`, para
`map:set("trees", …)` o `"understory"`:

| | |
|---|---|
| `name` | su nombre (obligatorio) |
| `files` | sus objetos, leídos de archivos `.schem`, `.schematic`, `.bp`, `.litematic` o `.nbt` que el script puede usar; si se omite, la capa de ese nombre se reajusta y conserva sus objetos (también los de un paquete de árboles) |
| `density` | la proporción de puntos donde se coloca uno, de 0 a 1 |
| `spacing` | `"canopy"` (por sus copas, como los objetos importados) o el lado de los cuadrados de una cuadrícula en bloques |
| `gap` | con separación por copas, la distancia mínima entre dos troncos |
| `rotate`, `mirror` | girados un cuarto de vuelta al azar, reflejados |
| `soil_only`, `underwater` | solo sobre tierra; bajo el agua |
| `sink` | cuántos bloques se hunden en el suelo |
| `replace` | sus bloques sustituyen el suelo que alcanzan |
| `understory` | una capa de sotobosque, que crece bajo los árboles |
| `color` | su color en el mapa |

### Máscaras a partir de imágenes {#masks-from-images}

`map:import_mask(file, options)` pinta donde una imagen está activa: lo que
los scripts de WorldPainter hacen con `applyHeightMap`, en los términos propios de Massif, y
igual de rápido (600 máscaras de 4096² sobre un mapa de 4096² en menos de 3 segundos).

```lua
local map = massif.map
local x0, z0 = map:bounds()
map:import_mask("rock.png", { paint = "terrain", value = map:terrain_id("Rock"), x = x0, z = z0 })
map:import_mask("pines.png", { paint = "trees", value = map:layer("Pine").id, threshold = 0.25 })
map:import_mask("relief.png", { paint = "height", black = 40, white = 200 })
```

| Opción | |
|---|---|
| `paint` | `"terrain"`, `"biome"`, `"cover"`, `"trees"`, `"understory"`, `"pockets"`, `"sizes"`, `"annotations"`, `"water"` o `"height"` |
| `value` | lo que pinta: el número del terreno, bioma o capa, el color de anotación (de 1 a 15), el nivel del agua |
| `threshold` | a partir de dónde un píxel está activo: desde esta proporción de blanco (de 0 a 1, 0.5 por defecto) |
| `invert` | en su lugar, los píxeles oscuros activos |
| `black`, `white` | para `"height"`: las alturas que dan el negro y el blanco, y los grises las intermedias |
| `x`, `z` | dónde cae la esquina superior izquierda de la imagen (0, 0 por defecto, como en WorldPainter) |
| `scale` | bloques por píxel (1 por defecto) |
| `channel` | `"red"`, `"green"` o `"blue"` de una imagen en color (el primero por defecto) |

Las máscaras esperan hasta que el mapa se lee, se guarda o el script termina, y entonces se leen
en paralelo, de modo que cientos de ellas tardan segundos.

### Todo el mapa {#the-whole-map}

`map:whole_map(name, settings)` ejecuta una de las pasadas de Editar ▸ Todo el mapa:
`"erosion"`, `"thermalErosion"`, `"smooth"`, `"sharpen"`, `"terraces"`,
`"strata"`, `"lakes"`, `"rivers"`, `"scaleAndRaise"`, con los ajustes de
su diálogo por nombre (`{ rain = 1.5 }`, `{ radius = 4 }`, `{ scale = 1.2,
shift = 10 }`); los que se omiten conservan los del diálogo. `map:select(x0, z0, x1,
z1)` selecciona un rectángulo (`map:select(nil)` ninguno).

### La ejecución {#the-run}

`print(…)` escribe en la salida del diálogo; `massif.warn(…)` un aviso.
`massif.progress(fraction, label)` mueve la barra de progreso;
`massif.cancelled()` dice si se ha pulsado Detener (un bucle se detiene
de todos modos). `massif.args` son los argumentos, `massif.params` los parámetros
del descriptor, escrito con `--` en Lua:

```lua
-- script.name=Frost up high
-- script.param.above.type=integer
-- script.param.above.default=150
local above = massif.params.above
```

Los scripts Lua se ejecutan en un entorno aislado: sin `io`, sin `os.execute`, sin `require` de
archivos, con el entorno global de solo lectura; archivos solo a través de Massif, y
solo los que un script puede tocar.

### Ejemplos {#examples}

Arena a lo largo del mar, hasta tres bloques por encima como mucho:

```lua
local map = massif.map
local sand = map:terrain_id("Sand")
local sea = map.sea_level
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    local t = map:get("terrain", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] and h[i] >= sea - 2 and h[i] <= sea + 3 then t[i] = sand end
    end
    map:set("terrain", x0, z0, x1, z1, t)
end
```

Cuánto del mapa queda por encima de una altura, dada como parámetro:

```lua
-- script.name=Land above
-- script.param.above.type=integer
-- script.param.above.default=200
local map, above = massif.map, massif.params.above
local high, all = 0, 0
for x0, z0, x1, z1 in map:tiles() do
    local h = map:get("height", x0, z0, x1, z1)
    for i = 1, #h do
        if h[i] then
            all += 1
            if h[i] > above then high += 1 end
        end
    end
end
print(string.format("%.1f %% of the land is above y %d", 100 * high / all, above))
```

Un mapa creado, erosionado, guardado y exportado desde la línea de comandos (`massif-cli script make.lua`):

```lua
local map = massif.create{ width = 2048, depth = 2048, landform = "mountains", seed = 42 }
map.name = "Eroded range"
map:whole_map("erosion", { rain = 1.5 })
map:whole_map("rivers", {})
map:save("eroded.massif")
map:export(".", { version = "1.21.11" })
```

Las columnas marcadas con un color de anotación convertidas en roca, y luego borradas (los colores se numeran de 1 a 15, en el orden de la lista de WorldPainter):

```lua
local map = massif.map
local rock = map:terrain_id("Rock")
local MARK = 1
for x0, z0, x1, z1 in map:tiles() do
    local a = map:get("annotations", x0, z0, x1, z1)
    local t = map:get("terrain", x0, z0, x1, z1)
    local changed = false
    for i = 1, #a do
        if a[i] == MARK then t[i] = rock; a[i] = 0; changed = true end
    end
    if changed then
        map:set("terrain", x0, z0, x1, z1, t)
        map:set("annotations", x0, z0, x1, z1, a)
    end
end
```

## Qué puede tocar un script {#what-a-script-may-touch}

Un script solo lee y escribe:

- archivos de su propia carpeta (y de las carpetas que contiene);
- los archivos y carpetas que se le dan: un parámetro `file` elegido en el diálogo,
  una ruta dada como argumento en la línea de comandos, una carpeta permitida con
  `--allow`, y en la línea de comandos la carpeta desde la que se ejecuta;
- la carpeta `saves` de Minecraft, para exportar un mapa en ella.

Cualquier otra ruta se rechaza con un mensaje que dice cómo permitirla. Los scripts
no tienen ninguna red y no pueden ejecutar programas.

## Velocidad {#speed}

Massif guarda las aplicaciones de máscaras de un script hasta que el mapa se lee, se guarda o el script
termina, y entonces decodifica sus imágenes en paralelo y las aplica tesela a tesela
en todos los núcleos, saltándose las teselas a las que una imagen no aplica nada. Medido sobre un
mapa de 4096 × 4096 hecho a partir de un mapa de alturas, con 600 máscaras de 4096² píxeles
sobre terrenos, bosques en tierra, escarcha en lo alto y anotaciones:

| | Tiempo | CPU |
|---|---|---|
| WorldPainter 2.27 | 5 min 55 s | 124 s |
| Massif, el mismo script de WorldPainter | 8,0 s | 12,4 s |
| Massif, `map:import_mask` en Lua | 2,8 s | 8,6 s |

Los mapas del script de WorldPainter son los mismos, columna a columna.

Los propios bucles de un script sobre columnas (`dimension.getHeightAt(x, y)` y
similares) cuestan alrededor de una décima de microsegundo por llamada.

## Cómo comprueba Massif que da el mapa de WorldPainter {#how-massif-checks-it-gives-worldpainters-map}

Las propias pruebas de scripts de WorldPainter, y scripts escritos como los escriben
los creadores de mapas —ríos excavados con cálculos de alturas, comprobaciones antes de exportar, sesenta máscaras con
filtros—, se ejecutaron una vez en WorldPainter, y lo que contienen sus mapas se guardó en
`crates/massif-script/tests/wp/expected`: columnas por terreno, capa, bioma,
anotación, agua y altura. Las pruebas ejecutan los mismos scripts en Massif y
comparan. Las herramientas que los generaron están en `crates/massif-script/examples`
(`compare`, `masks`); [Si vienes de los scripts de WorldPainter](coming-from-worldpainter-scripts.md)
enumera las diferencias encontradas.
